//! FX-ENG1 (FR judgment 96): a pause the control side can no longer end, a refusal after a
//! control loss, a pause that holds a `wait until`, and the end state the ladder writes. Each
//! test names the old behaviour it catches.

use std::collections::VecDeque;

use hbs_bench::DutProfile;
use hbs_bench::fixtures::{dut_ecu_a, sim_ecu_a};
use hbs_catalog::Registry;
use hbs_catalog::fixtures::std_registry_declared;
use hbs_engine::*;
use hbs_record::{
    ActionOutcome, ControlLoss, EndState, EventBody, PauseAction, ReadCause, RefusalError,
};
use hbs_schema::fixtures::{name, volts};
use hbs_schema::{Nanos, Origin, ScopeSeg, Spanned, TimeSpan, Value};

use super::arming::{description, field, ready, ready_for, send};
use crate::harness::{Port, Twin, observed, time_of};
use crate::stage_two::{runnable, started_for};

/// What a test puts to the engine besides the port's answers.
pub(super) type Before = Box<dyn FnMut(&Effect, Nanos, &[EventBody]) -> Vec<Input>>;
pub(super) type Idle = Box<dyn FnMut(Nanos, &[EventBody]) -> Vec<Input>>;
pub(super) type Answer = Box<dyn FnMut(&CallParts, Nanos) -> Option<CallReply>>;
pub(super) type SafeAnswer = Box<dyn FnMut(&hbs_schema::Name, Nanos) -> Option<Input>>;
/// What a test does with the engine at each effect, after the inputs `before` put in: the
/// effect, whether those inputs came, and the engine (FX-BENCH: its outstanding wait, and an
/// input a stale host would give, which the engine refuses without changing).
pub(super) type Peek = Box<dyn FnMut(&Effect, bool, &mut Engine)>;
/// The host's answer to a person line's request (FX-ASK1); by default a host without a channel
/// to a person: `none` at once.
pub(super) type Person = Box<dyn FnMut(&PersonRequest, Nanos) -> Input>;

/// The run of a session: every effect answered by the twins (calls, stored plans, safe
/// requests, waits) or by the session facts of a rehearsal host (`Safed` with the commanded
/// channel, done plan storage and journal), with the inputs `before` gives put in first and
/// `idle` asked when nothing is outstanding.
pub(super) struct Drive {
    engine: Engine,
    port: Twin,
    pub(super) before: Before,
    pub(super) idle: Idle,
    answer: Answer,
    safe: SafeAnswer,
    /// The host's result of an energize journal write (FX-ENG4); written by default.
    pub(super) journal: Journal,
    pub(super) peek: Peek,
    pub(super) person: Person,
}

pub(super) type Journal = Box<dyn FnMut(Nanos) -> Result<(), hbs_schema::Detail>>;

pub(super) struct Driven {
    pub(super) lines: Vec<EventBody>,
    pub(super) end: Option<RunEnd>,
    pub(super) calls: Vec<CallParts>,
}

impl Drive {
    pub(super) fn simulated(text: &str, edit: impl FnOnce(&mut DutProfile)) -> (Drive, Input) {
        Drive::simulated_opened(text, edit, &mut |_| {})
    }

    fn simulated_opened(
        text: &str,
        edit: impl FnOnce(&mut DutProfile),
        opened: &mut dyn FnMut(&mut OpenedRole),
    ) -> (Drive, Input) {
        Drive::simulated_in(std_registry_declared(), text, edit, |port| port, opened)
    }

    /// A run on the simulator with these declarations, its twin port changed by `port`.
    pub(super) fn simulated_in(
        registry: Registry,
        text: &str,
        edit: impl FnOnce(&mut DutProfile),
        port: impl FnOnce(Twin) -> Twin,
        opened: &mut dyn FnMut(&mut OpenedRole),
    ) -> (Drive, Input) {
        Drive::simulated_imaged(registry, text, Vec::new(), edit, port, opened)
    }

