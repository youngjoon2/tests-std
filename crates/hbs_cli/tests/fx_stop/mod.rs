//! FX-STOP (FR judgment D-1, FR-FNA-2, FR-FNA-3, FR-FNB-13): a person's stop through the
//! engine mode (`hbs.exe engine`, the path the app takes), against the real simulator and the
//! replay peer, and a wrong control line. What each run is held against: the record's stop line
//! and the tests it left unrun, the fold (the cut test aborted with the stop's kind), the folded
//! exit code `run.finished` reports, and `hbs export` against the hand-written reports. The
//! `hbs run` console of a stopped run is held in `src/run.rs` (its `stop` tests), where the
//! console's Stop can be put to the run without a console event.

use crate::support;
use futures::{StreamExt, executor::block_on};
use hbs_record::{ControlLoss, EventBody, ExitCode, NotRunReason, StopKind, exit_code};
use hbs_rpc::{
    Connection, DevicePolicy, Environment, Event, Events, Id, Intake, LaunchSpec, Message, Outcome,
    Termination, wait_until,
};
use hbs_schema::{Digest, ScopeSeg, StepRef, Verdict};
use hbs_wire::{Known, control as c, device::Body};
use std::{
    ffi::OsString,
    path::Path,
    time::{Duration, Instant},
};

const STOP_TRANSCRIPT: &str = include_str!("../../../../fixtures/s3/control/c_stop.transcript");
const DEBUG_TRANSCRIPT: &str =
    include_str!("../../../../fixtures/s5/control/debug-cycle.transcript");
/// The handshake of a client that takes the debug and bench control (the app's).
const ENGINE_TRANSCRIPT: &str = include_str!("../../../../fixtures/s4/control/engine.transcript");
const CANCEL: &str = include_str!("../../../../fixtures/s3/control/cancel_safe_sim.script");
const LIMIT: Duration = Duration::from_secs(30);

/// The digests the debug run of the example's `suite.hbt` on `ecu_a` names: the test file and
/// the run input digest of `fixtures/s2/digests/runs.txt` (block `run suite`), by hand.
const SUITE: &str = "c5df6e40b9c880d5b10bc9723c612221bae45086bdbd5caf806008a3f2b1f5c2";
const SUITE_INPUT: &str = "68353726198d2f857356694c47fa13848480acd8fdf7f584fe2a26915fd131e5";

fn sent(text: &str, method: c::Method) -> Message {
    text.lines()
        .filter_map(|line| line.strip_prefix("> "))
        .map(|line| Message::parse(line.as_bytes()).unwrap())
        .find(|message| {
            matches!(&message.kind, hbs_rpc::MessageKind::Request { method: got, .. } if got == method.as_str())
        })
        .unwrap_or_else(|| panic!("missing {}", method.as_str()))
}

/// The control owner's one real-time bound (`hbs_cli.md` 22.5): a heartbeat each `HEARTBEAT`,
/// the app's interval, sent when it is due whatever else the engine writes, so that a run slowed
/// by load keeps its lease and the person's stop, not the load, decides the run's end (FU3-ENG
/// L1, F3). Before, a heartbeat went only after a quiet half second: a run whose progress kept
/// coming, or a wait for an answer, sent none and lost its control at 3 s.
const HEARTBEAT: Duration = Duration::from_millis(500);

struct Lease {
    due: Instant,
}

impl Lease {
    fn new() -> Self {
        Self {
            due: Instant::now(),
        }
    }

    /// Sends the heartbeat when it is due; the time until the next one.
    fn keep(&mut self, connection: &Connection) -> Duration {
        let now = Instant::now();
        if now >= self.due {
            connection
                .notify(
                    c::Method::Heartbeat.as_str(),
                    Some(&c::Heartbeat {}.encode().unwrap()),
                )
                .unwrap();
            self.due = now + HEARTBEAT;
        }
        self.due.saturating_duration_since(now)
    }
}

