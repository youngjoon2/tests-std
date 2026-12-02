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
        Station::bench_files((bench, &"b".repeat(64)), &[(profile, &"a".repeat(64))]).unwrap(),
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
                Some(Target::Bench),
                cx,
            )
        });
        svc.station().update(cx, |st, cx| {
            hbs_station::fixtures::publish(st, bench(&bench_file, &profile, true), cx)
        });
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
    let last = hbs_runs::RunRequest {
        target: hbs_runs::RunTarget::Bench { session: 7 },
        file: hbs_runs::RunInputFile {
            path: ready.test.path.clone(),
            digest: ready.test.digest.clone(),
        },
        scope: RunScope::File,
        profile_chain: ready.profile_chain.iter().map(input).collect(),
        inputs: ready.files.iter().map(input).collect(),
        input_digest: ready.digest.clone(),
        out: ready.out.clone(),
    };
    let mut snapshot = fixtures::ended();
    snapshot.last = Some(Arc::new(last));
    v.update(|_, cx| {
        svc.runs()
            .update(cx, |r, cx| fixtures::publish(r, snapshot, cx))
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