    /// [`Drive::simulated_in`] whose plan holds these image facts (a `load` of `$dut.image.*`,
    /// FX-ENG5).
    pub(super) fn simulated_imaged(
        registry: Registry,
        text: &str,
        images: Vec<hbs_plan::ImageFact>,
        edit: impl FnOnce(&mut DutProfile),
        port: impl FnOnce(Twin) -> Twin,
        opened: &mut dyn FnMut(&mut OpenedRole),
    ) -> (Drive, Input) {
        let mut dut = dut_ecu_a();
        edit(&mut dut);
        let plan = runnable(&[text], &registry, &dut).with_images(images);
        let port = port(Twin::new(&registry, &dut, Some(&sim_ecu_a())));
        let started = started_for(&port, &plan, &registry, &dut, opened);
        let engine = match crate::stage_two::new(plan, registry, dut) {
            Ok(engine) => engine,
            Err(error) => panic!("engine: {error:?}"),
        };
        (Drive::with(engine, port), started)
    }

    pub(super) fn rehearsal(text: &str) -> (Drive, Input) {
        Drive::rehearsal_with(text, |port| port)
    }

    /// [`Drive::rehearsal`] whose twin port `edit` changes (its hooks: the times of a bench).
    pub(super) fn rehearsal_with(text: &str, edit: impl FnOnce(Twin) -> Twin) -> (Drive, Input) {
        let engine = ready_for(text);
        let registry: Registry = std_registry_declared();
        let port = edit(Twin::new(&registry, &dut_ecu_a(), Some(&sim_ecu_a())));
        let started = Input::Started {
            now: Nanos(0),
            opened: description().devices.remove(0).roles,
        };
        (Drive::with(engine, port), started)
    }

    /// The drive of an engine made elsewhere (a session of other devices, FX-END) with this port.
    pub(super) fn with(engine: Engine, port: Twin) -> Drive {
        Drive {
            engine,
            port,
            before: Box::new(|_, _, _| Vec::new()),
            idle: Box::new(|_, _| Vec::new()),
            answer: Box::new(|_, _| None),
            safe: Box::new(|_, _| None),
            journal: Box::new(|_| Ok(())),
            peek: Box::new(|_, _, _| {}),
            person: Box::new(|_, now| Input::Person {
                now,
                answer: hbs_record::OperatorAnswer::NoOperator,
            }),
        }
    }

    /// The run is debugged (FX-HALTCLK): it halts at these breakpoints and, when `on_failure`,
    /// at a failure before its cleanup. Before the run starts.
    pub(super) fn debug(&mut self, breaks: Vec<hbs_schema::StepRef>, on_failure: bool) {
        if let Err(error) = self.engine.configure_debug(breaks, on_failure) {
            panic!("debug configuration: {error:?}");
        }
    }

    fn handle(engine: &mut Engine, input: Input, lines: &[EventBody]) -> Vec<Effect> {
        match engine.handle(input) {
            Ok(out) => out,
            Err(error) => panic!("the engine refused an input: {error:?}\n{lines:#?}"),
        }
    }

