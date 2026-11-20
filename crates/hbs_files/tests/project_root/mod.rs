//! `find_project` and `project_pack_place` (`hbs_files.md`, project root): the nearest
//! folder above a file that holds a file named `hbstudio.toml`, in scratch folders with Hangul
//! and spaces (WU-4) and on the example project; `None` as a value.

use std::fs;
use std::path::{Path, PathBuf};

use hbs_files::fixtures::example_project;
use hbs_files::{PROJECT_FILE, find_project, project_pack_place};
use hbs_testkit::scratch_dir;

fn make(folder: &Path) {
    if let Err(error) = fs::create_dir_all(folder) {
        panic!("creating {} failed: {error}", folder.display());
    }
}

fn write(path: &Path, text: &str) {
    if let Err(error) = fs::write(path, text) {
        panic!("writing {} failed: {error}", path.display());
    }
}

#[test]
fn the_nearest_folder_with_the_project_file_is_the_project() {
    let scratch = scratch_dir("files-project");
    let project = scratch.join("프로젝트 폴더");
    let deep = project.join("tests").join("깊은 폴더");
    make(&deep);
    write(&project.join(PROJECT_FILE), "schema = 1\n");
    let test = deep.join("a b.hbt");
    assert_eq!(find_project(&test), Ok(Some(project.clone())));
    // The file need not exist: the walk starts at its folder.
    assert_eq!(
        find_project(&project.join("x.hbt")),
        Ok(Some(project.clone()))
    );
    // A nearer project file wins.
    let inner = project.join("tests");
    write(&inner.join(PROJECT_FILE), "schema = 1\n");
    assert_eq!(find_project(&test), Ok(Some(inner)));
    fs::remove_dir_all(scratch).unwrap();
}

/// A folder named `hbstudio.toml` is not a project file; the walk goes on above it.
#[test]
fn a_folder_with_the_project_name_is_not_a_project_file() {
    let scratch = scratch_dir("files-project-folder");
    let project = scratch.join("project");
    let deep = project.join("tests");
    make(&deep.join(PROJECT_FILE));
    write(&project.join(PROJECT_FILE), "schema = 1\n");
    assert_eq!(find_project(&deep.join("t.hbt")), Ok(Some(project)));
    fs::remove_dir_all(scratch).unwrap();
}

/// The path is walked as given: a relative path is walked up to the folder it is relative to
/// (here the crate's folder, which holds no project file), and no project is a value.
#[test]
fn no_project_is_a_value() {
    assert_eq!(
        find_project(Path::new("no_such_folder/tests/t.hbt")),
        Ok(None)
    );
    assert_eq!(find_project(Path::new("t.hbt")), Ok(None));
    assert_eq!(find_project(Path::new("")), Ok(None));
}

/// The example project is found from its test files.
#[test]
fn the_example_project_is_the_project_of_its_tests() {
    let example = example_project();
    assert!(example.join(PROJECT_FILE).is_file());
    assert_eq!(
        find_project(&example.join("tests").join("boot.hbt")),
        Ok(Some(example.clone()))
    );
    assert_eq!(
        project_pack_place(&example),
        example.join(".hbstudio").join("packs")
    );
    assert!(
        project_pack_place(&example)
            .join("acme.relay8")
            .join("pack.toml")
            .is_file()
    );
}

/// The pack place is formed, never looked up.
#[test]
fn the_pack_place_is_formed_from_the_project_folder() {
    let project = PathBuf::from("어디 없는 폴더");
    assert_eq!(
        project_pack_place(&project),
        PathBuf::from("어디 없는 폴더")
            .join(".hbstudio")
            .join("packs")
    );
}
