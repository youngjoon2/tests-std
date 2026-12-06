//! FX-UI2d (judgment 96, D-1; FX-STOP's request 3): the run panel shows the end of a run a
//! person stopped with the facts its record holds, as the results view does. The records are
//! the hand records of version 2 of `hbs_runs::fixtures`, read as the model reads a finished
//! run's folder.
use super::*;
use hbs_ui::UiLanguage::{English, Korean};

/// The run folder `<scratch>\20260101T000000Z-<run>` with `record`, and the record as read.
fn read(name: &str, run: &str, record: &str) -> (PathBuf, Arc<hbs_runs::RunResults>) {
    let scratch = hbs_testkit::scratch_dir(name);
    let folder = scratch.join(format!("20260101T000000Z-{run}"));
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    fs::write(folder.join("run.jsonl"), record).unwrap_or_else(|e| panic!("{e}"));
    let results = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    (folder, results)
}

fn drawn(v: &mut VisualTestContext, selector: &str) -> bool {
    let selector: &'static str = Box::leak(selector.to_owned().into_boxed_str());
    v.debug_bounds(selector).is_some()
}

/// Acceptance (D-1): the panel's end of the first stop's run, in both languages. Catches an
/// end that says only `정지 완료` (before FX-UI2d): the cut test without its stop, the unrun
/// test, the node error and the stops were not shown.
#[gpui::test]
fn a_stopped_run_ends_with_its_cut_and_unrun_tests_its_node_error_and_its_stops(
    cx: &mut TestAppContext,
) {
    let (folder, results) = read("run-panel-stopped", "00000001", fixtures::STOPPED_RECORD);
    for (lang, expected) in [
        (
            Korean,
            [
                "status:triangle-alert.svg:정지 완료",
                "status:triangle-alert.svg:중단(정지) · Power on",
                "status:info.svg:미평가(정지) · Output is off",
                "status:circle-x.svg:노드 오류 · two.hbt · 15줄 · teardown · teardown_expired",
                "status:triangle-alert.svg:정지 · two.hbt · 12줄",
                "status:triangle-alert.svg:두 번째 정지 · 위치 없음",
            ],
        ),
        (
            English,
            [
                "status:triangle-alert.svg:Stopped",
                "status:triangle-alert.svg:Aborted (Stop) · Power on",
                "status:info.svg:Not evaluated (Stop) · Output is off",
                "status:circle-x.svg:Node error · two.hbt · line 15 · teardown · teardown_expired",
                "status:triangle-alert.svg:Stop · two.hbt · line 12",
                "status:triangle-alert.svg:Second stop · No position",
            ],
        ),
    ] {
        let (mut v, panel, s) = crate::support::open(cx, |_, s, a, w, c| {
            a.update(c, |a, c| a.set_language(lang, c));
            create_run_panel(s, a, 0, w, c)
        });
        v.update(|_, cx| {
            panel.update(cx, |p, cx| p.select_tab(hbs_view_run::PanelTab::Output, cx))
        });
        let snapshot = fixtures::stopped(&folder, results.clone());
        v.update(|_, cx| {
            s.runs()
                .update(cx, |r, cx| fixtures::publish(r, snapshot, cx))
        });
        draw(&mut v);
        for selector in expected {
            assert!(drawn(&mut v, selector), "{lang:?} {selector}");
        }
        let facts = v.update(|_, cx| panel.read(cx).end_facts());
        assert_eq!(facts.len(), 5, "{lang:?} {facts:?}");
    }
    let (second_folder, second) = read(
        "run-panel-second-stop-end",
        "00000002",
        fixtures::SECOND_STOP_RECORD,
    );
    let (mut v, panel, s) =
        crate::support::open(cx, |_, s, a, w, c| create_run_panel(s, a, 0, w, c));
    v.update(|_, cx| panel.update(cx, |p, cx| p.select_tab(hbs_view_run::PanelTab::Output, cx)));
    let snapshot = fixtures::stopped(&second_folder, second);
    v.update(|_, cx| {
        s.runs()
            .update(cx, |r, cx| fixtures::publish(r, snapshot, cx))
    });
    draw(&mut v);
    assert!(drawn(
        &mut v,
        "status:triangle-alert.svg:중단(두 번째 정지) · Power on"
    ));
    assert!(drawn(
        &mut v,
        "status:triangle-alert.svg:두 번째 정지 · two.hbt · 12줄"
    ));
    for folder in [folder, second_folder] {
        let scratch = folder.parent().unwrap_or_else(|| panic!("scratch folder"));
        fs::remove_dir_all(scratch).unwrap_or_else(|e| panic!("{e}"));
    }
}

