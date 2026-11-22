//! Scopes, flow and releases (description document, sections 16.7, 16.9, 16.10, rows of 3.4.4):
//! `scope_*` (S1 to S5), `watch_*` (T1 to T3) and `release_*` (H2, H3), on the twins of
//! `ecu_a`.

use hbs_engine::{CallReply, ExchangeOutcome, Input};
use hbs_record::{EventBody, ScopeKind};
use hbs_schema::{Nanos, TimeSpan, Verdict};

use super::{Case, assert_lines, between};
use crate::harness::{Hooked, detail, point};

/// T4: catches refreshing cleanup time after each successful command, and applying one
/// shared deadline to distinct test/file scopes. The simulator uses the same absolute cap.
#[test]
fn every_teardown_has_one_absolute_deadline_and_end_safing_still_runs() {
    let text = "uses supply main\n\nteardown\n  wait 11s\n  main.set voltage=14V limit=2A\n\ntest Cleanup\n  expect main.output == off\n  teardown\n    wait 6s\n    main.set voltage=12V limit=2A\n    wait 6s\n    main.set voltage=13V limit=2A\n";
    let run = Case::ecu(&[text]).run();
    let settings: Vec<_> = run
        .calls
        .iter()
        .filter(|call| call.member.as_str() == "set")
        .collect();
    assert_eq!(settings.len(), 1);
    assert_eq!(
        settings[0].args[0].1,
        hbs_schema::Value::Quantity(hbs_schema::fixtures::volts(12, 0))
    );
    let errors: Vec<_> = run
        .lines
        .iter()
        .filter_map(|body| match body {
            EventBody::NodeError(error) => Some(error),
            _ => None,
        })
        .collect();
    assert_eq!(errors.len(), 2);
    assert!(
        errors
            .iter()
            .all(|error| error.phase == hbs_record::NodePhase::Teardown
                && error.cause.kind == "teardown_expired")
    );
    assert!(
        run.lines
            .iter()
            .any(|body| matches!(body, EventBody::Safe(_)))
    );
    assert!(run.lines.iter().any(|body| matches!(body, EventBody::Leave(leave) if leave.scope == ScopeKind::FileTeardown && leave.at == Nanos(20_000_000_000))));
}

/// `scope_*` (S1, S2, design 6.7), `on fail continue`: a fail stops its `step` (the step's
/// other lines are not evaluated, the step leaves `stopped_on_fail`) and the next step runs;
/// the body ran to its end. Catches: a continue that stops the body, a continue that goes on
/// inside the failed step, steps without their `enter` and `leave`.
#[test]
fn on_fail_continue_runs_the_next_step() {
    let text = "\
uses supply main

test Continue
  on fail continue
  step First
    expect main.output == on
    expect main.output == off
  step Second
    expect main.output == off
";
    let lines = Case::ecu(&[text]).lines();
    let part = between(&lines, "enter test", "leave test");
    let expected = [
        "enter test file/test:1 Continue @0",
        "enter step file/test:1/step:1 First @0",
        "read main.output line @0 output=off done",
        "verdict expect file/test:1/step:1 fail off samples=1",
        "verdict expect file/test:1/step:1 not_evaluated:earlier_failure samples=0",
        "leave step file/test:1/step:1 stopped_on_fail @0",
        "enter step file/test:1/step:2 Second @0",
        "read main.output line @0 output=off done",
        "verdict expect file/test:1/step:2 pass off samples=1",
        "leave step file/test:1/step:2 ran_to_end @0",
        "leave test file/test:1 ran_to_end @0",
    ];
    assert_lines(&part, &expected);
    // Under `on fail stop` the same fail leaves the second step not evaluated.
    let lines = Case::ecu(&[&text.replace("  on fail continue\n", "")]).lines();
    let part = between(
        &lines,
        "verdict expect file/test:1/step:1 fail",
        "leave test",
    );
    let expected = [
        "verdict expect file/test:1/step:1 fail off samples=1",
        "verdict expect file/test:1/step:1 not_evaluated:earlier_failure samples=0",
        "leave step file/test:1/step:1 stopped_on_fail @0",
        "verdict expect file/test:1/step:2 not_evaluated:earlier_failure samples=0",
        "leave test file/test:1 stopped_on_fail @0",
    ];
    assert_lines(&part, &expected);
}

