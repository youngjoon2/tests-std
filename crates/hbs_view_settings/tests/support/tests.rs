//! Tests of the harness itself, so a settings view test that fails points at the view.
//!
//! They assert only what holds whatever the view draws: where the harness puts the app
//! folders and the file, what it hands the service, that the view is the focused root of
//! its window, that the recorder keeps order, and how the document readers cut.

use super::*;
use hbs_view_settings::SettingsViewEvent;
use hbs_workspace::{KnownFolder, SettingsFile};

#[gpui::test]
fn the_harness_writes_the_settings_text_into_scratch_app_folders(cx: &mut TestAppContext) {
    let text = b"ui_font_size = 18\n";
    let h = SettingsHarness::new(cx, Some(text));
    let scratch = h.scratch();
    let root = scratch.root().to_path_buf();
    assert!(root.is_absolute());
    assert_eq!(scratch.folders().roaming.as_ref(), root.join("roaming"));
    assert_eq!(scratch.folders().local.as_ref(), root.join("local"));
    assert_eq!(
        scratch.settings_file(),
        root.join("roaming").join("settings.toml")
    );
    assert_eq!(scratch.settings_bytes().as_deref(), Some(&text[..]));
    // Replacing the file is what a test of the changed-on-disk banner does.
    scratch.write_settings(b"ui_font_size = 20\n");
    assert_eq!(
        scratch.settings_bytes().as_deref(),
        Some(&b"ui_font_size = 20\n"[..])
    );
    h.finish();
    assert!(!root.exists());
}

#[gpui::test]
fn a_new_harness_has_drawn_before_the_first_read_of_the_service_ended(cx: &mut TestAppContext) {
    // `hbs_workspace.md` 27.7 items 2 and 3: the read runs on the background executor, and
    // until it ends the file is `NotRead`. The harness runs no pending work before its first
    // frame, so a test can see that state; `draw` then lets the read end.
    let mut h = SettingsHarness::new(cx, Some(b"theme_mode = \"dark\"\n"));
    assert_eq!(h.snapshot().file, SettingsFile::NotRead);
    let handle = h.view_focus();
    assert!(h.contains_focus(&handle));
    h.draw();
    h.finish();
}

#[gpui::test]
fn without_a_text_the_folder_holds_no_settings_file(cx: &mut TestAppContext) {
    let h = SettingsHarness::new(cx, None);
    assert_eq!(h.scratch().settings_bytes(), None);
    assert!(
        h.scratch()
            .folders()
            .local
            .read_dir()
            .unwrap()
            .next()
            .is_none()
    );
    h.finish();
}

#[gpui::test]
fn a_harness_without_folders_hands_the_service_the_folder_error(cx: &mut TestAppContext) {
    let error = FolderError::Unavailable {
        folder: KnownFolder::RoamingAppData,
        os_code: 2,
        message: "EXAMPLE".to_owned(),
    };
    let mut h = SettingsHarness::without_folders(cx, error.clone());
    // `hbs_workspace.md` 27.7 item 3: without folders nothing is read, ever.
    assert_eq!(h.snapshot().file, SettingsFile::NoFolder(error));
    assert!(h.scratch.is_none());
    h.finish();
}

#[gpui::test]
fn the_view_is_the_focused_root_of_its_window(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, None);
    let handle = h.view_focus();
    assert!(h.contains_focus(&handle));
    let view = h.view.clone();
    let root =
        h.cx.update(|window, _| window.root::<SettingsView>().flatten());
    assert_eq!(root, Some(view));
    h.fonts(24, 15);
    let style = h.style();
    assert_eq!(
        (
            style.metrics.rem_pixels(1.),
            style.metrics.content_font_size()
        ),
        (24., 15.)
    );
    h.finish();
}

#[gpui::test]
fn the_helpers_reach_the_view_and_the_service_and_a_free_key_propagates(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, None);
    let frame = h.frame();
    assert_eq!(frame, h.read(|view, cx| view.frame(cx)));
    let snapshot = h.update_settings(|settings, _| settings.snapshot());
    assert!(Arc::ptr_eq(&snapshot, &h.snapshot()));
    let handle = h.view_focus();
    h.focus(&handle);
    assert!(h.is_focused(&handle));
    // `f3` is bound by nobody in the settings window: it reaches the end and moves nothing.
    assert!(h.key("f3"));
    assert!(h.is_focused(&handle));
    h.keys("f3");
    assert!(h.is_focused(&handle));
    h.finish();
}

#[gpui::test]
fn the_recorder_keeps_the_events_of_one_entity_in_order(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, None);
    let view = h.view.clone();
    let events = h.record::<SettingsView, SettingsViewEvent>(&view);
    assert_eq!(events.take(), []);
    h.update(|_, _, cx| {
        cx.emit(SettingsViewEvent::OpenFileRequested);
        cx.emit(SettingsViewEvent::CloseRequested);
    });
    assert_eq!(
        events.take(),
        [
            SettingsViewEvent::OpenFileRequested,
            SettingsViewEvent::CloseRequested
        ]
    );
    assert_eq!(events.take(), []);
    h.finish();
}

#[test]
fn section_cuts_from_its_heading_to_the_next_heading_of_its_level() {
    let document = "# A\nintro\n## 1. one\nfirst\n### 1.1 sub\ninner\n## 2. two\nsecond\n";
    assert_eq!(
        section(document, "## 1. one"),
        "\nfirst\n### 1.1 sub\ninner"
    );
    assert_eq!(section(document, "### 1.1 sub"), "\ninner");
    assert_eq!(section(document, "## 2. two"), "\nsecond\n");
    // A heading is a whole line: a heading that only starts with it is another.
    assert_eq!(
        section("## 1. one more\nx\n## 1. one\ny\n", "## 1. one"),
        "\ny\n"
    );
}

#[test]
#[should_panic(expected = "no heading line")]
fn section_panics_for_a_missing_heading() {
    section("## 1. one\n", "## 2. two");
}

#[test]
fn spec_table_reads_the_first_table_under_a_heading_and_code_spans_its_cells() {
    let document = concat!(
        "### 3.2 설정\n",
        "- 키\n",
        "\n",
        "  | 키 | 동작 |\n",
        "  |---|---|\n",
        "  | 창 안 `ctrl-f` | 검색 |\n",
        "  | `escape`, `ctrl-w` | 창 \\| 닫기 |\n",
        "\n",
        "| 둘째 | 표 |\n",
        "|---|---|\n",
    );
    let table = spec_table(document, "### 3.2 설정").unwrap();
    assert_eq!(table.header, ["키", "동작"]);
    assert_eq!(table.rows.len(), 2);
    assert_eq!(table.rows[1][1], "창 | 닫기");
    assert_eq!(code_spans(&table.rows[0][0]), ["ctrl-f"]);
    assert_eq!(code_spans(&table.rows[1][0]), ["escape", "ctrl-w"]);
    assert_eq!(code_spans("`open"), Vec::<&str>::new());
    assert!(spec_table(document, "### 9.9 없음").is_err());
    assert!(spec_table("### a\n| x |\n| y |\n", "### a").is_err());
}
