//! FX-CREDIT (FX-START report request 1): the transport's end observed outside the event stream
//! does not change the end the caller is given. An engine that ends its run itself (as after a
//! control loss) writes its last batches unconfirmed and its `run.finished` and ends; the
//! client's credit of a batch is then refused (the write side has ended). Every line the engine
//! wrote still reaches the caller, `run.finished` among them, and then the one `Ended`, whose
//! cause is that refusal. When the engine's end line never came, the caller is given the
//! transport's end, as before. The replay peer stands in for the engine
//! (`fixtures/s9/credit/end_after_batches.transcript`, `fixtures/s3/control/`); every case waits
//! for an event (the transport's end, a reply, a refusal), never for time.
use super::support::*;
use futures::executor::block_on;
use hbs_engine_client::*;
use hbs_rpc::{EndReason, ErrorKind};
use hbs_wire::control as c;

const END: &str = include_str!("../../../../fixtures/s9/credit/end_after_batches.transcript");

/// The started run of the transcript `script`'s start.
fn run_of(control: &mut EngineControl, script: &str) -> Started {
    match block_on(control.start(request(script, c::Method::Start))).unwrap() {
        StartOutcome::Started(started) => started,
        other => panic!("{other:?}"),
    }
}

/// The engine's lines of [`END`] after its start, as the caller is given them: the progress,
/// the batches 1 and 2 and the run's end, each the run's.
fn every_line_of_the_end(events: &mut ControlEvents, started: &Started) {
    let ClientEvent::Progress(progress) = event(events) else {
        panic!("the progress before the end did not reach the caller");
    };
    assert_eq!(progress.run, started.run);
    for sequence in [1, 2] {
        let ClientEvent::Monitor(batch) = event(events) else {
            panic!("the batch {sequence} before the end did not reach the caller");
        };
        assert_eq!(
            (batch.session.clone(), batch.sequence),
            (MonitorSession::Run(started.run.clone()), sequence)
        );
    }
    let ClientEvent::Finished(finished) = event(events) else {
        panic!("run.finished did not reach the caller");
    };
    assert_eq!(
        (
            finished.run,
            finished.directory,
            finished.exit_code,
            finished.complete
        ),
        (started.run.clone(), started.directory.clone(), 2, true)
    );
}

/// The refused credit is the session's end, kept with its kind: the write side had ended.
fn a_refused_credit(end: &EngineEnd) {
    assert!(
        matches!(
            end,
            EngineEnd::Transport(EndReason::Fault(hbs_rpc::Error {
                kind: ErrorKind::Closed,
                ..
            }))
        ),
        "{end:?}"
    );
}

/// Acceptance 1. The engine's output has ended before the caller takes its first event, so the
/// credit of the progress is refused (`Closed`, the transport ended). The caller still gets the
/// progress, both batches and `run.finished` with its exit code, then one `Ended` whose cause is
/// that refusal. Nothing else is written: the peer's journal is the handshake and the start (no
/// credit reached it, none was sent again). The slips: the refusal ending the session before
/// the lines after it (the caller's end then the transport's, not the engine's run end, as the
/// FX-START report saw in `stage_five`), the refusal dropped from the end (an end with no cause
/// or another one), a credit written again.
#[test]
fn the_lines_an_ended_engine_wrote_reach_the_caller_though_their_credit_is_refused() {
    if supervised(
        "credit::the_lines_an_ended_engine_wrote_reach_the_caller_though_their_credit_is_refused",
    ) {
        return;
    }
    let executable = install("credit-end", format!("{END}! exit 0\n"));
    let (mut control, mut events) = launched(&executable);
    handshake(&mut control);
    let started = run_of(&mut control, END);
    // The transport's end, observed without taking an event: every credit below comes after it.
    assert_eq!(
        block_on(control.control_end()),
        EngineEnd::Transport(EndReason::StdoutClosed)
    );
    every_line_of_the_end(&mut events, &started);
    a_refused_credit(&ended(&mut events));
    check_journal(&executable, END);
}

/// The client closed its side first (as the station does after a failed heartbeat): the credit
/// of the progress is refused because the input is closed, while the engine still writes. The
/// lines it wrote reach the caller as above, then the one `Ended` with the refusal. The slip: a
/// credit refusal taken as the transport's end only when the RPC already saw the output end
/// (here the run's end would be lost whenever the client's close came first).
#[test]
fn the_lines_after_the_clients_own_close_reach_the_caller() {
    if supervised("credit::the_lines_after_the_clients_own_close_reach_the_caller") {
        return;
    }
    let executable = install("credit-close", format!("{END}! hold\n"));
    let (mut control, mut events) = launched(&executable);
    handshake(&mut control);
    let started = run_of(&mut control, END);
    control.close();
    every_line_of_the_end(&mut events, &started);
    a_refused_credit(&ended(&mut events));
    check_journal(&executable, END);
}

/// A reply lost with the transport is the same end observed outside the event stream: the
/// engine answers a stop with its `run.finished` only and ends (`c_stop.transcript` without the
/// stop's answer). The stop is given the transport's end, and the run's end it was sent before
/// still reaches the caller, then `Ended` with the same cause. The slip: the lost reply ending
/// the events before `run.finished`.
#[test]
fn a_reply_lost_with_the_transport_leaves_the_run_end_to_the_caller() {
    if supervised("credit::a_reply_lost_with_the_transport_leaves_the_run_end_to_the_caller") {
        return;
    }
    let lines: Vec<&str> = STOP.lines().collect();
    // The format line to the start's answer, the stop, and the run's end without the stop's
    // answer before it.
    let script = head(STOP, 5) + lines[7] + "\n" + lines[9] + "\n! exit 0\n";
    let executable = install("credit-stop", &script);
    let (mut control, mut events) = launched(&executable);
    handshake(&mut control);
    let started = run_of(&mut control, &script);
    let lost = EngineEnd::Transport(EndReason::StdoutClosed);
    assert_eq!(
        block_on(control.stop(&started.run)),
        Err(ClientError::Ended(lost.clone()))
    );
    let ClientEvent::Finished(finished) = event(&mut events) else {
        panic!("run.finished did not reach the caller");
    };
    assert_eq!((finished.run, finished.exit_code), (started.run, 2));
    assert_eq!(ended(&mut events), lost);
    check_journal(&executable, &script);
}

/// Goal 2: the engine's end line never came (`c_engine_lost.script`: a progress, then the
/// engine is gone). The progress, received before the end, reaches the caller; then the caller
/// is given the transport's end (the refused credit), as before this package; no run end is
/// made up. The slip: a lost run reported as ended by the engine, or no end at all.
#[test]
fn an_engine_gone_before_its_run_end_is_the_transports_end() {
    if supervised("credit::an_engine_gone_before_its_run_end_is_the_transports_end") {
        return;
    }
    let executable = install("credit-lost", LOST);
    let (mut control, mut events) = launched(&executable);
    handshake(&mut control);
    let started = run_of(&mut control, LOST);
    assert_eq!(
        block_on(control.control_end()),
        EngineEnd::Transport(EndReason::StdoutClosed)
    );
    let ClientEvent::Progress(progress) = event(&mut events) else {
        panic!("the progress before the end did not reach the caller");
    };
    assert_eq!(progress.run, started.run);
    a_refused_credit(&ended(&mut events));
    check_journal(&executable, LOST);
}
