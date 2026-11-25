//! Package FX-ENG2 (FR judgment 96, 99): what the engine judges on the times of a bench or a
//! rehearsal, weak samples, the comparisons the plan takes, the errors of nodes without a
//! judging line, and negative values under a limit that writes its `min` below zero. Every case
//! runs on the twin port of `ecu_a` with a scripted host (the waits, the reads and the stream
//! messages it answers, with the times a bench gives: reads that take time, waits answered
//! late). Each test names the old behaviour it catches.

use hbs_engine::{CallParts, CallReply, Input};
use hbs_record::{EventBody, Flow, LimitRefusal, RefusalError};
use hbs_schema::fixtures::{name, volts};
use hbs_schema::{ClockName, Nanos, Origin, TimeSpan, Value, Verdict};

use super::streams::{On, cue, item, message, script, through};
use super::{Case, MS, describe};
use crate::harness::{Asked, Feed, Hooked, Ran, observed};
use crate::lines::tests_of;

/// The verdict lines of a run, written short.
fn verdicts(ran: &Ran) -> Vec<String> {
    ran.lines
        .iter()
        .filter(|line| matches!(line, EventBody::Verdict(_)))
        .map(describe)
        .collect()
}

/// A read of a level of the twin that takes 5 ms (a bench read is no point).
fn slow_reads(call: &CallParts, now: Nanos) -> Hooked {
    if call.member.as_str() == "output" {
        Hooked::Late(now.0 + 5 * MS)
    } else {
        Hooked::Twin
    }
}

/// A host that answers every wait at the time asked, but the wait for `late_at` ms `late` ms
/// after it (a bench host learns that a time passed after it passed).
fn late_wait(late_at: u64, late: u64) -> impl FnMut(&Asked, Nanos) -> Feed {
    move |asked, _| match asked {
        Asked::Wait(at) if at.0 == late_at * MS => Feed {
            messages: Vec::new(),
            answer: Some(Input::TimeReached {
                now: Nanos(at.0 + late * MS),
            }),
        },
        _ => Feed::default(),
    }
}

const BENCH_WINDOW: &str = "\
uses supply main

test Bench window
  setup
    main.set voltage=12V limit=2A
  main.on
    within 300 ms
      always main.output == on
      expect main.output == off
";

/// FR-FNA-5 (a), judgment D-2: on a bench the sample of `je` is asked after `je` (the host
/// learns the time late) and every read takes time. The sample asked after the end shows that
/// the time passed it: the `always` passes on its three samples inside the window (the one after
/// the end is no evidence and is not counted), the `expect` that never held fails. The old
/// engine wanted a sample asked exactly at `d + T`, and gave both lines `판정 불가(관측 공백)`
/// on every bench run; it would still give them on a simulated run with these times.
#[test]
fn bench_times_let_absence_pass_and_expect_fail() {
    let ran = Case::ecu(&[BENCH_WINDOW])
        .hook(slow_reads)
        .feed(late_wait(300, 10))
        .run();
    assert_eq!(
        verdicts(&ran),
        [
            "verdict always file/test:1 pass [0,300] on samples=3",
            "verdict expect file/test:1 fail [0,300] on samples=4",
        ]
    );
    assert_eq!(tests_of(&ran.lines), [(Verdict::Fail, false, false)]);
}

const BENCH_WAIT: &str = "\
uses supply main

test Bench wait
  main.set voltage=12V limit=2A
  wait until main.output == on timeout 300 ms
  expect main.output == on
";

