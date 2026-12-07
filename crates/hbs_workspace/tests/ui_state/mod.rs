//! The UI state store (`hbs_workspace.md` 27.8), in the local folder of
//! `support::app_folders`; the text form is tested in `surface/contract27/ui_state.rs`. The
//! case list is 27.10, "UI 상태": the three texts (version 1, another version, a repeated
//! member) and a file over the size bound loaded; a refused file kept aside under the next
//! free name with its bytes, or left in place when it cannot be moved, after which saves are
//! refused; a missing file, an unreadable file, no folder; quick saves that end with the newest
//! state, one answer per write, `idle`; a save before the load answered; a path that is not
//! Unicode.
//!
//! The texts that hold the `version` member are data files beside this module (S2-CG
//! decisions 8): `v3.json`, `version_2.json` (package UXR-W3M: the version before, the bytes of
//! the version-2 file this folder held), `version_1.json` (package UXR-WORK: the one before
//! that), `repeated_member.json`.

use std::ffi::OsString;
use std::fs;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{AppContext, Entity, TestAppContext};
use hbs_workspace::{
    AppFolders, FolderError, IoFailure, KnownFolder, SessionState, UI_STATE_FILE,
    UI_STATE_MAX_BYTES, UiState, UiStateEvent, UiStateFault, UiStateLoad, UiStateSaveFailure,
    UiStateStore, UiStateTextError, ui_state_from_text,
};

use crate::documents2::lock_file;
use crate::support::{Recorder, Scratch, app_folders, file_names, hold_target_open};

const V3: &[u8] = include_bytes!("v3.json");
const VERSION_2: &[u8] = include_bytes!("version_2.json");
const VERSION_1: &[u8] = include_bytes!("version_1.json");
const REPEATED_MEMBER: &[u8] = include_bytes!("repeated_member.json");

fn path(text: &str) -> Arc<Path> {
    Arc::from(Path::new(text))
}

/// The state `v3.json` holds, written by hand.
fn v3_state() -> UiState {
    let folder = r"C:\hbs-fixture\프로젝트 폴더";
    UiState {
        conversation_choices: Default::default(),
        layout: Some(r#"배치 "글" \ 그대로"#.to_owned()),
        layout_rejected: Some("거절된 배치 글".to_owned()),
        recent_folders: vec![path(folder), path(r"C:\hbs-fixture\다른 폴더")],
        session: Some(SessionState {
            folder: path(folder),
            open: vec![
                path(r"C:\hbs-fixture\프로젝트 폴더\tests\boot.hbt"),
                path(r"C:\hbs-fixture\프로젝트 폴더\tests\전원 시험\power cycle.hbt"),
            ],
            active: Some(path(r"C:\hbs-fixture\프로젝트 폴더\tests\boot.hbt")),
            choices: Vec::new(),
            places: Vec::new(),
        }),
        expansions: Vec::new(),
        columns: Default::default(),
        breakpoints: Vec::new(),
    }
}

/// A small state that differs by `n`.
fn state(n: usize) -> UiState {
    UiState {
        conversation_choices: Default::default(),
        layout: Some(format!("배치 {n}")),
        layout_rejected: None,
        recent_folders: vec![path(&format!(r"C:\hbs-fixture\폴더 {n}"))],
        session: None,
        expansions: Vec::new(),
        columns: Default::default(),
        breakpoints: Vec::new(),
    }
}

/// A store over `folders` with a recorder of its events.
fn store(
    folders: Result<AppFolders, FolderError>,
    cx: &mut TestAppContext,
) -> (Entity<UiStateStore>, Recorder<UiStateEvent>) {
    let store = cx.new(|cx| UiStateStore::new(folders, cx));
    let events = Recorder::new(&store, cx);
    (store, events)
}

/// Asks to load, parks the executor and returns the one answer.
fn load(
    store: &Entity<UiStateStore>,
    events: &Recorder<UiStateEvent>,
    cx: &mut TestAppContext,
) -> Arc<UiStateLoad> {
    store.update(cx, |store, cx| store.load(cx));
    cx.run_until_parked();
    match events.take().as_slice() {
        [UiStateEvent::Loaded(answer)] => Arc::clone(answer),
        other => panic!("not one answer: {other:?}"),
    }
}

/// Saves `state`, parks the executor and returns what came.
fn save(
    store: &Entity<UiStateStore>,
    events: &Recorder<UiStateEvent>,
    state: UiState,
    cx: &mut TestAppContext,
) -> Vec<UiStateEvent> {
    store.update(cx, |store, cx| store.save(state, cx));
    cx.run_until_parked();
    events.take()
}

/// The UI state file of `folders`, and the name a refused file is kept as.
fn file(folders: &AppFolders) -> PathBuf {
    folders.local.join(UI_STATE_FILE)
}

fn rejected(folders: &AppFolders, n: u32) -> PathBuf {
    folders.local.join(format!("ui-state.rejected-{n}.json"))
}

/// The state the file holds now.
fn on_disk(path: &Path) -> UiState {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("reading {} failed: {error}", path.display()),
    };
    match ui_state_from_text(&bytes) {
        Ok(state) => state,
        Err(fault) => panic!("{} is not a UI state: {fault:?}", path.display()),
    }
}

