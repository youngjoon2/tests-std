//! The registry supply of the workspace (contract 27 row b; S2-CG plan 4.2 "registry supply",
//! 4.3 items 15 to 17; `hbs_workspace.md` 27.30).
//!
//! `Registries` finds the pack places of the open folder, loads them through
//! `hbs_files::load_registry`, builds the registry with `hbs_catalog::Registry::build` and
//! publishes it as a snapshot with a generation this service gives. This crate holds no rule
//! of its own about what a pack or a type is.
//!
//! The finding, reading, loading and building of one registry (`build`) blocks and runs on
//! the gpui background executor; the service places the result on the foreground.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{AppContext, Context, Entity, EventEmitter, Subscription};
use hbs_bench::Project as ProjectValue;
use hbs_catalog::{
    CommandId, CommandKind, CommandOrigin, Generation, GroupFilePart, Registry, RegistrySnapshot,
};
use hbs_files::{
    FindProjectError, PROJECT_FILE, PackPlaces, TomlError, find_project, load_registry, parse_toml,
    project_pack_place, registry_content_digest,
};
use hbs_schema::{Diagnostic, Digest, TypeName, UnitTable};
use hbs_script::Script;
use hbs_text::TextDocument;

use crate::disk::io_failure;
use crate::{DocumentEvent, Documents, IoFailure, Project, ProjectEvent, ProjectState};

/// The pack places the app knows without a folder. The app reads the product place only: the
/// user place is not read until S3-GW2 (S2-C plan OD-62 (a), S3-C decisions 6.3; the command
/// line reads it since S3-CS) and the registry says so with its problem `PlaceNotRead { User }`.
/// The project place comes from the open folder.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackPlaceInputs {
    /// `<install>\packs` (`hbs_files::app_places`, `AppPlaces::product_packs`).
    pub product: Arc<Path>,
    user: Option<Arc<Path>>,
    trust_root: Option<Result<crate::StoreRoot, crate::StoreError>>,
}

impl PackPlaceInputs {
    /// The places of a load with the product place `product`.
    pub fn new(product: Arc<Path>) -> PackPlaceInputs {
        PackPlaceInputs {
            product,
            user: None,
            trust_root: None,
        }
    }
}

impl PackPlaceInputs {
    pub fn with_user(mut self, user: Arc<Path>) -> Self {
        self.user = Some(user);
        self
    }
    pub fn user(&self) -> Option<&Arc<Path>> {
        self.user.as_ref()
    }
    pub fn with_trust_root(mut self, root: Result<crate::StoreRoot, crate::StoreError>) -> Self {
        self.trust_root = Some(root);
        self
    }
    pub fn trust_root(&self) -> Option<&Result<crate::StoreRoot, crate::StoreError>> {
        self.trust_root.as_ref()
    }
}

/// The findings of a decoder about one file, with the file's text so that a consumer can show
/// the excerpt of each (`hbs_workspace::excerpt`, `hbs_files.md` 16).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileFindings {
    pub path: Arc<Path>,
    /// In the decoder's order. Their ranges are ranges of `text`.
    pub diagnostics: Arc<[Diagnostic]>,
    pub text: Arc<str>,
}

/// Why the project file `hbstudio.toml` that was found cannot be used.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectFileProblem {
    /// The file is there and could not be read.
    Unreadable(IoFailure),
    /// The bytes are no TOML document (`hbs_files::parse_toml`, with its excerpt).
    NotToml(TomlError),
    /// The decoder of contract 23 (`hbs_bench::decode_project`) gave findings with an error.
    Decode(FileFindings),
}

/// What was found of the project file for the open folder.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectFileState {
    /// No folder is open: the registry holds the product place only.
    NoFolder,
    /// No folder from the open folder up to the root holds `hbstudio.toml`
    /// (`hbs_files::find_project` answered `None`): a value, not an error. No project place, no
    /// pins.
    NotFound,
    /// `hbs_files::find_project` could not look: the answer is not known.
    SearchFailed(FindProjectError),
    /// `hbstudio.toml` was read and decoded. The findings are the decoder's that are no error
    /// (none is a value); `path` is the file's.
    Read(FileFindings),
    /// `hbstudio.toml` at `path` is there and cannot be used.
    Problem {
        path: Arc<Path>,
        problem: ProjectFileProblem,
    },
}

