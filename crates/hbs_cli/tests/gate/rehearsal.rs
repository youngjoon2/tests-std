//! The product control owner, product bench drive and cleanup, with address-free rehearsal peers.
use crate::{
    CliError, HostLimits, Install, MachineLocks, RunRequest, SystemProcesses,
    run_bridge::{Diagnostics, RunBridge},
    session::Host,
};
use hbs_engine::*;
use hbs_link::{
    DeviceBinding, EndpointRole,
    fixtures::{PracticeEndpoint, practice},
    reply::Opened,
};
use hbs_machine_store::{read::StoreRoot, write as machine};
use hbs_record::{JobCheck, fixtures as records};
use hbs_schema::{
    ClockName, Source,
    fixtures::{digest, name, type_id},
};
use std::{fs, path::Path, sync::Arc, time::Duration};
const ID: &str = "00000001";
const LIMIT: hbs_testkit::Limits = hbs_testkit::Limits {
    case: Duration::from_secs(55),
    reap: Duration::from_secs(15),
};
const LABELS: [&str; 2] = ["left", "right"];
fn peer(folder: &Path, label: &str, closed: bool) -> PracticeEndpoint {
    let program = folder.join(format!("{label}.exe"));
    fs::copy(
        std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("hbs-peer.exe"),
        &program,
    )
    .unwrap();
    let path = hbs_testkit::peer::script_path(&program);
    let script = if closed && label == "left" {
        "hbs-transcript 1 closed Gate endpoint\n! exit 23\n".to_owned()
    } else if label == "left" {
        ready(include_str!(
            "../../../../fixtures/s3/gate/relay_left.script"
        ))
    } else {
        ready(include_str!(
            "../../../../fixtures/s3/gate/relay_right.script"
        ))
    };
    fs::write(&path, script).unwrap();
    PracticeEndpoint::ScriptedPeer {
        journal: hbs_testkit::peer::journal_path(&program),
        script: path,
        executable: program,
    }
}

/// `script` (a gate script, G5) with the head directive `! ready` after its format line: the peer
/// journals `# ready` once it serves, a line the journal comparison skips as it skips every `#`
/// line ([`exercise`]).
fn ready(script: &str) -> String {
    let (format, rest) = script.split_once('\n').unwrap();
    format!("{format}\n{}\n{rest}", hbs_testkit::peer::DIRECTIVE_READY)
}

/// Waits until the peer of `label` journaled that it serves ([`ready`]). The engine's limits
/// of the session (1000 ms for a request, its plan storage and its calls) start with the
/// rehearsal and bind the answers of both peers; a peer whose start a loaded machine slowed down
/// past them stored no plan in time and the run ended before the case's position (package
/// LOAD-5). From here the starts are behind those limits: what meets them is a running peer's
/// answer, and the stall the case is about. A line that never comes fails the case, naming the
/// journal, within the case's limit.
fn await_ready(folder: &Path, label: &str) {
    let journal = hbs_testkit::peer::journal_path(&folder.join(format!("{label}.exe")));
    hbs_testkit::wait_for_journal_line(&journal, LIMIT.case, |line| {
        line == hbs_testkit::peer::JOURNAL_READY
    })
    .unwrap_or_else(|error| panic!("{}: {error}", journal.display()));
}

