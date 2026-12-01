use super::opening::{Fault, method_of};
use super::*;
use hbs_wire::device::Method;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Position {
    Safe,
    Confirm,
    Body,
}

fn faults(position: Position) {
    let method = if position == Position::Safe {
        Method::DeviceSafe
    } else {
        Method::DeviceInvoke
    };
    for fault in [
        Fault::Refused,
        Fault::Silent,
        Fault::ChildExit,
        Fault::ControlEof,
    ] {
        let folder = support::case_folder().join(format!("{position:?}-{fault:?}"));
        fs::create_dir(&folder).unwrap();
        let case = Case::new(&folder);
        let exe = case.install.driver_std();
        fs::copy(support::built("hbs-peer.exe"), exe).unwrap();
        let template = include_str!("../../../../../fixtures/s4/control/safety-fault.peer");
        let mut lines: Vec<_> = template
            .lines()
            .take(if position == Position::Confirm { 9 } else { 7 })
            .map(str::to_owned)
            .collect();
        lines.push(format!("> {}", method.as_str()));
        if fault == Fault::Refused {
            let refusal = template.lines().nth(10).unwrap();
            lines.push(if position == Position::Confirm {
                refusal.to_owned()
            } else {
                refusal.replace("rpc:5", "rpc:4")
            });
        }
        lines.push(
            if fault == Fault::ChildExit {
                "! exit 19"
            } else {
                "! hold"
            }
            .into(),
        );
        let bytes = (lines.join("\n") + "\n")
            .replace("PACK_DIGEST", f::trust_demo_v2().entries[0].digest.hex());
        fs::write(hbs_testkit::peer::script_path(exe), bytes).unwrap();
        let req = case.request(
            1,
            "uses demo.fan cooler\n\ntest Speed\n  expect cooler.speed == 10rpm +- 1rpm\n",
            "runs",
        );
        let files = inputs(&case, req.bench.clone());
        let mut client = Client::open(&folder);
        let opened: c::BenchObservation = client.ok(c::Method::Connect, &files);
        let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&opened));
        assert_eq!(armed.state, Known::Known(c::BenchPhase::Armed));
        let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
        let lock = store.device_locks().unwrap();
        assert_eq!(lock.len(), 1);
        let id = c::BenchConnection {
            session: opened.session,
        };
        let start = super::safety::run_request(&case, &req, id.session);
        let operation = if position == Position::Body {
            let _: c::Started = match client.ok(c::Method::Start, &start) {
                c::StartReply::Started(data) => data,
                other => panic!("{other:?}"),
            };
            None
        } else {
            Some(client.send(
                if position == Position::Safe {
                    c::Method::MakeSafe
                } else {
                    c::Method::CloseBench
                },
                &id,
            ))
        };
        let log = hbs_testkit::peer::journal_path(exe);
        client.journal_line(&log, method.as_str(), |line| {
            method_of(line) == Some(method)
        });
        if fault == Fault::ControlEof {
            client.child.close_input();
        } else {
            let report = if let Some(n) = operation {
                let message = client.response(n);
                c::BenchObservation::decode(
                    message
                        .field("result")
                        .unwrap_or_else(|| panic!("{fault:?} {position:?}: {}", message.raw())),
                )
                .unwrap()
                .value
            } else {
                while client.finished.is_empty()
                    || !client
                        .notices
                        .iter()
                        .any(|s| s.state == Known::Known(c::BenchPhase::SafeUnconfirmed))
                {
                    client.read();
                }
                client
                    .notices
                    .iter()
                    .rev()
                    .find(|s| s.state == Known::Known(c::BenchPhase::SafeUnconfirmed))
                    .unwrap()
                    .clone()
            };
            assert_eq!(
                report.state,
                Known::Known(c::BenchPhase::SafeUnconfirmed),
                "{report:?}"
            );
            super::opening::assert_first_failure(&report, fault, "fan");
            assert!(!report.closed && report.idle_time.is_none());
            assert_eq!(
                report.channels[0].outcome,
                Some(Known::Known(c::ChannelOutcome::Unknown))
            );
            assert!(
                report.channels[0]
                    .detail
                    .as_deref()
                    .is_some_and(|s| s.contains("restart_failed")),
                "{:?}",
                report.channels
            );
            assert_eq!(store.device_locks().unwrap(), lock);
            assert!(client.refused(c::Method::Keep, &id).data.detail.is_some());
            assert!(matches!(
                client.ok(c::Method::Start, &start),
                c::StartReply::NotStarted(_)
            ));
        }
        // The input ends while the bench is still connected (for `ControlEof`, during the call).
        // The end of the input during the run's held read cuts the run off, its channel's end not
        // confirmed: the engine's code is that run's 4, before any other code (J73).
        let code = if fault == Fault::ControlEof && position == Position::Body {
            Some(4)
        } else {
            LOST_WHILE_HELD
        };
        let done = client.child.finish();
        assert_eq!(
            done.exit_code,
            code,
            "{position:?} {fault:?}: {}",
            String::from_utf8_lossy(&done.stderr)
        );
        let journal = fs::read_to_string(&log).unwrap();
        let methods: Vec<_> = journal.lines().filter_map(method_of).collect();
        assert_eq!(
            &methods[..3],
            &[
                Method::Initialize,
                Method::DeviceOpen,
                Method::DeviceSafePlan
            ]
        );
        assert_eq!(
            methods.iter().filter(|m| **m == method).count(),
            1,
            "{methods:?}"
        );
        assert!(!methods.contains(&Method::DeviceClose), "{methods:?}");
        assert!(store.device_locks().unwrap().is_empty() && store.survivors().unwrap().is_empty());
        if position == Position::Body {
            let run = hbs_run_store::read_run(&support::run_folder(&req.run.out)).unwrap();
            assert!(
                run.events
                    .iter()
                    .all(|e| e.source == hbs_schema::Source::Bench)
            );
            assert!(run.events.iter().any(|e| matches!(&e.body,hbs_record::EventBody::EndState(s) if s.role.as_str()=="cooler" && s.state==hbs_record::EndState::Unknown)));
            let reads: Vec<_> = run
                .events
                .iter()
                .filter_map(|event| match &event.body {
                    hbs_record::EventBody::Read(read) if read.reading.as_str() == "speed" => {
                        Some(read)
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(reads.len(), 1, "{fault:?}: {reads:?}");
            let read = reads[0];
            assert!(
                read.values.is_empty() && read.detail.is_some(),
                "{fault:?}: {read:?}"
            );
            assert!(
                matches!(
                    read.outcome,
                    hbs_record::ActionOutcome::Issued(
                        hbs_record::LineOutcome::AdapterRejected | hbs_record::LineOutcome::Unknown
                    )
                ),
                "{fault:?}: {read:?}"
            );
            if fault == Fault::Refused {
                assert!(
                    read.detail
                        .as_ref()
                        .and_then(|d| d.text.as_deref())
                        .is_some_and(|s| s.contains("EXAMPLE_REFUSAL")),
                    "{read:?}"
                );
            }
            if fault == Fault::ControlEof {
                assert!(run.events.iter().any(|e| matches!(&e.body,hbs_record::EventBody::ControlLost(l) if l.reason==hbs_record::ControlLoss::Eof)));
            }
        }
    }
}
#[test]
fn idle_safe_refused_silent_exited_or_interrupted_never_confirms_the_channel() {
    if !support::supervised(
        "bench_run::interactive::exchange_faults::idle_safe_refused_silent_exited_or_interrupted_never_confirms_the_channel",
    ) {
        faults(Position::Safe);
    }
}
#[test]
fn idle_confirmation_refused_silent_exited_or_interrupted_preserves_the_open_owner() {
    if !support::supervised(
        "bench_run::interactive::exchange_faults::idle_confirmation_refused_silent_exited_or_interrupted_preserves_the_open_owner",
    ) {
        faults(Position::Confirm);
    }
}
#[test]
fn running_read_refused_silent_exited_or_interrupted_preserves_the_cause_and_disarms() {
    if !support::supervised(
        "bench_run::interactive::exchange_faults::running_read_refused_silent_exited_or_interrupted_preserves_the_cause_and_disarms",
    ) {
        faults(Position::Body);
    }
}

#[test]
fn a_silent_or_malformed_identity_reply_never_supplies_an_identity_or_a_plan() {
    if support::supervised(
        "bench_run::interactive::exchange_faults::a_silent_or_malformed_identity_reply_never_supplies_an_identity_or_a_plan",
    ) {
        return;
    }
    for (which, reply) in [
        ("silent", &b""[..]),
        ("malformed", &b"NOT_THE_EXPECTED_FRAME\n"[..]),
    ] {
        let folder = support::case_folder().join(which);
        fs::create_dir(&folder).unwrap();
        let case = Case::new(&folder);
        case.driver();
        let peer = hbs_testkit::loopback_peer(
            vec![hbs_testkit::Exchange {
                receive: 4,
                reply: reply.to_vec(),
            }],
            &folder.join("identity.bytes"),
            Duration::from_secs(15),
        );
        let files = inputs(&case, case.bench(peer.port()));
        let mut client = Client::open(&folder);
        let denial = client.refused(c::Method::Connect, &files);
        assert!(
            denial.data.detail.as_deref().is_some_and(|s| !s.is_empty()),
            "{denial:?}"
        );
        assert!(!client.notices.iter().any(|n| {
            n.devices
                .iter()
                .any(|d| d.identity == Known::Known(c::DeviceIdentity::Matched))
        }));
        let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
        assert_eq!(client.child.finish().exit_code, Some(0));
        peer.finish();
        assert_eq!(
            fs::read_to_string(folder.join("identity.bytes"))
                .unwrap()
                .lines()
                .skip(1)
                .collect::<Vec<_>>(),
            ["ID?"]
        );
        let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
        assert!(store.device_locks().unwrap().is_empty() && store.survivors().unwrap().is_empty());
    }
}

#[test]
fn a_body_reply_delivered_after_cancel_cannot_confirm_safety_or_rearm_the_session() {
    if support::supervised(
        "bench_run::interactive::exchange_faults::a_body_reply_delivered_after_cancel_cannot_confirm_safety_or_rearm_the_session",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    let exe = case.install.driver_std();
    fs::copy(support::built("hbs-peer.exe"), exe).unwrap();
    let script = include_str!("../../../../../fixtures/s4/control/late-body.peer")
        .replace("PACK_DIGEST", f::trust_demo_v2().entries[0].digest.hex());
    fs::write(hbs_testkit::peer::script_path(exe), script).unwrap();
    let req = case.request(
        1,
        "uses demo.fan cooler\n\ntest Late\n  expect cooler.speed == 10rpm +- 1rpm\n",
        "runs",
    );
    let mut client = Client::open(&case.folder);
    let open: c::BenchObservation =
        client.ok(c::Method::Connect, &inputs(&case, req.bench.clone()));
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&open));
    let id = c::BenchConnection {
        session: armed.session,
    };
    let select = super::safety::run_request(&case, &req, id.session);
    let c::StartReply::Started(started) = client.ok(c::Method::Start, &select) else {
        panic!("run did not start")
    };
    let log = hbs_testkit::peer::journal_path(exe);
    client.journal_line(&log, Method::DeviceInvoke.as_str(), |line| {
        method_of(line) == Some(Method::DeviceInvoke)
    });
    let safe: c::BenchObservation = client.ok(c::Method::MakeSafe, &id);
    assert_eq!(
        safe.state,
        Known::Known(c::BenchPhase::SafeConfirmed),
        "{safe:?}"
    );
    assert_eq!(safe.session, id.session);
    assert_eq!(
        safe.channels[0].outcome,
        Some(Known::Known(c::ChannelOutcome::Confirmed))
    );
    assert!(safe.idle_time.is_none());
    while client.finished.is_empty() {
        client.read();
    }
    let record = hbs_run_store::read_run(Path::new(&started.directory)).unwrap();
    let folded = hbs_record::fold(&record.events).unwrap();
    assert_eq!(folded.end_states[0].state, hbs_record::EndState::Confirmed);
    assert_ne!(folded.tests[0].verdict, hbs_schema::Verdict::Pass);
    assert!(matches!(
        client.ok(c::Method::Start, &select),
        c::StartReply::NotStarted(_)
    ));
    let close: c::BenchObservation = client.ok(c::Method::CloseBench, &id);
    assert!(close.closed && close.session == id.session);
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    let journal = fs::read_to_string(log).unwrap();
    let methods: Vec<_> = journal
        .lines()
        .filter_map(|line| {
            let message = Message::parse(line.as_bytes()).ok()?;
            match &message.kind {
                MessageKind::Notification { method } | MessageKind::Request { method, .. } => {
                    Method::parse(method)
                }
                _ => None,
            }
        })
        .collect();
    assert_eq!(
        &methods[3..9],
        &[
            Method::DeviceInvoke,
            Method::DeviceCancel,
            Method::DeviceSafe,
            Method::DeviceInvoke,
            Method::DeviceSafe,
            Method::DeviceInvoke
        ],
        "{methods:?}"
    );
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    assert!(store.survivors().unwrap().is_empty() && store.device_locks().unwrap().is_empty());
}
