//! The category 키보드: the key editor and its recording window (contract change KEY-C,
//! `hbs_view_settings.md` KEY-C 2; `ux.md` 11 「키보드 범주」, 3 「키의 낱말」; package KEY-G2).
//!
//! The input is made here as the assembly makes it: the hand catalog of
//! `fixtures/s12/keymap/catalog.lines`, a key file's bytes decoded by the workspace, its table
//! registered. The view writes nothing: its writes are the events it emits.

use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{KeyBinding, TestAppContext, actions};
use hbs_keymap::{
    ActionDecl, ActionId, Catalog, DefaultDecl, KeyContext, KeyPolicy, KeySequence, RowOutcome,
};
use hbs_ui::UiPhrase;
use hbs_view_settings::{
    KeyBannerKind, KeyButton, KeyCommand, KeyEditorFrame, KeyEditorInput, RecorderFocus,
    SettingsView, SettingsViewEvent,
};
use hbs_workspace::{
    KeymapEdit, KeymapFile, KeymapSnapshot, PatchError, Stored, WriteRefusal, keymap_from_bytes,
};

use crate::support::{Recorder, SettingsHarness};

actions!(key_g2_test, [SafetyProbe]);

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/s12/keymap")
}

fn id(text: &str) -> ActionId {
    ActionId::new(text).unwrap()
}

fn keys(text: &str) -> KeySequence {
    KeySequence::parse(text).unwrap()
}

/// The hand catalog of `catalog.lines` (`hbs_keymap.md` 13.1).
fn catalog() -> Arc<Catalog> {
    let text = std::fs::read_to_string(folder().join("catalog.lines")).unwrap();
    let mut actions = Vec::new();
    let mut defaults = Vec::new();
    for line in text
        .lines()
        .skip(1)
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let fields: Vec<&str> = line.split('|').collect();
        match fields.as_slice() {
            ["action", name, contexts, policy, passes, shows] => actions.push(ActionDecl {
                id: id(name),
                contexts: contexts
                    .split(',')
                    .map(|c| KeyContext::from_name(c).unwrap())
                    .collect(),
                policy: KeyPolicy::from_spelling(policy).unwrap(),
                passes_composition: *passes == "passes",
                shows_key_of: (*shows != "-").then(|| id(shows)),
            }),
            ["default", written, action, context, fixed] => defaults.push(DefaultDecl {
                keys: (*written).to_owned(),
                action: id(action),
                context: KeyContext::from_name(context).unwrap(),
                fixed: *fixed == "fixed",
            }),
            ["locked", ..] => {}
            other => panic!("{other:?}"),
        }
    }
    Arc::new(Catalog::new(actions, defaults).unwrap())
}

/// The titles: one action has one, the others show their ids.
fn titles() -> Arc<HashMap<ActionId, UiPhrase>> {
    Arc::new(HashMap::from([(
        id("shell.problems.show"),
        UiPhrase::new("Problems: Show", "문제: 보이기"),
    )]))
}

/// The snapshot of a key file of `bytes` (`None`: no file) over `catalog`, read and stored.
fn snapshot(catalog: &Catalog, bytes: Option<&[u8]>) -> KeymapSnapshot {
    match bytes {
        None => KeymapSnapshot {
            file: KeymapFile::Missing,
            user: None,
            table: Arc::new(hbs_keymap::effective(catalog, None)),
            stored: Stored::Yes,
            changed_on_disk: false,
        },
        Some(bytes) => match keymap_from_bytes(bytes) {
            Ok(user) => KeymapSnapshot {
                file: KeymapFile::Read,
                table: Arc::new(hbs_keymap::effective(catalog, Some(&user))),
                user: Some(Arc::new(user)),
                stored: Stored::Yes,
                changed_on_disk: false,
            },
            Err(hbs_workspace::KeymapBytesError::Broken(broken)) => KeymapSnapshot {
                file: KeymapFile::Broken(broken),
                user: None,
                table: Arc::new(hbs_keymap::effective(catalog, None)),
                stored: Stored::Yes,
                changed_on_disk: false,
            },
            Err(hbs_workspace::KeymapBytesError::Refused(error)) => KeymapSnapshot {
                file: KeymapFile::Refused(error),
                user: None,
                table: Arc::new(hbs_keymap::effective(catalog, None)),
                stored: Stored::Yes,
                changed_on_disk: false,
            },
        },
    }
}

/// The input of a key file of `bytes` whose table is the registered one.
fn input_of(bytes: Option<&[u8]>) -> KeyEditorInput {
    let catalog = catalog();
    let file = Arc::new(snapshot(&catalog, bytes));
    KeyEditorInput {
        table: Arc::clone(&file.table),
        catalog,
        titles: titles(),
        file,
        refusal: None,
        write_failure: None,
    }
}

/// A settings window whose key editor is shown over `input`, drawn after its rows were built.
fn open(cx: &mut TestAppContext, input: KeyEditorInput) -> SettingsHarness {
    let mut h = SettingsHarness::new(cx, None);
    h.draw();
    h.update(|view, window, cx| {
        view.set_keys(input, window, cx);
        view.show_keys(window, cx);
    });
    h.draw();
    h
}

fn editor(h: &mut SettingsHarness) -> KeyEditorFrame {
    h.frame().keys.expect("the key editor is drawn")
}

