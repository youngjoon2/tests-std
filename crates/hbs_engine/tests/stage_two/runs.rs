//! Windows and polled lines (description document, sections 16.4 to 16.8, rows of 3.4.4):
//! `delayed_window`, `full_window`, `two_windows`, `block_window`, `call_window`, `hold_*`,
//! `let_*` and `wait_until_*`, on the twins of `ecu_a`: `main` is on at 12 V from the start, and
//! once `ign` is closed the board draws 250 mA from 300 ms on (`ecu_a.sim.toml`). Every level
//! of `supply@1` is polled every 100 ms.

use hbs_engine::{CallReply, Input};
use hbs_record::EventBody;
use hbs_schema::fixtures::amps;
use hbs_schema::{InconclusiveReason, Nanos, Origin, TimeInterval, TimeSpan, Value, Verdict};

use super::{Case, MS, assert_lines, between};
use crate::harness::{Hooked, detail};

/// A test of `ecu_a` with `main` on in its setup and both roles safe in its teardown, whose
/// body is `body` (indented by two).
fn powered(title: &str, body: &str) -> String {
    format!(
        "uses supply main\nuses relay ign\n\ntest {title}\n  setup\n    main.set voltage=12V limit=2A\n    main.on\n{body}  teardown\n    ign.open\n    main.off\n"
    )
}

/// The read lines of `main.voltage` (12 V) for a window line at these instants.
fn voltages(cause: &str, instants: &[u64]) -> Vec<String> {
    instants
        .iter()
        .map(|at| format!("read main.voltage {cause} @{at} voltage=12 V done"))
        .collect()
}

fn current(cause: &str, at: u64, amps: &str) -> String {
    format!("read main.current {cause} @{at} current={amps} A done")
}

/// The body between the action that opens the windows and the teardown.
fn body(lines: &[String]) -> Vec<String> {
    between(lines, "action ign.close", "action ign.open")
}

fn expect(lines: &[String], expected: Vec<String>) {
    let expected: Vec<&str> = expected.iter().map(String::as_str).collect();
    assert_lines(lines, &expected);
}

/// `delayed_window`: `within D .. T` judges over `[d + D, d + T]` and samples from `d + D`
/// (L3): nine samples from 200 ms to 1 s, the coverage counted from 200 ms. Catches: a window
/// that starts at `s` (samples at 0 and 100 ms), a delay counted from `s`, a coverage counted
/// from `s` (the first sample would be 200 ms late: a gap).
#[test]
fn delayed_window_samples_from_d_plus_the_delay() {
    let text = powered(
        "Delayed",
        "  ign.close\n    within 200 ms .. 1 s\n      always main.voltage in 11 V .. 13 V\n",
    );
    let lines = Case::ecu(&[&text]).lines();
    let mut expected = vec!["action ign.close file/test:1 done @0".to_owned()];
    expected.extend(voltages(
        "window",
        &[200, 300, 400, 500, 600, 700, 800, 900, 1000],
    ));
    expected.push("verdict always file/test:1 pass [200,1000] 12 V samples=9".to_owned());
    expected.push("action ign.open file/test:1/teardown done @1000".to_owned());
    expect(&body(&lines), expected);
}

/// `full_window`: a `full` window ends at `je` though its line is judged at its first sample
/// (E10): the next line reads at 1 s, not at once. Catches: a `full` window that ends when its
/// lines are judged.
#[test]
fn full_window_ends_at_its_end() {
    let text = powered(
        "Full",
        "  ign.close\n    within 1 s full\n      expect main.voltage in 11 V .. 13 V\n  expect main.voltage > 1 V\n",
    );
    let lines = Case::ecu(&[&text]).lines();
    let mut expected = vec!["action ign.close file/test:1 done @0".to_owned()];
    expected.extend(voltages("window", &[0]));
    expected.push("verdict expect file/test:1 pass [0,1000] 12 V samples=1".to_owned());
    expected.extend(voltages("line", &[1000]));
    expected.push("verdict expect file/test:1 pass 12 V samples=1".to_owned());
    expected.push("action ign.open file/test:1/teardown done @1000".to_owned());
    expect(&body(&lines), expected);
    // Without `full` the same window ends with its line, at once.
    let text = text.replace("within 1 s full", "within 1 s");
    let lines = Case::ecu(&[&text]).lines();
    assert!(
        lines.contains(&"read main.voltage line @0 voltage=12 V done".to_owned()),
        "{lines:#?}"
    );
}