/// A request and its answer, the lease kept while the answer is awaited.
fn call(
    connection: &mut Connection,
    lease: &mut Lease,
    method: c::Method,
    params: &hbs_rpc::RawValue,
) -> Message {
    let mut pending = connection.request(method.as_str(), Some(params)).unwrap();
    let until = Instant::now() + LIMIT;
    loop {
        assert!(Instant::now() < until, "no answer within the limit");
        let slice = lease.keep(connection);
        if let Ok(answer) = wait_until(&mut pending, slice) {
            return answer.unwrap();
        }
    }
}

fn launched(executable: &Path, cwd: &Path) -> (Connection, Events) {
    block_on(hbs_rpc::connect_device(
        LaunchSpec {
            executable: executable.to_path_buf(),
            args: vec![OsString::from("engine")],
            cwd: cwd.to_path_buf(),
            environment: Environment::ExplicitOnly(Vec::new()),
            termination: Termination::SafeOnEof,
        },
        DevicePolicy {
            classify: |_| Intake::Normal,
            reserve: 1,
        },
    ))
    .unwrap()
}

/// The next message of the engine, the lease kept and the engine's stderr kept.
fn next(
    connection: &Connection,
    lease: &mut Lease,
    events: &mut Events,
    stderr: &mut Vec<u8>,
) -> Message {
    let until = Instant::now() + LIMIT;
    loop {
        assert!(Instant::now() < until, "no event within the limit");
        let slice = lease.keep(connection);
        match wait_until(&mut events.next(), slice) {
            Ok(Some(Event::Message(message))) => return message,
            Ok(Some(Event::Stderr(bytes))) => stderr.extend(bytes),
            Err(_) => {}
            other => panic!("{other:?}"),
        }
    }
}

fn is(message: &Message, method: c::Method) -> bool {
    matches!(&message.kind, hbs_rpc::MessageKind::Notification { method: got } if got == method.as_str())
}

/// Waits until the engine's stderr holds the replay peer's ready mark (the peer then holds the
/// current read until it is cancelled); only progress comes before it.
fn ready(connection: &Connection, lease: &mut Lease, events: &mut Events, stderr: &mut Vec<u8>) {
    let until = Instant::now() + LIMIT;
    while !stderr
        .windows(b"EXAMPLE_CONTROL_READY".len())
        .any(|bytes| bytes == b"EXAMPLE_CONTROL_READY")
    {
        assert!(Instant::now() < until, "no ready mark");
        let slice = lease.keep(connection);
        match wait_until(&mut events.next(), slice) {
            Ok(Some(Event::Message(message))) => {
                assert!(is(&message, c::Method::Progress), "{}", message.raw());
            }
            Ok(Some(Event::Stderr(bytes))) => stderr.extend(bytes),
            Err(_) => {}
            other => panic!("{other:?}"),
        }
    }
}

/// Waits for `run.finished`.
fn finished(
    connection: &Connection,
    lease: &mut Lease,
    events: &mut Events,
    stderr: &mut Vec<u8>,
) -> c::Finished {
    loop {
        let message = next(connection, lease, events, stderr);
        if is(&message, c::Method::Finished) {
            return c::Finished::decode(message.field("params").unwrap())
                .unwrap()
                .value;
        }
    }
}

