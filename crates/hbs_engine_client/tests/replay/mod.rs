use super::support::*;
use futures::{FutureExt, executor::block_on};
use hbs_engine_client::*;
use hbs_wire::control as c;

#[test]
fn every_hand_transcript_matches_the_actual_client_journal() {
    if supervised("replay::every_hand_transcript_matches_the_actual_client_journal") {
        return;
    }
    for (name, script) in [
        ("handshake", HANDSHAKE),
        ("boot", BOOT),
        ("digest", DIGEST),
        ("refused", REFUSED),
        ("stop", STOP),
    ] {
        let executable = install(name, format!("{script}! exit 0\n"));
        let (mut control, mut events) = launched(&executable);
        assert_eq!(block_on(control.heartbeat()), Err(ClientError::NotReady));
        assert_eq!(
            block_on(control.start(request(BOOT, c::Method::Start))),
            Err(ClientError::NotReady)
        );
        handshake(&mut control);
        if name != "handshake" {
            let outcome = block_on(control.start(request(script, c::Method::Start))).unwrap();
            if name == "digest" {
                let StartOutcome::NotStarted(value) = outcome else {
                    panic!("{outcome:?}");
                };
                assert_eq!(value.target, Known::Known(Target::Simulated));
                assert!(matches!(value.reason, RefusalData::DigestMismatch { .. }));
                // Compare the exact text received, including its Korean and relative path.
                let expected = script
                    .lines()
                    .filter_map(|line| line.strip_prefix("< "))
                    .map(|line| hbs_rpc::Message::parse(line.as_bytes()).unwrap())
                    .find_map(|message| {
                        use hbs_wire::device::Body;
                        let raw = message.field("result")?;
                        match c::StartReply::decode(raw).ok()?.value {
                            c::StartReply::NotStarted(value) => Some(value.message),
                            _ => None,
                        }
                    })
                    .unwrap();
                assert_eq!(value.message, expected);
            } else {
                let StartOutcome::Started(started) = outcome else {
                    panic!("{outcome:?}");
                };
                assert_eq!(started.run, "*");
                assert_eq!(started.directory, "*");
                if name != "refused" {
                    let ClientEvent::Progress(progress) = event(&mut events) else {
                        panic!("missing progress");
                    };
                    assert_eq!(progress.run, started.run);
                    assert_eq!(progress.target, started.target);
                    assert_eq!(progress.frames.len(), 1);
                }
                if name == "stop" {
                    let accepted = block_on(control.stop(&started.run)).unwrap();
                    assert_eq!(accepted, StopRequested {});
                }
                let ClientEvent::Finished(finished) = event(&mut events) else {
                    panic!("missing finished");
                };
                let expected_code = match name {
                    "boot" => 0,
                    "stop" => 2, // An interrupted ordinary simulation retains the stage-two exit.
                    "refused" => 2,
                    _ => unreachable!(),
                };
                assert_eq!(finished.exit_code, expected_code);
                assert!(finished.complete);
                assert_eq!(finished.directory, started.directory);
                assert_eq!(finished.target, started.target);
            }
        }
        block_on(control.shutdown()).unwrap();
        ended(&mut events);
        check_journal(&executable, script);
    }
}

/// The refusal of the digest exchange, as a `load` refusal with the engine's words in both
/// languages (FX-CLI3), by hand.
const WORDS: &str = include_str!("words.lines");

/// The one reply line of [`WORDS`].
fn words_reply() -> String {
    assert_eq!(
        WORDS.lines().next(),
        Some("hbs-lines 1 control refused start words")
    );
    let reply = WORDS
        .lines()
        .skip(1)
        .find_map(|line| line.strip_prefix("refusal = "))
        .unwrap();
    format!("< {reply}")
}

