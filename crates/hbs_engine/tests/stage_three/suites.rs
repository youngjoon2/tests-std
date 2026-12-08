//! Package SUITE-N1 (ADR 0058; `hbs_engine.md` 「실행 묶음」): a run suite's plan on the
//! simulator's twins with the virtual clock. The suite's setup runs once before the first file
//! and its teardown after the last, also after a failed setup; the stop policy stops the suite
//! after the first test whose verdict it names, the tests after it are unrun `suite_stopped`
//! and the exit code is the verdicts' (1); without a stop word every test runs; what the
//! suite's scope still holds at its end the engine releases (엔진이 해제); the same suite run
//! twice writes the same record. Every record folds. Each test names the slip it catches.

use hbs_bench::fixtures::{dut_ecu_a, sim_ecu_a};
use hbs_bench::suite::{Suite, SuiteEntry};
use hbs_catalog::Registry;
use hbs_catalog::fixtures::std_registry_declared;
use hbs_engine::*;
use hbs_plan::{DutInput, PlanInput, RunnablePlan, SourceFile};
use hbs_record::fixtures::events_pass;
use hbs_record::version5::SuiteHeader;
use hbs_record::{
    ActionOutcome, ControlLoss, Event, EventBody, ExitCode, LineOutcome, NotRunReason,
    RECORD_VERSION, ReleaseScope, RunResult, ScopeKind, exit_code, fold,
};
use hbs_schema::fixtures::{digest, name};
use hbs_schema::{Detail, Digest, Nanos, ScopeSeg, Source, Spanned, StopOn, Verdict, VerdictKind};
use hbs_text::{ByteRange, TextDocument};

use super::fx_eng1::{Drive, Driven, control};
use crate::harness::Twin;
use crate::stage_two::started_for;

/// The scope file: a setup that sets and switches the supply on, a teardown that switches it
/// off.
const SCOPE: &str = "uses supply main\n\nsetup\n  main.set voltage=12V limit=2A\n  main.on\n\nteardown\n  main.off\n";
/// A scope file whose setup fails its line (the supply is off), with the same teardown.
const SCOPE_FAILS: &str =
    "uses supply main\n\nsetup\n  expect main.output == on\n\nteardown\n  main.off\n";
/// A scope file that switches the supply on and never off: no teardown.
const SCOPE_HOLDS: &str = "uses supply main\n\nsetup\n  main.set voltage=12V limit=2A\n  main.on\n";
/// A test file of two tests: the first fails (the supply is on), the second passes.
const FIRST: &str = "uses supply main\n\ntest Fails\n  expect main.output == off\n\ntest Passes\n  expect main.output == on\n";
/// A test file of one passing test.
const SECOND: &str = "uses supply main\n\ntest Also passes\n  expect main.output == on\n";

fn document(text: &str) -> TextDocument {
    TextDocument::parse(text.as_bytes()).unwrap_or_else(|error| panic!("{error:?}"))
}

/// The suite's value as the decoder gives it: its scope when `scope`, its stop words, one entry
/// per test file without a selection.
fn suite(scope: bool, entries: usize, stop_on: Vec<StopOn>) -> Suite {
    let at = |value: &str| Spanned {
        value: value.to_owned(),
        range: ByteRange { start: 0, end: 0 },
    };
    Suite {
        name: name("nightly"),
        scope: scope.then(|| at("common.hbt")),
        stop_on,
        duts: None,
        entries: (0..entries)
            .map(|index| SuiteEntry {
                file: at(&format!("t{index}.hbt")),
                tags: Vec::new(),
                tests: Vec::new(),
            })
            .collect(),
    }
}

/// The runnable plan of the suite `value` whose scope file is `scope` and whose entries are
/// `entries`, on the std declarations and the profile `ecu_a`.
fn suite_plan(value: &Suite, scope: Option<&str>, entries: &[&str]) -> RunnablePlan {
    let registry: Registry = std_registry_declared();
    let dut = dut_ecu_a();
    let texts: Vec<&str> = entries.iter().copied().chain(scope).collect();
    let documents: Vec<TextDocument> = texts.iter().map(|text| document(text)).collect();
    let scripts: Vec<_> = documents.iter().map(hbs_script::parse).collect();
    let digests: Vec<Digest> = (0..texts.len())
        .map(|index| digest(['c', 'd', 'e', 'f'][index]))
        .collect();
    let files: Vec<SourceFile<'_>> = documents
        .iter()
        .zip(&scripts)
        .zip(&digests)
        .map(|((document, script), digest)| SourceFile::new(document, script, digest))
        .collect();
    let input = |file| plan_input(file, &registry, &dut);
    let inputs: Vec<PlanInput<'_>> = files[..entries.len()].iter().map(input).collect();
    let scope_input = scope.map(|_| input(&files[entries.len()]));
    let plan = hbs_plan::build_suite(
        value,
        scope_input
            .as_ref()
            .map(|input| (input, Default::default())),
        &inputs,
        &[],
    );
    match plan.into_runnable() {
        Ok(plan) => plan,
        Err(plan) => panic!(
            "the planner refuses the suite: {:?} {:?}",
            plan.diagnostics(),
            plan.foreign_diagnostics()
        ),
    }
}

