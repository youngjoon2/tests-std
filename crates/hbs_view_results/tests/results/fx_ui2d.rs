//! FX-UI2d (judgment 96, D-1's screen share; FX-STOP's request 3): the results of a run a
//! person stopped, opened from the hand records of version 2 (`hbs_runs::fixtures`). A test the
//! stop cut is `중단(정지)` or `중단(두 번째 정지)`, a selected test it left unrun is a row
//! `미평가(정지)` that Enter takes to its `test` line, each accepted stop is a row with where it
//! found the run, and the node error of the record is its cause row. Then the palette's actions
//! of the view (FR-GAP-17) and the copy of a row's text (FR-UXB-13).
use super::*;
use hbs_view_results::RecordAction;

/// The labels of the drawn rows of the shown record.
fn record_labels(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>) -> Vec<String> {
    v.update(|_, cx| {
        view.read(cx)
            .frame()
            .visible_rows
            .iter()
            .filter_map(|r| r.label.as_ref().map(|l| l.to_string()))
            .collect()
    })
}
/// The drawn row whose label is `label`.
fn row(
    v: &mut VisualTestContext,
    view: &gpui::Entity<ResultsView>,
    label: &str,
) -> hbs_ui::tree::TreeRowFrame {
    let rows = v.update(|_, cx| view.read(cx).frame().visible_rows);
    rows.iter()
        .find(|r| r.label.as_deref() == Some(label))
        .cloned()
        .unwrap_or_else(|| panic!("no row {label}: {rows:?}"))
}
/// The run folder `<root>\20260101T000000Z-<run>` with the hand record `record`.
fn record_folder(root: &Path, run: &str, record: &str) -> std::path::PathBuf {
    let folder = root.join(format!("20260101T000000Z-{run}"));
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    fs::write(folder.join("run.jsonl"), record).unwrap_or_else(|e| panic!("{e}"));
    folder
}
/// Opens the record of `folder` in `view` as choosing it in the history does.
fn open_record(
    v: &mut VisualTestContext,
    services: &hbs_view_results::ResultsServices,
    folder: &Path,
) {
    v.update(|_, cx| {
        services
            .runs()
            .update(cx, |r, cx| r.open_record(folder, cx))
    })
    .unwrap_or_else(|e| panic!("{e:?}"));
    draw(v);
    draw(v);
}

#[gpui::test]
fn history_paints_counted_failed_passed_stopped_and_unknown_records_in_both_languages(
    cx: &mut TestAppContext,
) {
    use hbs_ui::UiLanguage::{English, Korean};
    let root = hbs_testkit::scratch_dir("results-history-chips");
    for (run, text) in [
        (
            "00000001",
            include_str!("../../../../fixtures/s1/runs/fail_teardown.run.jsonl"),
        ),
        (
            "00000002",
            include_str!("../../../../fixtures/s2/demo/runs/demo_fan.run.jsonl"),
        ),
        ("00000003", fixtures::FIRST_STOP_RECORD),
        ("00000004", fixtures::INCOMPLETE_RECORD),
        ("00000005", "torn"),
    ] {
        record_folder(&root, run, text);
    }
    for (lang, expected, failure_counts, unreadable) in [
        (
            English,
            ["1 failed", "2 passed", "stopped", "Incomplete record"],
            "1 passed · 1 failed",
            "missing final LF · 4 bytes",
        ),
        (
            Korean,
            ["실패 1", "통과 2", "정지 완료", "기록 미완"],
            "통과 1 · 실패 1",
            "끝 LF 없음 · 4바이트",
        ),
    ] {
        let (mut v, view, services) = crate::support::open_in(cx, lang);
        v.update(|_, cx| {
            services
                .runs()
                .update(cx, |r, cx| r.read_history(&root, cx))
        })
        .unwrap();
        draw(&mut v);
        let rows = v.update(|_, cx| view.read(cx).frame().history_rows);
        assert_eq!(rows.len(), 5);
        for (row, expected) in rows.iter().zip(expected) {
            assert_eq!(row.detail.as_deref(), Some(expected));
            let selector = Box::leak(hbs_ui::text_selector(expected).into_boxed_str());
            let chip = v.debug_bounds(selector).expect("painted chip text");
            assert!(chip.left() > row.bounds.center().x && chip.right() <= row.bounds.right());
        }
        let facts = v.update(|_, cx| view.read(cx).history_tooltip(0)).unwrap();
        assert!(facts.contains(failure_counts), "{facts}");
        let raw = rows[4].detail.as_deref().unwrap();
        assert!(raw.contains(unreadable), "{raw}");
    }
    fs::remove_dir_all(root).unwrap();
}