/// The place in the list of the first row of `action` with `written` keys (`""`: no keys).
fn place(h: &mut SettingsHarness, action: &str, written: &str) -> usize {
    let label = if written.is_empty() {
        String::new()
    } else {
        hbs_ui::key_label(written)
    };
    editor(h)
        .shown_rows()
        .iter()
        .position(|row| row.id == action && row.keys == label)
        .unwrap_or_else(|| panic!("no row {action} {written}"))
}

fn select(h: &mut SettingsHarness, action: &str, written: &str) {
    let at = place(h, action, written);
    h.update(|view, window, cx| view.select_key_row(at, window, cx));
    h.draw();
}

fn press(h: &mut SettingsHarness, button: KeyButton) {
    h.update(|view, window, cx| view.press_key_button(button, window, cx));
    h.draw();
}

fn writes(events: &Recorder<SettingsViewEvent>) -> Vec<Vec<KeymapEdit>> {
    events
        .take()
        .into_iter()
        .filter_map(|event| match event {
            SettingsViewEvent::KeysWrite(edits) => Some(edits),
            _ => None,
        })
        .collect()
}

fn disabled(frame: &KeyEditorFrame, button: KeyButton) -> Option<String> {
    frame
        .button(button)
        .and_then(|b| b.disabled.as_ref().map(|d| d.to_string()))
}

/// `hbs_view_settings.md` KEY-C 2 (시험: 행이 등록된 표와 같다): over every key file of the
/// fixture folder, the list holds one row per binding of the registered table with its keys,
/// context and source, one row per action without a binding, and at the end the file's rows
/// that are not applied and its root entries this version does not know, with their raw text
/// and reason. Catches a row missing or doubled, a key shown from a table that is not the
/// registered one, and a file row hidden or shown without its reason.
#[gpui::test]
fn the_rows_are_the_registered_table_and_the_rows_not_applied(cx: &mut TestAppContext) {
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.to_string_lossy().ends_with(".keymap.toml"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 16);
    let mut h = SettingsHarness::new(cx, None);
    h.draw();
    let catalog = catalog();
    for file in files {
        let name = file.file_name().unwrap().to_string_lossy().into_owned();
        let bytes = std::fs::read(&file).unwrap();
        let input = input_of(Some(&bytes));
        let table = Arc::clone(&input.table);
        let user = input.file.user.clone();
        h.update(|view, window, cx| {
            view.set_keys(input, window, cx);
            view.show_keys(window, cx);
        });
        h.draw();
        let shown = editor(&mut h).shown_rows();
        let source = |s: hbs_keymap::BindingSource| hbs_view_settings::source_word(s).korean;
        let mut expected: Vec<(String, String, String, Option<String>)> = Vec::new();
        for decl in catalog.actions() {
            let bound: Vec<_> = table
                .bindings()
                .iter()
                .filter(|b| b.action == decl.id)
                .collect();
            if bound.is_empty() {
                let contexts: Vec<&str> = decl.contexts.iter().map(|c| c.name()).collect();
                expected.push((
                    decl.id.as_str().into(),
                    String::new(),
                    contexts.join(", "),
                    None,
                ));
            }
            for b in bound {
                expected.push((
                    decl.id.as_str().into(),
                    hbs_ui::key_label(&b.keys.canonical()),
                    b.context.name().into(),
                    Some(source(b.source).into()),
                ));
            }
        }
        // The file's rows not applied, in file order, then its unknown root entries.
        let mut file_rows: Vec<(String, String, Vec<String>)> = Vec::new();
        if let Some(user) = &user {
            for (row, outcome) in user.rows.iter().zip(table.rows()) {
                if let RowOutcome::NotApplied { reason, .. } | RowOutcome::NoEffect { reason, .. } =
                    outcome
                {
                    let raw = |f: &Option<hbs_keymap::RawField>| {
                        f.as_ref().map(|f| f.raw.clone()).unwrap_or_default()
                    };
                    file_rows.push((
                        format!("[[{}]] {}", row.kind.as_str(), raw(&row.action)),
                        raw(&row.key),
                        vec![hbs_view_settings::reason_words(reason)[1].to_string()],
                    ));
                }
            }
            for entry in &user.unknown {
                file_rows.push((
                    entry.key.clone(),
                    entry.raw.clone(),
                    vec!["이 버전이 모르는 항목".to_owned()],
                ));
            }
        }
        let tail: Vec<(String, String, Vec<String>)> = shown[shown.len() - file_rows.len()..]
            .iter()
            .map(|r| {
                (
                    r.action.to_string(),
                    r.keys.to_string(),
                    r.states.iter().map(|s| s.to_string()).collect(),
                )
            })
            .collect();
        assert_eq!(tail, file_rows, "{name}");
        let file_rows = file_rows.len();
        let listed: Vec<_> = shown[..shown.len() - file_rows]
            .iter()
            .map(|r| {
                (
                    r.id.to_string(),
                    r.keys.to_string(),
                    r.context.to_string(),
                    r.source.as_ref().map(|s| s.to_string()),
                )
            })
            .collect();
        assert_eq!(listed, expected, "{name}");
    }
    h.finish();
}

