//! The open folder and its scan (contract 27; S2-CG plan 4.2 "project", 4.3 items 7 to 14).
//!
//! [`ProjectSnapshot::new`] is real: it checks the contract order of the entries and builds the
//! file list once. The entity [`Project`] is a skeleton until package S2-G3: it holds no
//! folder, `open_folder` and `rescan` answer `NotInThisStage`, and `close` changes nothing.

use std::cmp::Ordering;
use std::ffi::OsStr;
use std::path::{Component, Path};
use std::sync::Arc;

use gpui::{Context, Entity, EventEmitter};

use crate::{Documents, IoFailure};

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

/// One scan of a folder: its entries in the contract order and the files a finder lists.
/// Immutable; built off the foreground and shared as an `Arc`.
///
/// The fields are private so that a later contract row can add to the snapshot (S2-CG plan
/// G-14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectSnapshot {
    root: Arc<Path>,
    generation: u64,
    entries: Vec<ProjectEntry>,
    scan: ScanState,
    files: Arc<[FileListItem]>,
}

impl ProjectSnapshot {
    /// A snapshot of `entries` under `root`, after checking that they are in the contract
    /// order (`hbs_workspace.md` 27.4). The file list is built here, once.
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
        Ok(ProjectSnapshot {
            root,
            generation,
            entries,
            scan,
            files,
        })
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
    /// The call is not built in this stage of the skeleton.
    NotInThisStage,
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
    /// Package S2-G3 subscribes to its `Saved` events (the input generation, a rescan after
    /// `Created`).
    _documents: Entity<Documents>,
    /// Package S2-G3 scans with these bounds.
    _limits: ScanLimits,
    state: Arc<ProjectState>,
    inputs: u64,
}

impl EventEmitter<ProjectEvent> for Project {}

impl Project {
    /// A service with no folder open. The assembly passes `ScanLimits::PRODUCT`.
    pub fn new(documents: Entity<Documents>, limits: ScanLimits, _cx: &mut Context<Self>) -> Self {
        Project {
            _documents: documents,
            _limits: limits,
            state: Arc::new(ProjectState::NoFolder),
            inputs: 0,
        }
    }

    /// The current state; the same `Arc` until it changes.
    pub fn state(&self) -> Arc<ProjectState> {
        Arc::clone(&self.state)
    }

    /// The workspace input generation: a counter that rises on every `Saved` of any
    /// document, at the end of every scan and when the folder changes or closes.
    pub fn inputs(&self) -> u64 {
        self.inputs
    }

    /// Opens `root` in place of the open folder and scans it on the background executor.
    ///
    /// Skeleton: answers `ProjectError::NotInThisStage` and changes nothing (package S2-G3).
    pub fn open_folder(
        &mut self,
        _root: &Path,
        _cx: &mut Context<Self>,
    ) -> Result<(), ProjectError> {
        Err(ProjectError::NotInThisStage)
    }

    /// Scans the open folder again.
    ///
    /// Skeleton: answers `ProjectError::NotInThisStage` and changes nothing (package S2-G3).
    pub fn rescan(&mut self, _cx: &mut Context<Self>) -> Result<(), ProjectError> {
        Err(ProjectError::NotInThisStage)
    }

    /// Closes the open folder.
    ///
    /// Skeleton: no folder is ever open, so nothing changes (package S2-G3).
    pub fn close(&mut self, _cx: &mut Context<Self>) {}
}
