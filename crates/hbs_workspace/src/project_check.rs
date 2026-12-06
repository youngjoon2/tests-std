//! The project check (package FX-PRJ, judgment 96 wave 3; FR-UXA-45, FR-GAP-19; it closes the
//! decision ADR 0032 Q put off; `hbs_workspace.md` 27.32.1).
//!
//! On request, and only then (no background analysis, no polling), every test file (`.hbt`)
//! under the project folder is checked with the current context's DUT profile by the function
//! the analysis of an open document runs (`analysis::check_script`: the text layer, then
//! `derived::script_layers`, whose input `hbs_plan::assemble` puts together as `hbs check` does).
//! A file open in the editor is checked in the editor's text, any other in its saved bytes, read
//! under the rules of opening a document; the report says which. The report keeps the input
//! generations it was made with and is `낡음` once a checked file, the profile, the registry or
//! the folder's saved files changed: it is neither cleared nor run again by itself.
//!
//! The number of files is bounded by [`PROJECT_CHECK_FILES_MAX`] and the size of one by
//! `DOCUMENT_MAX_BYTES`, both code constants; what is over is said, never cut silently. The
//! check runs on the background executor; a new request or another folder ends the one that
//! runs.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{AppContext, Context, Entity, EventEmitter, Subscription};
use hbs_catalog::Generation;
use hbs_files::{FileKind, kind_of};
use hbs_text::{Revision, TextDocument};

use crate::analysis::{Finding, Freshness, LayerReason, LayerState, check_script, usable};
use crate::beside::Beside;
use crate::disk::read_document;
use crate::registry::{ProjectFileState, Registries, RegistryEvent, RegistryReady, RegistryState};
use crate::{
    ContextEvent, DocumentEvent, DocumentId, Documents, IoFailure, OpenError, Project,
    ProjectEvent, ProjectSnapshot, ProjectState, ScanState, WorkspaceContext,
};

/// The most test files one project check checks ([출발점], package FX-PRJ). The files past it,
/// in the scan's order, are not checked and their number is in the report
/// (`ProjectCheckReport::left`). One file is bounded by `DOCUMENT_MAX_BYTES`, the bound of
/// opening it.
pub const PROJECT_CHECK_FILES_MAX: usize = 500;

/// What a project check was made from. The report is current while these are the current
/// values and no checked file changed. The three counters are never compared with each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ProjectCheckKey {
    /// The workspace input generation (`Project::inputs`): it rises on every save, at the end
    /// of every scan and when the folder changes.
    pub inputs: u64,
    /// The generation of the registry the files bound against; `None`: they bound against none
    /// (the reason is each file's registry layer).
    pub registry: Option<Generation>,
    /// The generation of the workspace context (`ContextSnapshot::generation`): the DUT
    /// profile, the bench and the target.
    pub context: u64,
}

/// Which text of a file the check read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckedText {
    /// The text of the open document `document` at `revision`: what the editor shows, saved or
    /// not.
    Editor {
        document: DocumentId,
        revision: Revision,
    },
    /// The saved bytes of a file no document had open, read under the rules of opening one
    /// (`hbs_workspace.md` 3.1, 27.18).
    Disk,
}

/// What the check made of one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileCheck {
    /// Checked. `text` is the text read; `findings` those of the text layer, then of the
    /// registry and the bench layer, in the order of the analysis (`DocumentAnalysis::findings`);
    /// `layers` whether each layer ran (indexed by `CheckLayer::index`); `profile` the DUT
    /// profile the bench layer checked against when it ran.
    Checked {
        text: Arc<TextDocument>,
        findings: Arc<[Finding]>,
        layers: Box<[LayerState; 3]>,
        profile: Option<Arc<Path>>,
    },
    /// The saved bytes could not be opened as a document (too large, not UTF-8, a line too
    /// long, the system's refusal): the file was not checked.
    NotRead(OpenError),
}

/// Why a test file (`.hbt`) under the project folder is not checked on its own (FX-UI3, FR
/// judgment 96 on the FX-PRJ request 3): a declaration says what it is. The check of a test file
/// that uses it reads it.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotOnItsOwn {
    /// A DUT profile of the project declares it as its procedure file (`procedures`).
    ProcedureFile,
    /// A pack declares it as the file of a group command (`[[command]] file`).
    PackGroupFile,
}

/// A test file the check left out, and the declaration that says what it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    /// The file's path: the scanned folder's root joined with the entry's path.
    pub path: Arc<Path>,
    pub why: NotOnItsOwn,
}

