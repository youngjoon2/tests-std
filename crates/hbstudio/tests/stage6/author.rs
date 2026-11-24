//! ADR 0037 B. Native input goes to the in-memory GPUI test platform.
use crate::{
    scenario,
    support::{AppHarness, ScratchApp},
};
use gpui::TestAppContext;
use hbs_workspace::DocumentId;
use std::fs;
fn key(h: &mut AppHarness, k: &'static str) {
    h.main_window().draw();
    scenario::press(h, k);
    h.settle();
}
fn select(h: &mut AppHarness, label: &str) {
    let view = h.read(|a, _| a.author_dialog().expect("author dialog"));
    let (index, rows) = view.read_with(&h.cx, |d, _| {
        (
            d.offered().position(|v| v == label),
            d.offered().collect::<Vec<_>>().join(", "),
        )
    });
    let i = index.unwrap_or_else(|| panic!("missing {label}: {rows}"));
    let picker = view.read_with(&h.cx, |d, _| d.picker().expect("choice list"));
    let n = view.read_with(&h.cx, |d, _| d.offered().count());
    for _ in 0..=n {
        if picker.read_with(&h.cx, |p, _| p.active_index()) == Some(i) {
            key(h, "enter");
            return;
        }
        let before = picker.read_with(&h.cx, |p, _| p.active_index());
        key(
            h,
            if before.is_some_and(|b| b > i) {
                "up"
            } else {
                "down"
            },
        );
        assert_ne!(
            picker.read_with(&h.cx, |p, _| p.active_index()),
            before,
            "{label}"
        );
    }
    panic!("could not select {label}");
}
fn input(h: &mut AppHarness, value: &str) {
    if !value.is_empty() {
        scenario::set_clipboard(h, value);
        key(h, "ctrl-v");
    }
    key(h, "enter");
}
fn menu(h: &mut AppHarness, doc: DocumentId, line: usize) {
    scenario::focus_view(h, doc);
    key(h, "ctrl-home");
    for _ in 0..line {
        key(h, "down");
    }
    scenario::run_title(h, "Scenario: Edit structure");
    h.settle();
}
fn begin(h: &mut AppHarness, doc: DocumentId, line: usize, place: &str, which: &str) {
    menu(h, doc, line);
    select(h, place);
    select(h, which);
}
fn apply(h: &mut AppHarness) {
    let view = h.read(|a, _| a.author_dialog().unwrap());
    assert!(
        view.read_with(&h.cx, |d, _| d.preview().is_some()),
        "{}",
        view.read_with(&h.cx, |d, _| format!("{:?}", d.error()))
    );
    key(h, "enter");
    assert!(h.read(|a, _| a.author_dialog().is_none()));
}
#[gpui::test]
fn keyboard_authoring_from_empty_project_matches_the_handwritten_scenario(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("empty-author");
    let inputs = crate::support::engine::install(&scratch);
    scratch.write(&scratch.settings_file(), b"language = 'en'\n");
    let empty = scratch.root().join("empty-project");
    fs::create_dir(&empty).unwrap();
    let path = empty.join("scenario.hbt");
    let choice = path.clone();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    h.update(|a, cx| a.open_folder(&empty, cx)).unwrap();
    h.settle();
    let shell = scenario::shell(&h);
    h.main_window()
        .update(|w, cx| {
            shell.update(cx, |s, cx| {
                s.run_command(hbstudio::COMMAND_NEW_DOCUMENT, w, cx)
            })
        })
        .unwrap();
    h.settle();
    assert!(h.cx.did_prompt_for_new_path());
    h.cx.simulate_new_path_selection(move |_| Some(choice));
    h.settle();
    let docs = h.read(|a, _| a.models().documents().clone());
    let doc = docs.read_with(&h.cx, |d, _| d.ids()[0]);
    let bytes = |h: &AppHarness| {
        docs.read_with(&h.cx, |d, _| {
            d.snapshot(doc).unwrap().text.as_bytes().to_vec()
        })
    };
    assert!(bytes(&h).is_empty());
    menu(&mut h, doc, 0);
    let dialog = h.read(|a, _| a.author_dialog().unwrap());
    let picker = dialog.read_with(&h.cx, |d, _| d.picker().unwrap());
    scenario::set_clipboard(&h, "file");
    key(&mut h, "ctrl-v");
    let settings = h.read(|a, _| a.models().settings().clone());
    h.cx.update(|cx| {
        settings.update(cx, |s, cx| {
            s.set(
                hbs_workspace::SettingKey::UiFontSize,
                hbs_workspace::SettingValue::Px(19),
                cx,
            )
            .unwrap()
        })
    });
    h.settle();
    assert_eq!(dialog.read_with(&h.cx, |d, _| d.picker().unwrap()), picker);
    assert_eq!(
        picker.read_with(&h.cx, |p, cx| p.input().read(cx).value().to_owned()),
        "file"
    );
    key(&mut h, "escape");
    begin(&mut h, doc, 0, "Add at file level", "uses");
    select(&mut h, "supply");
    input(&mut h, "main");
    apply(&mut h);
    begin(&mut h, doc, 0, "Insert after", "test");
    input(&mut h, "Example");
    apply(&mut h);
    begin(&mut h, doc, 1, "Insert inside", "setup");
    apply(&mut h);
    begin(&mut h, doc, 2, "Insert inside", "main.off");
    apply(&mut h);
    begin(&mut h, doc, 2, "Insert after", "step");
    input(&mut h, "Apply");
    apply(&mut h);
    begin(&mut h, doc, 4, "Insert inside", "main.set");
    input(&mut h, "5");
    assert!(h.read(|a, cx| a.author_dialog().unwrap().read(cx).error().is_some()));
    key(&mut h, "ctrl-a");
    input(&mut h, "5V");
    input(&mut h, "1A");
    apply(&mut h);
    begin(&mut h, doc, 5, "Insert after", "wait");
    input(&mut h, "2 ms");
    apply(&mut h);
    begin(&mut h, doc, 4, "Insert after", "teardown");
    apply(&mut h);
    let before = bytes(&h);
    begin(&mut h, doc, 7, "Insert inside", "main.off");
    apply(&mut h);
    let expected = include_bytes!("../../../../fixtures/s6/author/scenario.hbt");
    assert_eq!(bytes(&h), expected);
    assert!(!path.exists());
    scenario::focus_view(&mut h, doc);
    key(&mut h, "ctrl-z");
    assert_eq!(bytes(&h), before);
    key(&mut h, "ctrl-y");
    assert_eq!(bytes(&h), expected);
    key(&mut h, "ctrl-s");
    assert_eq!(fs::read(&path).unwrap(), expected);
    menu(&mut h, doc, 5);
    select(&mut h, "Duplicate");
    let view = h.read(|a, _| a.author_dialog().unwrap());
    assert!(view.read_with(&h.cx, |d, _| d.preview().unwrap().contains("main.set")));
    key(&mut h, "escape");
    assert_eq!(bytes(&h), expected);
    menu(&mut h, doc, 6);
    select(&mut h, "Move up");
    apply(&mut h);
    let written = std::str::from_utf8(expected).unwrap();
    let moved = written.replace(
        "    main.set voltage=5V limit=1A\n    wait 2 ms\n",
        "    wait 2 ms\n    main.set voltage=5V limit=1A\n",
    );
    assert_eq!(bytes(&h), moved.as_bytes());
    menu(&mut h, doc, 5);
    select(&mut h, "Delete");
    apply(&mut h);
    assert_eq!(bytes(&h), written.replace("    wait 2 ms\n", "").as_bytes());
    scenario::focus_view(&mut h, doc);
    key(&mut h, "ctrl-z");
    assert_eq!(bytes(&h), moved.as_bytes());
    key(&mut h, "ctrl-z");
    assert_eq!(bytes(&h), expected);
    menu(&mut h, doc, 6);
    select(&mut h, "Duplicate");
    apply(&mut h);
    assert_eq!(
        bytes(&h),
        written
            .replace("    wait 2 ms\n", "    wait 2 ms\n    wait 2 ms\n")
            .as_bytes()
    );
    scenario::focus_view(&mut h, doc);
    key(&mut h, "ctrl-z");
    assert_eq!(bytes(&h), expected);
    assert_eq!(fs::read(&path).unwrap(), expected);
    drop(h);
    scratch.finish();
}
