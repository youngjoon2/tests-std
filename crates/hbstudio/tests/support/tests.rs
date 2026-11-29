//! Tests of the test means: each test names the mistake of the means it would catch.
//!
//! `AppHarness` is tested through its uses: the tests of `start` and `finder` (package S2-G7)
//! start the assembly with it, and so does the probe of `surface/part2.rs` (contract row c2).
//! The scenario's files are tested here.

use gpui::{
    AppContext, Bounds, Entity, Focusable, Point, TestAppContext, WindowBounds, WindowOptions, px,
    size,
};
use hbs_ui::{InputTextStyle, TextInput, TextInputEvent, UiAppearance, install_text_input_keymap};
use hbs_workspace::fixtures::{PROJECT_EMPTY_FOLDERS, PROJECT_FILES};

use super::{ScratchApp, SpecTable, WindowDriver, code_spans, record, section, spec_table};

/// Catches scenario files written with other bytes or into another folder, inputs whose pack
/// place is not the scratch one, or a product place made before the scenario is written.
#[test]
fn write_scenario_puts_the_project_and_the_std_pack_into_their_folders() {
    use hbs_view_source::fixtures::scenario::{scenario_product_files, scenario_project_files};

    let scratch = ScratchApp::new("hbstudio-support-scenario");
    let product = scratch.product_place().to_path_buf();
    assert_eq!(product, scratch.root().join("packs"));
    assert!(!product.exists());
    assert_eq!(scratch.inputs().pack_places(), None);
    let places = scratch.inputs_with_packs();
    assert_eq!(places.folders(), &Ok(scratch.folders().clone()));
    let Some(places) = places.pack_places() else {
        panic!("the inputs carry no pack places");
    };
    assert_eq!(&*places.product, product.as_path());
    scratch.write_scenario();
    for file in scenario_project_files() {
        let path = scratch.project_path(file.path);
        assert_eq!(
            scratch.read(&path).as_deref(),
            Some(file.bytes),
            "{}",
            file.path
        );
    }
    for file in scenario_product_files() {
        let mut path = product.clone();
        path.extend(file.path.split('/'));
        assert_eq!(
            scratch.read(&path).as_deref(),
            Some(file.bytes),
            "{}",
            file.path
        );
    }
    assert_eq!(scratch.names(&product), ["std"]);
    scratch.finish();
}

/// Catches a scratch folder without its three folders, app folders that are not under it,
/// inputs over other folders, or a `finish` that leaves the folder.
#[test]
fn a_scratch_app_holds_three_empty_folders_until_finish() {
    let scratch = ScratchApp::new("hbstudio-support");
    let root = scratch.root().to_path_buf();
    assert_eq!(scratch.names(&root), ["local", "project", "roaming"]);
    assert_eq!(&*scratch.folders().roaming, root.join("roaming").as_path());
    assert_eq!(&*scratch.folders().local, root.join("local").as_path());
    assert_eq!(scratch.project_root(), root.join("project").as_path());
    assert!(scratch.names(scratch.project_root()).is_empty());
    assert_eq!(scratch.inputs().folders(), &Ok(scratch.folders().clone()));
    assert_eq!(
        scratch.settings_file(),
        root.join("roaming").join("settings.toml")
    );
    assert_eq!(
        scratch.ui_state_file(),
        root.join("local").join("ui-state.json")
    );
    scratch.finish();
    assert!(!root.exists());
}

/// Package FU-GB: a scratch folder that cannot be removed fails no test. A file in it is held
/// open with no sharing, so the removal is refused at once (no wait). Catches a `finish` that
/// panics on a failed removal (the one before FU-GB did), a note that does not name the folder
/// left, a removal said to be done while the folder is still there, and a removal that is not
/// done once nothing holds the file.
#[test]
fn finish_leaves_a_folder_it_cannot_remove_and_says_which() {
    use std::os::windows::fs::OpenOptionsExt;

    let scratch = ScratchApp::new("hbstudio-support-held");
    let root = scratch.root().to_path_buf();
    let path = scratch.project_path("held.txt");
    scratch.write(&path, b"held\n");
    let held = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&path)
        .unwrap_or_else(|e| panic!("{e}"));
    scratch.finish();
    assert!(path.is_file(), "the held file is left");
    let note = super::remove_or_leave(&root).unwrap_or_else(|| panic!("removed while held"));
    assert!(
        note.starts_with(&format!(
            "hbstudio test support: the scratch folder {} is left: removing it failed: ",
            root.display()
        )),
        "{note}"
    );
    assert!(root.is_dir(), "{note}");
    drop(held);
    assert_eq!(super::remove_or_leave(&root), None);
    assert!(!root.exists());
}

/// Catches a project written with other bytes, a path split wrongly (Hangul, spaces), a
/// missing empty folder, or a file written outside the project folder.
#[test]
fn write_project_writes_every_file_byte_for_byte_and_the_empty_folders() {
    let scratch = ScratchApp::new("hbstudio-support");
    scratch.write_project();
    for (relative, bytes) in PROJECT_FILES {
        let path = scratch.project_path(relative);
        assert!(path.starts_with(scratch.project_root()), "{relative}");
        assert_eq!(scratch.read(&path).as_deref(), Some(bytes), "{relative}");
    }
    for relative in PROJECT_EMPTY_FOLDERS {
        let path = scratch.project_path(relative);
        assert!(path.is_dir(), "{relative}");
        assert!(scratch.names(&path).is_empty(), "{relative}");
    }
    assert_eq!(
        scratch.project_path("tests/전원 시험/power cycle.hbt"),
        scratch
            .project_root()
            .join("tests")
            .join("전원 시험")
            .join("power cycle.hbt")
    );
    assert_eq!(
        scratch.names(scratch.project_root()),
        [".hbstudio", "README.md", "drafts", "target", "tests"]
    );
    assert_eq!(
        scratch.names(scratch.root()),
        ["local", "project", "roaming"]
    );
    scratch.finish();
}

