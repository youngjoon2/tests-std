//! Immutable input publication: complete temporary -> exclusive hard link -> unlink temporary.

use crate::StoreError;
use hbs_schema::Digest;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static LAST_TEMPORARY: AtomicU64 = AtomicU64::new(0);

pub(crate) fn store(root: &Path, bytes: &[u8], digest: &Digest) -> Result<PathBuf, StoreError> {
    let actual = hbs_files::digest(bytes);
    if actual != *digest {
        return Err(StoreError::DigestMismatch {
            expected: digest.clone(),
            actual,
        });
    }
    let path = root.join(digest.hex());
    match fs::read(&path) {
        Ok(held) => return equal(path, bytes, &held),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(StoreError::Read {
                path,
                detail: error.to_string(),
            });
        }
    }
    let number = LAST_TEMPORARY
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
            value.checked_add(1)
        })
        .map_err(|_| StoreError::Write {
            path: path.clone(),
            detail: "input temporary file numbers are used up".into(),
        })?;
    let temporary = root.join(format!(".hbs-input-{}-{number}.tmp", std::process::id()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .map_err(|error| write_error(&temporary, error))?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = match written {
        Err(error) => Err(write_error(&temporary, error)),
        Ok(()) => match fs::hard_link(&temporary, &path) {
            Ok(()) => Ok(path.clone()),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => fs::read(&path)
                .map_err(|error| StoreError::Read {
                    path: path.clone(),
                    detail: error.to_string(),
                })
                .and_then(|held| equal(path, bytes, &held)),
            Err(error) => Err(write_error(&path, error)),
        },
    };
    cleanup(&temporary, result)
}

fn equal(path: PathBuf, bytes: &[u8], held: &[u8]) -> Result<PathBuf, StoreError> {
    if bytes == held {
        Ok(path)
    } else {
        Err(StoreError::Exists { path })
    }
}

fn write_error(path: &Path, error: io::Error) -> StoreError {
    StoreError::Write {
        path: path.to_path_buf(),
        detail: error.to_string(),
    }
}

fn cleanup(temporary: &Path, result: Result<PathBuf, StoreError>) -> Result<PathBuf, StoreError> {
    match fs::remove_file(temporary) {
        Ok(()) => result,
        Err(error) => Err(StoreError::Write {
            path: temporary.to_path_buf(),
            detail: match result {
                Ok(published) => format!(
                    "input published: {}; removing the temporary file failed: {error}",
                    published.display()
                ),
                Err(original) => {
                    format!("{original:?}; removing the temporary file failed: {error}")
                }
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Catches cleanup replacing an earlier failure, or falsely reporting a published input as absent.
    #[test]
    fn cleanup_failure_keeps_the_original_failure_or_the_successful_publication() {
        let root = hbs_testkit::scratch_dir("input-cleanup");
        let temporary = root.join("example.tmp");
        fs::create_dir(&temporary).unwrap();
        let target = root.join("example-input");
        let original = StoreError::Exists {
            path: target.clone(),
        };
        let failure = cleanup(&temporary, Err(original.clone()));
        assert!(
            matches!(failure, Err(StoreError::Write { ref path, ref detail }) if *path == temporary && detail.contains(&format!("{original:?}")) && detail.contains("removing the temporary file failed"))
        );
        let published = cleanup(&temporary, Ok(target));
        assert!(
            matches!(published, Err(StoreError::Write { ref detail, .. }) if detail.contains("input published") && detail.contains("removing the temporary file failed"))
        );
        fs::remove_dir_all(root).unwrap();
    }
}