/// The command file of one group command of a selected pack, parsed: the lines contract 25
/// expands for a `call` of that command (`hbs_plan::PlanInput::pack_groups`, S2-C decisions
/// 29 item 2). The registry holds the command's definition only; the file stays the one source
/// of its lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackGroupFile {
    /// The command's id, as the registry holds it.
    pub id: CommandId,
    /// The file as the manifest lists it.
    pub file: Arc<str>,
    pub document: Arc<TextDocument>,
    pub script: Arc<Script>,
    pub digest: Digest,
}

/// One published registry: the snapshot, what was found of the project file, and the command
/// files of the pack groups it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistryReady {
    snapshot: RegistrySnapshot,
    project_file: ProjectFileState,
    pack_groups: Arc<[PackGroupFile]>,
}

impl RegistryReady {
    /// A published registry of these parts. The service makes them; a test of a consumer may
    /// make one by hand.
    pub fn new(
        snapshot: RegistrySnapshot,
        project_file: ProjectFileState,
        pack_groups: Arc<[PackGroupFile]>,
    ) -> RegistryReady {
        RegistryReady {
            snapshot,
            project_file,
            pack_groups,
        }
    }

    /// The registry with the generation this service gave it.
    pub fn snapshot(&self) -> &RegistrySnapshot {
        &self.snapshot
    }

    pub fn project_file(&self) -> &ProjectFileState {
        &self.project_file
    }

    /// The command files of the group commands of selected packs, in the registry's command
    /// order.
    pub fn pack_groups(&self) -> &Arc<[PackGroupFile]> {
        &self.pack_groups
    }
}

/// The state of the registry supply.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryState {
    /// A load runs. `previous` is the registry published last, if any.
    Loading { previous: Option<RegistryReady> },
    /// The registry published last; no load runs.
    Ready(RegistryReady),
}

/// What the registry supply reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryEvent {
    /// The state changed; this is the new one.
    Changed(Arc<RegistryState>),
}

/// The registry supply as a gpui entity (S2-CG plan G-10).
pub struct Registries {
    places: PackPlaceInputs,
    /// The project and the documents whose events this service follows, held as long as it
    /// lives.
    _project: Entity<Project>,
    documents: Entity<Documents>,
    /// The subscriptions to their events (27.30 item 8).
    _events: [Subscription; 2],
    state: Arc<RegistryState>,
    /// The registry published last.
    published: Option<RegistryReady>,
    /// The generation given last; 0 before the first publication.
    generation: u64,
    /// The root of the open folder as the project's last state names it (`Scanning`, `Ready`,
    /// `Failed`); `None` with no folder.
    root: Option<Arc<Path>>,
    /// The generation of the project snapshot of the last `Ready` this service built for: a new
    /// snapshot of the same scan (an index, the unsaved entries) builds nothing (27.30 item 8).
    scan: Option<u64>,
    /// A build runs. There is at most one (27.30 item 7).
    running: bool,
    /// A build starts when the running one has ended: the requests made while it ran, merged
    /// into one.
    waiting: bool,
    /// The files whose `Saved` builds again, as canonical paths (the paths of `Documents`).
    watched: Watched,
}

/// The canonical paths the last build found: the project file and the pack places it read.
#[derive(Clone, Debug, Default)]
struct Watched {
    project_file: Option<PathBuf>,
    places: Vec<PathBuf>,
}

impl Watched {
    /// Whether `file` (a canonical path) is the project file or a file under a pack place.
    fn holds(&self, file: &Path) -> bool {
        self.project_file.as_deref() == Some(file)
            || self
                .places
                .iter()
                .any(|place| file.starts_with(place) && file != place)
    }
}

