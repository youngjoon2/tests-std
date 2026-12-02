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
    Event, EventBody, ExitCode, NotRunReason, RECORD_VERSION, RunResult, ScopeKind, exit_code, fold,
};
use hbs_schema::fixtures::{digest, name};
use hbs_schema::{Digest, ScopeSeg, Source, Spanned, StopOn, Verdict, VerdictKind};
use hbs_text::{ByteRange, TextDocument};

use super::fx_eng1::{Drive, Driven};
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

/// The run of the suite on the simulator's twins.
fn ran(value: &Suite, scope: Option<&str>, entries: &[&str]) -> Driven {
    let registry: Registry = std_registry_declared();
    let dut = dut_ecu_a();
    let plan = suite_plan(value, scope, entries);
    let port = Twin::new(&registry, &dut, Some(&sim_ecu_a()));
    let started = started_for(&port, &plan, &registry, &dut, &mut |_| {});
    let engine = crate::stage_two::new(plan, registry, dut)
        .unwrap_or_else(|error| panic!("engine: {error:?}"));
    Drive::with(engine, port).run(started)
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
