//! The open folder and its scan (contract 27; S2-CG plan 4.2 "project", 4.3 items 7 to 14;
//! `hbs_workspace.md` 27.4).
//!
//! [`ProjectSnapshot::new`] checks the contract order of the entries and builds the file list
//! once. The entity [`Project`] holds the open folder, scans it on the background executor one
//! scan at a time (the walk is `scan.rs`), and follows the events of `Documents` for the input
//! generation and the rescans after a created document.
//!
//! Contract 27 row a2 adds the file kinds, the test index and the entries with unsaved edits
//! to the snapshot (`hbs_workspace.md` 27.16). A snapshot `new` builds has every test file
//! `NotIndexed` and no unsaved entry. The service indexes the test files of each scan before it
//! places the snapshot, indexes a test file again after a `Saved` of its document, and follows
//! the documents with unsaved edits (package S2-G3b; the index is `index.rs`).

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{self, AtomicBool};

use gpui::{AppContext, Context, Entity, EventEmitter, Subscription};
use hbs_files::{FileKind, kind_of};

use crate::index::{IndexTable, Indexed, ScanFiles, index_file};
use crate::scan::{self, Walked};
use crate::{DocumentEvent, DocumentId, Documents, IoFailure, OpenError};

/// The bounds of one scan (S2-CG plan OD-23, [ours]). They are code constants, not settings
/// (ST-3, RS-5); tests pass small values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScanLimits {
    /// The most entries one scan lists. One more stops the scan: `ScanState::Truncated`.
    pub entries: usize,
    /// The deepest folder a scan enters. A folder at this depth is listed with
    /// `EntryIssue::TooDeep` and not entered.
    pub depth: u16,
}

impl ScanLimits {
    /// The bounds of the product: 50 000 entries, depth 64.
    pub const PRODUCT: ScanLimits = ScanLimits {
        entries: 50_000,
        depth: 64,
    };
}

/// What an entry of the folder is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EntryKind {
    Folder,
    /// A reparse point that names another place (a junction or a symbolic link, to a folder
    /// or to a file). Listed, never followed.
    Link,
    File,
}

/// Why an entry is listed without all it could hold. The entry stays in the list (AGENTS
/// 2.2: what is not known is shown, not dropped).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryIssue {
    /// The folder could not be listed.
    Unreadable(IoFailure),
    /// The folder is at the depth bound `limit` and was not entered.
    TooDeep { limit: u16 },
}

/// One entry of a scan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectEntry {
    /// Relative to the snapshot's root: `depth + 1` plain name segments.
    pub path: Arc<Path>,
    /// 0 for an entry directly in the root.
    pub depth: u16,
    pub kind: EntryKind,
    pub issue: Option<EntryIssue>,
}

/// Whether a scan listed the whole folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScanState {
    Complete,
    /// The scan stopped at `limit` entries; the list is not the whole folder.
    Truncated {
        limit: usize,
    },
}

/// One file of a snapshot as a finder lists it (S2-CG plan 4.3 item 14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileListItem {
    /// The index of the file's entry in `ProjectSnapshot::entries`.
    pub entry: u32,
    /// The file name (the last segment), as Unicode text; a segment that is not Unicode shows
    /// U+FFFD where it is not.
    pub name: Arc<str>,
    /// The folder of the file relative to the root, segments joined with `/`; empty for a
    /// file directly in the root.
    pub folder: Arc<str>,
}

/// Why `ProjectSnapshot::new` refused its entries. `index` is the first entry found wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SnapshotError {
    /// The path is empty, not relative, or holds a segment that is not a plain name (a root,
    /// a drive, `.` or `..`).
    Path { index: usize },
    /// The depth is not the number of segments less one, or the entry is not inside the folder
    /// it follows: its folder must be the last entered folder listed before it (an entry
    /// directly after a file, a link or a folder with an issue cannot be deeper than it).
    Depth { index: usize },
    /// The entry does not come after the entry before it in its folder: folders, then links,
    /// then files, and in each group by name (`hbs_workspace.md` 27.4).
    Order { index: usize },
    /// More entries than a `u32` index names.
    TooMany,
}