/// One test file of the report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckedFile {
    /// The file's path: the scanned folder's root joined with the entry's path.
    pub path: Arc<Path>,
    pub source: CheckedText,
    pub check: FileCheck,
}

/// What one project check found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectCheckReport {
    /// The project folder: the folder of the project file, or the open folder without one.
    pub folder: Arc<Path>,
    pub key: ProjectCheckKey,
    /// The context's DUT profile the files were checked with; `None`: none was chosen (each
    /// file's bench layer says `NoDutProfile`).
    pub dut: Option<Arc<Path>>,
    /// The test files under the project folder that the scan lists, in its order, up to
    /// `limit`.
    pub files: Arc<[CheckedFile]>,
    /// The bound on the number of files of this check.
    pub limit: usize,
    /// How many more test files the scan lists past `limit`: not checked.
    pub left: usize,
    /// Whether the scan listed the whole folder: a truncated scan's files past its bound are
    /// not known, so not checked.
    pub scan: ScanState,
    /// The test files under the project folder that a declaration says are no test files of
    /// their own (FX-UI3): a DUT profile's procedure file, a pack's group command file. In the
    /// scan's order; not checked, and not counted against `limit`.
    pub left_out: Arc<[LeftOut]>,
}

/// Why a project check was not started.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectCheckRefusal {
    /// No folder is open.
    NoFolder,
    /// The folder is being scanned: its files are not known yet.
    Scanning,
    /// The open folder could not be listed.
    FolderUnreadable(IoFailure),
}

/// What the project check is doing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectCheckPhase {
    /// Nothing runs.
    Idle,
    /// A check runs; the report shown is the one before it.
    Running,
    /// The last request was refused.
    Refused(ProjectCheckRefusal),
}

/// The state of the project check, immutable: a new value on every change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectCheckSnapshot {
    pub phase: ProjectCheckPhase,
    /// The last report of the open folder; `None` before the first check of that folder.
    pub report: Option<Arc<ProjectCheckReport>>,
    /// Of `report`: `Stale` once a checked file, the context, the registry or the input
    /// generation changed after it was made (`ux.md` 3: `현재` / `낡음`); `None` without one.
    pub freshness: Option<Freshness>,
}

/// What the project check reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectCheckEvent {
    /// The state changed; this is the new one.
    Changed(Arc<ProjectCheckSnapshot>),
}

/// The check that runs, and what changed while it ran.
struct Running {
    number: u64,
    stop: Arc<AtomicBool>,
    /// The canonical files of the documents whose text changed while it ran.
    changed: HashSet<PathBuf>,
    /// The documents closed while it ran.
    closed: HashSet<DocumentId>,
}

/// One open test document as the check reads it: its canonical file (the rule by which
/// `Documents` names a file), its id, its revision, its text and whether it has unsaved edits.
struct OpenText {
    file: PathBuf,
    id: DocumentId,
    revision: Revision,
    text: Arc<TextDocument>,
    dirty: bool,
}

/// The project check as a gpui entity (package FX-PRJ). It follows the documents, the project,
/// the registry and the context to say whether its report is current; it checks only when
/// asked ([`ProjectCheck::check`]).
pub struct ProjectCheck {
    documents: Entity<Documents>,
    project: Entity<Project>,
    registries: Entity<Registries>,
    context: Entity<WorkspaceContext>,
    _events: [Subscription; 4],
    limit: usize,
    snapshot: Arc<ProjectCheckSnapshot>,
    /// The root of the folder the report, or the check that runs, is of.
    root: Option<Arc<Path>>,
    running: Option<Running>,
    next: u64,
    /// The canonical file of each file of the report.
    watched: HashSet<PathBuf>,
    /// The documents of the report checked in an editor text with unsaved edits: closing one
    /// leaves the saved bytes, not the text checked.
    unsaved: HashSet<DocumentId>,
    /// A file of the report changed since it was made.
    edited: bool,
}

impl EventEmitter<ProjectCheckEvent> for ProjectCheck {}

impl ProjectCheck {
    /// The check over these services, bounded by [`PROJECT_CHECK_FILES_MAX`] files. `Analysis`
    /// makes the one the app uses (`Analysis::project_check`).
    pub fn new(
        documents: Entity<Documents>,
        project: Entity<Project>,
        registries: Entity<Registries>,
        context: Entity<WorkspaceContext>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::with_limit(
            documents,
            project,
            registries,
            context,
            PROJECT_CHECK_FILES_MAX,
            cx,
        )
    }

