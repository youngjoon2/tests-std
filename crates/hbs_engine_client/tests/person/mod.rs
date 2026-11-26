//! FX-ASK2 (ADR 0043): a person line the engine asks the caller's person, over the replay peer of
//! the hand transcript `fixtures/s9/operator/person.transcript`. The client gives each asking and
//! its end to the caller in order, sends the caller's answer only for the asking open, and ends
//! the session as a protocol fault when the engine breaks the asking's order; the bytes it sends
//! are the transcript's.
use super::support::*;
use futures::executor::block_on;
use hbs_engine_client::*;
use hbs_wire::control as c;

const SCRIPT: &str = include_str!("../../../../fixtures/s9/operator/person.transcript");

/// The transcript's answers, in order.
fn answers() -> Vec<PersonAnswer> {
    SCRIPT
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .map(|line| hbs_rpc::Message::parse(line.as_bytes()).unwrap())
        .filter(|message| {
            matches!(&message.kind, hbs_rpc::MessageKind::Request { method, .. } if method == c::Method::PersonAnswer.as_str())
        })
        .map(|message| {
            <PersonAnswer as hbs_wire::device::Body>::decode(message.field("params").unwrap())
                .unwrap()
                .value
        })
        .collect()
}

/// Whether the transcript line `line` is the engine's notification `method`.
fn sent_by_engine(line: &str, method: c::Method) -> bool {
    line.strip_prefix("< ").is_some_and(|line| {
        matches!(
            hbs_rpc::Message::parse(line.as_bytes()).unwrap().kind,
            hbs_rpc::MessageKind::Notification { method: name } if name == method.as_str()
        )
    })
}

fn start(control: &mut EngineControl, script: &str) -> Started {
    match block_on(control.start(request(script, c::Method::Start))).unwrap() {
        StartOutcome::Started(started) => started,
        other => panic!("{other:?}"),
    }
}

/// The client half of the transcript: each asking reaches the caller with its line, text, limit
/// and the engine's instants; the caller's answer goes for it and only for it (an answer of an
/// asking not open is refused before anything is sent); each end reaches the caller before the
/// next asking; the run ends. The journal is the transcript's lines. The slips: an asking dropped
/// or refused, an answer sent for an asking not open (a line the journal does not have), an end
/// lost, an asking taken as another run's.
#[test]
fn each_asking_reaches_the_caller_and_its_answer_goes_for_it_alone() {
    if supervised("person::each_asking_reaches_the_caller_and_its_answer_goes_for_it_alone") {
        return;
    }
    let executable = install("person", format!("{SCRIPT}! exit 0\n"));
    let (mut control, mut events) = launched(&executable);
    handshake(&mut control);
    let started = start(&mut control, SCRIPT);
    let early = PersonAnswer {
        run: started.run.clone(),
        token: 1,
        answer: Known::Known(PersonReply::Yes),
    };
    assert_eq!(
        block_on(control.answer_person(early.clone())),
        Err(ClientError::NotReady)
    );
    let expected = [
        (PersonLine::Ask, "Is the LED green?", 0),
        (PersonLine::Operator, "Press the reset button", 0),
        (PersonLine::Ask, "Did the display light?", 100_000_000),
        (PersonLine::Ask, "Is the fan running?", 100_000_000),
    ];
    for (n, (answer, (line, text, at))) in answers().into_iter().zip(expected).enumerate() {
        let ClientEvent::Person(asked) = event(&mut events) else {
            panic!("no asking {}", n + 1);
        };
        assert_eq!(
            (
                asked.run.as_str(),
                asked.token,
                asked.line.clone(),
                asked.text.as_str(),
                asked.limit_ms,
                asked.at.clone(),
                asked.until,
            ),
            (
                started.run.as_str(),
                answer.token,
                Known::Known(line),
                text,
                60_000,
                (Known::Known(ClockName::Virtual), Nanos(at)),
                Nanos(at + 60_000_000_000),
            )
        );
        let other = PersonAnswer {
            token: answer.token + 1,
            ..answer.clone()
        };
        assert_eq!(
            block_on(control.answer_person(PersonAnswer {
                run: started.run.clone(),
                ..other
            })),
            Err(ClientError::NotReady)
        );
        let given = PersonAnswer {
            run: started.run.clone(),
            ..answer
        };
        block_on(control.answer_person(given.clone())).unwrap();
        let ClientEvent::PersonEnded(ended) = event(&mut events) else {
            panic!("no end of asking {}", n + 1);
        };
        assert_eq!(
            (ended.run.as_str(), ended.token),
            (started.run.as_str(), given.token)
        );
        assert_eq!(
            block_on(control.answer_person(given)),
            Err(ClientError::NotReady)
        );
    }
    let ClientEvent::Finished(finished) = event(&mut events) else {
        panic!("the run did not finish");
    };
    assert_eq!(finished.exit_code, 1);
    block_on(control.shutdown()).unwrap();
    check_journal(&executable, SCRIPT);
}