/// The panel's rows are not a virtual list: of many unrun tests it shows the first
/// `END_FACTS_MAX` and counts the rest, which the results hold. Catches an end that draws every
/// unrun test of a long file, and one that drops the rest without saying so.
#[gpui::test]
fn many_unrun_tests_are_counted_beyond_the_panels_bound(cx: &mut TestAppContext) {
    let (folder, results) = read("run-panel-many-unrun", "00000001", fixtures::STOPPED_RECORD);
    let mut result = results.result().clone();
    let first = result.not_run[0].clone();
    for k in 3..=12 {
        let mut test = first.clone();
        test.title = format!("Test {k}");
        test.step.line = 10 * k;
        result.not_run.push(test);
    }
    assert_eq!(result.not_run.len(), hbs_view_run::END_FACTS_MAX + 3);
    let many = Arc::new(hbs_runs::RunResults::new(
        Arc::new(results.header().clone()),
        Arc::new(result),
        hbs_runs::RecordedDetails::default(),
        Arc::from([]),
        Arc::from([]),
    ));
    let (mut v, panel, s) =
        crate::support::open(cx, |_, s, a, w, c| create_run_panel(s, a, 0, w, c));
    v.update(|_, cx| panel.update(cx, |p, cx| p.select_tab(hbs_view_run::PanelTab::Output, cx)));
    let snapshot = fixtures::stopped(&folder, many);
    v.update(|_, cx| {
        s.runs()
            .update(cx, |r, cx| fixtures::publish(r, snapshot, cx))
    });
    draw(&mut v);
    let facts = v.update(|_, cx| panel.read(cx).end_facts());
    let unrun: Vec<_> = facts
        .iter()
        .filter(|(text, _)| text.starts_with("미평가(정지)"))
        .collect();
    assert_eq!(unrun.len(), hbs_view_run::END_FACTS_MAX);
    assert!(drawn(&mut v, "status:info.svg:미평가(정지) · Test 9"));
    assert!(!drawn(&mut v, "status:info.svg:미평가(정지) · Test 10"));
    assert!(drawn(&mut v, "status:info.svg:외 3건 · 결과에 있음"));
    let scratch = folder.parent().unwrap_or_else(|| panic!("scratch folder"));
    fs::remove_dir_all(scratch).unwrap_or_else(|e| panic!("{e}"));
}

/// Package UXR-RUN (contract change UXR-C2, `ux.md` 7; before, BB3-FIX-REST's Output tab): the
/// record's end facts stand in the left summary column under the verdicts, whichever tab the
/// right side shows (Output, then Inspect), and a low panel scrolls them with the kit's bar
/// inside that column. Catches facts left in the Output tab only (hidden behind Inspect) and a
/// summary that grows past the panel without a bar.
#[gpui::test]
fn the_end_facts_stand_in_the_summary_whatever_the_tab(cx: &mut TestAppContext) {
    let (folder, results) = read("run-panel-output-bar", "00000001", fixtures::STOPPED_RECORD);
    let (mut v, panel, s) =
        crate::support::open(cx, |_, s, a, w, c| create_run_panel(s, a, 0, w, c));
    v.update(|_, cx| panel.update(cx, |p, cx| p.select_tab(hbs_view_run::PanelTab::Output, cx)));
    let snapshot = fixtures::stopped(&folder, results);
    v.update(|_, cx| {
        s.runs()
            .update(cx, |r, cx| fixtures::publish(r, snapshot, cx))
    });
    draw(&mut v);
    let fact = "status:triangle-alert.svg:중단(정지) · Power on";
    let column = |v: &mut VisualTestContext| {
        v.debug_bounds("run-summary-column")
            .unwrap_or_else(|| panic!("no summary column"))
    };
    for tab in [
        hbs_view_run::PanelTab::Output,
        hbs_view_run::PanelTab::Inspect,
    ] {
        v.update(|_, cx| panel.update(cx, |p, cx| p.select_tab(tab, cx)));
        draw(&mut v);
        let at = v
            .debug_bounds(fact)
            .unwrap_or_else(|| panic!("{fact} not drawn"));
        let summary = column(&mut v);
        assert!(
            at.left() >= summary.left() && at.right() <= summary.right() + gpui::px(1.),
            "{at:?} outside {summary:?}"
        );
    }
    v.simulate_resize(gpui::size(gpui::px(800.), gpui::px(100.)));
    draw(&mut v);
    let frame = v
        .update(|_, cx| panel.read(cx).summary_scrollbar())
        .expect("a low panel scrolls its summary with a bar");
    let summary = column(&mut v);
    assert!(frame.content > frame.viewport, "{frame:?}");
    assert!(
        frame.track.right() <= summary.right() && frame.track.left() >= summary.left(),
        "{frame:?} outside {summary:?}"
    );
    let scratch = folder.parent().unwrap_or_else(|| panic!("scratch folder"));
    fs::remove_dir_all(scratch).unwrap_or_else(|e| panic!("{e}"));
}
