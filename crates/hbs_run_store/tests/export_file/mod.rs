//! FX-RES (judgment 97; FR-UXB-34): the file a person chose for a record's export. It is written
//! whole, never over a file nobody was asked about, and replaces only the bytes the person saw.

use hbs_run_store::{ExportStep, ExportWriteError, write_export};
use std::fs;

/// The names in `folder`: no temporary file of a save stays beside the export.
fn names(folder: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap_or_else(|e| panic!("{e}"))
        .map(|entry| {
            entry
                .unwrap_or_else(|e| panic!("{e}"))
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// Catches an export written over a file that was there (the person was not asked), a
/// replacement that overwrites bytes that changed after the person saw them, and a save that
/// leaves its temporary file. A new name gets exactly the bytes; a file already there is the
/// answer `Exists` and stays as it was; its version replaces exactly it; once it changed, the
/// old version is `Exists` again with the new one; a seen file that is gone is no file to
/// replace, and the export is written new.
#[test]
fn an_export_is_written_new_and_replaces_only_the_file_the_person_saw() {
    let scratch = crate::support::scratch("run-store-export");
    let folder = scratch.join("내보낸 기록");
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    let path = folder.join("기록 1.csv");
    let bytes = b"export_version,kind\r\n2,run\r\n";
    assert_eq!(write_export(&path, bytes, None), Ok(()));
    assert_eq!(fs::read(&path).unwrap_or_default(), bytes);
    // The same name again: the file is there and nothing is written.
    let Err(ExportWriteError::Exists { version }) = write_export(&path, b"other", None) else {
        panic!("a second export overwrote the file without asking");
    };
    assert_eq!(fs::read(&path).unwrap_or_default(), bytes);
    // The person saw it and agreed: exactly that file is replaced.
    assert_eq!(write_export(&path, b"second", Some(&version)), Ok(()));
    assert_eq!(fs::read(&path).unwrap_or_default(), b"second");
    // The version seen before the replacement is not the file now.
    let Err(ExportWriteError::Exists { version: now }) =
        write_export(&path, b"third", Some(&version))
    else {
        panic!("a stale version replaced the changed file");
    };
    assert_ne!(now, version);
    assert_eq!(fs::read(&path).unwrap_or_default(), b"second");
    // The seen file is gone: there is nothing to replace, and the export is a new file.
    fs::remove_file(&path).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(write_export(&path, b"fourth", Some(&now)), Ok(()));
    assert_eq!(fs::read(&path).unwrap_or_default(), b"fourth");
    assert_eq!(names(&folder), ["기록 1.csv"]);
    crate::support::remove(&scratch);
}

/// Catches a failed write that says nothing of where: a folder that does not exist is the
/// error of that path and its step, with the system's text, and no file is made.
#[test]
fn a_write_that_fails_names_the_path_and_the_step() {
    let scratch = crate::support::scratch("run-store-export-fail");
    let path = scratch.join("없는 폴더").join("기록.xml");
    let Err(ExportWriteError::Write {
        path: failed,
        step,
        detail,
        leftover,
    }) = write_export(&path, b"<x/>", None)
    else {
        panic!("a write into a missing folder did not fail");
    };
    assert_eq!(failed, path);
    assert_eq!(step, ExportStep::WriteTemporary);
    assert!(!detail.is_empty());
    assert_eq!(leftover, None);
    assert!(!scratch.join("없는 폴더").exists());
    crate::support::remove(&scratch);
}
