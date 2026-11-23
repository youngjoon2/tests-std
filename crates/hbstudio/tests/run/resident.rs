use super::{
    events::{Events, os_exit, phase, supervisor},
    real::{choose_dut, events, launch},
};
use crate::{scenario, support::ScratchApp};
use gpui::TestAppContext;
use hbs_station::{
    BenchApproval, BenchPhase, BenchRequest, Known, SessionState, Station, StationEvent,
};
use std::{fs, path::Path, sync::Arc};

async fn observation(events: &Events<StationEvent>, revision: u64) {
    loop {
        if let StationEvent::Changed(s) = events.next().await {
            assert!(s.bench.error.is_none(), "{:?}", s.bench.error);
            assert!(
                matches!(s.session, SessionState::Ready | SessionState::Starting),
                "{:?}",
                s.session
            );
            if s.bench
                .observation
                .as_ref()
                .is_some_and(|r| r.revision == Some(revision))
            {
                return;
            }
        }
    }
}
#[gpui::test]
async fn a_refused_bench_run_keeps_the_armed_connection_for_a_human_close(cx: &mut TestAppContext) {
    if supervisor("run::resident::a_refused_bench_run_keeps_the_armed_connection_for_a_human_close")
    {
        return;
    }
    let scratch = ScratchApp::new("resident-control");
    let inputs = crate::support::engine::install(&scratch);
    let program = inputs.engine().unwrap().path().to_owned();
    fs::copy(
        Path::new(env!("CARGO_BIN_EXE_hbstudio")).with_file_name("hbs-peer.exe"),
        &program,
    )
    .unwrap();
    const SCRIPT: &str = include_str!("../../../../fixtures/s4/control/resident-start.transcript");
    fs::write(hbs_testkit::peer::script_path(&program), SCRIPT).unwrap();
    let (mut h, _) = launch(cx, &scratch, inputs);
    choose_dut(&mut h, &scratch);
    let (runs, states) = events(&mut h);
    let (station, context) = h.read(|a, _| {
        (
            a.models().station().unwrap().clone(),
            a.models().context().clone(),
        )
    });
    let b = scratch.project_path("example.bench.toml");
    let d = context.read_with(&h.cx, |s, _| s.snapshot().dut.clone().unwrap());
    context.update(&mut h.cx, |s, cx| {
        s.set(
            Some(d.clone()),
            Some(Arc::from(b.as_path())),
            Some(hbs_workspace::Target::Bench),
            cx,
        )
    });
    let files = Station::bench_files((&b, &"b".repeat(64)), &[(&d, &"a".repeat(64))]).unwrap();
    station
        .update(&mut h.cx, |s, cx| s.start_session(cx))
        .unwrap();
    loop {
        if matches!(states.next().await, StationEvent::SessionReady { .. }) {
            break;
        }
    }
    station
        .update(&mut h.cx, |s, cx| {
            s.request_bench(BenchRequest::Connect(files), cx)
        })
        .unwrap();
    observation(&states, 1).await;
    station
        .update(&mut h.cx, |s, cx| {
            s.request_bench(
                BenchRequest::Arm(BenchApproval {
                    session: 17,
                    fingerprint: "a".repeat(64),
                    unreadable_protection: vec![],
                    unverified_safety: vec![],
                }),
                cx,
            )
        })
        .unwrap();
    observation(&states, 2).await;
    let generation = station.read_with(&h.cx, |s, _| s.snapshot().generation);
    scenario::press(&mut h, "f4");
    h.settle();
    let view = h.read(|a, _| a.run_settings().expect("no run settings on F4"));
    h.main_window()
        .update(|w, cx| {
            view.update(cx, |v, cx| {
                v.select_scope(hbs_runs::RunScope::File, cx).unwrap();
                assert_eq!(v.frame().target, "벤치 실행");
                v.confirm(w, cx)
            })
        })
        .unwrap();
    let ended = phase(&runs, hbs_runs::Phase::Ended).await;
    assert_eq!(
        ended.request.target,
        hbs_runs::RunTarget::Bench { session: 17 }
    );
    assert!(matches!(
        ended.outcome.as_ref().unwrap().cause,
        hbs_runs::EndCause::Refused(_)
    ));
    let still = station.read_with(&h.cx, |s, _| s.snapshot());
    assert_eq!(still.generation, generation);
    assert_eq!(still.session, SessionState::Ready);
    assert_eq!(still.bench.connection, Some(17));
    assert_eq!(
        still.bench.observation.as_ref().unwrap().state,
        Known::Known(BenchPhase::Armed)
    );
    station
        .update(&mut h.cx, |s, cx| s.request_bench(BenchRequest::Close, cx))
        .unwrap();
    observation(&states, 3).await;
    station
        .update(&mut h.cx, |s, cx| s.end_session(cx))
        .unwrap();
    assert_eq!(os_exit(&states).await, 0);
    let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&program)).unwrap();
    let start = hbs_station::ControlMethod::Start.as_str();
    let lines: Vec<_> = journal.lines().filter(|l| l.contains(start)).collect();
    assert_eq!(lines.len(), 1);
    let expected = SCRIPT
        .lines()
        .find(|l| l.starts_with("> ") && l.contains(start))
        .unwrap();
    for fragment in expected[2..].split('*') {
        assert!(
            lines[0].contains(fragment),
            "missing {fragment} in {}",
            lines[0]
        );
    }
    drop(h);
    scratch.finish();
}