    /// The check bounded by `limit` files instead (tests pass small values, as they pass
    /// `ScanLimits` to `Project`).
    pub fn with_limit(
        documents: Entity<Documents>,
        project: Entity<Project>,
        registries: Entity<Registries>,
        context: Entity<WorkspaceContext>,
        limit: usize,
        cx: &mut Context<Self>,
    ) -> Self {
        let events = [
            cx.subscribe(&documents, |check, _, event: &DocumentEvent, cx| {
                check.document_event(event, cx);
            }),
            cx.subscribe(&project, |check, _, event: &ProjectEvent, cx| match event {
                ProjectEvent::Changed(state) => check.folder_changed(state, cx),
                ProjectEvent::InputsChanged(_) => check.publish(cx),
            }),
            cx.subscribe(&registries, |check, _, _: &RegistryEvent, cx| {
                check.publish(cx);
            }),
            cx.subscribe(&context, |check, _, _: &ContextEvent, cx| {
                check.publish(cx);
            }),
        ];
        let root = root_of(&project.read(cx).state());
        ProjectCheck {
            documents,
            project,
            registries,
            context,
            _events: events,
            limit,
            snapshot: Arc::new(ProjectCheckSnapshot {
                phase: ProjectCheckPhase::Idle,
                report: None,
                freshness: None,
            }),
            root,
            running: None,
            next: 1,
            watched: HashSet::new(),
            unsaved: HashSet::new(),
            edited: false,
        }
    }

    /// The current state; the same `Arc` until it changes.
    pub fn snapshot(&self) -> Arc<ProjectCheckSnapshot> {
        Arc::clone(&self.snapshot)
    }

    /// The values a report's key is compared with: the current ones.
    pub fn now(&self, cx: &gpui::App) -> ProjectCheckKey {
        let registry = self.registries.read(cx).state();
        ProjectCheckKey {
            inputs: self.project.read(cx).inputs(),
            registry: usable(&registry)
                .ok()
                .map(|ready| ready.snapshot().generation),
            context: self.context.read(cx).snapshot().generation,
        }
    }

    /// Why [`ProjectCheck::check`] would refuse now, by the folder's state: no folder is open, it
    /// is being scanned, or it could not be listed; `None` when a check would start. The
    /// palette's row of the command asks this to show the command disabled with its reason before
    /// it is run (FX-UI3, FR judgment 96 on the FX-PRJ request 1).
    pub fn refusal(&self, cx: &gpui::App) -> Option<ProjectCheckRefusal> {
        scanned_of(&self.project.read(cx).state()).err()
    }

    /// Checks every test file under the project folder on the background executor, ending the
    /// check that runs. The report stays as it is until the new one is made. A folder that is
    /// not open, still being scanned or could not be listed refuses ([`ProjectCheck::refusal`]):
    /// the phase says why, and so does the answer.
    pub fn check(&mut self, cx: &mut Context<Self>) -> Result<(), ProjectCheckRefusal> {
        self.stop();
        let scanned = match scanned_of(&self.project.read(cx).state()) {
            Ok(scanned) => scanned,
            Err(refusal) => return self.refuse(refusal, cx),
        };
        let registry_state = self.registries.read(cx).state();
        let registry = usable(&registry_state).cloned();
        let key = self.now(cx);
        let folder = project_folder(scanned.root(), &registry_state);
        let dut = self.context.read(cx).snapshot().dut.clone();
        let open = {
            let documents = self.documents.read(cx);
            documents
                .ids()
                .into_iter()
                .filter_map(|id| {
                    let snapshot = documents.snapshot(id)?;
                    if kind_of(&snapshot.path) != FileKind::Test {
                        return None;
                    }
                    Some(OpenText {
                        file: documents.file(id)?.to_path_buf(),
                        id,
                        revision: snapshot.revision,
                        text: Arc::clone(&snapshot.text),
                        dirty: snapshot.dirty,
                    })
                })
                .collect()
        };
        let number = self.next;
        self.next += 1;
        let stop = Arc::new(AtomicBool::new(false));
        self.running = Some(Running {
            number,
            stop: Arc::clone(&stop),
            changed: HashSet::new(),
            closed: HashSet::new(),
        });
        self.root = Some(Arc::clone(scanned.root()));
        let job = Job {
            stop,
            scanned,
            folder,
            limit: self.limit,
            open,
            registry,
            dut,
            beside: Beside::new(key.inputs),
            key,
        };
        let working = cx.background_spawn(async move { job.run() });
        // `update` answers `None` when the service was released before the check ended.
        cx.spawn(async move |this, cx| -> Option<()> {
            let made = working.await;
            this.update(cx, |this, cx| this.finish(number, made, cx))
                .ok()
        })
        .detach();
        self.publish(cx);
        Ok(())
    }

