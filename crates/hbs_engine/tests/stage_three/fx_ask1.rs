//! FX-ASK1: the person lines `ask` and `operator` in the engine (design 6.6, 7, 8;
//! `hbs_engine.md` 17.8.1), with the clock and the answers the test injects:
//!
//! - an `ask` is judged by its answer: yes passes, no fails, no answer is 판정 불가 with its
//!   reason; an `operator` that is confirmed goes on, one without an answer cuts its test (the
//!   judging lines after it are not evaluated for it), and the teardown and the next test run;
//! - the wait for the answer is as long as the pause limit, which the DUT profile only shortens;
//! - on the simulator virtual time stands while a person answers; on a run whose clock is real
//!   the wait ends `timeout` at its limit.
//!
//! Each test names the behaviour it catches.

use std::cell::RefCell;
use std::rc::Rc;

use hbs_engine::*;
use hbs_record::{EventBody, Mode, OperatorAnswer, PersonEvent, RunResult, VerdictEvent};
use hbs_schema::fixtures::seconds;
use hbs_schema::{InconclusiveReason, Nanos, NotEvaluatedReason, Verdict};

use super::fx_eng1::{Drive, Driven};
use super::fx_eng4::folded;

/// An `ask` (line 6) between powering and a check (line 7), and a cleanup (line 9).
const ASKED: &str = "uses supply main\n\ntest Asked\n  main.set voltage=12V limit=2A\n  main.on\n  ask \"Is the LED green?\"\n  expect main.output == on\n  teardown\n    main.off\n";

/// An `operator` (line 6) before a check (line 7) and a cleanup (line 9), then a second test
/// (line 11) that checks the same.
const TOLD: &str = "uses supply main\n\ntest Told\n  main.set voltage=12V limit=2A\n  main.on\n  operator \"Press the reset button\"\n  expect main.output == on\n  teardown\n    main.off\n\ntest After\n  main.set voltage=12V limit=2A\n  main.on\n  expect main.output == on\n  teardown\n    main.off\n";

/// A run of `text` whose host answers every person line `answer` at the engine's now.
fn answered(text: &str, rehearsal: bool, answer: OperatorAnswer) -> Driven {
    let (mut drive, started) = if rehearsal {
        Drive::rehearsal(text)
    } else {
        Drive::simulated(text, |_| {})
    };
    drive.person = Box::new(move |_, now| Input::Person { now, answer });
    drive.run(started)
}

fn person_lines(lines: &[EventBody]) -> Vec<(bool, &PersonEvent)> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Ask(line) => Some((true, line)),
            EventBody::Operator(line) => Some((false, line)),
            _ => None,
        })
        .collect()
}

fn verdicts(lines: &[EventBody]) -> Vec<&VerdictEvent> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Verdict(verdict) => Some(verdict),
            _ => None,
        })
        .collect()
}

fn verdict_of(result: &RunResult, title: &str) -> Verdict {
    result
        .tests
        .iter()
        .find(|test| test.title == title)
        .map(|test| test.verdict)
        .unwrap_or_else(|| panic!("no test {title}: {result:#?}"))
}

/// An `ask` on the simulator and in a rehearsal session: yes passes and the check after it
/// runs; no fails and stops the body (`on fail stop`), so the check is `earlier_failure`; no
/// answer is 판정 불가(운영자 없음) and stops nothing. The `ask` line holds the question, the
/// answer and its time; its verdict line of mode `ask` follows it and holds nothing else. Catches
/// an `ask` judged without its answer, an answer the verdict does not follow, a verdict line
/// without its `ask` line, an inconclusive `ask` that stops the body, and a record that does not
/// fold.
#[test]
fn an_ask_is_judged_by_its_answer() {
    for rehearsal in [false, true] {
        for (answer, judged, check) in [
            (OperatorAnswer::Yes, Verdict::Pass, Verdict::Pass),
            (
                OperatorAnswer::No,
                Verdict::Fail,
                Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
            ),
            (
                OperatorAnswer::NoOperator,
                Verdict::Inconclusive(InconclusiveReason::NoOperator),
                Verdict::Pass,
            ),
        ] {
            let driven = answered(ASKED, rehearsal, answer);
            let people = person_lines(&driven.lines);
            let [(true, asked)] = people.as_slice() else {
                panic!("one ask line: {:#?}", driven.lines);
            };
            assert_eq!(asked.text, "Is the LED green?");
            assert_eq!(asked.answer, answer);
            assert_eq!(asked.step.line, 6);
            let at = driven
                .lines
                .iter()
                .position(|line| matches!(line, EventBody::Ask(_)))
                .unwrap();
            let EventBody::Verdict(verdict) = &driven.lines[at + 1] else {
                panic!("the verdict line follows the ask line: {:#?}", driven.lines);
            };
            assert_eq!(
                (
                    verdict.mode,
                    verdict.verdict,
                    verdict.samples,
                    verdict.step.line
                ),
                (Mode::Ask, judged, 0, 6)
            );
            assert!(verdict.evidence.is_none() && verdict.origin.is_none());
            let line_7: Vec<Verdict> = verdicts(&driven.lines)
                .into_iter()
                .filter(|verdict| verdict.step.line == 7)
                .map(|verdict| verdict.verdict)
                .collect();
            assert_eq!(line_7, [check], "{answer:?}");
            // The `ask` is the heaviest line of the test: its verdict is the test's.
            let result = folded(&driven.lines, rehearsal);
            assert_eq!(verdict_of(&result, "Asked"), judged, "{answer:?}");
        }
    }
}