/// A run of `pass.hbt` on `board_a` through the engine mode against the replay peer with
/// `script`, started as `c_stop.transcript` starts it; `act` runs at the peer's ready mark.
/// The engine's stderr, the reported finish (none when the control was lost) and the run folder;
/// the engine ends with `exit`.
fn peer_run(
    script: &str,
    act: &dyn Fn(&mut Connection, &mut Lease, &str),
    wait_finish: bool,
    exit: i64,
) -> (Vec<u8>, Option<c::Finished>, std::path::PathBuf) {
    support::assert_user_place_holds_nothing();
    let folder = support::case_folder();
    let executable =
        support::frozen_install(&folder.join("install"), support::Simulator::Peer(script));
    let project = support::project(&folder.join("project"));
    let output = folder.join("runs");
    let (mut connection, mut events) = launched(&executable, &project);
    let mut lease = Lease::new();
    call(
        &mut connection,
        &mut lease,
        c::Method::Initialize,
        sent(STOP_TRANSCRIPT, c::Method::Initialize)
            .field("params")
            .unwrap(),
    );
    let mut start = c::Start::decode(
        sent(STOP_TRANSCRIPT, c::Method::Start)
            .field("params")
            .unwrap(),
    )
    .unwrap()
    .value;
    start.tests[0].path = "tests/pass.hbt".to_owned();
    start.profile_chain[0].path = "duts/board_a.dut.toml".to_owned();
    start.output_parent = output.to_str().unwrap().to_owned();
    let answer = call(
        &mut connection,
        &mut lease,
        c::Method::Start,
        &start.encode().unwrap(),
    );
    let c::StartReply::Started(started) = c::StartReply::decode(answer.field("result").unwrap())
        .unwrap()
        .value
    else {
        panic!("{}", answer.raw());
    };
    let mut stderr = Vec::new();
    ready(&connection, &mut lease, &mut events, &mut stderr);
    act(&mut connection, &mut lease, &started.run);
    let done = wait_finish.then(|| finished(&connection, &mut lease, &mut events, &mut stderr));
    connection.close_stdin();
    let reaped = connection.reap_within(LIMIT);
    // What the engine wrote until it ended.
    while let Ok(Some(event)) = wait_until(&mut events.next(), LIMIT) {
        match event {
            Event::Stderr(bytes) => stderr.extend(bytes),
            Event::Ended(_) => break,
            _ => {}
        }
    }
    assert!(
        matches!(
            reaped,
            hbs_rpc::Reaped::Exited(hbs_rpc::Exit { code: Some(code) }) if code == exit
        ),
        "{reaped:?}: {}",
        String::from_utf8_lossy(&stderr)
    );
    (stderr, done, Path::new(&started.directory).to_path_buf())
}

fn stop(connection: &mut Connection, lease: &mut Lease, run: &str) {
    let answer = call(
        connection,
        lease,
        c::Method::Stop,
        &c::Stop {
            run: run.to_owned(),
        }
        .encode()
        .unwrap(),
    );
    assert!(answer.field("result").is_some(), "{}", answer.raw());
}

/// The engine mode's `run.stop`, twice, against the replay peer while it holds the current read
/// of `main.on`'s window (line 7 of `pass.hbt`): the second stop cancels the read (the script
/// takes `device.cancel`) and skips the cleanup. The record says both stops there, the run folds
/// aborted with the second stop as its reason, and `run.finished` reports the folded 2. Before
/// FX-STOP the record had no stop line, and the cut test folded to 미평가 without a reason.
#[test]
fn a_second_run_stop_of_the_engine_mode_records_both_stops_and_folds_aborted() {
    if support::supervised(
        "fx_stop::a_second_run_stop_of_the_engine_mode_records_both_stops_and_folds_aborted",
    ) {
        return;
    }
    let twice = |connection: &mut Connection, lease: &mut Lease, run: &str| {
        stop(connection, lease, run);
        stop(connection, lease, run);
    };
    let (_, done, folder) = peer_run(CANCEL, &twice, true, 0);
    let done = done.unwrap();
    assert!(done.complete);
    assert_eq!(done.exit_code, 2);
    let record = hbs_run_store::read_run(&folder).unwrap();
    let stops: Vec<_> = record
        .events
        .iter()
        .filter_map(|event| match &event.body {
            EventBody::Stop(stop) => Some((stop.kind, stop.step.as_ref().map(|step| step.line))),
            _ => None,
        })
        .collect();
    assert_eq!(
        stops,
        [(StopKind::Stop, Some(7)), (StopKind::SecondStop, Some(7))]
    );
    let result = hbs_run_store::fold_run(&folder).unwrap().result;
    assert_eq!(result.tests[0].verdict, Verdict::Aborted);
    assert_eq!(result.tests[0].stopped, Some(StopKind::SecondStop));
    assert_eq!(exit_code(&result), ExitCode::Errored);
}