/// `ux.md` 11 (상태) and 3 `키의 충돌`: the states of the conflicts of `user-overlap` and `prefix`
/// (`keymap.cases`): the default beaten by a user key says `가려짐(사용자 키)`, two user keys of
/// one context `키 겹침` and the beaten one `가려짐` too, a binding shadowed in a deeper context
/// the info line, a prefix `키 겹침(대기 1초)` on both rows. Catches a conflict not shown or shown on
/// the wrong row.
#[gpui::test]
fn the_conflicts_are_the_states_of_their_rows(cx: &mut TestAppContext) {
    let overlap = std::fs::read(folder().join("user-overlap.keymap.toml")).unwrap();
    let mut h = open(cx, input_of(Some(&overlap)));
    let rows = editor(&mut h).shown_rows();
    let states = |action: &str, written: &str| -> Vec<String> {
        let label = hbs_ui::key_label(written);
        rows.iter()
            .find(|r| r.id == action && r.keys == label)
            .unwrap_or_else(|| panic!("{action} {written}"))
            .states
            .iter()
            .map(|s| s.to_string())
            .collect()
    };
    assert_eq!(states("shell.palette.toggle", "f1"), ["가려짐(사용자 키)"]);
    assert_eq!(states("shell.problems.show", "f1"), Vec::<String>::new());
    assert_eq!(
        states("shell.palette.toggle", "ctrl-alt-p"),
        ["키 겹침", "가려짐"]
    );
    assert_eq!(states("shell.problems.show", "ctrl-alt-p"), ["키 겹침"]);
    assert_eq!(
        states("shell.problems.show", "ctrl-/"),
        ["Editor 안에서는 그 문맥의 키가 앞선다"]
    );
    let prefix = std::fs::read(folder().join("prefix.keymap.toml")).unwrap();
    h.update(|view, window, cx| view.set_keys(input_of(Some(&prefix)), window, cx));
    h.draw();
    let rows = editor(&mut h).shown_rows();
    for (action, written) in [
        ("shell.problems.show", "ctrl-k"),
        ("editor.toggle_comment", "ctrl-k ctrl-c"),
        ("hbstudio.keymap.open", "ctrl-k ctrl-s"),
    ] {
        let label = hbs_ui::key_label(written);
        let row = rows
            .iter()
            .find(|r| r.id == action && r.keys == label)
            .unwrap();
        assert_eq!(row.states, ["키 겹침(대기 1초)"], "{action}");
    }
    h.finish();
}

/// `ux.md` 11 「찾기」: the search field matches the title (either language) and the id; with
/// [키로 찾기] the field takes the keys pressed and keeps the rows whose keys start with them, and
/// `ctrl-w` pressed then is a key, not the window's; `Alt+C` keeps the rows with a conflict.
/// Over `prefix` and `user-overlap`. Catches a filter that misses a row or keeps another, a key
/// search that lets the window's bindings run, and `Alt+C` that does nothing.
#[gpui::test]
fn the_searches_and_the_conflict_filter_keep_the_expected_rows(cx: &mut TestAppContext) {
    let prefix = std::fs::read(folder().join("prefix.keymap.toml")).unwrap();
    let mut h = open(cx, input_of(Some(&prefix)));
    let events = h.record::<SettingsView, SettingsViewEvent>(&h.view.clone());
    let ids = |h: &mut SettingsHarness| -> Vec<(String, String)> {
        editor(h)
            .shown_rows()
            .iter()
            .map(|r| (r.id.to_string(), r.keys.to_string()))
            .collect()
    };
    h.cx.simulate_input("문제");
    h.draw();
    assert_eq!(
        ids(&mut h),
        [
            ("shell.problems.show".into(), "Ctrl+Shift+M".into()),
            ("shell.problems.show".into(), "Ctrl+K".into()),
        ],
        "the Korean title"
    );
    h.update(|view, window, cx| view.show_keys(window, cx));
    h.keys("ctrl-a backspace");
    h.cx.simulate_input("keep");
    h.draw();
    assert_eq!(
        ids(&mut h),
        [("hbstudio.bench.keep".into(), String::new())],
        "the id"
    );
    h.keys("ctrl-a backspace");

    press(&mut h, KeyButton::SearchByKeys);
    assert_eq!(editor(&mut h).by_keys.as_deref(), Some(""));
    assert!(!h.key("ctrl-k"));
    assert_eq!(
        ids(&mut h),
        [
            ("shell.problems.show".into(), "Ctrl+K".into()),
            ("editor.toggle_comment".into(), "Ctrl+K Ctrl+C".into()),
            ("hbstudio.keymap.open".into(), "Ctrl+K Ctrl+S".into()),
        ]
    );
    assert!(!h.key("ctrl-w"), "a key of the search, not the window's");
    assert_eq!(editor(&mut h).by_keys.as_deref(), Some("Ctrl+K Ctrl+W"));
    assert_eq!(ids(&mut h), Vec::<(String, String)>::new());
    assert!(!h.key("backspace"));
    assert!(!h.key("ctrl-s"));
    assert_eq!(
        ids(&mut h),
        [("hbstudio.keymap.open".into(), "Ctrl+K Ctrl+S".into())]
    );
    assert!(
        !events.take().contains(&SettingsViewEvent::CloseRequested),
        "the window stays"
    );
    press(&mut h, KeyButton::SearchByKeys);
    assert_eq!(editor(&mut h).by_keys, None);

    let overlap = std::fs::read(folder().join("user-overlap.keymap.toml")).unwrap();
    h.update(|view, window, cx| view.set_keys(input_of(Some(&overlap)), window, cx));
    h.draw();
    assert!(!h.key("alt-c"));
    assert!(editor(&mut h).conflicts_only);
    assert_eq!(
        ids(&mut h),
        [
            ("shell.palette.toggle".into(), "F1".into()),
            ("shell.palette.toggle".into(), "Ctrl+Alt+P".into()),
            ("shell.problems.show".into(), "Ctrl+Alt+P".into()),
        ]
    );
    assert!(!h.key("alt-c"));
    assert!(!editor(&mut h).conflicts_only);
    h.finish();
}