/// An `operator` on the simulator: confirmed, the check after it runs and the test passes;
/// without an answer the test is cut there: the check is `not_evaluated(no_operator)`, the
/// cleanup still powers off, the test is 판정 불가(운영자 없음), and the next test runs and
/// passes. Catches an `operator` that cuts when confirmed, one that does not cut without an
/// answer, a cut with another reason, a cut that skips the teardown or the rest of the run, and
/// a cut test folded as an error.
#[test]
fn an_operator_without_an_answer_cuts_its_test_and_the_teardown_runs() {
    let confirmed = answered(TOLD, false, OperatorAnswer::Confirmed);
    let result = folded(&confirmed.lines, false);
    assert_eq!(verdict_of(&result, "Told"), Verdict::Pass);
    let told = answered(TOLD, false, OperatorAnswer::NoOperator);
    let people = person_lines(&told.lines);
    let [(false, line)] = people.as_slice() else {
        panic!("one operator line: {:#?}", told.lines);
    };
    assert_eq!(
        (line.text.as_str(), line.answer, line.step.line),
        ("Press the reset button", OperatorAnswer::NoOperator, 6)
    );
    let first: Vec<Verdict> = verdicts(&told.lines)
        .into_iter()
        .filter(|verdict| verdict.step.line == 7)
        .map(|verdict| verdict.verdict)
        .collect();
    assert_eq!(
        first,
        [Verdict::NotEvaluated(NotEvaluatedReason::NoOperator)]
    );
    let cleaned = told.lines.iter().any(|line| {
        matches!(line, EventBody::Action(action) if action.step.line == 9 && action.role.as_str() == "main" && action.verb.as_str() == "off")
    });
    assert!(cleaned, "the teardown ran: {:#?}", told.lines);
    let result = folded(&told.lines, false);
    assert_eq!(
        verdict_of(&result, "Told"),
        Verdict::Inconclusive(InconclusiveReason::NoOperator)
    );
    assert!(!result.tests[0].setup_failed);
    assert_eq!(verdict_of(&result, "After"), Verdict::Pass);
    assert_eq!(told.end, Some(RunEnd::Completed));
}