impl EventEmitter<RegistryEvent> for Registries {}

impl Registries {
    /// The supply over the product place of `places` and the folder `project` has open. It
    /// follows the events of `project` (a folder opened, closed or rescanned) and of `documents`
    /// (a `Saved` of `hbstudio.toml` or of a file under a pack place), and starts the first
    /// build at once: the state is `Loading { previous: None }` until it ends.
    pub fn new(
        places: PackPlaceInputs,
        project: Entity<Project>,
        documents: Entity<Documents>,
        cx: &mut Context<Self>,
    ) -> Self {
        let events = [
            cx.subscribe(&project, |registries, _, event: &ProjectEvent, cx| {
                registries.project_event(event, cx);
            }),
            cx.subscribe(&documents, |registries, _, event: &DocumentEvent, cx| {
                registries.document_event(event, cx);
            }),
        ];
        let state = project.read(cx).state();
        let mut registries = Registries {
            places,
            _project: project,
            documents,
            _events: events,
            state: Arc::new(RegistryState::Loading { previous: None }),
            published: None,
            generation: 0,
            root: root_of(&state),
            scan: match &*state {
                ProjectState::Ready(snapshot) => Some(snapshot.generation()),
                ProjectState::NoFolder
                | ProjectState::Scanning { .. }
                | ProjectState::Failed { .. } => None,
            },
            running: false,
            waiting: false,
            watched: Watched::default(),
        };
        registries.start(cx);
        registries
    }

    /// The current state; the same `Arc` until the next `RegistryEvent::Changed`.
    pub fn state(&self) -> Arc<RegistryState> {
        Arc::clone(&self.state)
    }

    /// Loads the registry again. While a build runs, it starts when that one has ended, and
    /// requests made meanwhile are one.
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.request(cx);
    }

    /// A folder opened, closed or scanned builds again (27.30 item 8): a state `NoFolder`, a
    /// `Failed`, or a `Ready` of another scan than the one built for. `Scanning` builds
    /// nothing; it names the root, which the result of a running build is checked against.
    fn project_event(&mut self, event: &ProjectEvent, cx: &mut Context<Self>) {
        let ProjectEvent::Changed(state) = event else {
            return;
        };
        self.root = root_of(state);
        let build = match &**state {
            ProjectState::Ready(snapshot) => {
                let other = self.scan != Some(snapshot.generation());
                self.scan = Some(snapshot.generation());
                other
            }
            ProjectState::NoFolder | ProjectState::Failed { .. } => {
                self.scan = None;
                true
            }
            ProjectState::Scanning { .. } => false,
        };
        if build {
            self.request(cx);
        }
    }

    /// A `Saved` of the project file or of a file under a pack place builds again (27.30 item
    /// 8). The file is compared by its canonical path.
    fn document_event(&mut self, event: &DocumentEvent, cx: &mut Context<Self>) {
        let DocumentEvent::Saved { id, .. } = event else {
            return;
        };
        let watched = self
            .documents
            .read(cx)
            .file(*id)
            .is_some_and(|file| self.watched.holds(file));
        if watched {
            self.request(cx);
        }
    }

    fn request(&mut self, cx: &mut Context<Self>) {
        if self.running {
            self.waiting = true;
        } else {
            self.start(cx);
        }
    }

    /// Starts a build of the open folder on the background executor. The state becomes
    /// `Loading` with the registry published last, unless it is `Loading` already (a build
    /// whose result was not placed published nothing).
    fn start(&mut self, cx: &mut Context<Self>) {
        self.running = true;
        if !matches!(*self.state, RegistryState::Loading { .. }) {
            self.set_state(
                RegistryState::Loading {
                    previous: self.published.clone(),
                },
                cx,
            );
        }
        let root = self.root.clone();
        let product = Arc::clone(&self.places.product);
        // Only a build publishes, and one runs at a time: what is published now is what its
        // result is compared with when it ends. The comparison reads the project file's text,
        // so it is made on the background executor too.
        let published = self.published.clone();
        let building = cx.background_spawn({
            let root = root.clone();
            async move { build(root.as_deref(), &product, published.as_ref()) }
        });
        // `update` answers `None` when the service was released before the build ended.
        cx.spawn(async move |this, cx| -> Option<()> {
            let built = building.await;
            this.update(cx, |registries, cx| registries.finish(root, built, cx))
                .ok()
        })
        .detach();
    }

    /// Places what a build of `root` gave (27.30 items 6, 7). When the folder changed while it
    /// ran, nothing is placed (G-10): the state stays `Loading` and the build of the new folder
    /// follows. A content, a project file and problems equal to the published ones give no new
    /// generation and no new value: the state is `Ready` with the published registry again.
    fn finish(&mut self, root: Option<Arc<Path>>, built: Built, cx: &mut Context<Self>) {
        self.running = false;
        if root == self.root {
            self.watched = built.watched;
            let unchanged = self.published.as_ref().filter(|_| built.unchanged);
            let ready = match unchanged {
                Some(published) => published.clone(),
                None => {
                    self.generation += 1;
                    RegistryReady::new(
                        RegistrySnapshot {
                            generation: Generation(self.generation),
                            content: built.content,
                            registry: Arc::new(built.registry),
                        },
                        built.project_file,
                        built.pack_groups.into(),
                    )
                }
            };
            self.published = Some(ready.clone());
            self.set_state(RegistryState::Ready(ready), cx);
        }
        if std::mem::take(&mut self.waiting) {
            self.start(cx);
        }
    }

    fn set_state(&mut self, state: RegistryState, cx: &mut Context<Self>) {
        self.state = Arc::new(state);
        cx.emit(RegistryEvent::Changed(Arc::clone(&self.state)));
    }
}