/// `two_windows`: the windows under one line run together (W1), their samples in time order
/// and, at one instant, in line order (W2); the next line runs when both ended. The first
/// window's `always` ends at 500 ms, the second's `expect` passes at 300 ms. Catches: windows
/// run one after the other, a second window dropped, samples of one instant out of line order,
/// the next line before the last window ends.
#[test]
fn two_windows_run_together() {
    let text = powered(
        "Two",
        "  ign.close\n    within 500 ms\n      always main.voltage in 11 V .. 13 V\n    within 200 ms .. 800 ms\n      expect main.current > 0.1 A\n  expect main.voltage > 1 V\n",
    );
    let lines = Case::ecu(&[&text]).lines();
    let mut expected = vec!["action ign.close file/test:1 done @0".to_owned()];
    expected.extend(voltages("window", &[0, 100, 200]));
    expected.push(current("window", 200, "0"));
    expected.extend(voltages("window", &[300]));
    expected.push(current("window", 300, "0.25"));
    expected.push("verdict expect file/test:1 pass [200,800] 0.25 A samples=2".to_owned());
    expected.extend(voltages("window", &[400, 500]));
    expected.push("verdict always file/test:1 pass [0,500] 12 V samples=6".to_owned());
    expected.extend(voltages("line", &[500]));
    expected.push("verdict expect file/test:1 pass 12 V samples=1".to_owned());
    expected.push("action ign.open file/test:1/teardown done @500".to_owned());
    expect(&body(&lines), expected);
}

/// `block_window`: a window at block position counts from the instant the run reached it, `s`
/// = `d` (design 6.5). Catches: a block window that counts from the start of the test or from
/// the line before.
#[test]
fn block_window_counts_from_where_the_run_is() {
    let text = powered(
        "Block",
        "  ign.close\n  wait 300 ms\n  within 200 ms\n    always main.voltage in 11 V .. 13 V\n",
    );
    let lines = Case::ecu(&[&text]).lines();
    let mut expected = vec![
        "action ign.close file/test:1 done @0".to_owned(),
        "wait file/test:1 [0,300] late=0".to_owned(),
    ];
    expected.extend(voltages("window", &[300, 400, 500]));
    expected.push("verdict always file/test:1 pass [300,500] 12 V samples=3".to_owned());
    expected.push("action ign.open file/test:1/teardown done @500".to_owned());
    expect(&body(&lines), expected);
}

/// `call_window`: the window under a `call` counts from the instant the call ended (after the
/// last answer of the group, `s` = `d`), and its lines stand where the `call` line stands, not
/// inside the call scope (`hbs_plan.md` 3.2). Catches: a call window opened before the call or
/// counted from its first line, its lines put inside the call's path.
#[test]
fn call_window_counts_from_the_end_of_the_call() {
    let text = "\
uses supply main
uses relay ign

group cycle
  param psu supply
  psu.off
  wait 100 ms
  psu.on

test Call
  setup
    main.set voltage=12V limit=2A
    main.on
  call cycle psu=main
    within 200 ms
      always main.voltage in 11 V .. 13 V
  teardown
    main.off
";
    let lines = Case::ecu(&[text]).lines();
    let lines = between(&lines, "enter call", "action main.off file/test:1/teardown");
    let mut expected = vec![
        "enter call file/test:1/call:14 cycle @0".to_owned(),
        "action main.off file/test:1/call:14 done @0".to_owned(),
        "wait file/test:1/call:14 [0,100] late=0".to_owned(),
        "read main.setpoint precondition @100 voltage=12 V,limit=2 A done".to_owned(),
        "action main.on file/test:1/call:14 done @100".to_owned(),
        "leave call file/test:1/call:14 ran_to_end @100".to_owned(),
    ];
    expected.extend(voltages("window", &[100, 200, 300]));
    expected.push("verdict always file/test:1 pass [100,300] 12 V samples=3".to_owned());
    expected.push("action main.off file/test:1/teardown done @300".to_owned());
    expect(&lines, expected);
}

const HOLD: &str = "  ign.close\n    within 1 s\n      expect main.current > 0.1 A for 200 ms\n";

