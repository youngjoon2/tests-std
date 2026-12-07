//! The places of the app and the app folders (the contract change of package S2-G3b,
//! `hbs_workspace.md` 27.27; S2-CG decisions 21 items 1 and 3).
//!
//! - `app_places` passes on what `hbs_files::app_places` gives for the running user: the two
//!   `hbstudio` folders and the product pack place beside the executable. The real folders are
//!   only compared and looked at for their form: no path of this PC is printed, written into a
//!   message or kept (AGENTS 4); every assertion that sees one has a fixed message.
//! - The settings write and the UI state save make their `hbstudio` folder when it is not there,
//!   one level only, just before their temporary file; the failure to make it is that write's
//!   temporary-file step with the system's answer. Starting and reading make nothing.

use std::path::{Component, Path};
use std::sync::Arc;

use gpui::{AppContext, TestAppContext};
use hbs_workspace::{
    AppFolders, AppPlaces, FolderError, KnownFolder, SETTINGS_FILE, SaveStep, SettingKey,
    SettingValue, Settings, SettingsFile, SettingsWriteFailure, Stored, UI_STATE_FILE, UiState,
    UiStateEvent, UiStateLoad, UiStateSaveFailure, UiStateStore, WriteRefusal, app_places,
};

use crate::support::{Recorder, Scratch};

/// The executable paths the tests ask about: invented, with Hangul and a space.
const EXECUTABLE: &str = r"C:\EXAMPLE\설치 폴더\hbstudio.exe";

/// The folders of the running user, which the call must find.
fn real_folders(places: &AppPlaces) -> &AppFolders {
    match &places.folders {
        Ok(folders) => folders,
        Err(error) => panic!("the known-folder call failed: {error:?}"),
    }
}

/// The places are those of `hbs_files::app_places` for the same executable, carried over
/// unchanged: each folder absolute, `hbstudio` in a known folder that is there, without `.` or
/// `..`, the two different; the product pack place `packs` beside the executable.
#[test]
fn the_places_are_those_of_hbs_files() {
    let places = app_places(Path::new(EXECUTABLE));
    let folders = real_folders(&places);
    let Ok(theirs) = hbs_files::app_places(Path::new(EXECUTABLE)).folders else {
        panic!("the known-folder call of hbs_files failed");
    };
    assert!(
        *folders.roaming == *theirs.roaming && *folders.local == *theirs.local,
        "the folders of hbs_files, unchanged"
    );
    for folder in [&folders.roaming, &folders.local] {
        assert!(folder.is_absolute(), "an absolute folder");
        assert!(
            folder.file_name().and_then(|name| name.to_str()) == Some("hbstudio"),
            "the hbstudio folder"
        );
        assert!(
            folder
                .components()
                .all(|part| !matches!(part, Component::CurDir | Component::ParentDir)),
            "a plain path"
        );
        assert!(
            folder.parent().is_some_and(Path::is_dir),
            "in a known folder that is there"
        );
    }
    assert!(folders.roaming != folders.local, "two folders");
    assert_eq!(
        &*places.product_packs,
        Path::new(r"C:\EXAMPLE\설치 폴더\packs")
    );
}

/// Asking makes no folder: whether each `hbstudio` folder is there is the same before and
/// after, and the answer is the same each time.
#[test]
fn asking_for_the_places_creates_nothing() {
    let first = app_places(Path::new(EXECUTABLE));
    let folders = real_folders(&first).clone();
    let there = (folders.roaming.exists(), folders.local.exists());
    let again = app_places(Path::new(EXECUTABLE));
    assert!(again == first, "the same places each time");
    assert!(
        (folders.roaming.exists(), folders.local.exists()) == there,
        "no folder was made"
    );
}

/// App folders `roaming` and `local` in `base` that do not exist: in the scratch root a write
/// makes them; in a folder that is not there either a write cannot.
fn missing_folders(base: &Path) -> AppFolders {
    AppFolders {
        roaming: Arc::from(base.join("roaming").as_path()),
        local: Arc::from(base.join("local").as_path()),
    }
}