/// The drive of the suite on the simulator's twins, and its first input.
fn drive(value: &Suite, scope: Option<&str>, entries: &[&str]) -> (Drive, Input) {
    let registry: Registry = std_registry_declared();
    let dut = dut_ecu_a();
    let plan = suite_plan(value, scope, entries);
    let port = Twin::new(&registry, &dut, Some(&sim_ecu_a()));
    let started = started_for(&port, &plan, &registry, &dut, &mut |_| {});
    let engine = crate::stage_two::new(plan, registry, dut)
        .unwrap_or_else(|error| panic!("engine: {error:?}"));
    (Drive::with(engine, port), started)
}

/// The run of the suite on the simulator's twins.
fn ran(value: &Suite, scope: Option<&str>, entries: &[&str]) -> Driven {
    let (drive, started) = drive(value, scope, entries);
    drive.run(started)
}

/// The fold of the driven lines behind a suite run's header of this record version.
fn folded(value: &Suite, lines: &[EventBody]) -> RunResult {
    let Some(EventBody::Header(mut header)) = events_pass().into_iter().next().map(|e| e.body)
    else {
        panic!("events_pass() has no header");
    };
    header.record = RECORD_VERSION;
    header.suite = Some(SuiteHeader {
        name: value.name.clone(),
        input: digest('9'),
        stop_on: value.stop_on.clone(),
    });
    let bodies = std::iter::once(EventBody::Header(header))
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
    fold(&events)
        .unwrap_or_else(|error| panic!("the suite's record does not fold: {error:?}\n{lines:#?}"))
}

/// What the record says of the scopes, in order: the suite's setup and teardown, each test's
/// `enter` and `leave` with its flow, the stop, the unrun tests.
fn outline(lines: &[EventBody]) -> Vec<String> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Enter(enter)
                if matches!(
                    enter.scope,
                    ScopeKind::SuiteSetup | ScopeKind::SuiteTeardown
                ) =>
            {
                Some(format!("enter {}", enter.scope.as_str()))
            }
            EventBody::Leave(leave)
                if matches!(
                    leave.scope,
                    ScopeKind::SuiteSetup | ScopeKind::SuiteTeardown
                ) =>
            {
                Some(format!(
                    "leave {} {}",
                    leave.scope.as_str(),
                    leave.flow.as_str()
                ))
            }
            EventBody::Enter(enter) if enter.scope == ScopeKind::Test => {
                Some(format!("enter {}", enter.title.clone().unwrap_or_default()))
            }
            EventBody::Leave(leave) if leave.scope == ScopeKind::Test => {
                Some(format!("leave {}", leave.flow.as_str()))
            }
            EventBody::SuiteStop(stop) => Some(format!("suite stop {}", stop.verdict.as_str())),
            EventBody::NotRun(test) => {
                Some(format!("not_run {} {}", test.title, test.reason.as_str()))
            }
            _ => None,
        })
        .collect()
}

/// Acceptance 1 and 3: the suite's setup runs once, before the first file, and its teardown
/// once, after the last test, though a test failed; without a stop word every test runs, and the
/// run exits 1 for the failed test. The suite's lines stand at their own paths (`suite`,
/// `setup`). Catches a setup run per file, a teardown left out after a failure, a stop without a
/// stop word, and a suite line placed in a file scope.
#[test]
fn the_suites_setup_runs_once_and_its_teardown_after_a_failure() {
    let value = suite(true, 2, Vec::new());
    let driven = ran(&value, Some(SCOPE), &[FIRST, SECOND]);
    assert_eq!(
        outline(&driven.lines),
        [
            "enter suite_setup",
            "leave suite_setup ran_to_end",
            "enter Fails",
            "leave stopped_on_fail",
            "enter Passes",
            "leave ran_to_end",
            "enter Also passes",
            "leave ran_to_end",
            "enter suite_teardown",
            "leave suite_teardown ran_to_end",
        ]
    );
    let suite_paths: Vec<&[ScopeSeg]> = driven
        .lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Action(action) if action.step.path.first() == Some(&ScopeSeg::Suite) => {
                Some(action.step.path.as_slice())
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        suite_paths,
        [
            [ScopeSeg::Suite, ScopeSeg::Setup].as_slice(),
            &[ScopeSeg::Suite, ScopeSeg::Setup],
            &[ScopeSeg::Suite, ScopeSeg::Teardown],
        ]
    );
    let result = folded(&value, &driven.lines);
    assert_eq!(result.suite_stop, None);
    assert!(result.not_run.is_empty());
    assert_eq!(result.tests.len(), 3);
    assert_eq!(exit_code(&result), ExitCode::Failed);
    assert_eq!(driven.end, Some(RunEnd::Completed));
}

