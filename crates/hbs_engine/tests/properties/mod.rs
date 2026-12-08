//! Properties of the engine on random answers (proptest, `failure_persistence: None`). A seeded
//! port answers every effect at random: any reply of any variant, values of any origin, missing
//! fields and words where quantities belong, late answers, unstored safe plans, and a port that
//! may be lost at any exchange. On every run:
//!
//! - no input panics, every step is records and then exactly one effect that waits or ends,
//!   calls are numbered from 1 and carry the deadline, a wait asks for a later time (`drive`);
//! - every issued action line has exactly one verb call and a refused one has none, every read
//!   line has exactly one read call;
//! - every test entered is left, and every opened channel gets exactly one end state;
//! - a time on a line always comes with its clock;
//! - the run ends `PortLost` exactly when the port was lost;
//! - the same answers give the same effects (determinism), and inputs that do not answer, put
//!   to the engine before each answer, change nothing.

use hbs_bench::DutProfile;
use hbs_bench::fixtures::{dut_board_a, dut_board_a_foreign};
use hbs_catalog::fixtures::registry_std;
use hbs_engine::{
    CallKind, CallParts, CallReply, ExchangeOutcome, Input, Observed, Outstanding, RunEnd,
    SafeChannelResult, UnknownCause,
};
use hbs_plan::RunnablePlan;
use hbs_plan::fixtures::{
    runnable_fail_current, runnable_fail_teardown, runnable_foreign_setpoint, runnable_no_verdict,
    runnable_pass, runnable_peer_faults,
};
use hbs_record::{ActionOutcome, EventBody};
use hbs_schema::fixtures::name;
use hbs_schema::{ClockName, Name, Nanos, Origin, TimeInterval, TimeSpan, Value};
use proptest::prelude::*;

use crate::harness::{Port, Ran, detail, drive, drive_probed, engine, started};
use crate::inputs::wrong_inputs;
use crate::lines::{P, a, runnable_of, v, word};

/// A small deterministic generator (xorshift64*).
struct Dice(u64);

impl Dice {
    fn new(seed: u64) -> Dice {
        Dice(seed | 1)
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn pick<T: Clone>(&mut self, from: &[T]) -> T {
        from[self.below(from.len() as u64) as usize].clone()
    }
}

const ORIGINS: [Origin; 6] = [
    Origin::Measured,
    Origin::SetpointReadback,
    Origin::Acknowledged,
    Origin::Commanded,
    Origin::CommandedUnconfirmed,
    Origin::Unknown,
];

/// A port that answers at random from a seed. With `may_lose`, every exchange has a small
/// chance to be answered by a lost port instead.
struct Random {
    dice: Dice,
    may_lose: bool,
    lost: bool,
}

impl Random {
    fn new(seed: u64, may_lose: bool) -> Random {
        Random {
            dice: Dice::new(seed),
            may_lose,
            lost: false,
        }
    }

    fn lose(&mut self, now: Nanos, choices: &[Outstanding]) -> Option<Input> {
        if !self.may_lose || self.dice.below(40) != 0 {
            return None;
        }
        self.lost = true;
        let outstanding = self.dice.pick(choices);
        let late = self.dice.pick(&[0, 1, P]);
        Some(Input::PortLost {
            detail: detail("stdout_closed", None),
            now: Nanos(now.0 + late),
            outstanding,
        })
    }

    fn late(&mut self, now: Nanos) -> TimeSpan {
        let late = self
            .dice
            .pick(&[0, 0, 0, 0, 30_000_000, 150_000_000, 250_000_000]);
        TimeSpan {
            start: now,
            end: Nanos(now.0 + late),
        }
    }

    fn value_of(&mut self, field: &str) -> Value {
        match self.dice.below(6) {
            0 => word(self.dice.pick(&["on", "off", "tripped", "unknown"])),
            1 => a(self.dice.below(40) as i128 - 5, self.dice.below(3) as u8),
            _ if field == "output" => word(self.dice.pick(&["on", "off"])),
            _ if field == "voltage" => v(self.dice.below(30) as i128 - 3, 0),
            _ => a(self.dice.below(60) as i128, 1),
        }
    }