/// `ux.md` 11 「녹화」 and `hbs_view_settings.md` KEY-C 2 (받을 수 없는 키에서 [받기]가 꺼지고
/// 이유가 보이며, 충돌이 있으면 가려질 행이 보인다): the recording window opens on the selected row
/// with the focus in its field and the settings context on the focus path; each key that cannot
/// be bound turns [받기] off with its reason and `Enter` writes nothing; a third key is not taken;
/// a key that beats another row lists that row and [받기] says `그래도 묶기`; `Enter` on keys that
/// can be bound writes the row's change. Catches a recorder that writes refused keys, hides a
/// conflict, or records more than two keys.
#[gpui::test]
fn the_recording_judges_each_key_before_it_is_written(cx: &mut TestAppContext) {
    let mut h = open(cx, input_of(None));
    let events = h.record::<SettingsView, SettingsViewEvent>(&h.view.clone());
    select(&mut h, "shell.problems.show", "ctrl-shift-m");
    press(&mut h, KeyButton::Row(KeyCommand::Add));
    let recorder = editor(&mut h).recorder.expect("the recording window");
    assert_eq!(recorder.focus, RecorderFocus::Field);
    assert_eq!(recorder.action, "문제: 보이기");
    let stack = h.cx.update(|window, _| window.context_stack());
    assert!(
        stack.iter().any(|c| c.contains("HbsSettings")),
        "the settings context is on the focus path: {stack:?}"
    );
    let refused = |h: &mut SettingsHarness, strokes: &[&'static str], reason: &str| {
        for stroke in strokes {
            assert!(!h.key(stroke), "{stroke} is the recording's");
        }
        let recorder = editor(h).recorder.unwrap();
        assert_eq!(recorder.refused.as_deref(), Some(reason), "{strokes:?}");
        assert!(!h.key("enter"));
        assert!(editor(h).recorder.is_some(), "Enter does not accept");
        for _ in strokes {
            h.key("backspace");
        }
    };
    refused(&mut h, &["f"], "첫 키에 Ctrl이나 Alt가 없음");
    refused(&mut h, &["alt-f4"], "시스템이 쥔 키");
    refused(&mut h, &["ctrl-k", "delete"], "부품의 키");
    refused(&mut h, &["win-a"], "키를 읽지 못함 · 받지 않는 수식키 win");
    assert!(!h.key("ctrl-k"));
    assert!(!h.key("ctrl-j"));
    assert!(!h.key("ctrl-l"));
    let recorder = editor(&mut h).recorder.unwrap();
    assert_eq!(recorder.shown, "Ctrl+K Ctrl+J");
    assert_eq!(recorder.lines, ["키가 둘보다 많음"]);
    h.key("backspace");
    h.key("backspace");
    assert!(!h.key("f4"));
    let recorder = editor(&mut h).recorder.unwrap();
    assert_eq!(recorder.refused, None);
    assert_eq!(recorder.accept, "그래도 묶기");
    assert_eq!(
        recorder.conflicts,
        ["가려짐(사용자 키) · shell.run.start · F4 · Shell · 기본"]
    );
    assert_eq!(
        writes(&events),
        Vec::<Vec<KeymapEdit>>::new(),
        "nothing written yet"
    );
    h.key("enter");
    assert!(editor(&mut h).recorder.is_none());
    assert_eq!(
        writes(&events),
        [vec![KeymapEdit::Bind {
            keys: keys("f4"),
            action: id("shell.problems.show"),
            context: Some(KeyContext::Shell),
        }]]
    );
    // A default key changed: one `unbind` and one `bind` in its context.
    select(&mut h, "shell.region.next", "ctrl-alt-right");
    press(&mut h, KeyButton::Row(KeyCommand::Change));
    h.key("ctrl-alt-left");
    assert_eq!(editor(&mut h).recorder.unwrap().accept, "받기");
    h.key("enter");
    assert_eq!(
        writes(&events),
        [vec![
            KeymapEdit::Unbind {
                keys: keys("ctrl-alt-right"),
                action: id("shell.region.next"),
                context: Some(KeyContext::Shell),
            },
            KeymapEdit::Bind {
                keys: keys("ctrl-alt-left"),
                action: id("shell.region.next"),
                context: Some(KeyContext::Shell),
            },
        ]]
    );
    h.finish();
}

