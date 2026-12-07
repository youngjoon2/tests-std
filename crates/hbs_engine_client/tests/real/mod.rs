#![cfg(test)]

use super::support::*;
use futures::executor::block_on;
use hbs_engine_client::*;
use hbs_wire::{
    control as c,
    record::{self, EventBody},
};
use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};

/// How long a case waits for an event or an answer at most.
const LIMIT: Duration = Duration::from_secs(60);

/// The app's lease of its engine: a heartbeat at its interval (`HEARTBEAT_INTERVAL_MS`) when it
/// is due, whatever the engine writes, so a run slowed by load keeps its control and the event a
/// case waits for decides its end (FU3-ENG F3). Before, a heartbeat went only after a quiet half
/// second: none while progress or debug reports kept coming, or while an answer was awaited.
struct Lease {
    due: Instant,
}

impl Lease {
    fn new() -> Self {
        Self {
            due: Instant::now() + Self::INTERVAL,
        }
    }

    const INTERVAL: Duration = Duration::from_millis(HEARTBEAT_INTERVAL_MS);

    /// Sends the heartbeat when it is due; the time until the next one.
    fn keep(&mut self, control: &EngineControl) -> Duration {
        let now = Instant::now();
        if now >= self.due {
            block_on(control.heartbeat()).unwrap();
            self.due = now + Self::INTERVAL;
        }
        self.due.saturating_duration_since(now)
    }

    /// The engine's next event, the lease kept.
    fn next(&mut self, control: &EngineControl, events: &mut ControlEvents) -> ClientEvent {
        let until = Instant::now() + LIMIT;
        loop {
            assert!(Instant::now() < until, "no event within the limit");
            let slice = self.keep(control);
            if let Ok(event) = hbs_rpc::wait_until(&mut events.next_event(), slice) {
                return event.unwrap().unwrap();
            }
        }
    }

    /// The answer of `reply`, the lease kept while it is awaited.
    fn answered<T>(&mut self, control: &EngineControl, mut reply: Reply<T>) -> T {
        let until = Instant::now() + LIMIT;
        loop {
            assert!(Instant::now() < until, "no answer within the limit");
            let slice = self.keep(control);
            if let Ok(answer) = hbs_rpc::wait_until(&mut reply, slice) {
                return answer.unwrap();
            }
        }
    }
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn install_example() -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let case = std::env::current_dir().unwrap();
    let install = case.join("install");
    let project = case.join("example");
    copy_tree(
        &root.join("fixtures/s4/frozen-product/packs"),
        &install.join("packs"),
    );
    copy_tree(&root.join("fixtures/s2/example"), &project);
    // The real engine is had only where its app data is a test's (package TEST-STORE): this
    // panics outside a supervised worker.
    let _own = hbs_testkit::user_folder();
    let test = std::env::current_exe().unwrap();
    let built = test.parent().unwrap().parent().unwrap();
    for name in ["hbs.exe", "hbs-sim.exe"] {
        fs::copy(built.join(name), install.join(name)).unwrap();
    }
    (case, project, install)
}

/// Catches protocol compatibility that succeeds only against the scripted engine. The
/// actual executable runs the same fixture through its real simulator and produces a tail.
#[test]
fn real_client_runs_boot_through_the_real_engine_and_simulator() {
    if supervised("real::real_client_runs_boot_through_the_real_engine_and_simulator") {
        return;
    }
    let (case, project, install) = install_example();
    let (mut control, mut events) = launched(&install.join("hbs.exe"));
    let hello = block_on(control.handshake_bench(peer_info())).unwrap();
    assert_eq!(hello.protocol, c::CONTROL_PROTOCOL);
    assert_eq!(hello.engine.name, "hbs");
    assert_eq!(
        hello.targets,
        vec![Known::Known(Target::Simulated), Known::Known(Target::Bench)]
    );
    let mut start: StartRequest = request(BOOT, c::Method::Start);
    start.tests[0].path = project.join("tests/s1_boot.hbt").to_str().unwrap().into();
    start.profile_chain[0].path = project.join("duts/ecu_a.dut.toml").to_str().unwrap().into();
    start.output_parent = case.join("runs").to_str().unwrap().into();
    let mut lease = Lease::new();
    let reply = control.start(start);
    let StartOutcome::Started(started) = lease.answered(&control, reply) else {
        panic!("no started reply");
    };
    let mut progressed = false;
    loop {
        match lease.next(&control, &mut events) {
            ClientEvent::Progress(progress) => {
                assert_eq!(progress.run, started.run);
                assert!(!progress.frames.is_empty());
                progressed = true;
            }
            ClientEvent::Finished(finished) => {
                assert!(progressed);
                assert!(finished.complete);
                assert_eq!(finished.exit_code, 0);
                assert_eq!(finished.run, started.run);
                assert_eq!(finished.directory, started.directory);
                break;
            }
            other => panic!("{other:?}"),
        }
    }
    let record = fs::read_to_string(Path::new(&started.directory).join("run.jsonl")).unwrap();
    assert_eq!(
        record.lines().last(),
        include_str!("../../../../fixtures/s2/runs/s1_boot.run.jsonl")
            .lines()
            .last()
    );
    block_on(control.shutdown()).unwrap();
    ended(&mut events);
}

