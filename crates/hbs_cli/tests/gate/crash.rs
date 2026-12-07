#![cfg(test)]
use crate::support;
use futures::{StreamExt, executor::block_on};
use hbs_rpc::{Connection, DevicePolicy, Environment, Event, Intake, LaunchSpec, Termination};
use hbs_wire::{
    Known, RawJson,
    device::{self, Body, Method},
};
use std::{
    fs,
    io::{Read, Write},
    time::Duration,
};

const LIMIT: Duration = Duration::from_secs(20);
const MARKER: &str = "GATE_CRASH_OWNER:";
/// The control side's heartbeat, and how long the test waits before it sends the next one: the
/// app's interval (`hbs_engine_client::HEARTBEAT_INTERVAL_MS`), well inside the 3 s lease.
const HEARTBEAT: &[u8] = include_bytes!("../../../../fixtures/s4/control/heartbeat.notification");
const HEARTBEAT_SLICE: Duration = Duration::from_millis(500);
fn answer<T: Body>(connection: &mut Connection, method: Method, body: &impl Body) -> T {
    let mut response = connection
        .request(method.as_str(), Some(&body.encode().unwrap()))
        .unwrap();
    let message = hbs_rpc::wait_until(&mut response, LIMIT).unwrap().unwrap();
    T::decode(message.field("result").unwrap()).unwrap().value
}

#[test]
fn owner_entry() {
    let Some(case) = std::env::args().find_map(|arg| arg.strip_prefix(MARKER).map(str::to_owned))
    else {
        return;
    };
    let folder = std::env::current_dir().unwrap();
    let eof_first = case == "idle-eof-first";
    let rig_case = if eof_first { "idle" } else { &case };
    let mut args = vec![
        "--case".into(),
        rig_case.into(),
        "--journal".into(),
        folder.join("adapter.journal").into_os_string(),
    ];
    if !eof_first {
        args.push("--after-owner-exit".into());
    }
    let (mut adapter, mut events) = block_on(hbs_rpc::connect_device(
        LaunchSpec {
            executable: support::built("hbs-adapter-rig.exe"),
            args,
            cwd: folder,
            environment: Environment::ExplicitOnly(Vec::new()),
            termination: Termination::SafeOnEof,
        },
        DevicePolicy {
            classify: |_| Intake::Normal,
            reserve: 4,
        },
    ))
    .unwrap();
    let _: device::Initialized = answer(
        &mut adapter,
        Method::Initialize,
        &device::Initialize {
            protocol: 1,
            host: device::PeerInfo {
                name: "EXAMPLE_HOST".into(),
                version: "1".into(),
            },
            manifest_sha256: "a".repeat(64),
        },
    );
    let opened: device::DeviceOpened = answer(
        &mut adapter,
        Method::DeviceOpen,
        &device::DeviceOpen {
            instance: "EXAMPLE1".into(),
            driver: "EXAMPLE_DRIVER".into(),
            address: "tunnel:EXAMPLE".into(),
            unit: None,
            settings: RawJson::new(hbs_rpc::RawValue::from_string("{}".into()).unwrap()),
            target: None,
            mode: Known::Known(device::OpenMode::Normal),
            deadline_ms: 3000,
        },
    );
    assert_eq!(opened.device, "EXAMPLE1");
    let _: device::SafePlanStored = answer(
        &mut adapter,
        Method::DeviceSafePlan,
        &device::SafePlan {
            device: "EXAMPLE1".into(),
            revision: 1,
            plan: ["a", "b"]
                .into_iter()
                .map(|channel| device::SafePlanEntry {
                    endpoint: "supply".into(),
                    channel: channel.into(),
                    target: "off".into(),
                    delay_ms: 0,
                    grace_ms: if case == "grace" { 50 } else { 0 },
                    session_id: None,
                })
                .collect(),
        },
    );
    let pending = if rig_case != "idle" {
        let body = device::Invoke {
            device: "EXAMPLE1".into(),
            endpoint: "supply".into(),
            call: "c1".into(),
            verb: if case == "grace" { "load" } else { "wait" }.into(),
            channel: Some("a".into()),
            args: Vec::new(),
            deadline_ms: 5000,
            artifact_dir: None,
        };
        let pending = adapter
            .request(Method::DeviceInvoke.as_str(), Some(&body.encode().unwrap()))
            .unwrap();
        loop {
            match hbs_rpc::wait_until(&mut events.next(), LIMIT)
                .unwrap()
                .unwrap()
            {
                Event::Message(message) => {
                    let log = device::Log::decode(message.field("params").unwrap())
                        .unwrap()
                        .value;
                    if log.text == "invoke-entered c1" {
                        break;
                    }
                }
                event => panic!("callback entry: {event:?}"),
            }
        }
        Some(pending)
    } else {
        None
    };
    if eof_first {
        // Keep the owner's readers alive until the adapter has observed EOF and exited.
        adapter.close_stdin();
        let end = adapter.reap_within(LIMIT);
        assert!(
            matches!(
                end,
                hbs_rpc::Reaped::Exited(hbs_rpc::Exit { code: Some(0) })
            ),
            "{end:?}"
        );
    }
    // Marker is after the saved-plan reply and callback-entry event, not a time delay.
    println!("EXAMPLE_ENGINE_READY");
    std::io::stdout().flush().unwrap();
    let mut bytes = Vec::new();
    std::io::stdin().read_to_end(&mut bytes).unwrap();
    drop(pending);
    panic!("the supervising test must end the owner, not close its input");
}