/// `scope_*` (S3): a file `setup` that fails leaves its scope `stopped_on_error`; every
/// selected test of the file gets `enter` and `leave` `file_setup_failed` with nothing in
/// between; the file `teardown` runs. Catches: tests run after a failed file setup, a file
/// teardown skipped.
#[test]
fn a_failed_file_setup_fails_every_test_and_runs_the_file_teardown() {
    let text = "\
uses supply main

setup
  expect main.output == on

teardown
  main.off

test One
  expect main.output == off

test Two
  expect main.output == off
";
    let lines = Case::ecu(&[text]).lines();
    let part = between(&lines, "enter file_setup", "leave file_teardown");
    let expected = [
        "enter file_setup file/setup - @0",
        "read main.output line @0 output=off done",
        "verdict expect file/setup fail off samples=1",
        "leave file_setup file/setup stopped_on_error @0",
        "enter test file/test:1 One @0",
        "leave test file/test:1 file_setup_failed @0",
        "enter test file/test:2 Two @0",
        "leave test file/test:2 file_setup_failed @0",
        "enter file_teardown file/teardown - @0",
        "action main.off file/teardown done @0",
        "leave file_teardown file/teardown ran_to_end @0",
    ];
    assert_lines(&part, &expected);
}

/// `scope_*` (S3, `hbs_record.md` 16.5 reading 2 and 14 row 42): a file `setup` and a file
/// `teardown` that each begin with a `call` leave and enter at the part's own path (`file/setup`,
/// `file/teardown`) with the line of that call, and the call's `enter` stands one segment inside
/// it, so the record folds. The `boot.hbt` of design 14 is such a file (its setup begins with
/// `call power_up`); package S2-RF-N row r2 found it by running that example. Catches: the file
/// scope given the first node's step as it stands (`file/setup/call:4`), whose record the fold
/// refuses at the call's `enter`; a fix of the setup that leaves the teardown as it was.
#[test]
fn a_file_part_that_begins_with_a_call_stands_at_the_path_of_the_part() {
    let text = "\
uses supply main

setup
  call power psu=main

teardown
  call down psu=main

group power
  param psu supply
  psu.set voltage=12V limit=2A
  psu.on

group down
  param psu supply
  psu.off

test One
  expect main.output == on
";
    let run = Case::ecu(&[text]).run();
    let scopes: Vec<String> = run
        .lines
        .iter()
        .filter(|line| matches!(line, EventBody::Enter(_) | EventBody::Leave(_)))
        .map(super::describe)
        .collect();
    assert_lines(
        &scopes,
        &[
            "enter file_setup file/setup - @0",
            "enter call file/setup/call:4 power @0",
            "leave call file/setup/call:4 ran_to_end @0",
            "leave file_setup file/setup ran_to_end @0",
            "enter test file/test:1 One @0",
            "leave test file/test:1 ran_to_end @0",
            "enter file_teardown file/teardown - @0",
            "enter call file/teardown/call:7 down @0",
            "leave call file/teardown/call:7 ran_to_end @0",
            "leave file_teardown file/teardown ran_to_end @0",
        ],
    );
    let file_lines: Vec<u32> = run
        .lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Enter(enter)
                if matches!(enter.scope, ScopeKind::FileSetup | ScopeKind::FileTeardown) =>
            {
                Some(enter.step.line)
            }
            EventBody::Leave(leave)
                if matches!(leave.scope, ScopeKind::FileSetup | ScopeKind::FileTeardown) =>
            {
                Some(leave.step.line)
            }
            _ => None,
        })
        .collect();
    assert_eq!(file_lines, [4, 4, 7, 7]);
    let folded = crate::lines::folded(&run.lines);
    assert_eq!(folded.tests.len(), 1);
    assert_eq!(folded.tests[0].verdict, Verdict::Pass, "{folded:?}");
    assert_eq!(folded.files.len(), 1);
    let file = &folded.files[0];
    assert!(
        !file.setup_failed && !file.cleanup_failed && !file.engine_released,
        "{folded:?}"
    );
}