/// FR-FNB-13: a reply nothing asked for, written on the control input while it stays open, is a
/// control loss of its own: `protocol_fault`, not `eof`. The diagnostic line names the same fault
/// with its transport text. Before the fix the record said `eof` though the input was open.
/// The engine, its control lost to the channel's fault, ends with 2 after the run (BB-FN,
/// BB-X-1: before that it ended with 0).
#[test]
fn a_wrong_control_line_is_recorded_as_a_protocol_fault() {
    if support::supervised("fx_stop::a_wrong_control_line_is_recorded_as_a_protocol_fault") {
        return;
    }
    let wrong = |connection: &mut Connection, _: &mut Lease, _: &str| {
        connection
            .respond(
                &Id::String("rpc:999".to_owned()),
                Outcome::Result(&c::Heartbeat {}.encode().unwrap()),
            )
            .unwrap();
    };
    let (stderr, _, folder) = peer_run(CANCEL, &wrong, false, 2);
    let record = hbs_run_store::read_run(&folder).unwrap();
    let losses: Vec<_> = record
        .events
        .iter()
        .filter_map(|event| match &event.body {
            EventBody::ControlLost(loss) => Some(loss.reason),
            _ => None,
        })
        .collect();
    assert_eq!(losses, [ControlLoss::ProtocolFault]);
    assert!(matches!(
        record.events.last().map(|event| &event.body),
        Some(EventBody::Tail)
    ));
    let said = String::from_utf8_lossy(&stderr);
    // The transport's words of the fault (`hbs_rpc`'s `Error::said`, FU3-ENG F4) end with the
    // line the engine could not take, its excerpt: the reply to `rpc:999` written above.
    let prefix = "hbs: Engine control: Unavailable (Transport message: match response · response has no outstanding request · ";
    let excerpt = said
        .lines()
        .find_map(|line| line.strip_prefix(prefix))
        .and_then(|rest| rest.strip_suffix(')'))
        .unwrap_or_else(|| panic!("{said}"));
    assert!(
        excerpt.starts_with('{') && excerpt.ends_with('}') && excerpt.contains("rpc:999"),
        "{said}"
    );
}