    fn values_of(&mut self, reading: &Name, now: Nanos) -> Vec<Observed> {
        let fields: &[&str] = match reading.as_str() {
            "setpoint" => &["voltage", "limit"],
            "voltage" => &["voltage"],
            "current" => &["current"],
            _ => &["output"],
        };
        let mut values = Vec::new();
        for field in fields {
            if self.dice.below(12) == 0 {
                continue;
            }
            let value = self.value_of(field);
            let origin = if self.dice.below(3) == 0 {
                self.dice.pick(&ORIGINS)
            } else if *field == "voltage" && reading.as_str() == "voltage" || *field == "current" {
                Origin::Measured
            } else {
                Origin::SetpointReadback
            };
            values.push(Observed {
                name: name(field),
                value,
                origin,
                t: TimeInterval {
                    earliest: Some(now),
                    latest: now,
                },
                clock: ClockName::Virtual,
            });
        }
        values
    }
}

const WRITTEN: [Outstanding; 3] = [
    Outstanding::Written(UnknownCause::ReplyLost),
    Outstanding::Written(UnknownCause::Deadline),
    Outstanding::NotWritten,
];

impl Port for Random {
    fn call(&mut self, call: &CallParts, now: Nanos) -> Input {
        if let Some(lost) = self.lose(now, &WRITTEN) {
            return lost;
        }
        let reply = match self.dice.below(12) {
            0 => CallReply::DeviceRejected {
                detail: detail("rejected", None),
            },
            1 => CallReply::Failed {
                detail: detail("failed", None),
            },
            2 => CallReply::AdapterRejected {
                detail: detail("unsupported", Some("no")),
            },
            3 => CallReply::NotSent {
                detail: detail("not_sent", None),
            },
            4 => {
                let cause = self.dice.pick(&[
                    UnknownCause::AdapterSaidUnknown,
                    UnknownCause::Io,
                    UnknownCause::NotUnderstood,
                    UnknownCause::Deadline,
                ]);
                CallReply::Unknown {
                    cause,
                    detail: detail(cause.as_str(), None),
                }
            }
            _ => match call.kind {
                CallKind::Verb => CallReply::Done { values: Vec::new() },
                CallKind::Reading => CallReply::Done {
                    values: self.values_of(&call.member, now),
                },
                other => panic!("no generated plan starts a session: {other:?}"),
            },
        };
        Input::Reply {
            serial: call.serial,
            reply,
            at: self.late(now),
        }
    }

    fn store(
        &mut self,
        role: &Name,
        revision: u64,
        _: &[hbs_record::SafePlanLine],
        now: Nanos,
    ) -> Input {
        if let Some(lost) = self.lose(now, &WRITTEN) {
            return lost;
        }
        let outcome = match self.dice.below(6) {
            0 => ExchangeOutcome::AdapterRejected {
                detail: detail("rejected", None),
            },
            1 => ExchangeOutcome::NotSent {
                detail: detail("not_sent", None),
            },
            2 => ExchangeOutcome::Unknown {
                cause: UnknownCause::Io,
                detail: detail("io", None),
            },
            _ => ExchangeOutcome::Done,
        };
        Input::SafePlanResult {
            role: role.clone(),
            revision,
            outcome,
        }
    }

    fn safe(&mut self, role: &Name, now: Nanos) -> Input {
        if let Some(lost) = self.lose(now, &WRITTEN) {
            return lost;
        }
        let done = self.dice.below(4) != 0;
        let outcome = if done {
            ExchangeOutcome::Done
        } else {
            ExchangeOutcome::NotSent {
                detail: detail("not_sent", None),
            }
        };
        let channels = if done {
            vec![SafeChannelResult {
                channel: "1".to_owned(),
                commanded: self.dice.pick(&[Some(true), Some(true), Some(false), None]),
            }]
        } else {
            Vec::new()
        };
        Input::SafeResult {
            sessions: Vec::new(),
            role: role.clone(),
            outcome,
            channels,
            at: self.late(now),
        }
    }

