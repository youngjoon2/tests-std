//! Contract change KEY-C, the run panel's part (judgment J133, ADR 0065 decision 3;
//! `hbs_view_run.md` 「계약 변경 KEY-C」; package KEY-G1): a rerun of the last bench run waits for
//! the person's bench rerun confirmation right before its start request.

use super::*;
use hbs_station::{BenchObservation, BenchPhase, BenchSnapshot, Known, StationSnapshot};
use hbs_view_run::{BenchRerun, RunPanelEvent};
use std::cell::RefCell;
use std::rc::Rc;

/// The station of a connected bench, session 7, its files the context's, armed when `armed`.
fn bench(bench: &Path, profile: &Path, armed: bool) -> StationSnapshot {
    let mut snapshot = BenchSnapshot::default();
    snapshot.connection = Some(7);
    snapshot.files = Some(Arc::new(
        Station::bench_files(
            (bench, &"b".repeat(64)),
            None,
            &[(profile, &"a".repeat(64))],
        )
        .unwrap(),
    ));
    snapshot.observation = Some(Arc::new(BenchObservation {
        session: 7,
        revision: Some(2),
        idle_time: None,
        closed: false,
        state: Known::Known(if armed {
            BenchPhase::Armed
        } else {
            BenchPhase::Disarmed
        }),
        fingerprint: Some("a".repeat(64)),
        devices: vec![],
        channels: vec![],
        permit: None,
        evidence: vec![],
        detail: None,
    }));
    StationSnapshot {
        engine: Ok(EnginePlace::new(Arc::<Path>::from(
            bench.with_file_name("missing.exe").as_path(),
        ))
        .unwrap()),
        session: SessionState::Ready,
        bench: snapshot,
        generation: 1,
        run_monitor: None,
        monitor_shown: hbs_station::monitor::MonitorShown::Bench,
    }
}

/// The panel of [`bench_rerun`]: its window, the panel, its services, its recorded events, the
/// bench file and the DUT profile.
type Rerun = (
    VisualTestContext,
    gpui::Entity<hbs_view_run::RunPanel>,
    RunServices,
    Rc<RefCell<Vec<RunPanelEvent>>>,
    PathBuf,
    PathBuf,
);

/// A drawn run panel whose last run was a bench run of the saved test on session 7, the bench
/// connected and armed, the workspace's DUT profile, bench and target the last run's; the panel's
/// events recorded.
fn bench_rerun(cx: &mut TestAppContext) -> Rerun {
    last_run(cx, true, false)
}

