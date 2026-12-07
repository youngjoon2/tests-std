use super::*;
use hbs_record::{ControlLoss, EventBody};
use hbs_schema::{ScopeSeg, StepRef};
fn exercise(scenario: &str) {
    let failed = scenario.starts_with("at_failure_");
    let fault = scenario.strip_prefix("at_failure_").unwrap_or(scenario);
    let state = if failed {
        c::DebugState::AtFailure
    } else {
        c::DebugState::AtBreakpoint
    };
    let case = Case::new(&support::case_folder());
    let journal = case.folder.join("debug-equipment.bytes");
    let device_exits = hbs_testkit::TestSignal::new().unwrap();
    let mut peer = if fault == "resumed_late" {
        let exe = case.install.driver_std();
        fs::copy(support::built("hbs-peer.exe"), exe).unwrap();
        fs::write(
            hbs_testkit::peer::script_path(exe),
            include_str!("../../../../../fixtures/s4/control/late-body.peer")
                .replace("PACK_DIGEST", f::trust_demo_v2().entries[0].digest.hex()),
        )
        .unwrap();
        None
    } else if fault == "adapter" {
        let exe = case.install.driver_std();
        fs::copy(support::built("hbs-peer.exe"), exe).unwrap();
        let script = include_str!("../../../../../fixtures/s4/control/late-body.peer")
            .lines()
            .take(if failed { 9 } else { 7 })
            .collect::<Vec<_>>()
            .join("\n")
            + &format!("\n! event after {}\n! exit 19\n", device_exits.name());
        fs::write(
            hbs_testkit::peer::script_path(exe),
            script.replace("PACK_DIGEST", f::trust_demo_v2().entries[0].digest.hex()),
        )
        .unwrap();
        None
    } else {
        // No case here is about the demo pack's 200 ms reply deadline: the peer answers every
        // request in full or holds it on purpose. With 30 s the call's deadline (5 s, the
        // product's) bounds each exchange, and the peer's answers decide. The manual read held
        // at the peer while the debug controls are refused met the 200 ms first on a loaded
        // machine (package LOAD), and so did the identity read of the connection (`absolute
        // exchange deadline`, package LOAD-5).
        case.patient_driver();
        const END: &[(usize, &[u8])] = &[(12, b"STOPPED\n"), (12, b"STOPPED\n")];
        const FAILED_READ: &[(usize, &[u8])] =
            &[(7, b"BAD\n"), (12, b"STOPPED\n"), (12, b"STOPPED\n")];
        const WRONG_MEASUREMENT: &[(usize, &[u8])] =
            &[(7, b"10\n"), (12, b"STOPPED\n"), (12, b"STOPPED\n")];
        let peer = case.peer(
            "debug-equipment.bytes",
            if failed || fault == "manual_overlap" {
                WRONG_MEASUREMENT
            } else if fault == "resume" {
                FAILED_READ
            } else {
                END
            },
        );
        if fault == "manual_overlap" {
            peer.hold_reply(11);
        }
        Some(peer)
    };
    if fault == "expiry" {
        let dut = case.project.join("duts/rig_a.dut.toml");
        fs::write(
            &dut,
            fs::read_to_string(&dut)
                .unwrap()
                .replace("[role.cooler]", "pause_limit = '800 ms'\n[role.cooler]"),
        )
        .unwrap();
    }
    let script = "uses demo.fan cooler\n\ntest Held\n  expect cooler.speed == 10rpm +- 1rpm\n  cooler.start\n";
    let program = if failed {
        script.replace("10rpm", "30rpm")
    } else {
        script.to_owned()
    };
    let req = case.request(peer.as_ref().map_or(1, |p| p.port()), &program, "runs");
    let mut client = Client::open(&case.folder);
    let opened: c::BenchObservation =
        client.ok(c::Method::Connect, &inputs(&case, req.bench.clone()));
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&opened));
    // The demo pack as `Case::patient_driver` left it, or as it is where the peer stands in for
    // the driver.
    let registry = if peer.is_some() {
        super::safety::PATIENT_REGISTRY
    } else {
        super::safety::REGISTRY
    };
    let start = super::safety::run_request_with(&case, &req, armed.session, registry);
    let step = StepRef {
        input: hbs_files::digest(&fs::read(&start.tests[0].path).unwrap()),
        line: 4,
        path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
    };
    let debug = c::DebugStart {
        start,
        breakpoints: if failed {
            Vec::new()
        } else {
            vec![step.clone()]
        },
        pause_on_failure: failed,
        inspect: None,
        values: None,
    };
    let reply: c::StartReply = client.ok(c::Method::DebugStart, &debug);
    let c::StartReply::Started(run) = reply else {
        panic!("{reply:?}")
    };
    while !client.debug.iter().any(|s| s.state == Known::Known(state)) {
        client.read();
    }
    let held = client
        .debug
        .iter()
        .find(|s| s.state == Known::Known(state))
        .unwrap()
        .clone();
    assert_eq!(held.step.as_ref(), Some(&step));
    assert_eq!(
        held.at.as_ref().unwrap().0,
        Known::Known(hbs_schema::ClockName::Engine)
    );
    assert!(held.until.is_some());
    let ctl = |op| c::DebugControl {
        run: run.run.clone(),
        token: held.token,
        operation: Known::Known(op),
        breakpoints: None,
    };
    let folder = Path::new(&run.directory);
    let mut lock = None;
    match fault {
        "adapter" => device_exits.set().unwrap(),
        "eof" => client.child.close_input(),
        "heartbeat" => peer
            .as_ref()
            .unwrap()
            .wait_received(if failed { 23 } else { 16 }),
        "record" | "manual_record" => {
            while !client
                .notices
                .iter()
                .any(|n| n.state == Known::Known(c::BenchPhase::Paused))
            {
                client.read();
            }
            let file = fs::File::options()
                .read(true)
                .write(true)
                .open(folder.join("run.jsonl"))
                .unwrap();
            file.try_lock().unwrap();
            lock = Some(file);
            if fault == "manual_record" {
                let at = client.notices.last().unwrap();
                let request = c::ManualRequest {
                    session: at.session,
                    revision: at.revision.unwrap(),
                    at: c::ManualAt::Halted {
                        run: run.run.clone(),
                        token: held.token,
                    },
                    target: c::ManualTarget::Role("cooler".into()),
                    kind: Known::Known(c::ManualKind::Invoke),
                    member: "start".into(),
                    args: vec![],
                    values: None,
                };
                let denied = client.refused(c::Method::Manual, &request);
                assert_eq!(
                    denied.data.kind,
                    Known::Known(c::ErrorKind::Io),
                    "{denied:?}"
                );
            } else {
                let _: c::StopRequested =
                    client.ok(c::Method::DebugControl, &ctl(c::DebugOperation::KeepPaused));
            }
        }
        "resume" | "resumed_late" => {
            let _: c::StopRequested =
                client.ok(c::Method::DebugControl, &ctl(c::DebugOperation::Continue));
            if fault == "resumed_late" {
                let log = hbs_testkit::peer::journal_path(case.install.driver_std());
                client.journal_line(&log, "naming speed", |s| s.contains("speed"));
                let _: c::BenchObservation = client.ok(
                    c::Method::MakeSafe,
                    &c::BenchConnection {
                        session: opened.session,
                    },
                );
            }
        }
        "manual_overlap" => {
            while !client
                .notices
                .iter()
                .any(|n| n.state == Known::Known(c::BenchPhase::Paused))
            {
                client.read();
            }
            let at = client.notices.last().unwrap();
            let manual = client.send(
                c::Method::Manual,
                &c::ManualRequest {
                    session: at.session,
                    revision: at.revision.unwrap(),
                    at: c::ManualAt::Halted {
                        run: run.run.clone(),
                        token: held.token,
                    },
                    target: c::ManualTarget::Role("cooler".into()),
                    kind: Known::Known(c::ManualKind::Read),
                    member: "speed".into(),
                    args: Vec::new(),
                    values: None,
                },
            );
            let waited = client.received(peer.take().unwrap(), 11);
            let peer = peer.insert(waited);
            for op in [
                c::DebugOperation::Continue,
                c::DebugOperation::StepIn,
                c::DebugOperation::StepOver,
                c::DebugOperation::StepOut,
            ] {
                let reply = client.refused(c::Method::DebugControl, &ctl(op));
                assert_eq!(reply.data.kind, Known::Known(c::ErrorKind::InvalidRequest));
                assert_eq!(reply.data.detail.as_deref(), Some("manual_pending"));
            }
            peer.release_reply();
            let reply = client.response(manual);
            let manual = c::ManualResult::decode(reply.field("result").unwrap())
                .unwrap()
                .value;
            assert_eq!(manual.outcome, Known::Known(c::ManualCompletion::Done));
            let _: c::StopRequested =
                client.ok(c::Method::DebugControl, &ctl(c::DebugOperation::Stop));
        }
        "protocol" => {
            let mut stale = ctl(c::DebugOperation::Continue);
            stale.token = held.token - 1;
            let id = client.send(c::Method::DebugControl, &stale);
            let line = client.response(id);
            let expected =
                include_str!("../../../../../fixtures/s5/control/debug-session.transcript")
                    .lines()
                    .last()
                    .unwrap()
                    .strip_prefix("< ")
                    .unwrap()
                    .replace(r#""rpc:3""#, &id.to_string());
            assert_eq!(line.raw(), format!("{expected}\n"));
            let mut wrong = ctl(c::DebugOperation::StepOver);
            wrong.run.push_str("-other");
            assert_eq!(
                client
                    .refused(c::Method::DebugControl, &wrong)
                    .data
                    .detail
                    .as_deref(),
                Some("no_debug_run")
            );
            assert_eq!(
                client
                    .refused(c::Method::DebugControl, &ctl(c::DebugOperation::Pause))
                    .data
                    .detail
                    .as_deref(),
                Some("invalid_debug_state")
            );
            let mut replace = ctl(c::DebugOperation::ReplaceBreakpoints);
            replace.breakpoints = Some(vec![step.clone()]);
            let _: c::StopRequested = client.ok(c::Method::DebugControl, &replace);
            while !client.debug.iter().any(|d| d.token > held.token) {
                client.read();
            }
            let mut stop = ctl(c::DebugOperation::Stop);
            stop.token = client.debug.last().unwrap().token;
            let _: c::StopRequested = client.ok(c::Method::DebugControl, &stop);
        }
        "expiry" => {}
        _ => panic!("{fault}"),
    }
    // The loss cuts off the held run (`heartbeat`, `eof`), or the input ends after the run while
    // the bench is still connected: either way not the control side's close (J73). A record that
    // cannot be written ends the bench session itself; once its end is observed, the end of the
    // input finds nothing held (0), whichever came first being an event, not a race.
    let record = matches!(fault, "record" | "manual_record");
    if matches!(fault, "heartbeat" | "eof") {
        assert_eq!(client.child.finish().exit_code, LOST_WHILE_HELD);
    } else {
        while client.finished.is_empty() {
            client.read();
        }
        assert_eq!(client.finished[0].complete, !record);
        let code = if record {
            client.until_closed();
            Some(0)
        } else {
            LOST_WHILE_HELD
        };
        assert_eq!(client.child.finish().exit_code, code, "{fault}");
    }
    drop(lock);
    let record = hbs_run_store::read_run(folder).unwrap();
    assert!(record.events.iter().any(|e|matches!(&e.body,EventBody::Pause(p) if p.action==hbs_record::PauseAction::Paused && p.until.is_some())));
    if matches!(fault, "record" | "manual_record") {
        assert!(
            !record
                .events
                .iter()
                .any(|e| matches!(e.body, EventBody::Tail))
        );
    } else {
        assert!(record.events.iter().any(|e|matches!(&e.body,EventBody::EndState(s) if s.role.as_str()=="cooler" && s.state==if fault=="adapter"{hbs_record::EndState::Unknown}else{ hbs_record::EndState::Confirmed })),"{fault}: {record:?}");
        match fault {
            "eof"=>assert!(record.events.iter().any(|e|matches!(&e.body,EventBody::ControlLost(c) if c.reason==ControlLoss::Eof))),
            "heartbeat"=>assert!(record.events.iter().any(|e|matches!(&e.body,EventBody::ControlLost(c) if c.reason==ControlLoss::HeartbeatExpired))),
            "expiry"=>assert!(record.events.iter().any(|e|matches!(&e.body,EventBody::Arm(a) if a.reason.as_ref().is_some_and(|r|r.kind=="pause_expired")))),
            "adapter"=>assert!(record.events.iter().any(|e|matches!(&e.body,EventBody::Connection(c) if c.action==hbs_record::ConnectionAction::Lost))),
            "resume"=>assert!(record.events.iter().any(|e|matches!(&e.body,EventBody::Read(r) if r.reading.as_str()=="speed" && r.values.is_empty() && r.detail.is_some()))),
            _=>{}
        }
    }
    if fault == "resumed_late" {
        let raw =
            fs::read_to_string(hbs_testkit::peer::journal_path(case.install.driver_std())).unwrap();
        let calls:Vec<_>=raw.lines().filter_map(|l|{
            let message=Message::parse(l.as_bytes()).ok()?;
            if !matches!(&message.kind,MessageKind::Request{method,..} if method==hbs_wire::device::Method::DeviceInvoke.as_str()){return None;}
            Some(hbs_wire::device::Invoke::decode(message.field("params").unwrap()).unwrap().value.verb)
        }).collect();
        assert_eq!(
            calls.iter().filter(|v| v.as_str() == "speed").count(),
            1,
            "{raw}"
        );
        assert!(
            !calls.iter().any(|v| v == "start") && calls.iter().any(|v| v == "state"),
            "{raw}"
        );
        assert!(record.events.iter().any(|e| matches!(
            &e.body,
            EventBody::ControlLost(_)
                | EventBody::Arm(hbs_record::ArmEvent {
                    state: hbs_record::ArmState::Disarmed,
                    ..
                })
        )));
    }
    if let Some(peer) = peer {
        peer.finish();
        let bytes = fs::read_to_string(journal).unwrap();
        let calls: Vec<_> = bytes.lines().skip(1).collect();
        assert_eq!(
            calls.iter().filter(|s| **s == "SPEED?").count(),
            usize::from(failed || matches!(fault, "resume" | "manual_overlap")),
            "{bytes}"
        );
        assert!(
            !calls.contains(&"START") && calls.contains(&"STOP") && calls.contains(&"STATE?"),
            "{bytes}"
        );
    }
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    assert!(store.device_locks().unwrap().is_empty() && store.survivors().unwrap().is_empty());
}
macro_rules! case {
    ($name:ident,$fault:literal) => {
        #[test]
        fn $name() {
            if !support::supervised(concat!(
                "bench_run::interactive::debug_faults::",
                stringify!($name)
            )) {
                exercise($fault);
            }
        }
    };
}
case!(
    bench_debug_without_operator_input_expires_to_saved_safety,
    "expiry"
);
case!(
    bench_debug_without_heartbeat_loses_control_while_held,
    "heartbeat"
);
case!(
    bench_debug_driver_exit_while_held_never_starts_the_authored_call,
    "adapter"
);
case!(
    bench_debug_locked_pause_record_stops_without_a_tail,
    "record"
);
case!(
    bench_debug_resumed_read_fault_has_no_retry_or_following_write,
    "resume"
);