#[gpui::test]
async fn a_lost_engine_can_only_be_closed_after_reviewing_each_last_channel_state(
    cx: &mut TestAppContext,
) {
    if supervisor(
        "run::resident::a_lost_engine_can_only_be_closed_after_reviewing_each_last_channel_state",
    ) {
        return;
    }
    let scratch = ScratchApp::new("bench-close-eof");
    let inputs = crate::support::engine::install(&scratch);
    let program = inputs.engine().unwrap().path().to_owned();
    fs::copy(
        Path::new(env!("CARGO_BIN_EXE_hbstudio")).with_file_name("hbs-peer.exe"),
        &program,
    )
    .unwrap();
    const SCRIPT: &str = include_str!("../../../../fixtures/s4/control/lost-close.peer");
    fs::write(hbs_testkit::peer::script_path(&program), SCRIPT).unwrap();
    let (mut h, _) = launch(cx, &scratch, inputs);
    let (_, states) = events(&mut h);
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    station
        .update(&mut h.cx, |s, cx| s.start_session(cx))
        .unwrap();
    while !matches!(states.next().await, StationEvent::SessionReady { .. }) {}
    let bench = scratch.project_path("example.bench.toml");
    let dut = scratch.project_path("example.dut.toml");
    let files =
        Station::bench_files((&bench, &"b".repeat(64)), &[(&dut, &"a".repeat(64))]).unwrap();
    station
        .update(&mut h.cx, |s, cx| {
            s.request_bench(BenchRequest::Connect(files), cx)
        })
        .unwrap();
    observation(&states, 1).await;
    for lost in [false, true] {
        crate::start::request_close(&mut h);
        scenario::press(&mut h, "left");
        scenario::press(&mut h, "enter");
        if !lost {
            assert_eq!(os_exit(&states).await, 17);
        }
        h.settle();
        let spec = h.read(|a, cx| {
            a.shell()
                .unwrap()
                .read(cx)
                .confirmation()
                .unwrap()
                .read(cx)
                .spec()
                .clone()
        });
        assert_eq!(spec.choices()[spec.initial()].as_ref(), "취소");
        let details = spec.detail().unwrap();
        assert!(
            details.contains("relay.out.A · 안전 지령됨(확인 불가)"),
            "{details}"
        );
        assert!(details.contains("relay.out.B · 알 수 없음"), "{details}");
        if lost {
            scenario::press(&mut h, "left");
        }
        scenario::press(&mut h, "enter");
        h.settle();
        assert_eq!(h.read(|a, _| a.main_window()).is_none(), lost);
    }
    let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&program)).unwrap();
    assert_eq!(
        journal
            .lines()
            .filter(|l| l.contains(hbs_station::ControlMethod::CloseBench.as_str()))
            .count(),
        1
    );
    drop(h);
    scratch.finish();
}