/// Catches a `write` that does not make the folders or does not replace, and a `read` that
/// fails or answers bytes for a missing file.
#[test]
fn write_replaces_and_read_answers_none_for_a_missing_file() {
    let scratch = ScratchApp::new("hbstudio-support");
    let path = scratch.project_path("새 폴더/a b.hbt");
    assert_eq!(scratch.read(&path), None);
    scratch.write(&path, b"one\r\n");
    scratch.write(&path, b"two\n");
    assert_eq!(scratch.read(&path).as_deref(), Some(&b"two\n"[..]));
    assert_eq!(scratch.read(&scratch.settings_file()), None);
    scratch.finish();
}

/// A window of the test app with a kit text input as its root, opened with window options as
/// the assembly opens its windows.
fn input_window(cx: &mut TestAppContext) -> (Entity<TextInput>, WindowDriver) {
    cx.update(|cx| install_text_input_keymap(cx).unwrap());
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: Point::default(),
            size: size(px(640.), px(480.)),
        })),
        ..Default::default()
    };
    let window = cx
        .update(|cx| {
            cx.open_window(options, |window, cx| {
                let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
                cx.new(|cx| TextInput::new(appearance, InputTextStyle::Ui, 0, window, cx))
            })
        })
        .unwrap();
    let input = window.root(cx).unwrap();
    let driver = WindowDriver::new(window.into(), cx);
    (input, driver)
}

/// Catches a driver that does not activate its window, a `focus` that does not reach the
/// window, `keys` that do not reach the focused input handler, a `key` that reports a taken
/// key as propagated, or a recorder that misses or reorders events.
#[gpui::test]
fn a_window_driver_focuses_types_and_sends_keys_and_the_recorder_keeps_the_events(
    cx: &mut TestAppContext,
) {
    let (input, mut driver) = input_window(cx);
    driver.draw();
    assert!(driver.update(|window, _| window.is_window_active()));
    let handle = driver.update(|_, cx| input.focus_handle(cx));
    driver.focus(&handle);
    assert!(driver.is_focused(&handle));
    let events = record::<TextInput, TextInputEvent>(cx, &input);
    driver.keys("a b");
    assert_eq!(
        driver.update(|_, cx| input.read(cx).value().to_owned()),
        "ab"
    );
    assert_eq!(
        events.take(),
        [
            TextInputEvent::Changed("a".into()),
            TextInputEvent::Changed("ab".into())
        ]
    );
    assert!(!driver.key("backspace"));
    assert_eq!(
        driver.update(|_, cx| input.read(cx).value().to_owned()),
        "a"
    );
    assert_eq!(events.take(), [TextInputEvent::Changed("a".into())]);
    drop(events);
}

/// Catches a section that runs into the next heading of its level or stops at a deeper one.
#[test]
fn section_ends_at_the_next_heading_of_the_same_or_a_higher_level() {
    let document = "# 문서\n\n## 1. 하나\n가\n### 1.1 깊음\n나\n## 2. 둘\n다\n";
    assert_eq!(section(document, "## 1. 하나"), "\n가\n### 1.1 깊음\n나");
    assert_eq!(section(document, "### 1.1 깊음"), "\n나");
    assert_eq!(section(document, "## 2. 둘"), "\n다\n");
}

/// Catches a table reader that takes the wrong table, keeps the delimiter row, does not read
/// `\|`, or accepts a row of another width.
#[test]
fn spec_table_reads_the_table_by_its_header_and_refuses_a_ragged_row() {
    let text = "| x | y |\n|---|---|\n| 0 | 0 |\n\n| 자리 | 문구 |\n|---|---|\n| 제목 | `가` |\n| 글 | a \\| b |\n";
    assert_eq!(
        spec_table(text, &["자리", "문구"]),
        Ok(SpecTable {
            header: vec!["자리".into(), "문구".into()],
            rows: vec![
                vec!["제목".into(), "`가`".into()],
                vec!["글".into(), "a | b".into()],
            ],
        })
    );
    assert!(spec_table(text, &["없음"]).is_err());
    assert!(spec_table("| a | b |\n|---|---|\n| 1 |\n", &["a", "b"]).is_err());
    assert!(spec_table("| a | b |\n| 1 | 2 |\n", &["a", "b"]).is_err());
}

/// Catches a span reader that loses an empty span, splits at the wrong backticks or opens a
/// span at an unpaired backtick.
#[test]
fn code_spans_are_the_paired_backtick_runs_in_order() {
    assert_eq!(code_spans("`a` / `b c` / `d"), ["a", "b c"]);
    assert_eq!(code_spans("없음"), Vec::<&str>::new());
    assert_eq!(code_spans("``"), [""]);
}

/// Catches a `simulate_close` that does not ask the window's should-close callback or does
/// not answer with it: `false` without a callback, the callback's answer with one. The test
/// platform does not close the window either way.
#[gpui::test]
fn simulate_close_answers_with_the_should_close_callback(cx: &mut TestAppContext) {
    let (_input, mut driver) = input_window(cx);
    driver.draw();
    assert!(!driver.simulate_close());
    let asked = std::rc::Rc::new(std::cell::Cell::new(0));
    let count = asked.clone();
    driver.update(|window, cx| {
        window.on_window_should_close(cx, move |_, _| {
            count.set(count.get() + 1);
            true
        })
    });
    assert!(driver.simulate_close());
    assert_eq!(asked.get(), 1);
    assert_eq!(cx.windows().len(), 1);
}
