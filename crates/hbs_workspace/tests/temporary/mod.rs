//! The names of the temporary files of the three writers (`hbs_workspace.md` 27.42 item 1;
//! package S2-RF-G, the stage-wide review's arch-6): a document save, a settings write and a
//! UI-state write number their names `.hbs-save-<process>-<n>.tmp` in one sequence of the
//! application, so that none of them makes the name another one made in the same run.

use std::path::Path;
use std::sync::Arc;

use gpui::{AppContext, TestAppContext};
use hbs_workspace::{
    AppFolders, DocumentEvent, Documents, SETTINGS_FILE, SaveError, SaveStep, SettingKey,
    SettingValue, Settings, Stored, UI_STATE_FILE, UiState, UiStateEvent, UiStateLoad,
    UiStateStore,
};

use crate::support::{EventLog, Recorder, Scratch, file_names};

/// The name the `n`th temporary file of this application has, counted from 1 over every writer.
fn temporary_name(n: u64) -> String {
    format!(".hbs-save-{}-{n}.tmp", std::process::id())
}

/// Catches a writer that counts its own names from 1 (the hidden coupling of the review): with
/// the first name of the run taken by a file left behind, the document save that gets it fails
/// at its temporary file and the settings write and the UI-state write after it in the same
/// folder still write; a writer with its own count would take that name again and fail too.
#[gpui::test]
fn the_three_writers_number_their_temporary_files_in_one_sequence(cx: &mut TestAppContext) {
    // Contract 26 allocates names across the entire process. Give this first-name
    // collision a fresh process while leaving all three writers and assertions intact.
    if hbs_testkit::supervise(
        "temporary::the_three_writers_number_their_temporary_files_in_one_sequence",
        hbs_testkit::Limits {
            case: std::time::Duration::from_secs(30),
            reap: std::time::Duration::from_secs(10),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = Scratch::new("temporary-names");
    let folder = scratch.root().join("hbstudio");
    if let Err(error) = std::fs::create_dir(&folder) {
        panic!("creating the app folder failed: {error}");
    }
    let folders = AppFolders {
        roaming: Arc::from(folder.as_path()),
        local: Arc::from(folder.as_path()),
    };
    let settings_file = folder.join(SETTINGS_FILE);
    if let Err(error) = std::fs::write(&settings_file, b"ui_font_size = 14\n") {
        panic!("writing the settings file failed: {error}");
    }
    // A file a failed write of an earlier moment left: the name of the first write of the run.
    let left = folder.join(temporary_name(1));
    if let Err(error) = std::fs::write(&left, b"left behind") {
        panic!("writing the left file failed: {error}");
    }

    // The settings file opened as a document and saved (`설정: 설정 파일 열기`): name 1, taken.
    let documents = cx.new(Documents::new);
    let log = EventLog::new(&documents, cx);
    let asked = documents.update(cx, |documents, cx| documents.open(&settings_file, cx));
    assert!(asked.is_ok(), "{asked:?}");
    cx.run_until_parked();
    let id = documents.read_with(cx, |documents, _| documents.ids()[0]);
    log.take();
    let saving = documents.update(cx, |documents, cx| documents.save(id, cx));
    assert!(saving.is_ok(), "{saving:?}");
    cx.run_until_parked();
    let ended = log.take();
    let [DocumentEvent::SaveFailed { error, .. }] = ended.as_slice() else {
        panic!("the save did not fail once");
    };
    let SaveError::Io { step, failure, .. } = error else {
        panic!("not a failed file step: {error:?}");
    };
    assert_eq!(*step, SaveStep::WriteTemporary);
    assert_eq!(failure.kind, std::io::ErrorKind::AlreadyExists);

    // A settings write in the same folder: name 2.
    let settings = cx.new(|cx| Settings::new(Ok(folders.clone()), cx));
    cx.run_until_parked();
    let key = SettingKey::UiFontSize;
    let set = settings.update(cx, |settings, cx| {
        settings.set(key, SettingValue::Px(18), cx)
    });
    assert_eq!(set, Ok(()));
    cx.run_until_parked();
    let stored = settings.read_with(cx, |settings, _| {
        settings.snapshot().stored[key.index()].clone()
    });
    assert_eq!(stored, Stored::Yes);
    assert_eq!(
        std::fs::read(&settings_file).ok().as_deref(),
        Some(b"ui_font_size = 18\n".as_slice())
    );

    // A UI-state write in the same folder: name 3.
    let store = cx.new(|cx| UiStateStore::new(Ok(folders), cx));
    let events = Recorder::<UiStateEvent>::new(&store, cx);
    store.update(cx, |store, cx| store.load(cx));
    cx.run_until_parked();
    assert_eq!(
        events.take(),
        [UiStateEvent::Loaded(Arc::new(UiStateLoad::Missing))]
    );
    let state = UiState {
        conversation_choices: Default::default(),
        layout: None,
        layout_rejected: None,
        recent_folders: Vec::new(),
        session: None,
        expansions: Vec::new(),
        columns: Default::default(),
        breakpoints: Vec::new(),
    };
    store.update(cx, |store, cx| store.save(state, cx));
    cx.run_until_parked();
    assert_eq!(events.take(), [UiStateEvent::Saved]);

    // Nothing else is left beside them: the left file, the two written files.
    let mut expected = vec![
        temporary_name(1),
        SETTINGS_FILE.to_owned(),
        UI_STATE_FILE.to_owned(),
    ];
    expected.sort();
    assert_eq!(names(&folder), expected);
    scratch.finish();
}

/// The names in `folder`, sorted, as text.
fn names(folder: &Path) -> Vec<String> {
    file_names(folder)
        .into_iter()
        .map(|name| name.to_string_lossy().into_owned())
        .collect()
}
