//! The project search: 「프로젝트 전체 찾기」 and 「쓰는 곳 찾기」 (contract change UXR-C2,
//! ADR 0071 decision 3; `ux.md` 4.9; package UXR-NAV; `hbs_workspace.md` 27.51).
//!
//! On request, and only then, one search runs on the background executor; a new request or
//! [`ProjectSearch::stop`] ends the one that runs. The result keeps the input generations it
//! was made with and is `낡음` once a file it read, the folder's saved files, the profile or
//! the registry changed (the last two for references only); it is never run again by itself.
//!
//! - **Text.** Every file the explorer lists (the scan's files) is searched for the query as
//!   written: no pattern is read from it, so `.*` is two scalars to find. Case does not matter
//!   unless asked, by the rule of the editor's find bar ([`literal_matches`]). An open document
//!   is searched in the editor's text, any other file in its saved bytes read under the rules
//!   of opening a document; a file that cannot be read so is counted with its reason, never as
//!   a file without a match.
//! - **References.** The name at a caret of a `.hbt` document is bound as the analysis binds
//!   it (`hbs_plan::name_uses`), and every test file the project check checks is bound with the
//!   context's DUT profile; a line is a use when the binding resolves one of its names to the
//!   same declaration. A name of the same letters that resolves elsewhere is no use. A file the
//!   binding could not take, or that has a name it does not resolve, is counted with its reason.
//!
//! Both are bounded by code constants ([`SEARCH_LINES_MAX`], [`SEARCH_FILES_MAX`], and the
//! project check's [`PROJECT_CHECK_FILES_MAX`] for references); what is cut is said.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{AppContext, Context, Entity, EventEmitter, Subscription};
use hbs_files::{FileKind, kind_of};
use hbs_plan::{Declared, NameKind, NameUse, ProfilePlace};
use hbs_text::{Revision, TextDocument};

use crate::analysis::{Freshness, LayerReason, usable};
use crate::beside::{Beside, Reader};
use crate::derived;
use crate::disk::read_document;
use crate::project_check::{
    PROJECT_CHECK_FILES_MAX, ProjectCheckKey, ProjectCheckRefusal, declared_of_folder,
    project_folder, root_of, scanned_of,
};
use crate::registry::{Registries, RegistryEvent, RegistryReady};
use crate::{
    ContextEvent, DocumentEvent, DocumentId, Documents, OpenError, Project, ProjectEvent,
    ProjectSnapshot, ScanState, WorkspaceContext,
};

/// The most lines with a match one search gives ([출발점], package UXR-NAV). The lines past it
/// are not given and [`SearchReport::cut`] says so.
pub const SEARCH_LINES_MAX: usize = 2_000;
/// The most files with a match one search gives ([출발점], package UXR-NAV).
pub const SEARCH_FILES_MAX: usize = 500;

/// The scalar `c` compares as when case does not matter: its lower case when that is one
/// scalar, else `c` itself (`İ` U+0130 lower-cases to the two scalars `i̇` and compares as
/// itself). So a query and its matches have the same number of scalars. The rule of the find
/// bar (`hbs_view_source.md` 3.4 item 2), which the project search shares (`ux.md` 4.9).
fn fold(c: char) -> char {
    let mut lower = c.to_lowercase();
    match (lower.next(), lower.next()) {
        (Some(single), None) => single,
        _ => c,
    }
}

/// The matches of `query` in `text` from byte `from` on, as byte ranges of `text`, in order:
/// the query as written, compared Unicode scalar by Unicode scalar, left to right, the matches
/// not overlapping. Nothing in the query is a pattern. An empty query matches nothing. The
/// text is read once (Knuth, Morris and Pratt over the scalars). `from` must be a scalar
/// boundary of `text`; past the end there is nothing.
pub fn literal_matches<'a>(
    text: &'a str,
    from: usize,
    query: &str,
    case_sensitive: bool,
) -> LiteralMatches<'a> {
    let pattern: Vec<char> = query
        .chars()
        .map(|c| if case_sensitive { c } else { fold(c) })
        .collect();
    let failure = failure(&pattern);
    let at = if text.is_char_boundary(from) {
        from
    } else {
        text.len()
    };
    LiteralMatches {
        text,
        at,
        ring: vec![0; pattern.len()],
        pattern,
        failure,
        case_sensitive,
        read: 0,
        matched: 0,
    }
}

