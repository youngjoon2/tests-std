//! The walk of a project folder (`hbs_workspace.md` 27.4 items 4 to 9) and the test index of
//! its scan (27.16 items 6 to 8). It blocks on the file system and runs on the gpui background
//! executor; `Project` places what it gives.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use hbs_files::FileKind;

use crate::disk::io_failure;
use crate::index::{IndexTable, Indexed, ScanFiles, index_file};
use crate::project::sibling_order;
use crate::{
    EntryIssue, EntryKind, FileIndex, IoFailure, ProjectEntry, ProjectSnapshot, ScanLimits,
    ScanState,
};

/// What a walk gave.
pub(crate) enum Walked {
    /// The stop flag was set; nothing of the walk is current.
    Stopped,
    /// The root could not be listed or resolved.
    Failed(IoFailure),
    Done(Scanned),
}

/// A finished scan: its snapshot with the test index and the unsaved entries, and how its files
/// are found from a document's file.
pub(crate) struct Scanned {
    pub(crate) snapshot: ProjectSnapshot,
    pub(crate) files: ScanFiles,
}

/// The type of a directory entry itself, not of what a link names: what decides its kind.
pub(crate) trait EntryType {
    /// The entry is a reparse point that names another place (a junction or a symbolic link):
    /// `std::fs::FileType::is_symlink` of the entry.
    fn is_symlink(&self) -> bool;
    fn is_dir(&self) -> bool;
}

impl EntryType for fs::FileType {
    fn is_symlink(&self) -> bool {
        fs::FileType::is_symlink(self)
    }

    fn is_dir(&self) -> bool {
        fs::FileType::is_dir(self)
    }
}

/// The kind of a directory entry (27.4 item 5): a link is `Link` whatever it names, so the walk
/// never enters it and the file list never holds it; anything else is a folder or a file.
pub(crate) fn entry_kind(entry: &impl EntryType) -> EntryKind {
    if entry.is_symlink() {
        EntryKind::Link
    } else if entry.is_dir() {
        EntryKind::Folder
    } else {
        EntryKind::File
    }
}

/// Whether a scan lists an entry (27.4 item 4, [ours] OD-23): every entry but a folder whose
/// name starts with `.` or is exactly `target` or `runs`. Names are compared as written; an
/// entry that is not a folder is listed whatever its name.
pub(crate) fn listed(kind: EntryKind, name: &OsStr) -> bool {
    let name = name.as_encoded_bytes();
    kind != EntryKind::Folder || !(name.starts_with(b".") || name == b"target" || name == b"runs")
}

/// One listed entry of a folder, before it is placed.
struct Child {
    name: OsString,
    kind: EntryKind,
}

/// A folder the walk is in: its children not placed yet, in the contract order.
struct Frame {
    children: std::vec::IntoIter<Child>,
    /// The folder, relative to the root; empty for the root.
    folder: PathBuf,
    /// The depth of the children.
    depth: u16,
}