/// FX-CLI3: a refused start that carries the engine's words in English and Korean reaches the
/// caller with both, beside the Korean message. The slips it catches: the new member read as an
/// unknown one (the start would end the engine as a protocol fault), the words dropped, the two
/// languages swapped.
#[test]
fn a_refused_start_gives_the_caller_the_engines_words_in_both_languages() {
    if supervised("replay::a_refused_start_gives_the_caller_the_engines_words_in_both_languages") {
        return;
    }
    let refusal = words_reply();
    let script: String = DIGEST
        .lines()
        .map(|line| {
            if line.starts_with("< ") && line.contains("\"not_started\"") {
                refusal.as_str()
            } else {
                line
            }
        })
        .map(|line| format!("{line}\n"))
        .collect();
    assert_ne!(script, DIGEST, "the digest refusal was replaced");
    let executable = install("words", format!("{script}! exit 0\n"));
    let (mut control, mut events) = launched(&executable);
    handshake(&mut control);
    let outcome = block_on(control.start(request(DIGEST, c::Method::Start))).unwrap();
    assert_eq!(
        outcome,
        StartOutcome::NotStarted(NotStarted {
            target: Known::Known(Target::Simulated),
            reason: RefusalData::Load {
                path: Some("*".into()),
                detail: "EXAMPLE system words".into(),
            },
            message: "hbs: tests/example.hbt: 파일을 읽지 못했다: EXAMPLE system words".into(),
            words: Some(Box::new(c::ErrorReason {
                english: "hbs: tests/example.hbt: could not read file: EXAMPLE system words".into(),
                korean: "hbs: tests/example.hbt: 파일을 읽지 못했다: EXAMPLE system words".into(),
            })),
        })
    );
    block_on(control.shutdown()).unwrap();
    ended(&mut events);
    check_journal(&executable, &script);
}

#[test]
fn lost_start_is_unknown_and_lost_engine_is_one_event_without_retry() {
    if supervised("replay::lost_start_is_unknown_and_lost_engine_is_one_event_without_retry") {
        return;
    }
    let executable = install("unknown", UNKNOWN);
    let (mut control, mut events) = launched(&executable);
    handshake(&mut control);
    let StartOutcome::OutcomeUnknown { reason } =
        block_on(control.start(request(UNKNOWN, c::Method::Start))).unwrap()
    else {
        panic!("start was replaced by a known result");
    };
    assert!(matches!(reason, EngineEnd::Transport(_)));
    assert_eq!(ended(&mut events), reason);
    assert!(matches!(
        block_on(control.start(request(BOOT, c::Method::Start))),
        Err(ClientError::Ended(_))
    ));
    check_journal(&executable, UNKNOWN);

    // The lost fixture ends immediately and may race the credit receipt; both observations
    // are legitimate transport loss, never evidence of a safe or successful run.
    let executable = install("lost", LOST);
    let (mut control, mut events) = launched(&executable);
    handshake(&mut control);
    started(&mut control);
    let first = event(&mut events);
    if matches!(first, ClientEvent::Progress(_)) {
        ended(&mut events);
    } else {
        assert!(matches!(first, ClientEvent::Ended(_)));
        assert_eq!(block_on(events.next_event()), Ok(None));
    }
    let raw = journal(&executable);
    assert_eq!(
        raw.lines()
            .filter(|line| line.contains(c::Method::Start.as_str()))
            .count(),
        1
    );
    assert_eq!(
        raw.lines()
            .filter(|line| line.contains(c::Method::Initialize.as_str()))
            .count(),
        1
    );
}