    pub(super) fn run(mut self, started: Input) -> Driven {
        let mut lines = Vec::new();
        let mut calls = Vec::new();
        // The run starts at the time `Started` says (FX-ENG4 starts one late).
        let mut now = time_of(&started, Nanos(0));
        let mut queue: VecDeque<Effect> = Drive::handle(&mut self.engine, started, &lines).into();
        let mut wake: Option<Nanos> = None;
        let mut end = None;
        // The last `seq` the inputs put in handed over on each stream: a barrier is numbered
        // with it (FX-END's stream messages of a bench).
        let mut last_seq = std::collections::BTreeMap::new();
        for _ in 0..10_000 {
            let Some(effect) = queue.pop_front() else {
                let inputs = (self.idle)(now, &lines);
                if !inputs.is_empty() {
                    for input in inputs {
                        now = time_of(&input, now);
                        queue.extend(Drive::handle(&mut self.engine, input, &lines));
                    }
                    continue;
                }
                let Some(at) = wake.take() else { break };
                now = now.max(at);
                queue.extend(Drive::handle(
                    &mut self.engine,
                    Input::Safety(Box::new(SafetyInput::Wake { now })),
                    &lines,
                ));
                continue;
            };
            let injected = (self.before)(&effect, now, &lines);
            // A stream message is no input that ends what the engine asked (FX-END).
            let interrupted = injected
                .iter()
                .any(|input| !matches!(input, Input::Stream { .. }));
            for input in injected {
                if let Input::Stream { stream, batch, .. } = &input {
                    last_seq.insert(stream.0, batch.seq);
                }
                queue.extend(Drive::handle(&mut self.engine, input, &lines));
            }
            (self.peek)(&effect, interrupted, &mut self.engine);
            let input = match effect {
                Effect::Record(body) => {
                    lines.push(body);
                    continue;
                }
                Effect::Finished(how) => {
                    end = Some(how);
                    break;
                }
                // An injected input ended the run (a lost port): what it answered is not asked.
                _ if interrupted && self.engine.is_finished() => continue,
                Effect::Call { call, .. } => {
                    let parts = call.into_parts();
                    calls.push(parts.clone());
                    match (self.answer)(&parts, now) {
                        Some(reply) => Input::Reply {
                            serial: parts.serial,
                            reply,
                            at: TimeSpan {
                                start: now,
                                end: now,
                            },
                        },
                        None => self.port.call(&parts, now),
                    }
                }
                Effect::StoreSafePlan {
                    role,
                    revision,
                    entries,
                } => self.port.store(&role, revision, &entries, now),
                Effect::Safe { role } => match (self.safe)(&role, now) {
                    Some(input) => input,
                    None => self.port.safe(&role, now),
                },
                // A wait the injected inputs ended is no longer outstanding.
                Effect::WaitUntil { .. } if interrupted => continue,
                Effect::WaitUntil { at } => self.port.wait(at, now),
                Effect::Subscribe { stream, .. } => self.port.subscribe(stream, now),
                // A person line asks (FX-ASK1): the test's host answers, unless an injected
                // input withdrew the request (a stop, a pause).
                Effect::Person(_) if interrupted => continue,
                Effect::Person(request) => (self.person)(&request, now),
                Effect::Mark { stream } => {
                    let last = last_seq.get(&stream.0).copied().unwrap_or(0);
                    self.port.mark(stream, last, now)
                }
                Effect::Safety(SafetyEffect::WakeAt { at }) => {
                    if at > now {
                        wake = Some(wake.map_or(at, |w| w.min(at)));
                    }
                    continue;
                }
                Effect::Safety(
                    SafetyEffect::CancelSimulator { .. }
                    | SafetyEffect::Kick { .. }
                    | SafetyEffect::Cancel { .. },
                ) => continue,
                Effect::Safety(SafetyEffect::StorePlan {
                    device, revision, ..
                }) => Input::Safety(Box::new(SafetyInput::PlanStored {
                    now,
                    device,
                    revision,
                    outcome: ExchangeOutcome::Done,
                })),
                Effect::Safety(SafetyEffect::Journal { serial, .. }) => {
                    Input::Safety(Box::new(SafetyInput::JournalResult {
                        now,
                        serial,
                        result: (self.journal)(now),
                    }))
                }
                // A connection the ladder ends after T1 ends, and its safe-only restart is
                // refused: its channels end unknown (FX-ENG4's lost connection).
                Effect::Safety(SafetyEffect::EndAdapter { connection }) => {
                    Input::Safety(Box::new(SafetyInput::AdapterEnded {
                        now,
                        connection,
                        outcome: ExchangeOutcome::Done,
                    }))
                }
                Effect::Safety(SafetyEffect::RestartSafeOnly { connection }) => {
                    Input::Safety(Box::new(SafetyInput::Restarted {
                        now,
                        connection,
                        outcome: ExchangeOutcome::AdapterRejected {
                            detail: hbs_schema::Detail {
                                kind: "rejected".to_owned(),
                                text: None,
                            },
                        },
                        devices: Vec::new(),
                    }))
                }
                Effect::Safety(SafetyEffect::Safe { device, .. }) => {
                    Input::Safety(Box::new(SafetyInput::Safed {
                        device,
                        outcome: ExchangeOutcome::Done,
                        channels: vec![SessionSafeResult {
                            endpoint: "out".into(),
                            channel: "1".into(),
                            commanded: Some(true),
                            reason: None,
                        }],
                        at: TimeSpan {
                            start: now,
                            end: now,
                        },
                    }))
                }
                other => panic!("unmodeled effect {other:?}"),
            };
            now = time_of(&input, now);
            queue.extend(Drive::handle(&mut self.engine, input, &lines));
        }
        Driven { lines, end, calls }
    }
}

