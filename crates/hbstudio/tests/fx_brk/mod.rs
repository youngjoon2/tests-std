//! Package FX-BRK (FR-GAP-23, FR-UXB-30) through the assembly: the breakpoint list of the run
//! and debug panel over the example project. The list's own rules stand in `hbs_view_run`
//! (`tests/run/fx_brk.rs`); here is what only the assembled app shows: breakpoints of two test
//! files and a group file in one list, the list and the gutter showing and changing the same
//! state, the keys and the palette, the shell's question before removing all, and a debug run
//! whose engine receives a change made in the list (`debug.rs`).
use crate::{
    scenario as editor,
    support::{AppHarness, ScratchApp},
};
use gpui::{Entity, Focusable, TestAppContext};
use hbs_ui::debug_display::GutterMark;
use hbs_view_run::{BreakpointList, BreakpointListRow};
use hbs_workspace::NavTarget;
use hbstudio::{AppInputs, fixtures::part4 as hand};
use std::{path::Path, sync::Arc};

mod debug;
mod w3m;

const PAIR: &str = "tests/pair_a.hbt";
const GROUP: &str = "commands/power.hbt";

/// The assembly over `inputs` with the scratch project open, its main window drawn.
fn launch(cx: &mut TestAppContext, scratch: &ScratchApp, inputs: AppInputs) -> AppHarness {
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs)
        .unwrap_or_else(|error| panic!("starting assembly: {error:?}"));
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap_or_else(|error| panic!("opening scratch project: {error:?}"));
    h.settle();
    h
}

/// Chooses the example's DUT profile from the palette, as a person does.
fn choose_dut(h: &mut AppHarness, scratch: &ScratchApp) {
    let title = h.read(
        |a, cx| match a.models().settings().read(cx).snapshot().language() {
            hbs_workspace::Language::English => "Workspace: Choose DUT profile",
            hbs_workspace::Language::Korean => "작업공간: DUT 프로필 고르기",
        },
    );
    editor::run_title(h, title);
    h.main_window().draw();
    let shell = editor::shell(h);
    let picker = h.cx.read(|cx| {
        shell
            .read(cx)
            .finder()
            .unwrap_or_else(|| panic!("DUT picker did not open"))
    });
    crate::start::type_query(&mut h.main_window(), &picker, "ecu_a.dut.toml");
    editor::press(h, "enter");
    h.settle();
    let dut = h.read(|a, cx| a.models().context().read(cx).snapshot().dut.clone());
    assert_eq!(
        dut.as_deref(),
        Some(scratch.project_path(hand::DUT_PATH).as_path())
    );
}

fn list(h: &AppHarness) -> Entity<BreakpointList> {
    h.read(|a, cx| {
        a.run_panel()
            .unwrap_or_else(|| panic!("no run panel"))
            .read(cx)
            .breakpoints()
    })
}

fn rows(h: &AppHarness) -> Arc<[BreakpointListRow]> {
    let list = list(h);
    h.cx.read(|cx| list.read(cx).rows())
}

fn places(h: &AppHarness) -> Vec<String> {
    rows(h).iter().map(|r| r.place.to_string()).collect()
}

/// Sets or clears the breakpoint of the 1-based `line` of the project file `path` with F9 in its
/// editor, its tab active.
fn f9(h: &mut AppHarness, scratch: &ScratchApp, path: &str, line: usize) {
    let doc = editor::open(h, scratch, path, NavTarget::Start);
    let text = editor::text(h, doc);
    editor::focus_view(h, doc);
    editor::caret_at(h, doc, editor::line_start(&text, line));
    editor::press(h, "f9");
    h.settle();
}

/// The gutter's breakpoint mark on the 0-based `row` of `doc`, with its tab shown and drawn.
fn gutter(h: &mut AppHarness, scratch: &ScratchApp, path: &str, row: usize) -> Option<GutterMark> {
    let doc = editor::open(h, scratch, path, NavTarget::Start);
    h.main_window().draw();
    editor::frame(h, doc)
        .editor()
        .rows
        .iter()
        .find(|r| r.row == row)
        .unwrap_or_else(|| panic!("{path} row {row} is not drawn"))
        .debug_marks[0]
}

