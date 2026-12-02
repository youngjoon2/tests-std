//! Contract change P2-C (ADR 0059; `hbs_engine.md`, "계산 코드 명령"), the engine's part of a
//! computed code command, on the twin port with an injected clock: the call makes no device
//! call and its callbacks are refused while it goes on; its output is held against the
//! declaration with the dimension its arguments give; its value carries the inputs it rests on
//! (`from`, `computed_from`), resolved through a computed argument and copied with a name; a
//! weak input makes its condition inconclusive; a failure is the line's error with the pack's
//! reason. The adapter is this test: it answers each launch as the case says. Each test names
//! the old behaviour it catches.

use std::sync::Arc;

use hbs_bench::DutProfile;
use hbs_bench::fixtures::dut_profile;
use hbs_catalog::fixtures::parts_two_dimensions;
use hbs_catalog::{
    CodeDeclaration, CodeOutput, CodeOutputKind, CodeParameter, ManifestPart, PackPart, PackPlace,
    PackState, PinFit, Registry, RegistryParts,
};
use hbs_engine::command::{
    Answer, Callback, Effect as CommandEffect, Input as CommandInput, Launch,
};
use hbs_engine::{CallReply, Effect, Engine, Input, Observed, RunEnd};
use hbs_record::version5::ComputedInput;
use hbs_record::{EventBody, LetSource, LineValue, NodePhase};
use hbs_schema::fixtures::{digest, name, type_name};
use hbs_schema::{
    Detail, InconclusiveReason, Name, Nanos, Origin, Quantity, Spanned, TimeInterval, UnitTable,
    Value, Verdict,
};
use hbs_text::ByteRange;

use super::runnable;
use crate::harness::{Hooked, Port, Twin, config, observed, point, started};

fn token(text: &str) -> Spanned<String> {
    Spanned {
        value: text.to_owned(),
        range: ByteRange {
            start: 0,
            end: text.len(),
        },
    }
}

fn param(param: &str, word: &str) -> CodeParameter {
    CodeParameter {
        name: name(param),
        declared: token(word),
        range: None,
        default: None,
    }
}

/// The pack `alpha` of `alpha.fan@1` (enabled) and the pack `lab` with the computed command
/// `lab.diff@1`: `a: quantity`, `b: like:a`, one output `value` like `a`, `host_only`.
fn calc_registry() -> Registry {
    let pack = PackPart {
        place: PackPlace::Project,
        folder: "lab".to_owned(),
        manifest: Some(ManifestPart {
            csv_map: None,
            id: type_name("lab"),
            version: "1.0.0".to_owned(),
            license: "MIT".to_owned(),
            has_program_driver: false,
            code_commands: vec![CodeDeclaration {
                id: token("lab.diff@1"),
                roles: Vec::new(),
                params: vec![param("a", "quantity"), param("b", "like:a")],
                outputs: vec![CodeOutput {
                    name: name("value"),
                    kind: Some(CodeOutputKind::Like(Spanned {
                        value: name("a"),
                        range: ByteRange { start: 0, end: 1 },
                    })),
                    origin: Origin::Computed,
                    class: token("level"),
                }],
                effects: Vec::new(),
                host_only: true,
                source: "independent test declaration".into(),
            }],
            drivers: Vec::new(),
        }),
        state: PackState::Enabled,
        digest: Some(digest('e')),
        pin: PinFit::NotPinned,
        types: Vec::new(),
        groups: Vec::new(),
        problems: Vec::new(),
    };
    let Some(mut alpha) = parts_two_dimensions().packs.into_iter().next() else {
        panic!("the fixture has the pack alpha");
    };
    alpha.state = PackState::Enabled;
    let registry = Registry::build(
        RegistryParts {
            packs: vec![alpha, pack],
            vendor: Vec::new(),
            type_pins: Vec::new(),
            unmatched_pins: Vec::new(),
            not_read: Vec::new(),
            problems: Vec::new(),
        },
        UnitTable::product(),
    );
    assert_eq!(registry.problems(), []);
    registry
}