    /// Ends the check that runs, if one does: it stops before its next file and nothing of it
    /// is kept.
    fn stop(&mut self) {
        if let Some(running) = self.running.take() {
            running.stop.store(true, Ordering::Relaxed);
        }
    }

    fn refuse(
        &mut self,
        refusal: ProjectCheckRefusal,
        cx: &mut Context<Self>,
    ) -> Result<(), ProjectCheckRefusal> {
        self.set(ProjectCheckPhase::Refused(refusal.clone()), None, cx);
        Err(refusal)
    }

    /// A check ended: its report replaces the one before when it is the check that runs; one
    /// that was ended or replaced is dropped.
    fn finish(&mut self, number: u64, made: Option<Made>, cx: &mut Context<Self>) {
        let Some(running) = self.running.take_if(|running| running.number == number) else {
            return;
        };
        let Some(made) = made else {
            self.publish(cx);
            return;
        };
        self.edited = running
            .changed
            .iter()
            .any(|file| made.watched.contains(file))
            || running.closed.iter().any(|id| made.unsaved.contains(id));
        self.watched = made.watched;
        self.unsaved = made.unsaved;
        self.set(
            ProjectCheckPhase::Idle,
            Some(Some(Arc::new(made.report))),
            cx,
        );
    }

    /// The text of a document changed, or a document closed: a report that checked its file
    /// in a text that is no longer the file's is not current.
    fn document_event(&mut self, event: &DocumentEvent, cx: &mut Context<Self>) {
        match event {
            DocumentEvent::Changed { id, .. } => {
                let Some(file) = self.documents.read(cx).file(*id).map(Path::to_path_buf) else {
                    return;
                };
                if let Some(running) = &mut self.running {
                    running.changed.insert(file.clone());
                }
                if self.watched.contains(&file) {
                    self.edited = true;
                    self.publish(cx);
                }
            }
            DocumentEvent::Closed { id } => {
                if let Some(running) = &mut self.running {
                    running.closed.insert(*id);
                }
                if self.unsaved.contains(id) {
                    self.edited = true;
                    self.publish(cx);
                }
            }
            _ => {}
        }
    }

    /// The project's state changed. Another folder, or none, ends the check that runs and drops
    /// the report: it is of a folder that is no longer open. A scan of the same folder changes
    /// only the input generation, which makes the report stale. Either way a refusal said
    /// before is no longer the answer of the folder's state: the phase is idle again.
    fn folder_changed(&mut self, state: &ProjectState, cx: &mut Context<Self>) {
        let root = root_of(state);
        if root == self.root {
            let phase = match &self.snapshot.phase {
                ProjectCheckPhase::Refused(_) => ProjectCheckPhase::Idle,
                phase => phase.clone(),
            };
            self.set(phase, None, cx);
            return;
        }
        self.root = root;
        self.stop();
        self.watched.clear();
        self.unsaved.clear();
        self.edited = false;
        self.set(ProjectCheckPhase::Idle, Some(None), cx);
    }

    /// Makes the phase `phase` and, when `report` is `Some`, the report its value, then
    /// publishes.
    fn set(
        &mut self,
        phase: ProjectCheckPhase,
        report: Option<Option<Arc<ProjectCheckReport>>>,
        cx: &mut Context<Self>,
    ) {
        let report = match report {
            Some(report) => report,
            None => self.snapshot.report.clone(),
        };
        self.replace(phase, report, cx);
    }

    /// Works out the freshness again and publishes a changed state.
    fn publish(&mut self, cx: &mut Context<Self>) {
        let phase = match (&self.snapshot.phase, &self.running) {
            (_, Some(_)) => ProjectCheckPhase::Running,
            (ProjectCheckPhase::Running, None) => ProjectCheckPhase::Idle,
            (phase, None) => phase.clone(),
        };
        let report = self.snapshot.report.clone();
        self.replace(phase, report, cx);
    }