/// For each prefix of `pattern`, the length of its longest proper prefix that is also its
/// suffix (the failure table of Knuth, Morris and Pratt).
fn failure(pattern: &[char]) -> Vec<usize> {
    let mut table = vec![0; pattern.len()];
    let mut length = 0;
    for index in 1..pattern.len() {
        // `length < index`, so both indexes are inside `pattern` and `table`.
        while length > 0 && pattern[index] != pattern[length] {
            length = table[length - 1];
        }
        if pattern[index] == pattern[length] {
            length += 1;
        }
        table[index] = length;
    }
    table
}

/// The matches of one query in one text, found as they are asked for.
pub struct LiteralMatches<'a> {
    text: &'a str,
    /// The byte offset of the next scalar to read; always a scalar boundary.
    at: usize,
    /// The query's scalars, folded when case does not matter.
    pattern: Vec<char>,
    failure: Vec<usize>,
    case_sensitive: bool,
    /// The byte offsets of the last `pattern.len()` scalars read: scalar `n` at `n % len`.
    ring: Vec<usize>,
    /// The number of scalars read.
    read: usize,
    /// The number of the query's scalars that the last scalars read match; below the query's
    /// length between two calls.
    matched: usize,
}

impl Iterator for LiteralMatches<'_> {
    type Item = Range<usize>;

    fn next(&mut self) -> Option<Range<usize>> {
        let length = self.pattern.len();
        if length == 0 {
            return None;
        }
        while let Some(scalar) = self.text[self.at..].chars().next() {
            let offset = self.at;
            self.at += scalar.len_utf8();
            let c = if self.case_sensitive {
                scalar
            } else {
                fold(scalar)
            };
            self.ring[self.read % length] = offset;
            self.read += 1;
            while self.matched > 0 && self.pattern[self.matched] != c {
                self.matched = self.failure[self.matched - 1];
            }
            if self.pattern[self.matched] == c {
                self.matched += 1;
            }
            if self.matched == length {
                // Matches do not overlap: the next one starts after this one's end. The match
                // is the last `length` scalars read, so `read >= length`.
                self.matched = 0;
                let start = self.ring[(self.read - length) % length];
                return Some(start..self.at);
            }
        }
        None
    }
}

/// What one search looks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchQuery {
    /// The query as written, one line and not empty; `case_sensitive` the one option.
    Text {
        query: Arc<str>,
        case_sensitive: bool,
    },
    /// The uses of the name at a caret: its kind and the name as written there.
    References { kind: NameKind, name: Arc<str> },
}

/// Which text of a file the search read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchText {
    /// The text of the open document `document` at `revision` (`편집기의 글`).
    Editor {
        document: DocumentId,
        revision: Revision,
    },
    /// The saved bytes (`디스크의 파일`).
    Disk,
}

/// One line with a match: its number from 1, its text (without its line ending) and the byte
/// ranges of the matches in that text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchLine {
    pub number: u32,
    pub text: Arc<str>,
    pub ranges: Arc<[Range<usize>]>,
}

/// One file with a match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchFile {
    pub path: Arc<Path>,
    /// The path relative to the scanned folder's root, `/` between its parts.
    pub relative: Arc<str>,
    pub source: SearchText,
    pub lines: Arc<[SearchLine]>,
}

/// Why a file was not searched, or not wholly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SkipReason {
    /// It could not be read as a document (too large, not UTF-8, a line too long, the
    /// system's refusal).
    NotRead(OpenError),
    /// References: the binding could not take it (its imports, the registry, the profile, the
    /// pack groups).
    NotBound(LayerReason),
    /// References: it has a name the binding does not resolve, so a use there is not known.
    Unresolved,
}

/// A file the search did not search, or not wholly, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkippedFile {
    pub path: Arc<Path>,
    pub why: SkipReason,
}

/// What one search found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchReport {
    pub query: SearchQuery,
    /// The scanned folder's root.
    pub root: Arc<Path>,
    pub key: ProjectCheckKey,
    /// The files with a match, in the scan's order, each with its lines in order.
    pub files: Arc<[SearchFile]>,
    /// The number of lines of `files`.
    pub lines: usize,
    /// The matches went past [`SEARCH_LINES_MAX`] or [`SEARCH_FILES_MAX`]: more than these.
    pub cut: bool,
    /// The files not searched, or not wholly, with why; in the scan's order.
    pub skipped: Arc<[SkippedFile]>,
    /// References: how many test files the scan lists past [`PROJECT_CHECK_FILES_MAX`].
    pub left: usize,
    /// Whether the scan listed the whole folder.
    pub scan: ScanState,
}