#[test]
fn ending_only_the_engine_owner_keeps_the_adapter_alive_for_saved_plan_and_flash_grace() {
    if support::supervised(
        "gate::crash::ending_only_the_engine_owner_keeps_the_adapter_alive_for_saved_plan_and_flash_grace",
    ) {
        return;
    }
    for case in ["idle-eof-first", "idle", "blocked", "grace"] {
        let folder = support::case_folder().join(case);
        fs::create_dir(&folder).unwrap();
        // Kernel handle teardown is not an atomic observation across the three pipes.
        // Release the fixture's safety callback only once the owner is signalled dead.
        let barrier = (case != "idle-eof-first").then(|| {
            let barrier = fs::File::create_new(folder.join("owner-exit.barrier")).unwrap();
            barrier.lock().unwrap();
            barrier
        });
        let args = [
            "--exact",
            "gate::crash::owner_entry",
            "--nocapture",
            "--quiet",
            "--skip",
            &format!("{MARKER}{case}"),
        ]
        .into_iter()
        .map(std::ffi::OsString::from)
        .collect::<Vec<_>>();
        let mut owner = hbs_testkit::start_bounded(
            &std::env::current_exe().unwrap(),
            &args,
            &folder,
            b"",
            support::PROGRAM,
        );
        owner.end_root_after(b"EXAMPLE_ENGINE_READY");
        if let Some(barrier) = barrier {
            barrier.unlock().unwrap();
        }
        let ended = owner.finish();
        assert_eq!(ended.exit_code, Some(99));
        let journal = fs::read_to_string(folder.join("adapter.journal")).unwrap();
        assert_eq!(
            journal
                .lines()
                .filter(|line| line.starts_with("safe "))
                .collect::<Vec<_>>(),
            ["safe EXAMPLE1 a off", "safe EXAMPLE1 b off"],
            "{case}: {journal}"
        );
        // Both orders complete the same plan; the parent's reader is gone only in
        // the owner-first case, giving the adapter its separate diagnostic IO exit.
        let expected_end = if case == "idle-eof-first" {
            "close EXAMPLE1\nend 0\n"
        } else {
            "close EXAMPLE1\nend 74\n"
        };
        assert!(journal.ends_with(expected_end), "{case}: {journal}");
        if matches!(case, "blocked" | "grace") {
            assert_eq!(journal.matches("cancel c1\n").count(), 1);
            assert!(
                journal.find("released c1").unwrap() < journal.find("safe EXAMPLE1 a").unwrap()
            );
        }
    }
}