    fn wait(&mut self, at: Nanos, now: Nanos) -> Input {
        let choices = [
            Outstanding::None,
            Outstanding::Written(UnknownCause::Deadline),
            Outstanding::NotWritten,
        ];
        if let Some(lost) = self.lose(now, &choices) {
            return lost;
        }
        let late = self.dice.pick(&[0, 0, 0, 7, P]);
        Input::TimeReached {
            now: Nanos(at.0 + late),
        }
    }
}

const WINDOWS_EVERYWHERE: &str = "\
uses supply main

test Windows everywhere
  setup
    main.set voltage=12V limit=2A
      within 200 ms
        expect main.setpoint.voltage in 11 V .. 13 V
  main.on
    within 500 ms
      always main.voltage in 11 V .. 13 V
      expect main.current in 0.1 A .. 0.5 A
  wait 50 ms
  expect main.output == on
  teardown
    main.off
      within 300 ms
        always main.output == off
    expect main.output == off
";

fn plan(index: usize) -> (RunnablePlan, DutProfile) {
    let plans: [fn() -> RunnablePlan; 6] = [
        runnable_pass,
        runnable_fail_current,
        runnable_fail_teardown,
        runnable_no_verdict,
        runnable_peer_faults,
        runnable_foreign_setpoint,
    ];
    match plans.get(index) {
        Some(plan) if index == 5 => (plan(), dut_board_a_foreign()),
        Some(plan) => (plan(), dut_board_a()),
        None => (
            runnable_of(WINDOWS_EVERYWHERE, &registry_std(), &dut_board_a()),
            dut_board_a(),
        ),
    }
}

fn run(index: usize, seed: u64, may_lose: bool, probed: bool) -> (Ran, bool) {
    let (plan, dut) = plan(index);
    let registry = registry_std();
    let mut engine = engine(plan, &registry, &dut);
    let mut port = Random::new(seed, may_lose);
    let ran = if probed {
        drive_probed(
            &mut engine,
            started(&["main"]),
            &mut port,
            &mut wrong_inputs,
        )
    } else {
        drive(&mut engine, started(&["main"]), &mut port)
    };
    (ran, port.lost)
}

/// The rules every run keeps, whatever the answers.
fn check(ran: &Ran, lost: bool) {
    assert_eq!(ran.end == RunEnd::PortLost, lost, "{:?}", ran.end);
    let mut issued = 0;
    let mut reads = 0;
    let mut enters = 0;
    let mut leaves = 0;
    let mut ends = 0;
    for line in &ran.lines {
        match line {
            EventBody::Action(action) => {
                assert_eq!(action.t.is_some(), action.clock.is_some(), "{action:?}");
                match action.outcome {
                    ActionOutcome::Issued(_) => issued += 1,
                    ActionOutcome::Refused(_) => {
                        assert_eq!(action.t, None);
                        assert!(action.below_min.is_empty());
                        assert_eq!(action.detail, None);
                    }
                }
            }
            EventBody::Read(read) => {
                reads += 1;
                assert_eq!(read.t.is_some(), read.clock.is_some(), "{read:?}");
            }
            EventBody::Verdict(verdict) => {
                let timed = verdict.window.is_some() || verdict.evidence.is_some();
                assert_eq!(timed, verdict.clock.is_some(), "{verdict:?}");
                assert!(
                    verdict.gap.is_none() || verdict.window.is_some(),
                    "a gap only in a window: {verdict:?}"
                );
            }
            EventBody::Safe(safe) => assert_eq!(safe.t.is_some(), safe.clock.is_some()),
            EventBody::Enter(_) => enters += 1,
            EventBody::Leave(_) => leaves += 1,
            EventBody::EndState(_) => ends += 1,
            _ => {}
        }
    }
    let verbs = ran
        .calls
        .iter()
        .filter(|call| call.kind == CallKind::Verb)
        .count();
    let readings = ran.calls.len() - verbs;
    assert_eq!(issued, verbs, "one verb call per issued action line");
    assert_eq!(reads, readings, "one read call per read line");
    assert_eq!(enters, leaves, "every test entered is left");
    // A plan of the slice has tests and one role with one channel.
    assert_eq!(ends, 1, "one end state per opened channel");
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn random_answers_keep_the_rules(index in 0usize..7, seed in any::<u64>(), may_lose in any::<bool>()) {
        let (ran, lost) = run(index, seed, may_lose, false);
        check(&ran, lost);
    }

    #[test]
    fn the_same_answers_give_the_same_effects(index in 0usize..7, seed in any::<u64>()) {
        let (first, _) = run(index, seed, true, false);
        let (second, _) = run(index, seed, true, false);
        prop_assert_eq!(first, second);
    }

    #[test]
    fn inputs_that_do_not_answer_change_nothing(index in 0usize..7, seed in any::<u64>()) {
        let (plain, _) = run(index, seed, true, false);
        let (probed, _) = run(index, seed, true, true);
        prop_assert_eq!(probed, plain);
    }
}