/// A drawn run panel whose last run was the saved test with the workspace's DUT profile: on the
/// bench (session 7, the bench connected and armed, the target the bench) when `on_bench`, else
/// simulated (no bench connection, the target simulation, the bench file chosen). With `review`
/// the person accepted one energizing line of the test before, so its next run asks the pre-run
/// confirmation (the review) first. The panel's events are recorded.
fn last_run(cx: &mut TestAppContext, on_bench: bool, review: bool) -> Rerun {
    let (mut v, panel, svc) =
        crate::support::open(cx, |_, s, a, w, c| create_run_panel(s, a, 0, w, c));
    let doc = v.update(|_, cx| svc.documents().read(cx).ids()[0]);
    let path = v.update(|_, cx| svc.documents().read(cx).snapshot(doc).unwrap().path.clone());
    let profile = path.parent().unwrap().join("example.dut.toml");
    let bench_file = path.parent().unwrap().join("desk1.bench.toml");
    fs::write(&profile, "schema = 1\nname = \"example\"\n").unwrap();
    fs::write(&bench_file, "schema = 1\nname = \"desk1\"\n").unwrap();
    v.update(|_, cx| {
        svc.project().update(cx, |p, cx| p.rescan(cx)).unwrap();
        svc.context().update(cx, |c, cx| {
            c.set(
                Some(Arc::from(profile.as_path())),
                Some(Arc::from(bench_file.as_path())),
                Some(if on_bench {
                    Target::Bench
                } else {
                    Target::Simulation
                }),
                cx,
            )
        });
        let station = if on_bench {
            bench(&bench_file, &profile, true)
        } else {
            // The engine's place known, no bench connection, no session.
            StationSnapshot {
                bench: BenchSnapshot::default(),
                session: SessionState::Idle,
                ..bench(&bench_file, &profile, false)
            }
        };
        svc.station()
            .update(cx, |st, cx| hbs_station::fixtures::publish(st, station, cx));
    });
    draw(&mut v);
    let RunInputsState::Ready(ready) = v.update(|_, cx| svc.analysis().read(cx).run_inputs(doc))
    else {
        panic!("the saved test has no run inputs")
    };
    let input = |i: &hbs_workspace::AnalysisInput| hbs_runs::RunInputFile {
        path: i.path.clone(),
        digest: i.digest.clone(),
    };
    let test = hbs_runs::RunInputFile {
        path: ready.test.path.clone(),
        digest: ready.test.digest.clone(),
    };
    let last = hbs_runs::RunRequest {
        target: if on_bench {
            hbs_runs::RunTarget::Bench { session: 7 }
        } else {
            hbs_runs::RunTarget::Simulated
        },
        file: test.clone(),
        scope: RunScope::File,
        profile_chain: ready.profile_chain.iter().map(input).collect(),
        inputs: ready.files.iter().map(input).collect(),
        input_digest: ready.digest.clone(),
        out: ready.out.clone(),
    };
    let mut snapshot = fixtures::ended();
    snapshot.last = Some(Arc::new(last));
    v.update(|_, cx| {
        svc.runs().update(cx, |r, cx| {
            fixtures::publish(r, snapshot, cx);
            if review {
                r.note_reviewed(
                    hbs_runs::reviewed_input::ReviewedRunInput {
                        file: test.clone(),
                        lines: Arc::from([hbs_runs::reviewed_input::ReviewedLine {
                            file: test.clone(),
                            line: std::num::NonZeroU32::new(2).unwrap(),
                            text: "  wait 2 ms".into(),
                            impact: hbs_runs::reviewed_input::RunImpact::Energize,
                        }]),
                    },
                    cx,
                );
            }
        })
    });
    draw(&mut v);
    let events: Rc<RefCell<Vec<RunPanelEvent>>> = Rc::default();
    let sink = events.clone();
    v.update(|_, cx| {
        cx.subscribe(&panel, move |_, e: &RunPanelEvent, _| {
            sink.borrow_mut().push(e.clone())
        })
        .detach()
    });
    (v, panel, svc, events, bench_file, profile)
}

/// The confirmations the panel asked for.
fn asked(events: &Rc<RefCell<Vec<RunPanelEvent>>>) -> Vec<BenchRerun> {
    events
        .borrow()
        .iter()
        .filter_map(|e| match e {
            RunPanelEvent::BenchRerun(rerun) => Some(rerun.clone()),
            _ => None,
        })
        .collect()
}

