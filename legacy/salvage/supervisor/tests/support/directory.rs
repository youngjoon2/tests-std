//! TS-12: ownership is established only by exclusive creation.
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);

pub fn reserve(root: &Path, stem: &str) -> PathBuf {
    for suffix in 0_u64.. {
        let path = root.join(format!("{stem}-{suffix}"));
        match fs::create_dir(&path) {
            Ok(()) => return path,
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(error) => panic!("reserve test directory {path:?}: {error}"),
        }
    }
    panic!("test directory suffix exhausted")
}

pub fn new(prefix: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates")
        .parent()
        .expect("workspace")
        .join("target");
    reserve(
        &root,
        &format!(
            "{prefix}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ),
    )
}

#[test]
fn collision_preserves_previous_contents_and_success_removes_own_directory() {
    let root = new("T048-directory-test");
    let old = reserve(&root, "same");
    fs::write(old.join("sentinel"), b"previous run").expect("sentinel");
    let fresh = reserve(&root, "same");
    assert_ne!(old, fresh);
    assert_eq!(
        fs::read(old.join("sentinel")).expect("old contents"),
        b"previous run"
    );
    assert_eq!(fs::read_dir(&fresh).expect("fresh directory").count(), 0);
    fs::remove_dir_all(&fresh).expect("remove successful own directory");
    assert!(!fresh.exists());
    assert!(old.join("sentinel").exists());
    fs::remove_dir_all(root).expect("remove fixture owned by this test");
}
