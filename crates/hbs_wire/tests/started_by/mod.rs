//! Who started the run in the record header (contract 59, 8; `hbs_record.md` 「시작한 쪽」,
//! `hbs_wire.md` 「시작한 쪽」; package AIC-R): the optional member `started_by` of a header of
//! version 4, last before `source`. The hand reference `fixtures/s10/control/agent-started.run.jsonl`
//! is `fixtures/s9/operator/answered.run.jsonl` with that one member added to its header.

use hbs_record::started_by::{AgentApproval, AgentName, StartedBy, StartedByRecord};
use hbs_record::{Event, EventBody, FoldError, Header, exit_code, fold};
use hbs_schema::UnitTable;
use hbs_wire::WireError;
use hbs_wire::record::{decode_line, encode_line, mask_header};

const AGENT: &str = include_str!("../../../../fixtures/s10/control/agent-started.run.jsonl");
const ANSWERED: &str = include_str!("../../../../fixtures/s9/operator/answered.run.jsonl");
/// The masked members of the hand headers as a run writes them (by hand).
const READABLE: &str = include_str!("../../../../fixtures/s9/operator/readable.cases");
/// The member as the hand record holds it.
const MEMBER: &str = r#","started_by":{"by":"agent","agent":"claude","approval":"asked"}"#;

/// `record` with its masked members written as `READABLE` gives them.
fn readable(record: &str) -> String {
    let mut lines = READABLE.lines();
    assert_eq!(lines.next(), Some("hbs-readable-header 1"));
    lines.fold(record.to_owned(), |record, case| {
        let (masked, written) = case
            .split_once('\t')
            .unwrap_or_else(|| panic!("a case of two members: {case}"));
        assert!(record.contains(masked), "{masked}");
        record.replace(masked, written)
    })
}

fn events(record: &str) -> Vec<Event> {
    record
        .lines()
        .map(|line| match decode_line(line, &UnitTable::product()) {
            Ok(read) => {
                assert!(read.unknown_fields.is_empty(), "{line}");
                read.value
            }
            Err(error) => panic!("{error:?}: {line}"),
        })
        .collect()
}

fn header_of(events: &[Event]) -> &Header {
    match &events[0].body {
        EventBody::Header(header) => header,
        other => panic!("no header: {other:?}"),
    }
}

