//! FX-ASK1: the person lines `ask` and `operator` in the engine (design 6.6, 7, 8;
//! `hbs_engine.md` 17.8.1), with the clock and the answers the test injects:
//!
//! - an `ask` is judged by its answer: yes passes, no fails, no answer is 판정 불가 with its
//!   reason; an `operator` that is confirmed goes on, one without an answer cuts its test (the
//!   judging lines after it are not evaluated for it), and the teardown and the next test run;
//! - the wait for the answer is as long as the pause limit, which the DUT profile only shortens;
//! - on the simulator virtual time stands while a person answers; on a run whose clock is real
//!   the wait ends `timeout` at its limit, and an answer at the limit or after it is not taken;
//! - a person line of a test's setup without an answer cuts the test, which is 판정 불가 and no
//!   setup failure; a no to an `ask` of a setup fails the setup (judgment C1);
//! - the text a person is shown is the line's value (`$dut.`).
//!
//! Each test names the behaviour it catches.

use std::cell::RefCell;
use std::rc::Rc;

use hbs_engine::*;
use hbs_record::{EventBody, Mode, OperatorAnswer, PersonEvent, RunResult, VerdictEvent};
use hbs_schema::fixtures::{name, seconds};
use hbs_schema::{InconclusiveReason, Nanos, NotEvaluatedReason, Verdict};

use super::fx_end::{bus_drive, frame};
use super::fx_eng1::{Drive, Driven};
use super::fx_eng4::folded;
use crate::stage_two::MS;

/// One second in nanoseconds.
const SECOND: u64 = 1_000_000_000;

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

/// The verdicts of the lines on `line`, in record order.
fn verdicts_on(lines: &[EventBody], line: u32) -> Vec<Verdict> {
    verdicts(lines)
        .into_iter()
        .filter(|verdict| verdict.step.line == line)
        .map(|verdict| verdict.verdict)
        .collect()
}

/// Fix round 1, F1: on a run whose clock is real (a rehearsal session) an answer that comes at
/// the end of the wait or after it is not taken: whatever it says (yes, no, confirmed), the line
/// ends `timeout`, from the asking to the answer's instant. The `ask` is
/// 판정 불가(운영자 응답 시간 넘김); the `operator` cuts its test with `operator_timeout`.
/// Catches an engine that takes a late answer (an `ask` passed or failed by it, an `operator`
/// confirmed by it that goes on), and one that takes the answer at the limit itself.
#[test]
fn an_answer_at_or_after_the_limit_on_a_real_clock_ends_the_line_with_a_timeout() {
    for (text, line, answer) in [
        (ASKED, PersonLine::Ask, OperatorAnswer::Yes),
        (ASKED, PersonLine::Ask, OperatorAnswer::No),
        (TOLD, PersonLine::Operator, OperatorAnswer::Confirmed),
    ] {
        for late in [0, SECOND] {
            let (mut drive, started) = Drive::rehearsal(text);
            drive.person = Box::new(move |request, _| Input::Person {
                now: Nanos(request.until.0 + late),
                answer,
            });
            let driven = drive.run(started);
            let people = person_lines(&driven.lines);
            let [(_, person)] = people.as_slice() else {
                panic!("one person line: {:#?}", driven.lines);
            };
            assert_eq!(person.answer, OperatorAnswer::Timeout, "{answer:?} {late}");
            assert_eq!(
                person.t.end.0 - person.t.start.0,
                PAUSE_LIMIT_MS * 1_000_000 + late
            );
            let result = folded(&driven.lines, true);
            let timed_out = Verdict::Inconclusive(InconclusiveReason::OperatorTimeout);
            match line {
                PersonLine::Ask => {
                    assert_eq!(verdicts_on(&driven.lines, 6), [timed_out]);
                    assert_eq!(verdict_of(&result, "Asked"), timed_out);
                }
                PersonLine::Operator => {
                    assert_eq!(
                        verdicts_on(&driven.lines, 7),
                        [Verdict::NotEvaluated(NotEvaluatedReason::OperatorTimeout)]
                    );
                    assert_eq!(verdict_of(&result, "Told"), timed_out);
                }
            }
        }
    }
}