#[test]
fn ending_the_real_engine_keeps_its_simulator_alive_to_finish_the_saved_plan() {
    if support::supervised(
        "gate::crash::ending_the_real_engine_keeps_its_simulator_alive_to_finish_the_saved_plan",
    ) {
        return;
    }
    let folder = support::case_folder();
    let executable = support::frozen_install(&folder.join("install"), support::Simulator::Real);
    let simulator = executable.with_file_name("hbs-sim.exe");
    fs::copy(support::built("hbs-sim-faults.exe"), &simulator).unwrap();
    fs::copy(
        support::in_repository("fixtures/s3/gate/no_reply.faults.toml"),
        simulator.with_file_name("hbs-sim.exe.faults"),
    )
    .unwrap();
    let project = support::project(&folder.join("project"));
    let transcript = include_str!("../../../../fixtures/s3/control/c_stop.transcript");
    let requests = transcript
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .take(2)
        .map(|line| hbs_rpc::Message::parse(line.as_bytes()).unwrap())
        .collect::<Vec<_>>();
    let mut start = hbs_wire::control::Start::decode(requests[1].field("params").unwrap())
        .unwrap()
        .value;
    start.tests[0].path = "tests/pass.hbt".into();
    start.profile_chain[0].path = "duts/board_a.dut.toml".into();
    start.output_parent = folder.join("runs").to_str().unwrap().into();
    let request = requests[1].raw().replace(
        requests[1].field("params").unwrap().get(),
        start.encode().unwrap().get(),
    );
    let input = format!("{}\n", requests[0].raw());
    let mut engine = hbs_testkit::start_bounded(
        &executable,
        &["engine".into()],
        &project,
        input.as_bytes(),
        support::PROGRAM,
    );
    let initialized = engine.read_line();
    assert!(
        hbs_rpc::Message::parse(&initialized)
            .unwrap()
            .field("result")
            .is_some()
    );
    engine.write(format!("{request}\n").as_bytes());
    let journal_path = simulator.with_file_name("hbs-sim.exe.journal");
    // The event this test waits for is the simulator's journal line of the suppressed reply.
    // Until it comes the control side keeps its heartbeat (as the app does), so that a run
    // slowed down by load is not ended by the engine's 3 s lease before it reaches the call
    // (FU3-ENG E2, main 9965fd4b's full gate: no such line).
    let until = std::time::Instant::now() + support::PROGRAM.case;
    loop {
        match hbs_testkit::wait_for_journal_line(&journal_path, HEARTBEAT_SLICE, |line| {
            line.starts_with("hbs-sim: fault ") && line.ends_with("; device.invoke; no_reply")
        }) {
            Ok(()) => break,
            Err(error)
                if error.kind() == std::io::ErrorKind::TimedOut
                    && std::time::Instant::now() < until =>
            {
                engine.write(HEARTBEAT);
            }
            Err(error) => panic!("{}: {error}", journal_path.display()),
        }
    }
    // The fault simulator has taken the selected invocation and suppressed its reply.
    // The marker is already in the supervisor's buffer. Killing cannot wait for a
    // later progress frame while the held request times out.
    engine.end_root_after(&initialized);
    let ended = engine.finish();
    assert_eq!(ended.exit_code, Some(99));
    let journal = fs::read_to_string(journal_path).unwrap();
    assert!(
        journal.ends_with(
            "hbs-sim: eof-safe d1 1 off commanded; output: output=off\nhbs-sim: eof-safe end\n"
        ),
        "{journal}"
    );
    assert_eq!(journal.matches("hbs-sim: eof-safe d1 1 off ").count(), 1);
    let run = support::run_folder(&folder.join("runs"));
    let folded = hbs_run_store::fold_run(&run).unwrap();
    assert!(
        !folded.result.complete,
        "an engine crash cannot fabricate the record tail"
    );
    assert_eq!(
        hbs_record::exit_code(&folded.result),
        hbs_record::ExitCode::Unconfirmed
    );
}
