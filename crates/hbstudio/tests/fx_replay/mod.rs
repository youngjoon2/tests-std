//! Package FX-REPLAY (FR-GAP-4, FR-UXB-2, FR-ALL-09) through the assembly: `디버그: 계획 재생`
//! opens a replay of the test file's current plan (contract change UXR-C2: the debug keys open
//! none, package UXR-RUN), and the debug keys walk it by the replay table of `hbs_debug.md` 5.4. No engine and no device run here, except in
//! `run.rs`, where a simulation run takes the debug keys from a replay.
//!
//! The example project's `tests/boot.hbt` is replayed. Its plan, in the order the engine runs it
//! (`hbs_debug.md` 4.2): the file setup (the `call power_up` of line 8, which expands lines 6 to
//! 8 of `commands/power.hbt`, then lines 9 and 10), the first test's `step` of line 21 (lines
//! 22 and 23, whose window of lines 24 to 26 is part of line 23), the second test (lines 30 and
//! 31) and the file teardown (lines 13 to 15).
use crate::{
    scenario as editor,
    support::{AppHarness, ScratchApp},
};
use gpui::{Entity, TestAppContext};
use hbs_runs::debug::DebugCommand;
use hbs_ui::debug_display::GutterMark;
use hbs_view_run::{ReplayFrame, RunPanel};
use hbs_workspace::{DocumentId, NavTarget};
use hbstudio::{AppInputs, fixtures::part4 as hand};

mod run;

const GROUP: &str = "commands/power.hbt";

/// The assembly over `inputs` with the scratch project open.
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

/// The open document of the project file `path`, however its path is written (a file the
/// replay opened has the canonical path of the run inputs).
fn document_of(h: &AppHarness, scratch: &ScratchApp, path: &str) -> DocumentId {
    let canonical = |path: &std::path::Path| {
        std::fs::canonicalize(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    };
    let wanted = canonical(&scratch.project_path(path));
    let found = h.read(|a, cx| {
        let documents = a.models().documents().read(cx);
        documents.ids().into_iter().find(|id| {
            documents
                .snapshot(*id)
                .is_some_and(|s| canonical(&s.path) == wanted)
        })
    });
    found.unwrap_or_else(|| panic!("{path} is not open"))
}

/// `디버그: 계획 재생` from the palette, in the window's language (contract change UXR-C2: the
/// replay's own entry), and everything it set off.
pub(crate) fn open_replay(h: &mut AppHarness) {
    let title = h.read(
        |a, cx| match a.models().settings().read(cx).snapshot().language() {
            hbs_workspace::Language::English => "Debug: Plan replay",
            hbs_workspace::Language::Korean => "디버그: 계획 재생",
        },
    );
    editor::run_title(h, title);
    h.settle();
}

/// One key, and everything it set off.
fn press(h: &mut AppHarness, key: &str) {
    editor::press(h, key);
    h.settle();
}

fn panel(h: &AppHarness) -> Entity<RunPanel> {
    h.read(|a, _| a.run_panel().unwrap_or_else(|| panic!("no run panel")))
}

/// The plan replay as the run panel shows it.
fn replay(h: &AppHarness) -> Option<ReplayFrame> {
    let panel = panel(h);
    h.cx.read(|cx| panel.read(cx).replay())
}

/// The run panel, brought forward without the focus and drawn, shows the replay's clock row
/// `words` (`<key> · <clock>`), whose key is the plan's position word in `language`
/// (`hbs_plan::words::POSITION`, through `hbs_workspace::plan_words`). BB3-FIX-REST after BB3-UI
/// F6: the panel's key is made where the plan's words are made, not written apart.
fn plan_row_drawn(h: &mut AppHarness, language: hbs_ui::UiLanguage, words: &str) {
    let key = hbs_workspace::plan_words::POSITION.label_with(language.labels());
    assert!(
        words.starts_with(&format!("{key} · ")),
        "{words} after {key}"
    );
    let shell = editor::shell(h);
    let mut main = h.main_window();
    main.update(|window, cx| {
        shell.update(cx, |shell, cx| {
            shell.activate_panel(hbstudio::PANEL_RUN, false, window, cx)
        })
    })
    .unwrap_or_else(|error| panic!("showing the run panel: {error:?}"));
    main.draw();
    let selector: &'static str = Box::leak(format!("run-plan-row:{words}").into_boxed_str());
    assert!(main.cx.debug_bounds(selector).is_some(), "{selector}");
}

/// Where the replay stands: the file name and the line, as the panel's frame holds them.
fn place(h: &AppHarness) -> Option<(String, u32)> {
    let frame = replay(h)?;
    let step = frame.step?;
    let name = frame
        .file?
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())?;
    Some((name, step.line))
}