/// The tags of one test in the test index (contract 27 row a2, `hbs_workspace.md` 27.16).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tags {
    /// The names of the test's `tags` lines, as written and in line order; empty for a test
    /// without a `tags` line.
    Known(Arc<[Arc<str>]>),
    /// A line inside the test could not be typed by the parser (`Broken` or `Uninterpreted`),
    /// so a `tags` line may be among them: the tags are not known. Never shown as "no tags".
    Unknown,
}

/// One test of a test file, as the index names it (contract 27 row a2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestEntry {
    /// How design 6.7 names the test inside its file.
    pub key: TestKey,
    /// The title of its `test` line, as the parser gives it.
    pub title: Arc<str>,
    pub tags: Tags,
}

/// What the test index knows of one entry (contract 27 row a2; S2-CG plan 4.3 item 12,
/// OD-30). It is made from the saved bytes of the file, never from an open document's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileIndex {
    /// The entry is not a file of kind `FileKind::Test` (a folder, a link, another file).
    NotATest,
    /// A test file whose saved bytes have not been read into the index yet.
    NotIndexed,
    /// The tests the parser could name, in line order.
    Tests(Arc<[TestEntry]>),
    /// The saved bytes could not be read under the open rules (`hbs_workspace.md` 3.1, 27.18).
    Unreadable(OpenError),
}

/// One scan of a folder: its entries in the contract order and the files a finder lists, and
/// from contract 27 row a2 the test index and the entries with unsaved edits. Immutable; built
/// off the foreground and shared as an `Arc`.
///
/// The fields are private so that a later contract row can add to the snapshot (S2-CG plan
/// G-14). The entries and the file list are shared between the snapshots of one scan, so a
/// snapshot whose index or unsaved entries changed is cheap to make (27.16 item 9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectSnapshot {
    root: Arc<Path>,
    generation: u64,
    entries: Arc<[ProjectEntry]>,
    scan: ScanState,
    files: Arc<[FileListItem]>,
    /// One per entry, in entry order.
    index: IndexTable,
    /// Entry numbers, ascending, each once.
    unsaved: Arc<[u32]>,
}

impl ProjectSnapshot {
    /// A snapshot of `entries` under `root`, after checking that they are in the contract
    /// order (`hbs_workspace.md` 27.4). The file list is built here, once. Every test file is
    /// `FileIndex::NotIndexed`, every other entry `NotATest`, and no entry is unsaved
    /// (27.16): the index and the unsaved entries are the project service's (package S2-G3b).
    pub fn new(
        root: Arc<Path>,
        generation: u64,
        entries: Vec<ProjectEntry>,
        scan: ScanState,
    ) -> Result<ProjectSnapshot, SnapshotError> {
        if u32::try_from(entries.len()).is_err() {
            return Err(SnapshotError::TooMany);
        }
        let files = check_order(&entries)?;
        let index: Vec<FileIndex> = entries
            .iter()
            .map(|entry| match entry_kind(entry) {
                FileKind::Test => FileIndex::NotIndexed,
                _ => FileIndex::NotATest,
            })
            .collect();
        Ok(ProjectSnapshot {
            root,
            generation,
            entries: entries.into(),
            scan,
            files,
            index: IndexTable::new(&index),
            unsaved: Arc::from([]),
        })
    }

    /// The same scan with `index` as its test index (crate-internal: the walk and the project
    /// service place the index they built).
    pub(crate) fn with_index(&self, index: IndexTable) -> ProjectSnapshot {
        ProjectSnapshot {
            index,
            ..self.clone()
        }
    }

    /// The same scan with `unsaved` as its entries with unsaved edits.
    pub(crate) fn with_unsaved(&self, unsaved: Arc<[u32]>) -> ProjectSnapshot {
        ProjectSnapshot {
            unsaved,
            ..self.clone()
        }
    }

    /// The test index as a table, to make a changed one from.
    pub(crate) fn index_table(&self) -> &IndexTable {
        &self.index
    }

    /// The folder that was scanned.
    pub fn root(&self) -> &Arc<Path> {
        &self.root
    }

    /// The number of the scan that made this snapshot, from its `Project`.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Every listed entry, in the contract order.
    pub fn entries(&self) -> &[ProjectEntry] {
        &self.entries
    }

    /// Whether the entries are the whole folder.
    pub fn scan(&self) -> ScanState {
        self.scan
    }

    /// Every `File` entry, in entry order: what a finder lists.
    pub fn files(&self) -> &Arc<[FileListItem]> {
        &self.files
    }

