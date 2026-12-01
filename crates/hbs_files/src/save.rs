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

/// The baselines of [`SaveBaseline`] that compare the file there before anything is replaced:
/// what a save of a selected file ([`save_selected`]) takes. A selected file is a document the
/// person or an operation saves, never a whole-file write without comparing, so `Replace` is not
/// one of them: no value it is given leaves the save without an answer.
#[derive(Clone, Copy, Debug)]
pub enum SelectedBaseline<'a> {
    Unchanged {
        bytes: &'a [u8],
        missing: MissingFile,
    },
    Absent,
    Seen(&'a SaveVersion),
}

impl<'a> From<SelectedBaseline<'a>> for SaveBaseline<'a> {
    fn from(baseline: SelectedBaseline<'a>) -> Self {
        match baseline {
            SelectedBaseline::Unchanged { bytes, missing } => {
                SaveBaseline::Unchanged { bytes, missing }
            }
            SelectedBaseline::Absent => SaveBaseline::Absent,
            SelectedBaseline::Seen(version) => SaveBaseline::Seen(version),
        }
    }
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
    save_between(target, bytes, baseline, &mut |_| {})
}

/// The moments of a save between two of its steps (BB-X-3): where another writer could act,
/// or the process could end. Tests act there; a product save passes a hook that does nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Moment {
    /// Compared, and the temporary file written and synced; nothing is replaced yet.
    Written,
    /// The held target moved to its set-aside name; the target's name is free.
    SetAside,
    /// The temporary file took the target's name; the old bytes are still at the set-aside name.
    Published,
    /// The set-aside file is marked for deletion; closing its handle deletes it.
    Marked,
    /// The set-aside file refused its mark (a read-only file), the new file left the target's
    /// name again, and the held file is not back at it yet.
    Withdrawn,
}

/// `save_file` with `moment` called at each [`Moment`] the save passes.
fn save_between(
    target: SaveTarget,
    bytes: &[u8],
    baseline: SaveBaseline<'_>,
    moment: &mut dyn FnMut(Moment),
) -> Result<(), SaveFailure> {
    let compared = match baseline {
        SaveBaseline::Replace => {
            drop(write_temporary(&target, bytes)?);
            moment(Moment::Written);
            return replace(&target);
        }
        SaveBaseline::Absent => {
            compare(&target.target, SelectedBaseline::Absent)?;
            let file = write_temporary(&target, bytes)?;
            moment(Moment::Written);
            return publish_new(&target, file, Appeared::Step);
        }
        SaveBaseline::Unchanged { bytes, missing } => {
            SelectedBaseline::Unchanged { bytes, missing }
        }
        SaveBaseline::Seen(version) => SelectedBaseline::Seen(version),
    };
    let held = pin(&target.target)?;
    save_compared(target, bytes, compared, held, moment)
}

/// Save a selected document against the same opened object checked by its caller, with a
/// baseline that compares ([`SelectedBaseline`]).
pub fn save_selected(
    selected: &crate::HeldPath,
    bytes: &[u8],
    baseline: SelectedBaseline<'_>,
) -> Result<(), SaveFailure> {
    let target = prepare_save(selected.path())?;
    let held = if selected.existing() {
        Some(
            selected
                .reader()
                .and_then(|file| file.try_clone())
                .map_err(|e| failed(SaveStep::Compare, e, None))?,
        )
    } else {
        None
    };
    save_compared(target, bytes, baseline, held, &mut |_| {})
}