    fn replace(
        &mut self,
        phase: ProjectCheckPhase,
        report: Option<Arc<ProjectCheckReport>>,
        cx: &mut Context<Self>,
    ) {
        let phase = if self.running.is_some() {
            ProjectCheckPhase::Running
        } else {
            phase
        };
        let freshness = report.as_ref().map(|report| {
            if !self.edited && report.key == self.now(cx) {
                Freshness::Current
            } else {
                Freshness::Stale
            }
        });
        let same_report = match (&report, &self.snapshot.report) {
            (Some(new), Some(old)) => Arc::ptr_eq(new, old),
            (None, None) => true,
            _ => false,
        };
        if same_report && phase == self.snapshot.phase && freshness == self.snapshot.freshness {
            return;
        }
        self.snapshot = Arc::new(ProjectCheckSnapshot {
            phase,
            report,
            freshness,
        });
        cx.emit(ProjectCheckEvent::Changed(Arc::clone(&self.snapshot)));
    }
}

/// The scan a project check of the folder in `state` checks, or why it does not start.
pub(crate) fn scanned_of(
    state: &ProjectState,
) -> Result<Arc<ProjectSnapshot>, ProjectCheckRefusal> {
    match state {
        ProjectState::NoFolder => Err(ProjectCheckRefusal::NoFolder),
        ProjectState::Scanning { .. } => Err(ProjectCheckRefusal::Scanning),
        ProjectState::Failed { failure, .. } => {
            Err(ProjectCheckRefusal::FolderUnreadable(failure.clone()))
        }
        ProjectState::Ready(snapshot) => Ok(Arc::clone(snapshot)),
    }
}

/// The root of the folder `state` is of; `None` without one.
pub(crate) fn root_of(state: &ProjectState) -> Option<Arc<Path>> {
    match state {
        ProjectState::NoFolder => None,
        ProjectState::Scanning { root, .. } | ProjectState::Failed { root, .. } => {
            Some(Arc::clone(root))
        }
        ProjectState::Ready(snapshot) => Some(Arc::clone(snapshot.root())),
    }
}

/// The project folder of the open folder `root`: the folder of the project file the registry
/// found (`hbs_files::find_project`: the root or an ancestor), or `root` when there is none or
/// the registry is of another folder still.
pub(crate) fn project_folder(root: &Path, registry: &RegistryState) -> Arc<Path> {
    let ready: Option<&RegistryReady> = match registry {
        RegistryState::Ready(ready)
        | RegistryState::Loading {
            previous: Some(ready),
        } => Some(ready),
        RegistryState::Loading { previous: None } => None,
    };
    let file = ready.and_then(|ready| match ready.project_file() {
        ProjectFileState::Read(found) => Some(Arc::clone(&found.path)),
        ProjectFileState::Problem { path, .. } => Some(Arc::clone(path)),
        _ => None,
    });
    match file.as_deref().and_then(Path::parent) {
        Some(folder) if root.starts_with(folder) || folder.starts_with(root) => Arc::from(folder),
        _ => Arc::from(root),
    }
}

/// One check to make on the background executor.
struct Job {
    stop: Arc<AtomicBool>,
    scanned: Arc<ProjectSnapshot>,
    folder: Arc<Path>,
    limit: usize,
    open: Vec<OpenText>,
    registry: Result<RegistryReady, LayerReason>,
    dut: Option<Arc<Path>>,
    beside: Beside,
    key: ProjectCheckKey,
}

/// What one check made.
struct Made {
    report: ProjectCheckReport,
    watched: HashSet<PathBuf>,
    unsaved: HashSet<DocumentId>,
}