/// `hold_*` (L2), the run found: the line passes at the last sample of the first run of holding
/// samples that spans `D`, with `hold`, the run as its evidence. Catches: a hold judged as a
/// plain `expect` (a pass at 300 ms), a run measured by its number of samples.
#[test]
fn a_hold_passes_at_the_end_of_its_run() {
    let text = powered("Hold", HOLD);
    let run = Case::ecu(&[&text]).run();
    let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
    let mut expected = vec!["action ign.close file/test:1 done @0".to_owned()];
    for at in [0, 100, 200] {
        expected.push(current("window", at, "0"));
    }
    for at in [300, 400, 500] {
        expected.push(current("window", at, "0.25"));
    }
    expected.push("verdict expect file/test:1 pass [0,1000] 0.25 A samples=6 hold=200".to_owned());
    expected.push("action ign.open file/test:1/teardown done @500".to_owned());
    expect(&body(&lines), expected);
    let evidence = run.lines.iter().find_map(|line| match line {
        hbs_record::EventBody::Verdict(verdict) if verdict.hold.is_some() => verdict.evidence,
        _ => None,
    });
    assert_eq!(
        evidence,
        Some(TimeInterval {
            earliest: Some(Nanos(300 * MS)),
            latest: Nanos(500 * MS),
        })
    );
}

/// The answer of `main.current` at `at` is 0 A instead of the twin's.
fn zero_at(at: u64) -> impl FnMut(&hbs_engine::CallParts, Nanos) -> Hooked {
    move |call, now| {
        if call.member.as_str() == "current" && now == Nanos(at * MS) {
            Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: CallReply::Done {
                    values: vec![crate::harness::observed(
                        "current",
                        Value::Quantity(amps(0, 0)),
                        Origin::Measured,
                        now,
                    )],
                },
                at: TimeSpan {
                    start: now,
                    end: now,
                },
            })
        } else {
            Hooked::Twin
        }
    }
}

/// `hold_*`, a run cut: a sample that does not hold ends the run, and the run that reaches `je`
/// is shorter than `D`, so the line fails (the hold did not fit). Catches: a run that goes on
/// over a sample that does not hold, a short run at `je` that passes or is inconclusive.
#[test]
fn a_hold_cut_by_a_sample_that_does_not_hold_fails() {
    let text = powered(
        "Cut",
        "  ign.close\n    within 700 ms\n      expect main.current > 0.1 A for 200 ms\n",
    );
    let lines = Case::ecu(&[&text]).hook(zero_at(500)).lines();
    let verdict = lines
        .iter()
        .find(|line| line.starts_with("verdict"))
        .cloned();
    assert_eq!(
        verdict.as_deref(),
        Some("verdict expect file/test:1 fail [0,700] 0.25 A samples=8 hold=200"),
        "{lines:#?}"
    );
}

/// `hold_*`, a gap: the sample of 300 ms is answered at 450 ms, so the next is asked 150 ms
/// after it, later than the poll period: the run breaks there (and its span, 300 to 450 ms, is
/// short of `D`) and so does the coverage, and the line is inconclusive (observation gap), not
/// a fail. Catches: a run that joins samples further apart than the period, a gap counted as
/// covered.
#[test]
fn a_hold_cut_by_a_gap_is_inconclusive() {
    let text = powered(
        "Gap",
        "  ign.close\n    within 600 ms\n      expect main.current > 0.1 A for 200 ms\n",
    );
    let late = |call: &hbs_engine::CallParts, now: Nanos| {
        if call.member.as_str() == "current" && now == Nanos(300 * MS) {
            Hooked::Late(450 * MS)
        } else {
            Hooked::Twin
        }
    };
    let lines = Case::ecu(&[&text]).hook(late).lines();
    let verdict = lines
        .iter()
        .find(|line| line.starts_with("verdict"))
        .cloned();
    assert_eq!(
        verdict.as_deref(),
        Some("verdict expect file/test:1 inconclusive:observation_gap [0,600] samples=7 hold=200"),
        "{lines:#?}"
    );
}

/// `hold_*`, `D` shorter than `p`: the only holding sample is the one at `je`, a run of one
/// sample, so the line is inconclusive (too few samples). Catches: a run of one sample that
/// passes (its span is 0) or fails.
#[test]
fn a_hold_shorter_than_the_period_with_one_sample_is_too_few() {
    let text = powered(
        "Short",
        "  ign.close\n    within 300 ms\n      expect main.current > 0.1 A for 50 ms\n",
    );
    let lines = Case::ecu(&[&text]).lines();
    let verdict = lines
        .iter()
        .find(|line| line.starts_with("verdict"))
        .cloned();
    assert_eq!(
        verdict.as_deref(),
        Some("verdict expect file/test:1 inconclusive:too_few_samples [0,300] samples=4 hold=50"),
        "{lines:#?}"
    );
}