/// The settings: reading a missing folder makes nothing (`Missing`); a `set` makes the roaming
/// folder and writes the file. With its parent missing too, the write fails at the
/// temporary-file step with the system's answer, makes nothing, and says so per key.
#[gpui::test]
fn the_settings_write_makes_its_folder(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-places-settings");
    let ui = SettingKey::UiFontSize;
    let bases = [
        (scratch.root().to_path_buf(), true),
        (scratch.root().join("gone"), false),
    ];
    for (base, made) in bases {
        let folders = missing_folders(&base);
        let settings = cx.new(|cx| Settings::new(Ok(folders.clone()), cx));
        let events = Recorder::new(&settings, cx);
        cx.run_until_parked();
        events.take();
        assert_eq!(
            settings.read_with(cx, |settings, _| settings.snapshot().file.clone()),
            SettingsFile::Missing
        );
        assert!(!folders.roaming.exists(), "reading makes nothing");

        let set = settings.update(cx, |settings, cx| {
            settings.set(ui, SettingValue::Px(18), cx)
        });
        assert_eq!(set, Ok(()));
        cx.run_until_parked();
        let snapshot = settings.read_with(cx, |settings, _| settings.snapshot());
        if made {
            assert_eq!(snapshot.stored[ui.index()], Stored::Yes);
            assert_eq!(
                std::fs::read(folders.roaming.join(SETTINGS_FILE)).unwrap(),
                b"ui_font_size = 18\n"
            );
        } else {
            let Stored::No(WriteRefusal::Io(failure)) = &snapshot.stored[ui.index()] else {
                panic!("not refused: {:?}", snapshot.stored[ui.index()]);
            };
            assert_eq!(failure.kind, std::io::ErrorKind::NotFound);
            assert!(!failure.message.trim().is_empty());
            assert_eq!(
                settings.read_with(cx, |settings, _| settings.write_failure(ui).cloned()),
                Some(SettingsWriteFailure {
                    step: SaveStep::WriteTemporary,
                    failure: failure.clone(),
                    leftover: None,
                })
            );
            assert!(!base.exists(), "no parent is made");
        }
    }
    scratch.finish();
}

fn empty_state() -> UiState {
    UiState {
        conversation_choices: Default::default(),
        layout: None,
        layout_rejected: None,
        recent_folders: Vec::new(),
        session: None,
        expansions: Vec::new(),
        columns: Default::default(),
        breakpoints: Vec::new(),
    }
}

/// The UI state: loading a missing folder makes nothing (`Missing`); a save makes the local
/// folder and writes the file. With its parent missing too, the save fails at the
/// temporary-file step and makes nothing.
#[gpui::test]
fn the_ui_state_save_makes_its_folder(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-places-ui");
    let bases = [
        (scratch.root().to_path_buf(), true),
        (scratch.root().join("gone"), false),
    ];
    for (base, made) in bases {
        let folders = missing_folders(&base);
        let store = cx.new(|cx| UiStateStore::new(Ok(folders.clone()), cx));
        let events = Recorder::<UiStateEvent>::new(&store, cx);
        store.update(cx, |store, cx| store.load(cx));
        cx.run_until_parked();
        assert_eq!(
            events.take(),
            [UiStateEvent::Loaded(Arc::new(UiStateLoad::Missing))]
        );
        assert!(!folders.local.exists(), "loading makes nothing");

        store.update(cx, |store, cx| store.save(empty_state(), cx));
        cx.run_until_parked();
        let ended = events.take();
        if made {
            assert_eq!(ended, [UiStateEvent::Saved]);
            assert!(folders.local.join(UI_STATE_FILE).is_file());
        } else {
            let [UiStateEvent::SaveFailed(UiStateSaveFailure::Io(failure))] = ended.as_slice()
            else {
                panic!("not one failed save: {ended:?}");
            };
            assert_eq!(failure.kind, std::io::ErrorKind::NotFound);
            let step = store.read_with(cx, |store, _| {
                store.write_failure().map(|failure| failure.step)
            });
            assert_eq!(step, Some(SaveStep::WriteTemporary));
            assert!(!base.exists(), "no parent is made");
        }
    }
    scratch.finish();
}

/// Without app folders nothing is read, written or made: the values a missing known folder
/// gives (`FolderError`, with the folder asked for and the system's text) reach the services
/// as they are.
#[gpui::test]
fn without_folders_nothing_is_made(cx: &mut TestAppContext) {
    for error in [
        FolderError::Unavailable {
            folder: KnownFolder::LocalAppData,
            os_code: -1,
            message: "EXAMPLE 시스템의 글".to_owned(),
        },
        FolderError::NoCall,
    ] {
        let settings = cx.new(|cx| Settings::new(Err(error.clone()), cx));
        assert_eq!(
            settings.read_with(cx, |settings, _| settings.snapshot().file.clone()),
            SettingsFile::NoFolder(error.clone())
        );
        let store = cx.new(|cx| UiStateStore::new(Err(error.clone()), cx));
        let events = Recorder::<UiStateEvent>::new(&store, cx);
        store.update(cx, |store, cx| store.load(cx));
        cx.run_until_parked();
        assert_eq!(
            events.take(),
            [UiStateEvent::Loaded(Arc::new(UiStateLoad::NoFolder(error)))]
        );
    }
}