/// Acceptance 1, the failed setup: every selected test is 오류(묶음 준비 실패), no test file
/// runs a line, and the suite's teardown still runs; the run exits 2. Catches the tests run after
/// a failed suite setup, the suite's teardown left out, and the tests unrun (`not_run`) in place
/// of the setup's failure.
#[test]
fn a_failed_suite_setup_fails_every_test_and_the_teardown_runs() {
    let value = suite(true, 2, vec![StopOn::Error]);
    let driven = ran(&value, Some(SCOPE_FAILS), &[FIRST, SECOND]);
    assert_eq!(
        outline(&driven.lines),
        [
            "enter suite_setup",
            "leave suite_setup stopped_on_error",
            "enter Fails",
            "leave suite_setup_failed",
            "enter Passes",
            "leave suite_setup_failed",
            "enter Also passes",
            "leave suite_setup_failed",
            "enter suite_teardown",
            "leave suite_teardown ran_to_end",
        ]
    );
    let result = folded(&value, &driven.lines);
    assert!(result.suite_setup_failed);
    assert!(
        result
            .tests
            .iter()
            .all(|test| test.verdict == Verdict::Error && test.suite_setup_failed)
    );
    assert_eq!(
        result.suite_stop, None,
        "a failed setup is no stop of the policy"
    );
    assert_eq!(exit_code(&result), ExitCode::Errored);
}

/// Acceptance 2: with `stop_on = ["fail"]` the first failed test stops the suite: its `leave`,
/// then the `suite_stop` line, then each selected test after it unrun `suite_stopped` (the rest
/// of its file and the later file), then the suite's teardown; the run exits 1, not 2. Catches a
/// stop after a later test, a later test run, the unrun tests said with another end, and the
/// suite's teardown left out after the stop.
#[test]
fn a_stop_word_stops_the_suite_after_the_first_failed_test() {
    let value = suite(true, 2, vec![StopOn::Fail]);
    let driven = ran(&value, Some(SCOPE), &[FIRST, SECOND]);
    assert_eq!(
        outline(&driven.lines),
        [
            "enter suite_setup",
            "leave suite_setup ran_to_end",
            "enter Fails",
            "leave stopped_on_fail",
            "suite stop fail",
            "not_run Passes suite_stopped",
            "not_run Also passes suite_stopped",
            "enter suite_teardown",
            "leave suite_teardown ran_to_end",
        ]
    );
    let result = folded(&value, &driven.lines);
    let stop = result.suite_stop.as_ref().expect("the suite's stop");
    assert_eq!(stop.verdict, VerdictKind::Fail);
    assert_eq!(stop.step.path, [ScopeSeg::File, ScopeSeg::Test(1)]);
    assert_eq!(
        result
            .not_run
            .iter()
            .map(|test| test.reason)
            .collect::<Vec<_>>(),
        [NotRunReason::SuiteStopped; 2]
    );
    assert_eq!(exit_code(&result), ExitCode::Failed);
    assert_eq!(driven.end, Some(RunEnd::Completed));

    // A stop word no verdict meets stops nothing.
    let value = suite(true, 2, vec![StopOn::Error, StopOn::Inconclusive]);
    let driven = ran(&value, Some(SCOPE), &[FIRST, SECOND]);
    assert!(
        !outline(&driven.lines)
            .iter()
            .any(|line| line.starts_with("suite stop"))
    );
    assert_eq!(folded(&value, &driven.lines).tests.len(), 3);
}

