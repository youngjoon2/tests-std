//! The save of `hbs fmt` (`hbs_cli.md` 19.2, ER-7): the file is compared with the bytes that
//! were read, then the new bytes go to a temporary file beside the target, which then replaces
//! it. A file that changed on disk after it was read is not written. A failed save leaves the
//! old bytes, and the temporary file it made is removed; when removing it fails too, the file
//! stays and the failure says so.
//!
//! The steps are those of the editor's save (`hbs_workspace.md` 3.7, item 4), and the
//! temporary file has the same name form, `.hbs-save-<process>-<n>.tmp`, so a file left behind
//! is known by its name.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// The step of a save that failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SaveStep {
    /// Opening and reading the target to compare it with the bytes that were read.
    Compare,
    /// Creating the temporary file beside the target (exclusively), writing the bytes and
    /// flushing them.
    WriteTemporary,
    /// Replacing the target with the temporary file.
    Replace,
}

/// A temporary file that a failed save made and could not remove, and the system's text of
/// why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Leftover {
    pub path: PathBuf,
    pub detail: String,
}

/// Why a save wrote nothing to the target. The target holds the bytes it held before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SaveFailure {
    /// The file at the target is not the bytes that were read, or is gone: something else
    /// changed it after it was read. Nothing was made or written.
    ChangedOnDisk,
    /// A step failed: the system's text of the failure, and the temporary file left behind,
    /// if any.
    Step {
        step: SaveStep,
        detail: String,
        leftover: Option<Leftover>,
    },
}

/// The temporary file beside `target` of the `number`-th save that one call of `fmt` in this
/// process began.
pub(crate) fn temporary_beside(target: &Path, number: u64) -> PathBuf {
    target.with_file_name(format!(".hbs-save-{}-{number}.tmp", std::process::id()))
}

/// Writes `bytes` to `target` through `temporary`, when `target` still holds `read`, the bytes
/// it was read with: compares the file with `read`, creates `temporary` (it must not exist),
/// writes and flushes the bytes, and renames it over `target`. A crash leaves the old file or
/// the new one, never a cut one.
pub(crate) fn save(
    bytes: &[u8],
    read: &[u8],
    target: &Path,
    temporary: &Path,
) -> Result<(), SaveFailure> {
    let failed = |step, error: &std::io::Error, leftover| SaveFailure::Step {
        step,
        detail: error.to_string(),
        leftover,
    };
    if !holds(target, read).map_err(|error| failed(SaveStep::Compare, &error, None))? {
        return Err(SaveFailure::ChangedOnDisk);
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temporary)
        .map_err(|error| failed(SaveStep::WriteTemporary, &error, None))?;
    // From here on the temporary file exists and is this save's.
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    if let Err(error) = written {
        return Err(failed(SaveStep::WriteTemporary, &error, discard(temporary)));
    }
    if let Err(error) = fs::rename(temporary, target) {
        return Err(failed(SaveStep::Replace, &error, discard(temporary)));
    }
    Ok(())
}

/// The first step: whether the file at `target` is exactly `read`. At most one byte more than
/// `read` is read, which is enough to see that the file is longer. A file that is gone does not
/// hold `read`; any other failure to open or read it is the step's failure. The file is closed
/// before the answer, so it does not stand in the way of the replace.
fn holds(target: &Path, read: &[u8]) -> std::io::Result<bool> {
    let file = match File::open(target) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    let mut disk = Vec::with_capacity(read.len() + 1);
    file.take(read.len() as u64 + 1).read_to_end(&mut disk)?;
    Ok(disk == read)
}

/// Removes the temporary file of a failed save; the file and the reason when it stays.
fn discard(temporary: &Path) -> Option<Leftover> {
    fs::remove_file(temporary).err().map(|error| Leftover {
        path: temporary.to_path_buf(),
        detail: error.to_string(),
    })
}

#[cfg(test)]
mod tests {
    //! The ends of a save (ER-7). The slips these catch: a save that writes the target in
    //! place, a save that writes over a file that changed after it was read (or makes again a
    //! file that is gone), a compare that reads only part of the file, a failed save that
    //! leaves its temporary file or changes the target, and a save that takes over (or
    //! removes) a file it did not make.

    use std::fs::{self, File, OpenOptions};
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::Path;

    use hbs_testkit::scratch_dir;

    use super::{SaveFailure, SaveStep, save, temporary_beside};

    /// `FILE_SHARE_READ` of Win32: other handles may read the file, but not write or delete it.
    const SHARE_READ_ONLY: u32 = 0x0000_0001;

    /// No sharing: no other handle may open the file at all.
    const SHARE_NONE: u32 = 0;