/// A profile with the one role `fan` of `alpha.fan`.
fn fan_profile() -> DutProfile {
    dut_profile(
        name("fans"),
        Vec::new(),
        vec![hbs_bench::fixtures::role(
            name("fan"),
            type_name("alpha.fan"),
            Vec::new(),
        )],
    )
}

fn rpm(registry: &Registry, value: &str) -> Value {
    let Some(unit) = registry.units().lookup("rpm").cloned() else {
        panic!("the registry holds rpm");
    };
    match hbs_schema::Decimal::parse(value) {
        Ok(number) => Value::Quantity(Quantity {
            value: number,
            unit,
        }),
        Err(error) => panic!("{value} is a decimal: {error:?}"),
    }
}

/// How the adapter answers a launch at an instant.
type Reply = Box<dyn FnMut(&Launch, Nanos) -> CallReply>;

/// What a `let` line held: its name, source, origin, inputs, and whether it has evidence or a
/// clock.
type LetSeen<'a> = (
    Name,
    &'a LetSource,
    Option<Origin>,
    Option<Vec<ComputedInput>>,
    bool,
);

/// What the adapter does with a launch: answer it with this reply, after sending these
/// callbacks first (each answered by the engine before the next).
struct Adapter {
    callbacks: Vec<Callback>,
    reply: Reply,
}

/// What one run gave: the record lines, the device calls the guard let out, the engine's
/// answers to the callbacks, and how it ended.
struct Ran {
    lines: Vec<EventBody>,
    calls: usize,
    answers: Vec<Answer>,
    end: RunEnd,
}

/// Runs `text` on the fan's profile; the fan's `speed` reads `speed_origin`'s 1200 rpm, each
/// launch is answered as `adapter` says.
fn run(text: &str, speed_origin: Origin, adapter: Adapter) -> Ran {
    let registry = calc_registry();
    let speed = rpm(&registry, "1200");
    drive(
        text,
        registry,
        fan_profile(),
        "fan",
        ("speed", speed, speed_origin),
        adapter,
    )
}

