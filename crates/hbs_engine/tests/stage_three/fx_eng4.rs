//! FX-ENG4 (FR judgment 96: the requests 1 and 3 of FX-ENG2, the request 2 of FX-STOP): a run
//! that ends before its selected tests all ran leaves each selected test it did not enter as a
//! `not_run` line with the reason of that end, on the simulator and in a rehearsal session; the
//! record folds, exits 2 (4 when an end state is not confirmed on a bench-shaped run), and its
//! JUnit and CSV reports carry the unrun test with that reason. A `let` that copies a name
//! leaves its line. Each test names the old behaviour it catches: before FX-ENG4 only a
//! person's stop wrote these lines, and every other end dropped the later tests from the record
//! (a "make safe" of the simulator even folded to exit 0).

use hbs_engine::*;
use hbs_record::fixtures::events_pass;
use hbs_record::{
    ArmingHeader, ControlLoss, Event, EventBody, ExitCode, ExportError, ExportFormat, ExportSource,
    InputKind, InputRef, LetSource, NotRunReason, RECORD_VERSION, RunResult, exit_code, export,
    fold,
};
use hbs_schema::fixtures::{digest, name};
use hbs_schema::{Detail, Nanos, Origin, ScopeSeg, Source, Value, Verdict};
use hbs_text::TextDocument;

use super::fx_eng1::{Drive, Driven, control};

/// Two tests: the first sets, powers, checks, waits a second and checks again (the ends come
/// during that wait, when no call is outstanding); the second is the one the ends leave unrun.
const TWO: &str = "uses supply main\n\ntest First\n  main.set voltage=12V limit=2A\n  main.on\n  expect main.output == on\n  wait 1 s\n  expect main.output == on\n  teardown\n    main.off\n\ntest Second\n  expect main.output == off\n";

/// The line and title of the test the ends leave unrun.
const SECOND: (u32, &str) = (12, "Second");

/// An input put to the run at its time then.
type Put = Box<dyn Fn(Nanos) -> Input>;

/// Where the run is when an input is put to it.
#[derive(Clone, Copy, Debug)]
pub(super) enum At {
    /// The wait of the first test's body.
    Wait,
    /// The call of the cleanup's `main.off`.
    Cleanup,
}

pub(super) fn session(kind: &str, now: Nanos) -> Input {
    Input::Safety(Box::new(match kind {
        "lost" => SafetyInput::ControlLost {
            now,
            reason: ControlLoss::Eof,
        },
        "suspend" => SafetyInput::Suspend { now },
        other => panic!("no session input {other}"),
    }))
}

/// A run of [`TWO`] on the simulator or in a rehearsal session, with `put` put to it once when
/// it is `at` that place (its time the run's then).
fn ended(rehearsal: bool, at: At, put: impl Fn(Nanos) -> Input + 'static) -> Driven {
    ended_in(TWO, rehearsal, at, put)
}

/// A run of `text` on the simulator or in a rehearsal session, with `put` put to it once when
/// it is `at` that place (its time the run's then).
pub(super) fn ended_in(
    text: &str,
    rehearsal: bool,
    at: At,
    put: impl Fn(Nanos) -> Input + 'static,
) -> Driven {
    let (mut drive, started) = if rehearsal {
        Drive::rehearsal_with(text, |port| port)
    } else {
        Drive::simulated(text, |_| {})
    };
    let mut done = false;
    drive.before = Box::new(move |effect, now, _| {
        let here = match (at, effect) {
            (At::Wait, Effect::WaitUntil { .. }) => true,
            (At::Cleanup, Effect::Call { call, .. }) => {
                call.parts().member == name("off")
                    && call
                        .parts()
                        .step
                        .as_ref()
                        .is_some_and(|step| step.path.contains(&ScopeSeg::Teardown))
            }
            _ => false,
        };
        if here && !done {
            done = true;
            vec![put(now)]
        } else {
            Vec::new()
        }
    });
    drive.run(started)
}