/// The path of the document of a row, relative to the project as the list names it.
fn path_of(h: &AppHarness, scratch: &ScratchApp, row: &BreakpointListRow) -> String {
    let path = h.read(|a, cx| {
        a.models()
            .documents()
            .read(cx)
            .snapshot(
                row.document()
                    .unwrap_or_else(|| panic!("no document of {row:?}")),
            )
            .map(|d| d.path.clone())
            .unwrap_or_else(|| panic!("no document of {row:?}"))
    });
    relative(scratch.project_root(), &path)
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or_else(|_| panic!("{path:?} is outside the project"))
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// Acceptance 1 (FR-GAP-23, FR-UXB-30). Breakpoints set with F9 in two test files and a group
/// file are all in the list, each with the gutter's mark and state; the list's `backspace` and
/// the gutter's F9 change the one set both show; `enter` shows the line in the source with the
/// focus there; removing all goes through the shell's question, and `escape` removes nothing.
/// Every step is reached from the palette too. Catches a list of the active file only, a list
/// whose state is not the gutter's, a key that changes the list and not the documents (or the
/// reverse), and a remove-all without its question.
#[gpui::test]
fn the_list_and_the_gutter_show_and_change_the_same_breakpoints(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-brk-list");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let mut h = launch(cx, &scratch, inputs);
    choose_dut(&mut h, &scratch);
    let boot = editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start);
    let pair = editor::open(&mut h, &scratch, PAIR, NavTarget::Start);
    let group = editor::open(&mut h, &scratch, GROUP, NavTarget::Start);
    h.settle();
    for (path, line) in [
        (hand::TEST_PATH, 9),
        (hand::TEST_PATH, 14),
        (hand::TEST_PATH, 21),
        (PAIR, 5),
        (GROUP, 7),
    ] {
        f9(&mut h, &scratch, path, line);
    }
    h.main_window().draw();
    assert_eq!(
        places(&h),
        [
            "tests/boot.hbt · 9줄",
            "tests/boot.hbt · 14줄",
            "tests/boot.hbt · 21줄",
            "tests/pair_a.hbt · 5줄",
            "commands/power.hbt · 7줄",
        ]
    );
    let shown = rows(&h);
    assert_eq!(shown[0].text.as_ref(), "probe.connect");
    assert_eq!(shown[1].text.as_ref(), "ign.open");
    assert_eq!(
        shown[1].state.as_ref().map(|(t, _)| t.as_ref()),
        Some("정리 줄에서는 멈출 수 없음")
    );
    assert_eq!(shown[0].mark, GutterMark::Breakpoint);
    assert_eq!(shown[2].mark, GutterMark::Relocated);
    // The gutter shows the same mark on every row's line.
    for row in shown.iter() {
        let path = path_of(&h, &scratch, row);
        let line = row.row.unwrap_or_else(|| panic!("{row:?} has no line"));
        assert_eq!(
            gutter(&mut h, &scratch, &path, line),
            Some(row.mark),
            "{}",
            row.place
        );
    }
    // The palette brings the list forward with the focus in it.
    editor::run_title(&mut h, "중단점: 목록 보기");
    h.settle();
    h.main_window().draw();
    let list = list(&h);
    let focused = h
        .main_window()
        .update(|window, cx| list.read(cx).focus_handle(cx).is_focused(window));
    assert!(focused, "the list does not have the focus");
    // `backspace` on boot.hbt line 14: the document and its gutter lose it.
    editor::press(&mut h, "down");
    editor::press(&mut h, "down");
    editor::press(&mut h, "backspace");
    h.settle();
    assert_eq!(
        places(&h),
        [
            "tests/boot.hbt · 9줄",
            "tests/boot.hbt · 21줄",
            "tests/pair_a.hbt · 5줄",
            "commands/power.hbt · 7줄",
        ]
    );
    assert_eq!(gutter(&mut h, &scratch, hand::TEST_PATH, 13), None);
    // F9 in the gutter's editor adds a row.
    f9(&mut h, &scratch, PAIR, 13);
    h.main_window().draw();
    assert_eq!(places(&h)[3], "tests/pair_a.hbt · 13줄");
    assert_eq!(rows(&h)[3].mark, GutterMark::Breakpoint);
    // `enter` on that row: its file in the source, the caret on its line, the focus there.
    editor::run_title(&mut h, "중단점: 목록 보기");
    h.settle();
    editor::press(&mut h, "end");
    editor::press(&mut h, "up");
    editor::press(&mut h, "enter");
    h.settle();
    h.main_window().draw();
    let active = h.cx.read(|cx| editor::shell(&h).read(cx).active_tab());
    assert_eq!(active, h.read(|a, _| a.tab_of(pair)));
    let text = editor::text(&h, pair);
    assert_eq!(editor::line_of(&text, editor::caret(&h, pair)), 13);
    let view = editor::view(&h, pair);
    let in_editor = h
        .main_window()
        .update(|window, cx| view.focus_handle(cx).contains_focused(window, cx));
    assert!(in_editor, "the focus did not go to the source");
    // The palette's go-to does the same for the selected row.
    editor::run_title(&mut h, "중단점: 목록 보기");
    h.settle();
    editor::press(&mut h, "home");
    editor::run_title(&mut h, "중단점: 고른 중단점의 줄로 가기");
    h.settle();
    let active = h.cx.read(|cx| editor::shell(&h).read(cx).active_tab());
    assert_eq!(active, h.read(|a, _| a.tab_of(boot)));
    assert_eq!(
        editor::line_of(&editor::text(&h, boot), editor::caret(&h, boot)),
        9
    );
    // The palette's remove: the selected row (boot.hbt line 9).
    editor::run_title(&mut h, "중단점: 고른 중단점 지우기");
    h.settle();
    assert_eq!(places(&h)[0], "tests/boot.hbt · 21줄");
    assert_eq!(gutter(&mut h, &scratch, hand::TEST_PATH, 8), None);
    // Remove all asks in the shell; `escape` removes nothing.
    let shell = editor::shell(&h);
    editor::run_title(&mut h, "중단점: 모두 지우기");
    h.settle();
    h.main_window().draw();
    let spec = h.cx.read(|cx| {
        shell
            .read(cx)
            .confirmation()
            .unwrap_or_else(|| panic!("no question before removing all"))
            .read(cx)
            .spec()
            .clone()
    });
    assert_eq!(spec.message(), "중단점 4개를 모두 지울까요?");
    assert_eq!((spec.initial(), spec.cancel()), (0, 0));
    editor::press(&mut h, "escape");
    h.settle();
    assert_eq!(rows(&h).len(), 4);
    // Answered "모두 지우기": no breakpoint is left in any document or gutter.
    editor::run_title(&mut h, "중단점: 모두 지우기");
    h.settle();
    h.main_window().draw();
    editor::press(&mut h, "right");
    editor::press(&mut h, "enter");
    h.settle();
    assert!(rows(&h).is_empty());
    for doc in [boot, pair, group] {
        assert!(h.read(|a, cx| {
            a.models()
                .documents()
                .read(cx)
                .breakpoints(doc)
                .is_some_and(|set| set.entries().is_empty())
        }));
    }
    assert_eq!(gutter(&mut h, &scratch, PAIR, 12), None);
    assert_eq!(gutter(&mut h, &scratch, GROUP, 6), None);
    // Nothing to remove: the palette's remove-all is off with the list's reason (FX-UI3, `ux.md`
    // 2.1.2; before it ran and said why in a notice).
    assert_eq!(
        crate::fx_ui3::palette::reason(&mut h, "중단점: 모두 지우기").as_deref(),
        Some("쓸 수 없음(중단점 없음)")
    );
    drop(h);
    scratch.finish();
}
