//! Package UXR-TEST (contract change UXR-C2, ADR 0071 groups B and F) through the assembly: the
//! last verdict of the explorer's test rows (ACC-7.33), the actions of the rows, the run markers
//! and the test at the cursor, which open the run settings on a bench and start nothing there
//! (ACC-7.31, ACC-7.34), the rows' context menu and the palette's two languages (ACC-7.38). No
//! device is opened and no engine runs: a bench target is chosen in the workspace without a
//! connection, and the records are hand records in the project's record folder.
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::{
    scenario as editor,
    support::{AppHarness, ScratchApp},
};
use gpui::{Entity, Focusable, TestAppContext};
use hbs_runs::RunScope;
use hbs_view_explorer::{ExplorerRowKind, ExplorerView, RowAction, TestMark};
use hbs_workspace::{NavTarget, Target};
use hbstudio::{AppInputs, fixtures::part4 as hand};

/// The test file of these tests: six tests, the titles of the hand record `MIXED_RECORD`.
const SCRIPT: &str = "uses supply main\n\ntest Passes\n  main.off\n\ntest Fails\n  main.off\n\ntest Undecided\n  main.off\n\ntest Errs\n  main.off\n\ntest Stopped\n  main.off\n\ntest Unrun\n  main.off\n";
/// The SHA-256 of [`SCRIPT`]'s bytes, computed by hand (outside the code under test).
const SCRIPT_DIGEST: &str =
    "sha256:98104138a55330fe5af420b07d2fd55bbb3160237f4f2a30d5903847adbd7997";
/// [`SCRIPT`] saved again with one more line: other bytes than the record's.
const SAVED_AGAIN: &str = "# saved again\n";

/// The record folder of the scratch project.
fn runs(scratch: &ScratchApp) -> PathBuf {
    scratch.project_root().join(".hbstudio").join("runs")
}

/// Writes the hand record `text` in the run folder `name` of the scratch project.
fn record(scratch: &ScratchApp, name: &str, text: &str) -> PathBuf {
    let folder = runs(scratch).join(name);
    std::fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(folder.join("run.jsonl"), text).unwrap_or_else(|e| panic!("{e}"));
    folder
}

/// The hand record of [`SCRIPT`]: pass, fail, inconclusive, error, aborted, unrun.
fn mixed() -> String {
    hbs_runs::fixtures::MIXED_RECORD.replace(hbs_runs::fixtures::MIXED_FILE_DIGEST, SCRIPT_DIGEST)
}

/// The scratch project with [`SCRIPT`] and the records `records`, the assembly over it in a
/// Korean window.
fn launch(
    cx: &mut TestAppContext,
    name: &str,
    records: &[(&str, String)],
) -> (ScratchApp, AppHarness) {
    let scratch = ScratchApp::new(name);
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs: AppInputs = crate::support::engine::install(&scratch);
    scratch.write(&scratch.project_path(hand::TEST_PATH), SCRIPT.as_bytes());
    for (folder, text) in records {
        record(&scratch, folder, text);
    }
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs)
        .unwrap_or_else(|error| panic!("starting assembly: {error:?}"));
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap_or_else(|error| panic!("opening scratch project: {error:?}"));
    h.settle();
    (scratch, h)
}

/// Chooses the DUT profile `name` from the palette, as a person does.
fn choose_profile(h: &mut AppHarness, name: &str) {
    editor::run_title(h, "작업공간: DUT 프로필 고르기");
    h.main_window().draw();
    let shell = editor::shell(h);
    let picker = h.cx.read(|cx| {
        shell
            .read(cx)
            .finder()
            .unwrap_or_else(|| panic!("DUT picker did not open"))
    });
    crate::start::type_query(&mut h.main_window(), &picker, name);
    editor::press(h, "enter");
    h.settle();
}

/// The workspace's target becomes `target` (no bench is connected: no device is opened).
fn set_target(h: &mut AppHarness, target: Target) {
    let context = h.read(|a, _| a.models().context().clone());
    h.cx.update(|cx| {
        context.update(cx, |c, cx| {
            let now = c.snapshot();
            c.set(now.dut.clone(), now.bench.clone(), Some(target), cx)
        })
    });
    h.settle();
}

fn explorer(h: &AppHarness) -> Entity<ExplorerView> {
    h.read(|a, _| a.explorer().unwrap_or_else(|| panic!("no explorer")))
}

/// The mark the explorer was given for the test `title` of [`SCRIPT`], in Korean.
fn mark(h: &AppHarness, title: &str) -> TestMark {
    let explorer = explorer(h);
    h.cx.read(|cx| {
        explorer
            .read(cx)
            .test_marks()
            .unwrap_or_else(|| panic!("no marks"))
            .mark(&Path::new("tests").join("boot.hbt"), title)
            .clone()
    })
}