fn in_teardown(parts: &CallParts) -> bool {
    parts
        .step
        .as_ref()
        .is_some_and(|step| step.path.contains(&ScopeSeg::Teardown))
}

fn paused(lines: &[EventBody]) -> bool {
    lines.iter().rev().find_map(|line| match line {
        EventBody::Pause(pause) => Some(pause.action != PauseAction::Resumed),
        _ => None,
    }) == Some(true)
}

pub(super) fn control(control: SessionControl, now: Nanos) -> Input {
    Input::Safety(Box::new(SafetyInput::Control { now, control }))
}

fn control_lost(now: Nanos) -> Input {
    Input::Safety(Box::new(SafetyInput::ControlLost {
        now,
        reason: ControlLoss::Eof,
    }))
}

const CLEANUP: &str = "uses supply main\n\ntest Cleanup\n  main.set voltage=12V limit=2A\n  teardown\n    main.set voltage=5V limit=1A\n    main.off\n";

/// FR-FNA-1: a pause that took effect in a teardown, then a control EOF. The old engine wrote
/// the control loss, kept the pause and, with its limit revoked and no watch, asked for
/// nothing more: no `main.off`, no safing, no end. The run must finish the cleanup (`main.off`
/// is called after the loss), write that the pause ended, and finish with the end safing, on
/// the simulator and in a rehearsal session.
#[test]
fn a_control_loss_while_paused_in_a_teardown_finishes_the_cleanup_and_the_safing() {
    for rehearsal in [false, true] {
        let (mut drive, started) = if rehearsal {
            Drive::rehearsal(CLEANUP)
        } else {
            Drive::simulated(CLEANUP, |_| {})
        };
        let mut asked = false;
        drive.before = Box::new(move |effect, now, _| match effect {
            Effect::Call { call, .. }
                if !asked && in_teardown(call.parts()) && call.parts().member == name("set") =>
            {
                asked = true;
                vec![control(SessionControl::Pause, now)]
            }
            _ => Vec::new(),
        });
        let mut lost = false;
        drive.idle = Box::new(move |now, lines| {
            if !lost && paused(lines) {
                lost = true;
                vec![control_lost(now)]
            } else {
                Vec::new()
            }
        });
        let ran = drive.run(started);
        assert_eq!(ran.end, Some(RunEnd::Interrupted), "rehearsal={rehearsal}");
        let loss = ran
            .lines
            .iter()
            .position(|line| matches!(line, EventBody::ControlLost(_)))
            .unwrap_or_else(|| panic!("no control loss: {:#?}", ran.lines));
        assert!(
            ran.lines[loss..].iter().any(
                |line| matches!(line, EventBody::Pause(p) if p.action == PauseAction::Resumed)
            ),
            "{:#?}",
            ran.lines
        );
        assert!(
            ran.lines[loss..].iter().any(|line| matches!(line, EventBody::Action(a)
                if a.verb == name("off") && a.outcome == ActionOutcome::Issued(hbs_record::LineOutcome::Done))),
            "rehearsal={rehearsal}: {:#?}",
            ran.lines
        );
        assert!(
            ran.lines.iter().any(
                |line| matches!(line, EventBody::EndState(e) if e.state == EndState::Confirmed)
            ),
            "{:#?}",
            ran.lines
        );
    }
}