/// On the simulator virtual time stands while a person answers: the request comes with the
/// engine asking for no time (`waiting_until` is none), an answer at a later virtual time is
/// refused and leaves the run as it was, and the `ask` line spans no time. The limit is the
/// pause limit, shortened by the DUT profile. Catches a simulated wait that lets virtual time
/// run, a host time the engine takes, and a limit that ignores the profile or exceeds the
/// constant.
#[test]
fn virtual_time_stands_while_a_person_answers() {
    for (limit, expected_ms) in [(None, PAUSE_LIMIT_MS), (Some(seconds(5, 0)), 5_000)] {
        let (mut drive, started) = Drive::simulated(ASKED, move |dut| dut.pause_limit = limit);
        let requests: Rc<RefCell<Vec<(PersonRequest, Nanos)>>> = Rc::default();
        let seen = requests.clone();
        drive.person = Box::new(move |request, now| {
            seen.borrow_mut().push((request.clone(), now));
            Input::Person {
                now,
                answer: OperatorAnswer::Yes,
            }
        });
        drive.peek = Box::new(|effect, _, engine| {
            if let Effect::Person(request) = effect {
                assert_eq!(engine.waiting_until(), None);
                let later = Nanos(request.until.0);
                let refused = engine.handle(Input::Person {
                    now: later,
                    answer: OperatorAnswer::Yes,
                });
                assert!(refused.is_err(), "{refused:?}");
            }
        });
        let driven = drive.run(started);
        let requests = requests.borrow();
        let [(request, now)] = requests.as_slice() else {
            panic!("one request: {requests:?}");
        };
        assert_eq!(
            (request.line, request.text.as_str()),
            (PersonLine::Ask, "Is the LED green?")
        );
        assert_eq!(request.limit_ms, expected_ms);
        assert_eq!(request.until.0, now.0 + expected_ms * 1_000_000);
        let people = person_lines(&driven.lines);
        let [(true, asked)] = people.as_slice() else {
            panic!("one ask line: {:#?}", driven.lines);
        };
        assert_eq!((asked.t.start, asked.t.end), (*now, *now));
        // The answer was taken once, at the asking: the check after it passed.
        assert_eq!(
            verdict_of(&folded(&driven.lines, false), "Asked"),
            Verdict::Pass
        );
    }
}

/// On a run whose clock is real (a rehearsal session) the wait ends `timeout` at its limit when
/// no answer came: the `ask` is 판정 불가(운영자 응답 시간 넘김) and spans the limit; an
/// `operator` that timed out cuts its test with `operator_timeout`. A host's timeout before the
/// limit is refused. Catches a wait without a limit, a timeout the engine takes early, and a
/// timeout of an `operator` that cuts with another reason.
#[test]
fn the_wait_ends_with_a_timeout_at_its_limit_on_a_real_clock() {
    for (text, line) in [(ASKED, PersonLine::Ask), (TOLD, PersonLine::Operator)] {
        let (mut drive, started) = Drive::rehearsal(text);
        drive.person = Box::new(|request, _| Input::TimeReached { now: request.until });
        drive.peek = Box::new(|effect, _, engine| {
            if let Effect::Person(request) = effect {
                assert_eq!(engine.waiting_until(), Some(request.until));
                let early = engine.handle(Input::Person {
                    now: Nanos(request.until.0 - 1),
                    answer: OperatorAnswer::Timeout,
                });
                assert!(early.is_err(), "{early:?}");
            }
        });
        let driven = drive.run(started);
        let people = person_lines(&driven.lines);
        let [(ask, person)] = people.as_slice() else {
            panic!("one person line: {:#?}", driven.lines);
        };
        assert_eq!(*ask, line == PersonLine::Ask);
        assert_eq!(person.answer, OperatorAnswer::Timeout);
        assert_eq!(
            person.t.end.0 - person.t.start.0,
            PAUSE_LIMIT_MS * 1_000_000
        );
        let result = folded(&driven.lines, true);
        match line {
            PersonLine::Ask => assert_eq!(
                verdict_of(&result, "Asked"),
                Verdict::Inconclusive(InconclusiveReason::OperatorTimeout)
            ),
            PersonLine::Operator => {
                assert_eq!(
                    verdict_of(&result, "Told"),
                    Verdict::Inconclusive(InconclusiveReason::OperatorTimeout)
                );
                let cut = verdicts(&driven.lines).into_iter().any(|verdict| {
                    verdict.step.line == 7
                        && verdict.verdict
                            == Verdict::NotEvaluated(NotEvaluatedReason::OperatorTimeout)
                });
                assert!(cut, "{:#?}", driven.lines);
            }
        }
    }
}