fn korean(mark: &TestMark) -> &str {
    mark.text[1].as_ref()
}

/// The tree id of the test row `title`, its file expanded.
fn test_row(h: &mut AppHarness, title: &str) -> gpui::SharedString {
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
        view.row_id(index)
            .unwrap_or_else(|| panic!("no id of row {index}"))
    })
}

/// Whether a run started: the runs model has a current run.
fn started(h: &AppHarness) -> bool {
    h.read(|a, cx| {
        a.models()
            .runs()
            .is_some_and(|runs| runs.read(cx).snapshot().current.is_some())
    })
}

/// The run settings window: its debug choice and its scope; `None` when it is not open.
fn settings(h: &AppHarness) -> Option<(bool, Option<RunScope>)> {
    let view = h.read(|a, _| a.run_settings())?;
    Some(h.cx.read(|cx| {
        let frame = view.read(cx).frame();
        (frame.debug, frame.scope.clone())
    }))
}

fn close_settings(h: &mut AppHarness) {
    editor::press(h, "escape");
    h.settle();
    assert_eq!(settings(h), None, "Escape closed the run settings");
}

fn test_scope(title: &str) -> Option<RunScope> {
    Some(RunScope::Test(Arc::from(title)))
}

/// ACC-7.33 (`ux.md` 2.1.3 「테스트 행의 마지막 판정」): with a simulation record of `ecu_a`
/// only, the test rows show the record's verdicts with `시뮬레이션 실행` and the row is painted
/// with it; the bench target and the DUT profile `ecu_b` show `기록 없음`, never the
/// simulation's pass, and say so with the fixed word; back on `ecu_a` and the simulation the
/// verdicts come back. Saved again with other bytes, the verdict says `낡음`. A newer record of
/// the profile that did not end shows `기록 미완`, not the older verdict. Catches a mark taken
/// across targets or profiles, a missing record drawn as a pass, a stale verdict shown as
/// current and an incomplete record filled in with the older verdict.
#[gpui::test]
fn a_test_rows_last_verdict_is_of_the_chosen_profile_and_target(cx: &mut TestAppContext) {
    let (scratch, mut h) = launch(
        cx,
        "uxr-test-marks",
        &[("20260101T000000Z-00000001", mixed())],
    );
    choose_profile(&mut h, "ecu_a.dut.toml");
    set_target(&mut h, Target::Simulation);
    assert_eq!(korean(&mark(&h, "Passes")), "통과 · 시뮬레이션 실행");
    assert_eq!(korean(&mark(&h, "Fails")), "실패 · 시뮬레이션 실행");
    assert_eq!(korean(&mark(&h, "Unrun")), "미평가(정지) · 시뮬레이션 실행");
    assert!(mark(&h, "Passes").record.is_some());
    // The painted row carries the words at its end.
    test_row(&mut h, "Passes");
    let explorer = explorer(&h);
    let painted = h.cx.read(|cx| explorer.read(cx).row_extras(cx));
    assert!(
        painted
            .iter()
            .any(|row| row.status.as_deref() == Some("통과 · 시뮬레이션 실행")),
        "{painted:?}"
    );

    set_target(&mut h, Target::Bench);
    assert_eq!(korean(&mark(&h, "Passes")), "기록 없음");
    assert_eq!(mark(&h, "Passes").record, None);
    set_target(&mut h, Target::Simulation);
    choose_profile(&mut h, "ecu_b.dut.toml");
    assert_eq!(korean(&mark(&h, "Passes")), "기록 없음");
    choose_profile(&mut h, "ecu_a.dut.toml");
    assert_eq!(korean(&mark(&h, "Passes")), "통과 · 시뮬레이션 실행");

    // Other saved bytes: the verdict is stale.
    scratch.write(
        &scratch.project_path(hand::TEST_PATH),
        format!("{SCRIPT}{SAVED_AGAIN}").as_bytes(),
    );
    editor::run_title(&mut h, "프로젝트: 새로 고침");
    h.settle();
    assert_eq!(korean(&mark(&h, "Passes")), "통과 · 시뮬레이션 실행 · 낡음");

    // A newer record that did not end: `기록 미완`, never the older pass.
    let mut torn: Vec<String> = mixed().lines().map(str::to_owned).collect();
    torn.pop();
    record(
        &scratch,
        "20260102T000000Z-00000002",
        &format!("{}\n", torn.join("\n")),
    );
    editor::run_title(&mut h, "프로젝트: 새로 고침");
    h.settle();
    assert_eq!(
        korean(&mark(&h, "Passes")),
        "기록 미완 · 시뮬레이션 실행 · 낡음"
    );
    drop(h);
    scratch.finish();
}