/// `scope_*` (S4): a test that `needs` a feature the run's profile lacks is skipped with its
/// reason and runs nothing; when every selected test of a file is skipped, the file `setup` and
/// `teardown` do not run either. Catches: a skipped test that runs its lines, a file scope
/// that runs for skipped tests only.
#[test]
fn a_skipped_test_runs_nothing() {
    let text = "\
uses supply main

setup
  main.set voltage=12V limit=2A

teardown
  main.off

test Needs a fan
  needs fan
  expect main.output == off
";
    let lines = Case::ecu(&[text]).lines();
    let tests: Vec<&String> = lines
        .iter()
        .filter(|line| {
            !line.starts_with("safe")
                && !line.starts_with("end ")
                && !line.starts_with("read main.output safe_confirm")
        })
        .collect();
    assert_eq!(
        tests,
        [
            "enter test file/test:1 Needs a fan @0",
            "leave test file/test:1 skipped:feature_missing @0",
        ],
        "{lines:#?}"
    );
}

/// `scope_*` (S1): nested loops write one `iteration` scope per round with its index, its
/// count and its variables, and the engine puts `iter:<i>` after each loop line's path, outer
/// round first. Catches: rounds without scopes, a round's path without its `iter:`, the loop
/// variable not filled per round.
#[test]
fn nested_loops_write_their_rounds() {
    let text = "\
uses supply main

test Loops
  for each v in 11 V, 12 V
    repeat 2
      main.set voltage=$v limit=2A
";
    let lines = Case::ecu(&[text]).lines();
    let part = between(&lines, "enter iteration", "leave test");
    let expected = [
        "enter iteration file/test:1/iter:1 - @0 1/2 v=11 V",
        "enter iteration file/test:1/iter:1/iter:1 - @0 1/2 ",
        "action main.set(voltage=11 V,limit=2 A) file/test:1/iter:1/iter:1 done @0",
        "leave iteration file/test:1/iter:1/iter:1 ran_to_end @0",
        "enter iteration file/test:1/iter:1/iter:2 - @0 2/2 ",
        "action main.set(voltage=11 V,limit=2 A) file/test:1/iter:1/iter:2 done @0",
        "leave iteration file/test:1/iter:1/iter:2 ran_to_end @0",
        "leave iteration file/test:1/iter:1 ran_to_end @0",
        "enter iteration file/test:1/iter:2 - @0 2/2 v=12 V",
        "enter iteration file/test:1/iter:2/iter:1 - @0 1/2 ",
        "action main.set(voltage=12 V,limit=2 A) file/test:1/iter:2/iter:1 done @0",
        "leave iteration file/test:1/iter:2/iter:1 ran_to_end @0",
        "enter iteration file/test:1/iter:2/iter:2 - @0 2/2 ",
        "action main.set(voltage=12 V,limit=2 A) file/test:1/iter:2/iter:2 done @0",
        "leave iteration file/test:1/iter:2/iter:2 ran_to_end @0",
        "leave iteration file/test:1/iter:2 ran_to_end @0",
        "leave test file/test:1 ran_to_end @0",
    ];
    assert_lines(&part, &expected);
}

const WATCHED: &str = "\
uses supply main

test Watched
  watch always main.output == on
  setup
    main.set voltage=12V limit=2A
    main.on
BODY  teardown
    main.off
";

/// `watch_*` (T1, T3), a clean end: a level watch samples at arming and every poll period, a
/// wait is cut at the watch's instants and still records its own span, and at disarming (before
/// the teardown) one closing sample ends the watch's window: a pass with two samples or more.
/// Catches: a watch that samples once, a wait that is not cut (the watch would be judged on one
/// sample), a watch judged after the teardown.
#[test]
fn a_watch_that_holds_passes_when_it_is_disarmed() {
    let text = WATCHED.replace("BODY", "  wait 250 ms\n");
    let lines = Case::ecu(&[&text]).lines();
    let part = between(&lines, "action main.on", "leave test");
    let expected = [
        "action main.on file/test:1/setup done @0",
        "read main.output watch @0 output=on done",
        "read main.output watch @100 output=on done",
        "read main.output watch @200 output=on done",
        "wait file/test:1 [0,250] late=0",
        "read main.output watch @250 output=on done",
        "verdict watch_always file/test:1 pass [0,250] on samples=4",
        "action main.off file/test:1/teardown done @250",
        "leave test file/test:1 ran_to_end @250",
    ];
    assert_lines(&part, &expected);
}