    /// The kind of entry `entry` (contract 27 row a2, 27.16): `hbs_files::kind_of` of its path
    /// for a `File` entry, `FileKind::Other` for a folder and a link. `None` when the snapshot
    /// has no such entry.
    pub fn kind(&self, entry: u32) -> Option<FileKind> {
        self.entry(entry).map(entry_kind)
    }

    /// What the test index knows of entry `entry` (contract 27 row a2, 27.16). `None` when the
    /// snapshot has no such entry.
    pub fn index(&self, entry: u32) -> Option<&FileIndex> {
        self.index.get(usize::try_from(entry).ok()?)
    }

    /// The 1-based number of the `test` line of the test at `test` in entry `entry`'s index (the
    /// order of its `FileIndex::Tests` value), in the saved bytes the index was read from: the
    /// line of the test an explorer test row names (package AIC-F, `list_tests` of contract 59).
    /// `None` when the entry's index holds no such test.
    pub fn test_line(&self, entry: u32, test: usize) -> Option<std::num::NonZeroU32> {
        let lines = self.index.lines(usize::try_from(entry).ok()?)?;
        lines.get(test).copied().flatten()
    }

    /// The digest of the saved bytes the test index read entry `entry`'s tests from (package
    /// UXR-TEST, `ux.md` 2.1.3 「테스트 행의 마지막 판정」: the freshness of a test row's last
    /// verdict holds it against the record's input digest). `None` when the entry's index holds
    /// no tests yet, or could not read them: then the two cannot be compared.
    pub fn saved_digest(&self, entry: u32) -> Option<&hbs_schema::Digest> {
        self.index
            .slot(usize::try_from(entry).ok()?)?
            .digest
            .as_ref()
    }

    /// Group declarations in the saved script, in source order. The index state
    /// distinguishes an unreadable or pending file from an indexed empty file.
    pub fn groups(&self, entry: u32) -> &[(Arc<str>, hbs_text::LineId)] {
        self.index.groups(entry as usize)
    }

    /// Resolved declarations from the same scan, with the analysis refusal when unreadable.
    pub fn profile(&self, entry: u32) -> Option<&crate::ProjectProfile> {
        self.index.slot(entry as usize)?.profile.as_deref()
    }

    /// What the suite file of entry `entry` declares, from its saved bytes as the scan read them,
    /// or why it could not be read (ADR 0058). `None` for any other entry.
    pub fn suite(&self, entry: u32) -> Option<&crate::ProjectSuite> {
        self.index.slot(entry as usize)?.suite.as_deref()
    }
    /// The entries that are open documents with unsaved edits, ascending (contract 27 row a2,
    /// 27.16). Their index rows are of the saved bytes, not of the text the user sees.
    pub fn unsaved(&self) -> &[u32] {
        &self.unsaved
    }

    fn entry(&self, entry: u32) -> Option<&ProjectEntry> {
        self.entries.get(usize::try_from(entry).ok()?)
    }
}

/// The kind of an entry: the file name's for a file, `Other` for a folder and a link (a link is
/// never followed, so what it names is not known).
fn entry_kind(entry: &ProjectEntry) -> FileKind {
    match entry.kind {
        EntryKind::File => kind_of(&entry.path),
        EntryKind::Folder | EntryKind::Link => FileKind::Other,
    }
}

/// The order of two entries of one folder: folders, then links, then files; in each group the
/// names compared as lower-cased Unicode scalar values (`char::to_lowercase` of each scalar of
/// the name, a segment that is not Unicode read with U+FFFD), and equal ones by the name's
/// encoded bytes ([ours], S2-CG plan 4.3 item 7). Two entries of one folder are never `Equal`
/// unless they have the same kind and the same name.
pub(crate) fn sibling_order(a: (EntryKind, &OsStr), b: (EntryKind, &OsStr)) -> Ordering {
    let rank = |kind: EntryKind| match kind {
        EntryKind::Folder => 0,
        EntryKind::Link => 1,
        EntryKind::File => 2,
    };
    let lower = |name: &OsStr| -> Vec<char> {
        name.to_string_lossy()
            .chars()
            .flat_map(char::to_lowercase)
            .collect()
    };
    rank(a.0)
        .cmp(&rank(b.0))
        .then_with(|| lower(a.1).cmp(&lower(b.1)))
        .then_with(|| a.1.as_encoded_bytes().cmp(b.1.as_encoded_bytes()))
}

