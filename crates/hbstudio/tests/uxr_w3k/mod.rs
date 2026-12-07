//! Package UXR-W3K through the assembly (contract change UXR-C4, ADR 0072 group K, `ux.md` 7.2
//! 「기록 걷기」, ACC-7.45): the open record walk keeps the debug keys wherever the focus goes, the
//! results' row and the source's line follow each step, a verdict row opens it, and it never
//! stands open with a plan replay. And the addendum of the brief (UXR-FIN2's request 3): the
//! explorer's rows and the run markers draw and say their reasons while the run panel and the
//! workspace are in their own update. No device is opened and no engine run starts: the record
//! is a hand record, the run in progress a hand snapshot.
use crate::{
    scenario as editor,
    support::{AppHarness, ScratchApp, WindowDriver},
};
use gpui::{AppContext as _, Entity, TestAppContext};
use hbs_view_explorer::{ExplorerRowKind, ExplorerView};
use hbs_view_results::ResultsView;
use hbs_view_run::{ReplayFrame, RunPanel};
use hbs_workspace::{DocumentId, NavTarget};
use hbstudio::fixtures::part4 as hand;
use std::path::{Path, PathBuf};

/// The test file as the run read it: the bytes of the record's input copy. Its tests are the
/// titles of the hand record `MIXED_RECORD` at its lines (tests at 3, 6, 9, 12, 15, 18, their
/// lines one below).
const RECORDED: &str = "uses supply main\n\ntest Passes\n  main.on\n\ntest Fails\n  main.off\n\ntest Undecided\n  main.set voltage=1V limit=1A\n\ntest Errs\n  main.set voltage=2V limit=1A\n\ntest Stopped\n  main.set voltage=3V limit=1A\n\ntest Unrun\n  main.set voltage=4V limit=1A\n";
/// The SHA-256 of [`RECORDED`], computed by hand (outside the code under test).
const RECORDED_HEX: &str = "fc403262aeb8b353b63bda0e450f2dc7657ce331f329f601e36ca1f8b0cae1dc";
/// The test file on the disk now: line 9 was rewritten (the record's line 9 is `사라짐`) and a
/// line was added after line 10 (the record's lines from 11 on are `옮겨짐`, one line down);
/// lines 1 to 8 and 10 are `같음`.
const NOW: &str = "uses supply main\n\ntest Passes\n  main.on\n\ntest Fails\n  main.off\n\ntest Undecided later\n  main.set voltage=1V limit=1A\n# changed since the run\n\ntest Errs\n  main.set voltage=2V limit=1A\n\ntest Stopped\n  main.set voltage=3V limit=1A\n\ntest Unrun\n  main.set voltage=4V limit=1A\n";
const FOLDER: &str = "20260101T000000Z-00000001";

/// The scratch project with [`NOW`] and the hand record of [`RECORDED`], the assembly over it in
/// a Korean window, and the record's folder.
fn launch(cx: &mut TestAppContext, name: &str) -> (ScratchApp, AppHarness, PathBuf) {
    let scratch = ScratchApp::new(name);
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    scratch.write(&scratch.project_path(hand::TEST_PATH), NOW.as_bytes());
    let runs = scratch.project_root().join(".hbstudio").join("runs");
    let folder = runs.join(FOLDER);
    let record = hbs_runs::fixtures::MIXED_RECORD.replace(
        hbs_runs::fixtures::MIXED_FILE_DIGEST,
        &format!("sha256:{RECORDED_HEX}"),
    );
    scratch.write(&folder.join("run.jsonl"), record.as_bytes());
    scratch.write(&runs.join("inputs").join(RECORDED_HEX), RECORDED.as_bytes());
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs)
        .unwrap_or_else(|error| panic!("starting assembly: {error:?}"));
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap_or_else(|error| panic!("opening scratch project: {error:?}"));
    h.settle();
    (scratch, h, folder)
}

fn results(h: &AppHarness) -> Entity<ResultsView> {
    h.read(|a, _| {
        a.results_view()
            .unwrap_or_else(|| panic!("no results view"))
    })
}

fn panel(h: &AppHarness) -> Entity<RunPanel> {
    h.read(|a, _| a.run_panel().unwrap_or_else(|| panic!("no run panel")))
}

fn replay(h: &AppHarness) -> Option<ReplayFrame> {
    let panel = panel(h);
    h.cx.read(|cx| panel.read(cx).replay())
}

/// One key, and everything it set off.
fn press(h: &mut AppHarness, key: &str) {
    editor::press(h, key);
    h.settle();
    h.main_window().draw();
    h.settle();
}