/// ACC-7.20 (마) at the view (`hbs_view_settings.md` KEY-C 2, 녹화와 안전 키): while the
/// recording window is up, `Ctrl+Shift+F12` is not recorded (the field says `잠긴 키` and [받기]
/// is off) and goes on to the binding of the settings context, once; `ctrl-w` and `escape` are
/// the recording's: the window does not close, `escape` closes the recording only. The binding is
/// this test's own probe in `HbsSettings`, as the locked binding is (the app's is tested by the
/// assembly). Catches an interceptor that swallows or records the locked key, or lets the
/// window's keys run while recording.
#[gpui::test]
fn the_locked_key_is_not_recorded_and_reaches_its_binding(cx: &mut TestAppContext) {
    let hits = Rc::new(Cell::new(0));
    let count = hits.clone();
    cx.update(|cx| {
        cx.bind_keys([KeyBinding::new(
            "ctrl-shift-f12",
            SafetyProbe,
            Some("HbsSettings"),
        )]);
        cx.on_action(move |_: &SafetyProbe, _| count.set(count.get() + 1));
    });
    let mut h = open(cx, input_of(None));
    let events = h.record::<SettingsView, SettingsViewEvent>(&h.view.clone());
    select(&mut h, "shell.problems.show", "ctrl-shift-m");
    press(&mut h, KeyButton::Row(KeyCommand::Change));
    h.key("ctrl-k");
    h.key("ctrl-shift-f12");
    assert_eq!(hits.get(), 1, "the locked key ran its binding once");
    let recorder = editor(&mut h).recorder.expect("still recording");
    assert_eq!(recorder.shown, "잠긴 키");
    assert_eq!(recorder.refused.as_deref(), Some("잠긴 키"));
    h.key("enter");
    assert!(
        editor(&mut h).recorder.is_some(),
        "the locked key is not accepted"
    );
    assert!(!h.key("ctrl-w"));
    assert!(!h.key("escape"));
    assert!(
        editor(&mut h).recorder.is_none(),
        "escape closed the recording"
    );
    let events_after = h.record::<SettingsView, SettingsViewEvent>(&h.view.clone());
    let events = events.take();
    assert!(
        !events.contains(&SettingsViewEvent::CloseRequested),
        "{events:?}"
    );
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, SettingsViewEvent::KeysWrite(_)))
    );
    assert_eq!(hits.get(), 1);
    // Outside the recording the window's keys are the window's again.
    assert!(!h.key("ctrl-w"));
    assert_eq!(events_after.take(), [SettingsViewEvent::CloseRequested]);
    h.finish();
}

/// `Enter` on a selected row opens the recording window; its own keys: `Tab` goes to [받기] and
/// [취소] and back, `Enter` on [취소] closes it without a write. Catches a row's `Enter` that does
/// nothing, a focus that leaves the window, and a cancel that writes.
#[gpui::test]
fn the_recording_window_moves_its_focus_among_its_three_places(cx: &mut TestAppContext) {
    let mut h = open(cx, input_of(None));
    let events = h.record::<SettingsView, SettingsViewEvent>(&h.view.clone());
    select(&mut h, "shell.problems.show", "ctrl-shift-m");
    // `Enter` on the selected row is [키 바꾸기] (`ux.md` 11).
    assert!(!h.key("enter"));
    assert!(
        editor(&mut h).recorder.is_some(),
        "Enter on the row opened the recording"
    );
    h.key("ctrl-k");
    h.key("ctrl-p");
    for want in [
        RecorderFocus::Accept,
        RecorderFocus::Cancel,
        RecorderFocus::Field,
        RecorderFocus::Accept,
        RecorderFocus::Cancel,
    ] {
        h.key("tab");
        assert_eq!(editor(&mut h).recorder.unwrap().focus, want);
    }
    h.key("enter");
    assert!(editor(&mut h).recorder.is_none());
    assert_eq!(writes(&events), Vec::<Vec<KeymapEdit>>::new());
    h.finish();
}

/// `ux.md` 11 「행의 동작」: [키 없애기] of a default row writes its `unbind` in its context and
/// says first that the action keeps no key; of a user row removes the row; [기본값으로] removes the
/// action's rows; locked, fixed and `키 없음` rows are off with their reasons; without rows
/// [기본값으로] is off. Catches a removal of the wrong kind of row and an edit on a row that cannot
/// be edited.
#[gpui::test]
fn each_command_of_a_row_writes_its_change_or_says_why_not(cx: &mut TestAppContext) {
    let chord = std::fs::read(folder().join("chord.keymap.toml")).unwrap();
    let mut h = open(cx, input_of(Some(&chord)));
    let events = h.record::<SettingsView, SettingsViewEvent>(&h.view.clone());
    select(&mut h, "shell.region.next", "ctrl-alt-right");
    let frame = editor(&mut h);
    assert_eq!(frame.lines, ["이 동작에 키가 남지 않음"], "its only key");
    assert_eq!(
        disabled(&frame, KeyButton::Row(KeyCommand::Reset)).as_deref(),
        Some("쓸 수 없음(기본값임)"),
        "the file has no row of it"
    );
    select(&mut h, "shell.run.start", "f4");
    let frame = editor(&mut h);
    assert_eq!(
        frame.lines,
        Vec::<gpui::SharedString>::new(),
        "the user key of the file stays"
    );
    assert_eq!(disabled(&frame, KeyButton::Row(KeyCommand::Reset)), None);
    press(&mut h, KeyButton::Row(KeyCommand::Remove));
    assert_eq!(
        writes(&events),
        [vec![KeymapEdit::Unbind {
            keys: keys("f4"),
            action: id("shell.run.start"),
            context: Some(KeyContext::Shell),
        }]]
    );
    let user = input_of(Some(&chord)).file.user.clone().unwrap();
    let row = &user.rows[0];
    let action = row.action.as_ref().unwrap().text.clone().unwrap();
    let written = row.key.as_ref().unwrap().text.clone().unwrap();
    select(&mut h, &action, &written);
    let frame = editor(&mut h);
    assert_eq!(
        frame.lines,
        Vec::<gpui::SharedString>::new(),
        "the action keeps its default key"
    );
    press(&mut h, KeyButton::Row(KeyCommand::Remove));
    press(&mut h, KeyButton::Row(KeyCommand::Reset));
    assert_eq!(
        writes(&events),
        [
            vec![KeymapEdit::RemoveRow(hbs_workspace::RowId::of(row))],
            vec![KeymapEdit::ResetAction(id(&action))],
        ]
    );
    for (action, written, why) in [
        ("shell.safety.make_safe", "ctrl-shift-f12", "잠긴 키"),
        ("review.cancel_confirmation", "escape", "고정 키"),
        ("hbstudio.bench.keep", "", "이 동작에는 키를 줄 수 없음"),
    ] {
        select(&mut h, action, written);
        let frame = editor(&mut h);
        for command in [KeyCommand::Change, KeyCommand::Add, KeyCommand::Remove] {
            assert_eq!(
                disabled(&frame, KeyButton::Row(command)).as_deref(),
                Some(why),
                "{action} {command:?}"
            );
            press(&mut h, KeyButton::Row(command));
        }
        assert!(editor(&mut h).recorder.is_none());
    }
    assert_eq!(writes(&events), Vec::<Vec<KeymapEdit>>::new());
    h.finish();
}