/// The plain name segments of a relative path, or `None` when it has another component or
/// none.
fn segments(path: &Path) -> Option<Vec<&OsStr>> {
    let mut names = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(name) => names.push(name),
            _ => return None,
        }
    }
    (!names.is_empty()).then_some(names)
}

/// Checks the contract order of `entries` (at most `u32::MAX` of them) and returns their file
/// list, both in one pass.
fn check_order(entries: &[ProjectEntry]) -> Result<Arc<[FileListItem]>, SnapshotError> {
    // The entered folders from the root down to the folder the next entry may be in.
    let mut open: Vec<usize> = Vec::new();
    // For each depth up to `open.len()`, the kind and name of the last entry listed in that
    // folder.
    let mut last: Vec<Option<(EntryKind, &OsStr)>> = vec![None];
    let mut files = Vec::new();
    // The caller refused more entries than a `u32` names, so the numbers do not run out.
    for (number, (index, entry)) in (0u32..).zip(entries.iter().enumerate()) {
        let names = segments(&entry.path).ok_or(SnapshotError::Path { index })?;
        let depth = usize::from(entry.depth);
        let (folder_names, name) = names.split_at(depth.min(names.len()));
        let [name] = name else {
            return Err(SnapshotError::Depth { index });
        };
        if depth > open.len() {
            return Err(SnapshotError::Depth { index });
        }
        open.truncate(depth);
        last.truncate(depth + 1);
        if let Some(&folder) = open.last()
            && entry.path.parent() != Some(&*entries[folder].path)
        {
            return Err(SnapshotError::Depth { index });
        }
        if let Some(before) = last[depth]
            && sibling_order(before, (entry.kind, name)) != Ordering::Less
        {
            return Err(SnapshotError::Order { index });
        }
        last[depth] = Some((entry.kind, name));
        match entry.kind {
            EntryKind::Folder if entry.issue.is_none() => {
                open.push(index);
                last.push(None);
            }
            EntryKind::File => {
                let folder: Vec<String> = folder_names
                    .iter()
                    .map(|segment| segment.to_string_lossy().into_owned())
                    .collect();
                files.push(FileListItem {
                    entry: number,
                    name: Arc::from(name.to_string_lossy().as_ref()),
                    folder: Arc::from(folder.join("/")),
                });
            }
            EntryKind::Folder | EntryKind::Link => {}
        }
    }
    Ok(files.into())
}

/// What the open folder is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectState {
    /// No folder is open.
    NoFolder,
    /// A scan of `root` runs. `previous` is the last snapshot of the same root (a rescan),
    /// else `None`. A consumer shows `찾는 중`, never "no folder" or "no match" (FB-5).
    Scanning {
        root: Arc<Path>,
        previous: Option<Arc<ProjectSnapshot>>,
    },
    /// The last scan ended.
    Ready(Arc<ProjectSnapshot>),
    /// The root could not be listed.
    Failed { root: Arc<Path>, failure: IoFailure },
}

/// Why `Project::open_folder` or `Project::rescan` refused.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProjectError {
    /// The path is not absolute.
    NotAbsolute,
    /// `rescan` with no folder open.
    NoFolder,
}

impl ProjectError {
    pub fn message_in(&self, lang: crate::Language) -> &'static str {
        match self {
            Self::NotAbsolute => lang.label("Path is not absolute", "절대 경로가 아님"),
            Self::NoFolder => lang.label("No project folder open", "열린 프로젝트 폴더 없음"),
        }
    }
}

/// What the project service reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectEvent {
    /// The state changed; this is the new one.
    Changed(Arc<ProjectState>),
    /// The workspace input generation rose to this value (S2-CG plan G-11, 4.3 item 9).
    InputsChanged(u64),
}

/// How design 6.7 names a test inside its file: its `id` when it has one, else its title as
/// written.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TestKey {
    Id(Arc<str>),
    Title(Arc<str>),
}