/// Why a search was not started, or found no name to look for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchRefusal {
    /// The folder: none open, scanning, or it could not be listed.
    Folder(ProjectCheckRefusal),
    /// An empty query, or one of more than one line.
    Query,
    /// References: the name at the caret has no uses to find (a type, a verb, a keyword, an
    /// `import` path, no name): `쓸 수 없음(이 이름에는 쓰는 곳 찾기가 없음)`.
    NoName,
    /// References: a role or a `$dut.` value without a DUT profile.
    NeedsProfile,
    /// References: the binding does not resolve the name at the caret (`알 수 없음`).
    Unknown(Arc<str>),
    /// References: the layer the binding needs did not run.
    Unavailable(LayerReason),
}

/// What the search is doing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchPhase {
    Idle,
    /// A search runs for this query (the name is known once the caret's name is bound; until
    /// then `References` holds what the request asked).
    Running(SearchQuery),
    Refused(SearchRefusal),
}

/// The state of the search, immutable: a new value on every change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchSnapshot {
    pub phase: SearchPhase,
    /// The last result; `None` before the first of the open folder.
    pub report: Option<Arc<SearchReport>>,
    /// Of `report`: `Stale` once what it read changed (`ux.md` 3: `현재` / `낡음`).
    pub freshness: Option<Freshness>,
}

/// What the search reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchEvent {
    Changed(Arc<SearchSnapshot>),
}

struct Running {
    number: u64,
    stop: Arc<AtomicBool>,
    changed: HashSet<PathBuf>,
    closed: HashSet<DocumentId>,
}

/// One open document as the search reads it.
struct OpenText {
    file: PathBuf,
    id: DocumentId,
    revision: Revision,
    text: Arc<TextDocument>,
    dirty: bool,
}

/// The project search as a gpui entity (package UXR-NAV). It follows the documents, the
/// project, the registry and the context to say whether its result is current; it searches only
/// when asked.
pub struct ProjectSearch {
    documents: Entity<Documents>,
    project: Entity<Project>,
    registries: Entity<Registries>,
    context: Entity<WorkspaceContext>,
    _events: [Subscription; 4],
    snapshot: Arc<SearchSnapshot>,
    root: Option<Arc<Path>>,
    running: Option<Running>,
    next: u64,
    watched: HashSet<PathBuf>,
    unsaved: HashSet<DocumentId>,
    edited: bool,
    /// What the last result looked for, for [`ProjectSearch::again`]: the text query, or the
    /// declaration whose uses were found.
    last: Option<Work>,
}

impl EventEmitter<SearchEvent> for ProjectSearch {}

impl ProjectSearch {
    pub fn new(
        documents: Entity<Documents>,
        project: Entity<Project>,
        registries: Entity<Registries>,
        context: Entity<WorkspaceContext>,
        cx: &mut Context<Self>,
    ) -> Self {
        let events = [
            cx.subscribe(&documents, |search, _, event: &DocumentEvent, cx| {
                search.document_event(event, cx);
            }),
            cx.subscribe(
                &project,
                |search, _, event: &ProjectEvent, cx| match event {
                    ProjectEvent::Changed(state) => search.folder_changed(state, cx),
                    ProjectEvent::InputsChanged(_) => search.publish(cx),
                },
            ),
            cx.subscribe(&registries, |search, _, _: &RegistryEvent, cx| {
                search.publish(cx);
            }),
            cx.subscribe(&context, |search, _, _: &ContextEvent, cx| {
                search.publish(cx);
            }),
        ];
        let root = root_of(&project.read(cx).state());
        ProjectSearch {
            documents,
            project,
            registries,
            context,
            _events: events,
            snapshot: Arc::new(SearchSnapshot {
                phase: SearchPhase::Idle,
                report: None,
                freshness: None,
            }),
            root,
            running: None,
            next: 1,
            watched: HashSet::new(),
            unsaved: HashSet::new(),
            edited: false,
            last: None,
        }
    }

    /// Runs the search of the last result again (`ux.md` 4.9 [다시 찾기]): the same query, or
    /// the uses of the same declaration. Without a result it is `NoName`.
    pub fn again(&mut self, cx: &mut Context<Self>) -> Result<(), SearchRefusal> {
        match self.last.clone() {
            Some(work) => self.start(work, cx),
            None => {
                self.stop_running();
                self.refuse(SearchRefusal::NoName, cx)
            }
        }
    }