/// `hold_*` with F9 of decision 47 (L2, design 6.5 "그 길이를 덮는 표본이 둘 이상"): the read
/// of 300 ms is answered at 390 ms, so the exchange of that one sample spans `D` (80 ms). One
/// sample is no pass: when the next sample holds and joins it, the line passes there, on a run of
/// two; when no later sample holds, the line is inconclusive (too few samples) at `je`, neither a
/// pass nor a fail. Catches: a run of one sample that passes (at 300 ms, its evidence to 390 ms),
/// a lone run told as a fail at `je`.
#[test]
fn a_hold_of_one_long_sample_is_no_pass() {
    let text = powered(
        "Lone",
        "  ign.close\n    within 600 ms\n      expect main.current > 0.1 A for 80 ms\n",
    );
    let late = |call: &hbs_engine::CallParts, now: Nanos| {
        if call.member.as_str() == "current" && now == Nanos(300 * MS) {
            Hooked::Late(390 * MS)
        } else {
            Hooked::Twin
        }
    };
    let run = Case::ecu(&[&text]).hook(late).run();
    let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
    let verdict = lines
        .iter()
        .find(|line| line.starts_with("verdict"))
        .cloned();
    assert_eq!(
        verdict.as_deref(),
        Some("verdict expect file/test:1 pass [0,600] 0.25 A samples=5 hold=80"),
        "{lines:#?}"
    );
    let evidence = run.lines.iter().find_map(|line| match line {
        hbs_record::EventBody::Verdict(verdict) if verdict.hold.is_some() => verdict.evidence,
        _ => None,
    });
    assert_eq!(
        evidence,
        Some(TimeInterval {
            earliest: Some(Nanos(300 * MS)),
            latest: Nanos(400 * MS),
        })
    );
    let mut zero = zero_after(400);
    let lone = move |call: &hbs_engine::CallParts, now: Nanos| match late(call, now) {
        Hooked::Twin => zero(call, now),
        hooked => hooked,
    };
    let lines = Case::ecu(&[&text]).hook(lone).lines();
    let verdict = lines
        .iter()
        .find(|line| line.starts_with("verdict"))
        .cloned();
    assert_eq!(
        verdict.as_deref(),
        Some("verdict expect file/test:1 inconclusive:too_few_samples [0,600] samples=7 hold=80"),
        "{lines:#?}"
    );
}

/// The answer of `main.current` from `from` ms on is 0 A instead of the twin's.
fn zero_after(from: u64) -> impl FnMut(&hbs_engine::CallParts, Nanos) -> Hooked {
    move |call, now| {
        if call.member.as_str() == "current" && now >= Nanos(from * MS) {
            zero_at(now.0 / MS)(call, now)
        } else {
            Hooked::Twin
        }
    }
}

/// `let_*` (X1, X3): a `let` outside a window reads once, writes its `let` line with the value,
/// its origin and the read as its evidence, and a later line reads the value by its name; the
/// `let` is no check. Catches: a `let` without a read or a line, a name read as 0, a `let`
/// counted as a check (the test would pass with one more check).
#[test]
fn let_outside_a_window_names_the_value_it_read() {
    let text = powered(
        "Let",
        "  let idle = main.current\n  ign.close\n  wait 400 ms\n  expect main.current > $idle\n",
    );
    let run = Case::ecu(&[&text]).run();
    let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
    let part = between(&lines, "read main.current let", "verdict");
    let expected = [
        "read main.current let @0 current=0 A done",
        "let idle file/test:1 main.current=0 A measured",
        "action ign.close file/test:1 done @0",
        "wait file/test:1 [0,400] late=0",
        "read main.current line @400 current=0.25 A done",
        "verdict expect file/test:1 pass 0.25 A samples=1",
    ];
    assert_lines(&part, &expected);
    let folded = crate::lines::folded(&run.lines);
    assert_eq!(folded.tests[0].checks, 1, "the let is no check");
}

