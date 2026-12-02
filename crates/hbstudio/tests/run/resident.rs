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
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install_with_packs(
        &scratch,
        &hbs_workspace::fixtures::frozen_product_place(),
    );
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
    let files =
        Station::bench_files((&b, &"b".repeat(64)), None, &[(&d, &"a".repeat(64))]).unwrap();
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
    view.update(&mut h.cx, |v, cx| {
        v.select_scope(hbs_runs::RunScope::File, cx)
    })
    .unwrap();
    let armed = station.read_with(&h.cx, |s, _| s.snapshot());
    let baseline = &armed.bench;
    let mut disarmed = baseline.clone();
    Arc::make_mut(disarmed.observation.as_mut().unwrap()).state =
        Known::Known(BenchPhase::Disarmed);
    let mut stale = baseline.clone();
    stale.stale = true;
    let mut changed = baseline.clone();
    changed.selection_changed = true;
    let mut other_bench = baseline.clone();
    Arc::make_mut(other_bench.files.as_mut().unwrap())
        .bench
        .path
        .push_str(".other");
    let mut other_dut = baseline.clone();
    Arc::make_mut(other_dut.files.as_mut().unwrap()).profile_chain[0]
        .path
        .push_str(".other");
    let mut pending = baseline.clone();
    pending.pending = Some(hbs_station::BenchOperation::MakeSafe);
    for (invalid, why) in [
        (disarmed, "무장을 확인"),
        (stale, "무장을 확인"),
        (changed, "무장을 확인"),
        (pending, "무장을 확인"),
        (other_bench, "연결과 다름"),
        (other_dut, "연결과 다름"),
    ] {
        let mut observed = (*armed).clone();
        observed.bench = invalid;
        station.update(&mut h.cx, |s, cx| {
            hbs_station::fixtures::publish(s, observed, cx)
        });
        h.settle();
        let confirm = view.read_with(&h.cx, |v, _| v.frame().confirm.clone());
        assert!(
            matches!(&confirm,Some(hbs_view_run::ConfirmState::Unavailable(reason)) if reason.contains(why)),
            "{confirm:?}"
        );
    }
    station.update(&mut h.cx, |s, cx| {
        hbs_station::fixtures::publish(s, (*armed).clone(), cx)
    });
    h.settle();
    h.main_window()
        .update(|w, cx| {
            view.update(cx, |v, cx| {
                assert_eq!(v.frame().target, "벤치 실행");
                assert!(matches!(
                    v.frame().confirm,
                    Some(hbs_view_run::ConfirmState::Run | hbs_view_run::ConfirmState::SaveAndRun)
                ));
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
    let heartbeat = hbs_station::ControlMethod::Heartbeat.as_str();
    let observed = journal
        .lines()
        .skip(1)
        .filter(|line| !line.contains(heartbeat))
        .map(|line| hbs_station::fixtures::mask_transcript_line(line).unwrap())
        .collect::<Vec<_>>();
    let expected: Vec<_> = SCRIPT
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .collect();
    assert_eq!(observed, expected);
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
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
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
        Station::bench_files((&bench, &"b".repeat(64)), None, &[(&dut, &"a".repeat(64))]).unwrap();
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
            let snap = station.read_with(&h.cx, |s, _| s.snapshot());
            assert!(!hbs_view_bench::BenchAction::MakeSafe.enabled(&snap.bench));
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
            details.contains("relay.out.A · 지령됨(확인 불가)"),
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

#[gpui::test]
async fn a_new_engine_and_a_confirmed_new_bench_still_require_review_of_the_previous_channels(
    cx: &mut TestAppContext,
) {
    if supervisor(
        "run::resident::a_new_engine_and_a_confirmed_new_bench_still_require_review_of_the_previous_channels",
    ) {
        return;
    }
    let scratch = ScratchApp::new("bench-reopen");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let program = inputs.engine().unwrap().path().to_owned();
    fs::copy(
        Path::new(env!("CARGO_BIN_EXE_hbstudio")).with_file_name("hbs-peer.exe"),
        &program,
    )
    .unwrap();
    let script = hbs_testkit::peer::script_path(&program);
    let (mut h, _) = launch(cx, &scratch, inputs);
    let (_, states) = events(&mut h);
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let bench = scratch.project_path("example.bench.toml");
    let dut = scratch.project_path("example.dut.toml");
    let files =
        Station::bench_files((&bench, &"b".repeat(64)), None, &[(&dut, &"a".repeat(64))]).unwrap();
    let inspect_review = |h: &crate::support::AppHarness, confirmed_new: bool| {
        let spec = h.read(|a, cx| {
            a.shell()
                .unwrap()
                .read(cx)
                .confirmation()
                .expect("second confirmation")
                .read(cx)
                .spec()
                .clone()
        });
        assert_eq!(spec.choices()[spec.initial()].as_ref(), "취소");
        assert_eq!(spec.choices()[0].as_ref(), "이 상태로 창 닫기");
        let evidence = spec.detail().unwrap();
        assert!(
            evidence.contains("first.out.A · 지령됨(확인 불가)"),
            "{evidence}"
        );
        assert!(
            evidence.contains("first.out.B · 확인됨 · 낡음"),
            "{evidence}"
        );
        assert_eq!(
            evidence.contains("second.out.A · 확인됨"),
            confirmed_new,
            "{evidence}"
        );
    };
    let scripts = [
        include_str!("../../../../fixtures/s4/control/reopen-commanded.peer"),
        include_str!("../../../../fixtures/s4/control/reopen-confirmed.peer"),
    ];
    for (i, source) in scripts.iter().enumerate() {
        fs::write(&script, source).unwrap();
        station
            .update(&mut h.cx, |s, cx| s.start_session(cx))
            .unwrap();
        loop {
            match states.next().await {
                StationEvent::SessionReady { .. } => break,
                StationEvent::Changed(s) if matches!(s.session, SessionState::Ended(_)) => panic!(
                    "engine generation {} ended before handshake: {:?}",
                    s.generation, s.session
                ),
                _ => {}
            }
        }
        if i == 1 {
            h.settle();
            crate::start::request_close(&mut h);
            scenario::press(&mut h, "left");
            scenario::press(&mut h, "enter");
            h.settle();
            inspect_review(&h, false);
            scenario::press(&mut h, "enter");
            h.settle();
            assert!(h.read(|a, _| a.main_window()).is_some());
        }
        station
            .update(&mut h.cx, |s, cx| {
                s.request_bench(BenchRequest::Connect(files.clone()), cx)
            })
            .unwrap();
        observation(&states, 1).await;
        if i == 0 {
            station
                .update(&mut h.cx, |s, cx| s.request_bench(BenchRequest::Close, cx))
                .unwrap();
        } else {
            h.settle();
            crate::start::request_close(&mut h);
            scenario::press(&mut h, "left");
            scenario::press(&mut h, "enter");
        }
        observation(&states, 2).await;
        if i == 0 {
            station
                .update(&mut h.cx, |s, cx| s.end_session(cx))
                .unwrap();
            assert_eq!(os_exit(&states).await, 0);
            // Each peer creates its own journal exclusively.
            fs::rename(
                hbs_testkit::peer::journal_path(&program),
                scratch.root().join("first.journal"),
            )
            .unwrap();
        } else {
            h.settle();
            inspect_review(&h, true);
            scenario::press(&mut h, "left");
            scenario::press(&mut h, "enter");
            h.settle();
            assert!(h.read(|a, _| a.main_window()).is_none());
            assert_eq!(os_exit(&states).await, 0);
        }
    }
    drop(h);
    scratch.finish();
}

#[gpui::test]
async fn approval_dialogs_close_the_assembled_overlay_and_send_only_the_confirmed_request(
    cx: &mut TestAppContext,
) {
    if supervisor(
        "run::resident::approval_dialogs_close_the_assembled_overlay_and_send_only_the_confirmed_request",
    ) {
        return;
    }
    let scratch = ScratchApp::new("approval-dialogs");
    let inputs = crate::support::engine::install(&scratch);
    let program = inputs.engine().unwrap().path().to_owned();
    fs::copy(
        Path::new(env!("CARGO_BIN_EXE_hbstudio")).with_file_name("hbs-peer.exe"),
        &program,
    )
    .unwrap();
    const SCRIPT: &str = include_str!("../../../../fixtures/s4/control/approval-dialog.peer");
    fs::write(hbs_testkit::peer::script_path(&program), SCRIPT).unwrap();
    let (mut h, _) = launch(cx, &scratch, inputs);
    let (_, states) = events(&mut h);
    let (station, panel) = h.read(|a, _| {
        (
            a.models().station().unwrap().clone(),
            a.bench_panel().unwrap(),
        )
    });
    station
        .update(&mut h.cx, |s, cx| s.start_session(cx))
        .unwrap();
    while !matches!(states.next().await, StationEvent::SessionReady { .. }) {}
    let b = scratch.project_path("example.bench.toml");
    let d = scratch.project_path("example.dut.toml");
    let files =
        Station::bench_files((&b, &"b".repeat(64)), None, &[(&d, &"a".repeat(64))]).unwrap();
    station
        .update(&mut h.cx, |s, cx| {
            s.request_bench(BenchRequest::Connect(files), cx)
        })
        .unwrap();
    observation(&states, 1).await;
    let modal =
        |h: &crate::support::AppHarness| h.read(|a, cx| a.shell().unwrap().read(cx).overlay());
    for (action, revision) in [
        (hbs_view_bench::BenchAction::Arm, 2),
        (hbs_view_bench::BenchAction::IssuePermit, 3),
    ] {
        for cancel in [true, false] {
            panel.update(&mut h.cx, |_, cx| cx.emit(action));
            h.settle();
            assert!(
                matches!(modal(&h),Some(hbs_shell::ShellOverlay::Dialog{id}) if id.as_str()=="hbstudio.bench.approval")
            );
            if cancel {
                scenario::press(&mut h, "escape");
            } else {
                if action == hbs_view_bench::BenchAction::Arm {
                    scenario::press(&mut h, "shift-tab");
                } else {
                    // The expiry is hours from now (FR-UXB-8): a day.
                    for key in ["tab", "tab", "2", "4", "tab", "tab", "tab"] {
                        scenario::press(&mut h, key);
                    }
                }
                scenario::press(&mut h, "enter");
            }
            h.settle();
            assert!(
                modal(&h).is_none(),
                "approval-close subscription did not remove the overlay"
            );
            if cancel {
                let journal =
                    fs::read_to_string(hbs_testkit::peer::journal_path(&program)).unwrap();
                assert_eq!(
                    journal
                        .lines()
                        .filter(|l| !l.starts_with("# ")
                            && !l.contains(hbs_station::ControlMethod::Heartbeat.as_str()))
                        .count(),
                    revision as usize
                );
            } else {
                observation(&states, revision).await;
            }
        }
    }
    assert_eq!(
        station
            .read_with(&h.cx, |s, _| s.snapshot())
            .bench
            .observation
            .as_ref()
            .unwrap()
            .permit
            .as_deref(),
        Some("example")
    );
    // The permit's expiry is the hours typed from the time they were typed (FR-UXB-8): a day
    // after a moment of this test. The script's line holds the hand value in its place.
    let issued = station.read_with(&h.cx, |s, _| s.snapshot().bench.permits.to_vec());
    assert_eq!(issued.len(), 1);
    assert_eq!(issued[0].id, "example");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let expires = issued[0].expires_utc;
    assert!(
        (now + 24 * 3_600 - 600..=now + 24 * 3_600).contains(&expires),
        "{expires} is not a day after {now}"
    );
    station
        .update(&mut h.cx, |s, cx| s.request_bench(BenchRequest::Close, cx))
        .unwrap();
    assert_eq!(os_exit(&states).await, 0);
    let actual = fs::read_to_string(hbs_testkit::peer::journal_path(&program)).unwrap();
    // Only the permit line holds this ten-digit number: the request's expiry.
    let typed = expires.to_string();
    let lines = actual
        .lines()
        .filter(|l| {
            !l.starts_with("# ") && !l.contains(hbs_station::ControlMethod::Heartbeat.as_str())
        })
        .map(|l| hbs_station::fixtures::mask_transcript_line(l).unwrap())
        .map(|l| l.replace(&typed, "2000000000"))
        .collect::<Vec<_>>();
    assert_eq!(
        lines,
        SCRIPT
            .lines()
            .filter_map(|l| l.strip_prefix("> "))
            .collect::<Vec<_>>()
    );
    drop(h);
    scratch.finish();
}
