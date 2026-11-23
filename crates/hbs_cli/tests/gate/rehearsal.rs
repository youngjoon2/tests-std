//! One rehearsal drives two actual peer processes and both disk stores.
use super::positions::plan;
use crate::support;
use hbs_engine::*;
use hbs_link::{
    DeviceBinding, EndpointRole, LinkEvent,
    fixtures::{PracticeEndpoint, practice},
    reply::Opened,
    session::Answer,
};
use hbs_machine_store::{read::StoreRoot, write as machine};
use hbs_record::{ArmState, EventBody, JobCheck, fixtures as records};
use hbs_schema::{
    ClockName, Nanos, Source, TimeSpan,
    fixtures::{digest, name, type_id},
};
use std::{collections::VecDeque, fs, path::Path, sync::Arc, time::Duration};

const NOW: Nanos = Nanos(0);
const LABELS: [&str; 2] = ["left", "right"];
fn peer(folder: &Path, label: &str) -> PracticeEndpoint {
    let program = folder.join(format!("{label}.exe"));
    fs::copy(support::built("hbs-peer.exe"), &program).unwrap();
    let path = hbs_testkit::peer::script_path(&program);
    fs::copy(
        support::in_repository(&format!("fixtures/s3/gate/relay_{label}.script")),
        &path,
    )
    .unwrap();
    PracticeEndpoint::ScriptedPeer {
        journal: hbs_testkit::peer::journal_path(&program),
        script: path,
        executable: program,
    }
}

fn session() -> SessionDescription {
    let connections = LABELS
        .iter()
        .map(|&label| SessionConnection {
            name: name(label),
            request_deadline_ms: 1000,
            eof_finish_ms: Some(5000),
            latency_bound_ms: Some(100),
            common_counter: false,
            job: JobCheck {
                connection: label.into(),
                in_job: Err("not queried".into()),
                kill_on_close: Err("not queried".into()),
                breakaway: Err("not queried".into()),
            },
        })
        .collect();
    let devices = LABELS
        .iter()
        .map(|&label| SessionDevice {
            name: name(label),
            connection: name(label),
            endpoint: hbs_engine::SessionEndpoint::resolve(&name(label), &["twin"], &["twin"])
                .unwrap(),
            roles: vec![OpenedRole {
                role: name(label),
                channels: vec!["1".into()],
                groups: vec![],
                ratings: vec![],
            }],
            expected: vec![],
            reported: hbs_bench::ReportedIdentity::NoQuery,
            declared_groups: vec![],
            pack_state: hbs_catalog::PackState::Product,
            verification: vec![],
            protection_readback: false,
        })
        .collect();
    SessionDescription {
        bench: name("example"),
        profile: name("ecu_a"),
        fingerprint: digest('a'),
        test_bundle: None,
        connections,
        devices,
    }
}

fn safety(input: SafetyInput) -> Input {
    Input::Safety(Box::new(input))
}

