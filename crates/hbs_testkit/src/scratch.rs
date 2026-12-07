//! Scratch folders under the workspace's `target\testkit\` (TS-12, AR-6).
//!
//! A folder belongs to whoever created it: ownership is established only by a successful
//! `create_dir`. A name that is already taken is never reused, opened, overwritten or removed;
//! the next free name is taken instead.

use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

/// Longest prefix `scratch_dir` accepts, so that folder paths stay short.
const PREFIX_MAX: usize = 32;

static NEXT: AtomicU64 = AtomicU64::new(0);

/// Creates a new, empty folder `target\testkit\<prefix>-<process id>-<n>[-<k>]` of the
/// workspace and returns its absolute path.
///
/// The folder is created exclusively: when the name is taken (another test, an earlier run),
/// the next suffix is tried and the existing folder is left as it is. The caller removes its
/// folder when its test succeeds and keeps it for diagnosis when it fails.
///
/// # Panics
///
/// When `prefix` is empty, longer than 32 bytes or holds anything but ASCII letters, digits,
/// `-` and `_`, or when the folder cannot be created.
pub fn scratch_dir(prefix: &str) -> PathBuf {
    check_prefix(prefix);
    let root = testkit_root();
    if let Err(error) = fs::create_dir_all(&root) {
        panic!(
            "creating the scratch root {} failed: {error}",
            root.display()
        );
    }
    let stem = format!(
        "{prefix}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    reserve(&root, &stem)
}

fn check_prefix(prefix: &str) {
    let valid = !prefix.is_empty()
        && prefix.len() <= PREFIX_MAX
        && prefix
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
    if !valid {
        panic!(
            "scratch_dir prefix {prefix:?}: use 1 to {PREFIX_MAX} ASCII letters, digits, '-' or '_'"
        );
    }
}

/// `<workspace>\target\testkit`, from this crate's manifest folder `<workspace>\crates\hbs_testkit`.
pub(crate) fn testkit_root() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    match manifest.parent().and_then(Path::parent) {
        Some(workspace) => workspace.join("target").join("testkit"),
        None => panic!(
            "the manifest folder {} of hbs_testkit has no workspace two levels up",
            manifest.display()
        ),
    }
}

/// Creates `root\<stem>`, or `root\<stem>-1`, `root\<stem>-2`, ... when the name is taken.
pub(crate) fn reserve(root: &Path, stem: &str) -> PathBuf {
    let mut suffix: u64 = 0;
    loop {
        let name = if suffix == 0 {
            stem.to_owned()
        } else {
            format!("{stem}-{suffix}")
        };
        let path = root.join(name);
        match fs::create_dir(&path) {
            Ok(()) => return path,
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                suffix = match suffix.checked_add(1) {
                    Some(next) => next,
                    None => panic!(
                        "no free scratch folder name for {stem} in {}",
                        root.display()
                    ),
                };
            }
            Err(error) => panic!(
                "creating the scratch folder {} failed: {error}",
                path.display()
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_taken_name_is_skipped_and_its_folder_left_as_it_was() {
        let root = scratch_dir("reserve");
        let first = reserve(&root, "same");
        fs::write(first.join("sentinel"), b"earlier run").unwrap();
        let second = reserve(&root, "same");
        let third = reserve(&root, "same");
        assert_eq!(first, root.join("same"));
        assert_eq!(second, root.join("same-1"));
        assert_eq!(third, root.join("same-2"));
        assert_eq!(fs::read(first.join("sentinel")).unwrap(), b"earlier run");
        assert_eq!(fs::read_dir(&second).unwrap().count(), 0);
        fs::remove_dir_all(&second).unwrap();
        // A freed name is taken again only after the names before it were tried.
        assert_eq!(reserve(&root, "same"), second);
        assert_eq!(fs::read(first.join("sentinel")).unwrap(), b"earlier run");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_root_is_the_workspace_target_folder() {
        let root = testkit_root();
        assert!(root.ends_with("target/testkit"), "{}", root.display());
        assert!(
            root.parent()
                .and_then(Path::parent)
                .unwrap()
                .join("Cargo.toml")
                .is_file()
        );
    }
}