    /// The current state; the same `Arc` until it changes.
    pub fn snapshot(&self) -> Arc<SearchSnapshot> {
        Arc::clone(&self.snapshot)
    }

    /// The values a result's key is compared with: the current ones.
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

    /// Why a search would be refused now by the folder's state; `None` when one would start.
    pub fn refusal(&self, cx: &gpui::App) -> Option<ProjectCheckRefusal> {
        scanned_of(&self.project.read(cx).state()).err()
    }

    /// Searches every file the scan lists for `query` (`ux.md` 4.9 「프로젝트 전체 찾기」),
    /// ending the search that runs. An empty query or one with a line break is refused.
    pub fn find_text(
        &mut self,
        query: &str,
        case_sensitive: bool,
        cx: &mut Context<Self>,
    ) -> Result<(), SearchRefusal> {
        if query.is_empty() || query.contains(['\n', '\r']) {
            self.stop_running();
            return self.refuse(SearchRefusal::Query, cx);
        }
        self.start(
            Work::Text {
                query: Arc::from(query),
                case_sensitive,
            },
            cx,
        )
    }

    /// Finds the uses of the name at `offset` of `text`, the text of the `.hbt` file at `path`
    /// (`ux.md` 4.9 「쓰는 곳 찾기」), ending the search that runs. The name is bound on the
    /// background executor; a caret on no name with uses ends as a refusal there.
    pub fn find_references(
        &mut self,
        path: Arc<Path>,
        text: Arc<TextDocument>,
        offset: usize,
        cx: &mut Context<Self>,
    ) -> Result<(), SearchRefusal> {
        self.start(Work::References { path, text, offset }, cx)
    }

    /// Ends the search that runs: nothing of it is kept, the result before it stays.
    pub fn stop(&mut self, cx: &mut Context<Self>) {
        self.stop_running();
        self.set(SearchPhase::Idle, None, cx);
    }

    fn stop_running(&mut self) {
        if let Some(running) = self.running.take() {
            running.stop.store(true, Ordering::Relaxed);
        }
    }