/// Judgment J133 (`hbs_view_run.md` KEY-C 1 and 2): the rerun of a bench run asks for the bench
/// rerun confirmation once, naming the last run's file, DUT profile, scope and debug mode, and
/// starts nothing (no run of the model) before the answer; [취소] starts nothing and the panel can
/// rerun again; asked again, [시작] checks the bench again and goes on to the start request (here
/// the session has no control channel, so the start says that and nothing runs). Catches a bench
/// rerun that starts with no window, a window asked twice, a cancel that starts, and a [시작]
/// that skips the check of the start.
#[gpui::test]
fn a_bench_rerun_waits_for_the_persons_confirmation(cx: &mut TestAppContext) {
    let (mut v, panel, svc, events, _, profile) = bench_rerun(cx);
    let ended = v.update(|_, cx| {
        svc.runs()
            .read(cx)
            .snapshot()
            .current
            .clone()
            .map(|r| (r.id, r.phase))
    });
    v.update(|w, cx| panel.update(cx, |p, cx| p.rerun(w, cx)))
        .unwrap();
    draw(&mut v);
    let shown = asked(&events);
    assert_eq!(shown.len(), 1, "{:?}", events.borrow());
    assert_eq!(&*shown[0].profile, profile.as_path());
    assert_eq!(shown[0].scope, RunScope::File);
    assert!(!shown[0].debug);
    // Package UXR-RUN2: a rerun of the last run says no line of failed tests.
    assert_eq!(shown[0].tests_line, None);
    let current = v.update(|_, cx| svc.runs().read(cx).snapshot().current.clone());
    assert_eq!(
        current.map(|r| (r.id, r.phase)),
        ended,
        "nothing starts before the answer"
    );
    // A second rerun while the first waits does nothing.
    assert!(
        v.update(|w, cx| panel.update(cx, |p, cx| p.rerun(w, cx)))
            .is_err()
    );
    assert_eq!(asked(&events).len(), 1);
    v.update(|_, cx| panel.update(cx, |p, cx| p.answer_bench_rerun(false, cx)));
    draw(&mut v);
    let current = v.update(|_, cx| svc.runs().read(cx).snapshot().current.clone());
    assert_eq!(
        current.map(|r| (r.id, r.phase)),
        ended,
        "[취소] starts nothing"
    );
    // The panel can rerun again: the window is asked again, and [시작] goes to the start.
    v.update(|w, cx| panel.update(cx, |p, cx| p.rerun(w, cx)))
        .unwrap();
    draw(&mut v);
    assert_eq!(asked(&events).len(), 2);
    v.update(|_, cx| panel.update(cx, |p, cx| p.answer_bench_rerun(true, cx)));
    draw(&mut v);
    let message = v.update(|_, cx| panel.read(cx).frame().message.clone());
    assert_eq!(
        message.as_deref(),
        Some("쓸 수 없음(열린 벤치 제어 통로 없음)")
    );
}

/// Judgment J133 (`hbs_view_run.md` KEY-C 2): [시작] checks again what the rerun asked about: a
/// bench that is not armed any more by then starts nothing and says why. Catches a [시작] that
/// starts on what the window showed instead of what holds now.
#[gpui::test]
fn a_start_after_the_bench_was_disarmed_starts_nothing(cx: &mut TestAppContext) {
    let (mut v, panel, svc, events, bench_file, profile) = bench_rerun(cx);
    let ended = v.update(|_, cx| {
        svc.runs()
            .read(cx)
            .snapshot()
            .current
            .clone()
            .map(|r| (r.id, r.phase))
    });
    v.update(|w, cx| panel.update(cx, |p, cx| p.rerun(w, cx)))
        .unwrap();
    draw(&mut v);
    assert_eq!(asked(&events).len(), 1);
    v.update(|_, cx| {
        svc.station().update(cx, |st, cx| {
            hbs_station::fixtures::publish(st, bench(&bench_file, &profile, false), cx)
        })
    });
    v.update(|_, cx| panel.update(cx, |p, cx| p.answer_bench_rerun(true, cx)));
    draw(&mut v);
    let message = v.update(|_, cx| panel.read(cx).frame().message.clone());
    assert_eq!(
        message.as_deref(),
        Some("쓸 수 없음(현재 벤치의 무장을 확인할 수 없음)")
    );
    let current = v.update(|_, cx| svc.runs().read(cx).snapshot().current.clone());
    assert_eq!(current.map(|r| (r.id, r.phase)), ended);
}