/// The 0-based rows of the project file `path` whose gutter shows the position mark, its tab
/// shown and drawn.
fn marked_rows(h: &mut AppHarness, scratch: &ScratchApp, path: &str) -> Vec<usize> {
    let doc = document_of(h, scratch, path);
    let opened = editor::snapshot(h, doc).path.clone();
    h.update(|a, cx| a.open_document(&opened, NavTarget::Start, cx));
    h.settle();
    h.main_window().draw();
    editor::frame(h, doc)
        .editor()
        .rows
        .iter()
        .filter(|r| r.debug_marks[1] == Some(GutterMark::Position))
        .map(|r| r.row)
        .collect()
}

/// What the source view of `doc` holds of the replay: its line's 1-based number and its words.
fn source_mark(h: &AppHarness, doc: DocumentId) -> (Option<usize>, Option<String>) {
    let view = editor::view(h, doc);
    let (line, words) = h.cx.read(|cx| view.read(cx).plan_position());
    let text = editor::text(h, doc);
    (
        line.map(|id| editor::line_number(&text, id)),
        words.map(|w| w.to_string()),
    )
}

/// What the step cards and the diagram of `doc` show of the replay, and the line each
/// highlights.
fn derived_marks(h: &AppHarness, doc: DocumentId) -> [(Option<String>, Option<usize>); 2] {
    let tab = h
        .read(|a, _| a.tab_of(doc))
        .unwrap_or_else(|| panic!("no tab of {doc:?}"));
    let steps = h
        .read(|a, _| a.steps_view(&tab))
        .unwrap_or_else(|| panic!("no step cards"));
    let diagram = h
        .read(|a, _| a.diagram_view(&tab))
        .unwrap_or_else(|| panic!("no diagram"));
    let text = editor::text(h, doc);
    let number = |id| editor::line_number(&text, id);
    h.cx.read(|cx| {
        let steps = steps.read(cx).frame(cx);
        let diagram = diagram.read(cx).frame(cx);
        [
            (
                steps.position.map(|w| w.to_string()),
                steps.highlighted.map(number),
            ),
            (
                diagram.position.map(|w| w.to_string()),
                diagram.highlighted.map(number),
            ),
        ]
    })
}

/// Sets the breakpoint of the 1-based `line` of the project file `path` with F9 in its editor.
fn f9(h: &mut AppHarness, scratch: &ScratchApp, path: &str, line: usize) {
    let doc = editor::open(h, scratch, path, NavTarget::Start);
    let text = editor::text(h, doc);
    editor::focus_view(h, doc);
    editor::caret_at(h, doc, editor::line_start(&text, line));
    press(h, "f9");
}

/// The rows of the replay table (`hbs_debug.md` 5.4) a walk passes, written out by hand: the row
/// the replay stands in, the operation, and the cell's arrival.
#[derive(Clone, Copy, Debug)]
struct Cell {
    row: &'static str,
    operation: &'static str,
    arrival: &'static str,
}
const fn cell(row: &'static str, operation: &'static str, arrival: &'static str) -> Cell {
    Cell {
        row,
        operation,
        arrival,
    }
}

/// The description document of contract 54, whose section 5.4 is the replay table.
const DEBUG_CONTRACT: &str = include_str!("../../../../docs/interfaces/hbs_debug.md");

/// The key of `cell`'s operation, once the cell is a row of the replay table as the contract
/// writes it: a hand row that is not the table's fails here, not in a wrong walk.
fn key(cell: Cell) -> &'static str {
    let row = format!(
        "| `{}` | `{}` | 도착 `{}` |",
        cell.row, cell.operation, cell.arrival
    );
    assert!(
        DEBUG_CONTRACT.lines().any(|line| line.starts_with(&row)),
        "{cell:?} is no row of the replay table"
    );
    key_of(cell.operation)
}

/// The key of an operation (`ux.md` 7.1).
fn key_of(operation: &str) -> &'static str {
    match operation {
        "continue" => "f5",
        "step-over" => "f10",
        "step-in" => "f11",
        "step-out" => "shift-f11",
        "pause" => "f6",
        "stop" => "shift-f5",
        other => panic!("no key for {other}"),
    }
}