/// FR-FNA-8: a control EOF while the setpoint read before a teardown `main.on` is out. The old
/// engine re-checked the revoked token when the read answered and returned an engine error
/// (`ContextMismatch`), so the host broke the run off without its ladder or end states. The
/// answer must give the refused action line (`effect_refused`, section 5.6), the rest of the
/// cleanup (`main.off`) and the end safing.
#[test]
fn a_control_loss_during_a_teardown_precondition_read_refuses_the_action_and_goes_on() {
    let text = "uses supply main\n\ntest Cleanup\n  main.set voltage=12V limit=2A\n  teardown\n    main.on\n    main.off\n";
    let (mut drive, started) = Drive::rehearsal(text);
    let mut lost = false;
    drive.before = Box::new(move |effect, now, _| match effect {
        Effect::Call { call, .. }
            if !lost
                && in_teardown(call.parts())
                && call.parts().cause == CallCause::Precondition =>
        {
            lost = true;
            vec![control_lost(now)]
        }
        _ => Vec::new(),
    });
    let ran = drive.run(started);
    assert_eq!(ran.end, Some(RunEnd::Interrupted));
    let refused = ran.lines.iter().position(|line| {
        matches!(line, EventBody::Action(a) if a.verb == name("on")
            && matches!(a.outcome, ActionOutcome::Refused(RefusalError::EffectRefused { .. })))
    });
    let off = ran.lines.iter().position(|line| {
        matches!(line, EventBody::Action(a) if a.verb == name("off")
            && a.outcome == ActionOutcome::Issued(hbs_record::LineOutcome::Done))
    });
    assert!(
        matches!((refused, off), (Some(r), Some(o)) if r < o),
        "{:#?}",
        ran.lines
    );
    assert!(!ran.calls.iter().any(|call| call.member == name("on")));
    assert!(
        ran.lines
            .iter()
            .any(|line| matches!(line, EventBody::EndState(_)))
    );
}

/// FR-FNA-24: a pause during a `wait until` while a watch keeps sampling. The old walk served
/// the `wait until` from the watch's waits, so the paused line read the device (and could time
/// out and end the pause). While paused, only the watch reads; the line goes on after Resume.
/// The run is a rehearsal session: its clock is real, so its watch samples through the pause. A
/// simulated run's pause stops its virtual clock and nothing reads (FX-HALTCLK, `fx_haltclk`);
/// this test ran on the simulator before that.
#[test]
fn a_paused_wait_until_does_not_read_while_the_watch_does() {
    let text = "uses supply main\n\ntest Wait\n  watch always main.voltage in 0V .. 20V\n  main.set voltage=12V limit=2A\n  wait until main.voltage == 12V +- 0.1V timeout 10s\n";
    // Line 6 is the `wait until`, line 4 the watch.
    let until_line = 6;
    let (mut drive, started) = Drive::rehearsal(text);
    let resumed = std::rc::Rc::new(std::cell::Cell::new(false));
    let answer_resumed = resumed.clone();
    drive.answer = Box::new(move |call, now| {
        (call.member == name("voltage")).then(|| {
            let until = call.step.as_ref().is_some_and(|s| s.line == until_line);
            let value = if until && !answer_resumed.get() {
                volts(0, 0)
            } else {
                volts(12, 0)
            };
            CallReply::Done {
                values: vec![observed(
                    "voltage",
                    Value::Quantity(value),
                    Origin::Measured,
                    now,
                )],
            }
        })
    });
    let mut until_reads = 0;
    let mut paused_watch_reads = 0;
    let mut asked = false;
    let flag = resumed.clone();
    let reads_while_paused = std::rc::Rc::new(std::cell::Cell::new(0_u32));
    let counter = reads_while_paused.clone();
    drive.before = Box::new(move |effect, now, lines| {
        let Effect::Call { call, .. } = effect else {
            // Pause at the wait between the `wait until` samples.
            if let Effect::WaitUntil { .. } = effect
                && until_reads >= 1
                && !asked
            {
                asked = true;
                return vec![control(SessionControl::Pause, now)];
            }
            return Vec::new();
        };
        let parts = call.parts();
        if parts.member != name("voltage") {
            return Vec::new();
        }
        let until = parts.step.as_ref().is_some_and(|s| s.line == until_line);
        if until {
            until_reads += 1;
        }
        if paused(lines) && !flag.get() {
            if until {
                counter.set(counter.get() + 1);
            } else {
                paused_watch_reads += 1;
                if paused_watch_reads == 3 {
                    flag.set(true);
                    return vec![control(SessionControl::Resume, now)];
                }
            }
        }
        Vec::new()
    });
    let ran = drive.run(started);
    assert!(
        resumed.get(),
        "the watch did not read while paused: {:#?}",
        ran.lines
    );
    assert_eq!(reads_while_paused.get(), 0, "{:#?}", ran.lines);
    assert_eq!(ran.end, Some(RunEnd::Completed), "{:#?}", ran.lines);
    assert!(
        ran.lines
            .iter()
            .any(|line| matches!(line, EventBody::Wait(w) if w.until_met))
    );
}