/// FR-FNA-5 (a), judgment D-2: the timeout of a `wait until` is a fail, on a bench too: when the
/// host answers the end late, and when every sample comes late (gaps longer than the poll
/// period). The fail stops the body: the next line is not evaluated. The old engine judged both
/// timeouts `판정 불가(관측 공백)`, which stops nothing, so the next line ran as if the condition
/// held.
#[test]
fn the_timeout_of_a_wait_until_is_a_fail_on_a_bench() {
    let late_end = Case::ecu(&[BENCH_WAIT])
        .hook(slow_reads)
        .feed(late_wait(300, 10))
        .run();
    let every_wait_late = Case::ecu(&[BENCH_WAIT])
        .hook(slow_reads)
        .feed(|asked: &Asked, _| match asked {
            Asked::Wait(at) => Feed {
                messages: Vec::new(),
                answer: Some(Input::TimeReached {
                    now: Nanos(at.0 + 30 * MS),
                }),
            },
            _ => Feed::default(),
        })
        .run();
    for ran in [late_end, every_wait_late] {
        let found = verdicts(&ran);
        assert_eq!(found.len(), 2, "{found:#?}");
        assert!(
            found[0].starts_with("verdict wait_until file/test:1 fail [0,300] off"),
            "{found:#?}"
        );
        assert_eq!(
            found[1],
            "verdict expect file/test:1 not_evaluated:earlier_failure samples=0"
        );
        assert_eq!(tests_of(&ran.lines), [(Verdict::Fail, false, false)]);
    }
}

const RACE: &str = "\
uses console uart

test Race
  uart.send_line text=\"ver\"
    within 1 s
      expect uart.line contains \"v1.2\"
";

/// FR-FNA-5 (b), judgment D-2: the answer to `send_line` is known 200 ms after it was sent, and
/// the line that answers it comes at 150 ms, before the answer. The window is `[s, d + T]`, so
/// the line lies inside it and passes (design 6.5 "응답과 경주하는 사건도 세고"). The old engine
/// held an item that came before the answer against a window that starts where the item came:
/// a window that starts at the send instant left it out, and the line failed at `d + T`.
#[test]
fn an_event_that_races_the_answer_counts() {
    let ran = Case::ecu(&[RACE])
        .feed(|asked: &Asked, _| match asked {
            Asked::Call(call) if call.member.as_str() == "send_line" => Feed {
                messages: vec![message(
                    1,
                    1,
                    150,
                    vec![item(
                        vec![("text", Value::Text("v1.2".to_owned()))],
                        Origin::Measured,
                        Some(150),
                        150,
                        ClockName::Virtual,
                    )],
                    through(150),
                )],
                answer: Some(Input::Reply {
                    serial: call.serial,
                    reply: CallReply::Done { values: Vec::new() },
                    at: TimeSpan {
                        start: Nanos(0),
                        end: Nanos(200 * MS),
                    },
                }),
            },
            _ => Feed::default(),
        })
        .run();
    assert_eq!(
        verdicts(&ran),
        ["verdict expect file/test:1 pass [0,1200] \"v1.2\" samples=1 through=150"]
    );
    assert_eq!(tests_of(&ran.lines), [(Verdict::Pass, false, false)]);
}

const WEAK_THEN_TRUE: &str = "\
uses supply main

test Weak then true
  setup
    main.set voltage=12V limit=2A
  main.on
    within 1 s
      expect main.output == on
  main.off
  wait until main.output == off timeout 1 s
  expect main.output == off
";

