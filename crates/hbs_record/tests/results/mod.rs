//! The result fixtures against the typed events, on what a result copies from its record: one
//! test per `enter` with its step and title, the verdict lines of each test in record order,
//! the end states, the faults, the refusal and the tail. What the fold derives (a test's
//! verdict, `checks`, the setup and cleanup flags) is the fold's to show; the `fold` module
//! checks it with `fold(events_<id>()) == result_<id>()`.

use hbs_record::fixtures::{events_truncated, result_truncated};
use hbs_record::{EndStateResult, Event, EventBody, FaultKind, LineResult, RunResult};
use hbs_schema::Source;

use crate::support::scenarios;

/// The parts of a result that are copied from the record.
#[derive(Debug, PartialEq)]
struct Copied {
    complete: bool,
    refused: bool,
    faults: Vec<FaultKind>,
    source: Source,
    tests: Vec<(hbs_schema::StepRef, Option<String>, Vec<LineResult>)>,
    end_states: Vec<EndStateResult>,
}

fn from_result(result: &RunResult) -> Copied {
    Copied {
        complete: result.complete,
        refused: result.refused,
        faults: result.faults.clone(),
        source: result.source,
        tests: result
            .tests
            .iter()
            .map(|test| {
                (
                    test.step.clone(),
                    Some(test.title.clone()),
                    test.lines.clone(),
                )
            })
            .collect(),
        end_states: result.end_states.clone(),
    }
}

fn from_events(events: &[Event]) -> Copied {
    let mut copied = Copied {
        complete: matches!(
            events.last().map(|event| &event.body),
            Some(EventBody::Tail)
        ),
        refused: false,
        faults: Vec::new(),
        source: Source::Simulated,
        tests: Vec::new(),
        end_states: Vec::new(),
    };
    for event in events {
        match &event.body {
            EventBody::Header(header) => copied.source = header.target,
            EventBody::Refused(_) => copied.refused = true,
            EventBody::Fault(fault) => copied.faults.push(fault.kind),
            EventBody::Enter(enter) => {
                copied
                    .tests
                    .push((enter.step.clone(), enter.title.clone(), Vec::new()));
            }
            EventBody::Verdict(verdict) => {
                let Some(test) = copied.tests.last_mut() else {
                    panic!("verdict line {} before any test", event.n);
                };
                test.2.push(LineResult {
                    evidence: evidence_of(verdict),
                    notes: Vec::new(),
                    blocked_by: None,
                    step: verdict.step.clone(),
                    verdict: verdict.verdict,
                });
            }
            EventBody::EndState(end) => copied.end_states.push(EndStateResult {
                role: end.role.clone(),
                channel: end.channel.clone(),
                state: end.state,
            }),
            _ => {}
        }
    }
    copied
}

#[test]
fn every_result_copies_its_record() {
    for scenario in scenarios() {
        assert_eq!(
            from_result(&(scenario.result)()),
            from_events(&(scenario.events)()),
            "{}",
            scenario.id
        );
    }
    assert_eq!(
        from_result(&result_truncated()),
        from_events(&events_truncated())
    );
}

#[test]
fn checks_count_the_weighted_verdict_lines_of_the_body() {
    // `checks` is derived, but its rule is short enough to hold the hand-written counts to it:
    // the body's lines (a path without a setup or teardown segment) that carry a weight.
    for scenario in scenarios() {
        for test in (scenario.result)().tests {
            let counted = test
                .lines
                .iter()
                .filter(|line| line.step.path.len() == 2 && line.verdict.weight().is_some())
                .count();
            assert_eq!(
                test.checks as usize, counted,
                "{}: {}",
                scenario.id, test.title
            );
        }
    }
}

/// The evidence the result copies from a failed, inconclusive or erring verdict line (export
/// version 2): its value and origin as written, when it has either.
fn evidence_of(verdict: &hbs_record::VerdictEvent) -> Option<Box<hbs_record::LineEvidence>> {
    let failing = matches!(
        verdict.verdict,
        hbs_schema::Verdict::Fail
            | hbs_schema::Verdict::Inconclusive(_)
            | hbs_schema::Verdict::Error
    );
    (failing && (verdict.value.is_some() || verdict.origin.is_some())).then(|| {
        Box::new(hbs_record::LineEvidence {
            value: verdict.value.clone(),
            origin: verdict.origin,
            answer: None,
        })
    })
}