/// The header of the record a host writes for these lines: this version, the test file of
/// [`TWO`] as its input, and the rehearsal mark of a bench-shaped run.
fn header(rehearsal: bool) -> hbs_record::Header {
    header_of(rehearsal, "tests/two.hbt")
}

/// The header of the record a host writes for a run of one test file at `path` (the plan's
/// first file, `stage_two::file(0)`): this version and the rehearsal mark of a bench-shaped run.
pub(super) fn header_of(rehearsal: bool, path: &str) -> hbs_record::Header {
    let Some(EventBody::Header(mut header)) = events_pass().into_iter().next().map(|e| e.body)
    else {
        panic!("events_pass() has no header");
    };
    header.record = RECORD_VERSION;
    header.inputs = vec![InputRef {
        kind: InputKind::Test,
        path: path.to_owned(),
        input: crate::stage_two::file(0),
    }];
    if rehearsal {
        header.arming = Some(Box::new(ArmingHeader {
            rehearsal: true,
            permit: None,
            fingerprint: digest('a'),
            jobs: Vec::new(),
        }));
    }
    header
}

/// The fold of the lines between the header and the tail the host writes.
pub(super) fn folded(lines: &[EventBody], rehearsal: bool) -> RunResult {
    let bodies = std::iter::once(EventBody::Header(header(rehearsal)))
        .chain(lines.iter().cloned())
        .chain(std::iter::once(EventBody::Tail));
    let events: Vec<Event> = bodies
        .zip(0u64..)
        .map(|(body, n)| Event {
            n,
            source: Source::Simulated,
            body,
            redacted: None,
        })
        .collect();
    match fold(&events) {
        Ok(result) => result,
        Err(error) => panic!("the ended record does not fold: {error:?}\n{lines:#?}"),
    }
}

/// The JUnit and CSV reports of the folded record, the test file's copy at hand.
fn reports(result: &RunResult, rehearsal: bool) -> (String, String) {
    reports_of(result, rehearsal, "tests/two.hbt", TWO)
}

/// The JUnit and CSV reports of the folded record of a run of `text` at `path`, the test file's
/// copy at hand.
pub(super) fn reports_of(
    result: &RunResult,
    rehearsal: bool,
    path: &str,
    text: &str,
) -> (String, String) {
    let load = |wanted: &hbs_schema::Digest| {
        if *wanted != crate::stage_two::file(0) {
            return Err(ExportError::InputUnavailable {
                digest: wanted.clone(),
                detail: "not the test file".to_owned(),
            });
        }
        match TextDocument::parse(text.as_bytes()) {
            Ok(document) => Ok(ExportSource {
                digest: wanted.clone(),
                document,
            }),
            Err(error) => panic!("{error:?}"),
        }
    };
    let header = header_of(rehearsal, path);
    let report = |format| match export(&header, result, format, load) {
        Ok(text) => text,
        Err(error) => panic!("{format:?}: {error:?}"),
    };
    (report(ExportFormat::Junit), report(ExportFormat::Csv))
}

/// The `not_run` lines of the run: line, title, reason.
fn unrun(lines: &[EventBody]) -> Vec<(u32, String, NotRunReason)> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::NotRun(test) => {
                assert_eq!(
                    test.step.path,
                    [ScopeSeg::File, ScopeSeg::Test(2)],
                    "{lines:#?}"
                );
                Some((test.step.line, test.title.clone(), test.reason))
            }
            _ => None,
        })
        .collect()
}