/// One hand-written permit of a PC store.
const PERMITS: &str = r#"{"store_revision":1,"grants":[
{"permit_name":"example_kept_permit","safety_fingerprint":"sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","bench_name":"example_bench","profile_name":"example_profile","identity_snapshot":[{"device_name":"supply","identity_check":{"identity_variant":"matched"},"identity_report":{"identity_variant":"fields","pairs":[["serial","EXAMPLE0001"]]}}],"test_bundle_digest":null,"expires_utc_seconds":0,"allow_without_watchdog":false}
]}"#;

/// The engine the app's own `launch` starts in a test keeps its PC store in the worker's user
/// folder under `target\testkit\` (package TEST-STORE): it lists the permit put there. The app's
/// tests start their engines this way. Catches a `launch` that no longer hands its environment
/// on (the engine would use the app data of the person at this PC) and a product store moved
/// from `hbstudio\station` of the local app data folder.
#[test]
fn the_launched_engine_reads_the_pc_store_under_target() {
    if supervised("real::the_launched_engine_reads_the_pc_store_under_target") {
        return;
    }
    let station = hbs_testkit::user_folder()
        .join("AppData")
        .join("Local")
        .join("hbstudio")
        .join("station");
    fs::create_dir_all(&station).unwrap();
    fs::write(station.join("permits.json"), PERMITS).unwrap();
    let (_, _, install) = install_example();
    let (mut control, mut events) = launched(&install.join("hbs.exe"));
    block_on(control.handshake_bench(peer_info())).unwrap();
    let report = block_on(control.manage_permit(&c::PermitAction {
        operation: Known::Known(c::PermitOperation::List),
        permit: None,
    }))
    .unwrap();
    let listed: Vec<&str> = report.permits.iter().map(|p| p.permit.as_str()).collect();
    assert_eq!(listed, ["example_kept_permit"]);
    block_on(control.shutdown()).unwrap();
    ended(&mut events);
}

/// J73 and the app's two ends of an engine session after a run (`hbs_station`'s `Station`): the
/// session's end (`end_session`, which the run view asks for once its run ended) stops the
/// heartbeat, asks `engine.shutdown` and closes the control input on its answer; an abandoned
/// session (`abandon_session`, and the station's drop) closes the input alone. Both are the
/// control side closing the session after the run's `run.finished`, which the real engine ends
/// with exit 0, so the app shows no fault for them. Each step waits for an event (an answer, the
/// run's end, the engine's exit). The slips: every end of the input counted as a loss (2), a
/// finished run still taken as held, a shutdown's end read as a loss.
#[test]
fn the_apps_close_after_a_run_ends_the_real_engine_with_0() {
    if supervised("real::the_apps_close_after_a_run_ends_the_real_engine_with_0") {
        return;
    }
    let (case, project, install) = install_example();
    for shutdown in [true, false] {
        let (mut control, mut events) = launched(&install.join("hbs.exe"));
        block_on(control.handshake_bench(peer_info())).unwrap();
        let exit = control.process_exit();
        let mut start: StartRequest = request(BOOT, c::Method::Start);
        start.tests[0].path = project.join("tests/s1_boot.hbt").to_str().unwrap().into();
        start.profile_chain[0].path = project.join("duts/ecu_a.dut.toml").to_str().unwrap().into();
        let output = case.join(if shutdown { "ended" } else { "abandoned" });
        start.output_parent = output.to_str().unwrap().into();
        let mut lease = Lease::new();
        let reply = control.start(start);
        let StartOutcome::Started(started) = lease.answered(&control, reply) else {
            panic!("no started reply");
        };
        loop {
            match lease.next(&control, &mut events) {
                ClientEvent::Finished(finished) => {
                    assert_eq!(finished.run, started.run);
                    break;
                }
                ClientEvent::Progress(_) => {}
                other => panic!("{other:?}"),
            }
        }
        if shutdown {
            block_on(control.shutdown()).unwrap();
        }
        control.close();
        assert_eq!(block_on(exit), Ok(Some(0)), "shutdown first: {shutdown}");
    }
}