/// The engine's askings in order or the protocol's end: an asking while another is open (its end
/// missing), an end of an asking not open, the run's end while one is open, a token not past the
/// last. Each ends the session with the line received. The slips: a second question shown over
/// the first, an end taken for another asking, a question left over the run's end, a token
/// reused for another line.
#[test]
fn an_asking_out_of_its_order_is_a_protocol_fault() {
    if supervised("person::an_asking_out_of_its_order_is_a_protocol_fault") {
        return;
    }
    let lines: Vec<&str> = SCRIPT.lines().collect();
    let first_end = lines
        .iter()
        .position(|line| sent_by_engine(line, c::Method::PersonEnded))
        .unwrap();
    let asked_at = |n: usize| {
        lines
            .iter()
            .enumerate()
            .filter(|(_, line)| sent_by_engine(line, c::Method::PersonAsked))
            .nth(n)
            .unwrap()
            .0
    };
    let second = asked_at(1);
    // Up to the first asking, then the line that breaks the order.
    let head = |breaking: &str| {
        let mut script: String = lines[..=asked_at(0)]
            .iter()
            .map(|line| format!("{line}\n"))
            .collect();
        script.push_str(breaking);
        script.push_str("\n! exit 0\n");
        script
    };
    let renumbered = lines[second].replace("\"token\":2", "\"token\":1");
    let finished = lines
        .iter()
        .find(|line| sent_by_engine(line, c::Method::Finished))
        .unwrap();
    let after_end = {
        // The first asking answered and ended, then an asking that reuses its token.
        let mut script: String = lines[..=first_end]
            .iter()
            .map(|line| format!("{line}\n"))
            .collect();
        script.push_str(&renumbered);
        script.push_str("\n! exit 0\n");
        script
    };
    for (name, script, breaking) in [
        (
            "person-twice",
            head(lines[second]),
            lines[second].to_owned(),
        ),
        (
            "person-other-end",
            head(&lines[first_end].replace("\"token\":1", "\"token\":2")),
            lines[first_end].replace("\"token\":1", "\"token\":2"),
        ),
        ("person-finished", head(finished), (*finished).to_owned()),
        ("person-reused", after_end, renumbered.clone()),
    ] {
        let executable = install(name, &script);
        let (mut control, mut events) = launched(&executable);
        handshake(&mut control);
        let started = start(&mut control, &script);
        let ClientEvent::Person(_) = event(&mut events) else {
            panic!("{name}: no first asking");
        };
        if name == "person-reused" {
            let answer = PersonAnswer {
                run: started.run.clone(),
                ..answers().remove(0)
            };
            block_on(control.answer_person(answer)).unwrap();
            let ClientEvent::PersonEnded(_) = event(&mut events) else {
                panic!("{name}: no end");
            };
        }
        let ClientEvent::Ended(EngineEnd::Protocol(ProtocolFault::Unexpected { raw })) =
            event(&mut events)
        else {
            panic!("{name}: the order was not refused");
        };
        assert_eq!(
            raw.strip_prefix("< ").unwrap_or(&raw).trim_end(),
            breaking.strip_prefix("< ").unwrap_or(&breaking),
            "{name}"
        );
    }
}
