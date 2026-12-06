//! FX-UI2e (judgment 96; FX-UI2d request 2, FX-ENG4 request 3, FX-RES request 2): the run
//! panel's end of a run words every end that left a selected test unrun as the results view does,
//! from the one table of `hbs_runs`. The records are the hand records of version 2 of
//! `hbs_runs::fixtures`, read from run folders as the model reads a finished run's folder.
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

/// Acceptance 1 (the run panel): the counts under the end word every end of `hbs_cli.md` 7.6,
/// one count each, and the end's rows word the first `END_FACTS_MAX` unrun tests, in both
/// languages; nothing reads `이 버전이 모르는 값`. Catches the panel of before FX-UI2e, which read
/// every end but a person's stop as `미평가(이 버전이 모르는 값 <철자>)`.
#[gpui::test]
fn a_run_ends_with_the_words_of_every_end(cx: &mut TestAppContext) {
    let (folder, results) = read("run-panel-ends", "00000004", fixtures::ENDS_RECORD);
    for (lang, ends, summary_head, cut, unknown) in [
        (
            Korean,
            [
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
            ],
            "판정",
            "중단(정지) · Power on",
            "이 버전이 모르는 값",
        ),
        (
            English,
            [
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
            ],
            "Verdicts",
            "Aborted (Stop) · Power on",
            "Value unknown to this version",
        ),
    ] {
        let (mut v, panel, s) = crate::support::open(cx, |_, s, a, w, c| {
            a.update(c, |a, c| a.set_language(lang, c));
            create_run_panel(s, a, 0, w, c)
        });
        v.update(|_, cx| {
            panel.update(cx, |p, cx| p.select_tab(hbs_view_run::PanelTab::Output, cx))
        });
        let snapshot = fixtures::finished(&folder, results.clone());
        v.update(|_, cx| {
            s.runs()
                .update(cx, |r, cx| fixtures::publish(r, snapshot, cx))
        });
        draw(&mut v);
        let unrun = |end: &str| match lang {
            Korean => format!("미평가({end})"),
            English => format!("Not evaluated ({end})"),
        };
        let mut summary = summary_head.to_owned();
        for end in ends {
            summary.push_str(&format!(" · {} 1", unrun(end)));
        }
        summary.push_str(match lang {
            Korean => " · 중단(정지) 1",
            English => " · Aborted (Stop) 1",
        });
        let shown = v.update(|_, cx| panel.read(cx).end_summary());
        assert_eq!(
            shown.as_ref().map(|(text, icon)| (text.to_string(), *icon)),
            Some((summary.clone(), hbs_ui::icons::Icon::Warning)),
            "{lang:?}"
        );
        assert!(
            drawn(&mut v, &format!("status:triangle-alert.svg:{summary}")),
            "{lang:?} {summary}"
        );
        assert!(drawn(&mut v, &format!("status:triangle-alert.svg:{cut}")));
        for (k, end) in ends.iter().enumerate().take(hbs_view_run::END_FACTS_MAX) {
            let row = format!("status:info.svg:{} · Test {}", unrun(end), k + 2);
            assert!(drawn(&mut v, &row), "{lang:?} {row}");
        }
        let more = match lang {
            Korean => "status:info.svg:외 2건 · 결과에 있음",
            English => "status:info.svg:2 more in the results",
        };
        assert!(drawn(&mut v, more), "{lang:?}");
        let facts = v.update(|_, cx| panel.read(cx).end_facts());
        assert!(
            facts.iter().all(|(text, _)| !text.contains(unknown)),
            "{lang:?} {facts:?}"
        );
    }
    let scratch = folder.parent().unwrap_or_else(|| panic!("scratch folder"));
    fs::remove_dir_all(scratch).unwrap_or_else(|e| panic!("{e}"));
}

/// Acceptance 1 (FX-ENG4's reference): the lost port's run ends with its next test unrun for the
/// lost port. Catches `미평가(이 버전이 모르는 값 port_lost)`.
#[gpui::test]
fn a_lost_port_run_ends_with_its_test_unrun_for_the_lost_port(cx: &mut TestAppContext) {
    let (folder, results) = read(
        "run-panel-port-lost",
        "00000001",
        fixtures::PORT_LOST_RECORD,
    );
    for (lang, expected) in [
        (
            Korean,
            [
                "status:info.svg:미평가(포트 상실) · Output is off between tests",
                "status:circle-x.svg:판정 · 미평가(포트 상실) 1 · 오류 1",
            ],
        ),
        (
            English,
            [
                "status:info.svg:Not evaluated (Port lost) · Output is off between tests",
                "status:circle-x.svg:Verdicts · Not evaluated (Port lost) 1 · Error 1",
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
        let snapshot = fixtures::finished(&folder, results.clone());
        v.update(|_, cx| {
            s.runs()
                .update(cx, |r, cx| fixtures::publish(r, snapshot, cx))
        });
        draw(&mut v);
        for selector in expected {
            assert!(drawn(&mut v, selector), "{lang:?} {selector}");
        }
    }
    let scratch = folder.parent().unwrap_or_else(|| panic!("scratch folder"));
    fs::remove_dir_all(scratch).unwrap_or_else(|e| panic!("{e}"));
}