// ----- the end safing ladder (FR-FNA-6) -----

fn input(engine: &mut Engine, input: Input) -> Vec<Effect> {
    match engine.handle(input) {
        Ok(out) => out,
        Err(error) => panic!("input: {error:?}"),
    }
}

fn at(ms: u64) -> TimeSpan {
    TimeSpan {
        start: Nanos(ms * 1_000_000),
        end: Nanos(ms * 1_000_000),
    }
}

fn safed(device: &str, channel: &str, outcome: ExchangeOutcome, ms: u64) -> SafetyInput {
    let done = outcome == ExchangeOutcome::Done;
    SafetyInput::Safed {
        device: name(device),
        outcome,
        channels: vec![SessionSafeResult {
            endpoint: "out".into(),
            channel: channel.to_owned(),
            commanded: done.then_some(true),
            reason: None,
        }],
        at: at(ms),
    }
}

fn the_call(out: &[Effect]) -> CallParts {
    match out.iter().find_map(|e| match e {
        Effect::Call { call, .. } => Some(call.parts().clone()),
        _ => None,
    }) {
        Some(call) => call,
        None => panic!("no call: {out:?}"),
    }
}

fn wake_at(out: &[Effect]) -> Nanos {
    match out
        .iter()
        .filter_map(|e| match e {
            Effect::Safety(SafetyEffect::WakeAt { at }) => Some(*at),
            _ => None,
        })
        .min()
    {
        Some(at) => at,
        None => panic!("no wake: {out:?}"),
    }
}

fn end_states(lines: &[Effect]) -> Vec<EndState> {
    lines
        .iter()
        .filter_map(|e| match e {
            Effect::Record(EventBody::EndState(end)) => Some(end.state),
            _ => None,
        })
        .collect()
}

fn output_reply(word: &str, origin: Origin) -> CallReply {
    CallReply::Done {
        values: vec![hbs_engine::Observed {
            origin,
            ..field("output", Value::Word(name(word)))
        }],
    }
}

/// FR-FNA-6 (b): the confirm read answers `output == off` on a weak origin (a relay without a
/// readback: the read goes, its origin cannot confirm). The old ladder erased that end state,
/// ended the adapter and restarted it, and closed the channel unknown (exit 4) with the intent
/// left in the journal. The end state is commanded, the journal settles at commanded, and
/// the adapter is not ended.
#[test]
fn a_confirm_read_on_a_weak_origin_ends_commanded_without_the_ladder() {
    let ended = |out: &[Effect]| {
        out.iter()
            .any(|e| matches!(e, Effect::Safety(SafetyEffect::EndAdapter { .. })))
    };
    let mut engine = ready();
    let out = send(
        &mut engine,
        SafetyInput::Control {
            now: Nanos(0),
            control: SessionControl::Safety,
        },
    );
    assert!(!ended(&out));
    let out = send(&mut engine, safed("psu", "1", ExchangeOutcome::Done, 0));
    assert!(!ended(&out));
    let read = the_call(&out);
    assert_eq!(read.cause, CallCause::SafeConfirm);
    let out = input(
        &mut engine,
        Input::Reply {
            serial: read.serial,
            reply: output_reply("off", Origin::Commanded),
            at: at(0),
        },
    );
    assert_eq!(end_states(&out), [EndState::Commanded], "{out:?}");
    assert!(
        out.iter().any(|e| matches!(
            e,
            Effect::Safety(SafetyEffect::Journal {
                change: JournalChange::Settle(JournalSettlement::Commanded),
                ..
            })
        )),
        "{out:?}"
    );
    assert!(!ended(&out));
}