/// Acceptance 1 (FR-GAP-4, FR-UXB-2, FR-ALL-09; `hbs_debug.md` 5.4). With no run and no record,
/// `디버그: 계획 재생` on the example's test file opens a replay of its plan at its first place, and the keys
/// walk it cell by cell of the replay table, into the group file and out of it, to the end of
/// the plan; there the steps are off with `계획 끝` and Pause with `진행 중인 실행 없음`, and
/// Shift+F5 ends the replay. The panel says `계획 재생 · 계획 · <파일> · <n>줄` with the clock
/// `상대`, in its row keyed by the plan's word `계획`; the source's gutter has the running
/// position's mark on that line and its strip, the step cards and the diagram say
/// `계획 · <n>줄`, and the shared selection is on it. Catches keys that still do nothing without
/// a run, a walk in another order than the table's (a Step Over that enters the call, a Step Out
/// that leaves the test instead of the group), a place shown as `실행 중`, a mark left in a file
/// the replay left, a stop that leaves the mark, and a row key written apart from the plan's
/// words (BB3-FIX-REST).
#[gpui::test]
fn the_debug_keys_walk_a_plan_replay_of_the_test_file_by_the_replay_table(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-replay-walk");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let mut h = launch(cx, &scratch, inputs);
    choose_dut(&mut h, &scratch);
    let boot = editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start);
    editor::focus_view(&mut h, boot);
    assert_eq!(replay(&h), None);
    // The replay's command opens it at the first place of the plan: the call of the file setup.
    open_replay(&mut h);
    editor::focus_view(&mut h, boot);
    assert_eq!(place(&h), Some(("boot.hbt".into(), 8)));
    let frame = replay(&h).unwrap_or_else(|| panic!("no replay"));
    assert_eq!(frame.position.as_ref(), "계획 재생 · 계획 · boot.hbt · 8줄");
    assert_eq!(frame.clock.as_ref(), "계획 시간 · 상대 시계");
    plan_row_drawn(
        &mut h,
        hbs_ui::UiLanguage::Korean,
        "계획 · 계획 시간 · 상대 시계",
    );
    assert!(!frame.stale);
    assert_eq!(source_mark(&h, boot), (Some(8), Some("계획 · 8줄".into())));
    let marked = Some("계획 · 8줄".to_owned());
    assert_eq!(
        derived_marks(&h, boot),
        [(marked.clone(), Some(8)), (marked, Some(8))]
    );
    assert_eq!(marked_rows(&mut h, &scratch, hand::TEST_PATH), [7]);
    editor::focus_view(&mut h, boot);
    // The table's cells, by hand, and where each arrives in this plan.
    let walk: [(Cell, &str, u32); 11] = [
        (cell("scope", "step-in", "inside"), GROUP, 6),
        (cell("line", "step-out", "past-frame"), hand::TEST_PATH, 9),
        (cell("line", "step-over", "past-line"), hand::TEST_PATH, 10),
        (cell("line", "step-over", "past-line"), hand::TEST_PATH, 21),
        (cell("scope", "step-in", "inside"), hand::TEST_PATH, 22),
        (cell("line", "step-over", "past-line"), hand::TEST_PATH, 23),
        (cell("line", "step-over", "past-line"), hand::TEST_PATH, 30),
        (cell("line", "step-out", "past-frame"), hand::TEST_PATH, 13),
        (cell("line", "step-over", "past-line"), hand::TEST_PATH, 14),
        (cell("line", "step-over", "past-line"), hand::TEST_PATH, 15),
        (cell("line", "step-over", "past-line"), "", 0),
    ];
    for (cell, path, line) in walk {
        press(&mut h, key(cell));
        let Some(name) = path.rsplit('/').next().filter(|_| !path.is_empty()) else {
            assert_eq!(place(&h), None, "{cell:?}");
            continue;
        };
        assert_eq!(place(&h), Some((name.to_owned(), line)), "{cell:?}");
        // The views of the place's file have it; the other file's have nothing.
        let here = document_of(&h, &scratch, path);
        let words = format!("계획 · {line}줄");
        assert_eq!(
            source_mark(&h, here),
            (Some(line as usize), Some(words.clone())),
            "{cell:?}"
        );
        // The step cards and the diagram say it, and the shared selection is on its line. The
        // group file has no plan of its own: its diagram has no row to highlight.
        let [steps, diagram] = derived_marks(&h, here);
        assert_eq!(
            steps,
            (Some(words.clone()), Some(line as usize)),
            "{cell:?}"
        );
        assert_eq!(diagram.0, Some(words), "{cell:?}");
        if path == hand::TEST_PATH {
            assert_eq!(diagram.1, Some(line as usize), "{cell:?}");
        }
        let other = if path == GROUP {
            boot
        } else {
            document_of(&h, &scratch, GROUP)
        };
        assert_eq!(source_mark(&h, other), (None, None), "{cell:?}");
    }
    // At the end of the plan no view has a place.
    let group = document_of(&h, &scratch, GROUP);
    assert_eq!(source_mark(&h, group), (None, None));
    assert_eq!(source_mark(&h, boot), (None, None));
    assert_eq!(
        marked_rows(&mut h, &scratch, hand::TEST_PATH),
        Vec::<usize>::new()
    );
    // The end of the plan: the row `end`.
    let frame = replay(&h).unwrap_or_else(|| panic!("no replay"));
    assert_eq!(frame.position.as_ref(), "계획 재생 · 계획 · 계획 끝");
    for (operation, reason) in [
        (DebugCommand::Continue, "계획 끝"),
        (DebugCommand::StepOver, "계획 끝"),
        (DebugCommand::StepIn, "계획 끝"),
        (DebugCommand::StepOut, "계획 끝"),
        (DebugCommand::Pause, "진행 중인 실행 없음"),
    ] {
        assert_eq!(
            frame.action(operation),
            &hbs_view_run::ActionState::Unavailable(reason.into()),
            "{operation:?}"
        );
    }
    assert_eq!(
        crate::fx_ui3::palette::reason(&mut h, "디버그: Step Over"),
        Some("쓸 수 없음(계획 끝)".into())
    );
    assert_eq!(
        crate::fx_ui3::palette::reason(&mut h, "디버그: 일시 정지"),
        Some("쓸 수 없음(진행 중인 실행 없음)".into())
    );
    editor::focus_view(&mut h, boot);
    press(&mut h, "f10");
    assert_eq!(place(&h), None);
    assert!(
        replay(&h).is_some(),
        "a refused step does not end the replay"
    );
    // Stop: the row `end` has `end-replay`. The replay and its marks are gone.
    press(&mut h, key(cell("end", "stop", "end-replay")));
    assert_eq!(replay(&h), None);
    assert_eq!(source_mark(&h, boot), (None, None));
    drop(h);
    scratch.finish();
}