/// Walks `root` depth first, iteratively, within `limits`, and builds the snapshot of scan
/// number `generation` off the foreground: the entries, then the test index of every test file
/// it listed and the entries of `dirty`, the files of the documents with unsaved edits (27.16
/// items 6 to 8). The stop flag is checked at every entry and at every test file.
pub(crate) fn walk(
    root: Arc<Path>,
    generation: u64,
    limits: ScanLimits,
    stop: &AtomicBool,
    dirty: &[PathBuf],
) -> Walked {
    let top = match list(&root, stop) {
        Err(failure) => return Walked::Failed(failure),
        Ok(None) => return Walked::Stopped,
        Ok(Some(children)) => children,
    };
    let mut stack = vec![Frame {
        children: top.into_iter(),
        folder: PathBuf::new(),
        depth: 0,
    }];
    let mut entries = Vec::new();
    let mut scan = ScanState::Complete;
    while let Some(frame) = stack.last_mut() {
        if stop.load(Ordering::Relaxed) {
            return Walked::Stopped;
        }
        let Some(child) = frame.children.next() else {
            stack.pop();
            continue;
        };
        if entries.len() == limits.entries {
            scan = ScanState::Truncated {
                limit: limits.entries,
            };
            break;
        }
        let path = frame.folder.join(&child.name);
        let depth = frame.depth;
        let mut issue = None;
        let mut inside = None;
        if child.kind == EntryKind::Folder {
            if depth == limits.depth {
                issue = Some(EntryIssue::TooDeep {
                    limit: limits.depth,
                });
            } else {
                match list(&root.join(&path), stop) {
                    Err(failure) => issue = Some(EntryIssue::Unreadable(failure)),
                    Ok(None) => return Walked::Stopped,
                    Ok(Some(children)) => inside = Some(children),
                }
            }
        }
        entries.push(ProjectEntry {
            path: Arc::from(path.as_path()),
            depth,
            kind: child.kind,
            issue,
        });
        if let Some(children) = inside {
            // `depth` is below `limits.depth`, so one more fits a `u16`.
            stack.push(Frame {
                children: children.into_iter(),
                folder: path,
                depth: depth + 1,
            });
        }
    }
    let snapshot = match ProjectSnapshot::new(Arc::clone(&root), generation, entries, scan) {
        Ok(snapshot) => snapshot,
        // The walk places the children of each folder in `sibling_order`, below the folder it
        // entered last, with plain names from the directory listing.
        Err(error) => panic!("the walk broke the contract order: {error:?}"),
    };
    // A document is an entry when its canonical path is the canonical root joined with the
    // entry's path (27.16 item 7). The root was just listed; when it cannot be resolved, no
    // document could be matched to an entry, and the scan answers that failure.
    let canonical = match fs::canonicalize(&root) {
        Ok(canonical) => canonical,
        Err(error) => return Walked::Failed(io_failure(&error)),
    };
    let mut index = Vec::with_capacity(snapshot.entries().len());
    let beside = crate::beside::Beside::new(generation);
    let mut reader = beside.reader();
    let units = hbs_schema::UnitTable::product();
    for (number, entry) in (0u32..).zip(snapshot.entries()) {
        if stop.load(Ordering::Relaxed) {
            return Walked::Stopped;
        }
        index.push(match snapshot.kind(number) {
            Some(FileKind::DutProfile) => {
                crate::index::index_profile(&root.join(&entry.path), &units, &mut reader)
            }
            Some(FileKind::Test) => index_file(&root.join(&entry.path)),
            Some(FileKind::Suite) => crate::suite::index_suite(&root.join(&entry.path)),
            _ => Indexed::of(FileIndex::NotATest),
        });
    }
    let files = ScanFiles::new(canonical, &snapshot);
    let snapshot = snapshot
        .with_index(IndexTable::of(&index))
        .with_unsaved(files.unsaved(dirty));
    Walked::Done(Scanned { snapshot, files })
}

/// The listed children of `folder` in the contract order, or `None` when the stop flag was
/// set. Any failure of the listing is the folder's failure: a folder is listed whole or not
/// at all.
fn list(folder: &Path, stop: &AtomicBool) -> Result<Option<Vec<Child>>, IoFailure> {
    let mut children = Vec::new();
    for entry in fs::read_dir(folder).map_err(|error| io_failure(&error))? {
        if stop.load(Ordering::Relaxed) {
            return Ok(None);
        }
        let entry = entry.map_err(|error| io_failure(&error))?;
        let kind = entry_kind(&entry.file_type().map_err(|error| io_failure(&error))?);
        let name = entry.file_name();
        if listed(kind, &name) {
            children.push(Child { name, kind });
        }
    }
    children.sort_by(|a, b| sibling_order((a.kind, &a.name), (b.kind, &b.name)));
    Ok(Some(children))
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::{EntryType, entry_kind, listed};
    use crate::EntryKind;

    /// A directory entry's own type, as the walk reads it from the listing.
    struct Seen {
        symlink: bool,
        dir: bool,
    }

    impl EntryType for Seen {
        fn is_symlink(&self) -> bool {
            self.symlink
        }

        fn is_dir(&self) -> bool {
            self.dir
        }
    }

    /// The link rule (27.4 item 5, tested on this function, `hbs_workspace.md` 27.10): an
    /// entry that is a link is `Link`, whether it names a folder (an ancestor included) or a
    /// file, so the walk never enters it (it enters `Folder` only) and the file list never
    /// holds it (it holds `File` only). No real link is made: that needs privileges a test
    /// may not have (27.12 check 6).
    #[test]
    fn a_link_is_a_link_whatever_it_names() {
        let kind = |symlink, dir| entry_kind(&Seen { symlink, dir });
        assert_eq!(kind(true, true), EntryKind::Link);
        assert_eq!(kind(true, false), EntryKind::Link);
        assert_eq!(kind(false, true), EntryKind::Folder);
        assert_eq!(kind(false, false), EntryKind::File);
    }

    /// The listing rule: only folders are left out by name; a link or a file called `.git`,
    /// `target` or `runs` is listed, and names are compared as written.
    #[test]
    fn only_folders_are_left_out_by_name() {
        for name in [".hbstudio", ".", "target", "runs"] {
            assert!(!listed(EntryKind::Folder, OsStr::new(name)), "{name}");
            assert!(listed(EntryKind::Link, OsStr::new(name)), "{name}");
            assert!(listed(EntryKind::File, OsStr::new(name)), "{name}");
        }
        for name in ["Target", "RUNS", "targets", "run", "a.b", "tests"] {
            assert!(listed(EntryKind::Folder, OsStr::new(name)), "{name}");
        }
    }
}
