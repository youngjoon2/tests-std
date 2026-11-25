//! FX-RES (judgment 97 1; FR-UXB-33): a finished run's panel counts the verdicts of its tests
//! under its end, in the words of ux 3 with their reasons, and has a way to the results. The
//! records are hand records of version 1 and 2 read from run folders as the model reads them.
use super::*;
use hbs_ui::UiLanguage::{English, Korean};

/// The run folder `<scratch>\<name>` with `record`, and the record as read.
fn read(scratch: &str, name: &str, record: &str) -> (PathBuf, Arc<hbs_runs::RunResults>) {
    let root = hbs_testkit::scratch_dir(scratch);
    let folder = root.join(name);
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    fs::write(folder.join("run.jsonl"), record).unwrap_or_else(|e| panic!("{e}"));
    let results = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    (folder, results)
}

fn drawn(v: &mut VisualTestContext, selector: &str) -> bool {
    let selector: &'static str = Box::leak(selector.to_owned().into_boxed_str());
    v.debug_bounds(selector).is_some()
}

/// Catches a finished run whose panel says only `끝남` (before FX-RES): the verdicts counted with
/// their reasons are drawn with the worst one's icon, for a failed run of version 1, a stopped
/// run of version 2 and a passed run, in both languages; a verdict no test has is not counted
/// as 0.
#[gpui::test]
fn a_finished_run_counts_its_verdicts_under_its_end(cx: &mut TestAppContext) {
    let fail = read(
        "run-panel-counts-fail",
        "20260101T000000Z-00000009",
        include_str!("../../../../fixtures/s1/runs/fail_current.run.jsonl"),
    );
    let pass = read(
        "run-panel-counts-pass",
        "20260101T000000Z-00000008",
        include_str!("../../../../fixtures/s1/runs/pass.run.jsonl"),
    );
    let stopped = read(
        "run-panel-counts-stopped",
        "20260101T000000Z-00000001",
        fixtures::STOPPED_RECORD,
    );
    for (lang, (folder, results), stopped_run, expected) in [
        (
            Korean,
            &fail,
            false,
            "status:circle-alert.svg:판정 · 실패 1",
        ),
        (
            English,
            &fail,
            false,
            "status:circle-alert.svg:Verdicts · Failed 1",
        ),
        (
            Korean,
            &pass,
            false,
            "status:circle-check.svg:판정 · 통과 1",
        ),
        (
            Korean,
            &stopped,
            true,
            "status:triangle-alert.svg:판정 · 미평가(정지) 1 · 중단(정지) 1",
        ),
        (
            English,
            &stopped,
            true,
            "status:triangle-alert.svg:Verdicts · Not evaluated (Stop) 1 · Aborted (Stop) 1",
        ),
    ] {
        let (mut v, panel, s) = crate::support::open(cx, |_, s, a, w, c| {
            a.update(c, |a, c| a.set_language(lang, c));
            create_run_panel(s, a, 0, w, c)
        });
        let snapshot = if stopped_run {
            fixtures::stopped(folder, results.clone())
        } else {
            fixtures::finished(folder, results.clone())
        };
        v.update(|_, cx| {
            s.runs()
                .update(cx, |r, cx| fixtures::publish(r, snapshot, cx))
        });
        draw(&mut v);
        assert!(drawn(&mut v, expected), "{lang:?} {expected}");
        let summary = v.update(|_, cx| panel.read(cx).end_summary());
        assert_eq!(
            summary.map(|(text, _)| text.to_string()),
            expected
                .rsplit_once(".svg:")
                .map(|(_, text)| text.to_owned())
        );
    }
}

/// Judgment 97 1: a run without a record has no counts made up: the line says why there are
/// none; a running run has no line and no way to results yet. Catches a `통과 0` made for a run
/// that has no record.
#[gpui::test]
fn a_run_without_a_record_says_why_and_counts_nothing(cx: &mut TestAppContext) {
    let (mut v, panel, s) =
        crate::support::open(cx, |_, s, a, w, c| create_run_panel(s, a, 0, w, c));
    v.update(|_, cx| {
        s.runs()
            .update(cx, |r, cx| fixtures::publish(r, fixtures::running(), cx))
    });
    draw(&mut v);
    assert_eq!(v.update(|_, cx| panel.read(cx).end_summary()), None);
    assert!(!drawn(&mut v, "text:결과 보기"));
    let [refused, ..] = fixtures::unsuccessful_ends();
    v.update(|_, cx| {
        s.runs()
            .update(cx, |r, cx| fixtures::publish(r, refused, cx))
    });
    draw(&mut v);
    assert!(drawn(
        &mut v,
        "status:triangle-alert.svg:결과 · 쓸 수 없음(알려진 실행 기록 없음)"
    ));
    let summary = v.update(|_, cx| panel.read(cx).end_summary());
    assert_eq!(
        summary.map(|(text, _)| text.to_string()).as_deref(),
        Some("결과 · 쓸 수 없음(알려진 실행 기록 없음)"),
        "a count was made for a run without a record"
    );
}

/// FR-UXB-33: [결과 보기] of a finished run asks the host to bring the results forward. Catches a
/// finished run's panel with no way to its results.
#[gpui::test]
fn show_results_of_a_finished_run_asks_the_host_for_the_results(cx: &mut TestAppContext) {
    let (folder, results) = read(
        "run-panel-show-results",
        "20260101T000000Z-00000009",
        include_str!("../../../../fixtures/s1/runs/fail_current.run.jsonl"),
    );
    let (mut v, panel, s) =
        crate::support::open(cx, |_, s, a, w, c| create_run_panel(s, a, 0, w, c));
    let asked = Rc::new(RefCell::new(0));
    let sink = asked.clone();
    let _keep = v.update(|_, cx| {
        cx.subscribe(&panel, move |_, _: &hbs_view_run::ShowResults, _| {
            *sink.borrow_mut() += 1
        })
    });
    v.update(|_, cx| {
        s.runs().update(cx, |r, cx| {
            fixtures::publish(r, fixtures::finished(&folder, results), cx)
        })
    });
    draw(&mut v);
    let button = v
        .debug_bounds("text:결과 보기")
        .unwrap_or_else(|| panic!("no [결과 보기] for a finished run"));
    v.simulate_click(button.center(), gpui::Modifiers::none());
    draw(&mut v);
    assert_eq!(*asked.borrow(), 1);
}