/// The open folder of a workspace, as a gpui entity (RS-1). It reports changes by events
/// only and never calls `notify` (S2-CG plan OD-15).
pub struct Project {
    /// The documents whose events this service follows, held as long as the project lives.
    documents: Entity<Documents>,
    /// The subscription to their events: `Saved` raises the input generation and indexes the
    /// saved file again, `Created` and the first save of a created document start a rescan,
    /// and every event of a document says whether it has unsaved edits (27.4 items 12, 14;
    /// 27.16 items 6, 8).
    _events: Subscription,
    limits: ScanLimits,
    state: Arc<ProjectState>,
    inputs: u64,
    /// The open folder.
    root: Option<Arc<Path>>,
    /// The last snapshot placed for the open folder: the `previous` of a scan of the same
    /// root. Forgotten when the folder closes.
    last: Option<Arc<ProjectSnapshot>>,
    /// The stop flag of the scan that runs. There is at most one (27.4 item 3).
    running: Option<Arc<AtomicBool>>,
    /// A scan of the open folder starts when the running one has stopped: the requests made
    /// while it ran, merged into one.
    waiting: bool,
    /// The generation of the next scan.
    next_scan: u64,
    /// Documents that `Documents` created and that have not been saved yet.
    created: HashSet<DocumentId>,
    /// How a document's file is found among the entries of the placed snapshot, with that
    /// snapshot's generation. `Some` exactly while the state is `Ready`.
    placed: Option<Placed>,
    /// The canonical file of each open document with unsaved edits (27.16 item 8).
    dirty: HashMap<DocumentId, PathBuf>,
    /// Rises whenever `dirty` changes: unsaved entries worked out from an older value are not
    /// placed.
    dirty_version: u64,
    /// The generation of the walk that runs, while one runs.
    walking: u64,
    /// The files whose documents were saved while the walk of that generation ran. That walk
    /// may have read a file before the save wrote it, so the file is indexed again when the
    /// walk's snapshot is placed.
    saved_while_walking: Vec<(u64, PathBuf)>,
    /// The newest read of each entry indexed again after a `Saved`: only its result is placed.
    reading: HashMap<u32, u64>,
    /// The number of the next such read.
    next_read: u64,
}

/// The placed snapshot's scan: its generation and how its files are found.
struct Placed {
    generation: u64,
    files: Arc<ScanFiles>,
}

impl EventEmitter<ProjectEvent> for Project {}

impl Project {
    /// A service with no folder open. The assembly passes `ScanLimits::PRODUCT`.
    pub fn new(documents: Entity<Documents>, limits: ScanLimits, cx: &mut Context<Self>) -> Self {
        let events = cx.subscribe(&documents, |project, _, event, cx| {
            project.document_event(event, cx);
        });
        // The documents that were open before the project, with unsaved edits.
        let dirty = {
            let open = documents.read(cx);
            open.ids()
                .into_iter()
                .filter_map(|id| {
                    let dirty = open.snapshot(id)?.dirty;
                    let file = open.file(id)?;
                    dirty.then(|| (id, file.to_path_buf()))
                })
                .collect()
        };
        Project {
            documents,
            _events: events,
            limits,
            state: Arc::new(ProjectState::NoFolder),
            inputs: 0,
            root: None,
            last: None,
            running: None,
            waiting: false,
            next_scan: 1,
            created: HashSet::new(),
            placed: None,
            dirty,
            dirty_version: 0,
            walking: 0,
            saved_while_walking: Vec::new(),
            reading: HashMap::new(),
            next_read: 1,
        }
    }

    /// The current state; the same `Arc` until it changes.
    pub fn state(&self) -> Arc<ProjectState> {
        Arc::clone(&self.state)
    }

    /// The canonical root of the open folder as its placed scan resolved it, the form the
    /// documents' files have (package UXR-W3M: the folder whose breakpoints are kept). `None`
    /// before a scan of the open folder was placed and without a folder.
    pub fn canonical_root(&self) -> Option<&Path> {
        self.root.as_ref()?;
        self.placed.as_ref().map(|placed| placed.files.root())
    }

    /// The workspace input generation: a counter that rises on every `Saved` of any
    /// document, at the end of every scan and when the folder changes or closes.
    pub fn inputs(&self) -> u64 {
        self.inputs
    }

