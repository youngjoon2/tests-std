//! FX-ASK2 (ADR 0043): a person line the engine asks the client's person over the control channel
//! (`run.person_asked`, `run.person_answer`, `run.person_ended`), against the hand bytes of
//! `fixtures/s9/operator/person.transcript`. The methods before the package keep their bytes:
//! every other transcript of the control channel is read by its own tests as before.
#![cfg(test)]
use super::*;
use hbs_schema::{ClockName, Nanos, ScopeSeg};

const TRANSCRIPT: &str = include_str!("../../../../fixtures/s9/operator/person.transcript");

fn params(line: &str) -> &str {
    line.split_once("\"params\":")
        .and_then(|(_, params)| params.strip_suffix('}'))
        .unwrap_or_else(|| panic!("no params object: {line}"))
}

/// The params of every line of the transcript with `method`, in order.
fn each(method: &str) -> Vec<&'static str> {
    TRANSCRIPT
        .lines()
        .filter(|line| line.contains(&format!("\"method\":\"{method}\"")))
        .map(params)
        .collect()
}

fn step(line: u32, test: u32) -> hbs_schema::StepRef {
    hbs_schema::StepRef {
        input: hbs_schema::Digest::new(&format!("sha256:{}", "a".repeat(64))).unwrap(),
        line,
        path: vec![ScopeSeg::File, ScopeSeg::Test(test)],
    }
}

fn asked(token: u64, line: PersonLine, at: (u32, u32), text: &str, instant: u64) -> PersonAsked {
    PersonAsked {
        run: "00000001".into(),
        token,
        line: Known::Known(line),
        step: step(at.0, at.1),
        text: text.into(),
        limit_ms: 60_000,
        at: (Known::Known(ClockName::Virtual), Nanos(instant)),
        until: Nanos(instant + 60_000_000_000),
    }
}

/// Each person line of the transcript reads to the values written here by hand and writes back
/// to its bytes. The slips: a member lost, renamed or out of order, the line's kind or its step
/// misread, the clock or the wait's end dropped, the answer's spelling another one, the asking's
/// token taken from another member.
#[test]
fn the_person_lines_read_and_write_the_hand_bytes() {
    let asks = each("run.person_asked");
    let expected = [
        asked(1, PersonLine::Ask, (8, 1), "Is the LED green?", 0),
        asked(2, PersonLine::Operator, (9, 1), "Press the reset button", 0),
        asked(
            3,
            PersonLine::Ask,
            (15, 2),
            "Did the display light?",
            100_000_000,
        ),
        asked(
            4,
            PersonLine::Ask,
            (19, 3),
            "Is the fan running?",
            100_000_000,
        ),
    ];
    assert_eq!(asks.len(), expected.len());
    for (text, value) in asks.iter().zip(expected) {
        check(value, text);
    }
    let answers = each("run.person_answer");
    let replies = [
        PersonReply::Yes,
        PersonReply::Confirmed,
        PersonReply::No,
        PersonReply::Timeout,
    ];
    assert_eq!(answers.len(), replies.len());
    for (token, (text, reply)) in (1..).zip(answers.iter().zip(replies)) {
        check(
            PersonAnswer {
                run: "*".into(),
                token,
                answer: Known::Known(reply),
            },
            text,
        );
    }
    // The ends before FX-ASK3 have no answer member, and an end without one writes them as
    // they were.
    let ended = each("run.person_ended");
    assert_eq!(ended.len(), 4);
    for (token, text) in (1..).zip(ended) {
        check(
            PersonEnded {
                run: "00000001".into(),
                token,
                answer: None,
            },
            text,
        );
    }
}

const BENCH: &str = include_str!("../../../../fixtures/s9/operator/bench-person.transcript");

/// The params of every line of the bench transcript with `method`, in order.
fn bench_each(method: &str) -> Vec<&'static str> {
    BENCH
        .lines()
        .filter(|line| line.contains(&format!("\"method\":\"{method}\"")))
        .map(params)
        .collect()
}

/// The error objects of the bench transcript's refusals, in order.
fn bench_errors() -> Vec<&'static str> {
    BENCH
        .lines()
        .filter_map(|line| line.strip_prefix("< {\"error\":"))
        .map(|rest| {
            rest.split_once(",\"id\":")
                .map(|(error, _)| error)
                .unwrap_or_else(|| panic!("no id after the error: {rest}"))
        })
        .collect()
}