/// The debug Stop of the real simulator, at a breakpoint before `ign.close` (line 17) of the
/// example's `suite.hbt` on `ecu_a`: the record says the stop there; test 2 is unrun (not
/// evaluated, `stopped`), test 3 keeps its skip (`duts ecu_b`); the run folds aborted with the
/// stop's kind and `run.finished` says 2; `hbs export` gives the hand-written reports. Before
/// FX-STOP the record had no stop line and nothing of test 2: the run folded to 미평가 and 0.
#[test]
fn a_debug_stop_of_the_real_simulator_records_the_stop_and_the_unrun_test_and_exports_them() {
    if support::supervised(
        "fx_stop::a_debug_stop_of_the_real_simulator_records_the_stop_and_the_unrun_test_and_exports_them",
    ) {
        return;
    }
    support::assert_user_place_holds_nothing();
    let folder = support::case_folder();
    let executable = support::frozen_install(&folder.join("install"), support::Simulator::Real);
    let project = folder.join("example");
    support::copy_tree(&support::in_repository("fixtures/s2/example"), &project);
    let (mut connection, mut events) = launched(&executable, &folder);
    let mut lease = Lease::new();
    call(
        &mut connection,
        &mut lease,
        c::Method::Initialize,
        sent(ENGINE_TRANSCRIPT, c::Method::Initialize)
            .field("params")
            .unwrap(),
    );
    let mut debug = c::DebugStart::decode(
        sent(DEBUG_TRANSCRIPT, c::Method::DebugStart)
            .field("params")
            .unwrap(),
    )
    .unwrap()
    .value;
    debug.start.tests = vec![c::InputFile {
        path: project
            .join("tests")
            .join("suite.hbt")
            .to_str()
            .unwrap()
            .to_owned(),
        sha256: SUITE.to_owned(),
    }];
    debug.start.profile_chain[0].path = project
        .join(&debug.start.profile_chain[0].path)
        .to_str()
        .unwrap()
        .to_owned();
    debug.start.input_sha256 = Some(SUITE_INPUT.to_owned());
    debug.start.output_parent = folder.join("out").to_str().unwrap().to_owned();
    debug.breakpoints = vec![StepRef {
        input: Digest::new(&format!("sha256:{SUITE}")).unwrap(),
        line: 17,
        path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
    }];
    let answer = call(
        &mut connection,
        &mut lease,
        c::Method::DebugStart,
        &debug.encode().unwrap(),
    );
    let Some(reply) = answer.field("result") else {
        panic!("{}", answer.raw());
    };
    let c::StartReply::Started(started) = c::StartReply::decode(reply).unwrap().value else {
        panic!("{}", answer.raw());
    };
    let mut stderr = Vec::new();
    let done = loop {
        let message = next(&connection, &mut lease, &mut events, &mut stderr);
        if is(&message, c::Method::Finished) {
            break c::Finished::decode(message.field("params").unwrap())
                .unwrap()
                .value;
        }
        if !is(&message, c::Method::DebugChanged) {
            continue;
        }
        let changed = c::DebugChanged::decode(message.field("params").unwrap())
            .unwrap()
            .value;
        if changed.state == Known::Known(c::DebugState::AtBreakpoint) {
            assert_eq!(changed.step.as_ref().map(|step| step.line), Some(17));
            let control = c::DebugControl {
                run: started.run.clone(),
                token: changed.token,
                operation: Known::Known(c::DebugOperation::Stop),
                breakpoints: None,
            };
            let reply = call(
                &mut connection,
                &mut lease,
                c::Method::DebugControl,
                &control.encode().unwrap(),
            );
            assert!(reply.field("result").is_some(), "{}", reply.raw());
        }
    };
    assert!(done.complete);
    assert_eq!(done.exit_code, 2, "{}", String::from_utf8_lossy(&stderr));
    connection.close_stdin();
    assert!(matches!(
        connection.reap_within(LIMIT),
        hbs_rpc::Reaped::Exited(hbs_rpc::Exit { code: Some(0) })
    ));
    let run = Path::new(&started.directory);
    let record = hbs_run_store::read_run(run).unwrap();
    let EventBody::Header(header) = &record.events[0].body else {
        panic!("no header");
    };
    assert_eq!(header.flags, ["debug"]);
    let stops: Vec<_> = record
        .events
        .iter()
        .filter_map(|event| match &event.body {
            EventBody::Stop(stop) => Some((stop.kind, stop.step.as_ref().map(|step| step.line))),
            _ => None,
        })
        .collect();
    assert_eq!(stops, [(StopKind::Stop, Some(17))]);
    let result = hbs_run_store::fold_run(run).unwrap().result;
    let verdicts: Vec<_> = result
        .tests
        .iter()
        .map(|test| (test.title.as_str(), test.verdict, test.stopped))
        .collect();
    assert_eq!(
        verdicts,
        [
            ("Boot windows", Verdict::Aborted, Some(StopKind::Stop)),
            (
                "Second profile only",
                Verdict::Skipped(hbs_schema::SkipReason::NotApplicable),
                None
            ),
        ]
    );
    let unrun: Vec<_> = result
        .not_run
        .iter()
        .map(|test| (test.title.as_str(), test.step.line, test.reason))
        .collect();
    assert_eq!(unrun, [("Ignition glitch", 32, NotRunReason::Stopped)]);
    assert_eq!(exit_code(&result), ExitCode::Errored);
    for (format, expected) in [
        (
            "csv",
            include_str!("../../../../fixtures/s7/stop/debug-stop.csv"),
        ),
        (
            "junit",
            include_str!("../../../../fixtures/s7/stop/debug-stop.xml"),
        ),
    ] {
        let args = [
            OsString::from("export"),
            run.as_os_str().into(),
            "--format".into(),
            format.into(),
        ];
        let output = hbs_testkit::run_bounded(&executable, &args, &folder, b"", support::PROGRAM);
        assert_eq!(output.exit_code, Some(0), "{:?}", output.stderr);
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            expected,
            "{format}"
        );
    }
}