#[test]
fn a_stalled_peer_keeps_its_intent_while_the_other_confirms_and_settles() {
    if support::supervised(
        "gate::rehearsal::a_stalled_peer_keeps_its_intent_while_the_other_confirms_and_settles",
    ) {
        return;
    }
    let folder = support::case_folder();
    let registry = Arc::new(hbs_catalog::fixtures::std_registry());
    let mut dut = hbs_bench::fixtures::dut_ecu_a();
    let relay = dut
        .roles
        .iter()
        .find(|role| role.name == name("ign"))
        .unwrap()
        .clone();
    dut.roles = LABELS
        .iter()
        .map(|label| hbs_bench::Role {
            name: name(label),
            switches: None,
            ..relay.clone()
        })
        .collect();
    dut.safe_order = Some(LABELS.iter().map(|label| name(label)).collect());
    let text = "uses relay left\nuses relay right\n\ntest Interrupted\n  left.close\n  right.close\n  wait 1s\n";
    let plan = plan(text, &registry, &dut);
    let mut engine = Engine::new(
        plan,
        registry.clone(),
        Arc::new(dut),
        fixtures::rehearsal_config(1000),
    )
    .unwrap();
    let mut host = practice(
        LABELS
            .iter()
            .map(|&label| (name(label), peer(&folder, label), EndpointRole::Simulator))
            .collect(),
    )
    .unwrap();
    let root = StoreRoot::new(folder.join("machine")).unwrap();
    let store = machine::MachineStore::open_writer(root.clone()).unwrap();
    let mut owner = hbs_cli::machine_owner("EXAMPLE_REHEARSAL".into()).unwrap();
    for label in LABELS {
        let stamp = host.process_stamp(&name(label)).unwrap();
        owner.adapters.push(machine::AdapterOwner {
            process: machine::ProcessIdentity {
                pid: stamp.pid,
                created: stamp.created,
            },
            eof_finish_millis: Some(5000),
        });
        let binding = Opened {
            device: "d1".into(),
            endpoint: "twin".into(),
            channel: "1".into(),
            ratings: vec![],
            groups: vec![],
        };
        host.bind_role(&name(label), name(label), binding.clone())
            .unwrap();
        host.bind_device(
            &name(label),
            DeviceBinding {
                name: name(label),
                opened: binding,
                channels: vec!["1".into()],
            },
        )
        .unwrap();
    }
    let mut bench = hbs_bench::fixtures::bench_desk3();
    bench.name = name("example");
    let relay = bench
        .devices
        .iter()
        .find(|d| d.name == name("relay1"))
        .unwrap()
        .clone();
    bench.devices = LABELS
        .iter()
        .enumerate()
        .map(|(i, label)| {
            let mut device = relay.clone();
            device.name = name(label);
            device.address.value = hbs_bench::Address {
                transport: name("tcp"),
                rest: format!("192.0.2.{}:1234", i + 1),
            };
            device
        })
        .collect();
    let session = session();
    let opened = session
        .devices
        .iter()
        .flat_map(|d| d.roles.clone())
        .collect::<Vec<_>>();
    let mut run = hbs_run_store::create_run(
        &folder.join("runs"),
        "20260101T000000Z",
        "00000001",
        Source::Simulated,
    )
    .unwrap();
    run.append(&EventBody::Header(records::header(
        1,
        1,
        records::tool("gate".into(), "1".into()),
        "00000001".into(),
        "20260101T000000Z".into(),
        Source::Simulated,
        ClockName::Engine,
        vec![],
        records::dut_ref(name("ecu_a"), digest('d')),
        digest('a'),
        digest('b'),
        vec![records::input_ref(
            hbs_record::InputKind::Test,
            "gate.hbt".into(),
            digest('c'),
        )],
        LABELS
            .iter()
            .map(|label| records::role_ref(name(label), type_id("relay", 1), Source::Simulated))
            .collect(),
        vec![],
    )))
    .unwrap();
    let mut effects = VecDeque::from(
        engine
            .handle(safety(SafetyInput::SessionOpened { now: NOW, session }))
            .unwrap(),
    );
    let mut stores = 0;
    let mut now = NOW;
    let mut deadline = None;
    let mut settled = false;
    let mut ended = false;
    let mut finished = false;
    for _ in 0..200 {
        let input = if let Some(effect) = effects.pop_front() {
            match effect {
                Effect::Record(body) => {
                    run.append(&body).unwrap();
                    if matches!(body, EventBody::Arm(ref arm) if arm.state == ArmState::Armed) {
                        Some(Input::Started {
                            now,
                            opened: opened.clone(),
                        })
                    } else {
                        None
                    }
                }
                Effect::Call { call, deadline_ms } => {
                    let route = call.role().clone();
                    // Before either first command can reach its peer, its durable
                    // intention must already be visible to a freshly opened store.
                    assert!(
                        machine::MachineStore::open_writer(root.clone())
                            .unwrap()
                            .survivors()
                            .unwrap()
                            .iter()
                            .any(|entry| entry.channel.role == route)
                    );
                    host.invoke(&route, call, deadline_ms).unwrap();
                    None
                }
                Effect::WaitUntil { .. } => {
                    assert_eq!(store.survivors().unwrap().len(), 2);
                    Some(safety(SafetyInput::ControlLost {
                        now,
                        reason: hbs_record::ControlLoss::Eof,
                    }))
                }
                Effect::Safety(SafetyEffect::WakeAt { at }) => {
                    deadline = Some(at);
                    None
                }
                Effect::Safety(effect) => {
                    if let SafetyEffect::EndAdapter { connection } = &effect {
                        assert_eq!(connection, &name("left"));
                        assert!(settled);
                        ended = true;
                    }
                    host.safety_at(now, effect).unwrap();
                    None
                }
                Effect::Finished(end) => {
                    assert_eq!(end, RunEnd::Interrupted);
                    finished = true;
                    break;
                }
                other => panic!("unexpected effect {other:?}"),
            }
        } else if settled && !ended && now == NOW {
            now = deadline.take().unwrap();
            Some(safety(SafetyInput::Wake { now }))
        } else {
            match host
                .next_at(now, Duration::from_secs(10))
                .unwrap()
                .expect("expected a peer or journal event")
            {
                LinkEvent::Device { input, .. } => {
                    if let Input::Safety(ref fact) = input {
                        if ended
                            && matches!(&**fact, SafetyInput::Safed { device, .. } if device == &name("left"))
                        {
                            continue;
                        }
                        if matches!(**fact, SafetyInput::PlanStored { .. }) {
                            stores += 1;
                            if stores == 2 {
                                effects.extend(engine.handle(input).unwrap());
                                let approvals: Vec<_> =
                                    LABELS.iter().map(|label| name(label)).collect();
                                effects.extend(
                                    engine
                                        .handle(safety(SafetyInput::Arm {
                                            now,
                                            request: ArmRequest {
                                                human_requested: true,
                                                permit: None,
                                                fingerprint: digest('a'),
                                                utc_seconds: 100,
                                                approve_unreadable_protection: approvals.clone(),
                                                approve_unverified_safety: approvals,
                                            },
                                        }))
                                        .unwrap(),
                                );
                                continue;
                            }
                        }
                    }
                    Some(input)
                }
                LinkEvent::Answer {
                    answer: Answer::Reply(message),
                    call: Some(call),
                    ..
                } => {
                    let relay = registry.type_by_id(&type_id("relay", 1)).unwrap();
                    let declaration =
                        relay
                            .reading(&call.member)
                            .map(|reading| hbs_link::ReadingDeclaration {
                                fields: reading
                                    .fields
                                    .iter()
                                    .map(|field| hbs_link::FieldDeclaration {
                                        name: field.name.clone(),
                                        value_type: field.value_type.clone(),
                                    })
                                    .collect(),
                                origin: reading.origin,
                            });
                    let reply = hbs_link::reply::invoked(
                        &message,
                        call.kind,
                        declaration.as_ref(),
                        registry.units(),
                    );
                    assert!(matches!(reply, CallReply::Done { .. }), "{reply:?}");
                    Some(Input::Reply {
                        serial: call.serial,
                        reply,
                        at: TimeSpan {
                            start: now,
                            end: now,
                        },
                    })
                }
                LinkEvent::Host(SafetyEffect::Journal {
                    serial,
                    channel,
                    change,
                }) => {
                    if matches!(change, JournalChange::Settle(JournalSettlement::Confirmed)) {
                        assert_eq!(channel.role, name("right"));
                        settled = true;
                    }
                    hbs_cli::persist_journal(
                        &store,
                        &owner,
                        &bench,
                        &name("ecu_a"),
                        &[],
                        channel,
                        change,
                    )
                    .unwrap();
                    let reply = engine
                        .handle(safety(SafetyInput::JournalResult {
                            now,
                            serial,
                            result: Ok(()),
                        }))
                        .unwrap();
                    effects.extend(reply);
                    continue;
                }
                LinkEvent::Diagnostic { .. } => None,
                LinkEvent::Lost { endpoint, .. } if ended && endpoint == name("left") => None,
                other => panic!("unexpected event {other:?}"),
            }
        };
        if let Some(input) = input {
            effects.extend(engine.handle(input).unwrap());
        }
    }
    assert!(finished && settled && ended);
    run.append(&EventBody::Tail).unwrap();
    let folded = hbs_run_store::fold_run(run.folder()).unwrap().result;
    assert!(folded.complete);
    assert_eq!(folded.tests[0].verdict, hbs_schema::Verdict::Aborted);
    assert_eq!(
        hbs_record::exit_code(&folded),
        hbs_record::ExitCode::Unconfirmed
    );
    for (label, state) in [
        ("left", hbs_record::EndState::Unknown),
        ("right", hbs_record::EndState::Confirmed),
    ] {
        assert!(
            folded
                .end_states
                .iter()
                .any(|end| end.role == name(label) && end.channel == "1" && end.state == state)
        );
        let executable = folder.join(format!("{label}.exe"));
        let script = fs::read_to_string(hbs_testkit::peer::script_path(&executable)).unwrap();
        let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&executable)).unwrap();
        assert_eq!(
            journal
                .lines()
                .filter(|line| !line.starts_with('#'))
                .collect::<Vec<_>>(),
            script
                .lines()
                .filter_map(|line| line.strip_prefix("> "))
                .collect::<Vec<_>>()
        );
    }
    let remaining = store.survivors().unwrap();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].channel.role, name("left"));
    assert_eq!(remaining[0].owner, owner);
}