/// What every end that left the second test unrun must show: its one `not_run` line with
/// `reason`, after the scopes the end left; the fold holds it in `not_run` and not among the
/// tests; the exit code 2 (design 7: the run was cut), or 4 where an end state of a
/// bench-shaped run is not confirmed (4 first); the JUnit report a skipped test case with the
/// reason as its message, the CSV a `not_evaluated` row with the reason and no check.
fn shows(driven: &Driven, rehearsal: bool, reason: NotRunReason) -> RunResult {
    let lines = &driven.lines;
    assert_eq!(
        unrun(lines),
        [(SECOND.0, SECOND.1.to_owned(), reason)],
        "{lines:#?}"
    );
    let said = lines
        .iter()
        .position(|line| matches!(line, EventBody::NotRun(_)));
    let last_leave = lines
        .iter()
        .rposition(|line| matches!(line, EventBody::Leave(_)));
    assert!(last_leave < said, "{lines:#?}");
    let result = folded(lines, rehearsal);
    assert!(
        result.tests.iter().all(|test| test.title != SECOND.1),
        "{:#?}",
        result.tests
    );
    assert_eq!(result.not_run.len(), 1);
    let unconfirmed = result
        .end_states
        .iter()
        .any(|end| end.state != hbs_record::EndState::Confirmed);
    let code = if rehearsal && unconfirmed {
        ExitCode::Unconfirmed
    } else {
        ExitCode::Errored
    };
    assert_eq!(exit_code(&result), code, "{reason:?}: {result:#?}");
    let (junit, csv) = reports(&result, rehearsal);
    let case = format!(
        "<testcase classname=\"tests/two.hbt\" name=\"{}\" line=\"{}\" checks=\"0\">\n    <skipped type=\"not_evaluated\" message=\"{}\"/>",
        SECOND.1,
        SECOND.0,
        reason.as_str()
    );
    assert!(junit.contains(&case), "{junit}");
    let row = format!(
        ",tests/two.hbt,{},,{},not_evaluated,{},0,",
        SECOND.0,
        SECOND.1,
        reason.as_str()
    );
    assert!(csv.contains(&row), "{csv}");
    // The run's own row is an error that names the end: its line's spelling (`control_lost`,
    // the fault `port_lost`) or, for an end without a line, the reason itself.
    let Some((_, run_row)) = junit.split_once("<testcase classname=\"hbs.run\" name=\"[run]\">")
    else {
        panic!("no [run] test case: {junit}");
    };
    let message = run_row
        .split_once("<error type=\"error\" message=\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(message, _)| message);
    assert!(
        message.is_some_and(|message| message.split("; ").any(|said| said == reason.as_str())),
        "{junit}"
    );
    result
}

/// "Make safe", a lost control side and a host that suspends, during the first test's wait, on
/// the simulator and in a rehearsal session: the second test is unrun for that end, the cut test
/// is left, and the run exits 2. Before FX-ENG4 the record held nothing of the second test, and
/// the simulator's "make safe" and suspend folded to exit 0 (the cut test had no verdict).
#[test]
fn a_make_safe_a_control_loss_and_a_suspend_leave_the_next_test_unrun() {
    for rehearsal in [false, true] {
        let cases: [(&str, Put, NotRunReason); 3] = [
            (
                "make safe",
                Box::new(|now| control(SessionControl::Safety, now)),
                NotRunReason::SafetyRequested,
            ),
            (
                "control loss",
                Box::new(|now| session("lost", now)),
                NotRunReason::ControlLost,
            ),
            (
                "suspend",
                Box::new(|now| session("suspend", now)),
                NotRunReason::Suspended,
            ),
        ];
        for (end, put, reason) in cases {
            let driven = ended(rehearsal, At::Wait, put);
            assert_eq!(
                driven.end,
                Some(RunEnd::Interrupted),
                "{end} rehearsal={rehearsal}"
            );
            // No cleanup after these ends (design 7): the cut test's `main.off` is not sent.
            assert!(
                !driven
                    .calls
                    .iter()
                    .any(|call| call.member == name("off") && call.step.is_some()),
                "{end} rehearsal={rehearsal}"
            );
            let result = shows(&driven, rehearsal, reason);
            if !rehearsal {
                // On the simulator every channel is confirmed: the 2 is the cut alone.
                assert_eq!(exit_code(&result), ExitCode::Errored);
            }
        }
    }
}

/// A control loss while the cleanup runs lets the cleanup go on (FR-FNA-1); the next test is
/// unrun for the loss once the cleanup is over. Before FX-ENG4 the walk skipped it without a
/// line.
#[test]
fn a_control_loss_in_a_cleanup_leaves_the_next_test_unrun_after_it() {
    for rehearsal in [false, true] {
        let driven = ended(rehearsal, At::Cleanup, |now| session("lost", now));
        assert!(
            driven
                .calls
                .iter()
                .any(|call| call.member == name("off") && call.step.is_some()),
            "rehearsal={rehearsal}"
        );
        let result = shows(&driven, rehearsal, NotRunReason::ControlLost);
        assert_eq!(result.tests.len(), 1);
    }
}

/// A port lost on the simulator while the first test's `main.on` is answered: the scopes are
/// left `port_lost`, the second test is unrun for the lost port, every channel ends unknown
/// (exit 2 on the simulator). Before FX-ENG4 the second test was not in the record.
#[test]
fn a_lost_port_of_the_simulator_leaves_the_next_test_unrun() {
    let (mut drive, started) = Drive::simulated(TWO, |_| {});
    let mut done = false;
    drive.before = Box::new(move |effect, now, _| match effect {
        Effect::Call { call, .. } if !done && call.parts().member == name("on") => {
            done = true;
            vec![Input::PortLost {
                detail: Detail {
                    kind: "stdout_closed".to_owned(),
                    text: None,
                },
                now,
                outstanding: Outstanding::Written(UnknownCause::ReplyLost),
            }]
        }
        _ => Vec::new(),
    });
    let driven = drive.run(started);
    assert_eq!(driven.end, Some(RunEnd::PortLost));
    let result = shows(&driven, false, NotRunReason::PortLost);
    assert_eq!(result.tests[0].verdict, Verdict::Error);
    assert_eq!(exit_code(&result), ExitCode::Errored);
}

/// A connection of a rehearsal session lost during the first test's wait: the ladder ends the
/// adapter and its safe-only restart is refused, so the channel ends unknown; the second test
/// is unrun for the lost port, and the bench-shaped run exits 4 (the end state is not
/// confirmed). Before FX-ENG4 the second test was not in the record.
#[test]
fn a_lost_connection_of_a_session_leaves_the_next_test_unrun() {
    let driven = ended(true, At::Wait, |now| {
        Input::Safety(Box::new(SafetyInput::ConnectionFailed {
            now,
            connection: name("c1"),
            failure: ConnectionFailure::Closed,
            outstanding: Outstanding::None,
            detail: Detail {
                kind: "closed".to_owned(),
                text: None,
            },
        }))
    });
    assert_eq!(driven.end, Some(RunEnd::Interrupted));
    let result = shows(&driven, true, NotRunReason::PortLost);
    assert_eq!(exit_code(&result), ExitCode::Unconfirmed);
}

/// The pause limit of a rehearsal session expires while the run is paused in the first test's
/// wait: the safety sequence runs and the second test is unrun for the expired pause. Before
/// FX-ENG4 the second test was not in the record and the run folded to exit 0.
#[test]
fn an_expired_pause_leaves_the_next_test_unrun() {
    let driven = ended(true, At::Wait, |now| control(SessionControl::Pause, now));
    assert_eq!(driven.end, Some(RunEnd::Interrupted));
    shows(&driven, true, NotRunReason::PauseExpired);
}

/// The idle limit of an armed rehearsal session expired before the run started: no test is
/// entered and both are unrun for the expired limit (exit 2). Before FX-ENG4 the record held no
/// test and folded to exit 3 (nothing ran), as if nothing had been selected.
#[test]
fn an_expired_idle_limit_leaves_every_test_unrun() {
    let (drive, started) = Drive::rehearsal_with(TWO, |port| port);
    let Input::Started { opened, .. } = started else {
        panic!("no start");
    };
    let late = Nanos(IDLE_LIMIT_MS * 1_000_000 + 1);
    let driven = drive.run(Input::Started { now: late, opened });
    assert_eq!(driven.end, Some(RunEnd::Interrupted));
    assert_eq!(
        unrun_all(&driven.lines),
        [
            (3, NotRunReason::IdleExpired),
            (SECOND.0, NotRunReason::IdleExpired),
        ],
        "{:#?}",
        driven.lines
    );
    let result = folded(&driven.lines, true);
    assert!(result.tests.is_empty());
    assert_eq!(exit_code(&result), ExitCode::Errored);
}

/// The energize journal cannot be written before the first test's `main.on`: the run ends with
/// its safety sequence on that error, the second test is unrun with the reason `run_error`.
/// Before FX-ENG4 the second test was not in the record.
#[test]
fn an_error_that_ends_the_run_leaves_the_next_test_unrun() {
    let (mut drive, started) = Drive::rehearsal_with(TWO, |port| port);
    // The first write (the intention before `main.on`) fails; the host writes the others.
    let mut writes = 0;
    drive.journal = Box::new(move |_| {
        writes += 1;
        if writes > 1 {
            return Ok(());
        }
        Err(Detail {
            kind: "journal_write_failed".to_owned(),
            text: Some("disk full".to_owned()),
        })
    });
    let driven = drive.run(started);
    assert_eq!(driven.end, Some(RunEnd::Interrupted));
    assert!(!driven.calls.iter().any(|call| call.member == name("on")));
    shows(&driven, true, NotRunReason::RunError);
}

/// A release plan the simulator does not store before the first test's `main.on`: the call is
/// not sent, the run ends with its safety sequence and the second test is unrun for the unstored
/// plan. Before FX-ENG4 the second test was not in the record.
#[test]
fn an_unstored_release_plan_leaves_the_next_test_unrun() {
    let driven = unstored_release_plan(TWO);
    assert_eq!(driven.end, Some(RunEnd::Interrupted));
    assert!(!driven.calls.iter().any(|call| call.member == name("on")));
    let result = shows(&driven, false, NotRunReason::SafePlanUnstored);
    assert_eq!(exit_code(&result), ExitCode::Errored);
}

/// A run of `text` on the simulator whose `main.on` is released by `main.off` and has no safe
/// state (as `releases.rs` has it), so powering stores a new release plan first, and the
/// simulator does not store it.
pub(super) fn unstored_release_plan(text: &str) -> Driven {
    let product = hbs_catalog::fixtures::std_registry_declared();
    let mut types = product.types().to_vec();
    let Some(supply) = types
        .iter_mut()
        .find(|kind| kind.id.name.as_str() == "supply")
    else {
        panic!("no supply");
    };
    supply.safe = hbs_catalog::SafeDecl::None;
    let Some(on) = supply.verbs.iter_mut().find(|verb| verb.name == name("on")) else {
        panic!("no on");
    };
    on.pair = None;
    on.released_by = Some(name("off"));
    on.requires_fresh.clear();
    let registry = match hbs_catalog::Registry::new(types, product.units().clone()) {
        Ok(registry) => registry,
        Err(error) => panic!("registry: {error:?}"),
    };
    let mut stored = 0;
    let (drive, started) = Drive::simulated_in(
        registry,
        text,
        |_| {},
        move |port| {
            port.on_store(move |role, _| {
                stored += 1;
                (stored > 1).then(|| Input::SafePlanResult {
                    role: role.clone(),
                    revision: 2,
                    outcome: ExchangeOutcome::NotSent {
                        detail: Detail {
                            kind: "store_failed".to_owned(),
                            text: None,
                        },
                    },
                })
            })
        },
        &mut |_| {},
    );
    drive.run(started)
}

/// A file setup cut by an end. "Make safe" fails nothing: the file's tests are unrun for it
/// and the file setup did not fail (as a person's stop leaves them, FX-STOP). A lost control
/// side is a failure of the file setup in the record (the fold reads it so): its tests stay
/// `file_setup_failed`, as before. Before FX-ENG4 "make safe" made both tests errors of a failed
/// file setup though nothing failed.
#[test]
fn a_cut_file_setup_keeps_its_failure_and_leaves_its_tests_unrun_otherwise() {
    let text = "uses supply main\n\nsetup\n  main.set voltage=12V limit=2A\n  wait 1 s\n\ntest First\n  expect main.output == off\n\ntest Second\n  expect main.output == off\n";
    for (put, unrun_for) in [
        (
            Box::new(|now| control(SessionControl::Safety, now)) as Put,
            Some(NotRunReason::SafetyRequested),
        ),
        (Box::new(|now| session("lost", now)), None),
    ] {
        let (mut drive, started) = Drive::simulated(text, |_| {});
        let mut done = false;
        drive.before = Box::new(move |effect, now, _| match effect {
            Effect::WaitUntil { .. } if !done => {
                done = true;
                vec![put(now)]
            }
            _ => Vec::new(),
        });
        let driven = drive.run(started);
        let lines = &driven.lines;
        let result = crate::lines::folded(lines);
        match unrun_for {
            Some(reason) => {
                let reasons: Vec<_> = unrun_all(lines).into_iter().map(|(_, r)| r).collect();
                assert_eq!(reasons, [reason, reason], "{lines:#?}");
                assert!(result.tests.is_empty());
                assert!(!result.files[0].setup_failed);
            }
            None => {
                assert!(unrun_all(lines).is_empty(), "{lines:#?}");
                assert_eq!(result.tests.len(), 2);
                assert!(result.tests.iter().all(|test| test.file_setup_failed));
            }
        }
        assert_eq!(exit_code(&result), ExitCode::Errored);
    }
}

/// The `not_run` lines of any test: line and reason.
fn unrun_all(lines: &[EventBody]) -> Vec<(u32, NotRunReason)> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::NotRun(test) => Some((test.step.line, test.reason)),
            _ => None,
        })
        .collect()
}