/// `ux.md` 11 (범주 머리에 [모두 기본값으로](셸의 물음, 기본 답 취소)): the question comes first,
/// its first focus is `취소`; `Enter` there and `escape` close it with no write and the window
/// stays; its first answer writes the removal of every row. Without rows it is off. Catches a
/// reset without the question, a default answer that resets, and an `escape` that closes the
/// window.
#[gpui::test]
fn reset_all_asks_first_and_its_default_is_cancel(cx: &mut TestAppContext) {
    let mut h = open(cx, input_of(None));
    assert_eq!(
        disabled(&editor(&mut h), KeyButton::ResetAll).as_deref(),
        Some("쓸 수 없음(기본값임)")
    );
    let chord = std::fs::read(folder().join("chord.keymap.toml")).unwrap();
    h.update(|view, window, cx| view.set_keys(input_of(Some(&chord)), window, cx));
    h.draw();
    let events = h.record::<SettingsView, SettingsViewEvent>(&h.view.clone());
    press(&mut h, KeyButton::ResetAll);
    assert!(editor(&mut h).question);
    assert!(!h.key("enter"));
    assert!(!editor(&mut h).question);
    press(&mut h, KeyButton::ResetAll);
    assert!(!h.key("escape"));
    assert!(!editor(&mut h).question);
    assert_eq!(
        events.take(),
        Vec::<SettingsViewEvent>::new(),
        "no write, the window stays"
    );
    press(&mut h, KeyButton::ResetAll);
    h.key("tab");
    h.key("enter");
    assert_eq!(writes(&events), [vec![KeymapEdit::ResetAll]]);
    h.finish();
}

/// `ux.md` 11 「파일의 상태」 and 3 「키의 낱말」: before the first read, over a broken file, a file
/// changed on disk, a write that runs or failed, and a table the apply function refused, the
/// banner says why and every edit of a row is off with `쓸 수 없음(이유)`; a changed file's
/// `다시 읽기` asks for a read; the refused table's keys are not listed, and [모두 기본값으로] stays
/// on. Catches an edit over a file the model would refuse, a refused table shown as the keys, and
/// a state with no words.
#[gpui::test]
fn the_file_state_turns_the_edits_off_and_says_why(cx: &mut TestAppContext) {
    let chord = std::fs::read(folder().join("chord.keymap.toml")).unwrap();
    let mut h = open(cx, input_of(Some(&chord)));
    let base = input_of(Some(&chord));
    let cases: Vec<(&str, KeyEditorInput, KeyBannerKind, &str)> = vec![
        (
            "not read",
            KeyEditorInput {
                file: Arc::new(KeymapSnapshot {
                    file: KeymapFile::NotRead,
                    user: None,
                    ..(*base.file).clone()
                }),
                ..base.clone()
            },
            KeyBannerKind::NotRead,
            "쓸 수 없음(찾는 중)",
        ),
        (
            "broken",
            input_of(Some(b"version = 1\n[[bind]]\nkey = \"f6\n")),
            KeyBannerKind::FileNotUsable,
            "쓸 수 없음(키 파일 오류)",
        ),
        (
            "changed on disk",
            KeyEditorInput {
                file: Arc::new(KeymapSnapshot {
                    changed_on_disk: true,
                    stored: Stored::No(WriteRefusal::ChangedOnDisk),
                    ..(*base.file).clone()
                }),
                ..base.clone()
            },
            KeyBannerKind::ChangedOnDisk,
            "쓸 수 없음(디스크의 키 파일이 바뀜)",
        ),
        (
            "writing",
            KeyEditorInput {
                file: Arc::new(KeymapSnapshot {
                    stored: Stored::Writing,
                    ..(*base.file).clone()
                }),
                ..base.clone()
            },
            KeyBannerKind::Writing,
            "쓸 수 없음(저장 중)",
        ),
        (
            "refused",
            KeyEditorInput {
                table: Arc::new(hbs_keymap::effective(&base.catalog, None)),
                refusal: Some(["the cause".into(), "그 원인".into()]),
                ..base.clone()
            },
            KeyBannerKind::NotApplied,
            "쓸 수 없음(키를 적용하지 못함)",
        ),
    ];
    let events = h.record::<SettingsView, SettingsViewEvent>(&h.view.clone());
    for (name, input, banner, why) in cases {
        let refused = name == "refused";
        h.update(|view, window, cx| view.set_keys(input, window, cx));
        h.draw();
        select(&mut h, "shell.run.start", "f4");
        let frame = editor(&mut h);
        assert!(
            frame.banners.iter().any(|b| b.kind == banner),
            "{name}: {:?}",
            frame.banners
        );
        for command in hbs_view_settings::KEY_COMMANDS {
            assert_eq!(
                disabled(&frame, KeyButton::Row(command)).as_deref(),
                Some(why),
                "{name}"
            );
        }
        if refused {
            assert_eq!(
                frame
                    .banners
                    .iter()
                    .find(|b| b.kind == banner)
                    .unwrap()
                    .text,
                "키를 적용하지 못함: 그 원인"
            );
            assert!(
                !frame
                    .shown_rows()
                    .iter()
                    .any(|r| r.source.as_deref() == Some("사용자"))
            );
            assert_eq!(disabled(&frame, KeyButton::ResetAll), None, "{name}");
        }
        if name == "changed on disk" {
            let reload = frame.banners.iter().find(|b| b.kind == banner).unwrap();
            assert_eq!(reload.button, Some(hbs_view_settings::BannerButton::Reload));
        }
    }
    assert_eq!(writes(&events), Vec::<Vec<KeymapEdit>>::new());
    let failed = KeyEditorInput {
        file: Arc::new(KeymapSnapshot {
            stored: Stored::No(WriteRefusal::Patch(PatchError::NotATable)),
            ..(*base.file).clone()
        }),
        ..base.clone()
    };
    h.update(|view, window, cx| view.set_keys(failed, window, cx));
    h.draw();
    let frame = editor(&mut h);
    let banner = frame
        .banners
        .iter()
        .find(|b| b.kind == KeyBannerKind::NotStored)
        .unwrap();
    assert_eq!(banner.text, "저장하지 못함: 여기서는 고칠 수 없음");
    h.finish();
}

