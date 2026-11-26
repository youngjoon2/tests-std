//! FX-LIVE (FR-GAP-5, FR-UXB-1): the inspection of a debug halt over the replay peer of the hand
//! transcript `fixtures/s9/live/inspection.transcript`. The client asks for it on its debug
//! start, gives the halt's inspection to the caller as it came, and takes none it did not ask
//! for; the bytes it sends are the transcript's.
use super::support::*;
use futures::executor::block_on;
use hbs_engine_client::*;
use hbs_wire::{control as c, device::Body};

const SCRIPT: &str = include_str!("../../../../fixtures/s9/live/inspection.transcript");
/// Fix round 1 (the review's F2): a bench halt, two manual calls at it and the halt's
/// inspection again after each, at the halt's token.
const MANUAL: &str = include_str!("../../../../fixtures/s9/live/manual.transcript");

/// The `n`th request of `method` in `script`, for the run `run` when it is a halted manual call.
fn manual_at(script: &str, n: usize, run: &str) -> c::ManualRequest {
    let mut request = script
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .map(|line| hbs_rpc::Message::parse(line.as_bytes()).unwrap())
        .filter(|message| {
            matches!(&message.kind, hbs_rpc::MessageKind::Request { method, .. } if method == c::Method::Manual.as_str())
        })
        .nth(n)
        .map(|message| {
            c::ManualRequest::decode(message.field("params").unwrap())
                .unwrap()
                .value
        })
        .unwrap();
    if let c::ManualAt::Halted { run: halted, .. } = &mut request.at {
        run.clone_into(halted);
    }
    request
}

/// The bench halt of `script` (the replay peer in the folder `name`) and its first manual call,
/// made: the halt as the caller got it.
fn halted_and_stopped(
    name: &str,
    script: &str,
) -> (
    std::path::PathBuf,
    EngineControl,
    ControlEvents,
    Started,
    std::sync::Arc<DebugChanged>,
) {
    let executable = install(name, format!("{script}! exit 0\n"));
    let (mut control, mut events) = launched(&executable);
    block_on(control.handshake_bench(peer_info())).unwrap();
    let start: DebugStart = request(script, c::Method::DebugStart);
    let StartOutcome::Started(started) = block_on(control.start_debug(start)).unwrap() else {
        panic!("the transcript's start did not start");
    };
    let ClientEvent::Debug(halt) = event(&mut events) else {
        panic!("no debug observation");
    };
    let stop = block_on(control.manual(&manual_at(script, 0, &started.run))).unwrap();
    assert_eq!(stop.outcome, Known::Known(ManualCompletion::Done));
    (executable, control, events, started, halt)
}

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

/// Fix round 1 (the review's F2), the client's share, over the hand bench transcript
/// `manual.transcript`: at the halt the caller has the fan's pair and the unread target; after
/// the manual stop it gets the halt's inspection again at the halt's token without the pair, and
/// after the manual read of the target its state from the bench; the continue with the halt's
/// token is taken and the run goes on at a new one. The journal is the transcript's lines. The
/// slips: the notification refused or dropped (the caller left with the halt's first inspection),
/// taken as a new position (the halt's token no longer the client's, so the continue refused),
/// an inspection given to the caller other than the engine's.
#[test]
fn a_halts_inspection_again_reaches_the_caller_at_the_halts_token() {
    if supervised("live::a_halts_inspection_again_reaches_the_caller_at_the_halts_token") {
        return;
    }
    let (executable, mut control, mut events, started, halt) =
        halted_and_stopped("live-again", MANUAL);
    assert_eq!(halt.state, Known::Known(DebugState::AtFailure));
    let first = halt.inspection.as_ref().unwrap();
    assert_eq!(
        first
            .held
            .iter()
            .map(|h| (h.role.as_str(), h.pair.as_deref()))
            .collect::<Vec<_>>(),
        [("cooler", Some("running"))]
    );
    let ClientEvent::Inspection(stopped) = event(&mut events) else {
        panic!("no inspection after the manual stop");
    };
    assert_eq!(
        (stopped.run.as_str(), stopped.token),
        (started.run.as_str(), halt.token)
    );
    assert!(stopped.inspection.held.is_empty(), "{stopped:?}");
    assert_eq!(stopped.inspection.targets, first.targets);
    let read = block_on(control.manual(&manual_at(MANUAL, 1, &started.run))).unwrap();
    assert_eq!(read.outcome, Known::Known(ManualCompletion::Done));
    let ClientEvent::Inspection(state) = event(&mut events) else {
        panic!("no inspection after the manual read");
    };
    assert_eq!(state.token, halt.token);
    let target = &state.inspection.targets[0];
    assert_eq!(
        (
            target.role.as_str(),
            target.outcome.clone(),
            target.state.as_ref().map(|s| s.source.clone())
        ),
        (
            "probe",
            Some(Known::Known(ManualCompletion::Done)),
            Some(Known::Known(hbs_schema::Source::Bench))
        )
    );
    block_on(control.debug_control(DebugControl {
        run: started.run.clone(),
        token: halt.token,
        operation: Known::Known(DebugOperation::Continue),
        breakpoints: None,
    }))
    .unwrap();
    let ClientEvent::Debug(running) = event(&mut events) else {
        panic!("no observation after the continue");
    };
    assert_eq!(
        (running.state.clone(), running.token),
        (Known::Known(DebugState::Running), halt.token + 1)
    );
    let ClientEvent::Finished(_) = event(&mut events) else {
        panic!("the run did not finish");
    };
    block_on(control.shutdown()).unwrap();
    check_journal(&executable, MANUAL);
}