fn save_compared(
    target: SaveTarget,
    bytes: &[u8],
    baseline: SelectedBaseline<'_>,
    held: Option<File>,
    moment: &mut dyn FnMut(Moment),
) -> Result<(), SaveFailure> {
    compare_file(held.as_ref(), baseline)?;
    let file = write_temporary(&target, bytes)?;
    moment(Moment::Written);
    match held {
        Some(held) => swap(&target, held, file, moment),
        None => publish_new(&target, file, Appeared::Changed),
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
    let read = read_leaf(path).and_then(|mut file| {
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

/// Replaces the held target with the synced temporary file, in an order that keeps the last
/// saved bytes under a name at every moment, also when the process ends between two steps
/// (BB-X-3): the held name moves aside to `.hbs-save-<pid>-<n>.old`; the temporary file takes
/// the target's name without replacing anything; only then is the set-aside file marked for
/// deletion, and closing the held handle deletes the old bytes. An ended process leaves the
/// old bytes at the target, the new bytes there, or the old bytes at the set-aside name.
///
/// A failure before the new name is taken moves the held file back. A file another writer
/// created at the name in the moment it was free stays, and the answer is the change on disk.
/// A set-aside file that refuses its mark (a read-only file) is not replaced: the new file,
/// which nobody else can open, leaves the name again (marked and closed), and the held file
/// moves back.
#[cfg(windows)]
fn swap(
    target: &SaveTarget,
    held: File,
    file: File,
    moment: &mut dyn FnMut(Moment),
) -> Result<(), SaveFailure> {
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
    moment(Moment::SetAside);
    if let Err(error) = crate::rename_handle_no_replace(&file, &path) {
        drop(file);
        let leftover = discard(&target.temporary);
        if error.kind() == io::ErrorKind::AlreadyExists {
            // The other writer's file stays; the compared bytes go with the held handle. When
            // they cannot be marked, they stay at the set-aside name, which the answer names.
            return match mark_deleted(&held, true) {
                Ok(()) => {
                    drop(held);
                    changed_now(&target.target, error, leftover)
                }
                Err(failure) => Err(failed(
                    SaveStep::Replace,
                    error,
                    Some(SaveLeftover {
                        path: aside,
                        failure: failure.into(),
                    }),
                )),
            };
        }
        let restored = restore(&held, &path, &aside);
        return Err(failed(SaveStep::Replace, error, restored.or(leftover)));
    }
    moment(Moment::Published);
    if let Err(error) = mark_deleted(&held, true) {
        let withdrawn = mark_deleted(&file, true);
        drop(file);
        let leftover = match withdrawn {
            Ok(()) => {
                moment(Moment::Withdrawn);
                restore(&held, &path, &aside)
            }
            Err(failure) => Some(SaveLeftover {
                path: aside,
                failure: failure.into(),
            }),
        };
        return Err(failed(SaveStep::Replace, error, leftover));
    }
    moment(Moment::Marked);
    drop(file);
    drop(held);
    Ok(())
}

#[cfg(not(windows))]
fn swap(
    target: &SaveTarget,
    held: File,
    file: File,
    _moment: &mut dyn FnMut(Moment),
) -> Result<(), SaveFailure> {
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

/// Marks this open file for deletion when its last handle closes. Requires DELETE access.
#[cfg(windows)]
pub fn delete_on_close(file: &File) -> io::Result<()> {
    mark_deleted(file, true)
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

fn compare(target: &Path, baseline: SelectedBaseline<'_>) -> Result<(), SaveFailure> {
    let file = match read_leaf(target) {
        Ok(file) => Some(file),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(failed(SaveStep::Compare, e, None)),
    };
    compare_file(file.as_ref(), baseline)
}

// A new competing leaf may be a link. Never follow it to compute a version.
fn read_leaf(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x0020_0000); // FILE_FLAG_OPEN_REPARSE_POINT
    }
    options.open(path)
}

fn compare_file(file: Option<&File>, baseline: SelectedBaseline<'_>) -> Result<(), SaveFailure> {
    let Some(mut file) = file else {
        return match baseline {
            SelectedBaseline::Unchanged {
                missing: MissingFile::Create,
                ..
            }
            | SelectedBaseline::Absent => Ok(()),
            SelectedBaseline::Seen(version) if version.is_missing() => Ok(()),
            _ => Err(SaveFailure::ChangedOnDisk {
                disk: SaveVersion::missing(),
            }),
        };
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
        if let SelectedBaseline::Unchanged { bytes, .. } = baseline {
            equal &= bytes.get(offset..offset + count) == Some(&buffer[..count]);
        }
        offset += count;
    }
    let disk = chain.finish();
    let matches = match baseline {
        SelectedBaseline::Unchanged { bytes, .. } => equal && offset == bytes.len(),
        SelectedBaseline::Absent => false,
        SelectedBaseline::Seen(version) => *version == disk,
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
        let result = save_between(target, b"imported", SaveBaseline::Absent, &mut |now| {
            if now == Moment::Written {
                fs::write(&path, b"other writer").unwrap()
            }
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
            &mut |now| {
                if now == Moment::Written {
                    second = Some(save_file(prepare_save(&path).unwrap(), b"second", baseline));
                }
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
                &mut |now| {
                    if now == Moment::Written {
                        attempt = Some(writer(&path, &theirs))
                    }
                },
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
            let result = save_between(target, b"mine", baseline, &mut |now| {
                if now == Moment::Written {
                    fs::write(&path, b"theirs").unwrap()
                }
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

    const ENDED_CASE: &str =
        "save::tests::a_process_ended_at_any_moment_of_a_replacement_keeps_the_last_saved_bytes";
    /// The `--skip` value that makes this test executable a child that ends at a moment; the
    /// moment follows it. The spaces keep it from matching any test name.
    const ENDED_CHILD: &str = "hbs-files save child ";
    const ENDED_DOCUMENT: &str = "저장 문서.hbt";
    const OLD: &str = "old bytes";
    const NEW: &str = "new bytes";
    const ENDED_LIMITS: hbs_testkit::Limits = hbs_testkit::Limits {
        case: std::time::Duration::from_secs(60),
        reap: std::time::Duration::from_secs(10),
    };
    const MOMENTS: [Moment; 5] = [
        Moment::Written,
        Moment::SetAside,
        Moment::Published,
        Moment::Marked,
        Moment::Withdrawn,
    ];

    /// What the child writes on stdout when it reaches `moment`; the parent ends it then.
    fn reached(moment: Moment) -> String {
        format!("hbs-files save reached {moment:?}\n")
    }

    /// The child: saves `NEW` over `OLD` in its working folder and, at `wanted`, says so and
    /// waits on its input, which stays open until the parent has ended this process.
    fn end_at(wanted: Moment) {
        let path = std::env::current_dir().unwrap().join(ENDED_DOCUMENT);
        let baseline = SaveBaseline::Unchanged {
            bytes: OLD.as_bytes(),
            missing: MissingFile::Refuse,
        };
        let target = prepare_save(&path).unwrap();
        let result = save_between(target, NEW.as_bytes(), baseline, &mut |now| {
            if now == wanted {
                print!("{}", reached(now));
                io::stdout().flush().unwrap();
                let _ended_first = io::stdin().read_exact(&mut [0]);
                panic!("the child was not ended at {now:?}");
            }
        });
        panic!("the save ended without reaching {wanted:?}: {result:?}");
    }

    /// Each file in `folder` by what it is (the target, the temporary file, the set-aside
    /// file) with its text, in that order of names.
    fn left_in(folder: &Path) -> Vec<(&'static str, String)> {
        let mut left: Vec<_> = fs::read_dir(folder)
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                let name = entry.file_name().into_string().unwrap();
                let kind = match name.strip_prefix(".hbs-save-") {
                    _ if name == ENDED_DOCUMENT => "target",
                    Some(rest) if rest.ends_with(".tmp") => "temporary",
                    Some(rest) if rest.ends_with(".old") => "set aside",
                    _ => panic!("a file nobody made is left: {name}"),
                };
                (kind, fs::read_to_string(entry.path()).unwrap())
            })
            .collect();
        left.sort();
        left
    }

    fn set_read_only(path: &Path, read_only: bool) {
        let mut permissions = fs::metadata(path).unwrap().permissions();
        permissions.set_readonly(read_only);
        fs::set_permissions(path, permissions).unwrap();
    }

    /// BB-X-3: a process that ends between two steps of a replacement keeps the last saved
    /// bytes. The child (this test executable again) saves new bytes over old ones and is ended
    /// from outside (`end_root_after`, the process is terminated) at one moment. What then
    /// stays beside the target is one of the judgment's three: the old bytes at the target
    /// (written), the new bytes there (published, marked), or the old bytes at the set-aside
    /// name (set aside, and the way back of a read-only target). No other file stays. Before
    /// the fix the set-aside file was marked for deletion before the new file took the name: a
    /// process ended between the two left the old bytes at no name and the new ones only at the
    /// temporary name.
    #[test]
    fn a_process_ended_at_any_moment_of_a_replacement_keeps_the_last_saved_bytes() {
        if let Some(wanted) = std::env::args().find_map(|arg| {
            let name = arg.strip_prefix(ENDED_CHILD)?.to_owned();
            MOMENTS
                .into_iter()
                .find(|moment| format!("{moment:?}") == name)
        }) {
            return end_at(wanted);
        }
        if hbs_testkit::supervise(ENDED_CASE, ENDED_LIMITS) == hbs_testkit::Role::Supervisor {
            return;
        }
        let program = std::env::current_exe().unwrap();
        // What stays: each file by what it is, with its text.
        type Left = &'static [(&'static str, &'static str)];
        let written: Left = &[("target", OLD), ("temporary", NEW)];
        let set_aside: Left = &[("set aside", OLD), ("temporary", NEW)];
        let published: Left = &[("set aside", OLD), ("target", NEW)];
        let cases: [(bool, Moment, Left); 8] = [
            (false, Moment::Written, written),
            (false, Moment::SetAside, set_aside),
            (false, Moment::Published, published),
            (false, Moment::Marked, &[("target", NEW)]),
            (true, Moment::Written, written),
            (true, Moment::SetAside, set_aside),
            (true, Moment::Published, published),
            (true, Moment::Withdrawn, &[("set aside", OLD)]),
        ];
        let mut lost = Vec::new();
        for (read_only, moment, expected) in cases {
            let folder = hbs_testkit::scratch_dir("files-save-ended");
            let path = folder.join(ENDED_DOCUMENT);
            fs::write(&path, OLD.as_bytes()).unwrap();
            set_read_only(&path, read_only);
            let args = [
                "--exact",
                ENDED_CASE,
                "--nocapture",
                "--test-threads=1",
                "--skip",
            ]
            .map(std::ffi::OsString::from)
            .into_iter()
            .chain([format!("{ENDED_CHILD}{moment:?}").into()])
            .collect::<Vec<_>>();
            let mut child = hbs_testkit::start_bounded(&program, &args, &folder, b"", ENDED_LIMITS);
            child.end_root_after(reached(moment).as_bytes());
            let ended = child.finish();
            let context = format!("{moment:?}, read-only {read_only}");
            assert_eq!(ended.exit_code, Some(99), "{context}: ended from outside");
            let expected: Vec<_> = expected
                .iter()
                .map(|(kind, text)| (*kind, (*text).to_owned()))
                .collect();
            let left = left_in(&folder);
            if left != expected {
                lost.push(format!("{context}: left {left:?}, expected {expected:?}"));
            }
            for entry in fs::read_dir(&folder).unwrap() {
                set_read_only(&entry.unwrap().path(), false);
            }
            fs::remove_dir_all(folder).unwrap();
        }
        assert!(lost.is_empty(), "{}", lost.join("\n"));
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

    /// Review FU3 (lens C, "not checked"): a save of a selected file answers every baseline it
    /// takes, the file there compared each time: other bytes and a seen absence are a change on
    /// disk with the version found and leave the file, the same bytes replace it. (`Replace` is
    /// no `SelectedBaseline`: it cannot be given.) Catches a comparison skipped for a baseline,
    /// and a selected save that panics on a value it was given.
    #[test]
    fn a_selected_save_answers_every_baseline_it_takes() {
        let root = hbs_testkit::scratch_dir("files-save-selected");
        let path = root.join("a.hbt");
        fs::write(&path, b"old").unwrap();
        let held = crate::HeldPath::open(&path, true).unwrap();
        let disk = SaveVersion::of(b"old");
        for baseline in [
            SelectedBaseline::Unchanged {
                bytes: b"other",
                missing: MissingFile::Create,
            },
            SelectedBaseline::Absent,
            SelectedBaseline::Seen(&SaveVersion::missing()),
        ] {
            let refused = save_selected(&held, b"new", baseline);
            assert_eq!(
                refused,
                Err(SaveFailure::ChangedOnDisk { disk: disk.clone() }),
                "{baseline:?}"
            );
            assert_eq!(fs::read(&path).unwrap(), b"old");
        }
        save_selected(&held, b"new", SelectedBaseline::Seen(&disk)).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        drop(held);
        fs::remove_dir_all(root).unwrap();
    }

    /// Review FU3 C-F21 (`read_leaf`): a link that stands at the name of a file being saved new
    /// is compared as the link itself, never as the file it points to: the change on disk is
    /// the link's own (empty) version, and neither the link nor its target is written. Catches
    /// a comparison that follows the link (the target's version) and a save over it.
    #[test]
    fn a_link_at_the_name_is_compared_as_itself_not_its_target() {
        use std::os::windows::fs::symlink_file;
        let root = hbs_testkit::scratch_dir("files-save-link-leaf");
        let real = root.join("real.hbt");
        fs::write(&real, b"target bytes").unwrap();
        let link = root.join("new.hbt");
        symlink_file(&real, &link).unwrap();
        let refused = save_file(prepare_save(&link).unwrap(), b"new", SaveBaseline::Absent);
        let Err(SaveFailure::ChangedOnDisk { disk }) = refused else {
            panic!("{refused:?}")
        };
        assert_ne!(disk, SaveVersion::of(b"target bytes"));
        assert_eq!(disk, SaveVersion::of(b""));
        assert_eq!(fs::read(&real).unwrap(), b"target bytes");
        assert!(
            fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        fs::remove_file(&link).unwrap();
        fs::remove_dir_all(root).unwrap();
    }
}