/// FX-ASK3 (F1, C2): the bench transcript's lines. An end of an asking the engine ended itself
/// names the answer it gave the line (`timeout`); the refusals of a client's answer to an asking
/// that had ended name their reason, which the table knows as an end of the asking. The slips:
/// the answer member dropped, renamed or written for an end without one (the ends of
/// `person.transcript` keep their bytes, above), a late answer refused as another reason, a
/// reason read as one that leaves the asking open.
#[test]
fn the_bench_ends_and_refusals_read_and_write_the_hand_bytes() {
    let asks = bench_each("run.person_asked");
    assert_eq!(asks.len(), 2);
    let asked = |token, line, at: u32, text: &str, instant: u64, until: u64| PersonAsked {
        run: "00000001".into(),
        token,
        line: Known::Known(line),
        step: step(at, 1),
        text: text.into(),
        limit_ms: 2_000,
        at: (Known::Known(ClockName::Engine), Nanos(instant)),
        until: Nanos(until),
    };
    check(
        asked(
            1,
            PersonLine::Ask,
            8,
            "Is the LED green?",
            1_000_000,
            2_001_000_000,
        ),
        asks[0],
    );
    check(
        asked(
            2,
            PersonLine::Operator,
            9,
            "Press the reset button",
            2_001_500_000,
            4_001_000_000,
        ),
        asks[1],
    );
    let ended = bench_each("run.person_ended");
    assert_eq!(ended.len(), 2);
    for (token, text) in (1..).zip(ended) {
        check(
            PersonEnded {
                run: "00000001".into(),
                token,
                answer: Some(Known::Known(PersonReply::Timeout)),
            },
            text,
        );
    }
    let answers = bench_each("run.person_answer");
    for (token, (text, reply)) in (1..).zip(
        answers
            .iter()
            .zip([PersonReply::Timeout, PersonReply::Confirmed]),
    ) {
        check(
            PersonAnswer {
                run: "*".into(),
                token,
                answer: Known::Known(reply),
            },
            text,
        );
    }
    let errors = bench_errors();
    assert_eq!(errors.len(), 2);
    for (text, reason) in errors
        .iter()
        .zip([PersonRefusal::NotAsking, PersonRefusal::Late])
    {
        let error = ErrorObject {
            code: ErrorKind::InvalidRequest.code(),
            message: "invalid_request".into(),
            data: ErrorData {
                kind: Known::Known(reason.kind()),
                detail: Some(reason.as_str().into()),
                reason: None,
            },
        };
        check(error, text);
        assert!(reason.asking_ended(), "{reason:?}");
    }
    // An end's answer this version does not know is kept as written; a known one held as
    // unknown is not written.
    let unknown = bench_each("run.person_ended")[0].replace("timeout", "abandoned");
    let read = PersonEnded::decode(&raw(&unknown)).unwrap().value;
    assert_eq!(read.answer, Some(Known::Unrecognized("abandoned".into())));
    check(read, &unknown);
    let held = PersonEnded {
        run: "r".into(),
        token: 1,
        answer: Some(Known::Unrecognized("timeout".into())),
    };
    assert!(held.encode().is_err());
}

/// FX-ASK3 (F1, F4): the reasons of a refused answer by hand: their spellings, their error kinds
/// and which of them say the asking had ended. The slips: a reason spelled otherwise than the
/// engine writes it, `person_answer_pending` refused as anything but busy, a refusal that leaves
/// the asking open (`answer_unfit`, `person_answer_refused`) taken as its end, or an end
/// (`person_run_ended`) taken as a failure of the answer.
#[test]
fn the_refusals_of_an_answer_are_the_hand_table() {
    let table = PersonRefusal::ALL.map(|r| (r.as_str(), r.kind(), r.asking_ended()));
    assert_eq!(
        table,
        [
            ("no_person_asking", ErrorKind::InvalidRequest, true),
            ("answer_unfit", ErrorKind::InvalidRequest, false),
            ("person_answer_refused", ErrorKind::InvalidRequest, false),
            ("person_answer_pending", ErrorKind::Busy, false),
            ("person_run_ended", ErrorKind::InvalidRequest, true),
            ("person_answer_late", ErrorKind::InvalidRequest, true),
            ("engine_error", ErrorKind::OutcomeUnknown, false),
        ]
    );
    for reason in PersonRefusal::ALL {
        assert_eq!(PersonRefusal::parse(reason.as_str()), Some(reason));
    }
    assert_eq!(PersonRefusal::parse("stale_debug_token"), None);
}