/// Acceptance 1, the breakpoints (`hbs_debug.md` 5.3: a move stops at the first breakpoint on
/// its way; Continue goes to the next one, else to the end). The breakpoints are the ones the
/// gutter and the breakpoint list show (FX-BRK), set with F9 in the test file and in the group
/// file it imports. Catches a replay that ignores the breakpoints of an imported file, a Step
/// Over that does not stop inside the group it steps over, and a Continue that stops elsewhere.
#[gpui::test]
fn the_replay_stops_at_the_breakpoints_of_the_test_and_group_files(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-replay-breakpoints");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let mut h = launch(cx, &scratch, inputs);
    choose_dut(&mut h, &scratch);
    f9(&mut h, &scratch, GROUP, 7);
    f9(&mut h, &scratch, hand::TEST_PATH, 23);
    f9(&mut h, &scratch, hand::TEST_PATH, 31);
    let boot = editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start);
    editor::focus_view(&mut h, boot);
    open_replay(&mut h);
    assert_eq!(place(&h), Some(("boot.hbt".into(), 8)));
    let walk: [(Cell, &str, u32); 4] = [
        // The call's Step Over passes line 7 of the group file, which has a breakpoint.
        (cell("scope", "step-over", "past-line"), "power.hbt", 7),
        (cell("line", "continue", "next-breakpoint"), "boot.hbt", 23),
        (cell("line", "continue", "next-breakpoint"), "boot.hbt", 31),
        (cell("line", "continue", "next-breakpoint"), "", 0),
    ];
    for (cell, file, line) in walk {
        press(&mut h, key(cell));
        let expected = (!file.is_empty()).then(|| (file.to_owned(), line));
        assert_eq!(place(&h), expected, "{cell:?}");
    }
    assert_eq!(marked_rows(&mut h, &scratch, GROUP), Vec::<usize>::new());
    drop(h);
    scratch.finish();
}