fn names(folder: &Path) -> Vec<String> {
    file_names(folder)
        .into_iter()
        .map(|name| name.to_string_lossy().into_owned())
        .collect()
}

/// A file of the current version (3, package UXR-W3M) loads as the state it holds and stays
/// where it is, as it was.
#[gpui::test]
fn a_version_3_file_is_loaded(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-ui-v1");
    let folders = app_folders(&scratch);
    fs::write(file(&folders), V3).unwrap();
    let (store, events) = store(Ok(folders.clone()), cx);
    assert_eq!(
        *load(&store, &events, cx),
        UiStateLoad::Loaded(Box::new(v3_state()))
    );
    assert_eq!(fs::read(file(&folders)).unwrap(), V3);
    assert_eq!(names(&folders.local), [UI_STATE_FILE]);
    scratch.finish();
}

/// A file of another version is not taken and not overwritten in place: it is renamed to
/// `ui-state.rejected-1.json` with its bytes. Saves then write a new file and leave the kept
/// one alone.
#[gpui::test]
fn a_file_of_another_version_is_kept_aside(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-ui-version");
    let folders = app_folders(&scratch);
    fs::write(file(&folders), VERSION_1).unwrap();
    let (store, events) = store(Ok(folders.clone()), cx);
    let kept = rejected(&folders, 1);
    assert_eq!(
        *load(&store, &events, cx),
        UiStateLoad::Rejected {
            kept_as: Some(Arc::from(kept.as_path())),
            reason: UiStateFault::Version {
                found: Arc::from("1")
            }
        }
    );
    assert_eq!(fs::read(&kept).unwrap(), VERSION_1);
    assert!(!file(&folders).exists());

    assert_eq!(save(&store, &events, state(1), cx), [UiStateEvent::Saved]);
    assert_eq!(on_disk(&file(&folders)), state(1));
    assert_eq!(fs::read(&kept).unwrap(), VERSION_1);
    scratch.finish();
}

/// A file with a member written twice is refused at the line of that member, and kept under
/// the smallest free number: `ui-state.rejected-1.json` is taken already and stays as it was.
#[gpui::test]
fn a_file_with_a_repeated_member_is_kept_under_the_next_free_name(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-ui-repeated");
    let folders = app_folders(&scratch);
    fs::write(file(&folders), REPEATED_MEMBER).unwrap();
    fs::write(rejected(&folders, 1), b"an older one").unwrap();
    let (store, events) = store(Ok(folders.clone()), cx);
    let answer = load(&store, &events, cx);
    match &*answer {
        UiStateLoad::Rejected {
            kept_as: Some(kept),
            reason: UiStateFault::Malformed { line: 6, .. },
        } => assert_eq!(kept.as_ref(), rejected(&folders, 2).as_path()),
        other => panic!("not kept aside for the repeated member: {other:?}"),
    }
    assert_eq!(fs::read(rejected(&folders, 2)).unwrap(), REPEATED_MEMBER);
    assert_eq!(fs::read(rejected(&folders, 1)).unwrap(), b"an older one");
    scratch.finish();
}

/// A file over `UI_STATE_MAX_BYTES` is refused for its size without being read, and kept
/// aside with all its bytes.
#[gpui::test]
fn an_oversized_file_is_kept_aside_unread(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-ui-large");
    let folders = app_folders(&scratch);
    // `UI_STATE_MAX_BYTES + 1` bytes, described by their length.
    fs::write(file(&folders), vec![b' '; UI_STATE_MAX_BYTES + 1]).unwrap();
    let (store, events) = store(Ok(folders.clone()), cx);
    let kept = rejected(&folders, 1);
    assert_eq!(
        *load(&store, &events, cx),
        UiStateLoad::Rejected {
            kept_as: Some(Arc::from(kept.as_path())),
            reason: UiStateFault::TooLarge {
                size: UI_STATE_MAX_BYTES as u64 + 1,
                limit: UI_STATE_MAX_BYTES as u64
            }
        }
    );
    assert_eq!(
        fs::metadata(&kept).unwrap().len(),
        UI_STATE_MAX_BYTES as u64 + 1
    );
    scratch.finish();
}