/// Shows the record of [`FOLDER`] in the results and the results panel, with the focus there
/// when `focus`.
fn show_results(h: &mut AppHarness, folder: &Path, focus: bool) {
    let view = results(h);
    h.cx.update(|cx| view.update(cx, |v, cx| v.reveal(folder.into(), None, cx)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    h.settle();
    let shell = editor::shell(h);
    let mut main = h.main_window();
    main.update(|w, cx| {
        shell.update(cx, |s, cx| {
            s.activate_panel(hbstudio::PANEL_RESULTS, focus, w, cx)
        })
    })
    .unwrap_or_else(|e| panic!("showing the results panel: {e:?}"));
    main.draw();
    drop(main);
    h.settle();
}

/// Where the walk stands: the record's line, and whether the walk is open.
fn walk(h: &AppHarness) -> (Option<u32>, bool) {
    let view = results(h);
    h.cx.read(|cx| {
        let view = view.read(cx);
        let frame = view.frame();
        (
            frame.position.and_then(|p| p.step.map(|s| s.line)),
            view.walk_open(),
        )
    })
}

/// The walk's position line.
fn position_words(h: &AppHarness) -> String {
    let view = results(h);
    h.cx.read(|cx| view.read(cx).frame().position_words.map(|w| w.to_string()))
        .unwrap_or_default()
}

/// The label of the results' selected record row, drawn.
fn selected_row(h: &mut AppHarness) -> Option<String> {
    h.main_window().draw();
    let view = results(h);
    h.cx.read(|cx| {
        view.read(cx)
            .frame()
            .visible_rows
            .iter()
            .find(|row| row.selected)
            .and_then(|row| row.label.as_ref().map(|l| l.to_string()))
    })
}

/// The open document of the test file; `None` while it is not open.
fn document(h: &AppHarness, scratch: &ScratchApp) -> Option<DocumentId> {
    let canonical = |path: &Path| std::fs::canonicalize(path).ok();
    let wanted = canonical(&scratch.project_path(hand::TEST_PATH));
    h.read(|a, cx| {
        let documents = a.models().documents().read(cx);
        documents.ids().into_iter().find(|id| {
            documents
                .snapshot(*id)
                .is_some_and(|s| canonical(&s.path) == wanted)
        })
    })
}

/// What the source of `doc` holds of the walk's place: its line's number and its words (the
/// status bar's document group says them).
fn source_mark(h: &AppHarness, doc: DocumentId) -> (Option<usize>, Option<String>) {
    let view = editor::view(h, doc);
    let (line, words) = h.cx.read(|cx| view.read(cx).plan_position());
    let text = editor::text(h, doc);
    (
        line.map(|id| editor::line_number(&text, id)),
        words.map(|w| w.to_string()),
    )
}

/// The title of the active tab.
fn active_title(h: &AppHarness) -> Option<String> {
    let shell = editor::shell(h);
    h.cx.read(|cx| {
        let shell = shell.read(cx);
        let active = shell.active_tab()?;
        shell
            .tabs()
            .iter()
            .find(|tab| tab.id == active)
            .map(|tab| tab.title.to_string())
    })
}

/// The focused handle of the main window.
fn focused(h: &mut AppHarness) -> Option<gpui::FocusHandle> {
    h.main_window().update(|window, cx| window.focused(cx))
}

/// Whether the source of `doc` has the focus.
fn editor_focused(h: &mut AppHarness, doc: DocumentId) -> bool {
    let view = editor::view(h, doc);
    let handle =
        h.cx.read(|cx| gpui::Focusable::focus_handle(view.read(cx), cx));
    h.main_window().is_focused(&handle)
}

/// The newest notice of the log.
fn newest(h: &AppHarness) -> String {
    h.read(|a, _| {
        a.notices()
            .notices()
            .map(|(notice, _)| notice.text.to_string())
            .last()
    })
    .unwrap_or_else(|| panic!("no notice was given"))
}

/// Chooses the example's DUT profile from the palette, as a person does.
fn choose_dut(h: &mut AppHarness) {
    editor::run_title(h, "작업공간: DUT 프로필 고르기");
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
}

/// ACC-7.45 (`ux.md` 7.2 「기록 걷기」): F11 in the results opens the walk; with the focus moved
/// to the editor F10 walks the record a step and opens no replay; each step selects the record's
/// row and shows its line in the source (the file the walk opened, the tab active) with the
/// mark and `기록 · {n}줄`, the focus where it was; a `사라짐` line moves nothing and the
/// position line says it, a moved line says `옮겨짐`; `Shift+F5` closes the walk and F10 then
/// says `쓸 수 없음(현재 디버그 위치에서 할 수 없는 동작)`; `결과: 여기서 기록 걷기` opens it at the
/// selected verdict row's line; `디버그: 계획 재생` closes it and F11 in the results opens it and
/// ends the replay; a run in progress takes the keys and closes it. Catches keys that follow the
/// focus (U7: F10 in the editor walking something else), a source or a row that does not follow,
/// a focus taken by a step, a gone line shown at a neighbour, a moved line said as the same, a
/// walk that stays open after `Shift+F5`, a replay and a walk open together, and a walk that
/// keeps the keys from a run.
#[gpui::test]
fn the_open_walk_keeps_the_keys_and_the_row_and_the_source_follow(cx: &mut TestAppContext) {
    let (scratch, mut h, folder) = launch(cx, "uxr-w3k-walk");
    show_results(&mut h, &folder, true);
    assert_eq!(walk(&h), (Some(3), false), "a shown record walks nothing");
    assert!(
        document(&h, &scratch).is_none(),
        "the test file is not open"
    );

    // F11 in the results opens the walk at the verdict line 4 of `Passes`: the file opens, its
    // tab is active and shows the line; the focus stays in the results.
    let in_results = focused(&mut h);
    assert!(in_results.is_some());
    press(&mut h, "f11");
    assert_eq!(walk(&h), (Some(4), true));
    let doc = document(&h, &scratch).unwrap_or_else(|| panic!("the walk opened the file"));
    assert_eq!(active_title(&h).as_deref(), Some("boot.hbt"));
    assert_eq!(source_mark(&h, doc), (Some(4), Some("기록 · 4줄".into())));
    assert_eq!(focused(&mut h), in_results, "the step moved the focus");
    let at_pass = selected_row(&mut h);
    assert!(at_pass.is_some(), "no row selected at line 4");

    // The focus goes to the editor: F10 walks the record, no replay opens.
    editor::focus_view(&mut h, doc);
    press(&mut h, "f10");
    assert_eq!(
        walk(&h),
        (Some(6), true),
        "F10 in the editor walked the record"
    );
    assert_eq!(replay(&h), None);
    assert_eq!(source_mark(&h, doc), (Some(6), Some("기록 · 6줄".into())));
    assert!(editor_focused(&mut h, doc), "the step moved the focus");
    let at_fails = selected_row(&mut h);
    assert!(at_fails.is_some() && at_fails != at_pass, "{at_fails:?}");
    press(&mut h, "f11");
    assert_eq!(walk(&h), (Some(7), true));
    assert_eq!(source_mark(&h, doc), (Some(7), Some("기록 · 7줄".into())));
    let at_failed_line = selected_row(&mut h);
    assert!(at_failed_line.is_some() && at_failed_line != at_fails);

    // Shift+F5 closes the walk; then F10 has nothing to walk.
    press(&mut h, "shift-f5");
    assert_eq!(walk(&h), (Some(7), false));
    assert_eq!(source_mark(&h, doc), (None, None));
    press(&mut h, "f10");
    assert_eq!(walk(&h), (Some(7), false));
    assert_eq!(replay(&h), None);
    assert_eq!(
        newest(&h),
        "디버그: Step Over: 쓸 수 없음(현재 디버그 위치에서 할 수 없는 동작)"
    );

    // `여기서 기록 걷기` at the selected verdict row (the failed line 7) opens it there.
    assert_eq!(selected_row(&mut h), at_failed_line);
    editor::run_title(&mut h, "결과: 여기서 기록 걷기");
    h.settle();
    assert_eq!(walk(&h), (Some(7), true));
    assert_eq!(selected_row(&mut h), at_failed_line);
    assert_eq!(source_mark(&h, doc), (Some(7), Some("기록 · 7줄".into())));

    // Line 9 is gone: the source does not move and keeps no mark; the position line says it.
    editor::focus_view(&mut h, doc);
    let caret = editor::caret(&h, doc);
    press(&mut h, "f11");
    assert_eq!(walk(&h), (Some(9), true));
    assert_eq!(source_mark(&h, doc), (None, None));
    assert_eq!(editor::caret(&h, doc), caret, "a gone line moved the caret");
    let words = position_words(&h);
    assert!(words.ends_with(" · 사라짐"), "{words}");
    assert!(editor_focused(&mut h, doc));
    press(&mut h, "f11");
    assert_eq!(walk(&h), (Some(10), true));
    assert_eq!(source_mark(&h, doc), (Some(10), Some("기록 · 10줄".into())));
    // The record's line 12 is the document's line 13 now.
    press(&mut h, "f11");
    assert_eq!(walk(&h), (Some(12), true));
    assert_eq!(
        source_mark(&h, doc),
        (Some(13), Some("기록 · 13줄 · 옮겨짐".into()))
    );
    let words = position_words(&h);
    assert!(words.ends_with(" · 옮겨짐"), "{words}");

    // The plan replay closes the walk; F11 in the results opens the walk and ends the replay.
    choose_dut(&mut h);
    editor::focus_view(&mut h, doc);
    crate::fx_replay::open_replay(&mut h);
    assert!(replay(&h).is_some(), "the replay opened");
    assert!(!walk(&h).1, "the replay closed the walk");
    let (_, words) = source_mark(&h, doc);
    assert!(
        words.as_deref().is_some_and(|w| w.starts_with("계획 · ")),
        "{words:?}"
    );
    show_results(&mut h, &folder, true);
    press(&mut h, "f11");
    assert!(walk(&h).1, "F11 in the results opened the walk");
    assert_eq!(replay(&h), None, "the walk ended the replay");

    // A run in progress: the walk closes and the keys walk the run, not the record.
    let at = walk(&h).0;
    let runs = h.read(|a, _| {
        a.models()
            .runs()
            .cloned()
            .unwrap_or_else(|| panic!("no runs"))
    });
    runs.update(&mut h.cx, |r, cx| {
        hbs_runs::fixtures::publish(r, hbs_runs::fixtures::running(), cx)
    });
    h.settle();
    assert_eq!(walk(&h), (at, false), "the run's start closed the walk");
    editor::focus_view(&mut h, doc);
    press(&mut h, "f10");
    assert_eq!(walk(&h), (at, false), "F10 walked the record during a run");
    drop(h);
    scratch.finish();
}

/// A window of its own that holds one view, drawn apart from the main window.
struct Holder(gpui::AnyView);

impl gpui::Render for Holder {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        self.0.clone()
    }
}

fn explorer(h: &AppHarness) -> Entity<ExplorerView> {
    h.read(|a, _| a.explorer().unwrap_or_else(|| panic!("no explorer")))
}

/// The labels of the context menu of the test row `title`, with the reason of each item off.
fn row_menu(h: &mut AppHarness, title: &str) -> Vec<(String, Option<String>)> {
    let explorer = explorer(h);
    h.cx.update(|cx| explorer.update(cx, |e, cx| e.expand_entry(Path::new("tests/boot.hbt"), cx)));
    h.settle();
    h.main_window().draw();
    h.cx.read(|cx| {
        let view = explorer.read(cx);
        let rows = view.frame(cx).rows;
        let index = rows
            .iter()
            .position(|row| row.kind == ExplorerRowKind::Test && row.label.as_ref() == title)
            .unwrap_or_else(|| panic!("no test row {title}: {rows:?}"));
        let id = view
            .row_id(index)
            .unwrap_or_else(|| panic!("no id of row {index}"));
        view.menu_labels(&id)
            .into_iter()
            .map(|(label, off)| (label.to_string(), off.map(|o| o.to_string())))
            .collect()
    })
}

/// The brief's addendum (UXR-FIN2's request 3): the explorer's rows and a run marker's tooltip
/// are asked while the run panel and the workspace's choices are in their own update, as a
/// window opened inside an update draws its first frame at once (gpui's `open_window`): the
/// order is the same every run. They say the assembly's judgment, a value given when what it
/// reads changed, and follow a change (a DUT profile chosen) without asking anyone while they
/// draw. Catches a judgment asked while drawing (the panic `cannot read ... while it is already
/// being updated`) and a judgment given once and never again.
#[gpui::test]
fn the_explorer_and_the_markers_draw_while_the_run_panel_is_in_its_update(cx: &mut TestAppContext) {
    let (scratch, mut h, _) = launch(cx, "uxr-w3k-reentry");
    h.main_window().draw();
    let panel = panel(&h);
    let context = h.read(|a, _| a.models().context().clone());
    let explorer = explorer(&h);
    let shown: gpui::AnyView = explorer.clone().into();
    let handle = h.cx.update(|cx| {
        panel.update(cx, |_, cx| {
            context.update(cx, |_, cx| {
                cx.open_window(gpui::WindowOptions::default(), move |_, cx| {
                    cx.new(|_| Holder(shown))
                })
            })
        })
    });
    let handle = handle.unwrap_or_else(|error| panic!("the explorer's window: {error}"));
    let mut drawn = WindowDriver::new(handle.into(), &h.cx);
    drawn.draw();
    drop(drawn);
    let no_profile = Some("쓸 수 없음(DUT 프로필을 고르지 않음)".to_owned());
    assert!(
        row_menu(&mut h, "Passes").contains(&("실행".to_owned(), no_profile)),
        "{:?}",
        row_menu(&mut h, "Passes")
    );

    // A run marker's tooltip, asked while the run panel and the choices are updated.
    let doc = editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start);
    editor::focus_view(&mut h, doc);
    h.settle();
    let view = editor::view(&h, doc);
    let tooltip = |h: &mut AppHarness| {
        h.cx.update(|cx| {
            panel.update(cx, |_, cx| {
                context.update(cx, |_, cx| view.read(cx).marker_tooltip(2, cx))
            })
        })
        .map(|words| words.to_string())
    };
    assert_eq!(
        tooltip(&mut h).as_deref(),
        Some("실행 · 쓸 수 없음(DUT 프로필을 고르지 않음)")
    );

    // A DUT profile chosen: both say the next judgment, given outside any drawing.
    choose_dut(&mut h);
    let after = tooltip(&mut h);
    assert_ne!(
        after.as_deref(),
        Some("실행 · 쓸 수 없음(DUT 프로필을 고르지 않음)"),
        "the markers' judgment was given once"
    );
    let row = row_menu(&mut h, "Passes");
    let run = row
        .iter()
        .find(|(label, _)| label == "실행")
        .unwrap_or_else(|| panic!("no item 실행: {row:?}"));
    assert_ne!(
        run.1.as_deref(),
        Some("쓸 수 없음(DUT 프로필을 고르지 않음)"),
        "the rows' judgment was given once"
    );
    // The explorer drawn again inside both updates: nothing reads them while it draws.
    let mut drawn = WindowDriver::new(handle.into(), &h.cx);
    drawn.update(|window, cx| {
        panel.update(cx, |_, cx| {
            context.update(cx, |_, cx| window.draw(cx).clear(cx))
        })
    });
    drawn.update(|window, _| window.remove_window());
    drop(drawn);
    drop(h);
    scratch.finish();
}