/// FR-FNA-10, judgment D-3: the first sample of the window and of the `wait until` is the word
/// `unknown`, which `output` declares "not known"; the next one holds. A weak sample is neither
/// true nor false: the `expect` passes on the next sample, the `wait until` is met on it and
/// writes its `wait` line, and the check after it runs then. The old engine ended both lines on
/// the first sample: `판정 불가(약한 근거)`, and the `wait until` let the next line run as if the
/// condition held.
#[test]
fn a_weak_sample_does_not_end_an_expect_or_a_wait_until() {
    let mut seen = Vec::new();
    let ran = Case::ecu(&[WEAK_THEN_TRUE])
        .hook(move |call: &CallParts, now: Nanos| {
            // The first sample of each line that reads over time: the window line (8) and the
            // `wait until` (10).
            let line = call.step.as_ref().map(|step| step.line);
            let first = call.member.as_str() == "output"
                && call.cause == hbs_engine::CallCause::Window
                && !seen.contains(&line);
            if !first {
                return Hooked::Twin;
            }
            seen.push(line);
            Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: CallReply::Done {
                    values: vec![observed(
                        "output",
                        Value::Word(name("unknown")),
                        Origin::SetpointReadback,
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
    assert_eq!(
        verdicts(&ran),
        [
            "verdict expect file/test:1 pass [0,1000] on samples=2",
            "verdict expect file/test:1 pass off samples=1",
        ]
    );
    let waits: Vec<String> = ran
        .lines
        .iter()
        .filter(|line| matches!(line, EventBody::Wait(_)))
        .map(describe)
        .collect();
    assert_eq!(waits, ["wait file/test:1 [100,200] met"]);
    assert_eq!(tests_of(&ran.lines), [(Verdict::Pass, false, false)]);
}

const ROUNDS: &str = "\
uses debugger probe
uses supply main

test Rounds
  let n = probe.read32 addr=0x1FFF0000
  repeat $n
    wait 1 ms
  expect main.output == off
";

const CLEANUP_WAIT: &str = "\
uses supply main

test Cleanup wait
  let d = main.delay
  expect main.output == off
  teardown
    wait $d
";

/// A host that answers `read32` with `reply`, at the instant.
fn read32(reply: CallReply) -> impl FnMut(&CallParts, Nanos) -> Hooked {
    move |call, now| {
        if call.member.as_str() != "read32" {
            return Hooked::Twin;
        }
        Hooked::Instead(Input::Reply {
            serial: call.serial,
            reply: reply.clone(),
            at: TimeSpan {
                start: now,
                end: now,
            },
        })
    }
}

/// FR-FNA-4: a `repeat` whose count a `let` read as -1, with no judging line inside, is the
/// node's error: a `node_error` line (`repeat`, `invalid_count`, the value), the body stops
/// and the test errs. In the teardown, a `wait` of a name whose `let` erred (a read that
/// failed) is a `node_error` (`value_unavailable`, the name) and fails the cleanup. The old
/// engine wrote no line for such a node: the first test passed with exit code 0 though the
/// loop never ran, and the cleanup passed though its wait never ran.
#[test]
fn a_node_without_a_judging_line_writes_its_error() {
    let ran = Case::ecu(&[ROUNDS])
        .hook(read32(CallReply::Done {
            values: vec![observed(
                "read32",
                Value::Int(-1),
                Origin::Measured,
                Nanos(0),
            )],
        }))
        .run();
    let errors: Vec<String> = ran
        .lines
        .iter()
        .filter(|line| matches!(line, EventBody::NodeError(_)))
        .map(describe)
        .collect();
    assert_eq!(errors, ["node_error file/test:1 repeat invalid_count=-1"]);
    assert_eq!(tests_of(&ran.lines), [(Verdict::Error, false, false)]);
    assert!(
        crate::lines::flows(&ran.lines).contains(&Flow::StoppedOnError),
        "{:#?}",
        ran.lines
    );

    let mut case = Case::ecu(&[CLEANUP_WAIT]).hook(|call: &CallParts, now: Nanos| {
        if call.member.as_str() != "delay" {
            return Hooked::Twin;
        }
        Hooked::Instead(Input::Reply {
            serial: call.serial,
            reply: CallReply::Failed {
                detail: crate::harness::detail("failed", None),
            },
            at: TimeSpan {
                start: now,
                end: now,
            },
        })
    });
    case.registry = super::slots::with_delay();
    let ran = case.run();
    let errors: Vec<String> = ran
        .lines
        .iter()
        .filter(|line| matches!(line, EventBody::NodeError(_)))
        .map(describe)
        .collect();
    assert_eq!(
        errors,
        ["node_error file/test:1/teardown wait value_unavailable ($d)"]
    );
    assert_eq!(tests_of(&ran.lines), [(Verdict::Error, false, true)]);
}

const NEGATIVE: &str = "\
uses supply main

test Negative setpoint
  main.set voltage=-1V limit=1A
  main.set voltage=-6V limit=1A
";

/// GEN-X-10, judgment D-25: under a rail whose `min` is -5 V, the guard takes -1 V like any other
/// value, and -6 V (below the minimum) with the note of the minimum. Under the same plan run
/// with a profile whose `min` is 0 V the guard refuses -1 V as `negative`, as before. The old
/// guard refused every value below zero, whatever the limit wrote.
#[test]
fn a_negative_value_is_taken_under_a_limit_whose_min_is_below_zero() {
    let below_zero = |dut: &mut hbs_bench::DutProfile| dut.rails[0].min = volts(-5, 0);
    let ran = Case::ecu(&[NEGATIVE]).dut(below_zero).run();
    let sets: Vec<String> = ran
        .lines
        .iter()
        .filter(|line| matches!(line, EventBody::Action(_)))
        .map(describe)
        .collect();
    assert_eq!(
        sets,
        [
            "action main.set(voltage=-1 V,limit=1 A) file/test:1 done @0",
            "action main.set(voltage=-6 V,limit=1 A) file/test:1 done @0",
        ]
    );
    let notes: Vec<usize> = ran
        .lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Action(action) => Some(action.below_min.len()),
            _ => None,
        })
        .collect();
    assert_eq!(notes, [0, 1]);
    assert_eq!(tests_of(&ran.lines), [(Verdict::NoVerdict, false, false)]);

    let ran = Case::ecu(&[NEGATIVE])
        .dut(below_zero)
        .engine_dut(|dut| dut.rails[0].min = volts(0, 0))
        .run();
    let refused: Vec<&RefusalError> = ran
        .lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Action(action) => match &action.outcome {
                hbs_record::ActionOutcome::Refused(error) => Some(error),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert!(
        matches!(
            refused.as_slice(),
            [RefusalError::LimitRefused(entries)]
                if matches!(entries.as_slice(), [LimitRefusal::Negative { .. }])
        ),
        "{refused:?}"
    );
}

const COMPARED: &str = "\
uses can bus
uses debugger probe

test Compared
  within 1 s
    expect bus.frame contains hex\"02 03\"
    expect bus.frame contains hex\"07\"
    expect probe.halted.pc in 0x1000 .. 0x1FFF
    expect probe.halted.pc > 0x2000
";

/// FR-FNA-11, judgment D-5: the plan takes `contains` on bytes and an order or a range on
/// addresses, and the engine judges them by design 6.4: the frame `01 02 03` contains `02 03`
/// and not `07`; the address `0x1800` is in `0x1000 .. 0x1FFF` and not above `0x2000`. The
/// old engine found every such value incomparable: each line an error, and the body stopped at
/// the first.
#[test]
fn bytes_contain_bytes_and_addresses_are_ordered() {
    let frame = item(
        vec![
            ("id", Value::Int(0x123)),
            ("data", Value::Bytes(vec![1, 2, 3])),
            ("dlc", Value::Int(3)),
        ],
        Origin::Measured,
        Some(300),
        300,
        ClockName::Virtual,
    );
    let halted = item(
        vec![
            ("reason", Value::Word(name("breakpoint"))),
            ("pc", Value::Address(0x1800)),
        ],
        Origin::Measured,
        Some(300),
        300,
        ClockName::Virtual,
    );
    let ran = Case::ecu(&[COMPARED])
        .feed(script(vec![cue(
            On::Wait(1000),
            vec![
                message(1, 1, 300, vec![frame], through(300)),
                message(2, 1, 300, vec![halted], through(300)),
            ],
            None,
        )]))
        .run();
    assert_eq!(
        verdicts(&ran),
        [
            "verdict expect file/test:1 pass [0,1000] hex\"010203\" samples=1 through=300",
            "verdict expect file/test:1 pass [0,1000] 0x1800 samples=1 through=300",
            "verdict expect file/test:1 fail [0,1000] samples=1 through=1000",
            "verdict expect file/test:1 fail [0,1000] samples=1 through=1000",
        ]
    );
    assert_eq!(tests_of(&ran.lines), [(Verdict::Fail, false, false)]);
}
