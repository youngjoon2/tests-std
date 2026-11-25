//! FX-SIMMON (FR judgment 97): the monitor of a simulation run over the replay peer of the hand
//! transcript `fixtures/s9/sim_monitor/run-monitor.transcript`. The client takes the batches of
//! the run its start subscribed, credits each on `run.monitor_credit` with the run's id, and the
//! bytes it sends are the transcript's.
use super::support::*;
use futures::executor::block_on;
use hbs_engine_client::*;
use hbs_wire::{control as c, device::Body};

const SCRIPT: &str = include_str!("../../../../fixtures/s9/sim_monitor/run-monitor.transcript");

/// The transcript with the subscription taken out of its start: the start line's params are the
/// same start without `monitor`, as the wire codec writes it; every other line is the same.
fn unsubscribed() -> String {
    let line = SCRIPT
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .map(|line| hbs_rpc::Message::parse(line.as_bytes()).unwrap())
        .find(|message| {
            matches!(&message.kind, hbs_rpc::MessageKind::Request { method, .. } if method == c::Method::Start.as_str())
        })
        .unwrap();
    let subscribed = line.field("params").unwrap();
    let mut start = c::Start::decode(subscribed).unwrap().value;
    assert_eq!(start.monitor, Some(true));
    start.monitor = None;
    let script = SCRIPT.replace(subscribed.get(), start.encode().unwrap().get());
    assert_ne!(script, SCRIPT, "the subscription was taken out");
    script
}

/// The client half of the transcript: the batches 1 to 5 reach the caller in order, each one
/// the run's, before the run's end; its journal is the transcript's lines (credits included).
/// The slips: a run batch refused as a bench batch (a protocol end), a credit on the bench's
/// method or with a session number, a credit missing or sent twice.
#[test]
fn a_subscribed_runs_batches_reach_the_caller_and_each_is_credited_by_its_run() {
    if supervised(
        "run_monitor::a_subscribed_runs_batches_reach_the_caller_and_each_is_credited_by_its_run",
    ) {
        return;
    }
    let executable = install("sim-monitor", format!("{SCRIPT}! exit 0\n"));
    let (mut control, mut events) = launched(&executable);
    handshake(&mut control);
    let start: StartRequest = request(SCRIPT, c::Method::Start);
    assert_eq!(start.monitor, Some(true));
    let StartOutcome::Started(started) = block_on(control.start(start)).unwrap() else {
        panic!("the transcript's start did not start");
    };
    let mut sequences = Vec::new();
    let finished = loop {
        match event(&mut events) {
            ClientEvent::Monitor(batch) => {
                assert_eq!(batch.session, MonitorSession::Run(started.run.clone()));
                assert_eq!(batch.clock, Known::Known(ClockName::Virtual));
                sequences.push(batch.sequence);
            }
            ClientEvent::Finished(finished) => break finished,
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(sequences, [1, 2, 3, 4, 5]);
    assert_eq!((finished.exit_code, finished.complete), (0, true));
    block_on(control.shutdown()).unwrap();
    ended(&mut events);
    check_journal(&executable, SCRIPT);
}

/// A run batch the client did not subscribe ends the session as a protocol fault with the line
/// received, and nothing is credited: the start without `monitor`, the same engine lines. The
/// slips: an unasked batch taken (and credited) because its method is known, a fault without the
/// line.
#[test]
fn a_run_batch_of_a_start_that_did_not_subscribe_is_a_protocol_fault() {
    if supervised("run_monitor::a_run_batch_of_a_start_that_did_not_subscribe_is_a_protocol_fault")
    {
        return;
    }
    let script = unsubscribed();
    let executable = install("sim-monitor-unasked", format!("{script}! exit 0\n"));
    let (mut control, mut events) = launched(&executable);
    handshake(&mut control);
    let start: StartRequest = request(&script, c::Method::Start);
    assert_eq!(start.monitor, None);
    let StartOutcome::Started(_) = block_on(control.start(start)).unwrap() else {
        panic!("the start did not start");
    };
    let ClientEvent::Ended(EngineEnd::Protocol(ProtocolFault::Unexpected { raw })) =
        event(&mut events)
    else {
        panic!("an unasked run batch did not end the session");
    };
    assert!(raw.contains(c::Method::RunMonitorChanged.as_str()), "{raw}");
    assert_eq!(block_on(events.next_event()), Ok(None));
    let journal = journal(&executable);
    assert!(
        !journal.contains(c::Method::RunMonitorCredit.as_str()),
        "{journal}"
    );
}