/// `watch_*` (T2), a violation in a wait: the watch fails at the sample that broke it, the
/// wait writes no line (it did not reach its end), the body stops with its lines not evaluated
/// (the earlier failure), the teardown runs, the test leaves `stopped_on_watch` — under
/// `on fail continue` too. Catches: a violation that waits for the wait, a body that goes on,
/// a skipped teardown, `continue` honoured for a watch.
#[test]
fn a_watch_violated_in_a_wait_stops_the_body() {
    for head in ["", "  on fail continue\n"] {
        let text = WATCHED
            .replace(
                "BODY",
                "  main.off\n  wait 1 s\n  expect main.output == off\n",
            )
            .replace("  watch always", &format!("{head}  watch always"));
        let lines = Case::ecu(&[&text]).lines();
        let part = between(&lines, "read main.output watch @0", "leave test");
        let expected = [
            "read main.output watch @0 output=on done",
            "action main.off file/test:1 done @0",
            "read main.output watch @100 output=off done",
            "verdict watch_always file/test:1 fail [0,100] off samples=2",
            "verdict expect file/test:1 not_evaluated:earlier_failure samples=0",
            "action main.off file/test:1/teardown done @100",
            "leave test file/test:1 stopped_on_watch @100",
        ];
        assert_lines(&part, &expected);
    }
}

/// `watch_*` (T3), incomplete coverage at disarming: a watch sample answered later than the
/// poll period leaves a gap, and the watch is inconclusive (observation gap) when disarmed.
/// Catches: a watch that passes over a gap.
#[test]
fn a_watch_with_a_gap_is_inconclusive_when_disarmed() {
    let text = WATCHED.replace("BODY", "  wait 300 ms\n");
    let late = |call: &hbs_engine::CallParts, now: Nanos| {
        if call.member.as_str() == "output" && now == Nanos(100_000_000) {
            Hooked::Late(250_000_000)
        } else {
            Hooked::Twin
        }
    };
    let lines = Case::ecu(&[&text]).hook(late).lines();
    assert!(
        lines.contains(
            &"verdict watch_always file/test:1 inconclusive:observation_gap [0,300] samples=4"
                .to_owned()
        ),
        "{lines:#?}"
    );
}

/// `release_*` (H1, H2), at the end of a test: a pair verb that is not the role's safe verb
/// (`main.on`) takes a holding; at the end of the test the engine releases it with the safe
/// verb, through the guard, with `release` and the test's step, before the test's `leave`. A
/// holding the teardown ended is not released. Catches: no release, a release after `leave`,
/// a release of a holding the safe verb ended.
#[test]
fn a_holding_left_at_the_end_of_a_test_is_released() {
    let text = "uses supply main\n\ntest Held\n  main.set voltage=12V limit=2A\n  main.on\n";
    let lines = Case::ecu(&[text]).lines();
    let part = between(&lines, "action main.on", "leave test");
    let expected = [
        "action main.on file/test:1 done @0",
        "action main.off file/test:1 done @0 release",
        "leave test file/test:1 ran_to_end @0",
    ];
    assert_lines(&part, &expected);
    let ended = format!("{text}  teardown\n    main.off\n");
    let lines = Case::ecu(&[&ended]).lines();
    assert!(
        lines.iter().all(|line| !line.ends_with("release")),
        "{lines:#?}"
    );
}

/// `release_*`, newest first: two holdings (`main.on`, then `ign.close`) are released in the
/// reverse order they were taken. Catches: releases in the order taken.
#[test]
fn holdings_are_released_newest_first() {
    let text = "uses supply main\nuses relay ign\n\ntest Held\n  main.set voltage=12V limit=2A\n  main.on\n  ign.close\n";
    let lines = Case::ecu(&[text]).lines();
    let part = between(&lines, "action ign.close", "leave test");
    let expected = [
        "action ign.close file/test:1 done @0",
        "action ign.open file/test:1 done @0 release",
        "action main.off file/test:1 done @0 release",
        "leave test file/test:1 ran_to_end @0",
    ];
    assert_lines(&part, &expected);
}

