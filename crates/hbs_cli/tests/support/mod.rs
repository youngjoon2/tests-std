//! Paths the tests share.

use std::path::{Path, PathBuf};

/// The repository root: two levels above this crate's manifest folder.
pub fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// A path in the repository from `/`-separated segments.
pub fn in_repository(relative: &str) -> PathBuf {
    let mut path = repository();
    for segment in relative.split('/') {
        path.push(segment);
    }
    path
}

/// A folder under this crate's test scratch folder that no test creates, with Hangul and a
/// space in its name (WU-4). The caller checks that it is still absent afterwards.
pub fn absent(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("hbs_cli 실행 기록-{name}-{}", std::process::id()));
    assert!(!path.exists(), "{} exists before the test", path.display());
    path
}
