//! The save of `hbs fmt` (`hbs_cli.md` 19.2, ER-7): the bytes go to a temporary file beside the
//! target, which then replaces it. A failed save leaves the old bytes, and the temporary file
//! it made is removed; when removing it fails too, the file stays and the failure says so.
//!
//! The steps are those of the editor's save (`hbs_workspace.md` 3.7, items 4.2 and 4.3), and the
//! temporary file has the same name form, `.hbs-save-<process>-<n>.tmp`, so a file left behind
//! is known by its name.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

/// The step of a save that failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SaveStep {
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

/// A failed save: the step, the system's text of the failure, and the temporary file left
/// behind, if any. The target holds the bytes it held before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SaveFailure {
    pub step: SaveStep,
    pub detail: String,
    pub leftover: Option<Leftover>,
}

/// The temporary file beside `target` of the `number`-th save that one call of `fmt` in this
/// process began.
pub(crate) fn temporary_beside(target: &Path, number: u64) -> PathBuf {
    target.with_file_name(format!(".hbs-save-{}-{number}.tmp", std::process::id()))
}

/// Writes `bytes` to `target` through `temporary`: creates `temporary` (it must not exist),
/// writes and flushes the bytes, and renames it over `target`. A crash leaves the old file or
/// the new one, never a cut one.
pub(crate) fn save(bytes: &[u8], target: &Path, temporary: &Path) -> Result<(), SaveFailure> {
    let failed = |step, error: &std::io::Error, leftover| SaveFailure {
        step,
        detail: error.to_string(),
        leftover,
    };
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

/// Removes the temporary file of a failed save; the file and the reason when it stays.
fn discard(temporary: &Path) -> Option<Leftover> {
    fs::remove_file(temporary).err().map(|error| Leftover {
        path: temporary.to_path_buf(),
        detail: error.to_string(),
    })
}

#[cfg(test)]
mod tests {
    //! The three ends of a save (ER-7). The slips these catch: a save that writes the target in
    //! place, a failed save that leaves its temporary file or changes the target, and a save
    //! that takes over (or removes) a file it did not make.

    use std::fs::{self, File, OpenOptions};
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::Path;

    use hbs_testkit::scratch_dir;

    use super::{SaveStep, save, temporary_beside};

    /// `FILE_SHARE_READ` of Win32: other handles may read the file, but not write or delete it.
    const SHARE_READ_ONLY: u32 = 0x0000_0001;

    /// `target` held open for reading and shared for reading only: it cannot be replaced while
    /// the file lives.
    fn hold(target: &Path) -> File {
        OpenOptions::new()
            .read(true)
            .share_mode(SHARE_READ_ONLY)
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
        assert_eq!(save(b"new\r\n", &target, &temporary), Ok(()));
        assert_eq!(fs::read(&target).unwrap(), b"new\r\n");
        assert_eq!(names_in(&folder), ["a b.hbt"]);
        fs::remove_dir_all(folder.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_temporary_name_that_is_taken_fails_the_first_step_and_is_not_touched() {
        let folder = scratch_dir("cli-save-taken");
        let target = folder.join("a.hbt");
        fs::write(&target, b"old").unwrap();
        let temporary = temporary_beside(&target, 1);
        fs::write(&temporary, b"somebody else's").unwrap();
        let failure = save(b"new", &target, &temporary).unwrap_err();
        assert_eq!(failure.step, SaveStep::WriteTemporary);
        assert_eq!(failure.leftover, None);
        assert_eq!(fs::read(&target).unwrap(), b"old");
        assert_eq!(fs::read(&temporary).unwrap(), b"somebody else's");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_target_that_cannot_be_replaced_keeps_its_bytes_and_the_temporary_file_goes() {
        let folder = scratch_dir("cli-save-held");
        let target = folder.join("a.hbt");
        fs::write(&target, b"old").unwrap();
        let held = hold(&target);
        let temporary = temporary_beside(&target, 3);
        let failure = save(b"new", &target, &temporary).unwrap_err();
        drop(held);
        assert_eq!(failure.step, SaveStep::Replace);
        assert_eq!(failure.leftover, None);
        assert!(!failure.detail.is_empty());
        assert_eq!(fs::read(&target).unwrap(), b"old");
        assert_eq!(names_in(&folder), ["a.hbt"]);
        fs::remove_dir_all(&folder).unwrap();
    }
}