/// Judgment J149 on review KEY-G1 F1 (`hbs_view_run.md` KEY-C 1): the window is asked when the
/// target the rerun starts on is the bench, not when the last run's was. The last run was
/// simulated; its rerun waits for the pre-run confirmation of an accepted line; meanwhile the
/// bench is connected and armed and the person chooses the bench as the target; [확인하고 실행]
/// then reaches the start on the bench, which asks the bench rerun confirmation first and
/// starts nothing. Catches the window asked by the last run's target, which let this rerun start
/// on the bench with no window.
#[gpui::test]
fn a_rerun_whose_target_became_the_bench_asks_before_its_start(cx: &mut TestAppContext) {
    let (mut v, panel, svc, events, bench_file, profile) = last_run(cx, false, true);
    let ended = v.update(|_, cx| {
        svc.runs()
            .read(cx)
            .snapshot()
            .current
            .clone()
            .map(|r| (r.id, r.phase))
    });
    v.update(|w, cx| panel.update(cx, |p, cx| p.rerun(w, cx)))
        .unwrap();
    draw(&mut v);
    assert!(review_shown(&mut v), "the pre-run confirmation first");
    assert!(asked(&events).is_empty());
    // While it waits: the bench connected and armed, and the person's choice of the bench.
    v.update(|_, cx| {
        svc.station().update(cx, |st, cx| {
            hbs_station::fixtures::publish(st, bench(&bench_file, &profile, true), cx)
        });
        svc.context().update(cx, |c, cx| {
            c.set(
                Some(Arc::from(profile.as_path())),
                Some(Arc::from(bench_file.as_path())),
                Some(Target::Bench),
                cx,
            )
        });
    });
    draw(&mut v);
    // [확인하고 실행] (Tab from [취소], Enter). The start is now on the bench: its request is not
    // the one the person confirmed, so its pre-run confirmation is asked again, and confirmed.
    v.simulate_keystrokes("tab enter");
    draw(&mut v);
    assert!(
        review_shown(&mut v),
        "the bench start's own pre-run confirmation"
    );
    assert!(asked(&events).is_empty());
    v.simulate_keystrokes("tab enter");
    draw(&mut v);
    assert!(!review_shown(&mut v));
    let shown = asked(&events);
    assert_eq!(shown.len(), 1, "{:?}", events.borrow());
    assert_eq!(&*shown[0].profile, profile.as_path());
    let message = v.update(|_, cx| panel.read(cx).frame().message.clone());
    assert_eq!(message, None, "nothing was tried before the answer");
    let current = v.update(|_, cx| svc.runs().read(cx).snapshot().current.clone());
    assert_eq!(current.map(|r| (r.id, r.phase)), ended);
    v.update(|_, cx| panel.update(cx, |p, cx| p.answer_bench_rerun(false, cx)));
    draw(&mut v);
    assert_eq!(asked(&events).len(), 1);
}

/// Judgment J149 on review KEY-G1 F2: a start that is no rerun never asks the bench rerun
/// confirmation, even after a bench rerun's pre-run confirmation was cancelled. The rerun of the
/// last bench run waits for the pre-run confirmation and the person cancels it (Escape); the
/// person's own start from the run settings then goes past its pre-run confirmation to the
/// start request (here the session has no control channel, so the start says that) and asks no
/// bench rerun confirmation. Catches the rerun's mark left behind by the cancel.
#[gpui::test]
fn a_start_after_a_cancelled_rerun_asks_no_rerun_confirmation(cx: &mut TestAppContext) {
    let (mut v, panel, svc, events, _, _) = last_run(cx, true, true);
    v.update(|w, cx| panel.update(cx, |p, cx| p.rerun(w, cx)))
        .unwrap();
    draw(&mut v);
    assert!(asked(&events).is_empty(), "the pre-run confirmation first");
    v.simulate_keystrokes("escape");
    draw(&mut v);
    assert!(asked(&events).is_empty());
    let doc = v.update(|_, cx| svc.documents().read(cx).ids()[0]);
    let services = svc.clone();
    let window = cx.open_window(gpui::size(gpui::px(800.), gpui::px(600.)), |w, cx| {
        let look = cx.new(|cx| hbs_ui::UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        Shown(create_run_settings(Some(doc), services, look, 0, w, cx))
    });
    let settings = window.root(cx).unwrap().read_with(cx, |s, _| s.0.clone());
    let mut sv = VisualTestContext::from_window(window.into(), cx);
    sv.run_until_parked();
    sv.update(|w, cx| w.draw(cx).clear(cx));
    sv.update(|w, cx| settings.update(cx, |s, cx| s.confirm(w, cx)))
        .unwrap();
    sv.run_until_parked();
    sv.update(|w, cx| w.draw(cx).clear(cx));
    assert_eq!(
        sv.update(|_, cx| settings.read(cx).frame().confirm),
        Some(ConfirmState::Working(hbs_view_run::WorkStep::Review))
    );
    sv.simulate_keystrokes("tab enter");
    sv.run_until_parked();
    draw(&mut v);
    assert!(asked(&events).is_empty(), "{:?}", events.borrow());
    let message = v.update(|_, cx| panel.read(cx).frame().message.clone());
    assert_eq!(
        message.as_deref(),
        Some("쓸 수 없음(열린 벤치 제어 통로 없음)")
    );
}

/// A window's root that shows the run settings view it holds.
struct Shown(gpui::Entity<RunSettingsView>);
impl gpui::Render for Shown {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        self.0.clone()
    }
}

