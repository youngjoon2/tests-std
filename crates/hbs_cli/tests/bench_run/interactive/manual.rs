use super::*;
use c::ManualCompletion as Completion;
use hbs_record::{EventBody, LineOutcome, ManualMember, ManualOutcome, ReadCause, RunFlag};
use hbs_schema::{ClockName, Source};

fn request(
    at: &c::BenchObservation,
    directory: &Path,
    kind: c::ManualKind,
    member: &str,
) -> c::ManualRequest {
    c::ManualRequest {
        session: at.session,
        revision: at.revision.unwrap(),
        at: c::ManualAt::Idle {
            output_parent: directory.to_str().unwrap().into(),
        },
        target: c::ManualTarget::Role("cooler".into()),
        kind: Known::Known(kind),
        member: member.into(),
        args: vec![],
        values: None,
    }
}
fn evidence(
    reply: &c::ManualResult,
    role: &str,
    member: &str,
    mutated: bool,
) -> hbs_run_store::RunRecord {
    let folder = Path::new(&reply.directory);
    let folded = hbs_run_store::fold_run(folder).unwrap();
    assert!(folded.result.complete && folded.result.tests.is_empty());
    let record = hbs_run_store::read_run(folder).unwrap();
    let EventBody::Header(header) = &record.events[0].body else {
        panic!("missing record header")
    };
    assert_eq!(
        (header.target, header.clock),
        (Source::Bench, ClockName::Engine)
    );
    assert!(
        header
            .roles
            .iter()
            .any(|r| r.role.as_str() == role && r.source == Source::Bench && r.driver.is_some())
    );
    assert_eq!(
        header
            .flags
            .iter()
            .any(|f| f == RunFlag::ManualIntervention.as_str()),
        mutated
    );
    assert!(
        header
            .inputs
            .iter()
            .any(|i| i.kind == hbs_record::InputKind::Dut)
    );
    assert!(
        header
            .inputs
            .iter()
            .any(|i| i.kind == hbs_record::InputKind::Type)
    );
    // Record version 5 (judgment J131): the header says each device value's layer, so its inputs
    // hold the bench's bytes (the shared layer; the case has no local layer), as a bench run's.
    assert_eq!(
        header
            .inputs
            .iter()
            .filter(|i| i.kind == hbs_record::InputKind::Bench)
            .count(),
        1
    );
    assert!(
        !header
            .inputs
            .iter()
            .any(|i| i.kind == hbs_record::InputKind::BenchLocal)
    );
    assert!(header.bench.as_ref().is_some_and(|bench| {
        !bench.devices.is_empty()
            && bench.devices.iter().all(|d| {
                d.layer.and_then(|layer| layer.address) == Some(hbs_schema::BenchLayer::Shared)
            })
    }));
    assert!(
        !header
            .inputs
            .iter()
            .any(|i| i.kind == hbs_record::InputKind::Test)
    );
    assert!(matches!(
        &record.events.last().unwrap().body,
        EventBody::Tail
    ));
    let row = record
        .events
        .iter()
        .find(|e| e.n == reply.number)
        .expect("response record number");
    let EventBody::Manual(e) = &row.body else {
        panic!("response points outside manual result")
    };
    assert_eq!(
        (e.clock, e.session, e.role.as_str()),
        (ClockName::Engine, reply.session, role)
    );
    assert!(matches!(&e.member,ManualMember::Read(n)|ManualMember::Verb(n) if n.as_str()==member));
    assert!(e.halted_token.is_none());
    record
}
/// UXR-C4 (ACC-7.46): the second read asks for its values. Its answer holds what the record's
/// `read` event of that request holds (12 rpm, its origin, clock and interval; the first read of
/// the connection was 10 rpm) with the bench as the source; the read that did not ask and the
/// verbs' answers hold none; and the hand transcript's verb that asks is refused as no body of the
/// method, nothing sent. The slips: the values of another read or none, a zero, values on an
/// answer that did not ask, the verb taken.
#[test]
fn manual_idle_read_and_write_use_a_pinned_record_and_only_the_admitted_bytes() {
    if support::supervised(
        "bench_run::interactive::manual::manual_idle_read_and_write_use_a_pinned_record_and_only_the_admitted_bytes",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    let peer = case.peer(
        "manual.bytes",
        &[(7, b"10\n"), (7, b"12\n"), (18, b"STOPPED\n")],
    );
    let files = inputs(&case, case.bench(peer.port()));
    let root = case.folder.join("manual-runs");
    fs::create_dir(&root).unwrap();
    let mut client = Client::open(&case.folder);
    let open: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let read = request(&open, &root, c::ManualKind::Read, "speed");
    let stale = c::ManualRequest {
        revision: read.revision + 1,
        ..read.clone()
    };
    client.refused(c::Method::Manual, &stale);
    let observed: c::ManualResult = client.ok(c::Method::Manual, &read);
    assert_eq!(observed.outcome, Known::Known(Completion::Done));
    let observed_record = evidence(&observed, "cooler", "speed", false);
    assert!(observed_record.events.iter().any(|r|matches!(&r.body,EventBody::Read(s) if s.cause==ReadCause::Manual && s.step.is_none() && s.role.as_str()=="cooler" && s.reading.as_str()=="speed" && s.t.is_some() && s.values.len()==1)));
    assert_eq!(observed.readings, None);
    let valued: c::ManualResult = client.ok(
        c::Method::Manual,
        &c::ManualRequest {
            values: Some(true),
            ..read.clone()
        },
    );
    let valued_record = evidence(&valued, "cooler", "speed", false);
    let recorded: Vec<_> = valued_record
        .events
        .iter()
        .filter_map(|e| match &e.body {
            EventBody::Read(read) => Some(read),
            _ => None,
        })
        .collect();
    let [recorded] = recorded[..] else {
        panic!("not one read: {recorded:?}")
    };
    assert_eq!(recorded.cause, ReadCause::Manual);
    let [field] = &recorded.values[..] else {
        panic!("not one field: {recorded:?}")
    };
    let Some([reading]) = valued.readings.as_deref() else {
        panic!("not one value read: {valued:?}")
    };
    assert!(
        matches!(&reading.value, Some(c::EvidenceValue::Quantity { value, unit })
            if value.to_string() == "12" && unit == "rpm"),
        "{reading:?}"
    );
    assert!(
        matches!(&field.value, hbs_record::LineValue::Known(hbs_schema::Value::Quantity(q))
            if q.value.to_string() == "12"),
        "{field:?}"
    );
    assert_eq!(
        *reading,
        c::MonitorReading {
            role: "cooler".into(),
            reading: "speed".into(),
            field: field.field.as_str().into(),
            value: reading.value.clone(),
            origin: Known::Known(field.origin),
            source: Known::Known(Source::Bench),
            clock: Known::Known(field.clock),
            interval: Some(field.t),
        }
    );
    // A verb asks for no values: the hand request is no body of the method.
    let hand = include_str!("../../../../../fixtures/s16/control/manual-values.transcript")
        .lines()
        .nth(5)
        .and_then(|line| line.strip_prefix("> "))
        .unwrap();
    let hand = Message::parse(hand.as_bytes()).unwrap();
    let verb = client.send_raw(c::Method::Manual, hand.field("params").unwrap().get());
    let verb = client.response(verb);
    let refused = c::ErrorObject::decode(verb.field("error").unwrap())
        .unwrap()
        .value;
    assert_eq!(
        (refused.data.kind, refused.data.detail.as_deref()),
        (
            Known::Known(c::ErrorKind::InvalidRequest),
            Some("invalid_body")
        )
    );
    let denied: c::ManualResult = client.ok(
        c::Method::Manual,
        &request(&open, &root, c::ManualKind::Invoke, "start"),
    );
    assert_eq!(denied.outcome, Known::Known(Completion::GuardRefused));
    assert_eq!(
        denied.detail.as_ref().unwrap(),
        &hbs_schema::Detail {
            kind: "effect_refused".into(),
            text: None
        }
    );
    let denials = evidence(&denied, "cooler", "start", false);
    assert!(
        !denials
            .events
            .iter()
            .any(|e| matches!(&e.body,EventBody::Manual(m) if m.is_intervention()))
    );
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&open));
    let started: c::ManualResult = client.ok(
        c::Method::Manual,
        &request(&armed, &root, c::ManualKind::Invoke, "start"),
    );
    assert_eq!(started.outcome, Known::Known(Completion::Done));
    assert_eq!((denied.readings, &started.readings), (None, &None));
    let mutation = evidence(&started, "cooler", "start", true);
    let events: Vec<_> = mutation
        .events
        .iter()
        .filter_map(|e| {
            if let EventBody::Manual(m) = &e.body {
                Some((e.n, m))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(events.len(), 2);
    assert!(events[0].0 < started.number && events[0].1.is_intervention());
    assert_eq!(events[1].0, started.number);
    assert!(matches!(
        events[1].1.outcome,
        ManualOutcome::Issued {
            outcome: LineOutcome::Done,
            ..
        }
    ));
    assert_eq!(
        fs::read_dir(&root)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.path().join("run.jsonl").is_file())
            .count(),
        4
    );
    let closed: c::BenchObservation = client.ok(
        c::Method::CloseBench,
        &c::BenchConnection {
            session: armed.session,
        },
    );
    assert!(closed.closed);
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
    let bytes = fs::read_to_string(case.folder.join("manual.bytes")).unwrap();
    assert_eq!(
        bytes.lines().skip(1).collect::<Vec<_>>(),
        ["ID?", "SPEED?", "SPEED?", "START", "STOP", "STATE?"]
    );
}

#[test]
fn direct_manual_scope_pins_the_approved_endpoint_limits_and_preserves_project_inputs() {
    if support::supervised(
        "bench_run::interactive::manual::direct_manual_scope_pins_the_approved_endpoint_limits_and_preserves_project_inputs",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The identity query of the connect, the manual read and the manual write are bounded by the
    // call deadline, not the demo pack's 200 ms: on a loaded machine the connect failed
    // (`link_failed`) or an exchange ended `unknown` before the peer's answer was read
    // (package LOAD-2).
    case.patient_driver();
    let peer = case.peer("direct-manual.bytes", &[(7, b"10\n"), (22, b"STOPPED\n")]);
    let path = case.bench(peer.port());
    let bench = fs::read_to_string(&path)
        .unwrap()
        .replace("cooler='fan'", "");
    fs::write(&path, &bench).unwrap();
    let profile = case.project.join("duts/rig_a.dut.toml");
    let dut = "schema=1\nname='rig_a'\n";
    fs::write(&profile, dut).unwrap();
    let mut files = inputs(&case, path.clone());
    let hand = include_str!("../../../../../fixtures/s5/control/manual-scope.transcript")
        .lines()
        .nth(1)
        .unwrap()
        .strip_prefix("> ")
        .unwrap();
    let scope = |max: &str| {
        let msg =
            Message::parse(hand.replace("\"900\"", &format!("\"{max}\"")).as_bytes()).unwrap();
        c::BenchFiles::decode(msg.field("params").unwrap())
            .unwrap()
            .value
            .manual
            .unwrap()
    };
    files.manual = Some(scope("900"));
    let mut client = Client::open(&case.folder);
    let inspected: c::BenchObservation = client.ok(c::Method::Inspect, &files);
    use c::{EvidenceKind as K, EvidenceSource as S};
    assert!(
        inspected
            .evidence
            .iter()
            .any(|r| r.kind == Known::Known(K::RoleType)
                && r.source == Known::Known(S::ManualSession)
                && r.subject.role.as_deref() == Some("aux")
                && r.subject.profile.is_none())
    );
    assert!(
        inspected
            .evidence
            .iter()
            .any(|r| r.kind == Known::Known(K::ProfileValue)
                && r.source == Known::Known(S::ManualSession)
                && r.subject.path.as_deref() == Some("limit.aux_speed.max")
                && r.subject.profile.is_none())
    );
    assert!(
        inspected.devices[0].evidence.iter().any(
            |r| r.kind == Known::Known(K::Wiring) && r.source == Known::Known(S::ManualSession)
        )
    );
    let opened: c::BenchObservation = client.ok(c::Method::Connect, &files);
    assert!(
        opened
            .channels
            .iter()
            .any(|r| r.role.as_deref() == Some("aux")
                && r.device == "fan"
                && r.channel == "ep1"
                && r.endpoint == "ep1")
    );
    let root = case.folder.join("direct-runs");
    fs::create_dir(&root).unwrap();
    let selected = scope("900").target;
    let read = c::ManualRequest {
        target: selected.clone(),
        ..request(&opened, &root, c::ManualKind::Read, "speed")
    };
    let value: c::ManualResult = client.ok(c::Method::Manual, &read);
    assert_eq!(value.outcome, Known::Known(Completion::Done));
    let record = evidence(&value, "aux", "speed", false);
    let EventBody::Header(h) = &record.events[0].body else {
        panic!()
    };
    let pinned = h
        .inputs
        .iter()
        .find(|p| p.kind == hbs_record::InputKind::ManualSession)
        .unwrap();
    assert_eq!(pinned.path, "manual-session.json");
    assert_eq!(
        hbs_run_store::read_input(&root, &pinned.input).unwrap(),
        scope("900").encode().unwrap().get().as_bytes()
    );
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&opened));
    assert_eq!(armed.state, Known::Known(c::BenchPhase::Armed));
    let write = |target, speed: &str| {
        let c::ManualTarget::Endpoint { mut limits, .. } = scope(speed).target else {
            panic!()
        };
        c::ManualRequest {
            target,
            args: vec![("speed".into(), limits.remove(0).max)],
            ..request(&armed, &root, c::ManualKind::Invoke, "set_speed")
        }
    };
    client.refused(
        c::Method::Manual,
        &write(c::ManualTarget::Role("aux".into()), "850"),
    );
    client.refused(c::Method::Manual, &write(scope("999").target, "950"));
    let denied: c::ManualResult = client.ok(c::Method::Manual, &write(selected.clone(), "901"));
    assert_eq!(denied.outcome, Known::Known(Completion::GuardRefused));
    assert_eq!(denied.detail.as_ref().unwrap().kind, "limit_refused");
    evidence(&denied, "aux", "set_speed", false);
    let issued: c::ManualResult = client.ok(c::Method::Manual, &write(selected, "850"));
    assert_eq!(issued.outcome, Known::Known(Completion::Done));
    evidence(&issued, "aux", "set_speed", true);
    let closed: c::BenchObservation = client.ok(
        c::Method::CloseBench,
        &c::BenchConnection {
            session: armed.session,
        },
    );
    assert!(closed.closed);
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
    assert_eq!(fs::read_to_string(path).unwrap(), bench);
    assert_eq!(fs::read_to_string(profile).unwrap(), dut);
    let log = fs::read_to_string(case.folder.join("direct-manual.bytes")).unwrap();
    assert_eq!(
        log.lines().skip(1).collect::<Vec<_>>(),
        ["ID?", "SPEED?", "SPEED 850", "STOP", "STATE?"]
    );
}

