//! FX-LIVE (FR-GAP-5, FR-UXB-1): the inspection of a debug halt over the replay peer of the hand
//! transcript `fixtures/s9/live/inspection.transcript`. The client asks for it on its debug
//! start, gives the halt's inspection to the caller as it came, and takes none it did not ask
//! for; the bytes it sends are the transcript's.
use super::support::*;
use futures::executor::block_on;
use hbs_engine_client::*;
use hbs_wire::{control as c, device::Body};

const SCRIPT: &str = include_str!("../../../../fixtures/s9/live/inspection.transcript");

/// The transcript with the request taken out of its debug start: the same start without
/// `inspect`, as the wire codec writes it; every other line is the same.
fn unasked() -> String {
    let start = SCRIPT
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .map(|line| hbs_rpc::Message::parse(line.as_bytes()).unwrap())
        .find(|message| {
            matches!(&message.kind, hbs_rpc::MessageKind::Request { method, .. } if method == c::Method::DebugStart.as_str())
        })
        .unwrap();
    let asked = start.field("params").unwrap();
    let mut debug = c::DebugStart::decode(asked).unwrap().value;
    assert_eq!(debug.inspect, Some(true));
    debug.inspect = None;
    let script = SCRIPT.replace(asked.get(), debug.encode().unwrap().get());
    assert_ne!(script, SCRIPT, "the request was taken out");
    script
}

/// The client half of the transcript: the debug start asks for the inspection, the halt at the
/// failure reaches the caller with what the test holds (the pair and the handle with their
/// lines), the armed watch and no target, and the stop goes with its token; the journal is the
/// transcript's lines. The slips: the request dropped from the start, the inspection lost on the
/// way to the caller, a protocol end on a known member.
#[test]
fn a_halts_inspection_reaches_the_caller_whose_start_asked_for_it() {
    if supervised("live::a_halts_inspection_reaches_the_caller_whose_start_asked_for_it") {
        return;
    }
    let executable = install("live", format!("{SCRIPT}! exit 0\n"));
    let (mut control, mut events) = launched(&executable);
    block_on(control.handshake_bench(peer_info())).unwrap();
    let start: DebugStart = request(SCRIPT, c::Method::DebugStart);
    assert_eq!(start.inspect, Some(true));
    let StartOutcome::Started(started) = block_on(control.start_debug(start)).unwrap() else {
        panic!("the transcript's start did not start");
    };
    let ClientEvent::Debug(halt) = event(&mut events) else {
        panic!("no debug observation");
    };
    assert_eq!(halt.state, Known::Known(DebugState::AtFailure));
    let inspection = halt.inspection.as_ref().unwrap();
    let held: Vec<_> = inspection
        .held
        .iter()
        .map(|h| {
            (
                h.kind.clone(),
                h.role.as_str(),
                h.step.as_ref().map(|s| s.line),
            )
        })
        .collect();
    assert_eq!(
        held,
        [
            (Known::Known(HeldKind::Pair), "main", Some(8)),
            (Known::Known(HeldKind::Handle), "uart", Some(9)),
        ]
    );
    assert!(inspection.targets.is_empty());
    assert_eq!(
        inspection.observers[0].mode,
        Known::Known(ObserverMode::WatchNever)
    );
    block_on(control.debug_control(DebugControl {
        run: started.run.clone(),
        token: halt.token,
        operation: Known::Known(DebugOperation::Stop),
        breakpoints: None,
    }))
    .unwrap();
    check_journal(&executable, SCRIPT);
}

/// An inspection the start did not ask for ends the session as a protocol fault with the line
/// received: the start without `inspect`, the same engine lines. The slip: an unasked inspection
/// taken because its member is known.
#[test]
fn an_inspection_the_start_did_not_ask_for_is_a_protocol_fault() {
    if supervised("live::an_inspection_the_start_did_not_ask_for_is_a_protocol_fault") {
        return;
    }
    let script = unasked();
    let executable = install("live-unasked", format!("{script}! exit 0\n"));
    let (mut control, mut events) = launched(&executable);
    block_on(control.handshake_bench(peer_info())).unwrap();
    let start: DebugStart = request(&script, c::Method::DebugStart);
    assert_eq!(start.inspect, None);
    let StartOutcome::Started(_) = block_on(control.start_debug(start)).unwrap() else {
        panic!("the start did not start");
    };
    let ClientEvent::Ended(EngineEnd::Protocol(ProtocolFault::Unexpected { raw })) =
        event(&mut events)
    else {
        panic!("an unasked inspection did not end the session");
    };
    let line = hbs_rpc::Message::parse(raw.as_bytes()).unwrap();
    let refused = c::DebugChanged::decode(line.field("params").unwrap())
        .unwrap()
        .value;
    assert!(refused.inspection.is_some(), "{raw}");
}
