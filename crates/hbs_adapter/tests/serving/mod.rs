mod support;
use futures::{StreamExt, executor::block_on};
use hbs_wire::{
    Known,
    device::{self, Body, ErrorKind, Method, OpenMode, SafeReasonKind},
    session,
};
use support::*;

/// Executable expectations are grouped by rig scenario in the versioned hand transcript.
fn rig_rows(case: &str) -> Vec<&'static str> {
    let mut lines = include_str!("../../../../fixtures/s3/adapter/rig-journal.cases").lines();
    assert_eq!(lines.next(), Some("hbs-adapter-rig-cases 1"));
    let header = format!("case {case}");
    assert!(lines.by_ref().any(|line| line == header), "{case}");
    let rows: Vec<_> = lines
        .take_while(|line| !line.starts_with("case "))
        .collect();
    assert!(!rows.is_empty());
    rows
}

fn check_journal(case: &str, journal: &str, stderr: &str, exit: i64) {
    let mut remaining = journal.lines();
    for row in rig_rows(case) {
        if let Some(line) = row.strip_prefix("expect ") {
            assert!(
                remaining.by_ref().any(|actual| actual == line),
                "{case}: {line} in {journal}"
            );
        } else if let Some(code) = row.strip_prefix("expect_exit ") {
            assert_eq!(exit, code.parse::<i64>().unwrap());
        } else if let Some(prefix) = row.strip_prefix("forbid ") {
            let forbidden = |line: &str| {
                line == prefix
                    || line
                        .strip_prefix(prefix)
                        .is_some_and(|tail| tail.starts_with(' '))
            };
            assert!(!journal.lines().any(forbidden));
            assert!(
                !stderr
                    .lines()
                    .any(|line| forbidden(line.strip_prefix("hbs-adapter: ").unwrap_or(line))),
                "{stderr}"
            );
        } else {
            panic!("unknown rig expectation {row}");
        }
    }
}
#[test]
fn eof_replays_saved_order_from_idle_blocked_and_grace_and_reaps_the_process() {
    if supervised(
        "serving::eof_replays_saved_order_from_idle_blocked_and_grace_and_reaps_the_process",
    ) {
        return;
    }
    for case in ["idle", "blocked", "grace"] {
        let (mut connection, mut events, journal) = launch(case);
        open(&mut connection, "EXAMPLE1", OpenMode::Normal);
        plan(
            &mut connection,
            "EXAMPLE1",
            &[
                ("a", "off", 0, if case == "grace" { 50 } else { 0 }),
                ("b", "off", 0, 0),
            ],
        );
        let call = if case != "idle" {
            let call = pending(&mut connection, Method::DeviceInvoke, &call("wait", 3000));
            entered(&mut events);
            Some(call)
        } else {
            None
        };
        let (code, journal, stderr, _) = finish(connection, events, journal);
        assert_eq!(code, 0, "{case}: {stderr}");
        check_journal(
            if case == "idle" {
                "idle"
            } else {
                "blocked_or_grace"
            },
            &journal,
            &stderr,
            code,
        );
        let safety: Vec<_> = journal
            .lines()
            .filter(|line| line.starts_with("safe "))
            .collect();
        assert_eq!(safety, ["safe EXAMPLE1 a off", "safe EXAMPLE1 b off"]);
        assert!(stderr.contains("eof-safe EXAMPLE1 1 off commanded\nhbs-adapter: eof-safe EXAMPLE1 2 off commanded\nhbs-adapter: eof-safe end\n"));
        assert!(journal.ends_with("close EXAMPLE1\nend 0\n"));
        if call.is_some() {
            assert_eq!(journal.matches("cancel c1\n").count(), 1);
            assert!(
                journal.find("released c1").unwrap() < journal.find("safe EXAMPLE1 a").unwrap()
            );
        }
    }
}

