//! The typed events of each scenario against the test file they ran: every step reference
//! names an executable line of the hand-built script of that file, with the path its place
//! gives and a line kind that fits the event. The plan fixtures are checked against the same
//! scripts by the `hbs_plan` tests, so a record and a plan that disagree on a step fail one of
//! the two.

use hbs_record::fixtures::events_truncated;
use hbs_record::{Event, EventBody, Mode, ReadCause};
use hbs_schema::{Source, StepRef};
use hbs_script::fixtures::{document_limit_static, token};

use crate::support::{LineKind, ScriptLine, scenarios, script_lines};

fn line<'l>(id: &str, lines: &'l [ScriptLine], step: &StepRef) -> &'l ScriptLine {
    let found = lines.iter().find(|line| line.line == step.line);
    let Some(found) = found else {
        panic!(
            "{id}: line {} is no executable line of the test file",
            step.line
        );
    };
    assert_eq!(step.path, found.path, "{id}: path of line {}", step.line);
    found
}

fn check(id: &str, lines: &[ScriptLine], event: &Event) {
    let n = event.n;
    match &event.body {
        EventBody::Enter(enter) => {
            let LineKind::Test { title } = &line(id, lines, &enter.step).kind else {
                panic!("{id}: enter {n} is not on a `test` line");
            };
            assert_eq!(
                enter.title.as_ref(),
                Some(title),
                "{id}: title of enter {n}"
            );
        }
        EventBody::Leave(leave) => {
            let LineKind::Test { .. } = &line(id, lines, &leave.step).kind else {
                panic!("{id}: leave {n} is not on a `test` line");
            };
        }
        EventBody::Action(action) => {
            let kind = &line(id, lines, &action.step).kind;
            let fits = matches!(kind, LineKind::Action { role, verb }
                if *role == action.role && *verb == action.verb);
            assert!(fits, "{id}: action {n} is on {kind:?}");
        }
        EventBody::Read(read) => {
            let Some(step) = &read.step else {
                assert_eq!(
                    read.cause,
                    ReadCause::SafeConfirm,
                    "{id}: read {n} without a step"
                );
                return;
            };
            assert_ne!(
                read.cause,
                ReadCause::SafeConfirm,
                "{id}: confirm read {n} with a step"
            );
            let kind = &line(id, lines, step).kind;
            let fits = match read.cause {
                // The precondition of a verb is read for its action line.
                ReadCause::Precondition => {
                    matches!(kind, LineKind::Action { role, .. } if *role == read.role)
                }
                ReadCause::Window | ReadCause::Line => matches!(kind,
                    LineKind::Judging { role, reading, in_window, .. }
                        if *role == read.role && *reading == read.reading
                            && *in_window == (read.cause == ReadCause::Window)),
                // The stage-1 records hold no read of a later cause.
                ReadCause::SafeConfirm
                | ReadCause::Manual
                | ReadCause::Watch
                | ReadCause::Let
                | ReadCause::WaitUntil
                | ReadCause::Identity => false,
            };
            assert!(fits, "{id}: read {n} ({:?}) is on {kind:?}", read.cause);
        }
        EventBody::Verdict(verdict) => {
            let kind = &line(id, lines, &verdict.step).kind;
            let LineKind::Judging {
                always, in_window, ..
            } = kind
            else {
                panic!("{id}: verdict {n} is on {kind:?}");
            };
            assert_eq!(
                *always,
                verdict.mode == Mode::Always,
                "{id}: mode of verdict {n}"
            );
            // A verdict line in a window names its window; outside a window it has none.
            if verdict.window.is_some() {
                assert!(in_window, "{id}: verdict {n} has a window outside one");
            }
            if *in_window && verdict.samples > 0 {
                assert!(
                    verdict.window.is_some(),
                    "{id}: verdict {n} lost its window"
                );
            }
        }
        EventBody::Wait(wait) => {
            let kind = &line(id, lines, &wait.step).kind;
            assert_eq!(*kind, LineKind::Wait, "{id}: wait {n}");
        }
        _ => {}
    }
}

#[test]
fn every_step_of_every_record_names_a_line_of_its_test_file() {
    for scenario in scenarios() {
        let document = (scenario.document)();
        let lines = script_lines(&document, &(scenario.script)());
        for event in (scenario.events)() {
            for step in steps(&event) {
                assert_eq!(
                    step.input,
                    (scenario.test)(),
                    "{}: line {}",
                    scenario.id,
                    event.n
                );
            }
            check(scenario.id, &lines, &event);
        }
    }
}

fn steps(event: &Event) -> Vec<&StepRef> {
    match &event.body {
        EventBody::Enter(enter) => vec![&enter.step],
        EventBody::Leave(leave) => vec![&leave.step],
        EventBody::Action(action) => vec![&action.step],
        EventBody::Read(read) => read.step.iter().collect(),
        EventBody::Wait(wait) => vec![&wait.step],
        EventBody::Verdict(verdict) => vec![&verdict.step],
        _ => Vec::new(),
    }
}

#[test]
fn every_record_is_numbered_from_0_stamped_simulated_and_framed() {
    for scenario in scenarios() {
        let events = (scenario.events)();
        for (place, event) in events.iter().enumerate() {
            assert_eq!(event.n, place as u64, "{}", scenario.id);
            assert_eq!(event.source, Source::Simulated, "{}", scenario.id);
        }
        assert!(
            matches!(events[0].body, EventBody::Header(_)),
            "{}",
            scenario.id
        );
        assert!(
            matches!(events[events.len() - 1].body, EventBody::Tail),
            "{}",
            scenario.id
        );
        let tails = events
            .iter()
            .filter(|event| matches!(event.body, EventBody::Tail))
            .count();
        assert_eq!(tails, 1, "{}", scenario.id);
    }
    let truncated = events_truncated();
    assert!(
        !truncated
            .iter()
            .any(|event| matches!(event.body, EventBody::Tail))
    );
    assert_eq!(truncated.len(), 31);
}

#[test]
fn the_refusal_of_limit_static_points_at_the_written_value() {
    let events = hbs_record::fixtures::events_limit_static();
    let EventBody::Refused(refused) = &events[1].body else {
        panic!("line 1 of limit_static is not the refusal");
    };
    let document = document_limit_static();
    let diagnostic = &refused.diagnostics[0];
    assert_eq!(
        diagnostic.range,
        token("limit_static", &document, 5, "20V", 1)
    );
    assert_eq!(
        document.position(diagnostic.range.start),
        Some(diagnostic.position.clone())
    );
}