/// Package UXR-W3M, the addendum of its brief (UXR-W3K's report, the judgment of UXR-W3K 2): the
/// open walk steps to a line of another document while the focus is in the editor of the
/// document that was in front. That document goes behind; the focus is in the editor of the one
/// that came forward, not in the hidden one, so a typed letter changes the document that is seen
/// and never the hidden one. Catches a step that gives the focus back to a hidden editor.
#[gpui::test]
fn a_walk_step_to_another_document_leaves_no_focus_in_a_hidden_editor(cx: &mut TestAppContext) {
    let (scratch, mut h, folder) = launch(cx, "uxr-w3m-walk-focus");
    let other_text = "# 다른 문서\n";
    scratch.write(
        &scratch.project_path("tests/other.hbt"),
        other_text.as_bytes(),
    );
    show_results(&mut h, &folder, true);
    press(&mut h, "f11");
    assert_eq!(walk(&h), (Some(4), true));
    let doc = document(&h, &scratch).unwrap_or_else(|| panic!("the walk opened the file"));
    // The other document in front, the focus in its editor; the walk is still open.
    let other = editor::open(&mut h, &scratch, "tests/other.hbt", NavTarget::Start);
    editor::focus_view(&mut h, other);
    assert_eq!(active_title(&h).as_deref(), Some("other.hbt"));
    assert!(editor_focused(&mut h, other));
    // F10 walks the record to line 6 of boot.hbt: its tab comes forward with the focus.
    press(&mut h, "f10");
    assert_eq!(walk(&h), (Some(6), true));
    assert_eq!(active_title(&h).as_deref(), Some("boot.hbt"));
    assert!(
        !editor_focused(&mut h, other),
        "a hidden editor holds the focus"
    );
    assert!(
        editor_focused(&mut h, doc),
        "the focus is not in the shown editor"
    );
    // A letter typed now goes to the document that is seen.
    editor::type_scalars(&mut h, "x");
    h.settle();
    assert_eq!(editor::text(&h, other).as_str(), other_text);
    assert!(editor::snapshot(&h, doc).dirty);
    drop(h);
    scratch.finish();
}
