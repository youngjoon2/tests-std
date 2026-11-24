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
                io::Error::other("임시 파일 번호를 모두 사용했다"),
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
pub fn save_file(
    target: SaveTarget,
    bytes: &[u8],
    baseline: SaveBaseline<'_>,
) -> Result<(), SaveFailure> {
    compare(&target.target, baseline)?;
    write_and_publish(target, bytes, matches!(baseline, SaveBaseline::Absent))
}

fn write_and_publish(
    target: SaveTarget,
    bytes: &[u8],
    require_absent: bool,
) -> Result<(), SaveFailure> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(windows)]
    if require_absent {
        use std::os::windows::fs::OpenOptionsExt;
        // GENERIC_WRITE and DELETE let the same handle publish the fully synced file.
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
    #[cfg(windows)]
    if require_absent {
        let publish = std::path::absolute(&target.target)
            .and_then(|path| crate::rename_handle_no_replace(&file, &path));
        drop(file);
        return publish
            .map_err(|error| failed(SaveStep::Replace, error, discard(&target.temporary)));
    }
    drop(file);
    #[cfg(not(windows))]
    if require_absent {
        fs::hard_link(&target.temporary, &target.target)
            .map_err(|e| failed(SaveStep::Replace, e, discard(&target.temporary)))?;
        return fs::remove_file(&target.temporary).map_err(|e| failed(SaveStep::Replace, e, None));
    }
    replace(&target)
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
        compare(&path, SaveBaseline::Absent).unwrap();
        fs::write(&path, b"other writer").unwrap();
        assert!(matches!(
            write_and_publish(target, b"imported", true),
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