/// Choosing the category reads the key file once (`hbs_keymap.md` 7.1: 키 편집기를 열 때); the
/// banner's `다시 읽기` asks again. Catches an editor that shows a file read long ago.
#[gpui::test]
fn opening_the_key_editor_asks_for_a_read(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, None);
    h.draw();
    let events = h.record::<SettingsView, SettingsViewEvent>(&h.view.clone());
    h.update(|view, window, cx| view.show_keys(window, cx));
    h.draw();
    h.update(|view, window, cx| view.show_keys(window, cx));
    h.draw();
    assert_eq!(events.take(), [SettingsViewEvent::KeysReloadRequested]);
    h.finish();
}

/// The rows are prepared once per input and filter, and a render only shares them (PF-1): two
/// frames over the same input hold the same rows (`Arc`). Catches rows built in the render.
#[gpui::test]
fn the_rows_are_shared_by_every_render(cx: &mut TestAppContext) {
    let mut h = open(cx, input_of(None));
    let first = editor(&mut h);
    h.draw();
    let second = editor(&mut h);
    assert!(Arc::ptr_eq(&first.rows, &second.rows));
    assert!(Arc::ptr_eq(&first.visible, &second.visible));
    h.finish();
}

/// Judgment J159 F1 (`hbs_view_settings.md` 「꾸러미 KEY-G2」 7): in every state in which the
/// window takes keystrokes itself or shows a dialog, `Ctrl+Shift+F12` reaches the binding of the
/// settings context once: the search field with [키로 찾기] (the key is not searched), the
/// question of [모두 기본값으로], and the recording window with the focus on each of its three
/// places. The binding is this test's probe in `HbsSettings`. Catches a state that stops or
/// takes the locked key (`|| locked` removed from the search's branch of the interceptor).
#[gpui::test]
fn the_locked_key_reaches_its_binding_in_every_state_that_takes_keys(cx: &mut TestAppContext) {
    let hits = Rc::new(Cell::new(0));
    let count = hits.clone();
    cx.update(|cx| {
        cx.bind_keys([KeyBinding::new(
            "ctrl-shift-f12",
            SafetyProbe,
            Some("HbsSettings"),
        )]);
        cx.on_action(move |_: &SafetyProbe, _| count.set(count.get() + 1));
    });
    let chord = std::fs::read(folder().join("chord.keymap.toml")).unwrap();
    let mut h = open(cx, input_of(Some(&chord)));
    // [키로 찾기]: the search field takes the keys.
    press(&mut h, KeyButton::SearchByKeys);
    h.key("ctrl-k");
    h.key("ctrl-shift-f12");
    assert_eq!(hits.get(), 1, "search by keys");
    assert_eq!(
        editor(&mut h).by_keys.as_deref(),
        Some("Ctrl+K"),
        "not searched"
    );
    press(&mut h, KeyButton::SearchByKeys);
    // The question of [모두 기본값으로].
    press(&mut h, KeyButton::ResetAll);
    assert!(editor(&mut h).question);
    h.key("ctrl-shift-f12");
    assert_eq!(hits.get(), 2, "the question");
    assert!(editor(&mut h).question, "the question stays");
    h.key("escape");
    // The recording window, its field and its two buttons.
    select(&mut h, "shell.problems.show", "ctrl-shift-m");
    press(&mut h, KeyButton::Row(KeyCommand::Add));
    for (n, place) in [
        RecorderFocus::Field,
        RecorderFocus::Accept,
        RecorderFocus::Cancel,
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(editor(&mut h).recorder.unwrap().focus, place);
        h.key("ctrl-shift-f12");
        assert_eq!(hits.get(), 3 + n as u32, "{place:?}");
        h.key("tab");
    }
    assert!(editor(&mut h).recorder.is_some());
    h.finish();
}