/// ACC-7.31 and ACC-7.34 (`ux.md` 2.1.3, 4.8, 7 「직행 시작」의 벤치): on a bench target, a test
/// row's [실행] and [디버그], F5 with the focus in the explorer on that row, a run marker of a
/// `test` line and the commands of the test at the cursor each open the run settings with that
/// one test and the entry's debug choice, and nothing starts (the window's [시작] is the
/// person's). The row's context menu lists its items, `결과로 가기` off with `기록 없음` on the
/// bench, and on the simulation `결과로 가기` shows the record with the test's row selected. Catches an entry that starts a bench run, a scope of the
/// whole file instead of the test, a debug choice of the other entry, and `결과로 가기` that
/// selects another record or row.
#[gpui::test]
fn the_rows_markers_and_cursor_open_the_settings_with_their_test_on_the_bench(
    cx: &mut TestAppContext,
) {
    let (scratch, mut h) = launch(
        cx,
        "uxr-test-bench",
        &[("20260101T000000Z-00000001", mixed())],
    );
    choose_profile(&mut h, "ecu_a.dut.toml");
    set_target(&mut h, Target::Bench);
    let passes = test_row(&mut h, "Passes");
    let explorer = explorer(&h);

    // The row's buttons.
    for (action, debug) in [(RowAction::Run, false), (RowAction::Debug, true)] {
        h.cx.update(|cx| explorer.update(cx, |e, cx| e.row_action(&passes, action, cx)));
        h.settle();
        assert_eq!(
            settings(&h),
            Some((debug, test_scope("Passes"))),
            "{action:?}"
        );
        assert!(!started(&h), "{action:?} started a run");
        close_settings(&mut h);
    }

    // The context menu: the row's items; on the bench the row has no record, so `결과로 가기` is
    // off with `기록 없음` (the simulation's record is not the bench's). Shift+F10 opens it on
    // the selected row.
    let labels: Vec<(String, Option<String>)> = h.cx.update(|cx| {
        explorer.update(cx, |e, cx| {
            e.menu_labels(&passes, cx)
                .into_iter()
                .map(|(label, off)| (label.to_string(), off.map(|o| o.to_string())))
                .collect()
        })
    });
    assert_eq!(
        labels,
        [
            ("테스트로 가기".to_owned(), None),
            ("실행".to_owned(), None),
            ("디버그".to_owned(), None),
            (
                "결과로 가기".to_owned(),
                Some("쓸 수 없음(기록 없음)".to_owned())
            ),
        ]
    );
    h.cx.update(|cx| explorer.update(cx, |e, cx| e.select_row(&passes, cx)));
    let mut main = h.main_window();
    main.update(|window, cx| {
        let handle = explorer.read(cx).focus_handle(cx);
        window.focus(&handle, cx);
    });
    main.draw();
    main.key("shift-f10");
    main.draw();
    h.settle();
    let (open, entries) = h.cx.read(|cx| explorer.read(cx).row_menu(cx));
    assert!(open, "Shift+F10 opened the row's menu");
    assert_eq!(entries.len(), 4);
    editor::press(&mut h, "escape");
    h.settle();

    // F5 with the focus on the explorer's selected test row: that test, debugged.
    let mut main = h.main_window();
    main.update(|window, cx| {
        let handle = explorer.read(cx).focus_handle(cx);
        window.focus(&handle, cx);
    });
    main.draw();
    h.settle();
    let mut main = h.main_window();
    main.key("f5");
    main.draw();
    h.settle();
    assert_eq!(
        settings(&h),
        Some((true, test_scope("Passes"))),
        "F5: {:?}",
        editor::notices(&h).last()
    );
    assert!(!started(&h));
    close_settings(&mut h);

    // The run marker of the `test` line of `Fails` (row 5) and its menu's 디버그.
    let doc = editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start);
    editor::focus_view(&mut h, doc);
    h.settle();
    let view = editor::view(&h, doc);
    let rows = h.cx.read(|cx| view.read(cx).marker_rows(cx));
    assert_eq!(rows, [2, 5, 8, 11, 14, 17]);
    h.cx.update(|cx| view.update(cx, |v, cx| v.press_marker(5, false, cx)));
    h.settle();
    assert_eq!(settings(&h), Some((false, test_scope("Fails"))), "marker");
    assert!(!started(&h));
    close_settings(&mut h);
    let key = h.cx.read(|cx| view.read(cx).marker_test(5));
    let key = key.unwrap_or_else(|| panic!("the marker's test"));
    let labels: Vec<(String, Option<String>)> = h.cx.read(|cx| {
        view.read(cx)
            .marker_menu_labels(&key, cx)
            .into_iter()
            .map(|(label, off)| (label.to_string(), off.map(|o| o.to_string())))
            .collect()
    });
    assert_eq!(
        labels,
        [
            ("실행".to_owned(), None),
            ("디버그".to_owned(), None),
            ("결과로 가기".to_owned(), Some("기록 없음".to_owned())),
        ]
    );
    h.cx.update(|cx| view.update(cx, |v, cx| v.choose_marker_item(key.clone(), 1, cx)));
    h.settle();
    assert_eq!(
        settings(&h),
        Some((true, test_scope("Fails"))),
        "marker menu"
    );
    close_settings(&mut h);

    // The test at the cursor: in `Undecided`'s body, then outside every test.
    let text = editor::text(&h, doc);
    editor::caret_at(&mut h, doc, editor::line_start(&text, 10));
    editor::run_title(&mut h, "실행: 커서의 테스트 실행");
    h.settle();
    assert_eq!(
        settings(&h),
        Some((false, test_scope("Undecided"))),
        "cursor"
    );
    assert!(!started(&h));
    close_settings(&mut h);
    editor::focus_view(&mut h, doc);
    editor::caret_at(&mut h, doc, editor::line_start(&text, 1));
    editor::focus_view(&mut h, doc);
    let title = "디버그: 커서의 테스트 디버그";
    let picker = editor::palette_query(&mut h, title);
    let items = h.cx.read(|cx| picker.read(cx).items().to_vec());
    let row = items
        .iter()
        .find(|item| item.label.as_ref() == title)
        .unwrap_or_else(|| panic!("{items:?}"));
    assert_eq!(
        row.disabled_reason.as_deref(),
        Some("쓸 수 없음(커서가 테스트 안에 없음)")
    );
    editor::press(&mut h, "escape");
    assert_eq!(settings(&h), None);

    // 결과로 가기 on the simulation, whose record the row has: the record, the test's row
    // selected.
    set_target(&mut h, Target::Simulation);
    h.cx.update(|cx| {
        explorer.update(cx, |e, cx| {
            e.row_action(&passes, RowAction::GoToResults, cx)
        })
    });
    h.settle();
    h.main_window().draw();
    let results = h.read(|a, _| a.results_view().unwrap_or_else(|| panic!("no results")));
    let frame = h.cx.read(|cx| results.read(cx).frame());
    let shown = frame
        .shown
        .as_ref()
        .unwrap_or_else(|| panic!("no record shown"));
    assert_eq!(
        shown.folder.as_ref(),
        runs(&scratch).join("20260101T000000Z-00000001").as_path()
    );
    let selected: Vec<String> = frame
        .visible_rows
        .iter()
        .filter(|row| row.selected)
        .filter_map(|row| row.label.as_ref().map(|l| l.to_string()))
        .collect();
    assert!(
        selected.len() == 1 && selected[0].contains("Passes"),
        "{selected:?}"
    );
    assert!(!started(&h));
    drop(h);
    scratch.finish();
}