#[test]
fn idle_manual_record_and_energize_store_failures_refuse_the_operation_and_safe_the_board() {
    if support::supervised(
        "bench_run::interactive::manual::idle_manual_record_and_energize_store_failures_refuse_the_operation_and_safe_the_board",
    ) {
        return;
    }
    for failure in ["record_disarmed", "record_armed", "intent"] {
        let folder = support::case_folder().join(failure);
        fs::create_dir(&folder).unwrap();
        let case = Case::new(&folder);
        // The peer answers every request in full: the call deadline (5 s, the product's) bounds
        // each exchange, not the demo pack's 200 ms (package LOAD-6).
        case.patient_driver();
        let bytes = case.folder.join("manual-store.bytes");
        let peer = case.peer(
            "manual-store.bytes",
            &[(12, b"STOPPED\n"), (12, b"STOPPED\n")],
        );
        let files = inputs(&case, case.bench(peer.port()));
        let mut client = Client::open(&folder);
        let opened: c::BenchObservation = client.ok(c::Method::Connect, &files);
        let current = if failure == "record_disarmed" {
            opened
        } else {
            client.ok(c::Method::Arm, &approve(&opened))
        };
        let parent = folder.join("request-record");
        let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
        if failure == "intent" {
            fs::create_dir(&parent).unwrap();
            let file = case.root.as_path().join(format!(
                "{}.write-lock",
                hbs_machine_store::format::FileKind::Energize.filename()
            ));
            let guard = fs::File::options()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .open(file)
                .unwrap();
            guard.try_lock().unwrap();
            let result: c::ManualResult = client.ok(
                c::Method::Manual,
                &request(&current, &parent, c::ManualKind::Invoke, "start"),
            );
            assert_eq!(
                result.outcome,
                Known::Known(Completion::NotSent),
                "{result:?}"
            );
            let saved = evidence(&result, "cooler", "start", true);
            assert!(
                saved
                    .events
                    .iter()
                    .any(|e| matches!(&e.body,EventBody::JournalFailure(f) if f.device=="fan"))
            );
            drop(guard);
        } else {
            fs::write(&parent, b"EXAMPLE occupied output").unwrap();
            let why = client.refused(
                c::Method::Manual,
                &request(&current, &parent, c::ManualKind::Read, "speed"),
            );
            assert_eq!(why.data.kind, Known::Known(c::ErrorKind::Io), "{why:?}");
            assert!(
                why.data.detail.as_deref().is_some_and(|d| !d.is_empty()),
                "{why:?}"
            );
        }
        while !client.notices.iter().any(|n| {
            n.session == current.session
                && n.state == Known::Known(c::BenchPhase::SafeConfirmed)
                && n.channels.iter().any(|ch| {
                    ch.role.as_deref() == Some("cooler")
                        && ch.outcome == Some(Known::Known(c::ChannelOutcome::Confirmed))
                })
        }) {
            client.read();
        }
        assert_eq!(
            fs::read_to_string(&bytes)
                .unwrap()
                .lines()
                .skip(1)
                .collect::<Vec<_>>(),
            ["ID?", "STOP", "STATE?"],
            "{failure}"
        );
        assert!(store.survivors().unwrap().is_empty());
        // A manual record that cannot be written ends the bench session itself; once its end is
        // observed, the end of the input finds nothing held (0). A ledger write that fails
        // refuses the operation and keeps the bench connected: its end is the input's (J73).
        let code = if failure == "intent" {
            LOST_WHILE_HELD
        } else {
            client.until_closed();
            Some(0)
        };
        client.child.close_input();
        assert_eq!(client.child.finish().exit_code, code, "{failure}");
        peer.finish();
        assert!(store.device_locks().unwrap().is_empty());
    }
}