/// A window on a bus frame (line 8) after powering, then an `ask` (line 9).
const FRAMED: &str = "uses supply main\nuses can bus\n\ntest Framed\n  main.set voltage=12V limit=2A\n  main.on\n    within 1 s\n      expect bus.frame id=0x123\n  ask \"Is the LED green?\"\n";

/// Fix round 1, F1: on a bench-shaped session (a real clock) a stream message that comes while
/// a person is asked moves the engine's clock past the wait's end without ending the wait; the
/// answer that comes then, at that instant, is not taken: the `ask` ends `timeout`. The message
/// is written before the `ask` line, and the window's check before it passed. Catches an engine
/// that takes the answer once a stream message moved its clock past the limit.
#[test]
fn an_answer_after_a_stream_message_moved_the_clock_past_the_limit_is_a_timeout() {
    let (mut drive, started) = bus_drive(FRAMED);
    let mut sent = false;
    let mut given = false;
    drive.before = Box::new(move |effect, now, _| match effect {
        Effect::Call { call, .. } if call.parts().member == name("on") => {
            sent = true;
            Vec::new()
        }
        Effect::WaitUntil { .. } if sent && !given => {
            given = true;
            vec![frame(1, Nanos(now.0 + 100 * MS))]
        }
        Effect::Person(request) => vec![frame(2, Nanos(request.until.0 + SECOND))],
        _ => Vec::new(),
    });
    drive.person = Box::new(|request, _| Input::Person {
        now: Nanos(request.until.0 + SECOND),
        answer: OperatorAnswer::Yes,
    });
    let driven = drive.run(started);
    assert_eq!(
        verdicts_on(&driven.lines, 8),
        [Verdict::Pass],
        "{:#?}",
        driven.lines
    );
    let people = person_lines(&driven.lines);
    let [(true, asked)] = people.as_slice() else {
        panic!("one ask line: {:#?}", driven.lines);
    };
    assert_eq!(asked.answer, OperatorAnswer::Timeout);
    assert_eq!(
        verdicts_on(&driven.lines, 9),
        [Verdict::Inconclusive(InconclusiveReason::OperatorTimeout)]
    );
    let message = driven
        .lines
        .iter()
        .position(|line| matches!(line, EventBody::Stream(stream) if stream.seq == 2));
    let line = driven
        .lines
        .iter()
        .position(|line| matches!(line, EventBody::Ask(_)));
    assert!(
        message.is_some() && message < line,
        "the message moved the clock before the answer: {:#?}",
        driven.lines
    );
}

/// A test whose setup has a person line `line` (line 5) and a check (line 6), then powers and
/// checks in its body (line 9); its cleanup powers off (line 11).
fn prepared(line: &str) -> String {
    format!(
        "uses supply main\n\ntest Prepared\n  setup\n    {line}\n    expect main.output == off\n  main.set voltage=12V limit=2A\n  main.on\n  expect main.output == on\n  teardown\n    main.off\n"
    )
}

