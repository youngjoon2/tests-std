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
    let ended = each("run.person_ended");
    assert_eq!(ended.len(), 4);
    for (token, text) in (1..).zip(ended) {
        check(
            PersonEnded {
                run: "00000001".into(),
                token,
            },
            text,
        );
    }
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