/// Runs `text` on `dut` with `registry`, the one role `role` opened; every read of it answers
/// the field `reading` (name, value, origin), each launch is answered as `adapter` says.
fn drive(
    text: &str,
    registry: Registry,
    dut: DutProfile,
    role: &str,
    reading: (&'static str, Value, Origin),
    mut adapter: Adapter,
) -> Ran {
    let plan = runnable(&[text], &registry, &dut);
    let mut engine = match Engine::new(
        plan,
        Arc::new(registry.clone()),
        Arc::new(dut.clone()),
        config(),
    ) {
        Ok(engine) => engine,
        Err(error) => panic!("the engine does not take the plan: {error:?}"),
    };
    let (field, value, origin) = reading;
    let mut port = Twin::new(&registry, &dut, None).on_call(move |call, now| {
        Hooked::Instead(Input::Reply {
            serial: call.serial,
            reply: CallReply::Done {
                values: vec![observed(field, value.clone(), origin, now)],
            },
            at: point(now),
        })
    });
    let mut input = started(&[role]);
    let now = Nanos(0);
    let mut ran = Ran {
        lines: Vec::new(),
        calls: 0,
        answers: Vec::new(),
        end: RunEnd::Completed,
    };
    let mut pending: Vec<Callback> = Vec::new();
    let mut launched: Option<Launch> = None;
    let mut ticket = 0;
    for _ in 0..200 {
        let effects = match engine.handle(input) {
            Ok(effects) => effects,
            Err(error) => panic!("the engine refused an input: {error:?}"),
        };
        let mut waiting = None;
        for effect in effects {
            match effect {
                Effect::Record(body) => ran.lines.push(body),
                other => waiting = Some(other),
            }
        }
        let next_of = |pending: &mut Vec<Callback>,
                       ticket: &mut u64,
                       launch: &Launch,
                       adapter: &mut Adapter| {
            if pending.is_empty() {
                Input::Command(Box::new(CommandInput::Finished {
                    invocation: launch.invocation,
                    reply: (adapter.reply)(launch, now),
                    now,
                }))
            } else {
                *ticket += 1;
                Input::Command(Box::new(CommandInput::Callback {
                    invocation: launch.invocation,
                    ticket: *ticket,
                    body: pending.remove(0),
                    now,
                }))
            }
        };
        input = match waiting {
            Some(Effect::Call { call, .. }) => {
                ran.calls += 1;
                port.call(&call.into_parts(), now)
            }
            Some(Effect::StoreSafePlan {
                role,
                revision,
                entries,
            }) => port.store(&role, revision, &entries, now),
            Some(Effect::Safe { role }) => port.safe(&role, now),
            Some(Effect::WaitUntil { at }) => port.wait(at, now),
            Some(Effect::Command(effect)) => match *effect {
                CommandEffect::Launch(launch) => {
                    pending = adapter.callbacks.clone();
                    let next = next_of(&mut pending, &mut ticket, &launch, &mut adapter);
                    launched = Some(launch);
                    next
                }
                CommandEffect::Answer { answer, .. } => {
                    ran.answers.push(answer);
                    let Some(launch) = &launched else {
                        panic!("an answer without a launch");
                    };
                    next_of(&mut pending, &mut ticket, launch, &mut adapter)
                }
                other => panic!("the adapter does not expect {other:?}"),
            },
            Some(Effect::Finished(end)) => {
                ran.end = end;
                return ran;
            }
            other => panic!("the run does not expect {other:?}"),
        };
    }
    panic!("the run did not end");
}

/// The computed answer of the launch: `a − b` of two rpm arguments, stamped as the host stamps
/// a computed output (the engine's instant, the run's clock), with `origin`.
fn difference(origin: Origin) -> Reply {
    Box::new(move |launch, now| {
        let quantity = |arg: &str| match launch.args.iter().find(|(n, _)| n.as_str() == arg) {
            Some((_, Value::Quantity(q))) => q.clone(),
            other => panic!("{arg}: {other:?}"),
        };
        let (a, b) = (quantity("a"), quantity("b"));
        assert_eq!(a.unit, b.unit, "the cases write both in one unit");
        let Ok(number) = a.value.checked_sub(&b.value) else {
            panic!("a difference of two small numbers");
        };
        CallReply::Done {
            values: vec![Observed {
                name: name("value"),
                value: Value::Quantity(Quantity {
                    value: number,
                    unit: a.unit,
                }),
                origin,
                t: TimeInterval {
                    earliest: None,
                    latest: now,
                },
                clock: hbs_schema::ClockName::Virtual,
            }],
        }
    })
}

fn input(arg: &str, origin: Origin) -> ComputedInput {
    ComputedInput {
        arg: name(arg),
        origin,
        not_known: false,
    }
}

fn verdicts(lines: &[EventBody]) -> Vec<&hbs_record::VerdictEvent> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Verdict(verdict) => Some(verdict),
            _ => None,
        })
        .collect()
}

const TEST: &str = "uses alpha.fan fan\n\ntest Calc\n  let s = fan.speed\n  let d = call lab.diff a=$s b=1000rpm\n  expect $d <= 300 rpm\n  let e = call lab.diff a=$d b=$s\n  let w = $e\n  expect call lab.diff a=$s b=1000rpm <= 300 rpm\n";