/// Acceptance 2 (`hbs_debug.md` 4.3; goal 5). An edit of the replayed file makes the replay
/// stale: the panel says `낡음`, the source's strip and the step cards say `Plan · Stale` and
/// the gutter loses the mark; every step is off with `낡음` in the panel and the palette, a key
/// moves nothing, and Stop still ends the replay. In English, so that the new words are seen in
/// both languages with acceptance 1. Catches a stale place drawn as a current one and a step
/// that moves a stale replay.
#[gpui::test]
fn an_edit_makes_the_replay_stale_and_its_steps_are_refused_with_the_reason(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("fx-replay-stale");
    scratch.write(&scratch.settings_file(), b"language = 'en'\n");
    let inputs = crate::support::engine::install(&scratch);
    let mut h = launch(cx, &scratch, inputs);
    choose_dut(&mut h, &scratch);
    let boot = editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start);
    editor::focus_view(&mut h, boot);
    open_replay(&mut h);
    press(&mut h, "f10");
    assert_eq!(place(&h), Some(("boot.hbt".into(), 9)));
    let frame = replay(&h).unwrap_or_else(|| panic!("no replay"));
    assert_eq!(
        frame.position.as_ref(),
        "Plan replay · Plan · boot.hbt · line 9"
    );
    assert_eq!(frame.clock.as_ref(), "Plan time · Relative clock");
    plan_row_drawn(
        &mut h,
        hbs_ui::UiLanguage::English,
        "Plan · Plan time · Relative clock",
    );
    assert_eq!(
        source_mark(&h, boot),
        (Some(9), Some("Plan · line 9".into()))
    );
    let [steps, diagram] = derived_marks(&h, boot);
    assert_eq!(steps, (Some("Plan · line 9".into()), Some(9)));
    assert_eq!(diagram.0.as_deref(), Some("Plan · line 9"));
    // An edit of line 18 (the test's `about`).
    let text = editor::text(&h, boot);
    editor::focus_view(&mut h, boot);
    editor::caret_at(&mut h, boot, editor::line_end(&text, 18));
    editor::type_scalars(&mut h, "x");
    h.settle();
    assert!(editor::snapshot(&h, boot).dirty);
    let frame = replay(&h).unwrap_or_else(|| panic!("no replay"));
    assert!(frame.stale);
    assert_eq!(
        frame.position.as_ref(),
        "Plan replay · Plan · Stale · boot.hbt · line 9"
    );
    assert_eq!(source_mark(&h, boot), (None, Some("Plan · Stale".into())));
    assert_eq!(
        marked_rows(&mut h, &scratch, hand::TEST_PATH),
        Vec::<usize>::new()
    );
    let [steps, diagram] = derived_marks(&h, boot);
    assert_eq!(steps.0.as_deref(), Some("Plan · Stale"));
    assert_eq!(diagram.0.as_deref(), Some("Plan · Stale"));
    for operation in [
        DebugCommand::Continue,
        DebugCommand::StepOver,
        DebugCommand::StepIn,
        DebugCommand::StepOut,
        DebugCommand::Pause,
    ] {
        assert_eq!(
            frame.action(operation),
            &hbs_view_run::ActionState::Unavailable("stale".into()),
            "{operation:?}"
        );
    }
    assert_eq!(frame.stop, hbs_view_run::ActionState::Enabled);
    assert_eq!(
        crate::fx_ui3::palette::reason(&mut h, "Debug: Step Over"),
        Some("Unavailable (stale)".into())
    );
    let panel = panel(&h);
    let refused =
        h.cx.update(|cx| panel.update(cx, |p, cx| p.replay_command(DebugCommand::StepIn, cx)));
    assert_eq!(
        refused.map_err(|e| e.text(hbs_ui::UiLanguage::English)),
        Err("Unavailable (stale)".into())
    );
    editor::focus_view(&mut h, boot);
    press(&mut h, "f10");
    assert_eq!(place(&h), Some(("boot.hbt".into(), 9)));
    press(&mut h, "shift-f5");
    assert_eq!(replay(&h), None);
    assert_eq!(source_mark(&h, boot), (None, None));
    drop(h);
    scratch.finish();
}