/// FR-FNA-25: `let w = $v` copies the value of a name, and a `let` of a loop variable copies a
/// value the plan wrote. Each leaves its `let` line with the name it came from (`from`): the
/// value, and the origin the name holds (the read's; none for the loop variable, whose value is
/// no device's). The record folds. Before FX-ENG4 a copy left no line: its value was in no line
/// of the record.
#[test]
fn a_copied_name_leaves_its_let_line() {
    let text = "uses supply main\n\ntest Copy\n  main.set voltage=12V limit=2A\n  let v = main.voltage\n  let w = $v\n  for each level in 9 V, 12 V\n    let l = $level\n";
    let (drive, started) = Drive::simulated(text, |_| {});
    let driven = drive.run(started);
    let lets: Vec<_> = driven
        .lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Let(binding) => Some(binding.clone()),
            _ => None,
        })
        .collect();
    let read = lets
        .iter()
        .find(|binding| binding.name == name("v"))
        .unwrap_or_else(|| panic!("{:#?}", driven.lines));
    let copy = lets
        .iter()
        .find(|binding| binding.name == name("w"))
        .unwrap_or_else(|| panic!("{:#?}", driven.lines));
    assert_eq!(copy.source, LetSource::From(name("v")));
    assert_eq!(copy.value, read.value);
    assert_eq!(copy.origin, read.origin);
    assert!(copy.origin.is_some());
    assert_eq!((copy.evidence, copy.clock), (None, None));
    assert_eq!(copy.step.line, 6);
    let rounds: Vec<_> = lets
        .iter()
        .filter(|binding| binding.name == name("l"))
        .map(|binding| {
            (
                binding.source.clone(),
                binding.value.clone(),
                binding.origin,
            )
        })
        .collect();
    let volts = |v| Value::Quantity(hbs_schema::fixtures::volts(v, 0)).into();
    assert_eq!(
        rounds,
        [
            (LetSource::From(name("level")), volts(9), None::<Origin>),
            (LetSource::From(name("level")), volts(12), None),
        ]
    );
    let result = crate::lines::folded(&driven.lines);
    assert_eq!(result.tests[0].verdict, Verdict::NoVerdict);
}
