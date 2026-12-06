//! FX-RES (judgment 97; FR-UXB-33, FR-UXB-34, FR-UXB-35, FR-GAP-10 (1)): the results flow of the
//! results view, with hand records of version 1 and 2 opened from run folders on disk. Only the
//! failures and the next and previous failure; the export of the selected record to a file the
//! person chooses, with the bytes of `hbs export` (the hand references); the record walk's step
//! back and start; the deletion of several marked records after one confirmation.
use super::*;
use hbs_view_results::{RecordAction, RemovalPrompt};
use std::path::PathBuf;

const KO: hbs_ui::UiLanguage = hbs_ui::UiLanguage::Korean;

/// `root\<name>` holding `record`, and the record's input copies in `root\inputs`.
fn run_folder(root: &Path, name: &str, record: &str, inputs: &[(&str, &[u8])]) -> PathBuf {
    let folder = root.join(name);
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    fs::write(folder.join("run.jsonl"), record).unwrap_or_else(|e| panic!("{e}"));
    let copies = root.join("inputs");
    fs::create_dir_all(&copies).unwrap_or_else(|e| panic!("{e}"));
    for (hex, bytes) in inputs {
        fs::write(copies.join(hex), bytes).unwrap_or_else(|e| panic!("{e}"));
    }
    folder
}

/// Opens the record of `folder` as choosing it in the history does, and waits for its rows.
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

/// The drawn rows of the record: (label, selected).
fn rows(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>) -> Vec<(String, bool)> {
    v.update(|_, cx| {
        let mut rows = view.read(cx).frame().visible_rows.to_vec();
        rows.sort_by_key(|r| r.index);
        rows.iter()
            .map(|r| {
                (
                    r.label.as_deref().unwrap_or_default().to_owned(),
                    r.selected,
                )
            })
            .collect()
    })
}

fn reason(
    v: &mut VisualTestContext,
    view: &gpui::Entity<ResultsView>,
    action: RecordAction,
) -> Option<&'static str> {
    v.update(|_, cx| view.read(cx).action_reason(action).map(|r| r.korean))
}

fn perform(
    v: &mut VisualTestContext,
    view: &gpui::Entity<ResultsView>,
    action: RecordAction,
) -> Result<(), String> {
    let done = v.update(|_, cx| view.update(cx, |r, cx| r.perform(action, cx)));
    draw(v);
    done.map_err(|e| e.text_in(KO))
}

/// The label of the selected record row.
fn selected(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>) -> Option<String> {
    rows(v, view)
        .into_iter()
        .find(|(_, selected)| *selected)
        .map(|(label, _)| label)
}

/// The questions the view asks, as they come.
fn prompts(
    v: &mut VisualTestContext,
    view: &gpui::Entity<ResultsView>,
) -> (Rc<RefCell<Vec<RemovalPrompt>>>, gpui::Subscription) {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let sink = asked.clone();
    let subscription = v.update(|_, cx| {
        cx.subscribe(view, move |_, prompt: &RemovalPrompt, _| {
            sink.borrow_mut().push(prompt.clone())
        })
    });
    (asked, subscription)
}

fn answer(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>, id: &str, choice: usize) {
    let taken = v.update(|_, cx| view.update(cx, |r, cx| r.removal_answer(id, choice, cx)));
    assert!(taken, "the view did not take its question {id}");
    draw(v);
}

fn message(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>) -> String {
    v.update(|_, cx| view.read(cx).frame().message.map(|m| m.to_string()))
        .unwrap_or_default()
}