/// Judgment C1 and F2 (fix round 1): a person line of a test's setup without an answer (none
/// on the simulator, a timeout on a real clock) cuts the test there as an `operator` does: the
/// setup's check and the body's are not evaluated for its reason, blocked by no line, the body
/// does not power, the cleanup powers off, and the test is 판정 불가 for that reason without a
/// failed setup (준비 실패). An `ask`'s own verdict line is that 판정 불가. Catches a setup's
/// `ask` without an answer that fails the setup or does not cut it, a setup's `operator` folded
/// as a failed setup (its cut lines of the setup included), and a cut with another reason.
#[test]
fn a_person_line_of_a_setup_without_an_answer_cuts_the_test_without_a_failed_setup() {
    for person in [
        "ask \"Is the board seated?\"",
        "operator \"Plug the cable\"",
    ] {
        for rehearsal in [false, true] {
            let (mut drive, started) = if rehearsal {
                Drive::rehearsal(&prepared(person))
            } else {
                Drive::simulated(&prepared(person), |_| {})
            };
            let reason = if rehearsal {
                drive.person = Box::new(|request, _| Input::TimeReached { now: request.until });
                NotEvaluatedReason::OperatorTimeout
            } else {
                NotEvaluatedReason::NoOperator
            };
            let inconclusive = Verdict::Inconclusive(match reason {
                NotEvaluatedReason::OperatorTimeout => InconclusiveReason::OperatorTimeout,
                _ => InconclusiveReason::NoOperator,
            });
            let driven = drive.run(started);
            let asked = person.starts_with("ask");
            let own: Vec<Verdict> = if asked {
                vec![inconclusive]
            } else {
                Vec::new()
            };
            assert_eq!(verdicts_on(&driven.lines, 5), own, "{person}");
            for line in [6, 9] {
                assert_eq!(
                    verdicts_on(&driven.lines, line),
                    [Verdict::NotEvaluated(reason)],
                    "{person} line {line}: {:#?}",
                    driven.lines
                );
            }
            assert!(
                verdicts(&driven.lines)
                    .iter()
                    .all(|verdict| verdict.unrun.is_none()),
                "no line blocked the cut lines: {:#?}",
                driven.lines
            );
            let action_on = |line: u32| {
                driven.lines.iter().any(
                    |body| matches!(body, EventBody::Action(action) if action.step.line == line),
                )
            };
            assert!(!action_on(8), "the body did not power: {:#?}", driven.lines);
            assert!(action_on(11), "the cleanup ran: {:#?}", driven.lines);
            let result = folded(&driven.lines, rehearsal);
            assert_eq!(verdict_of(&result, "Prepared"), inconclusive, "{person}");
            assert!(!result.tests[0].setup_failed, "{person}");
            assert_eq!(driven.end, Some(RunEnd::Completed));
        }
    }
}

/// Judgment C1: an `ask` of a test's setup that a person answers no fails the setup, as before:
/// the test is an error (준비 실패) and its lines after the `ask` are not evaluated for the
/// earlier error; answered yes, the test runs and passes. Catches a no of a setup taken for a
/// cut without a failure, and a cut where the person answered.
#[test]
fn an_answered_ask_of_a_setup_fails_or_passes_the_setup() {
    let text = prepared("ask \"Is the board seated?\"");
    let no = answered(&text, false, OperatorAnswer::No);
    assert_eq!(verdicts_on(&no.lines, 5), [Verdict::Fail]);
    for line in [6, 9] {
        assert_eq!(
            verdicts_on(&no.lines, line),
            [Verdict::NotEvaluated(NotEvaluatedReason::EarlierError)],
            "line {line}: {:#?}",
            no.lines
        );
    }
    let result = folded(&no.lines, false);
    assert_eq!(verdict_of(&result, "Prepared"), Verdict::Error);
    assert!(result.tests[0].setup_failed);
    let yes = answered(&text, false, OperatorAnswer::Yes);
    let result = folded(&yes.lines, false);
    assert_eq!(verdict_of(&result, "Prepared"), Verdict::Pass);
    assert!(!result.tests[0].setup_failed);
}

/// F2 (fix round 1, decision 2): the text a person line shows is its value where it stands: a
/// `$dut.` reference is the profile's value (`ecu_a`'s `var.boot_banner` is `BOOT OK`), in the
/// request the host gets and in the line the record keeps, for an `ask` and an `operator`.
/// Catches a text shown empty, as written (`$dut.var.boot_banner`) or from another place.
#[test]
fn a_person_line_shows_its_text_from_the_profile() {
    let text = "uses supply main\n\ntest Shown\n  ask $dut.var.boot_banner\n  operator $dut.var.boot_banner\n";
    let (mut drive, started) = Drive::simulated(text, |_| {});
    let shown: Rc<RefCell<Vec<String>>> = Rc::default();
    let seen = shown.clone();
    drive.person = Box::new(move |request, now| {
        seen.borrow_mut().push(request.text.clone());
        Input::Person {
            now,
            answer: match request.line {
                PersonLine::Ask => OperatorAnswer::Yes,
                PersonLine::Operator => OperatorAnswer::Confirmed,
            },
        }
    });
    let driven = drive.run(started);
    assert_eq!(*shown.borrow(), ["BOOT OK", "BOOT OK"]);
    let texts: Vec<&str> = person_lines(&driven.lines)
        .into_iter()
        .map(|(_, line)| line.text.as_str())
        .collect();
    assert_eq!(texts, ["BOOT OK", "BOOT OK"]);
    assert_eq!(
        verdict_of(&folded(&driven.lines, false), "Shown"),
        Verdict::Pass
    );
}