fn session(labels: &[&str]) -> SessionDescription {
    let connections = labels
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
    let devices = labels
        .iter()
        .map(|&label| SessionDevice {
            name: name(label),
            connection: name(label),
            roles: vec![OpenedRole {
                endpoint: "twin".into(),
                role: name(label),
                channels: vec!["1".into()],
                groups: vec![],
                ratings: vec![],
            }],
            expected: vec![],
            reported: hbs_bench::ReportedIdentity::NoQuery,
            declared_groups: vec![],
            pack_state: hbs_catalog::PackState::Product,
            verification: vec![hbs_record::CapabilityVerification {
                capability: hbs_record::Capability::SafetyEof,
                level: hbs_record::VerificationLevel::SelfSimulated,
            }],
            health_declared: false,
            protection_readback: true,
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

fn plan(
    text: &str,
    registry: &hbs_catalog::Registry,
    dut: &hbs_bench::DutProfile,
) -> hbs_plan::RunnablePlan {
    let document = hbs_text::TextDocument::parse(text.as_bytes()).unwrap();
    let parsed = hbs_script::parse(&document);
    let input = digest('c');
    let source = hbs_plan::SourceFile::new(&document, &parsed, &input);
    hbs_plan::build_run(&[hbs_plan::PlanInput {
        files: &[source],
        pack_groups: &[],
        registry,
        dut: Some(hbs_plan::DutInput {
            profile: dut,
            procedures: None,
        }),
        listed: &[],
    }])
    .into_runnable()
    .unwrap_or_else(|plan| panic!("{:?}", plan.diagnostics()))
}
fn perform(
    _: &RunRequest,
    _: &Install,
    _: &str,
    err: &mut Diagnostics,
    bridge: Arc<RunBridge>,
) -> Result<hbs_record::ExitCode, CliError> {
    let folder = std::env::current_dir().unwrap();
    let closed = folder.join("closed-case").is_file();
    let labels = if closed { &LABELS[..1] } else { &LABELS[..] };
    let registry = Arc::new(hbs_catalog::fixtures::std_registry());
    let mut dut = hbs_bench::fixtures::dut_ecu_a();
    let relay = dut
        .roles
        .iter()
        .find(|role| role.name == name("ign"))
        .unwrap()
        .clone();
    dut.roles = labels
        .iter()
        .map(|label| hbs_bench::Role {
            name: name(label),
            switches: None,
            ..relay.clone()
        })
        .collect();
    dut.safe_order = Some(labels.iter().map(|label| name(label)).collect());
    let text = if closed {
        "uses relay left\n\ntest Refused\n  left.close\n"
    } else {
        "uses relay left\nuses relay right\n\ntest Interrupted\n  left.close\n  right.close\n  step Holding\n    wait 60 s\n"
    };
    let plan = plan(text, &registry, &dut);
    let engine = Engine::new(
        plan,
        registry.clone(),
        Arc::new(dut),
        fixtures::rehearsal_config(1000),
    );
    let mut host = practice(
        labels
            .iter()
            .map(|&label| {
                (
                    name(label),
                    peer(&folder, label, closed),
                    EndpointRole::Simulator,
                )
            })
            .collect(),
    )
    .unwrap();
    if !closed {
        for label in labels {
            await_ready(&folder, label);
        }
    }
    let root = StoreRoot::new(folder.join("machine")).unwrap();
    let store = machine::MachineStore::open_writer(root.clone()).unwrap();
    let mut owner = crate::machine_owner("EXAMPLE_REHEARSAL".into()).unwrap();
    let mut routes = Vec::new();
    for &label in labels {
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
        routes.push(super::execute::Route {
            role: name(label),
            device: name(label),
            opened: binding.clone(),
            type_id: type_id("relay", 1),
            per_channel: true,
            // The endpoint reports no group: no hardware protection (FX-D26, `Route::hardware`).
            hardware: false,
        });
        host.bind_device(
            &name(label),
            DeviceBinding {
                name: name(label),
                handle: binding.device,
                channels: vec![(binding.endpoint, "1".into())],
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
    bench.devices = labels
        .iter()
        .enumerate()
        .map(|(i, label)| {
            let mut device = relay.clone();
            device.name = name(label);
            device.address = Some(hbs_schema::Spanned {
                value: hbs_bench::Address {
                    transport: name("tcp"),
                    rest: format!("192.0.2.{}:1234", i + 1),
                },
                range: hbs_text::ByteRange { start: 0, end: 0 },
            });
            device
        })
        .collect();
    if closed {
        let mut ended = host.termination(&name("left")).unwrap();
        hbs_rpc::wait_until(&mut ended, Duration::from_secs(10))
            .expect("left worker terminated before its first plan");
    }
    let session = session(labels);
    let permit = SessionPermit {
        name: name("example_permit"),
        binding: PermitBinding {
            fingerprint: digest('a'),
            bench: name("example"),
            profile: name("ecu_a"),
            identities: labels
                .iter()
                .map(|label| SessionIdentity {
                    device: name(label),
                    state: hbs_bench::IdentityState::NotDeclared,
                    reported: hbs_bench::ReportedIdentity::NoQuery,
                })
                .collect(),
            test_bundle: None,
        },
        expires_utc: 4102444800,
        without_watchdog: true,
    };
    let bound = super::execute::Bound {
        session,
        permit: Some(permit),
        routes,
        targets: labels
            .iter()
            .map(|label| (name(label), Vec::new()))
            .collect(),
        handles: labels
            .iter()
            .map(|label| (name(label), "d1".into()))
            .collect(),
        possibly_live: Vec::new(),
    };
    let keys = bench
        .devices
        .iter()
        .map(|device| machine::DeviceKey::for_device(device).unwrap())
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let locks = MachineLocks::acquire(&root, &keys, owner.clone(), &mut SystemProcesses)?;
    let equipment = super::DriverHost::rehearsal(host, owner, locks);
    let run = hbs_run_store::create_run(
        &folder.join("runs"),
        "20260101T000000Z",
        "00000001",
        Source::Simulated,
    )
    .unwrap();
    // The record version the engine writes for (`hbs_record::RECORD_VERSION`). Under load the
    // stalled endpoint's end can outlast the ladder's step (`end_adapter`, its 1000 ms): the
    // engine records it late (`ended_late`, record version 5, ENG-LATE) and the end states are
    // the same. Before, the header said version 1, whose fold refuses that line (`Misplaced`),
    // and the case failed on the record instead of on what it asserts (package LOAD-5).
    let mut header = records::header(
        hbs_record::RECORD_VERSION,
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
        labels
            .iter()
            .map(|label| records::role_ref(name(label), type_id("relay", 1), Source::Simulated))
            .collect(),
        vec![],
    );
    header.arming = Some(Box::new(hbs_record::ArmingHeader {
        rehearsal: true,
        permit: bound.permit.as_ref().map(|p| p.name.as_str().to_owned()),
        fingerprint: bound.session.fingerprint.clone(),
        jobs: bound
            .session
            .connections
            .iter()
            .map(|c| c.job.clone())
            .collect(),
    }));
    let directory = run.folder().to_path_buf();
    bridge.started(hbs_wire::control::Started {
        target: hbs_wire::Known::Known(hbs_wire::control::Target::Simulated),
        run: ID.into(),
        directory: directory.to_str().unwrap().into(),
        started_utc: "20260101T000000Z".into(),
    });
    let mut host = Host {
        store: run,
        err,
        limits: HostLimits::PRODUCT,
        bridge: Some(bridge),
        power: Default::default(),
        pace: &mut crate::session::unpaced,
    };
    super::execute::run_bound(
        &mut host,
        equipment,
        bound,
        header,
        engine,
        super::execute::BenchContext {
            commands: Vec::new(),
            bench: &bench,
            registry: &registry,
            store: &store,
        },
    )?;
    Ok(hbs_record::exit_code(
        &hbs_run_store::fold_run(&directory).unwrap().result,
    ))
}
#[test]
fn control_entry() {
    if !std::env::args().any(|a| a == "EXAMPLE_GATE_CONTROL") {
        return;
    }
    let install = Install::beside(&std::env::current_exe().unwrap());
    let code = crate::engine_control::engine_with(
        &install,
        crate::engine_stdio().unwrap(),
        "example",
        &mut std::io::stderr(),
        perform,
    )
    .unwrap();
    // The entry's exit code is the engine mode's (J73): the rehearsal the loss cut off ends
    // with a channel whose state is unknown, so its code is 4.
    std::process::exit(i32::from(code as u8));
}
fn exercise(name: &str, heartbeat: bool, closed: bool) {
    if hbs_testkit::supervise(name, LIMIT) == hbs_testkit::Role::Supervisor {
        return;
    }
    let folder = std::env::current_dir().unwrap();
    if closed {
        fs::write(folder.join("closed-case"), []).unwrap();
    }
    let args = [
        "--exact",
        "bench::rehearsal::control_entry",
        "--nocapture",
        "--quiet",
        "--skip",
        "EXAMPLE_GATE_CONTROL",
    ]
    .map(std::ffi::OsString::from);
    let mut frames = include_str!("../../../../fixtures/s3/control/c_stop.transcript")
        .lines()
        .filter_map(|line| line.strip_prefix("> "));
    let mut requests = String::new();
    for line in frames.by_ref().take(2) {
        requests.push_str(line);
        requests.push('\n');
    }
    let mut child = hbs_testkit::start_bounded(
        &std::env::current_exe().unwrap(),
        &args,
        &folder,
        requests.as_bytes(),
        LIMIT,
    );
    let credit = frames.next().unwrap().replace('*', ID) + "\n";
    let finished = hbs_wire::control::Method::Finished.as_str();
    // The control side's lease (FU3-ENG F3): a heartbeat when it is due, at the app's interval,
    // whatever the engine writes, until the case's position (the step `Holding`, or the run's end
    // in the closed case), so that load cannot end the rehearsal before it. From there the
    // heartbeat case lets the lease run out and the others end the input. Before, no heartbeat
    // went at all: a start slowed past 3 s lost its control first and took another path.
    const HEARTBEAT: &[u8] =
        include_bytes!("../../../../fixtures/s4/control/heartbeat.notification");
    let interval = Duration::from_millis(500);
    let mut due = std::time::Instant::now() + interval;
    loop {
        let now = std::time::Instant::now();
        if now >= due {
            child.write(HEARTBEAT);
            due = now + interval;
        }
        let Some(bytes) = child.read_line_before(due) else {
            continue;
        };
        let line = String::from_utf8_lossy(&bytes);
        if line.contains(finished) {
            assert!(closed, "ended before test position: {line}");
            break;
        }
        if line.contains(hbs_wire::control::Method::Progress.as_str()) {
            if line.contains("Holding") {
                break;
            }
            child.write(credit.as_bytes());
        }
    }
    let store = machine::MachineStore::open_writer(StoreRoot::new(folder.join("machine")).unwrap())
        .unwrap();
    if !closed {
        let live = store.survivors().unwrap();
        assert_eq!(live.len(), 2);
        assert!(LABELS.iter().all(|label| {
            live.iter()
                .any(|s| s.channel.role == hbs_schema::fixtures::name(label))
        }));
        if heartbeat {
            loop {
                let line = child.read_line();
                if String::from_utf8_lossy(&line).contains(finished) {
                    break;
                }
            }
        }
    }
    let done = child.finish();
    // J73: a rehearsal the loss cut off (the end of the input, an expired heartbeat) ends with
    // the unknown state of the stalled channel: the engine's code is 4, the record's fold below.
    // The closed case's run ended by itself before the input's end: nothing was held, 0.
    assert_eq!(
        done.exit_code,
        Some(if closed { 0 } else { 4 }),
        "{:?}",
        String::from_utf8_lossy(&done.stderr)
    );
    let directory = folder.join("runs").join("20260101T000000Z-00000001");
    let folded = hbs_run_store::fold_run(&directory).unwrap().result;
    assert!(folded.complete, "{folded:?}");
    let lines = hbs_run_store::read_run(&directory).unwrap();
    let body: Vec<_> = lines.events.iter().map(|e| &e.body).collect();
    if closed {
        let port: Vec<_> = body
            .iter()
            .filter_map(|e| match e {
                hbs_record::EventBody::Connection(c)
                    if c.connection == "left" && c.action == hbs_record::ConnectionAction::Lost =>
                {
                    Some(c)
                }
                _ => None,
            })
            .collect();
        assert_eq!(port.len(), 1);
        assert!(port[0].detail.is_some());
        assert!(folded.tests.is_empty());
        return;
    }
    let reason = if heartbeat {
        hbs_record::ControlLoss::HeartbeatExpired
    } else {
        hbs_record::ControlLoss::Eof
    };
    assert!(
        body.iter()
            .any(|e| matches!(e,hbs_record::EventBody::ControlLost(l) if l.reason==reason))
    );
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
                .any(|e| e.role == hbs_schema::fixtures::name(label)
                    && e.channel == "1"
                    && e.state == state)
        );
        let exe = folder.join(format!("{label}.exe"));
        let script = fs::read_to_string(hbs_testkit::peer::script_path(&exe)).unwrap();
        let observed = fs::read_to_string(hbs_testkit::peer::journal_path(&exe)).unwrap();
        assert_eq!(
            observed
                .lines()
                .filter(|l| !l.starts_with('#'))
                .collect::<Vec<_>>(),
            script
                .lines()
                .filter_map(|l| l.strip_prefix("> "))
                .collect::<Vec<_>>()
        );
    }
    let survivors = store.survivors().unwrap();
    assert_eq!(survivors.len(), 1);
    assert_eq!(
        survivors[0].channel.role,
        hbs_schema::fixtures::name("left")
    );
    assert_eq!(survivors[0].owner.session, "EXAMPLE_REHEARSAL");
}
#[test]
fn a_stalled_peer_keeps_its_intent_while_the_other_confirms_and_settles() {
    exercise(
        "bench::rehearsal::a_stalled_peer_keeps_its_intent_while_the_other_confirms_and_settles",
        false,
        false,
    );
}
#[test]
fn a_lost_heartbeat_drives_the_bench_ladder_and_settles_the_other_device() {
    exercise(
        "bench::rehearsal::a_lost_heartbeat_drives_the_bench_ladder_and_settles_the_other_device",
        true,
        false,
    );
}
#[test]
fn a_refused_product_plan_send_waits_for_one_observed_endpoint_loss() {
    exercise(
        "bench::rehearsal::a_refused_product_plan_send_waits_for_one_observed_endpoint_loss",
        false,
        true,
    );
}