/// Judgment J159 F2: the recording window of a user row closes when the key file is read again
/// and that row is not there as it was, and says why; nothing is written. A row of the list that
/// the file no longer holds is not written either. Catches a recording that writes its keys into
/// the row now at the old place (another action's).
#[gpui::test]
fn a_row_changed_by_a_read_is_not_written(cx: &mut TestAppContext) {
    let chord = std::fs::read(folder().join("chord.keymap.toml")).unwrap();
    let mut h = open(cx, input_of(Some(&chord)));
    let events = h.record::<SettingsView, SettingsViewEvent>(&h.view.clone());
    select(&mut h, "shell.run.start", "ctrl-k ctrl-r");
    press(&mut h, KeyButton::Row(KeyCommand::Change));
    assert!(editor(&mut h).recorder.is_some());
    h.key("ctrl-k");
    h.key("ctrl-m");
    let other =
        b"version = 1\n\n[[bind]]\nkey = \"ctrl-k ctrl-r\"\naction = \"shell.problems.show\"\n";
    h.update(|view, window, cx| view.set_keys(input_of(Some(other)), window, cx));
    h.draw();
    let frame = editor(&mut h);
    assert!(frame.recorder.is_none(), "the recording closed");
    assert!(
        frame
            .banners
            .iter()
            .any(|b| b.text == "저장하지 못함: 행이 바뀌어 다시 고르기"),
        "{:?}",
        frame.banners
    );
    h.key("enter");
    assert_eq!(writes(&events), Vec::<Vec<KeymapEdit>>::new());
    // A list row still built from the file before a read: its removal is not written.
    select(&mut h, "shell.problems.show", "ctrl-k ctrl-r");
    let stale = input_of(Some(&chord));
    h.update(|view, window, cx| {
        view.set_keys(stale, window, cx);
        view.press_key_button(KeyButton::Row(KeyCommand::Remove), window, cx);
    });
    h.draw();
    assert_eq!(writes(&events), Vec::<Vec<KeymapEdit>>::new());
    h.finish();
}

/// Judgment J159 F5, F6 and [키 없애기] of a row with no context: a write the model refused at
/// once is said in the editor's banner; a failed write names its step and the temporary file left
/// behind as the settings file's does; a patch's refusal is a fixed word; before [키 없애기] of a
/// user row with no `context` the editor says the whole row goes. Catches a refusal said only in
/// the main window, a failure without its step, and a removal whose reach is not said.
#[gpui::test]
fn refusals_failures_and_a_whole_row_are_said(cx: &mut TestAppContext) {
    let mut h = open(cx, input_of(None));
    h.update(|view, window, cx| {
        view.key_write_refused(
            [
                "Could not save: Too many rows: 2049, limit 2048".into(),
                "저장하지 못함: 행이 너무 많음: 2049개, 한도 2048개".into(),
            ],
            window,
            cx,
        )
    });
    h.draw();
    assert!(
        editor(&mut h)
            .banners
            .iter()
            .any(|b| b.kind == KeyBannerKind::NotStored
                && b.text == "저장하지 못함: 행이 너무 많음: 2049개, 한도 2048개")
    );
    let base = input_of(None);
    let failure = hbs_workspace::SettingsWriteFailure {
        step: hbs_workspace::SaveStep::Replace,
        failure: hbs_workspace::IoFailure {
            kind: std::io::ErrorKind::PermissionDenied,
            os_code: Some(5),
            message: "access denied".into(),
        },
        leftover: None,
    };
    let failed = KeyEditorInput {
        file: Arc::new(KeymapSnapshot {
            stored: Stored::No(WriteRefusal::Io(failure.failure.clone())),
            ..(*base.file).clone()
        }),
        write_failure: Some(failure),
        ..base.clone()
    };
    h.update(|view, window, cx| view.set_keys(failed, window, cx));
    h.draw();
    assert!(
        editor(&mut h)
            .banners
            .iter()
            .any(|b| b.text == "저장하지 못함: 파일을 바꾸지 못함: 운영체제 원문: access denied"),
        "{:?}",
        editor(&mut h).banners
    );
    for (error, word) in [
        (PatchError::NoSuchPath, "저장하지 못함: 행을 찾지 못함"),
        (PatchError::KeyExists, "저장하지 못함: 항목이 이미 있음"),
        (
            PatchError::StaleTree,
            "저장하지 못함: 읽은 내용과 맞지 않음",
        ),
    ] {
        assert_eq!(
            hbs_view_settings::key_not_stored_in(
                hbs_ui::UiLanguage::Korean,
                &WriteRefusal::Patch(error)
            ),
            word
        );
    }
    // A user row of the zoom with no context binds it in `Shell` and `Settings`.
    let whole = b"version = 1\n\n[[bind]]\nkey = \"ctrl-k ctrl-z\"\naction = \"shell.zoom.in\"\n";
    h.update(|view, window, cx| view.set_keys(input_of(Some(whole)), window, cx));
    h.draw();
    select(&mut h, "shell.zoom.in", "ctrl-k ctrl-z");
    assert_eq!(
        editor(&mut h).lines,
        ["행 전체가 지워짐: 모든 문맥(Shell, Settings)의 키"]
    );
    h.finish();
}