case!(
    paused_manual_requested_record_failure_prevents_the_start_byte_and_runs_end_safety,
    "manual_record"
);

case!(
    failed_bench_check_expires_without_operator_input,
    "at_failure_expiry"
);
case!(
    failed_bench_check_loses_heartbeat_before_cleanup,
    "at_failure_heartbeat"
);
case!(
    failed_bench_check_loses_control_eof_before_cleanup,
    "at_failure_eof"
);
case!(
    failed_bench_check_loses_its_adapter_before_cleanup,
    "at_failure_adapter"
);
case!(
    failed_bench_check_kept_with_a_locked_record_runs_safety,
    "at_failure_record"
);

case!(
    late_reply_to_the_resumed_bench_read_cannot_authorize_the_next_line,
    "resumed_late"
);

case!(
    pending_manual_read_refuses_four_resume_operations_without_closing_the_debug_session,
    "manual_overlap"
);

#[test]
fn every_live_button_agrees_with_the_engine_phase_admission() {
    use hbs_debug::{LiveCell, LiveState as S, Operation as O};
    use hbs_engine::{DebugAction as A, DebugPhase as P};
    for entry in hbs_debug::LIVE_TABLE {
        let phase = match entry.state {
            S::Running => P::Running,
            S::AtBreakpoint => P::AtBreakpoint,
            S::Paused => P::Paused,
            S::AtFailure => P::AtFailure,
            S::StopRequested => P::StopRequested,
            S::Ended => P::Ended,
            S::Unknown => {
                assert_eq!(
                    matches!(entry.cell, LiveCell::Send(_)),
                    entry.operation == O::Stop
                );
                continue;
            }
            // The engine still reports stop-requested after the second stop; the studio knows
            // the engine accepted both stops and sends nothing more (S3-C decisions 93.3).
            S::SkippingCleanup => {
                assert!(matches!(entry.cell, LiveCell::Unavailable(_)), "{entry:?}");
                continue;
            }
        };
        let action = match entry.operation {
            O::Continue => A::Continue,
            O::StepIn => A::StepIn,
            O::StepOver => A::StepOver,
            O::StepOut => A::StepOut,
            O::Pause => A::Pause,
            O::Stop => A::Stop,
        };
        assert_eq!(
            phase.allows(&action),
            matches!(entry.cell, LiveCell::Send(_)),
            "{entry:?}"
        );
    }
}

case!(
    debug_engine_refuses_wrong_run_stale_token_and_unavailable_operation_before_replacing_the_set,
    "protocol"
);