/// The first line of `record` with the member `started_by` given as `member`.
fn first_with(record: &str, member: &str) -> String {
    let first = record.lines().next().unwrap_or_else(|| panic!("a header"));
    assert_eq!(first.matches(MEMBER).count(), 1, "{first}");
    first.replacen(MEMBER, &format!(r#","started_by":{member}"#), 1)
}

/// Acceptance 2 (package AIC-R): the hand record reads with who started it, the agent and the
/// approval, and nothing unknown; every line writes back to its bytes, and its header masks to the
/// hand header (the member is not masked). It is the source record but for that member: the same
/// typed header without it, the same lines after it, the same fold and exit code. The slips: the
/// member dropped or read into another, written in another place than last before `source`,
/// masked, or changing what the record folds to.
#[test]
fn the_agent_started_record_says_who_started_it_and_folds_as_its_source() {
    let agent = events(&readable(AGENT));
    let header = header_of(&agent);
    assert_eq!(header.record, 4);
    assert_eq!(
        header.started_by,
        Some(StartedByRecord::Read(StartedBy::Agent {
            agent: AgentName::Claude,
            approval: AgentApproval::Asked,
        }))
    );
    for (event, line) in agent.iter().zip(readable(AGENT).lines()) {
        assert_eq!(
            encode_line(event, &UnitTable::product()).unwrap(),
            line,
            "{line}"
        );
    }
    let written = encode_line(&agent[0], &UnitTable::product()).unwrap();
    assert!(
        written.ends_with(&format!(r#"{MEMBER},"source":"simulated"}}"#)),
        "{written}"
    );
    assert_eq!(
        mask_header(&written).unwrap(),
        AGENT.lines().next().unwrap()
    );

    let answered = events(&readable(ANSWERED));
    assert_eq!(
        &Header {
            started_by: None,
            ..header.clone()
        },
        header_of(&answered)
    );
    assert_eq!(agent[1..], answered[1..]);
    let (folded, source) = (fold(&agent).unwrap(), fold(&answered).unwrap());
    assert_eq!(folded, source);
    assert_eq!(exit_code(&folded), exit_code(&source));
}

/// A header of version 1 to 3 has no place for the member: the record does not fold, at its
/// header; the same header without the member folds past it (the source record's person lines,
/// of version 4, are then where it stops). A header of version 1 or 2 is written without the
/// inputs' `path_kind` (of version 3). Each agent and approval reads and writes in its spelling.
/// The slips: a fold that takes the member in a header of before, one that stops at the header
/// for another reason, a spelling of another agent or approval.
#[test]
fn only_a_header_of_version_4_says_who_started_the_run() {
    let agent = readable(AGENT);
    let answered = readable(ANSWERED);
    for version in [1, 2, 3] {
        let earlier = |record: &str| {
            let record = record.replacen(r#""record":4,"#, &format!(r#""record":{version},"#), 1);
            events(&if version < 3 {
                record.replace(r#","path_kind":"as_received""#, "")
            } else {
                record
            })
        };
        assert_eq!(
            fold(&earlier(&agent)),
            Err(FoldError::Misplaced { n: 0 }),
            "{version}"
        );
        assert!(
            !matches!(
                fold(&earlier(&answered)),
                Err(FoldError::Misplaced { n: 0 })
            ),
            "{version}"
        );
    }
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
            let line = first_with(
                &agent,
                &format!(
                    r#"{{"by":"agent","agent":"{agent_spelling}","approval":"{approval_spelling}"}}"#
                ),
            );
            let read = events(&line);
            assert_eq!(
                header_of(&read).started_by,
                Some(StartedByRecord::Read(StartedBy::Agent {
                    agent: name,
                    approval
                }))
            );
            assert_eq!(encode_line(&read[0], &UnitTable::product()).unwrap(), line);
        }
    }
}

/// A member this version does not read (an agent, an approval or a `by` it does not know) is the
/// member's text as received (FB-2), and writes back so; the record still folds. One of the wrong
/// shape is refused with the member it names, and a value this version reads, held as text, is
/// not written. The slips: an unknown agent read as a known one or dropped, an empty member taken
/// for nobody, a known value written as if unknown.
#[test]
fn a_started_by_this_version_does_not_read_is_its_text_and_a_wrong_one_is_refused() {
    let agent = readable(AGENT);
    for member in [
        r#"{"by":"agent","agent":"gemini","approval":"asked"}"#,
        r#"{"by":"agent","agent":"codex","approval":"maybe"}"#,
        r#"{"by":"robot","serial":7}"#,
    ] {
        let line = first_with(&agent, member);
        let read = events(&line);
        assert_eq!(
            header_of(&read).started_by,
            Some(StartedByRecord::Unrecognized(member.to_owned())),
            "{member}"
        );
        assert_eq!(encode_line(&read[0], &UnitTable::product()).unwrap(), line);
        let mut record = read;
        record.extend(events(&agent).into_iter().skip(1));
        assert!(fold(&record).is_ok(), "{member}");
    }
    for (member, error) in [
        (
            "{}",
            WireError::WrongType {
                field: "started_by",
            },
        ),
        (
            r#""claude""#,
            WireError::WrongType {
                field: "started_by",
            },
        ),
        (
            "null",
            WireError::WrongType {
                field: "started_by",
            },
        ),
        (
            r#"{"agent":"claude","approval":"asked"}"#,
            WireError::Missing { field: "by" },
        ),
        (
            r#"{"by":"agent","agent":"claude","approval":true}"#,
            WireError::WrongType { field: "approval" },
        ),
    ] {
        assert_eq!(
            decode_line(&first_with(&agent, member), &UnitTable::product()).err(),
            Some(error),
            "{member}"
        );
    }
    let first = events(&agent).swap_remove(0);
    for held in [
        r#"{"by":"agent","agent":"claude","approval":"asked"}"#,
        "[]",
        r#"{"agent":"gemini"}"#,
        r#" {"by":"robot"}"#,
    ] {
        let mut event = first.clone();
        let EventBody::Header(header) = &mut event.body else {
            panic!("no header");
        };
        header.started_by = Some(StartedByRecord::Unrecognized(held.to_owned()));
        assert!(
            encode_line(&event, &UnitTable::product()).is_err(),
            "{held}"
        );
    }
}

/// The source record, whose header has no member, reads with none and writes without it: the
/// bytes of every record of before stay. The slip: a writer that writes the member for nobody.
#[test]
fn a_header_without_the_member_keeps_its_bytes() {
    let answered = readable(ANSWERED);
    let read = events(&answered);
    assert_eq!(header_of(&read).started_by, None);
    let first = answered.lines().next().unwrap();
    assert_eq!(encode_line(&read[0], &UnitTable::product()).unwrap(), first);
    assert!(!first.contains("started_by"));
}