#[test]
fn manual_exchange_refusals_timeout_driver_exit_and_control_eof_preserve_the_original_outcome() {
    if support::supervised(
        "bench_run::interactive::manual::manual_exchange_refusals_timeout_driver_exit_and_control_eof_preserve_the_original_outcome",
    ) {
        return;
    }
    let source = include_str!("../../../../../fixtures/s4/control/late-body.peer");
    let failures = include_str!("../../../../../fixtures/s5/control/manual-device-faults.lines");
    for fault in [
        "device_reject",
        "adapter_reject",
        "device_fail",
        "silent",
        "exit",
        "eof",
    ] {
        let folder = support::case_folder().join(fault);
        fs::create_dir(&folder).unwrap();
        let case = Case::new(&folder);
        let exe = case.install.driver_std();
        fs::copy(support::built("hbs-peer.exe"), exe).unwrap();
        let mut script = source.lines().take(8).collect::<Vec<_>>().join("\n") + "\n";
        let early = faults_line(failures, fault);
        script.push_str(early);
        script.push('\n');
        if matches!(fault, "device_reject" | "adapter_reject" | "device_fail") {
            script += &source.lines().skip(11).collect::<Vec<_>>().join("\n");
            script.push('\n');
        }
        fs::write(
            hbs_testkit::peer::script_path(exe),
            script.replace("PACK_DIGEST", f::trust_demo_v2().entries[0].digest.hex()),
        )
        .unwrap();
        let log = hbs_testkit::peer::journal_path(exe);
        let root = folder.join("manual-runs");
        fs::create_dir(&root).unwrap();
        let mut client = Client::open(&folder);
        let open: c::BenchObservation =
            client.ok(c::Method::Connect, &inputs(&case, case.bench(1)));
        // Asked for its values: a read that did not end with the device's answer has none.
        let id = client.send(
            c::Method::Manual,
            &c::ManualRequest {
                values: Some(true),
                ..request(&open, &root, c::ManualKind::Read, "speed")
            },
        );
        client.journal_line(&log, "naming speed", |l| l.contains("speed"));
        let expected = match fault {
            "device_reject" => LineOutcome::DeviceRejected,
            "adapter_reject" => LineOutcome::AdapterRejected,
            "device_fail" => LineOutcome::Failed,
            _ => LineOutcome::Unknown,
        };
        if fault == "eof" {
            client.child.close_input();
        } else {
            let msg = client.response(id);
            let result = c::ManualResult::decode(
                msg.field("result")
                    .unwrap_or_else(|| panic!("{fault}: {}", msg.raw())),
            )
            .unwrap()
            .value;
            let want = match expected {
                LineOutcome::AdapterRejected => Completion::AdapterRejected,
                LineOutcome::DeviceRejected => Completion::DeviceRejected,
                LineOutcome::Failed => Completion::Failed,
                _ => Completion::Unknown,
            };
            assert_eq!(result.outcome, Known::Known(want), "{fault}: {result:?}");
            assert!(result.detail.is_some(), "{result:?}");
            assert_eq!(result.readings, None, "{fault}");
        }
        // The input ends while the bench is still connected (for `eof`, while the call goes).
        let ended = client.child.finish();
        assert_eq!(
            ended.exit_code,
            LOST_WHILE_HELD,
            "{fault}: {}",
            String::from_utf8_lossy(&ended.stderr)
        );
        let records = hbs_run_store::read_run(&support::run_folder(&root)).unwrap();
        let completed: Vec<_> = records
            .events
            .iter()
            .filter_map(|e| match &e.body {
                EventBody::Manual(m) if m.outcome != ManualOutcome::Requested => Some(m),
                _ => None,
            })
            .collect();
        assert_eq!(completed.len(), 1, "{fault}: {records:?}");
        assert!(
            matches!(&completed[0].outcome,ManualOutcome::Issued{outcome,detail:Some(_)} if *outcome==expected),
            "{fault}: {completed:?}"
        );
        let journal = fs::read_to_string(log).unwrap();
        let calls:Vec<_>=journal.lines().filter_map(|l| {
            let m=Message::parse(l.as_bytes()).ok()?;
            if !matches!(m.kind,MessageKind::Request{ref method,..} if method == hbs_wire::device::Method::DeviceInvoke.as_str()){ return None; }
            Some(hbs_wire::device::Invoke::decode(m.field("params").unwrap()).unwrap().value.verb)
        }).collect();
        assert_eq!(
            calls.iter().filter(|v| v.as_str() == "speed").count(),
            1,
            "{fault}: {calls:?}"
        );
        assert!(
            calls.iter().all(|v| v == "speed" || v == "state"),
            "{calls:?}"
        );
        let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
        assert!(store.device_locks().unwrap().is_empty() && store.survivors().unwrap().is_empty());
    }
}
fn faults_line<'a>(fixture: &'a str, key: &str) -> &'a str {
    fixture
        .lines()
        .skip(1)
        .filter_map(|line| line.split_once('|'))
        .find(|(name, _)| *name == key)
        .unwrap_or_else(|| panic!("missing fault {key}"))
        .1
}
