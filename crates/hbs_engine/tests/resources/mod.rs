//! Contract change P3-C2 (ADR 0061 decisions 2, 6 and 8; `hbs_engine.md`, "P3-C2"): the name the
//! engine gives a session, the record's words for a session's state against the registry's, and
//! the hand cases of the aggregate rule checked against the rule they were written from, before
//! package P3-N2 gives the rule its body (fixtures rule 8).

use hbs_catalog::session::SessionState;
use hbs_engine::resources::{Cover, ResourceRuleError, SessionSerial, aggregate_cover};
use hbs_record::version7::{Basis, SessionWord};
use hbs_schema::{ClockName, Nanos};

const CASES: &str = include_str!("../../../../fixtures/s15/aggregate/basis.cases");

/// The session id of bundle E is `r` and the serial without a leading zero. Catches another
/// prefix or a padded number, which the hand transcripts and records would not match.
#[test]
fn a_session_s_name_is_its_serial() {
    assert_eq!(SessionSerial(1).as_text(), "r1");
    assert_eq!(SessionSerial(12).as_text(), "r12");
}

/// The record's words for a session's state are the registry's, in one order. Catches a word that
/// the record spells otherwise than the type's state field (the record is read without a
/// registry, so the two tables live apart).
#[test]
fn the_record_s_session_words_are_the_registry_s() {
    let record: Vec<&str> = SessionWord::ALL.iter().map(SessionWord::as_str).collect();
    let registry: Vec<&str> = SessionState::ALL
        .iter()
        .map(|state| state.as_str())
        .collect();
    assert_eq!(record, registry);
}

/// The rule is a skeleton until package P3-N2. Catches a skeleton that answers a cover.
#[test]
fn the_aggregate_rule_is_a_skeleton() {
    let basis = Basis {
        samples: 2,
        lost: 0,
        from: Nanos(0),
        to: Nanos(1_000_000_000),
        clock: ClockName::Virtual,
    };
    assert_eq!(
        aggregate_cover(&basis, 1_000_000_000),
        Err(ResourceRuleError::NotInThisStage)
    );
    assert_ne!(Cover::Judge, Cover::SamplesLost);
}

fn number(text: &str) -> u64 {
    text.parse()
        .unwrap_or_else(|error| panic!("{text}: {error}"))
}

/// Every hand case keeps the rule `hbs_engine.md` ("P3-C2") writes: no basis, or a span that runs
/// backwards, is a reply the host does not understand; a lost sample or a span shorter than the
/// window is `samples_lost`; else the value is judged. All three answers have a case. Catches a
/// hand case written against another rule, which package P3-N2 would then follow.
#[test]
fn the_hand_cases_keep_the_rule() {
    let mut lines = CASES.lines();
    assert_eq!(lines.next(), Some("hbs-basis 1"));
    let mut seen: Vec<&str> = Vec::new();
    for line in lines.filter(|line| !line.starts_with('#')) {
        let cells: Vec<&str> = line.split('|').collect();
        let [kind, name, window, basis, cover] = cells.as_slice() else {
            panic!("not five cells: {line}");
        };
        assert_eq!(*kind, "case");
        let window = number(window);
        let expected = if *basis == "none" {
            "not_understood"
        } else {
            let parts: Vec<u64> = basis.split(',').map(number).collect();
            let [_, lost, from, to] = parts.as_slice() else {
                panic!("{name}: {basis}");
            };
            if from > to {
                "not_understood"
            } else if *lost > 0 || to - from < window {
                "samples_lost"
            } else {
                "judge"
            }
        };
        assert_eq!(*cover, expected, "{name}");
        seen.push(cover);
    }
    for cover in ["judge", "samples_lost", "not_understood"] {
        assert!(seen.contains(&cover), "no case of {cover}");
    }
}