/// A refused file that cannot be renamed (another handle holds it without sharing deletion)
/// stays where it is: `kept_as: None`, and from then on every save is `SaveRefused`, also
/// once the file is free, and the file keeps its bytes.
#[gpui::test]
fn a_refused_file_that_cannot_be_moved_stays_and_saves_are_refused(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-ui-held");
    let folders = app_folders(&scratch);
    fs::write(file(&folders), VERSION_1).unwrap();
    let held = hold_target_open(&file(&folders));
    let (store, events) = store(Ok(folders.clone()), cx);
    assert_eq!(
        *load(&store, &events, cx),
        UiStateLoad::Rejected {
            kept_as: None,
            reason: UiStateFault::Version {
                found: Arc::from("1")
            }
        }
    );
    assert_eq!(
        save(&store, &events, state(1), cx),
        [UiStateEvent::SaveRefused]
    );
    drop(held);
    assert_eq!(
        save(&store, &events, state(2), cx),
        [UiStateEvent::SaveRefused]
    );
    assert!(store.read_with(cx, |store, _| store.idle()));
    assert_eq!(fs::read(file(&folders)).unwrap(), VERSION_1);
    assert_eq!(names(&folders.local), [UI_STATE_FILE]);
    scratch.finish();
}

/// No file is `Missing`, and a save then writes the file; a second `load` gets the same
/// answer without reading again.
#[gpui::test]
fn a_missing_file_is_missing_and_a_save_writes_it(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-ui-missing");
    let folders = app_folders(&scratch);
    let (store, events) = store(Ok(folders.clone()), cx);
    let answer = load(&store, &events, cx);
    assert_eq!(*answer, UiStateLoad::Missing);
    assert_eq!(save(&store, &events, v3_state(), cx), [UiStateEvent::Saved]);
    assert_eq!(on_disk(&file(&folders)), v3_state());
    assert_eq!(
        names(&folders.local),
        [UI_STATE_FILE],
        "no temporary file is left"
    );

    store.update(cx, |store, cx| store.load(cx));
    match events.take().as_slice() {
        [UiStateEvent::Loaded(again)] => assert!(Arc::ptr_eq(again, &answer)),
        other => panic!("not the same answer: {other:?}"),
    }
    scratch.finish();
}

/// A file another handle holds locked is `Unreadable` with the system's cause; saves are then
/// refused, also once it is free, and the file keeps its bytes.
#[gpui::test]
fn an_unreadable_file_refuses_every_save(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-ui-unreadable");
    let folders = app_folders(&scratch);
    fs::write(file(&folders), V3).unwrap();
    let locked = lock_file(&file(&folders));
    let (store, events) = store(Ok(folders.clone()), cx);
    match &*load(&store, &events, cx) {
        UiStateLoad::Unreadable(IoFailure { os_code, .. }) => assert!(os_code.is_some()),
        other => panic!("not unreadable: {other:?}"),
    }
    drop(locked);
    assert_eq!(
        save(&store, &events, state(1), cx),
        [UiStateEvent::SaveRefused]
    );
    assert_eq!(fs::read(file(&folders)).unwrap(), V3);
    scratch.finish();
}

/// With the app folders unknown the load answers `NoFolder` and every save is refused.
#[gpui::test]
fn without_folders_the_load_is_no_folder_and_saves_are_refused(cx: &mut TestAppContext) {
    let error = FolderError::Unavailable {
        folder: KnownFolder::LocalAppData,
        os_code: 3,
        message: "EXAMPLE".to_owned(),
    };
    let (store, events) = store(Err(error.clone()), cx);
    assert_eq!(*load(&store, &events, cx), UiStateLoad::NoFolder(error));
    assert_eq!(
        save(&store, &events, state(1), cx),
        [UiStateEvent::SaveRefused]
    );
}

/// Three saves in a row: the first is written, the second waits and is replaced by the third,
/// which is written next. One answer per write, two in all; the file holds the third state;
/// `idle` is false until the last answer.
#[gpui::test]
fn quick_saves_end_with_the_newest_state(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-ui-quick");
    let folders = app_folders(&scratch);
    let (store, events) = store(Ok(folders.clone()), cx);
    load(&store, &events, cx);
    assert!(store.read_with(cx, |store, _| store.idle()));

    for n in 1..=3 {
        store.update(cx, |store, cx| store.save(state(n), cx));
        assert!(!store.read_with(cx, |store, _| store.idle()));
    }
    cx.run_until_parked();
    assert_eq!(events.take(), [UiStateEvent::Saved, UiStateEvent::Saved]);
    assert_eq!(on_disk(&file(&folders)), state(3));
    assert!(store.read_with(cx, |store, _| store.idle()));
    assert_eq!(names(&folders.local), [UI_STATE_FILE]);
    scratch.finish();
}