impl Job {
    /// The files the scan lists under the project folder, in its order, with their kinds.
    fn files_of_the_folder(&self) -> impl Iterator<Item = (FileKind, PathBuf)> + '_ {
        let root = self.scanned.root();
        self.scanned.files().iter().filter_map(move |item| {
            let kind = self.scanned.kind(item.entry)?;
            let entry = usize::try_from(item.entry)
                .ok()
                .and_then(|at| self.scanned.entries().get(at))?;
            let path = root.join(&entry.path);
            path.starts_with(&*self.folder).then_some((kind, path))
        })
    }

    /// The files a declaration says are no test files of their own (FX-UI3), by their canonical
    /// paths (the rule by which `Documents` names a file): the group command files the packs of
    /// the registry declare, then the procedure file each DUT profile of the project folder
    /// declares (its own `procedures`; a chain's layers are files of the same folder). Without a
    /// registry the packs declare nothing known here, and a profile is decoded with the
    /// product's unit table.
    fn declared(&self, reader: &mut crate::beside::Reader<'_>) -> HashMap<PathBuf, NotOnItsOwn> {
        declared_of_folder(&self.scanned, &self.folder, &self.registry, reader)
    }

    /// The test files under the project folder in the scan's order, the first `limit` checked
    /// but those a declaration leaves out; `None` when the check was ended before its end.
    fn run(self) -> Option<Made> {
        // One reader for the whole check: a profile chain or an import read for one file is
        // read once.
        let mut reader = self.beside.reader();
        let declared = self.declared(&mut reader);
        let mut paths = Vec::new();
        let mut left = 0usize;
        let mut left_out = Vec::new();
        for (kind, path) in self.files_of_the_folder() {
            if kind != FileKind::Test {
                continue;
            }
            let why = std::fs::canonicalize(&path)
                .ok()
                .and_then(|file| declared.get(&file).copied());
            if let Some(why) = why {
                left_out.push(LeftOut {
                    path: Arc::from(path),
                    why,
                });
            } else if paths.len() < self.limit {
                paths.push(path);
            } else {
                left += 1;
            }
        }
        let mut files = Vec::with_capacity(paths.len());
        let mut watched = HashSet::new();
        let mut unsaved = HashSet::new();
        for path in paths {
            if self.stop.load(Ordering::Relaxed) {
                return None;
            }
            let canonical = std::fs::canonicalize(&path).ok();
            let open = canonical
                .as_ref()
                .and_then(|file| self.open.iter().find(|open| open.file == *file));
            if let Some(file) = canonical {
                watched.insert(file);
            }
            let (text, source) = match open {
                Some(open) => {
                    if open.dirty {
                        unsaved.insert(open.id);
                    }
                    (
                        Arc::clone(&open.text),
                        CheckedText::Editor {
                            document: open.id,
                            revision: open.revision,
                        },
                    )
                }
                None => match read_document(&path) {
                    Ok(document) => (Arc::new(document), CheckedText::Disk),
                    Err(error) => {
                        files.push(CheckedFile {
                            path: Arc::from(path),
                            source: CheckedText::Disk,
                            check: FileCheck::NotRead(error),
                        });
                        continue;
                    }
                },
            };
            let checked =
                check_script(&path, &text, &self.registry, self.dut.as_ref(), &mut reader);
            files.push(CheckedFile {
                path: Arc::from(path),
                source,
                check: FileCheck::Checked {
                    text,
                    findings: checked.findings,
                    layers: Box::new(checked.layers),
                    profile: checked.profile,
                },
            });
        }
        Some(Made {
            report: ProjectCheckReport {
                folder: self.folder,
                key: self.key,
                dut: self.dut,
                files: files.into(),
                limit: self.limit,
                left,
                scan: self.scanned.scan(),
                left_out: left_out.into(),
            },
            watched,
            unsaved,
        })
    }
}

/// The files of the scan `scanned` under `folder` that a declaration says are no test files of
/// their own (FX-UI3), by their canonical paths: the project check's rule, which the project
/// search's references share (package UXR-NAV). See `Job::declared`.
pub(crate) fn declared_of_folder(
    scanned: &ProjectSnapshot,
    folder: &Path,
    registry: &Result<RegistryReady, LayerReason>,
    reader: &mut crate::beside::Reader<'_>,
) -> HashMap<PathBuf, NotOnItsOwn> {
    let mut declared = HashMap::new();
    if let Ok(ready) = registry {
        for file in ready.group_command_files() {
            if let Ok(file) = std::fs::canonicalize(file) {
                declared.entry(file).or_insert(NotOnItsOwn::PackGroupFile);
            }
        }
    }
    let product = hbs_schema::UnitTable::product();
    let units = match registry {
        Ok(ready) => ready.snapshot().registry.units(),
        Err(_) => &product,
    };
    let root = scanned.root();
    let profiles = scanned.files().iter().filter_map(|item| {
        let kind = scanned.kind(item.entry)?;
        let entry = usize::try_from(item.entry)
            .ok()
            .and_then(|at| scanned.entries().get(at))?;
        let path = root.join(&entry.path);
        path.starts_with(folder).then_some((kind, path))
    });
    for (kind, profile) in profiles {
        if kind != FileKind::DutProfile {
            continue;
        }
        let procedures = crate::derived::declared_procedures(&profile, units, reader)
            .and_then(|file| std::fs::canonicalize(file).ok());
        if let Some(file) = procedures {
            declared.entry(file).or_insert(NotOnItsOwn::ProcedureFile);
        }
    }
    declared
}