/// Whether the panel shows the pre-run confirmation of the accepted line of [`last_run`].
fn review_shown(v: &mut VisualTestContext) -> bool {
    let selector: &'static str = Box::leak(hbs_ui::text_selector("  wait 2 ms").into_boxed_str());
    v.debug_bounds(selector).is_some()
}

/// Package UXR-TEST (`ux.md` 7 「실패한 것만 다시 실행」, ACC-7.31): the rerun of the failed tests
/// of a bench run asks the same bench rerun confirmation first, naming the tests it runs again
/// (the scope of their names), the line the host said of them (package UXR-RUN2) and the last
/// run's DUT profile; nothing starts before the answer and [취소] starts nothing. Catches a rerun of
/// the failed tests that starts on the bench with no window, asks with the last run's whole file,
/// or leaves out the line the window shows; and a [마지막 실행 다시] that carries a line of its own.
#[gpui::test]
fn a_bench_rerun_of_the_failed_tests_waits_for_the_persons_confirmation(cx: &mut TestAppContext) {
    let (mut v, panel, svc, events, _, profile) = bench_rerun(cx);
    let ended = v.update(|_, cx| {
        svc.runs()
            .read(cx)
            .snapshot()
            .current
            .clone()
            .map(|r| (r.id, r.phase))
    });
    let names: Arc<[Arc<str>]> = Arc::from([Arc::from("Fails"), Arc::from("Errs")]);
    let line = hbs_schema::language::LocalizedText {
        english: "2 tests to run again · Failed 1 · Indeterminate 0 · Error 1".into(),
        korean: "다시 돌릴 테스트 2개 · 실패 1 · 판정 불가 0 · 오류 1".into(),
    };
    v.update(|_, cx| panel.update(cx, |p, cx| p.rerun_failed(names.clone(), line.clone(), cx)))
        .unwrap();
    draw(&mut v);
    let shown = asked(&events);
    assert_eq!(shown.len(), 1, "{:?}", events.borrow());
    assert_eq!(&*shown[0].profile, profile.as_path());
    assert_eq!(shown[0].scope, RunScope::Tests(names));
    assert_eq!(shown[0].tests_line, Some(line));
    let current = v.update(|_, cx| svc.runs().read(cx).snapshot().current.clone());
    assert_eq!(
        current.map(|r| (r.id, r.phase)),
        ended,
        "nothing starts before the answer"
    );
    v.update(|_, cx| panel.update(cx, |p, cx| p.answer_bench_rerun(false, cx)));
    draw(&mut v);
    let current = v.update(|_, cx| svc.runs().read(cx).snapshot().current.clone());
    assert_eq!(
        current.map(|r| (r.id, r.phase)),
        ended,
        "[취소] starts nothing"
    );
}
