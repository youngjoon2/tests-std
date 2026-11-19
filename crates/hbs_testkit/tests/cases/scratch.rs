//! `scratch_dir`: new, empty, exclusive folders under the workspace's `target\testkit\`.

use super::support::{assert_holds, panic_message};
use hbs_testkit::scratch_dir;
use std::{fs, path::Path};

#[test]
fn each_call_creates_a_new_empty_folder_under_target_testkit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .unwrap()
        .join("target")
        .join("testkit");
    let first = scratch_dir("scratch-test");
    let second = scratch_dir("scratch-test");
    assert_ne!(first, second);
    for folder in [&first, &second] {
        assert_eq!(folder.parent(), Some(root.as_path()));
        let name = folder.file_name().unwrap().to_str().unwrap();
        assert!(
            name.starts_with(&format!("scratch-test-{}-", std::process::id())),
            "{name}"
        );
        assert_eq!(fs::read_dir(folder).unwrap().count(), 0);
    }
    fs::write(first.join("kept"), b"first").unwrap();
    fs::remove_dir_all(&second).unwrap();
    assert_eq!(fs::read(first.join("kept")).unwrap(), b"first");
    fs::remove_dir_all(&first).unwrap();
}

#[test]
fn a_prefix_that_is_not_a_plain_name_is_refused() {
    for prefix in ["", "a/b", "a\\b", "..", "a b", "한글", &"x".repeat(33)] {
        let message = panic_message(|| {
            scratch_dir(prefix);
        });
        assert_holds(&message, &["scratch_dir prefix", "ASCII letters, digits"]);
    }
}