/// An `operator` without an answer in a teardown cuts nothing: the cleanup goes on (it powers
/// off) and is a failed cleanup with the reason `no_operator`, the test keeps its verdict. In a
/// file's setup it fails that setup: its test does not run (파일 준비 실패). Catches an
/// `operator` that cuts a cleanup, one that a teardown forgets, and a file setup it leaves
/// running.
#[test]
fn an_operator_without_an_answer_in_a_teardown_or_a_file_setup() {
    let cleanup = "uses supply main\n\ntest Cleaned\n  main.set voltage=12V limit=2A\n  main.on\n  expect main.output == on\n  teardown\n    operator \"Unplug the cable\"\n    main.off\n";
    let driven = answered(cleanup, false, OperatorAnswer::NoOperator);
    let off = driven.lines.iter().any(|line| {
        matches!(line, EventBody::Action(action) if action.step.line == 9 && action.verb.as_str() == "off")
    });
    assert!(off, "{:#?}", driven.lines);
    let result = folded(&driven.lines, false);
    assert_eq!(verdict_of(&result, "Cleaned"), Verdict::Pass);
    assert!(result.tests[0].cleanup_failed);
    assert!(
        result
            .cleanup_failures
            .iter()
            .any(|failure| failure.kind == "no_operator"),
        "{:#?}",
        result.cleanup_failures
    );
    let file = "uses supply main\n\nsetup\n  operator \"Plug the cable\"\n  main.set voltage=12V limit=2A\n\ntest Prepared\n  main.on\n  expect main.output == on\n  teardown\n    main.off\n";
    let driven = answered(file, false, OperatorAnswer::NoOperator);
    let set = driven
        .lines
        .iter()
        .any(|line| matches!(line, EventBody::Action(action) if action.verb.as_str() == "set"));
    assert!(!set, "the file setup was cut: {:#?}", driven.lines);
    let result = folded(&driven.lines, false);
    assert_eq!(verdict_of(&result, "Prepared"), Verdict::Error);
    assert!(result.tests[0].file_setup_failed);
}

/// A person's stop while an `ask` asks does not wait for the answer: the request is withdrawn,
/// no `ask` line is written, its judging line is `not_evaluated(stopped)` after the stop line,
/// the cleanup runs, and the test is aborted. Catches a stop that waits for a person, an `ask`
/// line without an answer, and a cut `ask` left without its judging line.
#[test]
fn a_stop_while_a_person_is_asked_does_not_wait_for_the_answer() {
    let (mut drive, started) = Drive::simulated(ASKED, |_| {});
    let mut stopped = false;
    drive.before = Box::new(move |effect, now, _| {
        if matches!(effect, Effect::Person(_)) && !stopped {
            stopped = true;
            return vec![super::fx_eng1::control(SessionControl::Stop, now)];
        }
        Vec::new()
    });
    drive.person = Box::new(|_, _| panic!("a stop withdrew the request"));
    let driven = drive.run(started);
    assert!(
        person_lines(&driven.lines).is_empty(),
        "{:#?}",
        driven.lines
    );
    let stop = driven
        .lines
        .iter()
        .position(|line| matches!(line, EventBody::Stop(_)))
        .unwrap_or_else(|| panic!("a stop line: {:#?}", driven.lines));
    let cut = driven.lines.iter().position(|line| {
        matches!(line, EventBody::Verdict(verdict) if verdict.mode == Mode::Ask
            && verdict.verdict == Verdict::NotEvaluated(NotEvaluatedReason::Stopped))
    });
    assert!(cut.is_some_and(|at| at > stop), "{:#?}", driven.lines);
    let cleaned = driven.lines.iter().any(|line| {
        matches!(line, EventBody::Action(action) if action.step.line == 9 && action.verb.as_str() == "off")
    });
    assert!(cleaned, "{:#?}", driven.lines);
    assert_eq!(
        verdict_of(&folded(&driven.lines, false), "Asked"),
        Verdict::Aborted
    );
}

/// An answer that is not one of its line's (an `ask` confirmed, an `operator` answered yes) is
/// refused and leaves the run as it was. Catches a host answer taken for the wrong line.
#[test]
fn an_answer_of_the_other_line_is_refused() {
    for (text, wrong, right) in [
        (ASKED, OperatorAnswer::Confirmed, OperatorAnswer::Yes),
        (TOLD, OperatorAnswer::Yes, OperatorAnswer::Confirmed),
    ] {
        let (mut drive, started) = Drive::simulated(text, |_| {});
        drive.person = Box::new(move |_, now| Input::Person { now, answer: right });
        drive.peek = Box::new(move |effect, _, engine| {
            if let Effect::Person(_) = effect {
                let now = Nanos(0);
                let refused = engine.handle(Input::Person { now, answer: wrong });
                assert!(refused.is_err(), "{refused:?}");
            }
        });
        let driven = drive.run(started);
        assert_eq!(person_lines(&driven.lines)[0].1.answer, right);
    }
}
