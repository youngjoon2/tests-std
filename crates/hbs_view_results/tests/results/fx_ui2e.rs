//! FX-UI2e (judgment 96; FX-UI2d requests 1 and 2, FX-ENG4 request 3, FX-RES requests 2 and 3,
//! FX-DOC1 6e): what the records of version 2 hold, in the words of both languages. The hand
//! records of `hbs_runs::fixtures` are put in run folders and opened from disk: every end that
//! leaves a test unrun, the line a person's stop cut, the three sources of a `let`, FX-ENG4's
//! lost port and a refusal of preflight. Then the record walk at a `let`, and the deletion of
//! marked records that holds the open one.
use super::*;
use hbs_view_results::{RecordAction, RemovalPrompt};

/// The run folder `<root>\20260101T000000Z-<run>` with the hand record `record`.
pub(super) fn record_folder(root: &Path, run: &str, record: &str) -> std::path::PathBuf {
    let folder = root.join(format!("20260101T000000Z-{run}"));
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    fs::write(folder.join("run.jsonl"), record).unwrap_or_else(|e| panic!("{e}"));
    folder
}

/// Opens the record of `folder` as choosing it in the history does.
pub(super) fn open_record(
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

/// Every row of the shown record, in order, built or not: the rows tree draws only what fits, so
/// the rows are paged through to read them all. With no record shown, the view's message.
pub(super) fn all_rows(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>) -> Vec<String> {
    if v.update(|_, cx| view.read(cx).frame().shown).is_none() {
        let message = v.update(|_, cx| view.read(cx).frame().message);
        panic!("no record shown: {message:?}");
    }
    let mut labels = panel_rows(v, view, true);
    labels.extend(panel_rows(v, view, false));
    labels
}
pub(super) fn panel_rows(
    v: &mut VisualTestContext,
    view: &gpui::Entity<ResultsView>,
    details: bool,
) -> Vec<String> {
    v.update(|w, cx| {
        let r = view.read(cx);
        if details {
            r.detail_focus_handle(cx)
        } else {
            r.focus_handle(cx)
        }
        .focus(w, cx)
    });
    v.simulate_keystrokes("home");
    draw(v);
    let mut rows: Vec<(usize, String)> = Vec::new();
    let mut stalled = 0;
    for _ in 0..100 {
        let before = rows.len();
        let drawn = v.update(|_, cx| {
            let f = view.read(cx).frame();
            if details {
                f.detail_rows
            } else {
                f.visible_rows
            }
        });
        for row in drawn.iter() {
            if !rows.iter().any(|(index, _)| *index == row.index) {
                rows.push((
                    row.index,
                    if details
                        || row
                            .detail
                            .as_deref()
                            .is_some_and(|d| d.starts_with("line ") || d.ends_with('줄'))
                    {
                        row.label.as_deref().unwrap_or_default().to_owned()
                    } else {
                        v.update(|_, cx| view.read(cx).record_tooltip(row.index))
                            .or_else(|| row.label.clone())
                            .unwrap_or_default()
                            .to_string()
                    },
                ));
            }
        }
        stalled = if rows.len() == before { stalled + 1 } else { 0 };
        if stalled >= 3 {
            break;
        }
        v.simulate_keystrokes("pagedown");
        draw(v);
        draw(v);
    }
    rows.sort_by_key(|(index, _)| *index);
    rows.into_iter().map(|(_, label)| label).collect()
}

pub(super) fn has(rows: &[String], wanted: &str) -> bool {
    rows.iter().any(|row| row == wanted)
}

/// Acceptance 1 (the results view): every end leaves its test `미평가(<끝>)` in the words of
/// `hbs_cli.md` 7.6, the line a person's stop cut is `미평가(정지)`, and each `let` row says what
/// its value came from: the reading, the code command and its output, the copied name, and no
/// origin for a copy that holds none. Both languages. Catches the reasons FX-ENG4 added shown as
/// `이 버전이 모르는 값 <철자>` (before FX-UI2e), `stopped` shown so on a verdict line (FX-UI2d
/// request 1), `let` lines missing from the results, and an origin made up for a copy.
#[gpui::test]
fn every_end_and_every_let_source_reads_in_both_languages(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-ends");
    let folder = record_folder(&root, "00000004", fixtures::ENDS_RECORD);
    let ko_ends = [
        "정지",
        "안전 상태로",
        "제어 상실",
        "포트 상실",
        "유휴 한계 만료",
        "일시 정지 한계 만료",
        "안전 계획 저장 안 됨",
        "절전",
        "신원 불일치",
        "실행 오류",
    ];
    let en_ends = [
        "Stop",
        "Make safe",
        "Control lost",
        "Port lost",
        "Idle limit expired",
        "Pause limit expired",
        "Safety plan not stored",
        "Suspend",
        "Identity mismatch",
        "Run error",
    ];
    for (lang, ends, fixed) in [
        (
            hbs_ui::UiLanguage::Korean,
            ko_ends,
            [
                "시뮬레이션 실행 · 중단(정지) · Power on",
                "시뮬레이션 실행 · 미평가(정지) · 17줄",
                "let v · 읽기 main.voltage · 값 12 V · 출처 측정 · 기록 · 사건 2 · 시뮬레이션 · 측정 · 0..0 ns · 가상",
                "let s · 코드 명령 demo.spin_sample@1 · 출력 speed · 값 7 · 출처 응답 확인 · 기록 · 사건 3 · 시뮬레이션 · 측정 · 3..5 ns · 가상",
                "let w · 이름 복사 $s · 값 7 · 출처 응답 확인 · 기록 · 사건 4 · 시뮬레이션",
                "let l · 이름 복사 $level · 값 2 · 출처 없음 · 기록 · 사건 5 · 시뮬레이션",
            ],
        ),
        (
            hbs_ui::UiLanguage::English,
            en_ends,
            [
                "Simulation run · Aborted (Stop) · Power on",
                "Simulation run · Not evaluated (Stop) · line 17",
                "let v · Reading main.voltage · Value 12 V · Origin Measurement · Record · event 2 · Simulation · Measurement · 0..0 ns · Virtual",
                "let s · Code command demo.spin_sample@1 · Output speed · Value 7 · Origin Acknowledged · Record · event 3 · Simulation · Measurement · 3..5 ns · Virtual",
                "let w · Name copy $s · Value 7 · Origin Acknowledged · Record · event 4 · Simulation",
                "let l · Name copy $level · Value 2 · No origin · Record · event 5 · Simulation",
            ],
        ),
    ] {
        let (mut v, view, services) = crate::support::open_in(cx, lang);
        open_record(&mut v, &services, &folder);
        let rows = all_rows(&mut v, &view);
        for line in fixed {
            assert!(has(&rows, line), "{lang:?} {line}: {rows:#?}");
        }
        let (stage, verdict) = match lang {
            hbs_ui::UiLanguage::Korean => ("시뮬레이션 실행", "미평가"),
            hbs_ui::UiLanguage::English => ("Simulation run", "Not evaluated"),
        };
        for (k, end) in ends.iter().enumerate() {
            let line = match lang {
                hbs_ui::UiLanguage::Korean => {
                    format!("{stage} · {verdict}({end}) · Test {}", k + 2)
                }
                hbs_ui::UiLanguage::English => {
                    format!("{stage} · {verdict} ({end}) · Test {}", k + 2)
                }
            };
            assert!(has(&rows, &line), "{lang:?} {line}: {rows:#?}");
        }
        let unknown = match lang {
            hbs_ui::UiLanguage::Korean => "이 버전이 모르는 값",
            hbs_ui::UiLanguage::English => "Value unknown to this version",
        };
        assert!(
            rows.iter().all(|row| !row.contains(unknown)),
            "{lang:?}: {rows:#?}"
        );
        // The `let` rows are under their test, after its lines; each names its file and line.
        let shown = v.update(|_, cx| view.read(cx).frame().shown);
        let shown = shown.unwrap_or_else(|| panic!("{lang:?}: the record was not shown"));
        assert_eq!(shown.unrun.len(), 10);
        let at = |wanted: &str| rows.iter().position(|row| row.starts_with(wanted));
        let unrun = rows.iter().position(|row| row.ends_with(" · Test 2"));
        assert!(
            at(fixed[1]) < at("let v") && at("let l") < unrun,
            "{rows:#?}"
        );
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// Acceptance 1 (FX-ENG4's reference): the lost port's record shows the cut test as an error and
/// the next test unrun for the lost port. Catches `미평가(이 버전이 모르는 값 port_lost)`.
#[gpui::test]
fn the_lost_port_leaves_its_test_unrun_for_the_lost_port(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-port-lost");
    let folder = record_folder(&root, "00000001", fixtures::PORT_LOST_RECORD);
    for (lang, expected) in [
        (
            hbs_ui::UiLanguage::Korean,
            [
                "시뮬레이션 실행 · 오류 · Power on draws nominal current",
                "시뮬레이션 실행 · 미평가(포트 상실) · Output is off between tests",
            ],
        ),
        (
            hbs_ui::UiLanguage::English,
            [
                "Simulation run · Error · Power on draws nominal current",
                "Simulation run · Not evaluated (Port lost) · Output is off between tests",
            ],
        ),
    ] {
        let (mut v, view, services) = crate::support::open_in(cx, lang);
        open_record(&mut v, &services, &folder);
        let rows = all_rows(&mut v, &view);
        for line in expected {
            assert!(has(&rows, line), "{lang:?} {line}: {rows:#?}");
        }
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// Acceptance 4: a refusal of preflight is in ux 3's fixed words with its spelling; a spelling
/// this version knows that ux 3 has no word for is its spelling alone, as `hbs run` writes it
/// (FX-UI3, FR judgment 96 on the FX-CLI5 request 4; before it was `이 버전이 모르는 값
/// image-missing`, which this version knows). Catches the bare spelling of before FX-UI2e
/// (`사전 점검 · cannot-simulate · main`), a word made up for `image-missing`, and a known
/// spelling said to be unknown to this version.
#[gpui::test]
fn a_preflight_refusal_shows_the_fixed_words_and_the_spelling(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-preflight");
    let folder = record_folder(&root, "00000005", fixtures::PREFLIGHT_REFUSED_RECORD);
    for (lang, expected) in [
        (
            hbs_ui::UiLanguage::Korean,
            [
                "사전 점검 · DUT 모델 없음 · dut-model-missing · board_a",
                "사전 점검 · 시뮬레이션할 수 없음 · cannot-simulate · main",
                "사전 점검 · image-missing · app",
            ],
        ),
        (
            hbs_ui::UiLanguage::English,
            [
                "Preflight · No DUT model · dut-model-missing · board_a",
                "Preflight · Cannot simulate · cannot-simulate · main",
                "Preflight · image-missing · app",
            ],
        ),
    ] {
        let (mut v, view, services) = crate::support::open_in(cx, lang);
        open_record(&mut v, &services, &folder);
        let rows = all_rows(&mut v, &view);
        for line in expected {
            assert!(has(&rows, line), "{lang:?} {line}: {rows:#?}");
        }
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// Judgment 2 (the record walk): at a `let` line the walk's position line says what the value
/// came from, the words of the row. Catches a walk that stands on the `let` line and says only
/// its event number and frames.
#[gpui::test]
fn the_record_walk_at_a_let_names_its_source(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-walk-let");
    let folder = record_folder(&root, "00000004", fixtures::ENDS_RECORD);
    let (mut v, view, services) = crate::support::open(cx);
    open_record(&mut v, &services, &folder);
    let start = v.update(|_, cx| view.read(cx).frame().position_words);
    assert!(
        start.as_deref().is_some_and(|s| !s.contains(" · let ")),
        "{start:?}"
    );
    for (number, words) in [
        (
            2,
            "let v · 읽기 main.voltage · 값 12 V · 출처 측정 · 기록 · 사건 2 · 시뮬레이션 · 측정 · 0..0 ns · 가상",
        ),
        (
            3,
            "let s · 코드 명령 demo.spin_sample@1 · 출력 speed · 값 7 · 출처 응답 확인 · 기록 · 사건 3 · 시뮬레이션 · 측정 · 3..5 ns · 가상",
        ),
        (
            4,
            "let w · 이름 복사 $s · 값 7 · 출처 응답 확인 · 기록 · 사건 4 · 시뮬레이션",
        ),
        (
            5,
            "let l · 이름 복사 $level · 값 2 · 출처 없음 · 기록 · 사건 5 · 시뮬레이션",
        ),
    ] {
        v.update(|_, cx| view.update(cx, |r, cx| r.perform(RecordAction::StepIn, cx)))
            .unwrap_or_else(|e| panic!("{e:?}"));
        draw(&mut v);
        let frame = v.update(|_, cx| view.read(cx).frame());
        assert_eq!(frame.position.map(|p| p.number), Some(number));
        let said = frame
            .position_words
            .map(|w| w.to_string())
            .unwrap_or_default();
        assert!(
            said.starts_with(&format!("기록 · 시뮬레이션 · 사건 {number} · "))
                && said.ends_with(&format!(" · Power on · {words}")),
            "{said}"
        );
    }
    // Past the `let` lines: the verdict line, no `let` words.
    v.update(|_, cx| view.update(cx, |r, cx| r.perform(RecordAction::StepIn, cx)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut v);
    let said = v.update(|_, cx| view.read(cx).frame().position_words);
    assert!(
        said.as_deref().is_some_and(|s| !s.contains(" · let ")),
        "{said:?}"
    );
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// Acceptance 3 (FX-RES request 3): marked records that hold the one the view has open are
/// deleted with it after one confirmation that says so, and the view closes it, as the deletion
/// of the one selected record does. Catches the open record always left out (before FX-UI2e) and
/// a view that keeps showing a deleted record.
#[gpui::test]
fn deleting_marked_records_with_the_open_one_deletes_and_closes_it(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-delete-open");
    let a = record_folder(&root, "00000001", fixtures::STOPPED_RECORD);
    let b = record_folder(&root, "00000002", fixtures::SECOND_STOP_RECORD);
    let (mut v, view, services) = crate::support::open(cx);
    let asked = Rc::new(RefCell::new(Vec::new()));
    let sink = asked.clone();
    let _keep = v.update(|_, cx| {
        cx.subscribe(&view, move |_, prompt: &RemovalPrompt, _| {
            sink.borrow_mut().push(prompt.clone())
        })
    });
    v.update(|_, cx| {
        services
            .runs()
            .update(cx, |r, cx| r.read_history(&root, cx))
    })
    .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut v);
    // Home opens A; Shift+End marks A and B.
    v.update(|w, cx| w.focus_next(cx));
    v.simulate_keystrokes("home");
    draw(&mut v);
    draw(&mut v);
    assert!(v.update(|_, cx| view.read(cx).frame().shown).is_some());
    v.simulate_keystrokes("shift-end");
    draw(&mut v);
    let marks = v
        .update(|_, cx| view.read(cx).frame().marks)
        .map(|m| m.to_string())
        .unwrap_or_default();
    assert!(
        marks.starts_with("고른 기록 2개 · ")
            && marks.ends_with(" · 결과 보기가 연 기록도 지우고 닫음"),
        "{marks}"
    );
    v.update(|_, cx| view.update(cx, |r, cx| r.perform(RecordAction::Remove, cx)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut v);
    let prompt = asked
        .borrow_mut()
        .pop()
        .unwrap_or_else(|| panic!("no confirmation of the marked records"));
    assert_eq!(
        prompt.spec.message(),
        "실행 기록 2개와 그 첨부를 삭제할까요?"
    );
    let detail = prompt.spec.detail().unwrap_or_default().to_owned();
    assert!(
        detail.starts_with("선택 당시 ")
            && detail.ends_with("바이트 · 결과 보기가 연 기록도 지우고 닫음"),
        "{detail}"
    );
    let taken = v.update(|_, cx| view.update(cx, |r, cx| r.removal_answer(&prompt.id, 1, cx)));
    assert!(taken);
    draw(&mut v);
    draw(&mut v);
    assert!(!a.exists() && !b.exists());
    let frame = v.update(|_, cx| view.read(cx).frame());
    assert!(frame.shown.is_none(), "the deleted record is still shown");
    assert!(frame.position.is_none());
    assert_eq!(
        frame.message.map(|m| m.to_string()).as_deref(),
        Some("기록 2개 삭제함 · 결과 보기가 연 기록을 닫음")
    );
    assert_eq!(
        v.update(|_, cx| view
            .read(cx)
            .action_reason(RecordAction::ExportCsv)
            .map(|r| r.korean)),
        Some("고른 기록 없음")
    );
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