    /// Opens `root` in place of the open folder and scans it on the background executor
    /// (27.4 items 2, 3). The state is `Scanning` at once and `Ready` or `Failed` when the scan
    /// ends; a scan that runs is stopped first.
    pub fn open_folder(&mut self, root: &Path, cx: &mut Context<Self>) -> Result<(), ProjectError> {
        if !root.is_absolute() {
            return Err(ProjectError::NotAbsolute);
        }
        self.root = Some(Arc::from(root));
        self.scan(cx);
        self.raise_inputs(cx);
        Ok(())
    }

    /// Scans the open folder again; a scan that runs is stopped first, and requests made while
    /// it runs are merged into one. Every test file is indexed again with it (27.16 item 6).
    pub fn rescan(&mut self, cx: &mut Context<Self>) -> Result<(), ProjectError> {
        if self.root.is_none() {
            return Err(ProjectError::NoFolder);
        }
        self.scan(cx);
        Ok(())
    }

    /// Closes the open folder: the state is `NoFolder` and a scan that runs is stopped. With no
    /// folder open nothing changes. No result of a read for the closed folder is placed.
    pub fn close(&mut self, cx: &mut Context<Self>) {
        if self.root.take().is_none() {
            return;
        }
        if let Some(stop) = &self.running {
            stop.store(true, atomic::Ordering::Relaxed);
        }
        self.waiting = false;
        self.last = None;
        self.reading.clear();
        self.saved_while_walking.clear();
        self.set_state(ProjectState::NoFolder, cx);
        self.raise_inputs(cx);
    }

    fn document_event(&mut self, event: &DocumentEvent, cx: &mut Context<Self>) {
        let rescan = match event {
            DocumentEvent::Created { id, .. } => {
                self.created.insert(*id);
                self.follow(*id, cx);
                true
            }
            DocumentEvent::Saved { id, .. } => {
                self.raise_inputs(cx);
                self.follow(*id, cx);
                self.index_saved(*id, cx);
                self.created.remove(id)
            }
            DocumentEvent::Closed { id } => {
                self.created.remove(id);
                self.follow(*id, cx);
                false
            }
            DocumentEvent::Opened { id, .. }
            | DocumentEvent::Changed { id, .. }
            | DocumentEvent::SaveFailed { id, .. }
            | DocumentEvent::Reloaded { id }
            | DocumentEvent::ReloadFailed { id, .. } => {
                self.follow(*id, cx);
                false
            }
            DocumentEvent::OpenFailed { .. } | DocumentEvent::CreateFailed { .. } => false,
        };
        if rescan && self.root.is_some() {
            self.scan(cx);
        }
    }

    /// Notes whether document `id` has unsaved edits now. When that changed, the unsaved
    /// entries of the placed snapshot are worked out again (27.16 item 8).
    fn follow(&mut self, id: DocumentId, cx: &mut Context<Self>) {
        let now = {
            let documents = self.documents.read(cx);
            documents
                .snapshot(id)
                .filter(|snapshot| snapshot.dirty)
                .and_then(|_| documents.file(id).map(Path::to_path_buf))
        };
        if self.dirty.get(&id) == now.as_ref() {
            return;
        }
        match now {
            Some(file) => {
                self.dirty.insert(id, file);
            }
            None => {
                self.dirty.remove(&id);
            }
        }
        self.dirty_version += 1;
        self.place_unsaved(cx);
    }

    /// Works out the unsaved entries of the placed snapshot on the background executor and
    /// places a snapshot with them when they differ from its own (27.16 items 8 to 10).
    fn place_unsaved(&mut self, cx: &mut Context<Self>) {
        let Some(placed) = &self.placed else {
            // While a scan runs, its own result follows the documents.
            return;
        };
        let generation = placed.generation;
        let files = Arc::clone(&placed.files);
        let version = self.dirty_version;
        let dirty: Vec<PathBuf> = self.dirty.values().cloned().collect();
        let working = cx.background_spawn(async move { files.unsaved(&dirty) });
        // `update` answers `None` when the service was released before the work ended.
        cx.spawn(async move |this, cx| -> Option<()> {
            let unsaved = working.await;
            this.update(cx, |project, cx| {
                project.finish_unsaved(generation, version, unsaved, cx);
            })
            .ok()
        })
        .detach();
    }