/// `let_*`: a `let` whose read does not end `done` is an error in its context (X1): the body
/// stops, the line that reads its name is not evaluated. Catches: a failed `let` that fills a
/// value, or that goes on.
#[test]
fn a_let_whose_read_fails_errs() {
    let text = powered(
        "Let fails",
        "  let idle = main.current\n  expect main.current > $idle\n",
    );
    let failing = |call: &hbs_engine::CallParts, now: Nanos| {
        if call.member.as_str() == "current" {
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
    let lines = Case::ecu(&[&text]).hook(failing).lines();
    let part = between(&lines, "read main.current let", "leave test");
    let expected = [
        "read main.current let @0 failed",
        "verdict expect file/test:1 not_evaluated:earlier_error samples=0",
        "action ign.open file/test:1/teardown done @0",
        "action main.off file/test:1/teardown done @0",
        "leave test file/test:1 stopped_on_error @0",
    ];
    assert_lines(&part, &expected);
}

/// `let_*` (X2): a `let` in a window takes the first sample inside and writes no verdict line;
/// a later line reads it. Catches: a `let` in a window that waits for the window's end, or
/// writes a verdict.
#[test]
fn a_let_in_a_window_takes_the_first_sample() {
    let text = powered(
        "Let in window",
        "  ign.close\n    within 1 s\n      let seen = main.current\n      expect main.current > 0.1 A\n  expect main.current > $seen\n",
    );
    let lines = Case::ecu(&[&text]).lines();
    let part = between(
        &lines,
        "action ign.close",
        "verdict expect file/test:1 pass 0.25 A samples=1",
    );
    assert_eq!(
        part[..3],
        [
            "action ign.close file/test:1 done @0".to_owned(),
            current("window", 0, "0"),
            "let seen file/test:1 main.current=0 A measured".to_owned(),
        ],
        "{lines:#?}"
    );
    assert!(
        lines.iter().all(|line| !line.starts_with("verdict let")),
        "{lines:#?}"
    );
}

/// `let_*` (X2, X3): a `let` in a window whose sample read does not end `done` gets no value:
/// its verdict line (mode `let`) errs and the body stops; the line that reads its name is not
/// evaluated. Catches: a `let` that fills a value from a failed read.
#[test]
fn a_let_in_a_window_without_a_value_errs() {
    let text = powered(
        "Let none",
        "  ign.close\n    within 1 s\n      let seen = main.current\n  expect main.current > $seen\n",
    );
    let failing = |call: &hbs_engine::CallParts, now: Nanos| {
        if call.member.as_str() == "current" {
            Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: CallReply::NotSent {
                    detail: detail("not_sent", None),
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
    let lines = Case::ecu(&[&text]).hook(failing).lines();
    let part = between(&lines, "read main.current window", "leave test");
    let expected = [
        "read main.current window @0 not_sent",
        "verdict let file/test:1 error [0,1000] samples=0",
        "verdict expect file/test:1 not_evaluated:earlier_error samples=0",
        "action ign.open file/test:1/teardown done @0",
        "action main.off file/test:1/teardown done @0",
        "leave test file/test:1 stopped_on_error @0",
    ];
    assert_lines(&part, &expected);
}

/// `let_*` (X3): a condition whose right side comes from a `let` of a weak origin is
/// inconclusive (weak ground). Catches: a weak value held against as if it were measured.
#[test]
fn a_condition_over_a_weak_let_is_inconclusive() {
    let text = powered(
        "Weak let",
        "  let idle = main.current\n  expect main.current >= $idle\n",
    );
    let mut first = true;
    let weak = move |call: &hbs_engine::CallParts, now: Nanos| {
        if call.member.as_str() == "current" && first {
            first = false;
            Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: CallReply::Done {
                    values: vec![crate::harness::observed(
                        "current",
                        Value::Quantity(amps(0, 0)),
                        Origin::CommandedUnconfirmed,
                        now,
                    )],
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
    let lines = Case::ecu(&[&text]).hook(weak).lines();
    assert!(
        lines.contains(&"let idle file/test:1 main.current=0 A commanded_unconfirmed".to_owned()),
        "{lines:#?}"
    );
    assert!(
        lines.contains(&"verdict expect file/test:1 inconclusive:weak_origin samples=1".to_owned()),
        "{lines:#?}"
    );
}

/// A `for each` over a `let`'s name: its variable rests on what the name rests on, so a condition
/// over it is inconclusive where the name's value is weak, and judged with the name's origin where
/// it is not. Catches a loop that makes a weak value one the plan wrote.
#[test]
fn a_loop_variable_keeps_the_origin_of_the_name_it_goes_over() {
    let text = powered(
        "Loop",
        "  let idle = main.current\n  for each level in $idle\n    expect $level == 0 A +- 1 A\n",
    );
    for (origin, expected) in [
        (
            Origin::CommandedUnconfirmed,
            Verdict::Inconclusive(InconclusiveReason::WeakOrigin),
        ),
        (Origin::Measured, Verdict::Pass),
    ] {
        let ran = Case::ecu(&[&text])
            .hook(move |call, now| {
                if call.member.as_str() != "current" {
                    return Hooked::Twin;
                }
                Hooked::Instead(Input::Reply {
                    serial: call.serial,
                    reply: CallReply::Done {
                        values: vec![crate::harness::observed(
                            "current",
                            Value::Quantity(amps(0, 0)),
                            origin,
                            now,
                        )],
                    },
                    at: TimeSpan {
                        start: now,
                        end: now,
                    },
                })
            })
            .run();
        let judged: Vec<_> = ran
            .lines
            .iter()
            .filter_map(|line| match line {
                EventBody::Verdict(line) => Some((line.verdict, line.origin)),
                _ => None,
            })
            .collect();
        assert_eq!(judged, [(expected, Some(origin))]);
    }
}

/// `wait_until_*` (X4), met: samples from the line on every period; the first holding sample
/// writes the `wait` line over [the line's start, that sample] with `until met` and no
/// lateness, and no verdict (no check). Catches: a met wait that writes a verdict or a
/// lateness, a wait that samples once.
#[test]
fn wait_until_proceeds_at_the_first_holding_sample() {
    let text = powered(
        "Until",
        "  ign.close\n  wait until main.current > 0.1 A timeout 1 s\n",
    );
    let lines = Case::ecu(&[&text]).lines();
    let mut expected = vec!["action ign.close file/test:1 done @0".to_owned()];
    for at in [0, 100, 200] {
        expected.push(current("wait_until", at, "0"));
    }
    expected.push(current("wait_until", 300, "0.25"));
    expected.push("wait file/test:1 [0,300] met".to_owned());
    expected.push("action ign.open file/test:1/teardown done @300".to_owned());
    expect(&body(&lines), expected);
}

/// `wait_until_*` (X4), timed out: at the timeout the line is a verdict of mode `wait_until`
/// over [start, start + D], a fail with complete coverage, and the body stops on it. Catches: a
/// timeout without a verdict, a timeout that is no fail, a body that goes on.
#[test]
fn wait_until_that_times_out_fails() {
    let text = powered(
        "Until fails",
        "  ign.close\n  wait until main.current > 1 A timeout 300 ms\n  expect main.voltage > 1 V\n",
    );
    let lines = Case::ecu(&[&text]).lines();
    let mut expected = vec!["action ign.close file/test:1 done @0".to_owned()];
    for at in [0, 100, 200] {
        expected.push(current("wait_until", at, "0"));
    }
    expected.push(current("wait_until", 300, "0.25"));
    expected.push("verdict wait_until file/test:1 fail [0,300] 0.25 A samples=4".to_owned());
    expected.push("verdict expect file/test:1 not_evaluated:earlier_failure samples=0".to_owned());
    expected.push("action ign.open file/test:1/teardown done @300".to_owned());
    expect(&body(&lines), expected);
    assert!(
        lines.contains(&"leave test file/test:1 stopped_on_fail @300".to_owned()),
        "{lines:#?}"
    );
}

/// A test of `ecu_a` under `head` (an `on fail` line or nothing) with `main` on in its setup and
/// both roles safe in its teardown, whose body is `body` (indented by two).
fn headed(title: &str, head: &str, body: &str) -> String {
    format!(
        "uses supply main\nuses relay ign\n\ntest {title}\n{head}  setup\n    main.set voltage=12V limit=2A\n    main.on\n{body}  teardown\n    ign.open\n    main.off\n"
    )
}

/// F2 of decision 47 (section 5.5, design 6.7 "오류와 watch 위반은 언제나 정리로 간다"), the
/// polled lines: an `always` of a window fails at its first sample, and at the same instant the
/// read of the line beside it ends `failed` (an error). Under `on fail continue` the error stops
/// the body at that instant, in a step or not: the flow is `stopped_on_error` and what did not
/// run is not evaluated (the earlier error); under `on fail stop` the fail came first and gives
/// the flow and the reason. Catches: the waiting fail of `continue` (a stop of its step only, or
/// of nothing outside a step) taking the place of the error's stop.
#[test]
fn an_error_at_the_instant_of_a_fail_stops_the_body_under_continue() {
    let failing = |call: &hbs_engine::CallParts, now: Nanos| {
        if call.member.as_str() == "current" && now == Nanos(0) {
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
    let window =
        "within 300 ms\n        always main.output == off\n        always main.current < 1 A\n";
    let in_step = format!(
        "  step One\n    ign.close\n      {window}  step Two\n    expect main.voltage > 1 V\n"
    );
    let outside = format!(
        "  ign.close\n    {}  step Two\n    expect main.voltage > 1 V\n",
        window.replace("\n        ", "\n      ")
    );
    let judged = |step: &str| {
        vec![
            format!("action ign.close file/test:1{step} done @0"),
            "read main.output window @0 output=on done".to_owned(),
            format!("verdict always file/test:1{step} fail [0,300] on samples=1"),
            "read main.current window @0 failed".to_owned(),
            format!("verdict always file/test:1{step} error [0,300] samples=0"),
        ]
    };
    let tail = |two: &str, reason: &str, flow: &str| {
        vec![
            format!("verdict expect file/test:1/{two} not_evaluated:{reason} samples=0"),
            "action ign.open file/test:1/teardown done @0".to_owned(),
            "action main.off file/test:1/teardown done @0".to_owned(),
            format!("leave test file/test:1 {flow} @0"),
        ]
    };
    for (head, reason, flow) in [
        ("  on fail continue\n", "earlier_error", "stopped_on_error"),
        ("", "earlier_failure", "stopped_on_fail"),
    ] {
        let lines = Case::ecu(&[&headed("Same", head, &in_step)])
            .hook(failing)
            .lines();
        let mut expected = judged("/step:1");
        expected.push(format!("leave step file/test:1/step:1 {flow} @0"));
        expected.extend(tail("step:2", reason, flow));
        expect(&between(&lines, "action ign.close", "leave test"), expected);
        let lines = Case::ecu(&[&headed("Same", head, &outside)])
            .hook(failing)
            .lines();
        let mut expected = judged("");
        expected.extend(tail("step:1", reason, flow));
        expect(&between(&lines, "action ign.close", "leave test"), expected);
    }
}

/// F3 of decision 47 (X3 "그것을 멈춘 것에 따라 미평가(앞의 실패)나 오류다. `on fail continue`에서도"):
/// a `let` a fail left unrun gives its name no value by a fail. Under `on fail continue` the
/// fail stops step A before its `let`; step B reads the name: not evaluated (the earlier
/// failure), and the body runs to its end. Under `on fail stop` the body stops before the `let`
/// and the teardown reads the name: not evaluated, no cleanup failure. Catches: a `let` that did
/// not run read as one that erred (an error, and under `continue` a body stopped on it).
#[test]
fn a_let_a_fail_left_unrun_is_not_evaluated_where_it_is_read() {
    let text = headed(
        "Unrun",
        "  on fail continue\n",
        "  step A\n    expect main.output == off\n    let v = main.voltage\n  step B\n    expect $v > 1 V\n",
    );
    let lines = Case::ecu(&[&text]).lines();
    expect(
        &between(&lines, "enter step file/test:1/step:1", "leave test"),
        vec![
            "enter step file/test:1/step:1 A @0".to_owned(),
            "read main.output line @0 output=on done".to_owned(),
            "verdict expect file/test:1/step:1 fail on samples=1".to_owned(),
            "leave step file/test:1/step:1 stopped_on_fail @0".to_owned(),
            "enter step file/test:1/step:2 B @0".to_owned(),
            "verdict expect file/test:1/step:2 not_evaluated:earlier_failure samples=0".to_owned(),
            "leave step file/test:1/step:2 ran_to_end @0".to_owned(),
            "action ign.open file/test:1/teardown done @0".to_owned(),
            "action main.off file/test:1/teardown done @0".to_owned(),
            "leave test file/test:1 ran_to_end @0".to_owned(),
        ],
    );
    let text = "uses supply main\n\ntest Unrun\n  setup\n    main.set voltage=12V limit=2A\n    main.on\n  expect main.output == off\n  let v = main.voltage\n  teardown\n    expect $v > 1 V\n    main.off\n";
    let lines = Case::ecu(&[text]).lines();
    expect(
        &between(&lines, "verdict expect file/test:1 fail", "leave test"),
        vec![
            "verdict expect file/test:1 fail on samples=1".to_owned(),
            "verdict expect file/test:1/teardown not_evaluated:earlier_failure samples=0"
                .to_owned(),
            "action main.off file/test:1/teardown done @0".to_owned(),
            "leave test file/test:1 stopped_on_fail @0".to_owned(),
        ],
    );
}

/// The std types with `probe.read32` giving an address (no std reading gives one), for a window
/// `let` whose own argument is a name.
fn address_read32() -> hbs_catalog::Registry {
    super::guard::std_with(|types| {
        for reading in types
            .iter_mut()
            .filter(|declared| declared.id.name.as_str() == "debugger")
            .flat_map(|declared| declared.readings.iter_mut())
            .filter(|reading| reading.name.as_str() == "read32")
        {
            for field in &mut reading.fields {
                field.value_type = hbs_schema::ValueType::Address;
            }
        }
    })
}

/// F3 of decision 47, the `let` lines of a node that does not run: they give no value for the
/// reason the node did not run (X3). Under `on fail continue`, a fail stops step A before
/// `let v` and `let a`; in step B an action whose argument is `$v` does not run, and neither
/// does the `let w` of its window, and a window `let` whose argument is `$a` gives no value:
/// the lines that read `$w` and `$x` are not evaluated (the earlier failure), and the body runs to
/// its end; the same for a window `let` of an event whose filter is a name without a value.
/// Catches: the `let` lines of a node that did not run, and of a window line that did not run
/// (polled or of an event), left as never reached (an error).
#[test]
fn a_let_of_a_node_that_did_not_run_gives_no_value_for_its_reason() {
    let text = "uses supply main\nuses debugger probe\n\ntest Unrun\n  on fail continue\n  setup\n    main.set voltage=12V limit=2A\n    main.on\n  step A\n    expect main.output == off\n    let v = main.voltage\n    let a = probe.read32 addr=0x1FFF0000\n  step B\n    main.set voltage=$v limit=2A\n      within 100 ms\n        let w = main.current\n    expect $w > 0 A\n    main.off\n      within 100 ms\n        let x = probe.read32 addr=$a\n    expect $x == 0x0\n  teardown\n    main.off\n";
    let lines = Case::ecu(&[text]).plan_registry(address_read32()).lines();
    expect(
        &between(&lines, "enter step file/test:1/step:2", "leave test"),
        vec![
            "enter step file/test:1/step:2 B @0".to_owned(),
            "verdict expect file/test:1/step:2 not_evaluated:earlier_failure samples=0".to_owned(),
            "action main.off file/test:1/step:2 done @0".to_owned(),
            "verdict let file/test:1/step:2 not_evaluated:earlier_failure samples=0".to_owned(),
            "verdict expect file/test:1/step:2 not_evaluated:earlier_failure samples=0".to_owned(),
            "leave step file/test:1/step:2 ran_to_end @0".to_owned(),
            "action main.off file/test:1/teardown done @0".to_owned(),
            "leave test file/test:1 ran_to_end @0".to_owned(),
        ],
    );
    // The same for a `let` of an event whose filter is the name: `$f` holds no value by a fail.
    let event = "uses supply main\nuses debugger probe\nuses can bus\n\ntest Unrun\n  on fail continue\n  setup\n    main.set voltage=12V limit=2A\n    main.on\n  step A\n    expect main.output == off\n    let i = probe.read32 addr=0x1FFF0000\n  step B\n    main.off\n      within 100 ms\n        let f = bus.frame id=$i\n    main.on\n      within 100 ms\n        expect bus.frame == $f\n  teardown\n    main.off\n";
    let lines = Case::ecu(&[event]).lines();
    let part = between(&lines, "enter step file/test:1/step:2", "leave test");
    let judged: Vec<&str> = part
        .iter()
        .map(String::as_str)
        .filter(|line| line.starts_with("verdict") || line.starts_with("leave"))
        .collect();
    assert_eq!(
        judged,
        [
            "verdict let file/test:1/step:2 not_evaluated:earlier_failure samples=0",
            "verdict expect file/test:1/step:2 not_evaluated:earlier_failure samples=0",
            "leave step file/test:1/step:2 ran_to_end @0",
            "leave test file/test:1 ran_to_end @0",
        ],
        "{lines:#?}"
    );
}