/// `script` with the params of each line of `method` changed by `change`, written again by the
/// wire codec (its bytes are the hand bytes when nothing changed); every other line the same.
fn edited<T: Body>(script: &str, method: c::Method, change: impl Fn(&mut T)) -> String {
    script
        .lines()
        .map(|line| {
            let Some(message) = line
                .strip_prefix("< ")
                .or_else(|| line.strip_prefix("> "))
                .map(|text| hbs_rpc::Message::parse(text.as_bytes()).unwrap())
            else {
                return format!("{line}\n");
            };
            let named = match &message.kind {
                hbs_rpc::MessageKind::Notification { method: name }
                | hbs_rpc::MessageKind::Request { method: name, .. } => name == method.as_str(),
                _ => false,
            };
            let Some(params) = message.field("params").filter(|_| named) else {
                return format!("{line}\n");
            };
            let mut body = T::decode(params).unwrap().value;
            change(&mut body);
            format!(
                "{}\n",
                line.replace(params.get(), body.encode().unwrap().get())
            )
        })
        .collect()
}

/// A halt's inspection again that is not the halt's is the protocol's end with its line: at a
/// token older or newer than the halt's, for a start that did not ask for the inspection, and at
/// a token that is not a halt (the run goes on). The slips: an inspection taken for a token the
/// client does not hold as a halt (a stale or unseen one), or one it did not ask for.
#[test]
fn an_inspection_again_that_is_not_the_halts_is_a_protocol_fault() {
    if supervised("live::an_inspection_again_that_is_not_the_halts_is_a_protocol_fault") {
        return;
    }
    let token = |token: u64| {
        edited(
            MANUAL,
            c::Method::DebugInspection,
            move |again: &mut c::DebugInspection| {
                again.token = token;
            },
        )
    };
    let uninspected = |running: bool| {
        edited(
            MANUAL,
            c::Method::DebugChanged,
            move |halt: &mut DebugChanged| {
                if halt.token == 2 {
                    halt.inspection = None;
                    if running {
                        halt.state = Known::Known(DebugState::Running);
                    }
                }
            },
        )
    };
    let unasked = edited(
        &uninspected(false),
        c::Method::DebugStart,
        |start: &mut DebugStart| start.inspect = None,
    );
    let cases = [
        ("live-older", token(1)),
        ("live-newer", token(3)),
        ("live-unasked", unasked),
        ("live-running", uninspected(true)),
    ];
    for (name, script) in cases {
        assert_ne!(script, MANUAL, "{name}");
        let (_, _control, mut events, _, _) = halted_and_stopped(name, &script);
        let ClientEvent::Ended(EngineEnd::Protocol(ProtocolFault::Unexpected { raw })) =
            event(&mut events)
        else {
            panic!("{name}: the inspection again did not end the session");
        };
        let line = hbs_rpc::Message::parse(raw.as_bytes()).unwrap();
        assert!(
            matches!(&line.kind, hbs_rpc::MessageKind::Notification { method } if method == c::Method::DebugInspection.as_str()),
            "{name}: {raw}"
        );
    }
}