#[test]
fn real_debug_breaks_before_the_group_steps_inside_and_stops_with_channel_evidence() {
    if supervised(
        "real::real_debug_breaks_before_the_group_steps_inside_and_stops_with_channel_evidence",
    ) {
        return;
    }
    let (mut client, mut events, run, mut lease) = begin_cycle_debug(false);
    let record = Path::new(&run.directory).join("run.jsonl");
    let mut before = None;
    let mut entered = false;
    let mut ended_frame = false;
    loop {
        match lease.next(&client, &mut events) {
            ClientEvent::Debug(d) => {
                assert_eq!(d.run, run.run);
                assert_eq!(d.target, Known::Known(Target::Simulated));
                assert!(
                    matches!(&d.at.as_ref().unwrap().0,Known::Known(clock) if clock.as_str()=="virtual")
                );
                let command = |token, op| DebugControl {
                    run: run.run.clone(),
                    token,
                    operation: Known::Known(op),
                    breakpoints: None,
                };
                match d.state {
                    Known::Known(DebugState::Running | DebugState::StopRequested) => {}
                    Known::Known(DebugState::AtBreakpoint) => {
                        assert!(before.replace(d.token).is_none());
                        assert_eq!(d.step.as_ref().unwrap().line, 24);
                        assert_eq!(d.frames.last().unwrap().kind, Known::Known(FrameKind::Step));
                        assert_eq!(d.frames.last().unwrap().iteration, [1]);
                        let reply = client.debug_control(command(d.token, DebugOperation::StepIn));
                        lease.answered(&client, reply);
                    }
                    Known::Known(DebugState::Paused) => {
                        let stale = before.unwrap();
                        assert!(d.token > stale && !entered);
                        let group = d.frames.last().unwrap();
                        assert_eq!(group.kind, Known::Known(FrameKind::Group));
                        assert_eq!((group.title.as_str(), group.step.line), ("power_cycle", 24));
                        assert_eq!(d.step.as_ref().unwrap().line, 8);
                        assert_eq!(d.at.as_ref().unwrap().1.0, 0);
                        assert_eq!(
                            block_on(
                                client.debug_control(command(stale, DebugOperation::Continue))
                            ),
                            Err(ClientError::NotReady)
                        );
                        let reply = client.debug_control(command(d.token, DebugOperation::Stop));
                        lease.answered(&client, reply);
                        entered = true;
                    }
                    Known::Known(DebugState::Ended) => {
                        assert!(entered);
                        assert!(d.step.is_none());
                        ended_frame = true;
                    }
                    ref other => panic!("unexpected state {other:?}"),
                }
            }
            ClientEvent::Progress(_) => {}
            ClientEvent::Finished(f) => {
                assert!(ended_frame && f.complete);
                break;
            }
            other => panic!("unexpected event {other:?}"),
        }
    }
    let rows = debug_record(&record);
    assert_channel_ends(&rows);
    block_on(client.shutdown()).unwrap();
    ended(&mut events);
}

/// The engine and its debug start of the cycle test, the start's answer awaited with the lease
/// kept (review C-F6): the case goes on with the same lease, so an answer slowed by load cannot
/// run out the engine's 3 s lease before the event the case waits for.
fn begin_cycle_debug(fault: bool) -> (EngineControl, ControlEvents, c::Started, Lease) {
    let (case, project, install) = install_example();
    if fault {
        let built = std::env::current_exe().unwrap();
        let fault_peer = built
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("hbs-sim-faults.exe");
        fs::copy(fault_peer, install.join("hbs-sim.exe")).unwrap();
        fs::write(
            install.join("hbs-sim.exe.faults"),
            include_bytes!("../../../../fixtures/s5/debugger/resumed-call.faults.toml"),
        )
        .unwrap();
    }
    let (mut client, events) = launched(&install.join("hbs.exe"));
    block_on(client.handshake_bench(peer_info())).unwrap();
    let mut start: DebugStart = request(
        include_str!("../../../../fixtures/s5/control/debug-cycle.transcript"),
        c::Method::DebugStart,
    );
    start.start.tests[0].path = project
        .join(&start.start.tests[0].path)
        .to_str()
        .unwrap()
        .into();
    start.start.profile_chain[0].path = project
        .join(&start.start.profile_chain[0].path)
        .to_str()
        .unwrap()
        .into();
    start.start.output_parent = case.join("out").to_str().unwrap().into();
    let mut lease = Lease::new();
    let reply = client.start_debug(start);
    let StartOutcome::Started(run) = lease.answered(&client, reply) else {
        panic!("debug selection refused")
    };
    (client, events, run, lease)
}