/// Acceptance (D-1): the first stop's record, in both languages. Catches the cut test shown as
/// a bare `중단` (before FX-UI2d it had no reason), the unrun test missing from the results
/// (the run read as one test), a stop line that is not shown or has no place or clock, and a
/// stopped record whose node error is not its cause row.
#[gpui::test]
fn a_stopped_run_shows_its_cut_and_unrun_tests_its_stops_and_its_node_error(
    cx: &mut TestAppContext,
) {
    let root = hbs_testkit::scratch_dir("results-stopped");
    let folder = record_folder(&root, "00000001", fixtures::STOPPED_RECORD);
    for (lang, expected, history) in [
        (
            hbs_ui::UiLanguage::Korean,
            [
                "시뮬레이션 실행 · 중단(정지) · Power on",
                "Power on · 정리 실패",
                "시뮬레이션 실행 · 미평가(정지) · Output is off",
                "정지 · two.hbt · 줄 12 · 기록 · 5 ns · 가상",
                "두 번째 정지 · 위치 없음 · 기록 · 9 ns · 가상",
                "노드 오류 · 줄 15 · teardown · teardown_expired · 기록 · 사건 5 · 시뮬레이션",
            ],
            "종료 코드 2",
        ),
        (
            hbs_ui::UiLanguage::English,
            [
                "Simulation run · Aborted (Stop) · Power on",
                "Power on · Teardown failed",
                "Simulation run · Not evaluated (Stop) · Output is off",
                "Stop · two.hbt · Line 12 · Record · 5 ns · Virtual",
                "Second stop · No position · Record · 9 ns · Virtual",
                "Node error · Line 15 · teardown · teardown_expired · Record · event 5 · Simulation",
            ],
            "Exit code 2",
        ),
    ] {
        let (mut v, view, services) = crate::support::open_in(cx, lang);
        v.update(|_, cx| {
            services
                .runs()
                .update(cx, |r, cx| r.read_history(&root, cx))
        })
        .unwrap_or_else(|e| panic!("{e:?}"));
        draw(&mut v);
        let rows = v.update(|_, cx| view.read(cx).frame().history_rows);
        assert!(
            rows.iter().any(|r| v
                .update(|_, cx| view.read(cx).history_tooltip(r.index))
                .is_some_and(|l| l.contains(history))),
            "{lang:?} history: {rows:?}"
        );
        open_record(&mut v, &services, &folder);
        let rows = record_labels(&mut v, &view);
        for line in expected {
            assert!(rows.iter().any(|r| r == line), "{lang:?} {line}: {rows:?}");
        }
        // The unrun test is no aborted or passed test: one test row, one unrun row.
        assert_eq!(
            rows.iter()
                .filter(|r| r.contains("Power on") || r.contains("Output is off"))
                .count(),
            3,
            "{lang:?} {rows:?}"
        );
        let unrun = row(&mut v, &view, expected[2]);
        assert_eq!(unrun.icon, Some(hbs_ui::icons::Icon::Info));
        assert_eq!(
            row(&mut v, &view, expected[0]).icon,
            Some(hbs_ui::icons::Icon::Warning)
        );
        assert_eq!(
            row(&mut v, &view, expected[3]).icon,
            Some(hbs_ui::icons::Icon::Warning)
        );
        let shown = v.update(|_, cx| view.read(cx).frame().shown);
        let shown = shown.unwrap_or_else(|| panic!("{lang:?}: the stopped record was not shown"));
        assert_eq!(shown.rows[0].verdict, Verdict::Aborted);
        assert_eq!(
            &*shown.rows[0].word,
            expected[0].split(" · ").nth(1).unwrap()
        );
        assert_eq!(shown.unrun.len(), 1);
        assert_eq!(shown.unrun[0].step.line, 20);
        assert_eq!(shown.unrun[0].reason, hbs_record::NotRunReason::Stopped);
        assert_eq!(shown.unrun[0].file.as_deref(), Some("two.hbt"));
        assert_eq!(shown.causes.len(), 1);
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// Acceptance (D-1): two stops while the body stood: the test's reason is the second one.
/// Catches a reason kept from the first stop and the bare `중단`.
#[gpui::test]
fn a_test_both_stops_came_in_is_aborted_by_the_second_stop(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-second-stop");
    let folder = record_folder(&root, "00000002", fixtures::SECOND_STOP_RECORD);
    for (lang, expected) in [
        (
            hbs_ui::UiLanguage::Korean,
            [
                "시뮬레이션 실행 · 중단(두 번째 정지) · Power on",
                "시뮬레이션 실행 · 미평가(정지) · Output is off",
                "정지 · two.hbt · 줄 12 · 기록 · 5 ns · 가상",
                "두 번째 정지 · two.hbt · 줄 12 · 기록 · 7 ns · 가상",
            ],
        ),
        (
            hbs_ui::UiLanguage::English,
            [
                "Simulation run · Aborted (Second stop) · Power on",
                "Simulation run · Not evaluated (Stop) · Output is off",
                "Stop · two.hbt · Line 12 · Record · 5 ns · Virtual",
                "Second stop · two.hbt · Line 12 · Record · 7 ns · Virtual",
            ],
        ),
    ] {
        let (mut v, view, services) = crate::support::open_in(cx, lang);
        open_record(&mut v, &services, &folder);
        let rows = record_labels(&mut v, &view);
        for line in expected {
            assert!(rows.iter().any(|r| r == line), "{lang:?} {line}: {rows:?}");
        }
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// The test file of the stopped record: test 1 at line 10, test 2 at line 20.
fn two_tests() -> String {
    let mut text: String = (1..10).map(|n| format!("# {n}\n")).collect();
    text.push_str("test Power on\n  main.on\n  expect main.output == on\n");
    text.extend((13..20).map(|n| format!("  # {n}\n")));
    text.push_str("test Output is off\n  expect main.output == off\n");
    text
}

/// The unrun test's row goes to its `test` line as a result row goes to its own: its detail is
/// the file, the line and the link, and Enter asks the navigator for line 20 of the project's
/// `tests\two.hbt`. Catches an unrun row that is only words (no file, no Enter).
#[gpui::test]
fn enter_on_an_unrun_test_asks_for_its_test_line(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-unrun-line");
    let folder = record_folder(&root, "00000001", fixtures::STOPPED_RECORD);
    let read = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    let text = two_tests();
    let file = root.join("tests").join("two.hbt");
    let old = TextDocument::parse(text.as_bytes()).unwrap_or_else(|e| panic!("{e:?}"));
    let digest = read.result().not_run[0].step.input.clone();
    let record = fixtures::in_project(
        RunResults::new(
            Arc::new(read.header().clone()),
            Arc::new(read.result().clone()),
            RecordedDetails::default(),
            Arc::from([]),
            Arc::from([StoredText {
                digest,
                text: Ok(Arc::new(old)),
            }]),
        ),
        &root,
    );
    let (mut v, view, svc) = crate::support::open(cx);
    let probe = Probe::new(svc.navigator(), &mut v);
    show(&mut v, &view, record);
    let unrun = row(
        &mut v,
        &view,
        "시뮬레이션 실행 · 미평가(정지) · Output is off",
    );
    assert_eq!(
        unrun.detail.as_deref(),
        Some("two.hbt · 줄 20 · 문서가 열려 있지 않음")
    );
    v.update(|w, cx| view.read(cx).focus_handle(cx).focus(w, cx));
    v.simulate_keystrokes("home");
    for _ in 0..unrun.index {
        v.simulate_keystrokes("down");
    }
    v.simulate_keystrokes("enter");
    v.run_until_parked();
    let requests = probe.requests.borrow().clone();
    assert_eq!(
        requests.len(),
        1,
        "Enter on the unrun row asked for no line"
    );
    assert_eq!(requests[0].path.as_os_str(), file.as_os_str());
    assert_eq!(requests[0].line, 20);
    assert_eq!(requests[0].recorded.as_bytes(), text.as_bytes());
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// FR-GAP-17: what the palette asks the view for has the reason the view's button is drawn off
/// with, and runs what the button runs. Without a record nothing can run; with the record's walk
/// at its start the walk can, [기록 끝으로] takes it to the end, where the walk is off with
/// `기록 끝`; the deletion asks for its confirmation once. Catches a palette command whose
/// availability is not the button's (before FX-UI2d there was no such command, and the buttons
/// were off without a reason).
#[gpui::test]
fn the_palettes_record_actions_say_the_buttons_reasons_and_do_what_they_do(
    cx: &mut TestAppContext,
) {
    let root = hbs_testkit::scratch_dir("results-actions");
    let folder = record_folder(&root, "00000001", fixtures::STOPPED_RECORD);
    let (mut v, view, services) = crate::support::open(cx);
    // The deletion picks the record from the history, as choosing it there does.
    v.update(|_, cx| {
        services
            .runs()
            .update(cx, |r, cx| r.read_history(&root, cx))
    })
    .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut v);
    let reasons = |v: &mut VisualTestContext| {
        v.update(|_, cx| {
            // The seven of FX-UI2d; FX-RES's are its own tests' (`fx_res.rs`).
            RecordAction::ALL[..7]
                .iter()
                .map(|a| view.read(cx).action_reason(*a).map(|r| r.korean))
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(reasons(&mut v), [Some("고른 기록 없음"); 7]);
    open_record(&mut v, &services, &folder);
    assert_eq!(reasons(&mut v), [None; 7]);
    let painted = |v: &mut VisualTestContext, id: &str| {
        let selector: &'static str = Box::leak(id.to_owned().into_boxed_str());
        v.debug_bounds(selector).is_some()
    };
    assert!(!painted(
        &mut v,
        "record-continue-unavailable:쓸 수 없음(기록 끝)"
    ));
    v.update(|_, cx| view.update(cx, |r, cx| r.perform(RecordAction::End, cx)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut v);
    let at_end = reasons(&mut v);
    assert_eq!(
        at_end,
        [
            None,
            Some("기록 끝"),
            Some("기록 끝"),
            Some("기록 끝"),
            Some("기록 끝"),
            Some("기록 끝"),
            Some("고른 기록 위치에 원본 줄 없음"),
        ]
    );
    // The buttons are drawn off with the same reasons, and a press says it.
    for id in [
        "record-continue-unavailable:쓸 수 없음(기록 끝)",
        "record-end-unavailable:쓸 수 없음(기록 끝)",
    ] {
        assert!(painted(&mut v, id), "{id}");
    }
    let refused = v.update(|_, cx| view.update(cx, |r, cx| r.perform(RecordAction::Continue, cx)));
    assert_eq!(
        refused.map_err(|e| e.text_in(hbs_ui::UiLanguage::Korean)),
        Err("쓸 수 없음(기록 끝)".to_owned())
    );
    // The deletion asks once; while its confirmation is open the action is off.
    let prompts = Rc::new(RefCell::new(Vec::new()));
    let sink = prompts.clone();
    let _keep = v.update(|_, cx| {
        cx.subscribe(
            &view,
            move |_, prompt: &hbs_view_results::RemovalPrompt, _| {
                sink.borrow_mut().push(prompt.id.clone())
            },
        )
    });
    v.update(|_, cx| view.update(cx, |r, cx| r.perform(RecordAction::Remove, cx)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut v);
    let message = v.update(|_, cx| view.read(cx).frame().message);
    assert_eq!(prompts.borrow().len(), 1, "{message:?}");
    assert_eq!(
        v.update(|_, cx| view
            .read(cx)
            .action_reason(RecordAction::Remove)
            .map(|r| r.korean)),
        Some("삭제 확인 중")
    );
    assert!(!painted(&mut v, "remove-record-icon"));
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// FR-UXB-13 (the view's share): Ctrl+C on a chosen row puts its text on the clipboard: the
/// history row with the run folder's path, which the manual's export asks to put on the command
/// line, and a row of the record. Catches a results view whose rows cannot be copied.
#[gpui::test]
fn ctrl_c_copies_the_chosen_history_row_with_its_folder_and_a_record_row(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-copy");
    let folder = record_folder(&root, "00000001", fixtures::STOPPED_RECORD);
    let (mut v, view, services) = crate::support::open(cx);
    v.update(|_, cx| {
        services
            .runs()
            .update(cx, |r, cx| r.read_history(&root, cx))
    })
    .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut v);
    let clipboard = |v: &mut VisualTestContext| {
        v.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
            .unwrap_or_default()
    };
    // The history is the first tree: its focus is before the record's.
    v.update(|w, cx| w.focus_next(cx));
    v.simulate_keystrokes("home");
    draw(&mut v);
    v.simulate_keystrokes("ctrl-c");
    let copied = clipboard(&mut v);
    assert!(
        copied.contains(&folder.display().to_string()) && copied.contains("종료 코드 2"),
        "{copied}"
    );
    open_record(&mut v, &services, &folder);
    v.update(|w, cx| view.read(cx).focus_handle(cx).focus(w, cx));
    let unrun = row(
        &mut v,
        &view,
        "시뮬레이션 실행 · 미평가(정지) · Output is off",
    );
    v.simulate_keystrokes("home");
    for _ in 0..unrun.index {
        v.simulate_keystrokes("down");
    }
    v.simulate_keystrokes("ctrl-c");
    assert_eq!(
        clipboard(&mut v),
        "시뮬레이션 실행 · 미평가(정지) · Output is off · two.hbt · 줄 20 · 문서가 열려 있지 않음"
    );
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
