//! `find_project` and `project_pack_place` (`hbs_files.md`, project root): the nearest
//! folder above a file that holds a file named `hbstudio.toml`, in scratch folders with Hangul
//! and spaces (WU-4) and on the example project; `None` as a value; a path that is not
//! absolute or that holds `..` refused before anything is looked at.

use std::fs;
use std::path::{Path, PathBuf};

use hbs_files::fixtures::example_project;
use hbs_files::{FindProjectError, PROJECT_FILE, find_project, project_pack_place};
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

/// An absolute path with no project file above it gives no project, as a value. The scratch
/// folder lies in the build folder of this worktree; the test first makes sure that no folder
/// above it holds a project file.
#[test]
fn no_project_is_a_value() {
    let scratch = scratch_dir("files-project-none");
    let deep = scratch.join("빈 폴더").join("tests");
    make(&deep);
    for folder in deep.ancestors() {
        assert!(
            !folder.join(PROJECT_FILE).is_file(),
            "precondition: {} holds a project file",
            folder.display()
        );
    }
    assert!(deep.is_absolute(), "{}", deep.display());
    assert_eq!(find_project(&deep.join("t.hbt")), Ok(None));
    fs::remove_dir_all(scratch).unwrap();
}

/// A path that is not absolute is refused, whatever it would find from the current folder:
/// relative to the current folder, to the root of the current drive (`\x`), or to the current
/// folder of a drive (`C:x`). A relative path with `..` is refused for being relative.
#[test]
fn a_path_that_is_not_absolute_is_refused() {
    for text in [
        "t.hbt",
        "",
        "no_such_folder/tests/t.hbt",
        r"tests\t.hbt",
        r"\x\t.hbt",
        "C:x.hbt",
        "../t.hbt",
    ] {
        assert_eq!(
            find_project(Path::new(text)),
            Err(FindProjectError::NotAbsolute),
            "{text:?}"
        );
    }
}

/// An absolute path with a `..` segment is refused: walking its text up would pass folders
/// that are not above the file on disk. Here the file is `<scratch>\q\t.hbt`, which has no
/// project; the text `<scratch>\p\x\..\..\q\t.hbt` walked up would reach `<scratch>\p\x\..`,
/// the folder `p` that holds a project file.
#[test]
fn a_path_with_a_parent_segment_is_refused() {
    let scratch = scratch_dir("files-project-parent");
    let other = scratch.join("p");
    make(&other.join("x"));
    make(&scratch.join("q"));
    write(&other.join(PROJECT_FILE), "schema = 1\n");
    let written = other
        .join("x")
        .join("..")
        .join("..")
        .join("q")
        .join("t.hbt");
    assert!(written.is_absolute(), "{}", written.display());
    assert_eq!(find_project(&written), Err(FindProjectError::ParentSegment));
    // Refused even where the first folder looked at, `p\x\..`, would be the project `p`.
    let inside = other.join("x").join("..").join("t.hbt");
    assert_eq!(find_project(&inside), Err(FindProjectError::ParentSegment));
    // The same file written without the segments has no project.
    assert_eq!(find_project(&scratch.join("q").join("t.hbt")), Ok(None));
    fs::remove_dir_all(scratch).unwrap();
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