    /// Places unsaved entries worked out for the documents as they were at `version` over the
    /// snapshot of scan `generation`, unless either changed since: a newer call then follows,
    /// or a scan placed its own (G-10). An unchanged set places nothing.
    fn finish_unsaved(
        &mut self,
        generation: u64,
        version: u64,
        unsaved: Arc<[u32]>,
        cx: &mut Context<Self>,
    ) {
        if version != self.dirty_version {
            return;
        }
        let Some(current) = self.current(generation) else {
            return;
        };
        if current.unsaved() == &*unsaved {
            return;
        }
        self.place(current.with_unsaved(unsaved), cx);
    }

    /// After a `Saved` of document `id`. A save that ends while a walk runs is noted, since the
    /// walk may have read the file before the save wrote it.
    fn index_saved(&mut self, id: DocumentId, cx: &mut Context<Self>) {
        let Some(file) = self.documents.read(cx).file(id).map(Path::to_path_buf) else {
            return;
        };
        // A saved ancestor can change every profile that extends it. Reuse the
        // cancellable scan rather than publishing old inherited roles as current.
        let in_project = self
            .placed
            .as_ref()
            .is_some_and(|p| p.files.entry_of(&file).is_some())
            || self.root.as_ref().is_some_and(|root| {
                self.documents
                    .read(cx)
                    .snapshot(id)
                    .is_some_and(|doc| doc.path.starts_with(root))
            });
        // A suite file's facts are of the scan too (ADR 0058): its save scans again.
        if in_project && matches!(kind_of(&file), FileKind::DutProfile | FileKind::Suite) {
            self.scan(cx);
            return;
        }
        if self.running.is_some() {
            self.saved_while_walking.push((self.walking, file.clone()));
        }
        self.index_again(&file, cx);
    }

    /// When `file` is a test file of the placed snapshot: places the snapshot with that entry
    /// `NotIndexed` at once, so that the index of the bytes before the save is never shown as
    /// current, and reads the saved bytes on the background executor (27.16 item 6).
    fn index_again(&mut self, file: &Path, cx: &mut Context<Self>) {
        let Some(placed) = &self.placed else {
            return;
        };
        let generation = placed.generation;
        let Some(entry) = placed.files.entry_of(file) else {
            return;
        };
        let Some(current) = self.current(generation) else {
            return;
        };
        if current.kind(entry) != Some(FileKind::Test) {
            return;
        }
        let path = placed
            .files
            .path_of(&current.entries()[entry as usize].path);
        let read = self.next_read;
        self.next_read += 1;
        self.reading.insert(entry, read);
        if current.index(entry) != Some(&FileIndex::NotIndexed) {
            let index = current
                .index_table()
                .with(entry as usize, Indexed::of(FileIndex::NotIndexed));
            self.place(current.with_index(index), cx);
        }
        let indexing = cx.background_spawn(async move { index_file(&path) });
        // `update` answers `None` when the service was released before the read ended.
        cx.spawn(async move |this, cx| -> Option<()> {
            let value = indexing.await;
            this.update(cx, |project, cx| {
                project.finish_index(generation, entry, read, value, cx);
            })
            .ok()
        })
        .detach();
    }

    /// Places the index value of read `read` of `entry` in the snapshot of scan `generation`,
    /// unless a newer read of the entry runs, or the folder was closed or scanned again (G-10).
    fn finish_index(
        &mut self,
        generation: u64,
        entry: u32,
        read: u64,
        value: Indexed,
        cx: &mut Context<Self>,
    ) {
        if self.reading.get(&entry) != Some(&read) {
            return;
        }
        let Some(current) = self.current(generation) else {
            return;
        };
        self.reading.remove(&entry);
        let index = current.index_table().with(entry as usize, value);
        self.place(current.with_index(index), cx);
    }

    /// The placed snapshot when it is of scan `generation`.
    fn current(&self, generation: u64) -> Option<Arc<ProjectSnapshot>> {
        match (&*self.state, &self.placed) {
            (ProjectState::Ready(snapshot), Some(placed)) if placed.generation == generation => {
                Some(Arc::clone(snapshot))
            }
            _ => None,
        }
    }

    /// Places a new snapshot of the scan that is placed (27.16 item 9): `Ready` with it, one
    /// `Changed`, the input generation unchanged.
    fn place(&mut self, snapshot: ProjectSnapshot, cx: &mut Context<Self>) {
        let snapshot = Arc::new(snapshot);
        self.last = Some(Arc::clone(&snapshot));
        self.set_state(ProjectState::Ready(snapshot), cx);
    }

