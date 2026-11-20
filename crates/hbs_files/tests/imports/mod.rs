//! `read_import` (`hbs_files.md` 23) in scratch folders with Hangul and spaces in their path
//! (WU-4): a file read as exact bytes, a missing file and folder, a name of other letter case
//! (of the file, of a folder, after `..`), a file that is not UTF-8 (`valid_up_to` and the
//! excerpt counted by hand), a name that is a folder, and the written forms the path rule
//! refuses.

use std::path::PathBuf;

use hbs_files::{ImportRead, digest, read_import};

use crate::support::{make, remove, scratch, shown, write};

/// A test file `tests/부팅 시험.hbt` and the folder of the project.
fn project(prefix: &str) -> (PathBuf, PathBuf, PathBuf) {
    let (root, folder) = scratch(prefix);
    let test = folder.join("tests").join("부팅 시험.hbt");
    write(&test, "import '../명령 파일/power.hbt'\n");
    (root, folder, test)
}

#[test]
fn an_import_reads_the_exact_bytes_of_the_file_it_names() {
    let (root, folder, test) = project("files-import-read");
    let text = "group power_up\r\n  main.on\r\n";
    let target = folder.join("명령 파일").join("power.hbt");
    write(&target, text);
    let formed = folder
        .join("tests")
        .join("..")
        .join("명령 파일")
        .join("power.hbt");
    let ImportRead::File { path, file } = read_import(&test, "../명령 파일/power.hbt") else {
        panic!("not read");
    };
    assert_eq!(path, formed);
    assert_eq!(file.path, formed);
    assert_eq!(file.bytes, text.as_bytes());
    assert_eq!(file.digest, digest(text.as_bytes()));
    // Beside the test, and through `.`.
    write(&folder.join("tests").join("같은 폴더.hbt"), "");
    assert!(matches!(
        read_import(&test, "./같은 폴더.hbt"),
        ImportRead::File { path, .. } if path == folder.join("tests").join(".").join("같은 폴더.hbt")
    ));
    remove(&root);
}

#[test]
fn an_import_of_no_file_is_missing() {
    let (root, _, test) = project("files-import-missing");
    assert_eq!(read_import(&test, "없는 파일.hbt"), ImportRead::Missing);
    assert_eq!(read_import(&test, "no folder/x.hbt"), ImportRead::Missing);
    assert_eq!(
        read_import(&test, "../../없는 폴더/x.hbt"),
        ImportRead::Missing
    );
    remove(&root);
}

/// Each written segment is compared with the name on disk; a difference in letter case is
/// `CaseMismatch` with the path spelled as on disk, `..` as written.
#[test]
fn a_name_of_other_letter_case_is_a_case_mismatch() {
    let (root, folder, test) = project("files-import-case");
    write(&folder.join("Commands").join("Power.hbt"), "group x\n");
    assert_eq!(
        read_import(&test, "../commands/power.hbt"),
        ImportRead::CaseMismatch {
            on_disk: "../Commands/Power.hbt".to_owned()
        }
    );
    assert_eq!(
        read_import(&test, "../Commands/POWER.hbt"),
        ImportRead::CaseMismatch {
            on_disk: "../Commands/Power.hbt".to_owned()
        }
    );
    assert!(matches!(
        read_import(&test, "../Commands/Power.hbt"),
        ImportRead::File { .. }
    ));
    write(&folder.join("tests").join("Lib.HBT"), "");
    assert_eq!(
        read_import(&test, "lib.hbt"),
        ImportRead::CaseMismatch {
            on_disk: "Lib.HBT".to_owned()
        }
    );
    remove(&root);
}

/// A file that is not UTF-8: the longest UTF-8 prefix and the excerpt at the first byte that is
/// not. `group x␊` is 0..8, `  a ` 8..12, then FF: line 2, column 5.
#[test]
fn a_file_that_is_not_utf8_is_not_text() {
    let (root, folder, test) = project("files-import-text");
    let target = folder.join("tests").join("깨진 파일.hbt");
    write(&target, b"group x\n  a \xFF\n");
    assert_eq!(
        read_import(&test, "깨진 파일.hbt"),
        ImportRead::NotText {
            path: target,
            valid_up_to: 12,
            excerpt: shown(2, 5, r"  a \xFF"),
        }
    );
    remove(&root);
}

/// A name that is a folder is there and is not a file that reads.
#[test]
fn a_folder_is_unreadable() {
    let (root, folder, test) = project("files-import-folder");
    make(&folder.join("tests").join("폴더.hbt"));
    match read_import(&test, "폴더.hbt") {
        ImportRead::Unreadable { path, detail } => {
            assert_eq!(path, folder.join("tests").join("폴더.hbt"));
            assert!(!detail.is_empty());
        }
        other => panic!("not unreadable: {other:?}"),
    }
    remove(&root);
}

/// The written forms that `resolve_sibling` refuses, as written; nothing is looked at.
#[test]
fn a_written_path_the_rule_refuses_is_a_path_form() {
    let (root, _, test) = project("files-import-form");
    for written in [
        "",
        "a\\b.hbt",
        "/x.hbt",
        "C:x.hbt",
        "a//b.hbt",
        "a/",
        "x.hbt:stream",
    ] {
        assert_eq!(
            read_import(&test, written),
            ImportRead::PathForm {
                text: written.to_owned()
            },
            "{written:?}"
        );
    }
    remove(&root);
}