/// A save before the load answered waits for the answer, also a save before `load` was
/// called: nothing is written and nothing answered until then; then the load answers first
/// and the save is written.
#[gpui::test]
fn a_save_before_the_load_answered_waits_for_it(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-ui-early");
    let folders = app_folders(&scratch);
    let (store, events) = store(Ok(folders.clone()), cx);
    store.update(cx, |store, cx| store.save(state(1), cx));
    cx.run_until_parked();
    assert_eq!(events.take(), Vec::<UiStateEvent>::new());
    assert!(!store.read_with(cx, |store, _| store.idle()));
    assert!(names(&folders.local).is_empty());

    store.update(cx, |store, cx| store.load(cx));
    store.update(cx, |store, cx| store.save(state(2), cx));
    cx.run_until_parked();
    assert_eq!(
        events.take(),
        [
            UiStateEvent::Loaded(Arc::new(UiStateLoad::Missing)),
            UiStateEvent::Saved
        ]
    );
    assert_eq!(on_disk(&file(&folders)), state(2));
    assert!(store.read_with(cx, |store, _| store.idle()));
    scratch.finish();
}

/// A state with a path that is not Unicode has no text: the save answers
/// `SaveFailed(Text(PathNotUnicode))` with that path and writes nothing; the next save writes.
#[gpui::test]
fn a_path_that_is_not_unicode_fails_the_save_and_writes_nothing(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-ui-unicode");
    let folders = app_folders(&scratch);
    let (store, events) = store(Ok(folders.clone()), cx);
    load(&store, &events, cx);
    // An unpaired surrogate: a Windows name that is not Unicode text.
    let odd: Arc<Path> = Arc::from(PathBuf::from(OsString::from_wide(&[
        u16::from(b'C'),
        u16::from(b':'),
        u16::from(b'\\'),
        0xD800,
    ])));
    let mut bad = state(1);
    bad.recent_folders.push(Arc::clone(&odd));
    assert_eq!(
        save(&store, &events, bad, cx),
        [UiStateEvent::SaveFailed(UiStateSaveFailure::Text(
            UiStateTextError::PathNotUnicode(odd)
        ))]
    );
    assert!(names(&folders.local).is_empty());
    assert_eq!(save(&store, &events, state(2), cx), [UiStateEvent::Saved]);
    scratch.finish();
}

#[test]
fn remembered_model_and_mode_round_trip_and_old_ui_state_keeps_empty_choices() {
    let mut old = UiState {
        conversation_choices: Default::default(),
        layout: None,
        layout_rejected: None,
        recent_folders: vec![],
        session: None,
        expansions: Vec::new(),
        columns: Default::default(),
        breakpoints: Vec::new(),
    };
    let bytes = hbs_workspace::ui_state_to_text(&old).unwrap();
    assert!(!bytes.contains("conversation_choices"));
    assert_eq!(
        hbs_workspace::ui_state_from_text(bytes.as_bytes()).unwrap(),
        old
    );
    old.conversation_choices.codex.model = Some(("model-id".into(), "example".into()));
    old.conversation_choices.copilot.mode = Some(("mode-id".into(), "review".into()));
    let text = hbs_workspace::ui_state_to_text(&old).unwrap();
    let saved: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        saved["conversation_choices"]["codex"]["model"],
        serde_json::json!(["model-id", "example"])
    );
    assert_eq!(
        hbs_workspace::ui_state_from_text(text.as_bytes()).unwrap(),
        old
    );
}

/// Package UXR-W3M (acceptance 3): the version-2 file of the app before (its bytes as that
/// version wrote them) is refused as `Version` with `2`, kept aside under
/// `ui-state.rejected-1.json` with its bytes and never overwritten in place; the next save
/// writes a version-3 file beside it. A reader that took version 2 as version 3, or one that
/// wrote over the old file, fails here.
#[gpui::test]
fn a_version_2_file_is_kept_aside_since_version_3(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-ui-version-2");
    let folders = app_folders(&scratch);
    fs::write(file(&folders), VERSION_2).unwrap();
    let (store, events) = store(Ok(folders.clone()), cx);
    let kept = rejected(&folders, 1);
    assert_eq!(
        *load(&store, &events, cx),
        UiStateLoad::Rejected {
            kept_as: Some(Arc::from(kept.as_path())),
            reason: UiStateFault::Version {
                found: Arc::from("2")
            }
        }
    );
    assert_eq!(fs::read(&kept).unwrap(), VERSION_2);
    assert!(!file(&folders).exists());
    assert_eq!(save(&store, &events, v3_state(), cx), [UiStateEvent::Saved]);
    assert_eq!(on_disk(&file(&folders)), v3_state());
    assert_eq!(fs::read(&kept).unwrap(), VERSION_2);
    scratch.finish();
}