/// The root of the open folder a project state names.
fn root_of(state: &ProjectState) -> Option<Arc<Path>> {
    match state {
        ProjectState::NoFolder => None,
        ProjectState::Scanning { root, .. } | ProjectState::Failed { root, .. } => {
            Some(Arc::clone(root))
        }
        ProjectState::Ready(snapshot) => Some(Arc::clone(snapshot.root())),
    }
}

/// What one build gave.
struct Built {
    project_file: ProjectFileState,
    registry: Registry,
    content: Digest,
    pack_groups: Vec<PackGroupFile>,
    watched: Watched,
    /// The content, the project file and the registry's problems are those of the registry
    /// published when the build started (27.30 item 6).
    unchanged: bool,
}

/// Builds the registry of the open folder `root` (`None`: no folder) over the product place
/// `product` (27.30 items 1 to 6, 9), and compares it with the registry `published` last.
/// Blocking: it reads the disk.
fn build(root: Option<&Path>, product: &Path, published: Option<&RegistryReady>) -> Built {
    // `find_project` looks from the folder of the path it is given upwards; a path inside the
    // root makes the root the first folder it looks at (27.30 item 1: the root or an
    // ancestor).
    let (project_file, project, folder) =
        match root.map(|root| find_project(&root.join(PROJECT_FILE))) {
            None => (ProjectFileState::NoFolder, None, None),
            Some(Ok(None)) => (ProjectFileState::NotFound, None, None),
            Some(Err(error)) => (ProjectFileState::SearchFailed(error), None, None),
            Some(Ok(Some(folder))) => {
                let (state, project) = read_project_file(&folder.join(PROJECT_FILE));
                (state, project, Some(folder))
            }
        };
    // The project place is given only for a project file that can be used, and only when that
    // folder is there (27.30 items 2, 3).
    let project_place = match (&project, &folder) {
        (Some(_), Some(folder)) => {
            let place = project_pack_place(folder);
            match fs::metadata(&place) {
                Err(error) if error.kind() == ErrorKind::NotFound => None,
                // Another failure, or an entry that is no folder, is the loader's to report:
                // the place is given and its problem is in the registry.
                Ok(_) | Err(_) => Some(place),
            }
        }
        _ => None,
    };
    // No user place: the app does not read it before S3-GW2 (S3-C decisions 6.3), and the
    // loader says so (`PlaceNotRead { User }`, `hbs_files.md` 29.1).
    let places = PackPlaces {
        product: Some(product.to_path_buf()),
        user: None,
        project: project_place.clone(),
    };
    let parts = load_registry(&places, project.as_ref(), &[]);
    // The command files of the pack groups, kept before the parts are built (27.30 item 9).
    let group_files: Vec<GroupFilePart> = parts
        .packs
        .iter()
        .flat_map(|pack| pack.groups.iter().cloned())
        .collect();
    let registry = Registry::build(parts, UnitTable::product());
    let selected: Vec<(TypeName, String, Digest)> = registry
        .packs()
        .iter()
        .filter(|pack| pack.selected)
        .map(|pack| (pack.id.clone(), pack.version.clone(), pack.digest.clone()))
        .collect();
    let content = registry_content_digest(&selected, registry.pins());
    let pack_groups = registry
        .commands()
        .iter()
        .filter(|command| {
            matches!(command.kind, CommandKind::Group)
                && matches!(command.origin, CommandOrigin::Pack(_))
        })
        .filter_map(|command| {
            let part = group_files.iter().find(|part| part.id == command.id)?;
            pack_group_file(part)
        })
        .collect();
    // A path that cannot be made canonical is no file a document is bound to, so no `Saved`
    // could match it.
    let canonical = |path: &Path| fs::canonicalize(path).ok();
    let watched = Watched {
        project_file: folder
            .as_deref()
            .and_then(|folder| canonical(&folder.join(PROJECT_FILE))),
        places: std::iter::once(product)
            .chain(project_place.as_deref())
            .filter_map(canonical)
            .collect(),
    };
    // A build whose problems differ is a new value too (S2-CG decisions 28 item 1, the contract
    // change of package S2-G11): a pack's manifest broken in a new way shows its new problem.
    let unchanged = published.is_some_and(|published| {
        published.snapshot.content == content
            && published.project_file == project_file
            && published.snapshot.registry.problems() == registry.problems()
    });
    Built {
        project_file,
        registry,
        content,
        pack_groups,
        watched,
        unchanged,
    }
}