/// FX-ASK3 (F3): an asking whose wait left is longer than its whole limit is refused both ways,
/// and so is a limit too long to measure in nanoseconds: no client is given a length it cannot
/// measure. The slips: the wait left taken past the limit the asking states, a limit whose
/// nanoseconds overflow read as a short one.
#[test]
fn an_asking_whose_wait_is_longer_than_its_limit_is_refused() {
    let first = bench_each("run.person_asked")[0];
    // Its wait left is the whole limit: one millisecond less of limit is too short for it.
    let short = first.replace(r#""limit_ms":2000"#, r#""limit_ms":1999"#);
    assert_ne!(short, first);
    assert!(PersonAsked::decode(&raw(&short)).is_err(), "{short}");
    let huge = first.replace(r#""limit_ms":2000"#, &format!(r#""limit_ms":{}"#, u64::MAX));
    assert!(PersonAsked::decode(&raw(&huge)).is_err(), "{huge}");
    let mut long = PersonAsked::decode(&raw(first)).unwrap().value;
    long.limit_ms = 1_999;
    assert!(long.encode().is_err());
    long.limit_ms = u64::MAX;
    assert!(long.encode().is_err());
}

/// The three methods are the control channel's: the asking and its end go from the engine as
/// notifications, the answer from the client as a request of the normal lane; their run is
/// masked as every other run of the channel. The slips: a direction or a kind reversed, the
/// answer sent urgent, the run left unmasked (a transcript that holds a run id of the PC).
#[test]
fn the_person_methods_go_their_way_and_mask_their_run() {
    use Direction::{ClientToEngine as Down, EngineToClient as Up};
    for (name, direction, kind) in [
        ("run.person_asked", Up, MessageKind::Notification),
        ("run.person_answer", Down, MessageKind::Request),
        ("run.person_ended", Up, MessageKind::Notification),
    ] {
        let method = Method::parse(name).unwrap();
        assert_eq!(
            (method.direction(), method.kind(), method.class()),
            (direction, kind, MessageClass::Normal),
            "{name}"
        );
    }
    for (line, masked) in [
        (
            r#"{"jsonrpc":"2.0","method":"run.person_asked","params":{"run":"00000001","token":1,"text":"stays"}}"#,
            r#"{"jsonrpc":"2.0","method":"run.person_asked","params":{"run":"*","token":1,"text":"stays"}}"#,
        ),
        (
            r#"{"id":"rpc:3","jsonrpc":"2.0","method":"run.person_answer","params":{"run":"00000001","token":1,"answer":"yes"}}"#,
            r#"{"id":"rpc:3","jsonrpc":"2.0","method":"run.person_answer","params":{"run":"*","token":1,"answer":"yes"}}"#,
        ),
        (
            r#"{"jsonrpc":"2.0","method":"run.person_ended","params":{"run":"00000001","token":1}}"#,
            r#"{"jsonrpc":"2.0","method":"run.person_ended","params":{"run":"*","token":1}}"#,
        ),
    ] {
        assert_eq!(mask_transcript_line(line).unwrap(), masked);
    }
    // The client's lines of the transcript are written masked already.
    for line in TRANSCRIPT
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
    {
        assert_eq!(mask_transcript_line(line).unwrap(), line);
    }
}

/// What the codec refuses or keeps: an asking without its text or whose wait ends before it
/// asked is refused both ways; a line kind, a clock or an answer this version does not know is
/// kept as written (the client cannot answer a line it does not know, and says why). The slips:
/// an empty question shown as one, a negative wait taken as a long one, an unknown spelling
/// dropped or read as a known one.
#[test]
fn an_asking_without_its_text_or_its_wait_is_refused_and_unknown_spellings_kept() {
    let first = each("run.person_asked")[0];
    let later = each("run.person_asked")[2];
    for (asking, from, to) in [
        (first, r#""text":"Is the LED green?""#, r#""text":"""#),
        (later, r#""until_ns":60100000000"#, r#""until_ns":99999999"#),
    ] {
        let edited = asking.replace(from, to);
        assert_ne!(edited, asking);
        assert!(PersonAsked::decode(&raw(&edited)).is_err(), "{edited}");
    }
    let mut empty = asked(1, PersonLine::Ask, (8, 1), "x", 5);
    empty.text.clear();
    assert!(empty.encode().is_err());
    let mut early = asked(1, PersonLine::Ask, (8, 1), "x", 5);
    early.until = Nanos(4);
    assert!(early.encode().is_err());
    let unknown = first
        .replace(r#""line":"ask""#, r#""line":"checklist""#)
        .replace(r#""clock":"virtual""#, r#""clock":"sundial""#);
    let read = PersonAsked::decode(&raw(&unknown)).unwrap().value;
    assert_eq!(read.line, Known::Unrecognized("checklist".into()));
    assert_eq!(read.at.0, Known::Unrecognized("sundial".into()));
    check(read, &unknown);
    let answer = each("run.person_answer")[0].replace(r#""answer":"yes""#, r#""answer":"maybe""#);
    let read = PersonAnswer::decode(&raw(&answer)).unwrap().value;
    assert_eq!(read.answer, Known::Unrecognized("maybe".into()));
    check(read, &answer);
    // A known spelling held as unknown is not written: read back it would be the known one.
    let held = PersonAnswer {
        run: "r".into(),
        token: 1,
        answer: Known::Unrecognized("yes".into()),
    };
    assert!(held.encode().is_err());
    assert_eq!(
        PersonLine::ALL.map(|line| line.as_str()),
        ["ask", "operator"]
    );
}