/// FR-FNA-6 (a): the confirm read answers `output == on` on the declared origin, the first
/// round and again after the safe-only restart. The old ladder erased the failure each time and
/// closed the channel unknown at T2. The read of the restarted round stands: `failed`.
#[test]
fn a_failed_confirm_read_climbs_the_ladder_once_and_stays_failed() {
    let mut engine = ready();
    send(
        &mut engine,
        SafetyInput::Control {
            now: Nanos(0),
            control: SessionControl::Safety,
        },
    );
    let out = send(&mut engine, safed("psu", "1", ExchangeOutcome::Done, 0));
    let read = the_call(&out);
    let out = input(
        &mut engine,
        Input::Reply {
            serial: read.serial,
            reply: output_reply("on", Origin::SetpointReadback),
            at: at(0),
        },
    );
    assert!(
        end_states(&out).is_empty(),
        "the first round climbs: {out:?}"
    );
    let now = wake_at(&out);
    let out = send(&mut engine, SafetyInput::Wake { now });
    assert!(
        out.iter()
            .any(|e| matches!(e, Effect::Safety(SafetyEffect::EndAdapter { .. })))
    );
    let out = send(
        &mut engine,
        SafetyInput::AdapterEnded {
            now,
            connection: name("c1"),
            outcome: ExchangeOutcome::Done,
        },
    );
    assert!(
        out.iter()
            .any(|e| matches!(e, Effect::Safety(SafetyEffect::RestartSafeOnly { .. })))
    );
    let out = send(
        &mut engine,
        SafetyInput::Restarted {
            now,
            connection: name("c1"),
            outcome: ExchangeOutcome::Done,
            devices: description().devices,
        },
    );
    let revision = out
        .iter()
        .find_map(|e| match e {
            Effect::Safety(SafetyEffect::StorePlan { revision, .. }) => Some(*revision),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no restored plan: {out:?}"));
    let out = send(
        &mut engine,
        SafetyInput::PlanStored {
            now,
            device: name("psu"),
            revision,
            outcome: ExchangeOutcome::Done,
        },
    );
    assert!(
        out.iter()
            .any(|e| matches!(e, Effect::Safety(SafetyEffect::Safe { .. }))),
        "{out:?}"
    );
    let ms = now.0 / 1_000_000;
    let out = send(&mut engine, safed("psu", "1", ExchangeOutcome::Done, ms));
    let read = the_call(&out);
    let out = input(
        &mut engine,
        Input::Reply {
            serial: read.serial,
            reply: output_reply("on", Origin::SetpointReadback),
            at: at(ms),
        },
    );
    assert_eq!(end_states(&out), [EndState::Failed], "{out:?}");
    assert!(
        out.iter()
            .any(|e| matches!(e, Effect::Finished(RunEnd::Interrupted))),
        "{out:?}"
    );
    assert!(!out.iter().any(|e| matches!(
        e,
        Effect::Safety(SafetyEffect::Journal {
            change: JournalChange::Settle(_),
            ..
        })
    )));
}

/// FR-FNA-6 (c): two devices on one connection; on the restarted round the first device's
/// safe request fails. The old ladder waited for T2 and closed both unknown: the second device
/// never got its safe request. It gets it, and only the failed device ends unknown.
#[test]
fn a_failed_safe_request_on_the_restarted_round_does_not_block_the_next_device() {
    let (mut engine, _) = super::interruption::opened_with(
        false,
        true,
        "uses supply main\nuses can bus\n\ntest Stream\n  main.off\n",
    );
    send(
        &mut engine,
        SafetyInput::Control {
            now: Nanos(0),
            control: SessionControl::Safety,
        },
    );
    let rejected = || ExchangeOutcome::AdapterRejected {
        detail: hbs_schema::Detail {
            kind: "fixture_rejected".to_owned(),
            text: None,
        },
    };
    let out = send(&mut engine, safed("psu", "1", rejected(), 0));
    let now = wake_at(&out);
    send(&mut engine, SafetyInput::Wake { now });
    send(
        &mut engine,
        SafetyInput::AdapterEnded {
            now,
            connection: name("c1"),
            outcome: ExchangeOutcome::Done,
        },
    );
    let mut devices = description().devices;
    let mut bus = devices[0].clone();
    bus.name = name("can_device");
    bus.roles = vec![OpenedRole {
        endpoint: "out".into(),
        role: name("bus"),
        channels: vec!["2".to_owned()],
        ratings: Vec::new(),
        groups: Vec::new(),
    }];
    bus.declared_groups.clear();
    devices.push(bus);
    let out = send(
        &mut engine,
        SafetyInput::Restarted {
            now,
            connection: name("c1"),
            outcome: ExchangeOutcome::Done,
            devices,
        },
    );
    let mut out = out;
    for device in ["psu", "can_device"] {
        let revision = out
            .iter()
            .find_map(|e| match e {
                Effect::Safety(SafetyEffect::StorePlan {
                    device: d,
                    revision,
                    ..
                }) if *d == name(device) => Some(*revision),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no restored plan of {device}"));
        let next = send(
            &mut engine,
            SafetyInput::PlanStored {
                now,
                device: name(device),
                revision,
                outcome: ExchangeOutcome::Done,
            },
        );
        out.extend(next);
    }
    assert!(out.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::Safe { device, .. }) if *device == name("psu"))), "{out:?}");
    let ms = now.0 / 1_000_000;
    let out = send(&mut engine, safed("psu", "1", rejected(), ms));
    assert!(
        out.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::Safe { device, .. }) if *device == name("can_device"))),
        "the next device of the connection gets its safe request: {out:?}"
    );
}