/// What the project file at `path` is (27.30 item 3), and its value when it can be used.
fn read_project_file(path: &Path) -> (ProjectFileState, Option<ProjectValue>) {
    let at: Arc<Path> = Arc::from(path);
    let problem = |problem: ProjectFileProblem| ProjectFileState::Problem {
        path: Arc::clone(&at),
        problem,
    };
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => {
            return (
                problem(ProjectFileProblem::Unreadable(io_failure(&error))),
                None,
            );
        }
    };
    let tree = match parse_toml(&bytes) {
        Ok(tree) => tree,
        Err(error) => return (problem(ProjectFileProblem::NotToml(error)), None),
    };
    // `parse_toml` took the bytes as UTF-8, so the text is all of them.
    let text: Arc<str> = Arc::from(String::from_utf8_lossy(&bytes).as_ref());
    let decoded = hbs_bench::decode_project(&tree);
    let findings = FileFindings {
        path: Arc::clone(&at),
        diagnostics: decoded.diagnostics.into(),
        text,
    };
    match decoded.value {
        Some(project) => (ProjectFileState::Read(findings), Some(project)),
        None => (problem(ProjectFileProblem::Decode(findings)), None),
    }
}

/// The command file of a pack group, parsed (27.30 item 9). Its text is a `String`, so it is
/// UTF-8 and the document is always made.
fn pack_group_file(part: &GroupFilePart) -> Option<PackGroupFile> {
    let document = TextDocument::parse(part.text.as_bytes()).ok()?;
    let script = hbs_script::parse(&document);
    Some(PackGroupFile {
        id: part.id.clone(),
        file: Arc::from(part.file.as_str()),
        document: Arc::new(document),
        script: Arc::new(script),
        digest: part.digest.clone(),
    })
}
