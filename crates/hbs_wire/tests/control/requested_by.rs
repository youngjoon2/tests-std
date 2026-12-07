//! Contract 59, 8 (ADR 0045; package AIC-R): the start's member `requested_by`, who started the
//! run, held against the hand transcript `fixtures/s10/control/agent-start.transcript`. A start
//! without it keeps the bytes of before; every other start of the control channel is read by its
//! own tests as before.
#![cfg(test)]
use super::*;
use hbs_wire::WireError;

const TRANSCRIPT: &str = include_str!("../../../../fixtures/s10/control/agent-start.transcript");

/// The params of the transcript's start line, as sent.
fn sent_start() -> &'static str {
    let line = TRANSCRIPT
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .find(|line| line.contains("\"method\":\"run.start\""))
        .unwrap_or_else(|| panic!("the transcript starts a run"));
    line.split_once("\"params\":")
        .and_then(|(_, params)| params.strip_suffix('}'))
        .unwrap_or_else(|| panic!("no params object: {line}"))
}

/// The member `requested_by` of the transcript's start, as its bytes are.
const MEMBER: &str = r#","requested_by":{"by":"agent","agent":"claude","approval":"asked"}"#;

fn agent(agent: AgentName, approval: AgentApproval) -> Known<StartedBy> {
    Known::Known(StartedBy::Agent { agent, approval })
}

fn read(text: &str) -> Result<hbs_wire::Received<Start>, WireError> {
    Start::decode(&raw(text))
}

/// The transcript's start reads with who started it, the agent and the approval of its card, as
/// its last member, and writes back to its bytes; without the member it is the start of before
/// (`None`), and writes so. Each agent and approval is written in its spelling, after
/// `real_time`. The slips: the member dropped, read into another member's place, written
/// before another member, a spelling of another agent or approval, a person's start written
/// with an empty or `null` member.
#[test]
fn the_start_of_an_ai_operation_says_who_started_it_as_the_hand_bytes() {
    let text = sent_start();
    assert!(text.ends_with(&format!("{MEMBER}}}")), "{text}");
    let received = read(text).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(received.unknown_fields.is_empty());
    let start = received.value;
    assert_eq!(
        start.requested_by,
        Some(agent(AgentName::Claude, AgentApproval::Asked))
    );
    assert_eq!(start.monitor, Some(true));
    assert_eq!(start.encode().unwrap().get(), text);

    let before = text.replacen(MEMBER, "", 1);
    let person = read(&before).unwrap_or_else(|e| panic!("{e:?}")).value;
    assert_eq!(person.requested_by, None);
    assert_eq!(
        Start {
            requested_by: None,
            ..start.clone()
        },
        person
    );
    assert_eq!(person.encode().unwrap().get(), before);

    for (name, agent_spelling) in [
        (AgentName::Claude, "claude"),
        (AgentName::Codex, "codex"),
        (AgentName::Copilot, "copilot"),
    ] {
        for (approval, approval_spelling) in [
            (AgentApproval::Asked, "asked"),
            (AgentApproval::KindAllowed, "kind_allowed"),
            (AgentApproval::WithoutApproval, "without_approval"),
        ] {
            let by = Start {
                requested_by: Some(agent(name, approval)),
                ..person.clone()
            };
            let expected = format!(
                r#"{},"requested_by":{{"by":"agent","agent":"{agent_spelling}","approval":"{approval_spelling}"}}}}"#,
                &before[..before.len() - 1]
            );
            check(by, &expected);
        }
    }
}

/// The inner start of a debug start carries the member in the same place: the last of `start`.
/// The slip: a debug start that drops who started the run.
#[test]
fn a_debug_start_says_who_started_it_inside_its_start() {
    let text = sent_start();
    let start = read(text).unwrap_or_else(|e| panic!("{e:?}")).value;
    let debug = DebugStart {
        start,
        breakpoints: Vec::new(),
        pause_on_failure: false,
        inspect: None,
        values: None,
    };
    check(
        debug,
        &format!(r#"{{"start":{text},"breakpoints":[],"pause_on_failure":false}}"#),
    );
}

/// A member this version does not read (an agent, an approval or a `by` it does not know) is
/// kept as the member's text and written back as it was; one of the wrong shape is refused with
/// the member it names. A value this version reads, held as text, is not written. The slips: an
/// unknown agent read as a known one or dropped, an empty member taken for nobody, a known value
/// written as if unknown.
#[test]
fn a_requested_by_this_version_does_not_read_is_kept_and_a_wrong_one_refused() {
    let text = sent_start();
    let with = |member: &str| text.replacen(MEMBER, &format!(r#","requested_by":{member}"#), 1);
    for member in [
        r#"{"by":"agent","agent":"gemini","approval":"asked"}"#,
        r#"{"by":"agent","agent":"claude","approval":"maybe"}"#,
        r#"{"by":"person"}"#,
        r#"{"by":"robot","agent":7,"seat":{"row":1}}"#,
    ] {
        let line = with(member);
        let received = read(&line).unwrap_or_else(|e| panic!("{member}: {e:?}"));
        assert!(received.unknown_fields.is_empty(), "{member}");
        assert_eq!(
            received.value.requested_by,
            Some(Known::Unrecognized(member.to_owned())),
            "{member}"
        );
        assert_eq!(received.value.encode().unwrap().get(), line, "{member}");
    }
    // Inside a value this version reads, a member it does not know is reported, as anywhere.
    let line = with(r#"{"by":"agent","agent":"claude","approval":"asked","card":1}"#);
    let received = read(&line).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(received.unknown_fields, ["requested_by.card"]);
    assert_eq!(
        received.value.requested_by,
        Some(agent(AgentName::Claude, AgentApproval::Asked))
    );
    for (member, error) in [
        (
            r#""claude""#,
            WireError::WrongType {
                field: "requested_by",
            },
        ),
        (
            r#"null"#,
            WireError::WrongType {
                field: "requested_by",
            },
        ),
        ("{}", WireError::Missing { field: "by" }),
        (
            r#"{"agent":"claude","approval":"asked"}"#,
            WireError::Missing { field: "by" },
        ),
        (r#"{"by":1}"#, WireError::WrongType { field: "by" }),
        (
            r#"{"by":"agent","approval":"asked"}"#,
            WireError::Missing { field: "agent" },
        ),
        (
            r#"{"by":"agent","agent":"claude"}"#,
            WireError::Missing { field: "approval" },
        ),
        (
            r#"{"by":"agent","agent":3,"approval":"asked"}"#,
            WireError::WrongType { field: "agent" },
        ),
    ] {
        assert_eq!(read(&with(member)).err(), Some(error), "{member}");
    }
    let person = read(&text.replacen(MEMBER, "", 1)).unwrap().value;
    for held in [
        r#"{"by":"agent","agent":"claude","approval":"asked"}"#,
        r#""claude""#,
        r#"{"agent":"gemini"}"#,
        r#" {"by":"person"}"#,
    ] {
        let start = Start {
            requested_by: Some(Known::Unrecognized(held.to_owned())),
            ..person.clone()
        };
        assert!(start.encode().is_err(), "{held}");
    }
}