/// FR-UXB-33, judgment 97: only the failures of a record of version 1 (a failed current) and
/// of version 2 (a person's stop with a node error) are shown, with the record's head, the
/// evidence of a failure and the rows of what went wrong; the next and previous failure go
/// through the failures in order and say when there is none; all rows come back with the
/// selection kept. Catches a filter that hides a failure or keeps a pass, a next failure that
/// skips one or wraps silently, and a toggle that loses the selected row.
#[gpui::test]
fn only_the_failures_show_and_the_next_and_previous_failure_go_through_them(
    cx: &mut TestAppContext,
) {
    let root = hbs_testkit::scratch_dir("results-failures");
    let fail = run_folder(
        &root,
        "20260101T000000Z-00000009",
        include_str!("../../../../fixtures/s1/runs/fail_current.run.jsonl"),
        &[],
    );
    let stopped = run_folder(
        &root,
        "20260101T000000Z-00000001",
        fixtures::STOPPED_RECORD,
        &[],
    );
    for (folder, failures, kept, hidden) in [
        (
            &fail,
            vec![
                "시뮬레이션 실행 · 실패 · Power on draws high current",
                "시뮬레이션 실행 · 실패 · 9줄",
            ],
            vec!["근거 · 0.25 A"],
            vec![
                "시뮬레이션 실행 · 통과 · 10줄",
                "시뮬레이션 실행 · 미평가(앞의 실패) · 12줄",
            ],
        ),
        (
            &stopped,
            // In the rows' order: the cause rows come before the tests.
            vec![
                "노드 오류 · 15줄 · teardown · teardown_expired · 기록 · 사건 5 · 시뮬레이션",
                "시뮬레이션 실행 · 중단(정지) · Power on",
            ],
            vec!["정지 · two.hbt · 12줄 · 기록 · 5 ns · 가상"],
            vec![
                "시뮬레이션 실행 · 미평가(정지) · Output is off",
                "시뮬레이션 실행 · 통과 · 11줄",
            ],
        ),
    ] {
        let (mut v, view, services) = crate::support::open(cx);
        assert_eq!(
            reason(&mut v, &view, RecordAction::FailuresOnly),
            Some("고른 기록 없음")
        );
        open_record(&mut v, &services, folder);
        let all = rows(&mut v, &view);
        let has = |rows: &[(String, bool)], wanted: &str| {
            rows.iter().any(|(label, _)| label.starts_with(wanted))
        };
        for wanted in failures.iter().chain(&kept).chain(&hidden) {
            assert!(has(&all, wanted), "{wanted}: {all:?}");
        }
        perform(&mut v, &view, RecordAction::FailuresOnly).unwrap_or_else(|e| panic!("{e}"));
        let only = rows(&mut v, &view);
        assert!(v.update(|_, cx| view.read(cx).frame().failures_only));
        assert!(!only.is_empty());
        for wanted in failures.iter().chain(&kept) {
            assert!(has(&only, wanted), "{wanted} hidden: {only:?}");
        }
        for unwanted in &hidden {
            assert!(!has(&only, unwanted), "{unwanted} shown: {only:?}");
        }
        assert!(only.len() < all.len());
        let expected = format!(
            "status:info.svg:실패만 보기 · 전체 {}행 중 {}행",
            all.len(),
            only.len()
        );
        assert!(
            v.debug_bounds(Box::leak(expected.clone().into_boxed_str()))
                .is_some(),
            "{expected}"
        );
        // From no selection: the first failure, the next, then none after the last.
        assert_eq!(reason(&mut v, &view, RecordAction::NextFailure), None);
        perform(&mut v, &view, RecordAction::NextFailure).unwrap_or_else(|e| panic!("{e}"));
        assert!(selected(&mut v, &view).is_some_and(|s| s.starts_with(failures[0])));
        perform(&mut v, &view, RecordAction::NextFailure).unwrap_or_else(|e| panic!("{e}"));
        assert!(selected(&mut v, &view).is_some_and(|s| s.starts_with(failures[1])));
        assert_eq!(
            reason(&mut v, &view, RecordAction::NextFailure),
            Some("다음 실패 없음")
        );
        assert_eq!(
            perform(&mut v, &view, RecordAction::NextFailure),
            Err("쓸 수 없음(다음 실패 없음)".to_owned())
        );
        perform(&mut v, &view, RecordAction::PreviousFailure).unwrap_or_else(|e| panic!("{e}"));
        assert!(selected(&mut v, &view).is_some_and(|s| s.starts_with(failures[0])));
        assert_eq!(
            reason(&mut v, &view, RecordAction::PreviousFailure),
            Some("이전 실패 없음")
        );
        // Every row again; the selected failure stays selected.
        perform(&mut v, &view, RecordAction::FailuresOnly).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(rows(&mut v, &view).len(), all.len());
        assert!(selected(&mut v, &view).is_some_and(|s| s.starts_with(failures[0])));
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// A record without a failure: the next and the previous failure say so, and only the failures
/// are its head. Catches a next failure that goes to a passing row.
#[gpui::test]
fn a_record_without_a_failure_has_no_failure_to_go_to(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-no-failure");
    let pass = run_folder(
        &root,
        "20260101T000000Z-00000009",
        include_str!("../../../../fixtures/s1/runs/pass.run.jsonl"),
        &[],
    );
    let (mut v, view, services) = crate::support::open(cx);
    open_record(&mut v, &services, &pass);
    for action in [RecordAction::NextFailure, RecordAction::PreviousFailure] {
        assert_eq!(reason(&mut v, &view, action), Some("기록에 실패 없음"));
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// FR-UXB-34, FR-GAP-10 (1), judgment 97 2: the selected record is exported as JUnit XML and as
/// CSV to the file the person chooses in the system path window, which offers the run folder's
/// name beside the run folders; the file's bytes are the hand references of `hbs export` for a
/// record of version 2 (a person's stop) and one of version 1 (no verdict line). Catches bytes
/// made otherwise than `hbs export` makes them (another export version, the screen's language,
/// UTF-16), a file written elsewhere than chosen, and an export from the screen that is
/// missing.
#[gpui::test]
fn the_selected_record_is_exported_to_the_chosen_file_with_the_bytes_of_hbs_export(
    cx: &mut TestAppContext,
) {
    let root = hbs_testkit::scratch_dir("results-export");
    let stopped = run_folder(
        &root,
        "20260101T000000Z-00000001",
        fixtures::FIRST_STOP_RECORD,
        &[(fixtures::FIRST_STOP_INPUT_NAME, fixtures::FIRST_STOP_INPUT)],
    );
    let no_verdict = run_folder(
        &root,
        "20260101T000000Z-00000002",
        include_str!("../../../../fixtures/s1/runs/no_verdict.run.jsonl"),
        &[(
            "f58db699d50e4b9772a7039229f28206b4c6e326d81ffbf209bfc9053270b755",
            include_bytes!("../../../../fixtures/s1/project/tests/no_verdict.hbt"),
        )],
    );
    let out = root.join("내보낸 기록");
    fs::create_dir_all(&out).unwrap_or_else(|e| panic!("{e}"));
    for (folder, name, csv, junit) in [
        (
            &stopped,
            "20260101T000000Z-00000001",
            hbs_record::fixtures::export_v3_of_v2(include_str!(
                "../../../../fixtures/s7/stop/first-stop.csv"
            ))
            .into_bytes(),
            hbs_record::fixtures::export_v3_of_v2(include_str!(
                "../../../../fixtures/s7/stop/first-stop.xml"
            ))
            .into_bytes(),
        ),
        (
            &no_verdict,
            "20260101T000000Z-00000002",
            hbs_record::fixtures::export_v3_of_v2(include_str!(
                "../../../../fixtures/s7/export/no-verdict.csv"
            ))
            .into_bytes(),
            hbs_record::fixtures::export_v3_of_v2(include_str!(
                "../../../../fixtures/s7/export/no-verdict.xml"
            ))
            .into_bytes(),
        ),
    ] {
        let (mut v, view, services) = crate::support::open(cx);
        assert_eq!(
            reason(&mut v, &view, RecordAction::ExportCsv),
            Some("고른 기록 없음")
        );
        open_record(&mut v, &services, folder);
        for (action, extension, expected) in [
            (RecordAction::ExportCsv, "csv", csv),
            (RecordAction::ExportJunit, "xml", junit),
        ] {
            assert_eq!(reason(&mut v, &view, action), None);
            perform(&mut v, &view, action).unwrap_or_else(|e| panic!("{e}"));
            assert!(v.did_prompt_for_new_path());
            assert_eq!(reason(&mut v, &view, action), Some("기록을 내보내는 중"));
            let target = out.join(format!("{name}.{extension}"));
            let chosen = target.clone();
            let offered = root.clone();
            v.simulate_new_path_selection(move |directory| {
                assert_eq!(directory, offered.as_path());
                Some(chosen)
            });
            draw(&mut v);
            assert_eq!(
                fs::read(&target).unwrap_or_default(),
                expected,
                "{name} {extension}"
            );
            let format = if extension == "csv" {
                "CSV"
            } else {
                "JUnit XML"
            };
            assert_eq!(
                message(&mut v, &view),
                format!("내보냄 · {format} · {}", target.display())
            );
            assert_eq!(reason(&mut v, &view, action), None);
        }
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// Judgment 97 2: a file already at the chosen path is replaced only after the person says so;
/// a path inside the run folder and a folder that does not exist are refused with the path and
/// the cause, and nothing is written. Catches an export that overwrites without asking, a
/// cancelled replacement that writes, and a failure that says nothing of where or why.
#[gpui::test]
fn a_file_at_the_chosen_path_is_replaced_only_when_the_person_says_so(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-export-replace");
    let folder = run_folder(
        &root,
        "20260101T000000Z-00000001",
        fixtures::FIRST_STOP_RECORD,
        &[(fixtures::FIRST_STOP_INPUT_NAME, fixtures::FIRST_STOP_INPUT)],
    );
    let (mut v, view, services) = crate::support::open(cx);
    let (asked, _keep) = prompts(&mut v, &view);
    open_record(&mut v, &services, &folder);
    let target = root.join("있던 파일.csv");
    fs::write(&target, b"old").unwrap_or_else(|e| panic!("{e}"));
    let export_to = |v: &mut VisualTestContext, path: PathBuf| {
        perform(v, &view, RecordAction::ExportCsv).unwrap_or_else(|e| panic!("{e}"));
        v.simulate_new_path_selection(move |_| Some(path));
        draw(v);
    };
    for (choice, expected) in [
        (0, b"old".to_vec()),
        (
            1,
            hbs_record::fixtures::export_v3_of_v2(include_str!(
                "../../../../fixtures/s7/stop/first-stop.csv"
            ))
            .into_bytes(),
        ),
    ] {
        export_to(&mut v, target.clone());
        let prompt = asked
            .borrow_mut()
            .pop()
            .unwrap_or_else(|| panic!("no question before replacing the file"));
        assert!(prompt.id.starts_with("hbstudio.export-record.replace."));
        assert_eq!(prompt.spec.title(), "파일 바꾸기");
        assert_eq!(
            prompt.spec.detail(),
            Some(target.display().to_string().as_str())
        );
        assert_eq!(fs::read(&target).unwrap_or_default(), b"old");
        assert_eq!(
            reason(&mut v, &view, RecordAction::ExportCsv),
            Some("기록을 내보내는 중")
        );
        answer(&mut v, &view, &prompt.id, choice);
        assert_eq!(fs::read(&target).unwrap_or_default(), expected);
        assert_eq!(reason(&mut v, &view, RecordAction::ExportCsv), None);
    }
    let inside = folder.join("export.csv");
    export_to(&mut v, inside.clone());
    let said = message(&mut v, &view);
    assert!(
        said.starts_with(&format!("내보내기 실패 · {}", inside.display()))
            && said.contains("실행 기록 폴더"),
        "{said}"
    );
    assert!(!inside.exists());
    let missing = root.join("없는 폴더").join("기록.csv");
    export_to(&mut v, missing.clone());
    let said = message(&mut v, &view);
    assert!(
        said.starts_with(&format!(
            "내보내기 실패 · {} · 임시 파일 쓰기 · ",
            missing.display()
        )),
        "{said}"
    );
    assert!(asked.borrow().is_empty());
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// While a bench is connected (the host's guard) the export first says that the make-safe key
/// does nothing while the system path window is open, and opens the window only when the
/// person goes on; a window closed without a choice writes nothing. Catches an export that
/// opens the system window without the warning while a bench is connected.
#[gpui::test]
fn while_a_bench_is_connected_the_path_window_is_warned_of_first(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-export-guard");
    let folder = run_folder(
        &root,
        "20260101T000000Z-00000001",
        fixtures::FIRST_STOP_RECORD,
        &[(fixtures::FIRST_STOP_INPUT_NAME, fixtures::FIRST_STOP_INPUT)],
    );
    let (mut v, view, services) = crate::support::open(cx);
    let (asked, _keep) = prompts(&mut v, &view);
    v.update(|_, cx| view.update(cx, |r, _| r.set_path_guard(Rc::new(|_| true))));
    open_record(&mut v, &services, &folder);
    for choice in [0, 1] {
        perform(&mut v, &view, RecordAction::ExportJunit).unwrap_or_else(|e| panic!("{e}"));
        assert!(!v.did_prompt_for_new_path(), "the path window opened first");
        let prompt = asked
            .borrow_mut()
            .pop()
            .unwrap_or_else(|| panic!("no warning before the path window"));
        assert!(prompt.id.starts_with("hbstudio.export-record.path."));
        assert_eq!(prompt.spec.title(), "시스템 경로 창");
        assert_eq!(
            reason(&mut v, &view, RecordAction::ExportJunit),
            Some("기록을 내보내는 중")
        );
        answer(&mut v, &view, &prompt.id, choice);
        assert_eq!(v.did_prompt_for_new_path(), choice == 1);
    }
    v.simulate_new_path_selection(|_| None);
    draw(&mut v);
    assert_eq!(reason(&mut v, &view, RecordAction::ExportJunit), None);
    assert_eq!(
        fs::read_dir(&root).map(|d| d.count()).unwrap_or_default(),
        2,
        "only the run folder and its inputs"
    );
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// FR-UXB-35, judgment 97 5: the record walk goes one step back to the point a Step In left,
/// with the same position words, and back to its start; at the start both are off with
/// `기록 처음`, and so are their buttons. Catches a walk with no way back but choosing the
/// record again (before FX-RES).
#[gpui::test]
fn the_record_walk_steps_back_and_goes_to_its_start(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-walk-back");
    let folder = run_folder(
        &root,
        "20260101T000000Z-00000001",
        include_str!("../../../../fixtures/s2/runs/s3_cycle.run.jsonl"),
        &[],
    );
    let (mut v, view, services) = crate::support::open(cx);
    open_record(&mut v, &services, &folder);
    let point = |v: &mut VisualTestContext| {
        v.update(|_, cx| view.read(cx).frame().position.map(|p| p.number))
    };
    let start = point(&mut v);
    for action in [RecordAction::Start, RecordAction::StepBack] {
        assert_eq!(reason(&mut v, &view, action), Some("기록 처음"));
    }
    for selector in [
        "record-start-unavailable:쓸 수 없음(기록 처음)",
        "record-back-unavailable:쓸 수 없음(기록 처음)",
    ] {
        assert!(v.debug_bounds(selector).is_some(), "{selector}");
    }
    perform(&mut v, &view, RecordAction::StepIn).unwrap_or_else(|e| panic!("{e}"));
    let first = point(&mut v);
    let label = v.update(|_, cx| view.read(cx).frame().position);
    perform(&mut v, &view, RecordAction::StepIn).unwrap_or_else(|e| panic!("{e}"));
    perform(&mut v, &view, RecordAction::StepIn).unwrap_or_else(|e| panic!("{e}"));
    assert_ne!(point(&mut v), first);
    perform(&mut v, &view, RecordAction::StepBack).unwrap_or_else(|e| panic!("{e}"));
    perform(&mut v, &view, RecordAction::StepBack).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(point(&mut v), first);
    assert_eq!(v.update(|_, cx| view.read(cx).frame().position), label);
    perform(&mut v, &view, RecordAction::End).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(reason(&mut v, &view, RecordAction::StepBack), None);
    perform(&mut v, &view, RecordAction::Start).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(point(&mut v), start);
    assert_eq!(
        reason(&mut v, &view, RecordAction::Start),
        Some("기록 처음")
    );
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// FR-UXB-35, judgment 97 4: records marked in the history with Shift and the keys are counted
/// with their size; one confirmation deletes them, leaving out with why a folder that is not a
/// run's; the record the view has open is deleted with them and closed, as the deletion of one
/// record does (FX-UI2e, FX-RES request 3), and the marks and the confirmation say so; a record
/// that changed after it was inspected is not deleted and the answer says which and why. Catches
/// deleting records one at a time only (before FX-RES), a deletion of a folder that is not a
/// run's, the open record always left out (before FX-UI2e), and a failure that goes unsaid.
#[gpui::test]
fn marked_records_are_deleted_after_one_confirmation_that_counts_them(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-delete-marked");
    let a = run_folder(
        &root,
        "20260101T000000Z-00000001",
        fixtures::STOPPED_RECORD,
        &[],
    );
    let b = run_folder(
        &root,
        "20260101T000000Z-00000002",
        fixtures::SECOND_STOP_RECORD,
        &[],
    );
    let c = run_folder(
        &root,
        "20260101T000000Z-00000003",
        // The stopped run again as the run `00000003` (its id is written once in the record).
        &fixtures::STOPPED_RECORD.replace("00000001", "00000003"),
        &[],
    );
    let old = root.join("old");
    fs::create_dir_all(&old).unwrap_or_else(|e| panic!("{e}"));
    let (mut v, view, services) = crate::support::open(cx);
    let (asked, _keep) = prompts(&mut v, &view);
    v.update(|_, cx| {
        services
            .runs()
            .update(cx, |r, cx| r.read_history(&root, cx))
    })
    .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut v);
    // The history is the first tree: Home opens the first record, Shift+End marks them all.
    v.update(|w, cx| w.focus_next(cx));
    v.simulate_keystrokes("home");
    draw(&mut v);
    draw(&mut v);
    v.simulate_keystrokes("shift-end");
    draw(&mut v);
    let frame = v.update(|_, cx| view.read(cx).frame());
    assert_eq!(
        frame
            .marked
            .iter()
            .map(|f| f.to_path_buf())
            .collect::<Vec<_>>(),
        [a.clone(), b.clone(), c.clone(), old.clone()]
    );
    let marks = frame.marks.map(|m| m.to_string()).unwrap_or_default();
    assert!(
        marks.starts_with("고른 기록 4개 · 알 수 있는 크기 ")
            && marks.contains("바이트 · 크기 알 수 없음 1개")
            && marks.ends_with(" · 결과 보기가 연 기록도 지우고 닫음"),
        "{marks}"
    );
    assert_eq!(
        v.update(|_, cx| view.read(cx).removal_label()).as_ref(),
        "고른 기록 4개 삭제"
    );
    perform(&mut v, &view, RecordAction::Remove).unwrap_or_else(|e| panic!("{e}"));
    let prompt = asked
        .borrow_mut()
        .pop()
        .unwrap_or_else(|| panic!("no confirmation of the marked records"));
    assert!(prompt.id.starts_with("hbstudio.remove-records."));
    assert_eq!(
        prompt.spec.message(),
        "실행 기록 3개와 그 첨부를 삭제할까요?"
    );
    let detail = prompt.spec.detail().unwrap_or_default().to_owned();
    assert!(
        detail.starts_with("선택 당시 ")
            && detail.ends_with(&format!(
                "바이트 · 결과 보기가 연 기록도 지우고 닫음 · 빠짐 1개: {}: 실행 기록으로 나열되지 않은 폴더",
                old.display()
            )),
        "{detail}"
    );
    assert_eq!(prompt.spec.initial(), 0);
    // C changes after it was inspected: it is not deleted, and the answer says so.
    let mut record = fs::read(c.join("run.jsonl")).unwrap_or_default();
    record.extend_from_slice(b"\n");
    fs::write(c.join("run.jsonl"), record).unwrap_or_else(|e| panic!("{e}"));
    let notices = Rc::new(RefCell::new(Vec::new()));
    let sink = notices.clone();
    let _notices = v.update(|_, cx| {
        cx.subscribe(&view, move |_, e: &ResultsEvent, _| {
            let ResultsEvent::Notice(text) = e;
            sink.borrow_mut().push(text.korean.clone())
        })
    });
    answer(&mut v, &view, &prompt.id, 1);
    draw(&mut v);
    assert!(!a.exists() && !b.exists(), "A or B was not deleted");
    assert!(c.is_dir() && old.is_dir());
    let said = message(&mut v, &view);
    assert!(
        said.starts_with(&format!(
            "기록 2개 삭제함 · 결과 보기가 연 기록을 닫음 · 1개 삭제하지 못함: {}: ",
            c.display()
        )),
        "{said}"
    );
    assert!(v.update(|_, cx| view.read(cx).frame().shown).is_none());
    assert_eq!(notices.borrow().as_slice(), [said]);
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// Package UXR-TEST (`ux.md` 2.1.3 「행의 동작과 문맥 메뉴」, ACC-7.38): a history row's context
/// menu lists the record's choice, the three exports and the deletion, each off with the reason
/// its button gives; without a record shown the exports are off, with one they are on, and its
/// deletion item does what the button does (the same question or the same refusal) and deletes
/// nothing by itself.
/// Catches a menu item on while its button is off, an item with another action than its button,
/// and a deletion from the menu that skips the confirmation.
#[gpui::test]
fn a_history_rows_menu_holds_the_records_actions_with_their_buttons_reasons(
    cx: &mut TestAppContext,
) {
    let root = hbs_testkit::scratch_dir("results-history-menu");
    let pass = run_folder(
        &root,
        "20260101T000000Z-00000009",
        include_str!("../../../../fixtures/s1/runs/pass.run.jsonl"),
        &[],
    );
    let (mut v, view, services) = crate::support::open(cx);
    let labels = |v: &mut VisualTestContext| {
        v.update(|_, cx| {
            view.read(cx)
                .history_menu_labels()
                .into_iter()
                .map(|(label, off)| (label.to_string(), off.map(|o| o.to_string())))
                .collect::<Vec<_>>()
        })
    };
    let before = labels(&mut v);
    assert_eq!(before.len(), 5);
    assert_eq!(before[0], ("기록 고르기".to_owned(), None));
    for (row, action) in before[1..4].iter().zip([
        RecordAction::ExportJunit,
        RecordAction::ExportCsv,
        RecordAction::ExportLines,
    ]) {
        let button = reason(&mut v, &view, action)
            .map(|r| format!("쓸 수 없음({r})"))
            .unwrap_or_else(|| panic!("{action:?} is off without a record"));
        assert_eq!(row.1.as_deref(), Some(button.as_str()), "{action:?}");
    }
    // The history lists the record: its deletion is the history's (`Runs::select_removal`).
    v.update(|_, cx| {
        services
            .runs()
            .update(cx, |r, cx| r.read_history(&root, cx))
    })
    .unwrap_or_else(|e| panic!("{e:?}"));
    v.run_until_parked();
    open_record(&mut v, &services, &pass);
    let after = labels(&mut v);
    assert!(
        after[1..4].iter().all(|(_, off)| off.is_none()),
        "{after:?}"
    );
    let removal = reason(&mut v, &view, RecordAction::Remove).map(|r| format!("쓸 수 없음({r})"));
    assert_eq!(after[4].1, removal, "{after:?}");
    // The menu's deletion is the button's: the same question or the same refusal, and nothing
    // deleted by itself.
    let (asked, _watch) = prompts(&mut v, &view);
    v.update(|_, cx| view.update(cx, |r, cx| r.history_menu_chosen(4, cx)));
    v.run_until_parked();
    draw(&mut v);
    let by_menu = (asked.borrow().len(), message(&mut v, &view));
    asked.borrow_mut().clear();
    if by_menu.0 == 0 {
        let _ = perform(&mut v, &view, RecordAction::Remove);
        v.run_until_parked();
        draw(&mut v);
        let by_button = (asked.borrow().len(), message(&mut v, &view));
        assert_eq!(by_menu, by_button);
    }
    assert!(pass.exists(), "nothing deleted before the answer");
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// Package UXR-FIN2 (contract tidy UXR-C3 6, a branch with no test): with a record of the
/// history open, a history row's menu item 「삭제」 asks the deletion's confirmation, the one
/// question the button asks, and deletes nothing by itself; `취소` keeps the record. Catches a
/// menu deletion that ends in a refusal or a notice instead of the question, and one that
/// deletes before the answer.
#[gpui::test]
fn a_history_rows_menu_deletion_asks_the_confirmation(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-history-menu-delete");
    let pass = super::fx_ui2e::record_folder(&root, "00000001", fixtures::STOPPED_RECORD);
    let (mut v, view, services) = crate::support::open(cx);
    v.update(|_, cx| {
        services
            .runs()
            .update(cx, |r, cx| r.read_history(&root, cx))
    })
    .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut v);
    open_record(&mut v, &services, &pass);
    let labels = v.update(|_, cx| view.read(cx).history_menu_labels());
    assert_eq!(labels[4].1, None, "the deletion is on: {labels:?}");
    let (asked, _watch) = prompts(&mut v, &view);
    v.update(|_, cx| view.update(cx, |r, cx| r.history_menu_chosen(4, cx)));
    v.run_until_parked();
    draw(&mut v);
    let prompt = asked.borrow_mut().pop().unwrap_or_else(|| {
        panic!(
            "the menu's deletion asked no confirmation: {}",
            message(&mut v, &view)
        )
    });
    assert!(asked.borrow().is_empty(), "one question");
    assert!(pass.exists(), "nothing deleted before the answer");
    let cancel = prompt.spec.cancel();
    answer(&mut v, &view, &prompt.id, cancel);
    v.run_until_parked();
    assert!(pass.exists(), "취소 keeps the record");
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