    /// Makes the state `Scanning` for the open folder and asks for a scan of it.
    fn scan(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let previous = self
            .last
            .clone()
            .filter(|snapshot| snapshot.root() == &root);
        let unchanged = matches!(
            &*self.state,
            ProjectState::Scanning { root: shown, previous: before }
                if *shown == root
                    && match (before, &previous) {
                        (Some(before), Some(previous)) => Arc::ptr_eq(before, previous),
                        (None, None) => true,
                        _ => false,
                    }
        );
        if !unchanged {
            self.set_state(ProjectState::Scanning { root, previous }, cx);
        }
        match &self.running {
            Some(stop) => {
                stop.store(true, atomic::Ordering::Relaxed);
                self.waiting = true;
            }
            None => self.start_scan(cx),
        }
    }

    /// Starts the walk of the open folder on the background executor, with the files of the
    /// documents that have unsaved edits now.
    fn start_scan(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let generation = self.next_scan;
        self.next_scan += 1;
        self.walking = generation;
        let stop = Arc::new(AtomicBool::new(false));
        self.running = Some(Arc::clone(&stop));
        let limits = self.limits;
        let version = self.dirty_version;
        let dirty: Vec<PathBuf> = self.dirty.values().cloned().collect();
        let walking = cx.background_spawn({
            let stop = Arc::clone(&stop);
            async move { scan::walk(root, generation, limits, &stop, &dirty) }
        });
        // `update` answers `None` when the service was released before the walk ended.
        cx.spawn(async move |this, cx| -> Option<()> {
            let walked = walking.await;
            this.update(cx, |project, cx| {
                project.finish_scan(&stop, version, walked, cx);
            })
            .ok()
        })
        .detach();
    }

    /// Places what a walk gave, unless it was stopped: a stopped walk is not current, whatever
    /// it found (G-10). Then the scan that waited starts. A placed walk was given the
    /// documents with unsaved edits as they were at `version`; when they changed since, its
    /// unsaved entries are worked out again, and the files saved while it ran are indexed
    /// again.
    fn finish_scan(
        &mut self,
        stop: &AtomicBool,
        version: u64,
        walked: Walked,
        cx: &mut Context<Self>,
    ) {
        self.running = None;
        let generation = self.walking;
        // A save noted while an earlier, stopped walk ran was read by the walk after it.
        let saved: Vec<PathBuf> = std::mem::take(&mut self.saved_while_walking)
            .into_iter()
            .filter(|(walk, _)| *walk == generation)
            .map(|(_, file)| file)
            .collect();
        let stopped = stop.load(atomic::Ordering::Relaxed);
        let root = match (&self.root, stopped) {
            (Some(root), false) => Arc::clone(root),
            // Only `close` takes the folder, and it sets the flag.
            _ => {
                if std::mem::take(&mut self.waiting) {
                    self.start_scan(cx);
                }
                return;
            }
        };
        let state = match walked {
            Walked::Done(scanned) => {
                let snapshot = Arc::new(scanned.snapshot);
                self.last = Some(Arc::clone(&snapshot));
                self.placed = Some(Placed {
                    generation: snapshot.generation(),
                    files: Arc::new(scanned.files),
                });
                self.reading.clear();
                ProjectState::Ready(snapshot)
            }
            Walked::Failed(failure) => ProjectState::Failed { root, failure },
            // A walk stops only when the flag is set.
            Walked::Stopped => return,
        };
        self.set_state(state, cx);
        self.raise_inputs(cx);
        if self.placed.is_some() {
            if version != self.dirty_version {
                self.place_unsaved(cx);
            }
            for file in saved {
                self.index_again(&file, cx);
            }
        }
    }

    /// Makes `state` the current state and emits it. A state other than `Ready` has no placed
    /// snapshot to update.
    fn set_state(&mut self, state: ProjectState, cx: &mut Context<Self>) {
        if !matches!(state, ProjectState::Ready(_)) {
            self.placed = None;
        }
        self.state = Arc::new(state);
        cx.emit(ProjectEvent::Changed(Arc::clone(&self.state)));
    }

    fn raise_inputs(&mut self, cx: &mut Context<Self>) {
        self.inputs += 1;
        cx.emit(ProjectEvent::InputsChanged(self.inputs));
    }
}