#[test]
fn explicit_and_eof_share_refusal_reasons_and_continue_after_the_first_failure() {
    if supervised(
        "serving::explicit_and_eof_share_refusal_reasons_and_continue_after_the_first_failure",
    ) {
        return;
    }
    let (mut connection, events, journal) = launch("safe-failure");
    open(&mut connection, "EXAMPLE1", OpenMode::Normal);
    plan(
        &mut connection,
        "EXAMPLE1",
        &[("a", "fail", 0, 0), ("b", "off", 0, 0)],
    );
    let done: device::SafeDone = answer(
        &mut connection,
        Method::DeviceSafe,
        &device::Safe {
            device: "EXAMPLE1".into(),
            deadline_ms: 1000,
        },
    );
    assert!(!done.channels[0].commanded);
    assert!(done.channels[1].commanded);
    assert_eq!(
        done.channels[0].reason.as_ref().unwrap().kind,
        Known::Known(SafeReasonKind::DeviceRejected)
    );
    let (code, journal, stderr, _) = finish(connection, events, journal);
    check_journal("safe_failure", &journal, &stderr, code);
    assert_eq!(code, 71);
    assert_eq!(journal.matches("safe EXAMPLE1 a fail").count(), 2);
    assert_eq!(journal.matches("safe EXAMPLE1 b off").count(), 2);
    assert!(stderr.contains("not commanded (device_rejected): hand refusal␍␊EXAMPLE\n"));
    assert!(stderr.contains("eof-safe end\n"));
}

#[test]
fn absent_empty_and_closed_devices_are_distinct_and_do_not_create_safety_commands() {
    if supervised(
        "serving::absent_empty_and_closed_devices_are_distinct_and_do_not_create_safety_commands",
    ) {
        return;
    }
    let (mut connection, events, journal) = launch("idle");
    for id in ["EXAMPLE1", "EXAMPLE2", "EXAMPLE3"] {
        open(&mut connection, id, OpenMode::Normal);
    }
    plan(&mut connection, "EXAMPLE2", &[]);
    let _: device::Empty = answer(
        &mut connection,
        Method::DeviceClose,
        &device::Close {
            device: "EXAMPLE3".into(),
        },
    );
    let (code, journal, stderr, _) = finish(connection, events, journal);
    assert_eq!(code, 70);
    assert!(!journal.contains("safe "));
    assert!(
        stderr.contains("eof-safe EXAMPLE1 no plan\nhbs-adapter: eof-safe EXAMPLE2 empty plan\n")
    );
    assert!(!stderr.contains("eof-safe EXAMPLE3"));
    assert_eq!(journal.matches("close EXAMPLE3").count(), 1);
    let (connection, events, journal) = launch("idle");
    let (code, _, stderr, _) = finish(connection, events, journal);
    assert_eq!(code, 0);
    assert!(stderr.contains("eof-safe end\n"));
    assert!(!stderr.contains("no plan"));
}

#[test]
fn safe_only_refuses_normal_callbacks_and_unknown_or_duplicate_bodies_leave_connection_usable() {
    if supervised(
        "serving::safe_only_refuses_normal_callbacks_and_unknown_or_duplicate_bodies_leave_connection_usable",
    ) {
        return;
    }
    let (mut connection, events, journal) = launch("idle");
    open(&mut connection, "EXAMPLE1", OpenMode::SafeOnly);
    plan(&mut connection, "EXAMPLE1", &[]);
    let result = error(
        block_on(pending(
            &mut connection,
            Method::DeviceInvoke,
            &call("read", 1000),
        ))
        .unwrap(),
    );
    assert_eq!(result.data.kind, Known::Known(ErrorKind::Rejected));
    let health = error(
        block_on(pending(
            &mut connection,
            Method::DeviceHealth,
            &device::Health {
                device: "EXAMPLE1".into(),
            },
        ))
        .unwrap(),
    );
    assert_eq!(health.data.kind, Known::Known(ErrorKind::Rejected));
    let subscribed = error(
        block_on(pending(
            &mut connection,
            Method::DeviceSubscribe,
            &device::Subscribe {
                device: "EXAMPLE1".into(),
                endpoint: "supply".into(),
                stream: "alarm".into(),
                channel: Some("a".into()),
                credit: 1,
            },
        ))
        .unwrap(),
    );
    assert_eq!(subscribed.data.kind, Known::Known(ErrorKind::Rejected));
    let unknown = error(
        block_on(
            connection
                .request("example.unknown", Some(&device::Empty {}.encode().unwrap()))
                .unwrap(),
        )
        .unwrap(),
    );
    assert_eq!(unknown.data.kind, Known::Known(ErrorKind::Unsupported));
    let mut fixture = include_str!("../../../../fixtures/s3/adapter/invalid-bodies.lines").lines();
    assert_eq!(fixture.next(), Some("hbs-adapter-invalid-bodies 1"));
    let duplicate = fixture.next().unwrap();
    let duplicate = hbs_rpc::RawValue::from_string(duplicate.into()).unwrap();
    let duplicate = error(
        block_on(
            connection
                .request(Method::DeviceHealth.as_str(), Some(&duplicate))
                .unwrap(),
        )
        .unwrap(),
    );
    assert_eq!(duplicate.data.kind, Known::Known(ErrorKind::Rejected));
    assert!(duplicate.data.detail.unwrap().contains("DuplicateKey"));
    let _: device::SafeDone = answer(
        &mut connection,
        Method::DeviceSafe,
        &device::Safe {
            device: "EXAMPLE1".into(),
            deadline_ms: 1000,
        },
    );
    let (code, journal, _, _) = finish(connection, events, journal);
    assert_eq!(code, 0);
    assert!(!journal.contains("invoke "));
    assert!(!journal.contains("health "));
    assert!(!journal.contains("subscribe "));
}