/// `release_*`, at the end of the file: a holding the file `setup` took belongs to the file
/// scope (S5), stays across the tests, and is released inside the file `teardown`, before its
/// `leave`, with the file teardown's step. Without a file teardown it is released where the
/// teardown would stand, with the file setup's step, and the fold takes it as the file scope's
/// (S2-C decisions 41 item 3 (a)). Catches: a file holding released at the end of a test, or
/// never, or out of every scope the fold knows.
#[test]
fn a_holding_of_the_file_setup_is_released_at_the_end_of_the_file() {
    let text = "\
uses supply main
uses relay ign

setup
  main.set voltage=12V limit=2A
  main.on

teardown
  ign.open

test One
  expect main.output == on
";
    let lines = Case::ecu(&[text]).lines();
    let part = between(&lines, "leave test", "leave file_teardown");
    let expected = [
        "leave test file/test:1 ran_to_end @0",
        "enter file_teardown file/teardown - @0",
        "action ign.open file/teardown done @0",
        "action main.off file/teardown done @0 release",
        "leave file_teardown file/teardown ran_to_end @0",
    ];
    assert_lines(&part, &expected);
    let bare = text.replace("teardown\n  ign.open\n\n", "");
    let run = Case::ecu(&[&bare]).run();
    let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
    let part = between(&lines, "leave test", "action main.off");
    let expected = [
        "leave test file/test:1 ran_to_end @0",
        "action main.off file/setup done @0 release",
    ];
    assert_lines(&part, &expected);
    let folded = crate::lines::folded(&run.lines);
    assert_eq!(folded.files.len(), 1);
    assert!(folded.files[0].engine_released, "{folded:?}");
}

/// `release_*`, a release that fails: its action line keeps the failure and `release`, and the
/// test still leaves; the fold makes it a cleanup failure. Catches: a failed release retried,
/// dropped, or stopping the run.
#[test]
fn a_release_that_fails_is_a_cleanup_failure() {
    let text = "uses supply main\n\ntest Held\n  main.set voltage=12V limit=2A\n  main.on\n";
    let failing = |call: &hbs_engine::CallParts, now: Nanos| {
        if call.member.as_str() == "off" {
            Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: CallReply::Failed {
                    detail: detail("failed", None),
                },
                at: TimeSpan {
                    start: now,
                    end: now,
                },
            })
        } else {
            Hooked::Twin
        }
    };
    let run = Case::ecu(&[text]).hook(failing).run();
    let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
    let part = between(&lines, "action main.on", "leave test");
    let expected = [
        "action main.on file/test:1 done @0",
        "action main.off file/test:1 failed @0 release",
        "leave test file/test:1 ran_to_end @0",
    ];
    assert_lines(&part, &expected);
    let folded = crate::lines::folded(&run.lines);
    assert!(folded.tests[0].cleanup_failed && folded.tests[0].engine_released);
}

/// `release_*` (H3): a `start` whose subscription is not `done` records its handle as not
/// started (`resource start failed` with the detail), the run goes on, and the later `stop`
/// and `attach` write `not_started`. A started handle the test does not stop is stopped by the
/// engine at the end of the test (no step, `release`). Catches: a failed start that stops the
/// run, a `stop` of a handle never started written `done`, a handle left running.
#[test]
fn a_handle_not_started_and_a_handle_left_running() {
    let text = "\
uses can bus

test Capture
  start bus.log as trace
  stop trace
  attach trace
";
    let refused = |stream, now| Input::Subscribed {
        stream,
        outcome: ExchangeOutcome::AdapterRejected {
            detail: detail("unsupported", None),
        },
        at: point(now),
    };
    let lines = Case::ecu(&[text]).subscribe(refused).lines();
    let part = between(&lines, "subscribe", "leave test");
    let expected = [
        "subscribe s1 bus.log adapter_rejected",
        "resource start trace failed file/test:1",
        "resource stop trace not_started file/test:1",
        "resource attach trace not_started file/test:1",
        "leave test file/test:1 ran_to_end @0",
    ];
    assert_lines(&part, &expected);
    let running = "uses can bus\n\ntest Capture\n  start bus.log as trace\n";
    let lines = Case::ecu(&[running]).lines();
    let part = between(&lines, "subscribe", "leave test");
    let expected = [
        "subscribe s1 bus.log done",
        "resource start trace done file/test:1",
        "resource stop trace done items=0 release",
        "leave test file/test:1 ran_to_end @0",
    ];
    assert_lines(&part, &expected);
}
