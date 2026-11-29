//! ADR 0037 B. Native input goes to the in-memory GPUI test platform.
use crate::{
    scenario,
    support::{AppHarness, ScratchApp},
};
use gpui::TestAppContext;
use hbs_workspace::DocumentId;
use std::fs;
fn key(h: &mut AppHarness, k: &'static str) {
    h.main_window().draw_now();
    scenario::press(h, k);
    h.settle();
}
fn select(h: &mut AppHarness, label: &str) {
    let view = h.read(|a, _| a.author_dialog().expect("author dialog"));
    let picker = view.read_with(&h.cx, |d, _| d.picker().expect("choice list"));
    let position = |h: &AppHarness| {
        picker.read_with(&h.cx, |p, _| {
            let target = p
                .items()
                .iter()
                .position(|row| row.label.as_ref() == label)
                .unwrap_or_else(|| panic!("missing {label}: {:?}", p.items()));
            assert!(p.items()[target].disabled_reason.is_none(), "{label}");
            (p.active_index().expect("enabled choice"), target)
        })
    };
    let (mut active, mut target) = position(h);
    if active.abs_diff(target) > 1 {
        scenario::set_clipboard(h, label);
        key(h, "ctrl-v");
        (active, target) = position(h);
    }
    // An exact name can still share a filtered list with longer names. Move through
    // that list with the same keys a user has, then confirm only the intended row.
    let arrow = if active < target { "down" } else { "up" };
    while active != target {
        key(h, arrow);
        let previous = active;
        (active, target) = position(h);
        assert!(
            active.abs_diff(target) < previous.abs_diff(target),
            "{label}"
        );
    }
    key(h, "enter");
}
fn input(h: &mut AppHarness, value: &str) {
    if !value.is_empty() {
        scenario::set_clipboard(h, value);
        key(h, "ctrl-v");
    }
    key(h, "enter");
}
/// The palette title of the structure editor in English and in Korean.
const EDIT_STRUCTURE: [&str; 2] = ["Scenario: Edit structure", "시나리오: 구조 편집"];
fn menu(h: &mut AppHarness, doc: DocumentId, line: usize) {
    menu_titled(h, doc, line, EDIT_STRUCTURE[0]);
}
fn menu_titled(h: &mut AppHarness, doc: DocumentId, line: usize, title: &str) {
    scenario::focus_view(h, doc);
    // The editor keeps focus for this sequence. The palette draws the new caret
    // before it opens, so the intermediate moves need no individual frame.
    scenario::press(h, "ctrl-home");
    for _ in 0..line {
        scenario::press(h, "down");
    }
    scenario::run_title(h, title);
    h.settle();
}
fn begin(h: &mut AppHarness, doc: DocumentId, line: usize, place: &str, which: &str) {
    begin_titled(h, doc, line, EDIT_STRUCTURE[0], place, which);
}
fn begin_titled(
    h: &mut AppHarness,
    doc: DocumentId,
    line: usize,
    title: &str,
    place: &str,
    which: &str,
) {
    menu_titled(h, doc, line, title);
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
async fn keyboard_authoring_from_empty_project_matches_the_handwritten_scenario(
    cx: &mut TestAppContext,
) {
    if hbs_testkit::supervise(
        "stage6::author::keyboard_authoring_from_empty_project_matches_the_handwritten_scenario",
        hbs_testkit::Limits {
            case: std::time::Duration::from_secs(65),
            reap: std::time::Duration::from_secs(15),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    cx.executor().allow_parking();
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
    // The project was empty when the author created the test. Select the fixture DUT
    // only for the user's run, after the source has been saved.
    let dut = empty.join("example.dut.toml");
    scratch.write(
        &dut,
        include_bytes!("../../../../fixtures/s7/author/example.dut.toml"),
    );
    scratch.write(
        &empty.join("example.sim.toml"),
        include_bytes!("../../../../fixtures/s7/author/example.sim.toml"),
    );
    h.update(|a, cx| {
        a.models().context().update(cx, |c, cx| {
            c.set(
                Some(dut.as_path().into()),
                None,
                Some(hbs_workspace::Target::Simulation),
                cx,
            )
        })
    });
    h.settle();
    let runs = h.read(|a, _| a.models().runs().unwrap().clone());
    assert!(runs.read_with(&h.cx, |r, _| r.snapshot().last.is_none()));
    scenario::focus_view(&mut h, doc);
    key(&mut h, "f4");
    h.settle();
    let dialog = h.read(|a, _| a.run_settings().unwrap());
    key(&mut h, "home");
    key(&mut h, "enter");
    assert_eq!(
        dialog.read_with(&h.cx, |d, _| d.frame().scope),
        Some(hbs_runs::RunScope::File)
    );
    assert_eq!(
        dialog.read_with(&h.cx, |d, _| d.frame().confirm),
        Some(hbs_view_run::ConfirmState::Run)
    );
    crate::run::choices::confirm_from_choices(&mut h);
    runs.condition::<hbs_runs::RunsEvent>(&h.cx, |r, _| {
        r.snapshot()
            .current
            .as_ref()
            .is_some_and(|c| c.phase == hbs_runs::Phase::Ended)
    })
    .await;
    let done = runs.read_with(&h.cx, |r, _| r.snapshot().current.clone().unwrap());
    assert_eq!(done.request.target, hbs_runs::RunTarget::Simulated);
    assert!(done.folder.as_ref().unwrap().join("run.jsonl").is_file());
    let record = done.outcome.as_ref().unwrap().results.as_ref().unwrap();
    assert_eq!(record.header().target, hbs_schema::Source::Simulated);
    assert_eq!(record.result().tests.len(), 1);
    let test = &record.result().tests[0];
    assert_eq!(test.title, "Example");
    assert_eq!(test.verdict, hbs_schema::Verdict::NoVerdict);
    assert_eq!(test.checks, 0);
    assert_eq!(
        record
            .input_text(&test.step.input)
            .unwrap()
            .unwrap()
            .as_bytes(),
        expected
    );
    assert_eq!(fs::read(&path).unwrap(), expected);
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    station
        .condition::<hbs_station::StationEvent>(&h.cx, |s, _| {
            matches!(&s.snapshot().session, hbs_station::SessionState::Ended(_))
        })
        .await;
    assert!(station.read_with(&h.cx, |s, _| matches!(
        &s.snapshot().session,
        hbs_station::SessionState::Ended(hbs_station::SessionEnd::Exited { code: 0 })
    )));
    drop(h);
    scratch.finish();
}

/// Catches typing-free authoring whose written bytes follow the screen language (ADR 0037 A.5
/// and B.2; S7-LANG3): the keyboard scenario of the test above, chosen with the Korean words of
/// the structure editor in the Korean screen, writes the same hand-written scenario byte for
/// byte. The declarations, the roles and the typed values are spellings, the same in both
/// languages.
#[gpui::test]
fn keyboard_authoring_in_the_korean_screen_writes_the_same_bytes(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("empty-author-ko");
    let inputs = crate::support::engine::install(&scratch);
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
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
    h.cx.simulate_new_path_selection(move |_| Some(choice));
    h.settle();
    let docs = h.read(|a, _| a.models().documents().clone());
    let doc = docs.read_with(&h.cx, |d, _| d.ids()[0]);
    let bytes = |h: &AppHarness| {
        docs.read_with(&h.cx, |d, _| {
            d.snapshot(doc).unwrap().text.as_bytes().to_vec()
        })
    };
    let title = EDIT_STRUCTURE[1];
    begin_titled(&mut h, doc, 0, title, "파일에 추가", "uses");
    select(&mut h, "supply");
    input(&mut h, "main");
    apply(&mut h);
    begin_titled(&mut h, doc, 0, title, "뒤에 추가", "test");
    input(&mut h, "Example");
    apply(&mut h);
    begin_titled(&mut h, doc, 1, title, "블록 안에 추가", "setup");
    apply(&mut h);
    begin_titled(&mut h, doc, 2, title, "블록 안에 추가", "main.off");
    apply(&mut h);
    begin_titled(&mut h, doc, 2, title, "뒤에 추가", "step");
    input(&mut h, "Apply");
    apply(&mut h);
    begin_titled(&mut h, doc, 4, title, "블록 안에 추가", "main.set");
    input(&mut h, "5V");
    input(&mut h, "1A");
    apply(&mut h);
    begin_titled(&mut h, doc, 5, title, "뒤에 추가", "wait");
    input(&mut h, "2 ms");
    apply(&mut h);
    begin_titled(&mut h, doc, 4, title, "뒤에 추가", "teardown");
    apply(&mut h);
    begin_titled(&mut h, doc, 7, title, "블록 안에 추가", "main.off");
    apply(&mut h);
    let expected = include_bytes!("../../../../fixtures/s6/author/scenario.hbt");
    assert_eq!(bytes(&h), expected);
    drop(h);
    scratch.finish();
}
