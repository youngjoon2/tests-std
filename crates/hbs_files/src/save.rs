//! One atomic file save for fmt, documents and machine storage (CX-b, ER-7).

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::save_version::{SaveVersion, VERSION_PIECE, VersionChain};

static LAST_TEMPORARY: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveStep {
    Compare,
    WriteTemporary,
    Replace,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveIoFailure {
    pub kind: io::ErrorKind,
    pub os_code: Option<i32>,
    pub detail: String,
}

impl From<io::Error> for SaveIoFailure {
    fn from(error: io::Error) -> Self {
        Self {
            kind: error.kind(),
            os_code: error.raw_os_error(),
            detail: error.to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveLeftover {
    pub path: PathBuf,
    pub failure: SaveIoFailure,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveFailure {
    ChangedOnDisk {
        disk: SaveVersion,
    },
    Step {
        step: SaveStep,
        failure: SaveIoFailure,
        leftover: Option<SaveLeftover>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissingFile {
    Create,
    Refuse,
}

/// What the caller authorizes replacing. `Replace` is for an intentional whole-file write
/// (settings or storage protected by its own lock), never a document overwrite prompt.
#[derive(Clone, Copy, Debug)]
pub enum SaveBaseline<'a> {
    Unchanged {
        bytes: &'a [u8],
        missing: MissingFile,
    },
    Absent,
    Seen(&'a SaveVersion),
    Replace,
}

/// A single-use save destination. The name is allocated once per process, even across
/// threads, abandoned saves and failures. No file is created until `save_file`.
#[derive(Debug)]
pub struct SaveTarget {
    target: PathBuf,
    temporary: PathBuf,
}

impl SaveTarget {
    pub fn path(&self) -> &Path {
        &self.target
    }
    pub fn temporary(&self) -> &Path {
        &self.temporary
    }
}

pub fn prepare_save(target: &Path) -> Result<SaveTarget, SaveFailure> {
    let previous = LAST_TEMPORARY
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |last| {
            last.checked_add(1)
        })
        .map_err(|_| {
            failed(
                SaveStep::WriteTemporary,
                io::Error::other("temporary file numbers are used up"),
                None,
            )
        })?;
    let number = previous + 1;
    Ok(SaveTarget {
        target: target.to_path_buf(),
        temporary: target.with_file_name(format!(".hbs-save-{}-{number}.tmp", std::process::id())),
    })
}

/// Compare, exclusively create the temporary file, write and sync, then replace. The
/// prepared destination is consumed even on failure. A cleanup error is a second cause;
/// a pre-existing temporary file is never removed. The parent folder must already exist.
///
/// A baseline that compares an existing target (`Unchanged`, `Seen`) holds the target from
/// before the comparison to the replacement with a handle that lets others read it but not
/// write, rename or delete it (judgment D-18): no other writer's bytes land between the two
/// and get replaced unseen.
pub fn save_file(
    target: SaveTarget,
    bytes: &[u8],
    baseline: SaveBaseline<'_>,
) -> Result<(), SaveFailure> {
    save_between(target, bytes, baseline, &mut || {})
}

/// `save_file` with `between` called after the comparison and the temporary write, just
/// before the target is replaced: the moment another writer could act (tests act there).
fn save_between(
    target: SaveTarget,
    bytes: &[u8],
    baseline: SaveBaseline<'_>,
    between: &mut dyn FnMut(),
) -> Result<(), SaveFailure> {
    match baseline {
        SaveBaseline::Replace => {
            drop(write_temporary(&target, bytes)?);
            between();
            replace(&target)
        }
        SaveBaseline::Absent => {
            compare(&target.target, baseline)?;
            let file = write_temporary(&target, bytes)?;
            between();
            publish_new(&target, file, Appeared::Step)
        }
        SaveBaseline::Unchanged { .. } | SaveBaseline::Seen(_) => {
            let held = pin(&target.target)?;
            compare(&target.target, baseline)?;
            let file = write_temporary(&target, bytes)?;
            between();
            match held {
                Some(held) => swap(&target, held, file),
                None => publish_new(&target, file, Appeared::Changed),
            }
        }
    }
}

/// What a target that appeared after a comparison found none is: a failed step of a new
/// file's publication (`Absent`), or a change on disk for a document that compared its
/// absence.
#[derive(Clone, Copy)]
enum Appeared {
    Step,
    Changed,
}

/// Exclusively creates the temporary file, writes all bytes and syncs them. The handle has
/// DELETE access, so that the same handle publishes the synced file.
fn write_temporary(target: &SaveTarget, bytes: &[u8]) -> Result<File, SaveFailure> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // GENERIC_WRITE and DELETE, shared with nobody.
        options.access_mode(0x4001_0000).share_mode(0);
    }
    let mut file = options
        .open(&target.temporary)
        .map_err(|error| failed(SaveStep::WriteTemporary, error, None))?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    if let Err(error) = written {
        drop(file);
        return Err(failed(
            SaveStep::WriteTemporary,
            error,
            discard(&target.temporary),
        ));
    }
    Ok(file)
}

/// Publishes the synced temporary file where the comparison found no file, never over one.
fn publish_new(target: &SaveTarget, file: File, appeared: Appeared) -> Result<(), SaveFailure> {
    #[cfg(windows)]
    {
        let publish = std::path::absolute(&target.target)
            .and_then(|path| crate::rename_handle_no_replace(&file, &path));
        drop(file);
        let Err(error) = publish else {
            return Ok(());
        };
        let leftover = discard(&target.temporary);
        match appeared {
            Appeared::Changed if error.kind() == io::ErrorKind::AlreadyExists => {
                changed_now(&target.target, error, leftover)
            }
            Appeared::Changed | Appeared::Step => Err(failed(SaveStep::Replace, error, leftover)),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = appeared;
        drop(file);
        fs::hard_link(&target.temporary, &target.target)
            .map_err(|e| failed(SaveStep::Replace, e, discard(&target.temporary)))?;
        fs::remove_file(&target.temporary).map_err(|e| failed(SaveStep::Replace, e, None))
    }
}

/// The target another writer put at the name while this save held none: its version now, so
/// that the caller asks about the change on disk. When even that read fails, the publication's
/// own failure is the answer.
#[cfg(windows)]
fn changed_now(
    path: &Path,
    error: io::Error,
    leftover: Option<SaveLeftover>,
) -> Result<(), SaveFailure> {
    let read = File::open(path).and_then(|mut file| {
        let mut buffer = vec![0; VERSION_PIECE];
        let mut chain = VersionChain::new();
        loop {
            match file.read(&mut buffer) {
                Ok(0) => return Ok(chain.finish()),
                Ok(count) => chain.feed(&buffer[..count]),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        }
    });
    match read {
        Ok(disk) => Err(SaveFailure::ChangedOnDisk { disk }),
        Err(_) => Err(failed(SaveStep::Replace, error, leftover)),
    }
}

/// Opens the target's own name (a link itself, not what it points to) with read and DELETE
/// access, sharing only reading: until the handle closes nobody else writes, renames or
/// deletes it. `None` when nothing is there. When it cannot be held, the step is the one that
/// could not be done: a target that can still be read for the comparison cannot be replaced
/// (another handle does not share its deletion), else the comparison fails with the read's
/// own error.
#[cfg(windows)]
fn pin(path: &Path) -> Result<Option<File>, SaveFailure> {
    use std::os::windows::fs::OpenOptionsExt;
    // GENERIC_READ | DELETE, FILE_SHARE_READ, FILE_FLAG_OPEN_REPARSE_POINT.
    match OpenOptions::new()
        .access_mode(0x8001_0000)
        .share_mode(1)
        .custom_flags(0x0020_0000)
        .open(path)
    {
        Ok(file) => Ok(Some(file)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(held) => match File::open(path) {
            Ok(_) => Err(failed(SaveStep::Replace, held, None)),
            Err(error) => Err(failed(SaveStep::Compare, error, None)),
        },
    }
}

/// No system call here holds a name against other writers: a comparing save is refused.
#[cfg(not(windows))]
fn pin(_path: &Path) -> Result<Option<File>, SaveFailure> {
    Err(failed(
        SaveStep::Compare,
        io::Error::from(io::ErrorKind::Unsupported),
        None,
    ))
}

/// Replaces the held target with the synced temporary file. The held name moves aside to
/// `.hbs-save-<pid>-<n>.old` and is marked for deletion; the temporary file takes the
/// target's name without replacing anything; closing the held handle deletes the old bytes.
/// A failure before the new name is taken moves the held file back. A file another writer
/// created at the name in the moment it was free stays, and the answer is the change on disk.
#[cfg(windows)]
fn swap(target: &SaveTarget, held: File, file: File) -> Result<(), SaveFailure> {
    let names = std::path::absolute(&target.target).and_then(|path| {
        std::path::absolute(target.temporary.with_extension("old")).map(|aside| (path, aside))
    });
    let (path, aside) = match names {
        Ok(names) => names,
        Err(error) => {
            drop(file);
            return Err(failed(SaveStep::Replace, error, discard(&target.temporary)));
        }
    };
    if let Err(error) = crate::rename_handle_no_replace(&held, &aside) {
        drop(file);
        return Err(failed(SaveStep::Replace, error, discard(&target.temporary)));
    }
    if let Err(error) = mark_deleted(&held, true) {
        drop(file);
        let leftover = restore(&held, &path, &aside).or_else(|| discard(&target.temporary));
        return Err(failed(SaveStep::Replace, error, leftover));
    }
    let publish = crate::rename_handle_no_replace(&file, &path);
    drop(file);
    let Err(error) = publish else {
        drop(held);
        return Ok(());
    };
    let leftover = discard(&target.temporary);
    if error.kind() == io::ErrorKind::AlreadyExists {
        // The compared bytes go with the held handle; the other writer's file stays.
        drop(held);
        return changed_now(&target.target, error, leftover);
    }
    let restored = match mark_deleted(&held, false) {
        Ok(()) => restore(&held, &path, &aside),
        Err(failure) => Some(SaveLeftover {
            path: aside,
            failure: failure.into(),
        }),
    };
    Err(failed(SaveStep::Replace, error, restored.or(leftover)))
}

#[cfg(not(windows))]
fn swap(target: &SaveTarget, held: File, file: File) -> Result<(), SaveFailure> {
    drop((held, file));
    Err(failed(
        SaveStep::Replace,
        io::Error::from(io::ErrorKind::Unsupported),
        discard(&target.temporary),
    ))
}

/// Moves the held file back to its name. The answer is what stays aside when that fails.
#[cfg(windows)]
fn restore(held: &File, path: &Path, aside: &Path) -> Option<SaveLeftover> {
    crate::rename_handle_no_replace(held, path)
        .err()
        .map(|error| SaveLeftover {
            path: aside.to_path_buf(),
            failure: error.into(),
        })
}

/// Sets or clears the delete-on-close mark of a file held with DELETE access.
#[cfg(windows)]
fn mark_deleted(file: &File, delete: bool) -> io::Result<()> {
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::{
        Foundation::HANDLE,
        Storage::FileSystem::{
            FILE_DISPOSITION_INFO, FileDispositionInfo, SetFileInformationByHandle,
        },
    };
    let info = FILE_DISPOSITION_INFO { DeleteFile: delete };
    // SAFETY: the borrowed file owns a DELETE handle for the call; the structure and its
    // length match FileDispositionInfo.
    unsafe {
        SetFileInformationByHandle(
            HANDLE(file.as_raw_handle()),
            FileDispositionInfo,
            std::ptr::from_ref(&info).cast(),
            std::mem::size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    }
    .map_err(crate::rename::system_error)
}

fn compare(target: &Path, baseline: SaveBaseline<'_>) -> Result<(), SaveFailure> {
    if matches!(baseline, SaveBaseline::Replace) {
        return Ok(());
    }
    let mut file = match File::open(target) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return match baseline {
                SaveBaseline::Unchanged {
                    missing: MissingFile::Create,
                    ..
                }
                | SaveBaseline::Absent => Ok(()),
                SaveBaseline::Seen(version) if version.is_missing() => Ok(()),
                _ => Err(SaveFailure::ChangedOnDisk {
                    disk: SaveVersion::missing(),
                }),
            };
        }
        Err(error) => return Err(failed(SaveStep::Compare, error, None)),
    };
    let mut buffer = vec![0; VERSION_PIECE];
    let mut chain = VersionChain::new();
    let mut equal = true;
    let mut offset = 0;
    loop {
        let count = match file.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(failed(SaveStep::Compare, error, None)),
        };
        chain.feed(&buffer[..count]);
        if let SaveBaseline::Unchanged { bytes, .. } = baseline {
            equal &= bytes.get(offset..offset + count) == Some(&buffer[..count]);
        }
        offset += count;
    }
    let disk = chain.finish();
    let matches = match baseline {
        SaveBaseline::Unchanged { bytes, .. } => equal && offset == bytes.len(),
        SaveBaseline::Absent => false,
        SaveBaseline::Seen(version) => *version == disk,
        SaveBaseline::Replace => unreachable!("unconditional writes do not compare"),
    };
    if matches {
        Ok(())
    } else {
        Err(SaveFailure::ChangedOnDisk { disk })
    }
}

fn replace(target: &SaveTarget) -> Result<(), SaveFailure> {
    fs::rename(&target.temporary, &target.target)
        .map_err(|error| failed(SaveStep::Replace, error, discard(&target.temporary)))
}

fn failed(step: SaveStep, error: io::Error, leftover: Option<SaveLeftover>) -> SaveFailure {
    SaveFailure::Step {
        step,
        failure: error.into(),
        leftover,
    }
}

fn discard(temporary: &Path) -> Option<SaveLeftover> {
    fs::remove_file(temporary).err().map(|error| SaveLeftover {
        path: temporary.to_path_buf(),
        failure: error.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::fs::OpenOptionsExt;

    #[test]
    fn destination_created_after_the_initial_comparison_survives_publication() {
        let root = hbs_testkit::scratch_dir("file-appeared");
        let path = root.join("created.hbt");
        let target = prepare_save(&path).unwrap();
        let temporary = target.temporary().to_path_buf();
        let result = save_between(target, b"imported", SaveBaseline::Absent, &mut || {
            fs::write(&path, b"other writer").unwrap()
        });
        assert!(matches!(
            result,
            Err(SaveFailure::Step {
                step: SaveStep::Replace,
                leftover: None,
                ..
            })
        ));
        assert_eq!(fs::read(&path).unwrap(), b"other writer");
        assert!(!temporary.exists());
        fs::remove_dir_all(root).unwrap();
    }

    /// FR-ALL-02 (judgment D-18): two editors read the same bytes and save; the second
    /// saves while the first is between its comparison and its replacement. Before the fix
    /// both saves succeeded and the first replacement removed the second editor's bytes
    /// unseen. Now the second save cannot replace the held name (it is refused before its
    /// temporary file) and the bytes on disk are exactly the one successful save's.
    #[test]
    fn a_save_between_another_saves_comparison_and_replacement_is_refused_not_lost() {
        let root = hbs_testkit::scratch_dir("files-save-race");
        let path = root.join("문서.hbt");
        fs::write(&path, b"old").unwrap();
        let baseline = SaveBaseline::Unchanged {
            bytes: b"old",
            missing: MissingFile::Refuse,
        };
        let mut second = None;
        let first = save_between(
            prepare_save(&path).unwrap(),
            b"first",
            baseline,
            &mut || {
                second = Some(save_file(prepare_save(&path).unwrap(), b"second", baseline));
            },
        );
        assert_eq!(first, Ok(()));
        let Some(Err(SaveFailure::Step {
            step: SaveStep::Replace,
            failure,
            leftover: None,
        })) = second
        else {
            panic!("the second save cannot replace the held target: {second:?}")
        };
        assert_eq!(failure.os_code, Some(32), "sharing violation");
        assert_eq!(fs::read(&path).unwrap(), b"first");
        // A second save that reads the new bytes goes on; the stale baseline is a change.
        assert_eq!(
            save_file(prepare_save(&path).unwrap(), b"second", baseline),
            Err(SaveFailure::ChangedOnDisk {
                disk: SaveVersion::of(b"first")
            })
        );
        let names: Vec<_> = fs::read_dir(&root)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(names, ["문서.hbt"], "no temporary or set-aside file stays");
        fs::remove_dir_all(root).unwrap();
    }

    /// The other writers of D-18 between the comparison and the replacement: one that writes
    /// in place, one that replaces the name with its own file, one that deletes it. Each is
    /// refused by the system while the save holds the name, so no bytes of theirs are written
    /// and then replaced. Before the fix each of them succeeded and the save then replaced
    /// (or recreated) the file over their change.
    #[test]
    fn other_writers_cannot_change_the_held_target_before_the_replacement() {
        let root = hbs_testkit::scratch_dir("files-save-held");
        let path = root.join("held.hbt");
        let theirs = root.join("theirs.tmp");
        type Writer = fn(&Path, &Path) -> io::Result<()>;
        let writers: [(&str, Writer); 3] = [
            ("in place", |path, _| fs::write(path, b"theirs")),
            ("rename over", |path, theirs| {
                fs::write(theirs, b"theirs")?;
                fs::rename(theirs, path)
            }),
            ("delete", |path, _| fs::remove_file(path)),
        ];
        for (name, writer) in writers {
            fs::write(&path, b"old").unwrap();
            let mut attempt = None;
            let saved = save_between(
                prepare_save(&path).unwrap(),
                b"mine",
                SaveBaseline::Seen(&SaveVersion::of(b"old")),
                &mut || attempt = Some(writer(&path, &theirs)),
            );
            assert_eq!(saved, Ok(()), "{name}");
            assert!(
                attempt.unwrap().is_err(),
                "{name}: the other writer is refused"
            );
            assert_eq!(fs::read(&path).unwrap(), b"mine", "{name}");
            let _ = fs::remove_file(&theirs);
        }
        fs::remove_dir_all(root).unwrap();
    }

    /// A document whose file was missing at the comparison (`MissingFile::Create`, or a seen
    /// absence) and that another writer creates before the publication: their file stays and
    /// the answer is the change on disk with their version. Before the fix the save renamed
    /// over the new file.
    #[test]
    fn a_file_created_after_a_compared_absence_stays_and_is_a_change_on_disk() {
        let root = hbs_testkit::scratch_dir("files-save-appeared");
        let path = root.join("appeared.hbt");
        let missing = SaveVersion::missing();
        let baselines = [
            SaveBaseline::Unchanged {
                bytes: b"old",
                missing: MissingFile::Create,
            },
            SaveBaseline::Seen(&missing),
        ];
        for baseline in baselines {
            let target = prepare_save(&path).unwrap();
            let temporary = target.temporary().to_path_buf();
            let result = save_between(target, b"mine", baseline, &mut || {
                fs::write(&path, b"theirs").unwrap()
            });
            assert_eq!(
                result,
                Err(SaveFailure::ChangedOnDisk {
                    disk: SaveVersion::of(b"theirs")
                })
            );
            assert_eq!(fs::read(&path).unwrap(), b"theirs");
            assert!(!temporary.exists());
            fs::remove_file(&path).unwrap();
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn failed_cleanup_keeps_both_causes_and_the_next_save_gets_another_name() {
        let root = hbs_testkit::scratch_dir("files-save-leftover");
        let folder = root.join("저장 폴더");
        fs::create_dir(&folder).unwrap();
        let path = folder.join("a.hbt");
        fs::write(&path, b"old").unwrap();
        let first = prepare_save(&path).unwrap();
        fs::write(first.temporary(), b"new").unwrap();
        // The temporary is fully written; Windows denies both rename and cleanup while held.
        let held = OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(first.temporary())
            .unwrap();
        let failure = replace(&first).unwrap_err();
        let SaveFailure::Step {
            step,
            failure,
            leftover: Some(leftover),
        } = failure
        else {
            panic!("{failure:?}")
        };
        assert_eq!(step, SaveStep::Replace);
        assert!(!failure.detail.is_empty());
        assert!(!leftover.failure.detail.is_empty());
        assert_eq!(leftover.path, first.temporary());
        assert_eq!(fs::read(&path).unwrap(), b"old");
        let second = prepare_save(&path).unwrap();
        assert_ne!(second.temporary(), first.temporary());
        save_file(
            second,
            b"second",
            SaveBaseline::Unchanged {
                bytes: b"old",
                missing: MissingFile::Refuse,
            },
        )
        .unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"second");
        assert_eq!(fs::read(first.temporary()).unwrap(), b"new");
        drop(held);
        fs::remove_dir_all(root).unwrap();
    }
}