#[test]
fn expired_call_is_unknown_once_and_eof_cancels_the_still_running_worker() {
    if supervised("serving::expired_call_is_unknown_once_and_eof_cancels_the_still_running_worker")
    {
        return;
    }
    let (mut connection, mut events, journal) = launch("blocked");
    open(&mut connection, "EXAMPLE1", OpenMode::Normal);
    plan(&mut connection, "EXAMPLE1", &[("a", "off", 0, 0)]);
    let pending = pending(&mut connection, Method::DeviceInvoke, &call("wait", 100));
    entered(&mut events);
    assert_eq!(
        error(block_on(pending).unwrap()).data.kind,
        Known::Known(ErrorKind::OutcomeUnknown)
    );
    let (code, journal, _, _) = finish(connection, events, journal);
    assert_eq!(code, 0);
    assert_eq!(journal.matches("invoke EXAMPLE1 c1 wait").count(), 1);
    assert_eq!(journal.matches("safe EXAMPLE1 a off").count(), 1);
}

#[test]
fn stream_credit_and_mark_are_bounded_and_eof_is_independent_of_missing_credit() {
    if supervised(
        "serving::stream_credit_and_mark_are_bounded_and_eof_is_independent_of_missing_credit",
    ) {
        return;
    }
    let (mut connection, mut events, journal) = launch("stream");
    open(&mut connection, "EXAMPLE1", OpenMode::Normal);
    plan(&mut connection, "EXAMPLE1", &[("a", "off", 0, 0)]);
    let subscribed: device::Subscribed = answer(
        &mut connection,
        Method::DeviceSubscribe,
        &device::Subscribe {
            device: "EXAMPLE1".into(),
            endpoint: "supply".into(),
            stream: "alarm".into(),
            channel: Some("a".into()),
            credit: 1,
        },
    );
    let first = match block_on(events.next()).unwrap() {
        hbs_rpc::Event::Message(message) => {
            device::Event::decode(message.field("params").unwrap())
                .unwrap()
                .value
        }
        other => panic!("{other:?}"),
    };
    assert_eq!(first.seq, 1);
    assert!(first.through.is_none());
    assert_eq!(first.items[0].t.earliest, None);
    assert_eq!(
        first.items[0].clock,
        Known::Known(hbs_schema::ClockName::Adapter)
    );
    let mark = pending(
        &mut connection,
        Method::DeviceMark,
        &device::Mark {
            subscription: subscribed.subscription.clone(),
        },
    );
    let _: device::SafeDone = answer(
        &mut connection,
        Method::DeviceSafe,
        &device::Safe {
            device: "EXAMPLE1".into(),
            deadline_ms: 1000,
        },
    );
    notify(
        &connection,
        Method::DeviceCredit,
        &device::Credit {
            subscription: subscribed.subscription.clone(),
            credit: 2,
        },
    );
    let marked: device::Marked = result(block_on(mark).unwrap());
    assert_eq!(marked.mark_seq, 3);
    let (code, _, _, messages) = finish(connection, events, journal);
    assert_eq!(code, 0);
    assert_eq!(messages.len(), 2);
    let mut events = vec![first];
    for message in messages {
        events.push(
            device::Event::decode(message.field("params").unwrap())
                .unwrap()
                .value,
        );
    }
    for row in rig_rows("stream") {
        let (field, expected) = row.split_once(' ').unwrap();
        match field {
            "expect_items" => {
                let mut items = Vec::new();
                for event in &events {
                    for item in &event.items {
                        let [(name, value)] = item.data.as_slice() else {
                            panic!("expected one text value")
                        };
                        assert_eq!(name, "text");
                        items.push(value.value.get());
                    }
                }
                assert_eq!(
                    items,
                    expected
                        .split_whitespace()
                        .map(|word| format!(r#""{word}""#))
                        .collect::<Vec<_>>()
                );
            }
            "expect_seq" => assert_eq!(
                events.iter().map(|e| e.seq).collect::<Vec<_>>(),
                expected
                    .split_whitespace()
                    .map(|n| n.parse::<u64>().unwrap())
                    .collect::<Vec<_>>()
            ),
            "expect_credit_per_message" => {
                assert_eq!(expected.parse::<usize>().unwrap(), 1);
                assert_eq!(events.len(), 3); // one initial credit plus two granted after the mark
                assert!(events.iter().all(|e| e.items.len() == 1));
            }
            "expect_clock" => assert!(
                events
                    .iter()
                    .flat_map(|e| &e.items)
                    .all(|i| i.clock == Known::Known(hbs_schema::ClockName::Adapter))
                    && expected == "adapter"
            ),
            "expect_through" => {
                assert!(events.iter().all(|e| e.through.is_none()) && expected == "absent")
            }
            _ => panic!("unknown stream expectation {row}"),
        }
    }
    let (mut connection, events, journal) = launch("stream");
    open(&mut connection, "EXAMPLE1", OpenMode::Normal);
    plan(&mut connection, "EXAMPLE1", &[("a", "off", 0, 0)]);
    let subscribed: device::Subscribed = answer(
        &mut connection,
        Method::DeviceSubscribe,
        &device::Subscribe {
            device: "EXAMPLE1".into(),
            endpoint: "supply".into(),
            stream: "alarm".into(),
            channel: Some("a".into()),
            credit: 0,
        },
    );
    let mark = pending(
        &mut connection,
        Method::DeviceMark,
        &device::Mark {
            subscription: subscribed.subscription,
        },
    );
    let (code, journal, _, messages) = finish(connection, events, journal);
    assert_eq!(code, 0);
    assert!(messages.is_empty());
    assert!(journal.contains("safe EXAMPLE1 a off"));
    drop(mark);
}

#[test]
fn urgent_safe_and_cancel_pass_queued_normal_work_and_unknown_cancel_has_no_callback() {
    if supervised(
        "serving::urgent_safe_and_cancel_pass_queued_normal_work_and_unknown_cancel_has_no_callback",
    ) {
        return;
    }
    let (mut connection, mut events, journal) = launch("blocked");
    open(&mut connection, "EXAMPLE1", OpenMode::Normal);
    plan(&mut connection, "EXAMPLE1", &[("a", "off", 0, 0)]);
    let invoke = pending(&mut connection, Method::DeviceInvoke, &call("wait", 3000));
    entered(&mut events);
    let mut normals = Vec::new();
    for _ in 0..4 {
        normals.push(pending(
            &mut connection,
            Method::DeviceHealth,
            &device::Health {
                device: "EXAMPLE1".into(),
            },
        ));
    }
    let safe = pending(
        &mut connection,
        Method::DeviceSafe,
        &device::Safe {
            device: "EXAMPLE1".into(),
            deadline_ms: 2000,
        },
    );
    notify(
        &connection,
        Method::DeviceCancel,
        &device::Cancel { call: "c1".into() },
    );
    let safe_done: device::SafeDone = result(block_on(safe).unwrap());
    assert!(safe_done.channels[0].commanded);
    let invoked: device::Invoked = result(block_on(invoke).unwrap());
    assert_eq!(invoked.outcome, Known::Known(device::Outcome::Done));
    for normal in normals {
        let health: device::HealthDone = result(block_on(normal).unwrap());
        assert_eq!(health.status, Known::Known(device::HealthStatus::Unknown));
        assert!(health.detail.unwrap().contains("no independent health"));
    }
    notify(
        &connection,
        Method::DeviceCancel,
        &device::Cancel { call: "c1".into() },
    );
    notify(
        &connection,
        Method::DeviceCancel,
        &device::Cancel {
            call: "unknown".into(),
        },
    );
    let (code, journal, _, _) = finish(connection, events, journal);
    assert_eq!(code, 0);
    assert_eq!(journal.matches("cancel c1\n").count(), 1);
    assert!(!journal.contains("cancel unknown"));
    assert!(journal.find("safe EXAMPLE1").unwrap() < journal.find("health EXAMPLE1").unwrap());
}

#[test]
fn tunnel_input_unblocks_device_io_and_values_keep_adapter_time_and_raw_error_bytes() {
    if supervised(
        "serving::tunnel_input_unblocks_device_io_and_values_keep_adapter_time_and_raw_error_bytes",
    ) {
        return;
    }
    let (mut connection, mut events, journal) = launch("blocked");
    open(&mut connection, "EXAMPLE1", OpenMode::Normal);
    plan(&mut connection, "EXAMPLE1", &[("a", "off", 0, 0)]);
    let invoke = pending(&mut connection, Method::DeviceInvoke, &call("tunnel", 3000));
    let mut saw_entry = false;
    let tunnel = loop {
        let hbs_rpc::Event::Message(message) = block_on(events.next()).unwrap() else {
            panic!("expected tunnel or log");
        };
        match &message.kind {
            hbs_rpc::MessageKind::Notification { method }
                if method == Method::TunnelWrite.as_str() =>
            {
                break device::TunnelWrite::decode(message.field("params").unwrap())
                    .unwrap()
                    .value;
            }
            hbs_rpc::MessageKind::Notification { method } if method == Method::Log.as_str() => {
                saw_entry = true
            }
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(tunnel.bytes, [0, 255, 13, 10]);
    notify(
        &connection,
        Method::TunnelRead,
        &device::TunnelRead {
            tunnel: tunnel.tunnel,
            bytes: tunnel.bytes,
        },
    );
    let invoked: device::Invoked = result(block_on(invoke).unwrap());
    let value = &invoked.values[0].1;
    assert_eq!(value.clock, Known::Known(hbs_schema::ClockName::Adapter));
    assert_eq!(value.origin, Known::Known(hbs_schema::Origin::Commanded));
    assert!(value.t.earliest.unwrap() <= value.t.latest);
    let raw = error(
        block_on(pending(
            &mut connection,
            Method::DeviceInvoke,
            &call("raw_error", 1000),
        ))
        .unwrap(),
    );
    assert_eq!(
        raw.data.detail.as_deref(),
        Some(
            rig_rows("raw_error")
                .as_slice()
                .first()
                .unwrap()
                .strip_prefix("expect_detail ")
                .unwrap()
        )
    );
    let (code, journal, _, messages) = finish(connection, events, journal);
    assert_eq!(code, 0);
    assert!(journal.contains("tunnel-read tunnel:EXAMPLE 4"));
    assert_eq!(messages.len(), if saw_entry { 1 } else { 2 });
}

#[test]
fn an_uncancellable_callback_hits_the_process_deadline_without_overlapping_safety_io() {
    if supervised(
        "serving::an_uncancellable_callback_hits_the_process_deadline_without_overlapping_safety_io",
    ) {
        return;
    }
    let (mut connection, mut events, journal) = launch("blocked");
    open(&mut connection, "EXAMPLE1", OpenMode::Normal);
    plan(&mut connection, "EXAMPLE1", &[("a", "off", 0, 0)]);
    let invoke = pending(
        &mut connection,
        Method::DeviceInvoke,
        // Its request deadline exceeds the bounded supervisor. Only adapter EOF ends this case.
        &call("uncancellable", 3_600_000),
    );
    entered(&mut events);
    let (code, journal, stderr, _) = finish(connection, events, journal);
    check_journal("uncancellable", &journal, &stderr, code);
    assert_eq!(code, 72);
    assert!(journal.contains("invoke EXAMPLE1 c1 uncancellable"));
    assert!(!journal.contains("released c1"));
    assert!(!journal.contains("safe "));
    assert_eq!(journal.matches("cancel c1").count(), 1);
    assert!(!stderr.contains("eof-safe end"));
    drop(invoke);
}

#[test]
fn shutdown_safes_then_closes_and_flushes_before_exit_and_failed_kick_safes_too() {
    if supervised(
        "serving::shutdown_safes_then_closes_and_flushes_before_exit_and_failed_kick_safes_too",
    ) {
        return;
    }
    let (mut connection, events, journal) = launch("idle");
    open(&mut connection, "EXAMPLE1", OpenMode::Normal);
    plan(&mut connection, "EXAMPLE1", &[("a", "off", 0, 0)]);
    let _: device::Empty = answer(&mut connection, Method::Shutdown, &device::Empty {});
    let (code, journal, _, _) = finish(connection, events, journal);
    assert_eq!(code, 0);
    assert!(journal.ends_with("safe EXAMPLE1 a off\nclose EXAMPLE1\nend 0\n"));
    let (mut connection, events, journal) = launch("idle");
    open(&mut connection, "EXAMPLE1", OpenMode::Normal);
    plan(&mut connection, "EXAMPLE1", &[("a", "off", 0, 0)]);
    notify(
        &connection,
        Method::DeviceKick,
        &device::Kick {
            device: "EXAMPLE1".into(),
        },
    );
    // The failed kick itself ends this process, without closing stdin to trigger safety.
    block_on(connection.wait()).unwrap();
    let (code, journal, stderr, _) = finish(connection, events, journal);
    assert_eq!(code, 74);
    assert!(journal.contains("safe EXAMPLE1 a off"));
    assert!(stderr.contains("Unsupported"));
}

#[test]
fn safe_only_reads_a_declared_observation_in_its_saved_plan() {
    if supervised("serving::safe_only_reads_a_declared_observation_in_its_saved_plan") {
        return;
    }
    let (mut connection, events, journal) = launch("idle");
    open(&mut connection, "EXAMPLE1", OpenMode::SafeOnly);
    plan(&mut connection, "EXAMPLE1", &[("a", "off", 0, 0)]);
    let read: device::Invoked = answer(&mut connection, Method::DeviceInvoke, &call("state", 1000));
    assert_eq!(read.outcome, Known::Known(device::Outcome::Done));
    let (code, journal, _, _) = finish(connection, events, journal);
    assert_eq!(code, 0);
    assert!(journal.contains("invoke EXAMPLE1 c1 state"));
}

#[test]
fn safe_only_refuses_a_read_on_a_channel_outside_its_plan() {
    if supervised("serving::safe_only_refuses_a_read_on_a_channel_outside_its_plan") {
        return;
    }
    let (mut connection, events, journal) = launch("idle");
    open(&mut connection, "EXAMPLE1", OpenMode::SafeOnly);
    plan(&mut connection, "EXAMPLE1", &[("a", "off", 0, 0)]);
    let mut request = call("state", 1000);
    request.channel = Some("b".into());
    let rejected =
        error(block_on(pending(&mut connection, Method::DeviceInvoke, &request)).unwrap());
    assert_eq!(rejected.data.kind, Known::Known(ErrorKind::Rejected));
    let (code, journal, _, _) = finish(connection, events, journal);
    assert_eq!(code, 0);
    assert!(!journal.contains("invoke EXAMPLE1 c1"));
}

#[test]
fn safe_only_refuses_a_read_with_arguments() {
    if supervised("serving::safe_only_refuses_a_read_with_arguments") {
        return;
    }
    let (mut connection, events, journal) = launch("idle");
    open(&mut connection, "EXAMPLE1", OpenMode::SafeOnly);
    plan(&mut connection, "EXAMPLE1", &[("a", "off", 0, 0)]);
    let mut request = call("state", 1000);
    request.args.push((
        "input".into(),
        device::ArgValue {
            value: raw("true"),
            unit: None,
            kind: Some(Known::Known(device::ValueKind::Bool)),
        }
        .into(),
    ));
    let rejected =
        error(block_on(pending(&mut connection, Method::DeviceInvoke, &request)).unwrap());
    assert_eq!(rejected.data.kind, Known::Known(ErrorKind::Rejected));
    let (code, journal, _, _) = finish(connection, events, journal);
    assert_eq!(code, 0);
    assert!(!journal.contains("invoke EXAMPLE1 c1"));
}

/// The four requests of a session of `device`, with their methods.
fn session_requests(
    connection: &mut hbs_rpc::Connection,
    device: &str,
) -> Vec<(Method, hbs_rpc::PendingResponse)> {
    let device = || device.to_owned();
    let (call, session_id) = (|| "c1".to_owned(), || "r1".to_owned());
    let deadline_ms = 1000;
    let mut all = Vec::new();
    let method = Method::DeviceSessionStart;
    let body = session::SessionStart {
        device: device(),
        endpoint: "supply".into(),
        call: call(),
        session: "profile".into(),
        session_id: session_id(),
        channel: Some("a".into()),
        args: Vec::new(),
        deadline_ms,
        artifact_dir: None,
    };
    all.push((method, pending(connection, method, &body)));
    let method = Method::DeviceSessionUpdate;
    let body = session::SessionUpdate {
        device: device(),
        call: call(),
        session_id: session_id(),
        args: Vec::new(),
        deadline_ms,
    };
    all.push((method, pending(connection, method, &body)));
    let method = Method::DeviceSessionRead;
    let body = session::SessionRead {
        device: device(),
        call: call(),
        session_id: session_id(),
        deadline_ms,
    };
    all.push((method, pending(connection, method, &body)));
    let method = Method::DeviceSessionStop;
    let body = session::SessionStop {
        device: device(),
        call: call(),
        session_id: session_id(),
        deadline_ms,
    };
    all.push((method, pending(connection, method, &body)));
    all
}

/// Package P3-N3W: the runtime reads bundle E and runs none of it. A start is `unsupported` (no
/// driver here declares a session), in a safe-only device `rejected`; an update, a read and a stop
/// of a session it does not know are `rejected`, and so is each on a device that is not open and
/// each whose params do not read. None reaches the driver. Catches a start answered `done`, a stop
/// of nothing answered `stopped`, and a request left without an answer.
#[test]
fn every_request_of_a_session_is_refused_before_the_driver() {
    if supervised("serving::every_request_of_a_session_is_refused_before_the_driver") {
        return;
    }
    let (mut connection, events, journal) = launch("idle");
    open(&mut connection, "EXAMPLE1", OpenMode::Normal);
    open(&mut connection, "EXAMPLE2", OpenMode::SafeOnly);
    for (device, started) in [
        ("EXAMPLE1", ErrorKind::Unsupported),
        ("EXAMPLE2", ErrorKind::Rejected),
        ("EXAMPLE9", ErrorKind::Rejected),
    ] {
        for (method, reply) in session_requests(&mut connection, device) {
            let expected = if method == Method::DeviceSessionStart {
                started
            } else {
                ErrorKind::Rejected
            };
            let refused = error(block_on(reply).unwrap());
            assert_eq!(
                refused.data.kind,
                Known::Known(expected),
                "{device} {method:?}"
            );
            let empty = pending(&mut connection, method, &device::Empty {});
            let refused = error(block_on(empty).unwrap());
            assert_eq!(refused.data.kind, Known::Known(ErrorKind::Rejected));
        }
    }
    // No safety plan was stored, and none was needed to refuse.
    let (_, journal, _, _) = finish(connection, events, journal);
    let calls: Vec<_> = journal
        .lines()
        .filter(|line| !line.starts_with("hbs-adapter-journal "))
        .filter(|line| !line.starts_with("close ") && !line.starts_with("end "))
        .collect();
    assert_eq!(calls, ["open EXAMPLE1 normal", "open EXAMPLE2 safe_only"]);
}

/// A plan that stops a session, also by the name of a declared safety verb, is refused over the
/// connection, and what runs on `device.safe` and on EOF is the plan stored before: channel `a`
/// alone. Catches the entry run as a verb on channel `b` in either path, and a plan stored without
/// its session.
#[test]
fn a_plan_that_stops_a_session_leaves_the_stored_plan_to_safe_and_eof() {
    if supervised("serving::a_plan_that_stops_a_session_leaves_the_stored_plan_to_safe_and_eof") {
        return;
    }
    let (mut connection, events, journal) = launch("idle");
    open(&mut connection, "EXAMPLE1", OpenMode::Normal);
    plan(&mut connection, "EXAMPLE1", &[("a", "off", 0, 0)]);
    let entry = |session: Option<&str>| device::SafePlanEntry {
        endpoint: "supply".into(),
        channel: "b".into(),
        target: "off".into(),
        delay_ms: 0,
        grace_ms: 0,
        session_id: session.map(str::to_owned),
    };
    for plan in [
        vec![entry(Some("r1"))],
        vec![entry(Some("r1")), entry(None)],
    ] {
        let body = device::SafePlan {
            device: "EXAMPLE1".into(),
            revision: 2,
            plan,
        };
        let refused = pending(&mut connection, Method::DeviceSafePlan, &body);
        let refused = error(block_on(refused).unwrap());
        assert_eq!(refused.data.kind, Known::Known(ErrorKind::Unsupported));
    }
    let done: device::SafeDone = answer(
        &mut connection,
        Method::DeviceSafe,
        &device::Safe {
            device: "EXAMPLE1".into(),
            deadline_ms: 1000,
        },
    );
    assert_eq!((done.channels.len(), done.sessions), (1, None));
    assert!(done.channels[0].commanded && done.channels[0].channel == "a");
    let (code, journal, stderr, _) = finish(connection, events, journal);
    assert_eq!(code, 0, "{stderr}");
    let safety: Vec<_> = journal
        .lines()
        .filter(|line| line.starts_with("safe "))
        .collect();
    assert_eq!(safety, ["safe EXAMPLE1 a off", "safe EXAMPLE1 a off"]);
}

/// A call with a folder for artifacts (`unsupported`) or with a secret's marker in place of an
/// argument (`rejected`) does not reach the driver. Catches the folder ignored, so that the call
/// would seem to have made no artifact, and a marker handed to a driver as an argument.
#[test]
fn a_call_with_a_folder_or_a_marker_does_not_reach_the_driver() {
    if supervised("serving::a_call_with_a_folder_or_a_marker_does_not_reach_the_driver") {
        return;
    }
    let (mut connection, events, journal) = launch("idle");
    open(&mut connection, "EXAMPLE1", OpenMode::Normal);
    plan(&mut connection, "EXAMPLE1", &[("a", "off", 0, 0)]);
    let mut folder = call("state", 1000);
    folder.artifact_dir = Some(r"C:\EXAMPLE\c1".into());
    let mut marker = call("state", 1000);
    let name = hbs_schema::Name::new("diag_key").unwrap();
    marker.args.push((
        "key".into(),
        session::ArgSlot::Marker(session::SecretMarker::Stored(name)),
    ));
    for (request, kind) in [
        (folder, ErrorKind::Unsupported),
        (marker, ErrorKind::Rejected),
    ] {
        let refused = pending(&mut connection, Method::DeviceInvoke, &request);
        let refused = error(block_on(refused).unwrap());
        assert_eq!(refused.data.kind, Known::Known(kind), "{request:?}");
    }
    let (code, journal, _, _) = finish(connection, events, journal);
    assert_eq!(code, 0);
    assert!(!journal.contains("invoke "), "{journal}");
}

#[test]
fn safe_only_refuses_a_verb_on_its_saved_channel() {
    if supervised("serving::safe_only_refuses_a_verb_on_its_saved_channel") {
        return;
    }
    let (mut connection, events, journal) = launch("idle");
    open(&mut connection, "EXAMPLE1", OpenMode::SafeOnly);
    plan(&mut connection, "EXAMPLE1", &[("a", "off", 0, 0)]);
    let mut request = call("state", 1000);
    request.verb = "off".into();
    let rejected =
        error(block_on(pending(&mut connection, Method::DeviceInvoke, &request)).unwrap());
    assert_eq!(rejected.data.kind, Known::Known(ErrorKind::Rejected));
    let (code, journal, _, _) = finish(connection, events, journal);
    assert_eq!(code, 0);
    assert!(!journal.contains("invoke EXAMPLE1 c1"));
}

#[test]
fn overflowing_a_lossless_stream_runs_stored_safety_before_exit() {
    if supervised("serving::overflowing_a_lossless_stream_runs_stored_safety_before_exit") {
        return;
    }
    let (mut connection, events, journal) = launch("overflow");
    open(&mut connection, "EXAMPLE1", OpenMode::Normal);
    plan(&mut connection, "EXAMPLE1", &[("a", "off", 0, 0)]);
    let _request = pending(
        &mut connection,
        Method::DeviceSubscribe,
        &device::Subscribe {
            device: "EXAMPLE1".into(),
            endpoint: "supply".into(),
            stream: "alarm".into(),
            channel: Some("a".into()),
            credit: 0,
        },
    );
    // Leave stdin open. Only loss of the stream can take the rig through saved safety and exit.
    let exit = block_on(connection.wait()).unwrap().code.unwrap();
    assert_eq!(exit, i64::from(hbs_adapter::AdapterExit::Io.code()));
    let (_, journal, diagnostics, _) = finish(connection, events, journal);
    assert!(journal.contains("safe EXAMPLE1 a off"));
    assert!(diagnostics.contains("eof-safe end"));
}

#[test]
fn driver_discovery_crosses_the_process_without_opening_a_device_or_registering_safety() {
    if supervised(
        "serving::driver_discovery_crosses_the_process_without_opening_a_device_or_registering_safety",
    ) {
        return;
    }
    let (mut connection, events, journal) = launch("idle");
    let listed: device::DiscoveryResult = answer(
        &mut connection,
        Method::DriverDiscover,
        &device::DiscoveryQuery {
            driver: "example.bridge".into(),
            transport: "hid".into(),
        },
    );
    assert_eq!(
        listed.candidates,
        [device::DiscoveryCandidate {
            address: "hid:location=EXAMPLE-PORT".into(),
            hint: device::DiscoveryHint {
                location: Some("EXAMPLE-PORT".into()),
                ..Default::default()
            }
        }]
    );
    let absent: device::DiscoveryResult = answer(
        &mut connection,
        Method::DriverDiscover,
        &device::DiscoveryQuery {
            driver: "example.bridge".into(),
            transport: "serial".into(),
        },
    );
    assert!(absent.candidates.is_empty());
    let (code, journal, stderr, _) = finish(connection, events, journal);
    assert_eq!(code, 0, "{stderr}");
    assert_eq!(
        journal
            .lines()
            .filter(|l| l.starts_with("discover "))
            .collect::<Vec<_>>(),
        [
            "discover example.bridge hid",
            "discover example.bridge serial"
        ]
    );
    assert!(!journal.lines().any(|l| {
        ["open ", "safe ", "invoke "]
            .iter()
            .any(|prefix| l.starts_with(prefix))
    }));
}