/// Package UXR-T1, acceptance 5 (`ux.md` 7.2): two breakpoints of the test file, one on and one
/// turned off, lose their lines while its tab is closed. The start of the plan replay says once,
/// in the debug run's words, that the one that is on will not stop; its steps say nothing more.
/// Without a lost breakpoint the start says nothing. Catches a replay that starts in silence, a
/// count of the one turned off, and a notice at each step.
#[gpui::test]
fn the_replays_start_says_the_breakpoints_whose_location_is_lost(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("uxr-t1-replay");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let mut h = launch(cx, &scratch, inputs);
    choose_dut(&mut h, &scratch);
    let lost = |h: &AppHarness| -> Vec<String> {
        editor::notices(h)
            .into_iter()
            .map(|(_, text)| text)
            .filter(|text| text.contains("위치를 잃은 중단점"))
            .collect()
    };
    // Lines 18 and 29 are the tests' `about` lines: their text does not change the plan.
    f9(&mut h, &scratch, hand::TEST_PATH, 18);
    f9(&mut h, &scratch, hand::TEST_PATH, 29);
    let boot = document_of(&h, &scratch, hand::TEST_PATH);
    let off = editor::line_id(&editor::text(&h, boot), 29);
    let documents = h.read(|a, _| a.models().documents().clone());
    documents
        .update(&mut h.cx, |d, cx| {
            d.set_breakpoint_enabled(boot, off, false, cx)
        })
        .unwrap_or_else(|error| panic!("{error:?}"));
    open_replay(&mut h);
    assert!(replay(&h).is_some());
    assert_eq!(lost(&h), Vec::<String>::new());
    press(&mut h, "shift-f5");
    editor::focus_view(&mut h, boot);
    press(&mut h, "ctrl-w");
    let path = scratch.project_path(hand::TEST_PATH);
    let text = String::from_utf8(scratch.read(&path).unwrap()).unwrap();
    scratch.write(&path, text.replace("  about ", "  about x ").as_bytes());
    let boot = editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start);
    editor::focus_view(&mut h, boot);
    open_replay(&mut h);
    assert!(replay(&h).is_some());
    let one = ["위치를 잃은 중단점 1개는 멈추지 않음"];
    assert_eq!(lost(&h), one);
    press(&mut h, "f10");
    press(&mut h, "f10");
    assert_eq!(lost(&h), one);
    drop(h);
    scratch.finish();
}

/// Goal 3 (judgment 3 of the brief): a record walk takes the debug keys and the position from a
/// plan replay, as a run does. Opening a record moves no walk and leaves the replay; F11 with
/// the results panel focused walks the record (the record comes before the replay in the keys'
/// order), and that move ends the replay and its marks. Catches a replay whose `계획` mark stays
/// beside the record's position, and keys that walk the replay while the results panel has the
/// focus.
#[gpui::test]
fn a_move_of_the_record_walk_ends_the_replay(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-replay-record");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let mut h = launch(cx, &scratch, inputs);
    choose_dut(&mut h, &scratch);
    let boot = editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start);
    editor::focus_view(&mut h, boot);
    open_replay(&mut h);
    assert_eq!(place(&h), Some(("boot.hbt".into(), 8)));
    // The stopped run's hand record (FX-STOP), opened in the results view.
    let runs = scratch.project_root().join(".hbstudio").join("runs");
    let folder = runs.join("20260101T000000Z-00000001");
    scratch.write(
        &folder.join("run.jsonl"),
        hbs_runs::fixtures::FIRST_STOP_RECORD.as_bytes(),
    );
    scratch.write(
        &runs
            .join("inputs")
            .join(hbs_runs::fixtures::FIRST_STOP_INPUT_NAME),
        hbs_runs::fixtures::FIRST_STOP_INPUT,
    );
    let model = h.read(|a, _| a.models().runs().unwrap().clone());
    model
        .update(&mut h.cx, |r, cx| r.read_history(&runs, cx))
        .unwrap_or_else(|e| panic!("reading the history: {e:?}"));
    h.settle();
    model
        .update(&mut h.cx, |r, cx| r.open_record(&folder, cx))
        .unwrap_or_else(|e| panic!("opening the record: {e:?}"));
    h.settle();
    let results = h.read(|a, _| a.results_view().unwrap());
    let start = h.cx.read(|cx| results.read(cx).frame().position);
    assert!(start.is_some(), "the record has a walk");
    assert!(replay(&h).is_some(), "opening a record moves no walk");
    // F11 in the results panel walks the record.
    let shell = editor::shell(&h);
    let mut main = h.main_window();
    main.update(|w, cx| {
        shell.update(cx, |s, cx| {
            s.activate_panel(hbstudio::PANEL_RESULTS, true, w, cx)
        })
    })
    .unwrap_or_else(|e| panic!("showing the results panel: {e:?}"));
    main.draw();
    drop(main);
    press(&mut h, "f11");
    let moved = h.cx.read(|cx| results.read(cx).frame().position);
    assert_ne!(moved, start, "the record walk moved");
    assert_eq!(replay(&h), None);
    assert_eq!(source_mark(&h, boot), (None, None));
    drop(h);
    scratch.finish();
}
