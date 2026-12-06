//! FX-UI3 (FR judgment 96): the results view's part of the requests of FX-END (2), FX-ENG5 (2)
//! and FX-MRG2 (1, the reading side).
//!
//! - A test an end without a line of its own cut is `중단(<끝>)`, and each end of the record, the
//!   first and one after it, is a row as a stop's is, after the cause rows: FX-END's reference
//!   `fixtures/s7/ends/make-safe.run.jsonl` and the hand record of an end after a stop, opened
//!   from their run folders.
//! - A header of record version 3 says what each input path is, and a row links to the file its
//!   kind names; a record without the member keeps the rule of FX-MRG2.
use super::fx_ui2e::{all_rows, has, open_record, record_folder};
use super::*;
use hbs_record::PathKind;

/// Acceptance 1, FX-END's reference: the test the "make safe" cut is `중단(안전 상태로)` and the
/// end's own row says where it found the run and when, in both languages. Catches the bare `중단`
/// of before FX-UI3 and the record's `run_end` line left out of the rows.
#[gpui::test]
fn the_make_safe_that_cut_the_test_is_its_reason_and_has_its_row(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-make-safe");
    let folder = record_folder(&root, "00000001", fixtures::MAKE_SAFE_RECORD);
    for (lang, expected) in [
        (
            hbs_ui::UiLanguage::Korean,
            [
                "시뮬레이션 실행 · 중단(안전 상태로) · Output switches without a check",
                "안전 상태로 · no_verdict.hbt · 7줄 · 기록 · 0 ns · 가상",
            ],
        ),
        (
            hbs_ui::UiLanguage::English,
            [
                "Simulation run · Aborted (Make safe) · Output switches without a check",
                "Make safe · no_verdict.hbt · line 7 · Record · 0 ns · Virtual",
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

/// Acceptance 1, an end after the first: the stop stays the cut test's reason, and the later
/// "make safe" in the teardown has its row after the stop's. Catches a later end dropped from the
/// rows (only the first end shown) and a row of it before the stop's.
#[gpui::test]
fn an_end_after_the_first_has_its_row_after_the_stops(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-later-end");
    let folder = record_folder(&root, "00000006", fixtures::LATER_END_RECORD);
    for (lang, [cut, stop, end]) in [
        (
            hbs_ui::UiLanguage::Korean,
            [
                "시뮬레이션 실행 · 중단(정지) · Power on",
                "정지 · two.hbt · 12줄 · 기록 · 5 ns · 가상",
                "안전 상태로 · two.hbt · 15줄 · 기록 · 7 ns · 가상",
            ],
        ),
        (
            hbs_ui::UiLanguage::English,
            [
                "Simulation run · Aborted (Stop) · Power on",
                "Stop · two.hbt · line 12 · Record · 5 ns · Virtual",
                "Make safe · two.hbt · line 15 · Record · 7 ns · Virtual",
            ],
        ),
    ] {
        let (mut v, view, services) = crate::support::open_in(cx, lang);
        open_record(&mut v, &services, &folder);
        let rows = all_rows(&mut v, &view);
        let at = |wanted: &str| rows.iter().position(|row| row == wanted);
        assert!(at(cut).is_some(), "{lang:?} {cut}: {rows:#?}");
        assert!(
            at(stop).is_some() && at(stop) < at(end),
            "{lang:?}: {rows:#?}"
        );
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

const OLD: &str = "제목\r\n준비\r\n한글 검사\r\n끝\r\n";

/// The hand pass record as a record of version `version` whose header writes its test input as
/// `written`, with the path kind `kind` on it (and none on the other inputs), and the bytes
/// [`OLD`].
fn marked_as(version: u32, written: &str, kind: Option<PathKind>) -> RunResults {
    let p = fixtures::pass_results();
    let step = &p.result().tests[0].step;
    let mut h = p.header().clone();
    h.record = version;
    let at = h
        .inputs
        .iter()
        .position(|i| i.input == step.input)
        .unwrap_or_else(|| panic!("hand record does not declare its test input"));
    h.inputs[at].path = written.into();
    if kind.is_some() {
        h.path_kinds = vec![None; h.inputs.len()];
        h.path_kinds[at] = kind;
    }
    let old = TextDocument::parse(OLD.as_bytes()).unwrap_or_else(|e| panic!("{e:?}"));
    RunResults::new(
        Arc::new(h),
        Arc::new(p.result().clone()),
        RecordedDetails::default(),
        Arc::from([]),
        Arc::from([StoredText {
            digest: step.input.clone(),
            text: Ok(Arc::new(old)),
        }]),
    )
}

/// Acceptance 2: a record of version 3 marks each input path. `from_root` links to the open file
/// under the record's project; `as_received` text of the same form is the text the run received
/// and names no file here (Enter says the path is relative); an `as_received` absolute path links
/// as written. A version 2 record without the member keeps FX-MRG2's rule and links to the file
/// under the project. Catches a view that reads `as_received` text as from the root (a record and
/// a document of another file side by side) and one that loses the rule before the member.
#[gpui::test]
fn a_version_3_path_links_by_its_kind_and_a_version_2_path_by_the_rule_before(
    cx: &mut TestAppContext,
) {
    let root = hbs_testkit::scratch_dir("results-path-kinds");
    let file = root.join("tests").join("boot.hbt");
    fs::create_dir_all(root.join("tests")).unwrap_or_else(|e| panic!("{e}"));
    fs::write(&file, OLD).unwrap_or_else(|e| panic!("{e}"));
    let absolute = file.to_string_lossy().into_owned();
    let elsewhere = root.join("elsewhere");
    let (mut v, view, svc) = crate::support::open(cx);
    let probe = Probe::new(svc.navigator(), &mut v);
    v.update(|_, cx| svc.documents().update(cx, |d, cx| d.open(&file, cx)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut v);
    let cases = [
        (
            fixtures::in_project(
                marked_as(3, "tests/boot.hbt", Some(PathKind::FromRoot)),
                &root,
            ),
            true,
        ),
        (
            fixtures::in_project(
                marked_as(3, "tests/boot.hbt", Some(PathKind::AsReceived)),
                &root,
            ),
            false,
        ),
        (
            fixtures::in_project(
                marked_as(3, &absolute, Some(PathKind::AsReceived)),
                &elsewhere,
            ),
            true,
        ),
        (
            fixtures::in_project(marked_as(2, "tests/boot.hbt", None), &root),
            true,
        ),
    ];
    for (record, links) in cases {
        let kinds = record.header().path_kinds.clone();
        show(&mut v, &view, record);
        let shown = v.update(|_, cx| view.read(cx).frame().shown);
        let row = shown.unwrap_or_else(|| panic!("no record shown")).rows[0].clone();
        let asked = v.update(|w, cx| view.update(cx, |r, cx| r.go_to(0, w, cx)));
        let asked = asked.map_err(|e| e.text_in(hbs_ui::UiLanguage::Korean));
        if links {
            assert!(matches!(row.link, LinkState::Same(_)), "{kinds:?}: {row:?}");
            assert_eq!(asked, Ok(()), "{kinds:?}");
            let request = probe
                .requests
                .borrow()
                .last()
                .cloned()
                .unwrap_or_else(|| panic!("Enter asked for no line"));
            assert_eq!(request.path.as_os_str(), file.as_os_str(), "{kinds:?}");
        } else {
            assert_eq!(row.link, LinkState::NotOpen, "{kinds:?}");
            assert_eq!(
                asked,
                Err("쓸 수 없음(기록의 입력 경로가 절대 경로가 아님)".to_owned())
            );
        }
    }
    assert_eq!(probe.requests.borrow().len(), 3);
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// FX-UI2e request 3: the English of [이전 실패] and [다음 실패] is `Previous failure row` and
/// `Next failure row`, not the words of the reason `앞의 실패` (`Previous failure`); the Korean
/// stays. Catches the buttons of before FX-UI3, whose English was the reason's words.
#[gpui::test]
fn the_failure_buttons_are_not_the_words_of_a_reason(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-failure-buttons");
    let folder = record_folder(&root, "00000001", fixtures::MAKE_SAFE_RECORD);
    for lang in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
        let shown = ["record-previous-failure-icon", "record-next-failure-icon"];
        let hidden = ["record-previous-failure-label", "record-next-failure-label"];
        let (mut v, _view, services) = crate::support::open_in(cx, lang);
        open_record(&mut v, &services, &folder);
        for selector in shown {
            assert!(v.debug_bounds(selector).is_some(), "{lang:?}: {selector}");
        }
        for selector in hidden {
            assert!(v.debug_bounds(selector).is_none(), "{lang:?}: {selector}");
        }
        let next = v.debug_bounds("record-next-failure-icon").unwrap();
        let export = v.debug_bounds("results-export").unwrap();
        // The walk's buttons left the header for the walk band under it (review L10): the
        // header's one separator parts the failure buttons from the export, and the band holds
        // the walk.
        let start = v.debug_bounds("record-start-icon").unwrap();
        let band = v.debug_bounds("results-walk-band").unwrap();
        assert!(
            band.contains(&start.center()),
            "{lang:?}: the walk in its band"
        );
        assert!(v.debug_bounds("results-before-playback").is_none());
        {
            let (selector, left, right) = ("results-before-export", next, export);
            let rule = v.debug_bounds(selector).expect("visible toolbar separator");
            assert_eq!(rule.size.width, gpui::px(1.));
            assert!(
                rule.left() - left.right() >= gpui::px(3.),
                "{lang:?}: {selector} left"
            );
            assert!(
                right.left() - rule.right() >= gpui::px(3.),
                "{lang:?}: {selector} right"
            );
        }
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