#[test]
fn real_debug_eof_while_held_records_loss_and_end_state_before_process_exit() {
    if supervised("real::real_debug_eof_while_held_records_loss_and_end_state_before_process_exit")
    {
        return;
    }
    let (client, mut events, run, mut lease) = begin_cycle_debug(false);
    loop {
        match lease.next(&client, &mut events) {
            ClientEvent::Debug(d) if d.state == Known::Known(DebugState::AtBreakpoint) => {
                assert_eq!(d.step.as_ref().unwrap().line, 24);
                break;
            }
            ClientEvent::Progress(_) | ClientEvent::Debug(_) => {}
            other => panic!("ended before breakpoint: {other:?}"),
        }
    }
    client.close();
    // J73: the end of the input cut off the held run, so the engine does not end as closed by
    // its control side; the run's end state is confirmed (below), so the code is 2, not 4.
    assert_eq!(block_on(client.process_exit()).unwrap(), Some(2));
    let rows = debug_record(&Path::new(&run.directory).join("run.jsonl"));
    let loss=rows.iter().position(|e|matches!(e,EventBody::ControlLost(l) if l.reason.as_str()=="eof" && l.clock.as_str()=="virtual")).unwrap();
    assert!(rows[..loss].iter().any(
        |e| matches!(e,EventBody::Pause(p) if p.action.as_str()=="paused" && p.until.is_none())
    ));
    assert_channel_ends(&rows[loss + 1..]);
}

fn debug_record(path: &Path) -> Vec<EventBody> {
    let rows = debug_rows(path);
    assert!(
        !rows
            .iter()
            .any(|e| matches!(e,EventBody::Action(a) if a.step.line==8))
    );
    rows
}
fn debug_rows(path: &Path) -> Vec<EventBody> {
    let bytes = fs::read_to_string(path).unwrap();
    assert!(bytes.ends_with('\n'));
    let mut lines = bytes.lines();
    let first = record::decode_line(lines.next().unwrap(), &record::pack_unit_table(&[]).0)
        .unwrap()
        .value;
    assert_eq!(first.n, 0);
    let EventBody::Header(header) = first.body else {
        panic!("missing record header");
    };
    assert_eq!(header.flags, ["debug"]);
    let (units, problems) = record::unit_table(&header);
    assert!(problems.is_empty());
    let rows: Vec<_> = lines
        .enumerate()
        .map(|(i, l)| {
            let received = record::decode_line(l, &units).unwrap();
            assert!(received.unknown_fields.is_empty());
            assert_eq!(received.value.n, i as u64 + 1);
            assert_eq!(received.value.source.as_str(), "simulated");
            received.value.body
        })
        .collect();
    assert!(matches!(rows.last(), Some(EventBody::Tail)));
    rows
}
fn assert_channel_ends(rows: &[EventBody]) {
    let ends: Vec<_> = rows
        .iter()
        .filter_map(|e| match e {
            EventBody::EndState(c) => Some((c.role.as_str(), c.channel.as_str(), c.state.as_str())),
            _ => None,
        })
        .collect();
    assert_eq!(
        ends,
        [("main", "1", "confirmed"), ("bus", "twin", "confirmed")]
    );
}

#[test]
fn the_fault_simulator_counts_the_second_real_on_after_a_debug_resume() {
    if supervised("real::the_fault_simulator_counts_the_second_real_on_after_a_debug_resume") {
        return;
    }
    let (mut client, mut events, run, mut lease) = begin_cycle_debug(true);
    let mut held = false;
    loop {
        match lease.next(&client, &mut events) {
            ClientEvent::Debug(d) if d.state == Known::Known(DebugState::AtBreakpoint) => {
                assert!(!held);
                held = true;
                assert_eq!(d.step.as_ref().unwrap().line, 24);
                let reply = client.debug_control(DebugControl {
                    run: run.run.clone(),
                    token: d.token,
                    operation: Known::Known(DebugOperation::Continue),
                    breakpoints: None,
                });
                lease.answered(&client, reply);
            }
            ClientEvent::Finished(f) => {
                assert!(f.complete && f.exit_code != 0, "{f:?}");
                break;
            }
            ClientEvent::Progress(_) | ClientEvent::Debug(_) => {}
            other => panic!("{other:?}"),
        }
    }
    assert!(held);
    let rows = debug_rows(&Path::new(&run.directory).join("run.jsonl"));
    let calls: Vec<_> = rows
        .iter()
        .filter_map(|e| match e {
            EventBody::Action(a) if a.verb.as_str() == "on" => Some((a.step.line, &a.outcome)),
            _ => None,
        })
        .collect();
    assert_eq!(calls.len(), 2, "{calls:?}");
    assert!(
        matches!(
            calls[0],
            (
                19,
                hbs_wire::record::ActionOutcome::Issued(hbs_wire::record::LineOutcome::Done)
            )
        ),
        "{calls:?}"
    );
    assert!(
        matches!(
            calls[1],
            (
                10,
                hbs_wire::record::ActionOutcome::Issued(
                    hbs_wire::record::LineOutcome::DeviceRejected
                        | hbs_wire::record::LineOutcome::AdapterRejected
                )
            )
        ),
        "{calls:?}"
    );
    assert_channel_ends(&rows);
    block_on(client.shutdown()).unwrap();
    ended(&mut events);
}