    /// `target` held open for reading and shared as `share` says, while the file lives.
    fn hold(target: &Path, share: u32) -> File {
        OpenOptions::new()
            .read(true)
            .share_mode(share)
            .open(target)
            .unwrap()
    }

    fn names_in(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    /// The step of a failure, and that it left no temporary file.
    fn step_of(failure: SaveFailure) -> SaveStep {
        match failure {
            SaveFailure::Step {
                step,
                detail,
                leftover,
            } => {
                assert!(!detail.is_empty());
                assert_eq!(leftover, None);
                step
            }
            SaveFailure::ChangedOnDisk => panic!("a step's failure, not ChangedOnDisk"),
        }
    }

    #[test]
    fn a_save_replaces_the_target_and_leaves_no_temporary_file() {
        let folder = scratch_dir("cli-save").join("저장 폴더");
        fs::create_dir(&folder).unwrap();
        let target = folder.join("a b.hbt");
        fs::write(&target, b"old").unwrap();
        let temporary = temporary_beside(&target, 1);
        assert_eq!(temporary.parent(), Some(folder.as_path()));
        assert_eq!(
            temporary.file_name().unwrap().to_str().unwrap(),
            format!(".hbs-save-{}-1.tmp", std::process::id())
        );
        assert_eq!(save(b"new\r\n", b"old", &target, &temporary), Ok(()));
        assert_eq!(fs::read(&target).unwrap(), b"new\r\n");
        assert_eq!(names_in(&folder), ["a b.hbt"]);
        fs::remove_dir_all(folder.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_file_that_changed_after_it_was_read_is_not_written() {
        let folder = scratch_dir("cli-save-changed");
        let target = folder.join("a.hbt");
        let temporary = temporary_beside(&target, 1);
        // Other bytes of the same length, more bytes, fewer bytes, and none at all.
        for disk in [&b"olD"[..], b"old ", b"ol", b""] {
            fs::write(&target, disk).unwrap();
            assert_eq!(
                save(b"new", b"old", &target, &temporary),
                Err(SaveFailure::ChangedOnDisk),
                "{disk:?}"
            );
            assert_eq!(fs::read(&target).unwrap(), disk, "{disk:?}");
            assert_eq!(names_in(&folder), ["a.hbt"], "{disk:?}");
        }
        // A file that is gone is not made again.
        fs::remove_file(&target).unwrap();
        assert_eq!(
            save(b"new", b"old", &target, &temporary),
            Err(SaveFailure::ChangedOnDisk)
        );
        assert!(names_in(&folder).is_empty());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_target_that_cannot_be_read_fails_the_compare_and_nothing_is_made() {
        let folder = scratch_dir("cli-save-unread");
        let target = folder.join("a.hbt");
        fs::write(&target, b"old").unwrap();
        let held = hold(&target, SHARE_NONE);
        let temporary = temporary_beside(&target, 2);
        let failure = save(b"new", b"old", &target, &temporary).unwrap_err();
        drop(held);
        assert_eq!(step_of(failure), SaveStep::Compare);
        assert_eq!(fs::read(&target).unwrap(), b"old");
        assert_eq!(names_in(&folder), ["a.hbt"]);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_temporary_name_that_is_taken_fails_its_step_and_is_not_touched() {
        let folder = scratch_dir("cli-save-taken");
        let target = folder.join("a.hbt");
        fs::write(&target, b"old").unwrap();
        let temporary = temporary_beside(&target, 1);
        fs::write(&temporary, b"somebody else's").unwrap();
        let failure = save(b"new", b"old", &target, &temporary).unwrap_err();
        assert_eq!(step_of(failure), SaveStep::WriteTemporary);
        assert_eq!(fs::read(&target).unwrap(), b"old");
        assert_eq!(fs::read(&temporary).unwrap(), b"somebody else's");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_target_that_cannot_be_replaced_keeps_its_bytes_and_the_temporary_file_goes() {
        let folder = scratch_dir("cli-save-held");
        let target = folder.join("a.hbt");
        fs::write(&target, b"old").unwrap();
        // Shared for reading: the compare reads it, the replace cannot happen.
        let held = hold(&target, SHARE_READ_ONLY);
        let temporary = temporary_beside(&target, 3);
        let failure = save(b"new", b"old", &target, &temporary).unwrap_err();
        drop(held);
        assert_eq!(step_of(failure), SaveStep::Replace);
        assert_eq!(fs::read(&target).unwrap(), b"old");
        assert_eq!(names_in(&folder), ["a.hbt"]);
        fs::remove_dir_all(&folder).unwrap();
    }
}