/// ACC-7.38 (`ux.md` 2.1.2 「두 언어의 제목」): in a Korean window the palette finds a command by
/// its English title and shows that title after the Korean one with the match marked in it;
/// the new commands of this package are rows of the palette. Catches a palette that matches the
/// window's language only, and a command of the package left unregistered.
#[gpui::test]
fn the_palette_finds_a_command_by_its_other_languages_title(cx: &mut TestAppContext) {
    let (scratch, mut h) = launch(cx, "uxr-test-palette", &[]);
    let picker = editor::palette_query(&mut h, "Rerun failed");
    let items = h.cx.read(|cx| picker.read(cx).items().to_vec());
    let row = items
        .iter()
        .find(|item| item.id.as_ref() == "hbstudio.run.rerun_failed")
        .unwrap_or_else(|| panic!("{items:?}"));
    assert_eq!(
        row.label.as_ref(),
        "실행: 실패한 것만 다시 실행 · Run: Rerun failed tests"
    );
    let marked: Vec<&str> = row.matches.iter().map(|r| &row.label[r.clone()]).collect();
    assert_eq!(marked, ["Rerun failed"]);
    // The command is off with its reason: no run yet, so no record.
    assert_eq!(
        row.disabled_reason.as_deref(),
        Some("쓸 수 없음(기록 없음)")
    );
    editor::press(&mut h, "escape");
    for title in ["실행: 커서의 테스트 실행", "디버그: 커서의 테스트 디버그"]
    {
        let picker = editor::palette_query(&mut h, title);
        let items = h.cx.read(|cx| picker.read(cx).items().to_vec());
        assert!(
            items.iter().any(|item| item.label.as_ref() == title),
            "{title}: {items:?}"
        );
        editor::press(&mut h, "escape");
    }
    drop(h);
    scratch.finish();
}