    fn start(&mut self, work: Work, cx: &mut Context<Self>) -> Result<(), SearchRefusal> {
        self.stop_running();
        let scanned = match scanned_of(&self.project.read(cx).state()) {
            Ok(scanned) => scanned,
            Err(refusal) => return self.refuse(SearchRefusal::Folder(refusal), cx),
        };
        let registry_state = self.registries.read(cx).state();
        let registry = usable(&registry_state).cloned();
        let key = self.now(cx);
        let folder = project_folder(scanned.root(), &registry_state);
        let dut = self.context.read(cx).snapshot().dut.clone();
        let text_search = matches!(work, Work::Text { .. });
        let open = {
            let documents = self.documents.read(cx);
            documents
                .ids()
                .into_iter()
                .filter_map(|id| {
                    let snapshot = documents.snapshot(id)?;
                    if !text_search && kind_of(&snapshot.path) != FileKind::Test {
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
        let phase = match &work {
            Work::Text {
                query,
                case_sensitive,
            } => SearchQuery::Text {
                query: Arc::clone(query),
                case_sensitive: *case_sensitive,
            },
            Work::References { .. } => SearchQuery::References {
                kind: NameKind::Group,
                name: Arc::from(""),
            },
            Work::Target { kind, name, .. } => SearchQuery::References {
                kind: *kind,
                name: Arc::clone(name),
            },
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
            open,
            registry,
            dut,
            beside: Beside::new(key.inputs),
            key,
            work,
        };
        let working = cx.background_spawn(async move { job.run() });
        cx.spawn(async move |this, cx| -> Option<()> {
            let made = working.await;
            this.update(cx, |this, cx| this.finish(number, made, cx))
                .ok()
        })
        .detach();
        self.set(SearchPhase::Running(phase), None, cx);
        Ok(())
    }

    fn refuse(
        &mut self,
        refusal: SearchRefusal,
        cx: &mut Context<Self>,
    ) -> Result<(), SearchRefusal> {
        self.set(SearchPhase::Refused(refusal.clone()), None, cx);
        Err(refusal)
    }

    fn finish(&mut self, number: u64, made: Option<Made>, cx: &mut Context<Self>) {
        let Some(running) = self.running.take_if(|running| running.number == number) else {
            return;
        };
        match made {
            None => self.set(SearchPhase::Idle, None, cx),
            Some(Made::Refused(refusal)) => self.set(SearchPhase::Refused(refusal), None, cx),
            Some(Made::Report {
                report,
                watched,
                unsaved,
                again,
            }) => {
                self.last = Some(again);
                self.edited = running.changed.iter().any(|file| watched.contains(file))
                    || running.closed.iter().any(|id| unsaved.contains(id));
                self.watched = watched;
                self.unsaved = unsaved;
                self.set(SearchPhase::Idle, Some(Some(Arc::from(report))), cx);
            }
        }
    }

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

    fn folder_changed(&mut self, state: &crate::ProjectState, cx: &mut Context<Self>) {
        let root = root_of(state);
        if root == self.root {
            let phase = match &self.snapshot.phase {
                SearchPhase::Refused(SearchRefusal::Folder(_)) => SearchPhase::Idle,
                phase => phase.clone(),
            };
            self.set(phase, None, cx);
            return;
        }
        self.root = root;
        self.stop_running();
        self.last = None;
        self.watched.clear();
        self.unsaved.clear();
        self.edited = false;
        self.set(SearchPhase::Idle, Some(None), cx);
    }

    fn set(
        &mut self,
        phase: SearchPhase,
        report: Option<Option<Arc<SearchReport>>>,
        cx: &mut Context<Self>,
    ) {
        let report = match report {
            Some(report) => report,
            None => self.snapshot.report.clone(),
        };
        self.replace(phase, report, cx);
    }

    fn publish(&mut self, cx: &mut Context<Self>) {
        let phase = self.snapshot.phase.clone();
        let report = self.snapshot.report.clone();
        self.replace(phase, report, cx);
    }

    fn replace(
        &mut self,
        phase: SearchPhase,
        report: Option<Arc<SearchReport>>,
        cx: &mut Context<Self>,
    ) {
        let now = self.now(cx);
        let freshness = report.as_ref().map(|report| {
            // A text search reads no registry and no profile.
            let same = match report.query {
                SearchQuery::Text { .. } => report.key.inputs == now.inputs,
                SearchQuery::References { .. } => report.key == now,
            };
            if !self.edited && same {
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
        self.snapshot = Arc::new(SearchSnapshot {
            phase,
            report,
            freshness,
        });
        cx.emit(SearchEvent::Changed(Arc::clone(&self.snapshot)));
    }
}

/// What one search does.
#[derive(Clone)]
enum Work {
    Text {
        query: Arc<str>,
        case_sensitive: bool,
    },
    References {
        path: Arc<Path>,
        text: Arc<TextDocument>,
        offset: usize,
    },
    /// The uses of a declaration already found (again).
    Target {
        kind: NameKind,
        name: Arc<str>,
        target: Target,
    },
}

/// What one search made.
enum Made {
    Report {
        report: Box<SearchReport>,
        watched: HashSet<PathBuf>,
        unsaved: HashSet<DocumentId>,
        /// What a search again does.
        again: Work,
    },
    Refused(SearchRefusal),
}

/// The declaration a use's references are compared with: a line of a file by the file's
/// canonical path and the declared name, or an item of the DUT profile.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Target {
    Line { path: Arc<Path>, name: String },
    Profile(ProfilePlace),
}

struct Job {
    stop: Arc<AtomicBool>,
    scanned: Arc<ProjectSnapshot>,
    folder: Arc<Path>,
    open: Vec<OpenText>,
    registry: Result<RegistryReady, LayerReason>,
    dut: Option<Arc<Path>>,
    beside: Beside,
    key: ProjectCheckKey,
    work: Work,
}

/// The lines found so far and the limits.
#[derive(Default)]
struct Found {
    files: Vec<SearchFile>,
    lines: usize,
    cut: bool,
    skipped: Vec<SkippedFile>,
    watched: HashSet<PathBuf>,
    unsaved: HashSet<DocumentId>,
}

impl Found {
    /// Adds the lines of one file, cut at the limits.
    fn add(&mut self, path: PathBuf, root: &Path, source: SearchText, mut lines: Vec<SearchLine>) {
        if lines.is_empty() {
            return;
        }
        if self.files.len() >= SEARCH_FILES_MAX {
            self.cut = true;
            return;
        }
        let room = SEARCH_LINES_MAX.saturating_sub(self.lines);
        if lines.len() > room {
            lines.truncate(room);
            self.cut = true;
        }
        if lines.is_empty() {
            return;
        }
        self.lines += lines.len();
        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .components()
            .map(|part| part.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/");
        self.files.push(SearchFile {
            path: Arc::from(path),
            relative: Arc::from(relative),
            source,
            lines: lines.into(),
        });
    }

    fn full(&self) -> bool {
        self.lines >= SEARCH_LINES_MAX || self.files.len() >= SEARCH_FILES_MAX
    }
}

impl Job {
    /// The text of the file at `path`: the open document's, or the saved bytes.
    fn text_of(
        &self,
        path: &Path,
        found: &mut Found,
    ) -> Result<(Arc<TextDocument>, SearchText), OpenError> {
        let canonical = std::fs::canonicalize(path).ok();
        let open = canonical
            .as_ref()
            .and_then(|file| self.open.iter().find(|open| open.file == *file));
        if let Some(file) = canonical {
            found.watched.insert(file);
        }
        match open {
            Some(open) => {
                if open.dirty {
                    found.unsaved.insert(open.id);
                }
                Ok((
                    Arc::clone(&open.text),
                    SearchText::Editor {
                        document: open.id,
                        revision: open.revision,
                    },
                ))
            }
            None => read_document(path).map(|text| (Arc::new(text), SearchText::Disk)),
        }
    }

    /// The scan's files under the root, in its order, with their kinds.
    fn files(&self) -> Vec<(Option<FileKind>, PathBuf)> {
        let root = self.scanned.root();
        self.scanned
            .files()
            .iter()
            .filter_map(|item| {
                let entry = usize::try_from(item.entry)
                    .ok()
                    .and_then(|at| self.scanned.entries().get(at))?;
                Some((self.scanned.kind(item.entry), root.join(&entry.path)))
            })
            .collect()
    }

    fn run(self) -> Option<Made> {
        match &self.work {
            Work::Text {
                query,
                case_sensitive,
            } => self.text(Arc::clone(query), *case_sensitive),
            Work::References { path, text, offset } => {
                let (path, text, offset) = (Arc::clone(path), Arc::clone(text), *offset);
                let ready = match &self.registry {
                    Ok(ready) => ready.clone(),
                    Err(reason) => {
                        return Some(Made::Refused(SearchRefusal::Unavailable(reason.clone())));
                    }
                };
                let mut reader = self.beside.reader();
                match self.target(&ready, &path, &text, offset, &mut reader) {
                    Ok((kind, name, target)) => {
                        self.references(&ready, kind, Arc::from(name.as_str()), target)
                    }
                    Err(refusal) => Some(Made::Refused(refusal)),
                }
            }
            Work::Target { kind, name, target } => {
                let ready = match &self.registry {
                    Ok(ready) => ready.clone(),
                    Err(reason) => {
                        return Some(Made::Refused(SearchRefusal::Unavailable(reason.clone())));
                    }
                };
                self.references(&ready, *kind, Arc::clone(name), target.clone())
            }
        }
    }

    fn report(&self, query: SearchQuery, found: Found, left: usize, again: Work) -> Made {
        Made::Report {
            again,
            report: Box::new(SearchReport {
                query,
                root: Arc::clone(self.scanned.root()),
                key: self.key,
                files: found.files.into(),
                lines: found.lines,
                cut: found.cut,
                skipped: found.skipped.into(),
                left,
                scan: self.scanned.scan(),
            }),
            watched: found.watched,
            unsaved: found.unsaved,
        }
    }

    fn text(&self, query: Arc<str>, case_sensitive: bool) -> Option<Made> {
        let mut found = Found::default();
        let root = Arc::clone(self.scanned.root());
        for (_, path) in self.files() {
            if self.stop.load(Ordering::Relaxed) {
                return None;
            }
            if found.full() {
                found.cut = true;
                break;
            }
            let (text, source) = match self.text_of(&path, &mut found) {
                Ok(read) => read,
                Err(error) => {
                    found.skipped.push(SkippedFile {
                        path: Arc::from(path),
                        why: SkipReason::NotRead(error),
                    });
                    continue;
                }
            };
            let lines = text_lines(&text, &query, case_sensitive);
            found.add(path, &root, source, lines);
        }
        Some(self.report(
            SearchQuery::Text {
                query: Arc::clone(&query),
                case_sensitive,
            },
            found,
            0,
            Work::Text {
                query,
                case_sensitive,
            },
        ))
    }

    fn references(
        &self,
        ready: &RegistryReady,
        kind: NameKind,
        name: Arc<str>,
        target: Target,
    ) -> Option<Made> {
        let ready = ready.clone();
        let mut reader = self.beside.reader();
        // The test files the project check checks.
        let declared = declared_of_folder(&self.scanned, &self.folder, &self.registry, &mut reader);
        let mut paths = Vec::new();
        let mut left = 0usize;
        for (kind, file) in self.files() {
            if kind != Some(FileKind::Test) || !file.starts_with(&*self.folder) {
                continue;
            }
            let why = std::fs::canonicalize(&file)
                .ok()
                .and_then(|canonical| declared.get(&canonical).copied());
            if why.is_some() {
                continue;
            }
            if paths.len() < PROJECT_CHECK_FILES_MAX {
                paths.push(file);
            } else {
                left += 1;
            }
        }
        let mut found = Found::default();
        let root = Arc::clone(self.scanned.root());
        for file in paths {
            if self.stop.load(Ordering::Relaxed) {
                return None;
            }
            if found.full() {
                found.cut = true;
                break;
            }
            let (document, source) = match self.text_of(&file, &mut found) {
                Ok(read) => read,
                Err(error) => {
                    found.skipped.push(SkippedFile {
                        path: Arc::from(file),
                        why: SkipReason::NotRead(error),
                    });
                    continue;
                }
            };
            let path: Arc<Path> = Arc::from(file.as_path());
            match self.uses_in(&ready, &path, &document, &mut reader) {
                Err(reason) => found.skipped.push(SkippedFile {
                    path,
                    why: SkipReason::NotBound(reason),
                }),
                Ok((uses, resolved)) => {
                    let mut lines: Vec<SearchLine> = Vec::new();
                    for (found_use, use_target) in uses.iter().zip(resolved) {
                        if found_use.declaration || use_target.as_ref() != Some(&target) {
                            continue;
                        }
                        add_range(&mut lines, &document, found_use);
                    }
                    if uses
                        .iter()
                        .any(|found_use| found_use.declared == Declared::Unknown)
                    {
                        found.skipped.push(SkippedFile {
                            path: Arc::clone(&path),
                            why: SkipReason::Unresolved,
                        });
                    }
                    found.add(file, &root, source, lines);
                }
            }
        }
        Some(self.report(
            SearchQuery::References {
                kind,
                name: Arc::clone(&name),
            },
            found,
            left,
            Work::Target { kind, name, target },
        ))
    }

    /// The name at `offset` of the document at `path` and the declaration its uses resolve to.
    fn target(
        &self,
        ready: &RegistryReady,
        path: &Arc<Path>,
        text: &Arc<TextDocument>,
        offset: usize,
        reader: &mut Reader<'_>,
    ) -> Result<(NameKind, String, Target), SearchRefusal> {
        let (uses, resolved) = self
            .uses_in(ready, path, text, reader)
            .map_err(SearchRefusal::Unavailable)?;
        let at = uses
            .iter()
            .position(|found| found.range.start <= offset && offset < found.range.end)
            .or_else(|| uses.iter().position(|found| found.range.end == offset))
            .ok_or(SearchRefusal::NoName)?;
        let found = &uses[at];
        if found.kind == NameKind::Import {
            return Err(SearchRefusal::NoName);
        }
        match (&found.declared, resolved.into_iter().nth(at).flatten()) {
            (Declared::NeedsProfile, _) => Err(SearchRefusal::NeedsProfile),
            (Declared::Unknown, _) => Err(SearchRefusal::Unknown(Arc::from(found.name.as_str()))),
            (_, Some(target)) => Ok((found.kind, found.name.clone(), target)),
            (_, None) => Err(SearchRefusal::NoName),
        }
    }

    /// The names of the `.hbt` document at `path` with `text`, bound with the context's
    /// profile, and the target each resolves to (`None` for one without a target).
    fn uses_in(
        &self,
        ready: &RegistryReady,
        path: &Arc<Path>,
        text: &Arc<TextDocument>,
        reader: &mut Reader<'_>,
    ) -> Result<(Vec<NameUse>, Vec<Option<Target>>), LayerReason> {
        let script = hbs_script::parse(text);
        if derived::imports_unreadable(path, &script) {
            return Err(LayerReason::PathNotUnicode);
        }
        let digest = hbs_files::digest(text.as_bytes());
        let registry = &ready.snapshot().registry;
        let closure = derived::closure(path, text, &script, &digest, reader);
        let closed = derived::files_of(closure.as_ref(), text, &script, &digest);
        let read = match self.dut.as_deref() {
            Some(leaf) => Some(
                derived::read_bench(
                    &script,
                    leaf,
                    registry.units(),
                    reader,
                    &mut derived::Inputs::default(),
                )
                .map_err(LayerReason::DutProfileNotLoaded)?,
            ),
            None => None,
        };
        let assembly =
            derived::assembled(&closed, read.as_ref(), ready).map_err(LayerReason::PackGroups)?;
        let uses = assembly.with_input(|input, layers| hbs_plan::name_uses(input, layers, 0));
        let placing = crate::declaration::Placing {
            path,
            text,
            dut: self.dut.as_deref(),
            closure: closure
                .as_ref()
                .map(|closure| closure.paths().into_iter().map(Path::new).collect())
                .unwrap_or_default(),
            assembly: &assembly,
            read: read.as_ref(),
            ready,
        };
        let mut canonical: HashMap<Arc<Path>, Arc<Path>> = HashMap::new();
        let resolved = uses
            .iter()
            .map(|found| match &found.declared {
                Declared::Line { file, name, .. } => {
                    let path = placing.path_of(*file)?;
                    let path = match canonical.get(&path) {
                        Some(known) => Arc::clone(known),
                        None => {
                            let made = reader.canonical(&path).unwrap_or_else(|| Arc::clone(&path));
                            canonical.insert(path, Arc::clone(&made));
                            made
                        }
                    };
                    Some(Target::Line {
                        path,
                        name: name.clone(),
                    })
                }
                Declared::Profile(place) => Some(Target::Profile(place.clone())),
                Declared::File { .. } | Declared::NeedsProfile | Declared::Unknown => None,
            })
            .collect();
        Ok((uses, resolved))
    }
}

/// The lines of `text` with a match of `query`, each with its ranges in the line's text.
fn text_lines(text: &TextDocument, query: &str, case_sensitive: bool) -> Vec<SearchLine> {
    let whole = text.as_str();
    let from = text.bom().map_or(0, |bom| bom.end);
    let lines = text.lines();
    let mut found: Vec<SearchLine> = Vec::new();
    let mut ranges: Vec<Range<usize>> = Vec::new();
    let mut current: Option<usize> = None;
    let flush =
        |current: Option<usize>, ranges: &mut Vec<Range<usize>>, found: &mut Vec<SearchLine>| {
            let Some(index) = current else {
                return;
            };
            let Some(line) = lines.get(index) else {
                return;
            };
            let Some(content) = whole.get(line.content.start..line.content.end) else {
                return;
            };
            let Ok(number) = u32::try_from(index + 1) else {
                return;
            };
            found.push(SearchLine {
                number,
                text: Arc::from(content),
                ranges: std::mem::take(ranges).into(),
            });
        };
    for range in literal_matches(whole, from, query, case_sensitive) {
        let index = lines
            .partition_point(|line| line.content.start <= range.start)
            .saturating_sub(1);
        let Some(line) = lines.get(index) else {
            continue;
        };
        // A query is one line, so a match lies in one line's content.
        if range.end > line.content.end {
            continue;
        }
        if current != Some(index) {
            flush(current, &mut ranges, &mut found);
            current = Some(index);
        }
        ranges.push(range.start - line.content.start..range.end - line.content.start);
    }
    flush(current, &mut ranges, &mut found);
    found
}

/// Adds the range of `found` to its line in `lines` (lines in order, as the uses are).
fn add_range(lines: &mut Vec<SearchLine>, text: &TextDocument, found: &NameUse) {
    let all = text.lines();
    let Some(index) = all.iter().position(|line| line.id == found.line) else {
        return;
    };
    let line = &all[index];
    let Some(content) = text.as_str().get(line.content.start..line.content.end) else {
        return;
    };
    let range = found.range.start.saturating_sub(line.content.start)
        ..found.range.end.saturating_sub(line.content.start);
    let Ok(number) = u32::try_from(index + 1) else {
        return;
    };
    match lines.last_mut() {
        Some(last) if last.number == number => {
            let mut ranges = last.ranges.to_vec();
            ranges.push(range);
            last.ranges = ranges.into();
        }
        _ => lines.push(SearchLine {
            number,
            text: Arc::from(content),
            ranges: Arc::from([range]),
        }),
    }
}
