//! Checks of the test means and of two platform statements the service is built on (plan
//! S1-CG 5, statements 6 and 7). They run on every build, so a machine where a statement does
//! not hold fails here and not only in the behaviour tests.

use std::cell::RefCell;
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::PathBuf;
use std::rc::Rc;

use gpui::{AppContext, Context, EventEmitter, TestAppContext};
use hbs_workspace::fixtures::{
    DOC_CRLF_BOM, DOC_LF, FILE_NAMES, PROJECT_EMPTY_FOLDERS, PROJECT_FILES,
};

use super::{
    Scratch, app_folders, file_names, hold_target_open, remove_target_folder, write_project,
};

/// The outcome of a read, as a comparable value.
type ReadOutcome = Result<Vec<u8>, ErrorKind>;

/// A small entity that reads a file the way the service reads a document: the read on the
/// background executor, the result applied and emitted on the foreground.
struct ReadProbe {
    outcome: Option<ReadOutcome>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ProbeRead(ReadOutcome);

impl EventEmitter<ProbeRead> for ReadProbe {}

impl ReadProbe {
    fn start(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let read =
            cx.background_spawn(async move { fs::read(&path).map_err(|error| error.kind()) });
        cx.spawn(async move |this, cx| {
            let outcome = read.await;
            let applied = this.update(cx, |probe, cx| {
                probe.outcome = Some(outcome.clone());
                cx.emit(ProbeRead(outcome));
            });
            if let Err(error) = applied {
                panic!("the probe was released before its read ended: {error}");
            }
        })
        .detach();
    }
}

/// Statement 6: the test platform runs a `std::fs` closure given to the background executor,
/// and the foreground task that applies its result, when the test calls `run_until_parked`.
/// Before that nothing of the read is observable.
#[gpui::test]
fn a_background_file_read_is_applied_on_the_foreground_when_the_test_parks(
    cx: &mut TestAppContext,
) {
    let scratch = Scratch::new("ws-probe");
    let path = scratch.write(&FILE_NAMES, DOC_CRLF_BOM);
    let probe = cx.new(|_| ReadProbe { outcome: None });
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    let _subscription = cx.update(|cx| {
        cx.subscribe(&probe, move |_, event: &ProbeRead, _| {
            sink.borrow_mut().push(event.clone());
        })
    });

    probe.update(cx, |probe, cx| probe.start(path.clone(), cx));
    assert_eq!(probe.read_with(cx, |probe, _| probe.outcome.clone()), None);
    assert!(seen.borrow().is_empty());

    cx.run_until_parked();
    let read = Ok(DOC_CRLF_BOM.to_vec());
    assert_eq!(
        probe.read_with(cx, |probe, _| probe.outcome.clone()),
        Some(read.clone())
    );
    assert_eq!(*seen.borrow(), [ProbeRead(read)]);
    scratch.finish();
}

/// Statement 7: `std::fs::canonicalize` gives one path for two spellings (with `.` and with
/// `..`) and two letter cases of the path of an existing file in a folder with Hangul and
/// spaces.
#[test]
fn canonical_paths_join_spellings_and_letter_cases_of_one_file() {
    let scratch = Scratch::new("ws-canonical");
    let file = scratch.write(&FILE_NAMES, DOC_LF);
    let folder = file.parent().unwrap().to_path_buf();
    fs::create_dir(folder.join("sub")).unwrap();
    let text = file.to_str().unwrap();
    let variants = [
        folder.join(".").join(FILE_NAMES[1]),
        folder.join("sub").join("..").join(FILE_NAMES[1]),
        PathBuf::from(text.to_ascii_uppercase()),
        PathBuf::from(text.to_ascii_lowercase()),
    ];
    let canonical = fs::canonicalize(&file).unwrap();
    for variant in &variants {
        assert_ne!(variant.as_os_str(), file.as_os_str());
        assert_eq!(
            fs::canonicalize(variant).unwrap(),
            canonical,
            "{}",
            variant.display()
        );
    }
    scratch.finish();
}

/// After `remove_target_folder` the target is gone and no file can be created beside it, so
/// a save fails when it makes its temporary file.
#[test]
fn a_removed_target_folder_refuses_a_new_file() {
    let scratch = Scratch::new("ws-removed");
    let target = scratch.write(&FILE_NAMES, DOC_LF);
    let folder = target.parent().unwrap().to_path_buf();
    remove_target_folder(&target);
    assert_eq!(
        fs::metadata(&target).unwrap_err().kind(),
        ErrorKind::NotFound
    );
    let created = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(folder.join("temporary"));
    assert_eq!(created.unwrap_err().kind(), ErrorKind::NotFound);
    scratch.finish();
}

/// While `hold_target_open` holds the target, it can be read and a temporary file can be made
/// beside it, but the temporary file cannot replace it. After the hold ends it can.
#[test]
fn a_held_target_is_readable_but_cannot_be_replaced() {
    let scratch = Scratch::new("ws-held");
    let target = scratch.write(&FILE_NAMES, DOC_LF);
    let folder = target.parent().unwrap().to_path_buf();
    let temporary = folder.join("temporary");

    let held = hold_target_open(&target);
    assert_eq!(fs::read(&target).unwrap(), DOC_LF);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .unwrap();
    file.write_all(DOC_CRLF_BOM).unwrap();
    file.sync_all().unwrap();
    drop(file);
    let replaced = fs::rename(&temporary, &target);
    assert!(replaced.is_err(), "the held target was replaced");
    assert_eq!(fs::read(&target).unwrap(), DOC_LF);
    assert_eq!(
        file_names(&folder),
        [OsString::from("temporary"), OsString::from(FILE_NAMES[1])]
    );

    drop(held);
    fs::rename(&temporary, &target).unwrap();
    assert_eq!(fs::read(&target).unwrap(), DOC_CRLF_BOM);
    assert_eq!(file_names(&folder), [OsString::from(FILE_NAMES[1])]);
    scratch.finish();
}

/// `write_project` writes every file of `PROJECT_FILES` with its bytes under the scratch
/// folder's root and creates the empty folders, and nothing else (contract 27).
#[test]
fn write_project_writes_the_files_and_the_empty_folders() {
    let scratch = Scratch::new("ws-write-project");
    write_project(&scratch);
    for (path, bytes) in PROJECT_FILES {
        let file: PathBuf = std::iter::once(scratch.root().to_path_buf())
            .chain(path.split('/').map(PathBuf::from))
            .collect();
        assert_eq!(fs::read(&file).unwrap(), bytes, "{path}");
    }
    for folder in PROJECT_EMPTY_FOLDERS {
        assert!(
            file_names(&scratch.root().join(folder)).is_empty(),
            "{folder}"
        );
    }
    let mut top: Vec<String> = PROJECT_FILES
        .iter()
        .map(|(path, _)| path.split('/').next().unwrap().to_owned())
        .chain(
            PROJECT_EMPTY_FOLDERS
                .iter()
                .map(|folder| (*folder).to_owned()),
        )
        .collect();
    top.sort();
    top.dedup();
    let listed: Vec<String> = file_names(scratch.root())
        .into_iter()
        .map(|name| name.into_string().unwrap())
        .collect();
    assert_eq!(listed, top);
    scratch.finish();
}

/// `app_folders` gives two new, empty, absolute folders under the scratch folder.
#[test]
fn app_folders_are_two_empty_scratch_folders() {
    let scratch = Scratch::new("ws-app-folders");
    let folders = app_folders(&scratch);
    assert_ne!(folders.roaming, folders.local);
    for folder in [&folders.roaming, &folders.local] {
        assert!(folder.is_absolute());
        assert!(folder.starts_with(scratch.root()));
        assert!(file_names(folder).is_empty());
    }
    scratch.finish();
}