#[test]
fn heartbeat_is_only_explicit_and_does_not_borrow_an_outstanding_reply() {
    if supervised("replay::heartbeat_is_only_explicit_and_does_not_borrow_an_outstanding_reply") {
        return;
    }
    let executable = install("beats", format!("{HEARTBEAT}! exit 0\n"));
    let (mut control, mut events) = launched(&executable);
    handshake(&mut control);
    let run = started(&mut control);
    assert!(matches!(event(&mut events), ClientEvent::Progress(_)));
    block_on(control.heartbeat()).unwrap();
    let stopping = control.stop(&run.run);
    block_on(control.heartbeat()).unwrap();
    assert_eq!(block_on(stopping).unwrap(), StopRequested {});
    assert!(matches!(event(&mut events), ClientEvent::Finished(_)));
    block_on(control.heartbeat()).unwrap();
    block_on(control.shutdown()).unwrap();
    ended(&mut events);
    let raw = journal(&executable);
    let heartbeat = include_str!("../../../../fixtures/s3/control/variants.lines")
        .lines()
        .nth(13)
        .unwrap()
        .strip_prefix("> ")
        .unwrap();
    assert_eq!(raw.lines().filter(|line| *line == heartbeat).count(), 3);
    let others: Vec<_> = raw
        .lines()
        .skip(1)
        .filter(|line| *line != heartbeat)
        .map(|line| c::mask_transcript_line(line).unwrap())
        .collect();
    assert_eq!(others, sent(HEARTBEAT));
}

#[test]
fn abandoned_reply_is_processed_by_events_and_progress_credit_is_not_automatic() {
    if supervised(
        "replay::abandoned_reply_is_processed_by_events_and_progress_credit_is_not_automatic",
    ) {
        return;
    }
    // A stop reply is the barrier after the queued progress. No next_event call occurred.
    let mut script = head(STOP, 6);
    for line in STOP.lines().skip(7).take(3) {
        script.push_str(line);
        script.push('\n');
    }
    script.push_str(STOP.lines().nth(6).unwrap());
    script.push('\n');
    for line in STOP.lines().skip(10) {
        script.push_str(line);
        script.push('\n');
    }
    let executable = install("credit", script + "! exit 0\n");
    let (mut control, mut events) = launched(&executable);
    handshake(&mut control);
    let run = started(&mut control);
    block_on(control.stop(&run.run)).unwrap();
    assert!(!journal(&executable).contains(c::Method::Credit.as_str()));
    assert!(matches!(event(&mut events), ClientEvent::Progress(_)));
    assert!(matches!(event(&mut events), ClientEvent::Finished(_)));
    block_on(control.shutdown()).unwrap();
    ended(&mut events);
    assert_eq!(
        journal(&executable)
            .lines()
            .filter(|line| line.contains(c::Method::Credit.as_str()))
            .count(),
        1
    );

    let executable = install("dropped", format!("{BOOT}! exit 0\n"));
    let (mut control, mut events) = launched(&executable);
    handshake(&mut control);
    drop(control.start(request(BOOT, c::Method::Start)));
    assert!(matches!(event(&mut events), ClientEvent::Progress(_)));
    assert!(matches!(event(&mut events), ClientEvent::Finished(_)));
    block_on(control.shutdown()).unwrap();
    ended(&mut events);
    check_journal(&executable, BOOT);
}

#[test]
fn close_and_owner_drop_deliver_eof_and_never_kill_or_restart() {
    if supervised("replay::close_and_owner_drop_deliver_eof_and_never_kill_or_restart") {
        return;
    }
    for drop_owner in [false, true] {
        let script = head(HANDSHAKE, 3) + "! hold\n";
        let executable = install(if drop_owner { "drop" } else { "close" }, &script);
        let (mut control, mut events) = launched(&executable);
        handshake(&mut control);
        if drop_owner {
            drop(control);
        } else {
            control.close();
            control.close();
            drop(control);
        }
        assert!(matches!(
            ended(&mut events),
            EngineEnd::Transport(hbs_rpc::EndReason::StdoutClosed)
        ));
        check_journal(&executable, &script);
    }
    // Partly polled shared transitions must not retain a cyclic owner after drop.
    let script = head(UNKNOWN, 4) + "! hold\n";
    let executable = install("pending-drop", &script);
    let (mut control, mut events) = launched(&executable);
    handshake(&mut control);
    let future = control.start(request(BOOT, c::Method::Start));
    assert!(future.now_or_never().is_none());
    drop(control);
    ended(&mut events);
    check_journal(&executable, &script);
}