/// Acceptance 3: what the suite's scope still holds when the suite ends (its setup switched the
/// supply on, nothing switched it off) the engine releases after every file, at the suite
/// setup's step, a release by the engine (엔진이 해제); the fold says it of the suite's scope. A
/// test's own holdings are its. Catches the suite's holding released at a file's end (the tests
/// after it would run without it), or never.
#[test]
fn the_engine_releases_what_the_suites_scope_holds_at_its_end() {
    let value = suite(true, 2, Vec::new());
    let driven = ran(&value, Some(SCOPE_HOLDS), &[FIRST, SECOND]);
    let releases: Vec<(usize, Vec<ScopeSeg>)> = driven
        .lines
        .iter()
        .enumerate()
        .filter_map(|(at, line)| match line {
            EventBody::Action(action) if action.engine_release => {
                Some((at, action.step.path.clone()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(releases.len(), 1, "{:#?}", driven.lines);
    let last_test = driven
        .lines
        .iter()
        .rposition(|line| matches!(line, EventBody::Leave(leave) if leave.scope == ScopeKind::Test))
        .expect("a test left");
    assert!(releases[0].0 > last_test, "released after every test");
    assert_eq!(releases[0].1, [ScopeSeg::Suite, ScopeSeg::Setup]);
    let result = folded(&value, &driven.lines);
    let scope = result.suite_scope.as_ref().expect("the suite's scope");
    assert!(scope.engine_released && !scope.cleanup_failed);
    assert!(result.tests.iter().all(|test| !test.engine_released));
    // The tests after the first ran with the supply the suite switched on.
    assert_eq!(
        result
            .tests
            .iter()
            .map(|test| test.verdict)
            .collect::<Vec<_>>(),
        [Verdict::Fail, Verdict::Pass, Verdict::Pass]
    );
}

/// Acceptance 5: the same suite run twice on the simulator writes the same lines. Catches a
/// time, an order or a stop decision that depends on anything but the plan and the twins.
#[test]
fn the_same_suite_run_twice_writes_the_same_record() {
    let value = suite(true, 2, vec![StopOn::Fail]);
    let first = ran(&value, Some(SCOPE), &[FIRST, SECOND]);
    let second = ran(&value, Some(SCOPE), &[FIRST, SECOND]);
    assert_eq!(first.lines, second.lines);
    // A suite without a scope file runs its files alone, without suite lines.
    let bare = suite(false, 1, Vec::new());
    let off = "uses supply main\n\ntest Off\n  expect main.output == off\n";
    let driven = ran(&bare, None, &[off]);
    assert_eq!(outline(&driven.lines), ["enter Off", "leave ran_to_end"]);
    assert_eq!(exit_code(&folded(&bare, &driven.lines)), ExitCode::Clean);
}

/// The plan input of one file alone, on these declarations.
fn plan_input<'a>(
    file: &'a SourceFile<'a>,
    registry: &'a Registry,
    dut: &'a hbs_bench::DutProfile,
) -> PlanInput<'a> {
    PlanInput {
        files: std::slice::from_ref(file),
        pack_groups: &[],
        registry,
        dut: Some(DutInput {
            profile: dut,
            procedures: None,
        }),
        listed: &[],
    }
}

// ----- the ends of a suite's walk (fix round 1: F1 to F6 of the review, judgment J143) -----

/// A scope file whose teardown does not switch the supply off: the engine releases `main.on`
/// inside the teardown's scope, at the teardown's step.
const SCOPE_KEEPS: &str = "uses supply main\n\nsetup\n  main.set voltage=12V limit=2A\n  main.on\n\nteardown\n  main.set voltage=5V limit=1A\n";
/// A scope file that starts a capture and has no teardown: the engine stops the handle after
/// every file, at the setup's keyword line (line 4).
const SCOPE_CAPTURES: &str = "uses supply main\nuses can bus\n\nsetup\n  start bus.log as trace\n";
/// A test file whose file setup fails its check (the suite's setup switched the supply on).
const FILE_FAILS: &str = "uses supply main\n\nsetup\n  expect main.output == off\n\ntest One\n  expect main.output == on\n\ntest Two\n  expect main.output == on\n";
/// A test file whose file setup holds `main.on` and has no teardown: the engine releases it
/// after the file's test, outside every scope, at the file setup's step.
const FILE_HOLDS: &str = "uses supply main\n\nsetup\n  main.set voltage=12V limit=2A\n  main.on\n\ntest On\n  expect main.output == on\n";
/// A test file whose first test fails and has a teardown.
const CLEANS: &str = "uses supply main\n\ntest Fails\n  expect main.output == off\n  teardown\n    main.set voltage=12V limit=2A\n\ntest Passes\n  expect main.output == on\n";

fn control_lost(now: Nanos) -> Input {
    Input::Safety(Box::new(SafetyInput::ControlLost {
        now,
        reason: ControlLoss::Eof,
    }))
}

fn make_safe(now: Nanos) -> Input {
    control(SessionControl::Safety, now)
}

fn port_lost(now: Nanos) -> Input {
    Input::PortLost {
        detail: Detail {
            kind: "stdout_closed".to_owned(),
            text: None,
        },
        now,
        outstanding: Outstanding::Written(UnknownCause::ReplyLost),
    }
}

/// Whether a call is the first segment's: `suite` for the suite's scope, `file` for a file's.
fn call_in(parts: &CallParts, first: ScopeSeg, part: ScopeSeg) -> bool {
    parts
        .step
        .as_ref()
        .is_some_and(|step| step.path.first() == Some(&first) && step.path.contains(&part))
}

/// The run of the suite in which `inject` puts its inputs in once, just before the answer to
/// the first call `at` accepts.
fn ended(
    value: &Suite,
    scope: &str,
    entries: &[&str],
    at: impl Fn(&CallParts) -> bool + 'static,
    inject: impl Fn(Nanos) -> Vec<Input> + 'static,
) -> Driven {
    let (mut drive, started) = drive(value, Some(scope), entries);
    let mut done = false;
    drive.before = Box::new(move |effect, now, _| match effect {
        Effect::Call { call, .. } if !done && at(call.parts()) => {
            done = true;
            inject(now)
        }
        _ => Vec::new(),
    });
    drive.run(started)
}

/// A call of `member` at a step whose path begins with `first` and holds `part`.
fn member_at(member: &str, first: ScopeSeg, part: ScopeSeg) -> impl Fn(&CallParts) -> bool {
    let member = name(member);
    move |parts| parts.member == member && call_in(parts, first, part)
}

/// The first read of a test's body: the check of `main.output` in the first test.
fn first_read() -> impl Fn(&CallParts) -> bool {
    let member = name("output");
    move |parts| parts.member == member && call_in(parts, ScopeSeg::File, ScopeSeg::File)
}

fn stops(n: usize) -> impl Fn(Nanos) -> Vec<Input> {
    move |now| (0..n).map(|_| control(SessionControl::Stop, now)).collect()
}

/// F1: the suite's setup fails, the debugger holds the failure (the setup's scope is not left
/// yet), and a person's stop comes. Every selected test is still 오류(묶음 준비 실패), not a
/// test lost from the record, and the suite's teardown runs after the stop. Catches the walk
/// that took the stop's turn before the failed setup's tests (the review's F1: no test was
/// written).
#[test]
fn a_stop_over_a_failed_suite_setup_keeps_every_test_the_failures() {
    let value = suite(true, 2, Vec::new());
    let (mut drive, started) = drive(&value, Some(SCOPE_FAILS), &[FIRST, SECOND]);
    drive.debug(Vec::new(), true);
    let mut stopped = false;
    drive.idle = Box::new(move |now, _| {
        if stopped {
            return Vec::new();
        }
        stopped = true;
        vec![control(SessionControl::Stop, now)]
    });
    let driven = drive.run(started);
    assert!(
        driven
            .lines
            .iter()
            .any(|line| matches!(line, EventBody::Stop(_))),
        "{:#?}",
        driven.lines
    );
    assert_eq!(
        outline(&driven.lines),
        [
            "enter suite_setup",
            "leave suite_setup stopped_on_error",
            "enter Fails",
            "leave suite_setup_failed",
            "enter Passes",
            "leave suite_setup_failed",
            "enter Also passes",
            "leave suite_setup_failed",
            "enter suite_teardown",
            "leave suite_teardown ran_to_end",
        ]
    );
    let result = folded(&value, &driven.lines);
    assert!(result.suite_setup_failed);
    assert_eq!(result.tests.len(), 3);
    assert!(result.tests.iter().all(|test| test.suite_setup_failed));
    assert!(result.not_run.is_empty());
}

/// F2 (judgment J143): the policy reads every test whose verdict is decided, a test its failed
/// file setup made 오류(파일 준비 실패) too: with `stop_on = ["error"]` the suite stops right
/// after the first such test, and the rest of that file and the later file are unrun
/// `suite_stopped` (no test is entered after the stop). Without the word `error` the file's tests
/// are its failure's and the later file runs. Catches a policy read for the tests that ran only
/// (the review's F2), and the failed file's later tests written after the stop.
#[test]
fn a_stop_word_reads_a_test_its_failed_file_setup_made_an_error() {
    let value = suite(true, 2, vec![StopOn::Error]);
    let driven = ran(&value, Some(SCOPE), &[FILE_FAILS, SECOND]);
    assert_eq!(
        outline(&driven.lines),
        [
            "enter suite_setup",
            "leave suite_setup ran_to_end",
            "enter One",
            "leave file_setup_failed",
            "suite stop error",
            "not_run Two suite_stopped",
            "not_run Also passes suite_stopped",
            "enter suite_teardown",
            "leave suite_teardown ran_to_end",
        ]
    );
    let result = folded(&value, &driven.lines);
    assert_eq!(
        result.suite_stop.as_ref().map(|stop| stop.verdict),
        Some(VerdictKind::Error)
    );
    assert_eq!(result.tests.len(), 1);
    assert!(result.tests[0].file_setup_failed);

    let value = suite(true, 2, vec![StopOn::Fail]);
    let driven = ran(&value, Some(SCOPE), &[FILE_FAILS, SECOND]);
    assert_eq!(
        outline(&driven.lines),
        [
            "enter suite_setup",
            "leave suite_setup ran_to_end",
            "enter One",
            "leave file_setup_failed",
            "enter Two",
            "leave file_setup_failed",
            "enter Also passes",
            "leave ran_to_end",
            "enter suite_teardown",
            "leave suite_teardown ran_to_end",
        ]
    );
    assert_eq!(folded(&value, &driven.lines).suite_stop, None);
}

/// F4: a person's first stop in a test: the selected tests after it are unrun `stopped`, and the
/// suite's teardown still runs after the stop (its `main.off` at the teardown's path), as a
/// file's does. Catches the stop's turn that ended the walk without the suite's end (the suite's
/// supply left on until the end safing).
#[test]
fn a_persons_stop_in_a_test_still_runs_the_suites_teardown() {
    let value = suite(true, 2, Vec::new());
    let driven = ended(&value, SCOPE, &[FIRST, SECOND], first_read(), stops(1));
    let shape = outline(&driven.lines);
    assert_eq!(
        shape[shape.len() - 4..],
        [
            "not_run Passes stopped",
            "not_run Also passes stopped",
            "enter suite_teardown",
            "leave suite_teardown ran_to_end",
        ],
        "{shape:#?}"
    );
    assert!(driven.calls.iter().any(
        |call| call.member == name("off") && call_in(call, ScopeSeg::Suite, ScopeSeg::Teardown)
    ));
    let result = folded(&value, &driven.lines);
    assert_eq!(exit_code(&result), ExitCode::Errored);
}

/// F4: a person's first stop in the suite's setup cuts it without a failure: every selected test
/// is unrun `stopped` (none is 오류), and the teardown runs. A second stop there skips the
/// teardown and leaves the setup's scope with its end: the record folds. Catches the stop's
/// tests counted from another file than the first, and an end that left the suite's setup
/// open.
#[test]
fn a_stop_in_the_suites_setup_leaves_every_test_unrun() {
    let value = suite(true, 2, Vec::new());
    let on = || member_at("on", ScopeSeg::Suite, ScopeSeg::Setup);
    let unrun = [
        "not_run Fails stopped",
        "not_run Passes stopped",
        "not_run Also passes stopped",
    ];
    let first = ended(&value, SCOPE, &[FIRST, SECOND], on(), stops(1));
    let shape = outline(&first.lines);
    assert_eq!(
        shape[..2],
        ["enter suite_setup", "leave suite_setup stopped_on_error"]
    );
    assert_eq!(shape[2..5], unrun);
    assert_eq!(
        shape[5..],
        ["enter suite_teardown", "leave suite_teardown ran_to_end"]
    );
    let result = folded(&value, &first.lines);
    assert!(!result.suite_setup_failed && result.tests.is_empty());

    let second = ended(&value, SCOPE, &[FIRST, SECOND], on(), stops(2));
    let shape = outline(&second.lines);
    assert_eq!(shape[0], "enter suite_setup");
    assert!(shape[1].starts_with("leave suite_setup "), "{shape:#?}");
    assert_eq!(shape[2..], unrun);
    assert!(!second.calls.iter().any(|call| call.member == name("off")));
    let result = folded(&value, &second.lines);
    assert!(!result.suite_setup_failed);
}

/// F4: a lost control in the suite's setup (no cleanup) cuts it and fails it, as a file's
/// (FX-ENG4): every selected test is 오류(묶음 준비 실패) and none is unrun. The loss names the
/// setup's line it cut (`main.on`, line 5, path `suite`, `setup`). Catches the loss's step left
/// out, and the tests unrun for the loss besides the failure's.
#[test]
fn a_control_loss_in_the_suites_setup_fails_every_test() {
    let value = suite(true, 2, Vec::new());
    let on = member_at("on", ScopeSeg::Suite, ScopeSeg::Setup);
    let driven = ended(&value, SCOPE, &[FIRST, SECOND], on, |now| {
        vec![control_lost(now)]
    });
    let loss = driven.lines.iter().find_map(|line| match line {
        EventBody::ControlLost(loss) => Some(loss.clone()),
        _ => None,
    });
    let step = loss.and_then(|loss| loss.step).expect("the loss's step");
    assert_eq!(
        (step.line, step.path),
        (5, vec![ScopeSeg::Suite, ScopeSeg::Setup])
    );
    let result = folded(&value, &driven.lines);
    assert!(result.suite_setup_failed);
    assert_eq!(result.tests.len(), 3);
    assert!(result.tests.iter().all(|test| test.suite_setup_failed));
    assert!(result.not_run.is_empty(), "{:#?}", result.not_run);
}

/// F4: ends in the suite's teardown, after every test ran. A "make safe" cuts the teardown: its
/// scope is left with the end and no test is unrun (they all ran); a second stop after a first
/// one cuts it the same way. Catches an end that left the suite's teardown open, and the tests
/// that ran written unrun.
#[test]
fn an_end_in_the_suites_teardown_leaves_it_and_unruns_nothing() {
    let value = suite(true, 2, Vec::new());
    let off = || member_at("off", ScopeSeg::Suite, ScopeSeg::Teardown);
    let safe = ended(&value, SCOPE, &[FIRST, SECOND], off(), |now| {
        vec![make_safe(now)]
    });
    let shape = outline(&safe.lines);
    assert_eq!(shape[shape.len() - 2], "enter suite_teardown");
    assert!(
        shape[shape.len() - 1].starts_with("leave suite_teardown "),
        "{shape:#?}"
    );
    let result = folded(&value, &safe.lines);
    assert_eq!(result.tests.len(), 3);
    assert!(result.not_run.is_empty(), "{:#?}", result.not_run);

    // A first stop in the first test, the second at the suite teardown's `main.off`.
    let (mut drive, started) = drive(&value, Some(SCOPE), &[FIRST, SECOND]);
    let read = first_read();
    let off = off();
    let mut given = 0;
    drive.before = Box::new(move |effect, now, _| match effect {
        Effect::Call { call, .. }
            if (given == 0 && read(call.parts())) || (given == 1 && off(call.parts())) =>
        {
            given += 1;
            vec![control(SessionControl::Stop, now)]
        }
        _ => Vec::new(),
    });
    let twice = drive.run(started);
    let shape = outline(&twice.lines);
    assert_eq!(shape[shape.len() - 2], "enter suite_teardown");
    assert!(shape[shape.len() - 1].starts_with("leave suite_teardown "));
    folded(&value, &twice.lines);
}

/// F4: an end while the engine releases what the suite's scope holds inside its teardown (the
/// teardown leaves `main.on`): the teardown's scope is left with the end. Catches the release's
/// scope left open by the end.
#[test]
fn an_end_in_the_suites_release_leaves_its_teardown() {
    let value = suite(true, 1, Vec::new());
    let released = member_at("off", ScopeSeg::Suite, ScopeSeg::Teardown);
    let driven = ended(&value, SCOPE_KEEPS, &[SECOND], released, |now| {
        vec![make_safe(now)]
    });
    let shape = outline(&driven.lines);
    assert_eq!(shape[shape.len() - 2], "enter suite_teardown");
    assert!(
        shape[shape.len() - 1].starts_with("leave suite_teardown "),
        "{shape:#?}"
    );
    folded(&value, &driven.lines);
}

/// F4 (the policy's check of an end that came first): a lost control in the failed test's
/// cleanup lets the cleanup go on and is the run's end; the test that failed then leaves, and
/// the stop words `fail` and `error` do not stop the suite: the tests after it are unrun for the
/// loss, not `suite_stopped`, and no `suite_stop` line stands. Catches the policy applied after
/// an end that came first.
#[test]
fn an_end_that_came_first_wins_over_the_stop_words() {
    let value = suite(true, 2, vec![StopOn::Fail, StopOn::Error]);
    let cleanup = member_at("set", ScopeSeg::File, ScopeSeg::Teardown);
    let driven = ended(&value, SCOPE, &[CLEANS, SECOND], cleanup, |now| {
        vec![control_lost(now)]
    });
    let shape = outline(&driven.lines);
    assert!(
        !shape.iter().any(|line| line.starts_with("suite stop")),
        "{shape:#?}"
    );
    let result = folded(&value, &driven.lines);
    assert_eq!(result.suite_stop, None);
    assert_eq!(
        result
            .not_run
            .iter()
            .map(|test| test.reason)
            .collect::<Vec<_>>(),
        [NotRunReason::ControlLost; 2]
    );
}

/// F4: a lost control in the suite's teardown is a loss in a cleanup: it names the teardown's
/// line it found (`main.off`, line 8, path `suite`, `teardown`), the teardown goes on and ends
/// `ran_to_end`, and the supply is switched off. A lost port there leaves the teardown's scope
/// `stopped_on_error`, as a file's cleanup (the loss is no failure of it). Catches the suite's
/// teardown taken for no cleanup: the loss without its step, the cleanup cut, the flow
/// `port_lost`.
#[test]
fn a_lost_control_or_port_in_the_suites_teardown_is_a_cleanups() {
    let value = suite(true, 2, Vec::new());
    let off = || member_at("off", ScopeSeg::Suite, ScopeSeg::Teardown);
    let lost = ended(&value, SCOPE, &[FIRST, SECOND], off(), |now| {
        vec![control_lost(now)]
    });
    let loss = lost.lines.iter().find_map(|line| match line {
        EventBody::ControlLost(loss) => Some(loss.clone()),
        _ => None,
    });
    let step = loss.and_then(|loss| loss.step).expect("the loss's step");
    assert_eq!(
        (step.line, step.path),
        (8, vec![ScopeSeg::Suite, ScopeSeg::Teardown])
    );
    let shape = outline(&lost.lines);
    assert_eq!(shape[shape.len() - 1], "leave suite_teardown ran_to_end");
    assert!(lost.lines.iter().any(|line| matches!(line,
        EventBody::Action(action) if action.verb == name("off")
            && action.outcome == ActionOutcome::Issued(LineOutcome::Done))));
    let result = folded(&value, &lost.lines);
    assert!(result.suite_scope.is_some_and(|scope| scope.cleanup_failed));

    let port = ended(&value, SCOPE, &[FIRST, SECOND], off(), |now| {
        vec![port_lost(now)]
    });
    let shape = outline(&port.lines);
    assert_eq!(
        shape[shape.len() - 1],
        "leave suite_teardown stopped_on_error",
        "{shape:#?}"
    );
    // The same inside the release of what the teardown left held.
    let released = member_at("off", ScopeSeg::Suite, ScopeSeg::Teardown);
    let port = ended(&value, SCOPE_KEEPS, &[FIRST, SECOND], released, |now| {
        vec![port_lost(now)]
    });
    let shape = outline(&port.lines);
    assert_eq!(
        shape[shape.len() - 1],
        "leave suite_teardown stopped_on_error",
        "{shape:#?}"
    );
}

/// F5: a lost control while the engine releases what the suite's scope holds is a loss in a
/// cleanup, as during a file's releases: it names the release's step (the suite setup's keyword
/// line outside every scope, the teardown's inside it) and the scope `file`, and the release goes
/// on (`main.off` done after the loss). The record folds: the suite's scope was released by the
/// engine and its cleanup failed. Catches the suite's release cut by the loss (the run's end
/// without its cleanup).
#[test]
fn a_control_loss_while_the_suites_scope_is_released_finishes_the_release() {
    let value = suite(true, 1, Vec::new());
    for (scope, part, line) in [
        (SCOPE_HOLDS, ScopeSeg::Setup, 3),
        (SCOPE_KEEPS, ScopeSeg::Teardown, 7),
    ] {
        let released = member_at("off", ScopeSeg::Suite, part);
        let driven = ended(&value, scope, &[SECOND], released, |now| {
            vec![control_lost(now)]
        });
        let at = driven
            .lines
            .iter()
            .position(|line| matches!(line, EventBody::ControlLost(_)))
            .unwrap_or_else(|| panic!("no loss: {:#?}", driven.lines));
        let EventBody::ControlLost(loss) = &driven.lines[at] else {
            panic!("not a loss");
        };
        assert_eq!(loss.engine_release, Some(ReleaseScope::File));
        let step = loss.step.clone().expect("the loss's step");
        assert_eq!((step.line, step.path), (line, vec![ScopeSeg::Suite, part]));
        assert!(
            driven.lines[at..].iter().any(|line| matches!(line,
                EventBody::Action(action) if action.engine_release
                    && action.outcome == ActionOutcome::Issued(LineOutcome::Done))),
            "{:#?}",
            driven.lines
        );
        let result = folded(&value, &driven.lines);
        let scope = result.suite_scope.as_ref().expect("the suite's scope");
        assert!(scope.engine_released && scope.cleanup_failed);
    }
}

/// F3: a handle the suite's setup started and nothing stopped is stopped by the engine after
/// every file, and its `resource` line carries the suite setup's step (its keyword line, path
/// `suite`, `setup`): the fold gives it to the suite's scope, not to the file scope left last
/// (whose own release is the action at its setup's step). Catches the suite's handle released
/// without a step (the fold gave it to the last file).
#[test]
fn the_suites_handle_released_at_its_end_carries_the_suites_step() {
    let value = suite(true, 1, Vec::new());
    let driven = ran(&value, Some(SCOPE_CAPTURES), &[FILE_HOLDS]);
    let released: Vec<_> = driven
        .lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Resource(resource) if resource.engine_release => Some(resource.step.clone()),
            _ => None,
        })
        .collect();
    let [Some(step)] = released.as_slice() else {
        panic!("{:#?}", driven.lines);
    };
    assert_eq!(
        (step.line, step.path.as_slice()),
        (4, [ScopeSeg::Suite, ScopeSeg::Setup].as_slice())
    );
    let result = folded(&value, &driven.lines);
    let scope = result.suite_scope.as_ref().expect("the suite's scope");
    assert!(scope.engine_released);
    let [file] = result.files.as_slice() else {
        panic!("{:#?}", result.files);
    };
    assert!(file.engine_released, "the file's own `main.on` released");
}