/// FR-FNA-7: a debugger role whose safe position is `halt` holds `power_on`, which
/// `power_off` releases and nothing confirms. The confirm read `state == halted` reads the
/// position only. The old end state was `confirmed`; the released power is only commanded.
#[test]
fn a_release_the_confirm_read_does_not_read_ends_commanded() {
    let text = "uses debugger probe\n\ntest Power\n  probe.power_on voltage=3.3V\n";
    let offered = &mut |role: &mut OpenedRole| {
        if role.role == name("probe") {
            role.groups.push(name("target_power"));
        }
    };
    let (drive, started) = Drive::simulated_opened(
        text,
        |dut| {
            for role in &mut dut.roles {
                if role.name == name("probe") {
                    role.safe = Some(Spanned {
                        value: name("halt"),
                        range: hbs_text::ByteRange { start: 0, end: 0 },
                    });
                    role.needs.push(name("target_power"));
                    role.feeds = Some(name("vbat"));
                }
            }
            dut.safe_order = Some(vec![name("probe")]);
        },
        offered,
    );
    let mut drive = drive;
    // The std twin does not model `target_power`: the port answers it as a device would. The
    // safe request halts the target and says so; the confirm read sees `halted`.
    drive.answer = Box::new(|call, now| match call.member.as_str() {
        "power_on" | "power_off" => Some(CallReply::Done { values: Vec::new() }),
        "state" => Some(CallReply::Done {
            values: vec![observed(
                "state",
                Value::Word(name("halted")),
                Origin::Measured,
                now,
            )],
        }),
        _ => None,
    });
    drive.safe = Box::new(|role, now| {
        Some(Input::SafeResult {
            sessions: Vec::new(),
            role: role.clone(),
            outcome: ExchangeOutcome::Done,
            channels: vec![SafeChannelResult {
                channel: "twin".to_owned(),
                commanded: Some(true),
            }],
            at: TimeSpan {
                start: now,
                end: now,
            },
        })
    });
    let ran = drive.run(started);
    assert!(
        ran.calls.iter().any(|call| call.member == name("power_on")),
        "{:#?}",
        ran.lines
    );
    let ends: Vec<_> = ran
        .lines
        .iter()
        .filter_map(|line| match line {
            EventBody::EndState(end) if end.role == name("probe") => Some(end.state),
            _ => None,
        })
        .collect();
    assert_eq!(ends, [EndState::Commanded], "{:#?}", ran.lines);
    assert!(
        ran.lines
            .iter()
            .any(|line| matches!(line, EventBody::Read(read)
        if read.cause == ReadCause::SafeConfirm))
    );
}