/// A measured input: the result line, the `let`, the verdict on the name and the verdict on
/// the call's output carry the origin `computed` and its input (`a` measured; `b` is written,
/// so it has none); the result's instant is the engine's; the `let` and the verdicts have no
/// device time; the verdict passes with one sample. A computed argument is resolved to what it
/// rests on (`e`: `a` from `d`'s `a`, `b` from `s`), and a copy keeps it. No device call is made
/// for the command. The slips: a computed value recorded as measured (the old ceiling rule
/// refused it), inputs lost or not resolved, a device time on a computed `let`.
#[test]
fn a_computed_value_carries_what_it_rests_on() {
    let ran = run(
        TEST,
        Origin::Measured,
        Adapter {
            callbacks: Vec::new(),
            reply: difference(Origin::Computed),
        },
    );
    assert_eq!(ran.end, RunEnd::Completed);
    assert_eq!(
        ran.calls, 1,
        "one read of fan.speed, no call for the command"
    );
    let measured_a = vec![input("a", Origin::Measured)];
    let results: Vec<(String, Option<Vec<ComputedInput>>)> = ran
        .lines
        .iter()
        .filter_map(|line| match line {
            EventBody::CommandValue(value) => {
                assert_eq!(value.origin, Some(Origin::Computed));
                Some((value.label.clone(), value.from.clone()))
            }
            _ => None,
        })
        .collect();
    let both = vec![input("a", Origin::Measured), input("b", Origin::Measured)];
    assert_eq!(
        results,
        [
            ("value".to_owned(), Some(measured_a.clone())),
            ("value".to_owned(), Some(both.clone())),
            ("value".to_owned(), Some(measured_a.clone())),
        ]
    );
    let lets: Vec<LetSeen<'_>> = ran
        .lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Let(binding) => Some((
                binding.name.clone(),
                &binding.source,
                binding.origin,
                binding.computed_from.clone(),
                binding.evidence.is_some() || binding.clock.is_some(),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(lets.len(), 4, "{lets:?}");
    assert_eq!(
        (&lets[0].0, lets[0].2, &lets[0].3, lets[0].4),
        (&name("s"), Some(Origin::Measured), &None, true)
    );
    assert_eq!(
        (&lets[1].0, lets[1].2, &lets[1].3, lets[1].4),
        (
            &name("d"),
            Some(Origin::Computed),
            &Some(measured_a.clone()),
            false
        )
    );
    assert_eq!(
        (&lets[2].0, &lets[2].3, lets[2].4),
        (&name("e"), &Some(both.clone()), false)
    );
    assert_eq!(
        (&lets[3].0, lets[3].1, lets[3].2, &lets[3].3, lets[3].4),
        (
            &name("w"),
            &LetSource::From(name("e")),
            Some(Origin::Computed),
            &Some(both),
            false
        )
    );
    let judged = verdicts(&ran.lines);
    assert_eq!(judged.len(), 2);
    for verdict in judged {
        assert_eq!(verdict.verdict, Verdict::Pass);
        assert_eq!(verdict.origin, Some(Origin::Computed));
        assert_eq!(verdict.computed_from, Some(measured_a.clone()));
        assert_eq!(verdict.samples, 1);
        assert_eq!(
            (verdict.window, verdict.evidence, verdict.clock),
            (None, None, None)
        );
        assert_eq!(
            verdict.value,
            Some(LineValue::from(rpm(&calc_registry(), "200")))
        );
    }
}

/// An input of the origin `commanded_unconfirmed` makes the condition on the computed value
/// neither true nor false: 판정 불가(약한 근거), no value, the origin `computed` with its input.
/// The slips: a computed value judged on a weak ground (its own label is not weak), the weak
/// input dropped from the line.
#[test]
fn a_weak_input_makes_the_computed_condition_inconclusive() {
    let ran = run(
        TEST,
        Origin::CommandedUnconfirmed,
        Adapter {
            callbacks: Vec::new(),
            reply: difference(Origin::Computed),
        },
    );
    let weak = vec![input("a", Origin::CommandedUnconfirmed)];
    let judged = verdicts(&ran.lines);
    assert_eq!(judged.len(), 2);
    for verdict in judged {
        assert_eq!(
            verdict.verdict,
            Verdict::Inconclusive(InconclusiveReason::WeakOrigin)
        );
        assert_eq!(verdict.value, None);
        assert_eq!(verdict.origin, Some(Origin::Computed));
        assert_eq!(verdict.computed_from, Some(weak.clone()));
    }
}

/// Every callback of a computed command (a read of a role, a wait, a note) is refused before the
/// guard, the virtual clock does not move for it, no device call goes out, and the call goes on
/// to its result. The slips: a computed command that reaches a device through a callback, a
/// wait that moves the clock, a refusal that ends the call.
#[test]
fn the_callbacks_of_a_computed_command_are_refused_and_the_call_goes_on() {
    let text = "uses alpha.fan fan\n\ntest Calc\n  let d = call lab.diff a=1200rpm b=1000rpm\n  expect $d <= 300 rpm\n";
    let ran = run(
        text,
        Origin::Measured,
        Adapter {
            callbacks: vec![
                Callback::Invoke {
                    formal: name("fan"),
                    member: name("speed"),
                    args: Vec::new(),
                },
                Callback::Wait {
                    duration: Nanos(5_000_000),
                },
                Callback::Record {
                    label: "note".to_owned(),
                    value: Value::Int(1),
                },
            ],
            reply: difference(Origin::Computed),
        },
    );
    assert_eq!(ran.calls, 0);
    assert_eq!(ran.answers.len(), 3);
    // The refusal the host writes with the contract's word (`computed_command`), not a plain
    // `rejected` (review F6).
    for answer in &ran.answers {
        assert_eq!(*answer, Answer::RefusedComputed);
    }
    assert!(
        !ran.lines
            .iter()
            .any(|line| matches!(line, EventBody::CommandValue(value) if value.label == "note")),
        "the note of a refused callback is no line"
    );
    let judged = verdicts(&ran.lines);
    assert_eq!(judged.len(), 1);
    assert_eq!(judged[0].verdict, Verdict::Pass);
    // A planned value only: the result rests on no input with an origin.
    assert_eq!(judged[0].computed_from, Some(Vec::new()));
}

/// An output that differs from the declaration is a result not understood and its line an
/// error: a value of the origin `measured` where `computed` is declared, a value of another
/// dimension than `a` got. The slips: a computed declaration that takes a measured value (a
/// value claimed of a device), a `like` output of any dimension.
#[test]
fn an_output_other_than_declared_is_not_understood() {
    let volts = |_: &Launch, now: Nanos| CallReply::Done {
        values: vec![observed(
            "value",
            Value::Quantity(hbs_schema::fixtures::volts(2, 0)),
            Origin::Computed,
            now,
        )],
    };
    let replies: [Reply; 2] = [difference(Origin::Measured), Box::new(volts)];
    for reply in replies {
        let ran = run(
            "uses alpha.fan fan\n\ntest Calc\n  expect call lab.diff a=1200rpm b=1000rpm <= 300 rpm\n",
            Origin::Measured,
            Adapter {
                callbacks: Vec::new(),
                reply,
            },
        );
        let errors: Vec<&Detail> = ran
            .lines
            .iter()
            .filter_map(|line| match line {
                EventBody::NodeError(error) => Some(&error.cause),
                _ => None,
            })
            .collect();
        assert_eq!(errors.len(), 1, "{:?}", ran.lines);
        assert_eq!(errors[0].kind, "not_understood");
        assert!(
            !ran.lines
                .iter()
                .any(|line| matches!(line, EventBody::CommandValue(_)))
        );
        assert_eq!(verdicts(&ran.lines)[0].verdict, Verdict::Error);
    }
}

/// A failed computation is the line's error with the pack's reason as its text (the kind its
/// outcome), its `let` holds no value, nothing is made up for it, and the check after it is not
/// evaluated for that earlier error. The slips: a failure recorded as a zero or an empty value,
/// the reason lost.
#[test]
fn a_failed_computation_is_the_lines_error_with_its_reason() {
    let ran = run(
        "uses alpha.fan fan\n\ntest Calc\n  let d = call lab.diff a=1200rpm b=1000rpm\n  expect $d <= 300 rpm\n",
        Origin::Measured,
        Adapter {
            callbacks: Vec::new(),
            reply: Box::new(|_, _| CallReply::Failed {
                detail: Detail {
                    kind: "failed".to_owned(),
                    text: Some("division_by_zero".to_owned()),
                },
            }),
        },
    );
    let errors: Vec<_> = ran
        .lines
        .iter()
        .filter_map(|line| match line {
            EventBody::NodeError(error) => Some(error),
            _ => None,
        })
        .collect();
    assert_eq!(errors.len(), 1, "{:?}", ran.lines);
    assert_eq!(errors[0].phase, NodePhase::Command);
    assert_eq!(
        errors[0].cause,
        Detail {
            kind: "failed".to_owned(),
            text: Some("division_by_zero".to_owned()),
        }
    );
    assert!(
        !ran.lines
            .iter()
            .any(|line| matches!(line, EventBody::Let(_) | EventBody::CommandValue(_)))
    );
    assert_eq!(
        verdicts(&ran.lines)[0].verdict,
        Verdict::NotEvaluated(hbs_schema::NotEvaluatedReason::EarlierError)
    );
}

/// A computed value held against an operand that rests on a weak input: the line is
/// inconclusive for that operand, with the weak input's origin and no inputs of its own (the
/// origin `computed` stands nowhere without its inputs, record version 5's rule 4). The slips: the
/// operand's `computed` origin written without its inputs (a line the fold refuses), a judgement
/// on a weak ground.
#[test]
fn a_weak_computed_operand_makes_the_line_inconclusive_with_its_weak_origin() {
    let text = "uses alpha.fan fan\n\ntest Calc\n  let s = fan.speed\n  let d = call lab.diff a=$s b=1000rpm\n  let k = call lab.diff a=1200rpm b=1000rpm\n  expect $k <= $d\n";
    let ran = run(
        text,
        Origin::CommandedUnconfirmed,
        Adapter {
            callbacks: Vec::new(),
            reply: difference(Origin::Computed),
        },
    );
    let judged = verdicts(&ran.lines);
    assert_eq!(judged.len(), 1);
    assert_eq!(
        judged[0].verdict,
        Verdict::Inconclusive(InconclusiveReason::WeakOrigin)
    );
    assert_eq!(judged[0].origin, Some(Origin::CommandedUnconfirmed));
    assert_eq!(judged[0].computed_from, None);
    assert_eq!(judged[0].value, None);
}

/// The type file of the hand-made type `lab.door@1`: one level `state` of three words whose
/// `unknown` the field declares "not known" (L5), read back from what was set.
const DOOR: &str = "type = \"lab.door@1\"
per_channel = false
safe = \"none\"

[reading.state]
class = \"level\"
values = [\"open\", \"shut\", \"unknown\"]
not_known = [\"unknown\"]
origin = \"setpoint_readback\"
poll_period = \"100 ms\"

[twin]
";

/// The pack `lab` with the type `lab.door@1` ([`DOOR`]) and the computed command
/// `lab.pick@1`: one argument `state` of the door's three words, one integer output `value`.
fn door_registry() -> Registry {
    use hbs_schema::fixtures::{TreeBuilder, TreeItem};
    let text = TreeItem::text;
    let tree = TreeBuilder::new("door", DOOR)
        .pair("type", text("lab.door@1"))
        .pair("per_channel", TreeItem::boolean(false))
        .pair("safe", text("none"))
        .header(&["reading", "state"])
        .pair("class", text("level"))
        .pair(
            "values",
            TreeItem::array(vec![text("open"), text("shut"), text("unknown")]),
        )
        .pair("not_known", TreeItem::array(vec![text("unknown")]))
        .pair("origin", text("setpoint_readback"))
        .pair("poll_period", text("100 ms"))
        .header(&["twin"])
        .finish();
    let pack = PackPart {
        place: PackPlace::Project,
        folder: "lab".to_owned(),
        manifest: Some(ManifestPart {
            csv_map: None,
            id: type_name("lab"),
            version: "1.0.0".to_owned(),
            license: "MIT".to_owned(),
            has_program_driver: false,
            code_commands: vec![CodeDeclaration {
                id: token("lab.pick@1"),
                roles: Vec::new(),
                params: vec![param("state", "(open|shut|unknown)")],
                outputs: vec![CodeOutput {
                    name: name("value"),
                    kind: Some(CodeOutputKind::Type(token("int"))),
                    origin: Origin::Computed,
                    class: token("level"),
                }],
                effects: Vec::new(),
                host_only: true,
                source: "independent test declaration".into(),
            }],
            drivers: Vec::new(),
        }),
        state: PackState::Enabled,
        digest: Some(digest('e')),
        pin: PinFit::NotPinned,
        types: vec![hbs_catalog::TypeFilePart {
            file: "types/door.type.toml".to_owned(),
            digest: digest('f'),
            tree,
            text: DOOR.to_owned(),
        }],
        groups: Vec::new(),
        problems: Vec::new(),
    };
    let registry = Registry::build(
        RegistryParts {
            packs: vec![pack],
            vendor: Vec::new(),
            type_pins: Vec::new(),
            unmatched_pins: Vec::new(),
            not_read: Vec::new(),
            problems: Vec::new(),
        },
        UnitTable::product(),
    );
    assert_eq!(registry.problems(), []);
    registry
}

/// The door's `state` read as `word` (its declared origin), and `lab.pick` answering 1 for any
/// word, on the test that holds the computed value and the word itself against conditions.
fn door_run(word: &str) -> Ran {
    let dut = dut_profile(
        name("doors"),
        Vec::new(),
        vec![hbs_bench::fixtures::role(
            name("door"),
            type_name("lab.door"),
            Vec::new(),
        )],
    );
    let one = |_: &Launch, now: Nanos| CallReply::Done {
        values: vec![Observed {
            name: name("value"),
            value: Value::Int(1),
            origin: Origin::Computed,
            t: TimeInterval {
                earliest: None,
                latest: now,
            },
            clock: hbs_schema::ClockName::Virtual,
        }],
    };
    drive(
        "uses lab.door door\n\ntest Door\n  let s = door.state\n  let n = call lab.pick state=$s\n  expect $n == 1\n  expect call lab.pick state=$s == 1\n  expect $s == open\n",
        door_registry(),
        dut,
        "door",
        ("state", Value::Word(name(word)), Origin::SetpointReadback),
        Adapter {
            callbacks: Vec::new(),
            reply: Box::new(one),
        },
    )
}

/// L5 through a computation (review F1, judgment J132 4): a word its field declares "not known"
/// given to a computed command makes a condition on the computed value 판정 불가(약한 근거), as
/// the condition on the word itself is, though the pack answered a value that holds; the inputs
/// of the result, the `let` and the verdicts say so (`not_known`), with the word's own origin.
/// A word that is known passes all three, its inputs plain. The slips: the weakness of the word
/// lost at the call (a pass on a value that rests on "not known"), the inputs silent about it.
#[test]
fn a_not_known_word_makes_the_computed_condition_inconclusive() {
    let weak = Verdict::Inconclusive(InconclusiveReason::WeakOrigin);
    let unknown = door_run("unknown");
    let ground = Some(vec![ComputedInput {
        arg: name("state"),
        origin: Origin::SetpointReadback,
        not_known: true,
    }]);
    let judged = verdicts(&unknown.lines);
    assert_eq!(
        judged
            .iter()
            .map(|verdict| verdict.verdict)
            .collect::<Vec<_>>(),
        [weak, weak, weak],
        "{judged:#?}"
    );
    for verdict in &judged[..2] {
        assert_eq!(verdict.origin, Some(Origin::Computed));
        assert_eq!(verdict.computed_from, ground);
        assert_eq!(verdict.value, None);
    }
    assert_eq!(judged[2].origin, Some(Origin::SetpointReadback));
    let results: Vec<_> = unknown
        .lines
        .iter()
        .filter_map(|line| match line {
            EventBody::CommandValue(value) => Some(value.from.clone()),
            EventBody::Let(binding) if binding.name == name("n") => {
                Some(binding.computed_from.clone())
            }
            _ => None,
        })
        .collect();
    assert_eq!(results.len(), 3, "{results:#?}");
    assert!(results.iter().all(|from| *from == ground), "{results:#?}");

    let open = door_run("open");
    let judged = verdicts(&open.lines);
    assert_eq!(
        judged
            .iter()
            .map(|verdict| verdict.verdict)
            .collect::<Vec<_>>(),
        [Verdict::Pass, Verdict::Pass, Verdict::Pass],
        "{judged:#?}"
    );
    assert_eq!(
        judged[0].computed_from,
        Some(vec![input("state", Origin::SetpointReadback)])
    );
}
