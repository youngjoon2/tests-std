//! Package FX-ENG3 (FR judgment 96): what the engine starts a run on, the derived readings it
//! now reads, and the `host_only` code commands of a simulated session.
//!
//! - FR-ALL-06 (판단 2): the fit looks at the parts the run applies only. A test the selection
//!   left out holds nothing that stops the chosen ones.
//! - FR-ALL-07 (판단 3): a derived reading (`console.number`) is judged on the numbers its
//!   extractor (`hbs_catalog::extract`) takes out of the items of `uart.line`, with their unit
//!   and origin; a line whose value cannot be read is no value, and a window that ends without
//!   one fails with that line's text.
//! - FR-FNA-16 (D-8): a code command declared `host_only` runs in a simulated session; its
//!   device callbacks go out as guarded calls. Any other code command cannot start there.
//!
//! Each case runs on the twin port of `ecu_a` (or of a profile with a fan for the code command)
//! with the stream messages it scripts. Each test names the old behaviour it catches.

use std::sync::Arc;

use hbs_bench::DutProfile;
use hbs_bench::fixtures::dut_profile;
use hbs_catalog::fixtures::parts_two_dimensions;
use hbs_catalog::{
    CodeDeclaration, CodeOutput, ManifestPart, PackPart, PackPlace, PackState, PinFit, Registry,
    RegistryParts,
};
use hbs_engine::command::{Answer, Callback, Effect as CommandEffect, Input as CommandInput};
use hbs_engine::{
    CallReply, Effect, Engine, EngineError, Input, RunEnd, UnsupportedCause, roles_to_open,
};
use hbs_record::EventBody;
use hbs_schema::fixtures::{digest, name, type_name};
use hbs_schema::{EffectClass, Nanos, Origin, Quantity, Spanned, UnitTable, Value};
use hbs_text::ByteRange;

use super::streams::{
    On, console_with_a_number_field, cue, expect_within, line, message, reached, script, through,
};
use super::{Case, answer, assert_lines, between, describe, runnable};
use crate::harness::{Hooked, Port, Twin, config, observed, point, started};

/// The lines of the test, from its `enter` to its `leave`.
fn test_lines(case: Case) -> Vec<String> {
    between(&case.lines(), "enter test", "leave test")
}

/// The lines that start with `start`.
fn starting<'l>(lines: &'l [String], start: &str) -> Vec<&'l str> {
    lines
        .iter()
        .filter(|line| line.starts_with(start))
        .map(String::as_str)
        .collect()
}

/// Two tests of one file: `Banner` (index 0) and `Number`, which observes the derived reading
/// of [`console_with_a_number_field`] that this engine does not run.
const TWO_TESTS: &str = "uses console uart\n\ntest Banner\n  uart.send_line text=\"go\"\n    within 1 s\n      expect uart.line contains \"BOOT OK\"\n\ntest Number\n  uart.send_line text=\"go\"\n    within 1 s\n      expect uart.number contains \"V\"\n";

/// FR-ALL-06: the engine starts a run of the tests the selection chose and does not look at
/// the one it left out: `Engine::new` and `roles_to_open` take the plan, and the chosen test
/// has its verdict. With the other test chosen, the same plan is this engine's
/// `Unsupported` before anything is opened. Catches: the fit over every test of the plan (the
/// old answer: `Unsupported` for a test that was not chosen, no verdict, exit 4).
#[test]
fn a_test_the_selection_left_out_does_not_stop_the_chosen_one() {
    let registry = console_with_a_number_field();
    let dut = hbs_bench::fixtures::dut_ecu_a();
    let chosen = |selected: Vec<usize>| match runnable(&[TWO_TESTS], &registry, &dut)
        .with_selected(selected)
    {
        Ok(plan) => plan,
        Err(_) => panic!("the selection is one of the plan"),
    };
    assert!(roles_to_open(&chosen(vec![0]), &registry, &dut).is_ok());
    assert_eq!(
        answer(chosen(vec![0]), registry.clone(), dut.clone()),
        Ok(())
    );
    assert_eq!(
        answer(chosen(vec![1]), registry.clone(), dut.clone()),
        Err(EngineError::Unsupported {
            role: name("uart"),
            member: name("number"),
            cause: UnsupportedCause::DerivedReading,
        })
    );
    let mut case = Case::ecu(&[TWO_TESTS])
        .selected(vec![0])
        .feed(script(vec![cue(
            On::Wait(1000),
            vec![message(1, 1, 300, vec![line("BOOT OK", 300)], through(300))],
            reached(300),
        )]));
    case.registry = registry;
    let lines = case.lines();
    let verdicts = starting(&lines, "verdict");
    assert_eq!(verdicts.len(), 1, "{lines:#?}");
    assert!(verdicts[0].contains(" pass "), "{lines:#?}");
    assert!(
        !lines.iter().any(|line| line.contains("Number")),
        "the test left out is not in the record: {lines:#?}"
    );
}

/// The lines of the test written short, and the origins of its verdict lines, in order.
fn judged(case: Case) -> (Vec<String>, Vec<Option<Origin>>) {
    let ran = case.run();
    let lines: Vec<String> = ran.lines.iter().map(describe).collect();
    let origins = ran
        .lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Verdict(verdict) => Some(verdict.origin),
            _ => None,
        })
        .collect();
    (between(&lines, "enter test", "leave test"), origins)
}

/// FR-ALL-07: `expect uart.number pattern="VBAT={} mV" unit=mV in 3 V .. 3.6 V` subscribes the
/// reading the derived one is computed from (`uart.line`), skips a line that is not about it,
/// and passes on the number the pattern finds, in the unit given, with the line's origin and
/// instant; the next node starts then. A number outside the range is no match: the window
/// ends in a fail with complete coverage and no value. Catches: the derived reading refused as
/// this engine's limit (the old answer), a subscription of `uart.number` (the twin refuses
/// it), a number read from a line that is not about the reading (`1` of `1.2.3`), the value
/// converted out of its unit, a line that is not about the reading counted as a sample.
#[test]
fn a_derived_reading_is_judged_on_the_number_its_pattern_finds() {
    let text = expect_within(
        "1 s",
        "expect uart.number pattern=\"VBAT={} mV\" unit=mV in 3 V .. 3.6 V",
    );
    let (lines, origins) = judged(Case::ecu(&[&text]).feed(script(vec![cue(
        On::Wait(1000),
        vec![
            message(1, 1, 100, vec![line("boot 1.2.3 ok", 100)], through(100)),
            message(1, 2, 300, vec![line("VBAT=3300 mV", 300)], through(300)),
        ],
        reached(300),
    )])));
    assert_lines(
        &lines,
        &[
            "enter test file/test:1 Stream @0",
            "subscribe s1 uart.line done",
            "mark s1 file/test:1 done seq=0 @0",
            "action uart.send_line(text=\"go\") file/test:1 done @0",
            "event s1 seq=1 @100 [text=\"boot 1.2.3 ok\"] through=100",
            "event s1 seq=2 @300 [text=\"VBAT=3300 mV\"] through=300",
            "verdict expect file/test:1 pass [0,1000] 3300 mV samples=1 through=300",
            "action uart.send_line(text=\"next\") file/test:1 done @300",
            "leave test file/test:1 ran_to_end @300",
        ],
    );
    assert_eq!(origins, [Some(Origin::Measured)]);

    let (lines, origins) = judged(Case::ecu(&[&text]).feed(script(vec![cue(
        On::Wait(1000),
        vec![message(
            1,
            1,
            300,
            vec![line("VBAT=5000 mV", 300)],
            through(1000),
        )],
        reached(1000),
    )])));
    assert_eq!(
        starting(&lines, "verdict"),
        ["verdict expect file/test:1 fail [0,1000] samples=1 through=1000"]
    );
    assert_eq!(origins, [None]);
}

/// The lines of a run whose console says `text` at 300 ms, its watermark at 1 s.
fn says(text: &'static str) -> impl FnMut(&crate::harness::Asked, Nanos) -> crate::harness::Feed {
    script(vec![cue(
        On::Wait(1000),
        vec![message(1, 1, 300, vec![line(text, 300)], through(1000))],
        reached(1000),
    )])
}

/// FR-ALL-07 (판단 3): a line about the reading whose value the extractor cannot read is no
/// value. A window `expect` that ends without one fails, and its verdict line holds that
/// line's text as what it observed, with its origin; a `let` in the window fails the same way,
/// with no `let` line, and the line that reads its name is not evaluated. With a number the
/// `let` line holds it and the line that reads it judges it. Nothing is read as 0 or as a
/// pass. Catches: an unread line taken as 0 (a pass of `in -1 V .. 1 V`), a fail without the
/// text that made it, a `let` given a value it did not read.
#[test]
fn a_line_whose_number_cannot_be_read_fails_with_its_text() {
    let text = expect_within(
        "1 s",
        "expect uart.number pattern=\"VBAT={} mV\" unit=mV in -1 V .. 1 V",
    );
    let (lines, origins) = judged(Case::ecu(&[&text]).feed(says("VBAT=?? mV")));
    assert_eq!(
        starting(&lines, "verdict"),
        ["verdict expect file/test:1 fail [0,1000] \"VBAT=?? mV\" samples=0 through=1000"]
    );
    assert_eq!(origins, [Some(Origin::Measured)]);

    let text = "uses console uart

test Stream
  uart.send_line text=\"adc?\"
    within 1 s
      let v = uart.number pattern=\"VBAT={} mV\" unit=mV
  expect $v in 3 V .. 3.6 V
";
    let (lines, _) = judged(Case::ecu(&[text]).feed(says("VBAT=?? mV")));
    let verdicts = starting(&lines, "verdict");
    assert_eq!(verdicts.len(), 2, "{lines:#?}");
    assert!(
        verdicts[0].starts_with("verdict let ")
            && verdicts[0].contains(" fail ")
            && verdicts[0].contains("\"VBAT=?? mV\""),
        "{lines:#?}"
    );
    assert!(verdicts[1].contains("not_evaluated"), "{lines:#?}");
    assert!(starting(&lines, "let ").is_empty(), "{lines:#?}");

    let (lines, _) = judged(Case::ecu(&[text]).feed(says("VBAT=3300 mV")));
    let lets = starting(&lines, "let ");
    assert_eq!(lets.len(), 1, "{lines:#?}");
    assert!(
        lets[0].contains("uart.number") && lets[0].contains("3300 mV"),
        "{lines:#?}"
    );
    let verdicts = starting(&lines, "verdict");
    assert!(
        verdicts.len() == 1 && verdicts[0].contains(" pass ") && verdicts[0].contains("3300 mV"),
        "{lines:#?}"
    );
}

/// FR-ALL-07: `never` and `watch never` on a derived reading judge the numbers too: a line that
/// gives no number does not violate them, one that gives a matching number does. Catches: a
/// line that is not about the reading taken as a match of `never`.
#[test]
fn never_on_a_derived_reading_meets_only_its_numbers() {
    let text = expect_within(
        "1 s",
        "never uart.number pattern=\"I={} mA\" unit=mA > 500 mA",
    );
    let quiet = test_lines(Case::ecu(&[&text]).feed(script(vec![cue(
        On::Wait(1000),
        vec![message(
            1,
            1,
            300,
            vec![line("I=?? mA", 300), line("I=200 mA", 300)],
            through(1000),
        )],
        reached(1000),
    )])));
    let verdicts = starting(&quiet, "verdict");
    assert!(
        verdicts.len() == 1 && verdicts[0].contains(" pass "),
        "{quiet:#?}"
    );
    let loud = test_lines(Case::ecu(&[&text]).feed(script(vec![cue(
        On::Wait(1000),
        vec![message(
            1,
            1,
            300,
            vec![line("I=900 mA", 300)],
            through(300),
        )],
        reached(300),
    )])));
    let verdicts = starting(&loud, "verdict");
    assert!(
        verdicts.len() == 1 && verdicts[0].contains(" fail ") && verdicts[0].contains("900 mA"),
        "{loud:#?}"
    );
}

// ----- FR-FNA-16 (D-8): a `host_only` code command in a simulated session -----

/// A pack `acme` (enabled) with the code command `acme.speed@1`: it reads the level `speed` of
/// a role `fan` of `alpha.fan` (`observe`) and gives `value` in rpm (`measured`). `host_only`
/// as given. Beside it the pack `alpha` of `alpha.fan@1`.
pub(super) fn code_registry(host_only: bool) -> Registry {
    let token = |text: &str| Spanned {
        value: text.to_owned(),
        range: ByteRange {
            start: 0,
            end: text.len(),
        },
    };
    let pack = PackPart {
        place: PackPlace::Project,
        folder: "acme".to_owned(),
        manifest: Some(ManifestPart {
            csv_map: None,
            id: type_name("acme"),
            version: "0.1.0".to_owned(),
            license: "MIT".to_owned(),
            has_program_driver: false,
            code_commands: vec![CodeDeclaration {
                id: token("acme.speed@1"),
                roles: vec![(name("fan"), type_name("alpha.fan"))],
                params: Vec::new(),
                outputs: vec![CodeOutput {
                    name: name("value"),
                    kind: Some(hbs_catalog::CodeOutputKind::Unit("rpm".into())),
                    origin: Origin::Measured,
                    class: token("level"),
                }],
                effects: vec![EffectClass::Observe],
                host_only,
                source: "independent test declaration".into(),
            }],
            drivers: Vec::new(),
        }),
        state: PackState::Enabled,
        digest: Some(digest('d')),
        pin: PinFit::NotPinned,
        types: Vec::new(),
        groups: Vec::new(),
        problems: Vec::new(),
    };
    let Some(mut alpha) = parts_two_dimensions().packs.into_iter().next() else {
        panic!("the fixture has the pack alpha");
    };
    alpha.state = PackState::Enabled;
    Registry::build(
        RegistryParts {
            packs: vec![alpha, pack],
            vendor: Vec::new(),
            type_pins: Vec::new(),
            unmatched_pins: Vec::new(),
            not_read: Vec::new(),
            problems: Vec::new(),
        },
        UnitTable::product(),
    )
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

const CODE_TEST: &str =
    "uses alpha.fan fan\n\ntest Code\n  expect call acme.speed fan=fan in 1100 rpm .. 1300 rpm\n";

/// What one run of the code command gave: the record lines, the calls the guard let out, and
/// how the engine ended (or the error it answered).
pub(super) struct CodeRun {
    pub(super) lines: Vec<EventBody>,
    pub(super) calls: Vec<hbs_engine::CallParts>,
    pub(super) end: Result<RunEnd, EngineError>,
}

/// Runs `CODE_TEST` on a simulated session with an adapter that, once launched, asks the
/// engine for `fan.speed` (one callback) and then ends with the speed it was given as `value`.
/// The fan's twin has no entry for `speed`; the port answers that call with 1200 rpm.
fn run_code(registry: &Registry) -> CodeRun {
    run_code_of(registry, CODE_TEST)
}

/// [`run_code`] of another test text on the fan's profile (`uses alpha.fan fan`).
pub(super) fn run_code_of(registry: &Registry, text: &str) -> CodeRun {
    let dut = fan_profile();
    let plan = runnable(&[text], registry, &dut);
    // A simulated session (`config()`: `RunTarget::Simulated`, the simulator's shape).
    let mut engine = match Engine::new(
        plan,
        Arc::new(registry.clone()),
        Arc::new(dut.clone()),
        config(),
    ) {
        Ok(engine) => engine,
        Err(error) => panic!("the engine does not take the plan: {error:?}"),
    };
    let speed = rpm(registry, "1200");
    let mut port = Twin::new(registry, &dut, None).on_call(move |call, now| {
        Hooked::Instead(Input::Reply {
            serial: call.serial,
            reply: CallReply::Done {
                values: vec![observed("speed", speed.clone(), Origin::Measured, now)],
            },
            at: point(now),
        })
    });
    let mut input = started(&["fan"]);
    let mut now = Nanos(0);
    let mut lines = Vec::new();
    let mut calls = Vec::new();
    let mut given = None;
    for _ in 0..100 {
        let effects = match engine.handle(input) {
            Ok(effects) => effects,
            Err(error) => {
                return CodeRun {
                    lines,
                    calls,
                    end: Err(error),
                };
            }
        };
        let mut waiting = None;
        for effect in effects {
            match effect {
                Effect::Record(body) => lines.push(body),
                other => waiting = Some(other),
            }
        }
        input = match waiting {
            Some(Effect::Call { call, .. }) => {
                let parts = call.into_parts();
                calls.push(parts.clone());
                let answer = port.call(&parts, now);
                if let Input::Reply {
                    reply: CallReply::Done { values },
                    ..
                } = &answer
                {
                    given = values.first().map(|value| value.value.clone());
                }
                answer
            }
            Some(Effect::StoreSafePlan {
                role,
                revision,
                entries,
            }) => port.store(&role, revision, &entries, now),
            Some(Effect::Safe { role }) => port.safe(&role, now),
            Some(Effect::WaitUntil { at }) => {
                now = at;
                port.wait(at, now)
            }
            Some(Effect::Command(effect)) => match *effect {
                CommandEffect::Launch(launch) => Input::Command(Box::new(CommandInput::Callback {
                    invocation: launch.invocation,
                    ticket: 1,
                    body: Callback::Invoke {
                        formal: name("fan"),
                        member: name("speed"),
                        args: Vec::new(),
                    },
                    now,
                })),
                CommandEffect::Answer {
                    invocation,
                    answer: Answer::Invoked { .. },
                    ..
                } => Input::Command(Box::new(CommandInput::Finished {
                    invocation,
                    reply: CallReply::Done {
                        values: vec![observed(
                            "value",
                            given
                                .clone()
                                .unwrap_or_else(|| panic!("no speed was given")),
                            Origin::Measured,
                            now,
                        )],
                    },
                    now,
                })),
                other => panic!("the adapter does not expect {other:?}"),
            },
            Some(Effect::Finished(end)) => {
                return CodeRun {
                    lines,
                    calls,
                    end: Ok(end),
                };
            }
            other => panic!("the code run does not expect {other:?}"),
        };
    }
    panic!("the code run did not end");
}

/// `value` rpm, in the unit the registry's table holds for `rpm` (the pack `alpha` declares it).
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

/// FR-FNA-16 (D-8): in a simulated session the engine starts a code command that declares
/// `host_only`; its callback for `fan.speed` goes out as a guarded read of the line's step
/// (`cause` `line`), its answer goes back to the adapter, and the command's output is judged
/// and recorded. The same command without `host_only` does not start there: the engine
/// answers an error (preflight refuses that plan before an engine is made). Catches: the old
/// refusal of every code command outside a bench, a callback that bypasses the guard.
#[test]
fn a_host_only_code_command_runs_in_a_simulated_session() {
    let ran = run_code(&code_registry(true));
    assert!(ran.end.is_ok(), "{:?}", ran.end);
    assert_eq!(ran.calls.len(), 1, "{:?}", ran.calls);
    assert_eq!(ran.calls[0].role, name("fan"));
    assert_eq!(ran.calls[0].member, name("speed"));
    assert_eq!(ran.calls[0].cause, hbs_engine::CallCause::Line);
    let lines: Vec<String> = ran.lines.iter().map(describe).collect();
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("read fan.speed") && line.contains("1200 rpm")),
        "{lines:#?}"
    );
    assert!(
        ran.lines.iter().any(|line| matches!(
            line,
            EventBody::CommandValue(value) if value.command == "acme.speed@1"
                && value.label == "value"
                && value.origin == Some(Origin::Measured)
        )),
        "{lines:#?}"
    );
    let verdicts = starting(&lines, "verdict");
    assert!(
        verdicts.len() == 1 && verdicts[0].contains(" pass ") && verdicts[0].contains("1200 rpm"),
        "{lines:#?}"
    );

    let refused = run_code(&code_registry(false));
    assert!(
        matches!(refused.end, Err(EngineError::UnexpectedInput { .. })),
        "{:?}",
        refused.end
    );
    assert!(refused.calls.is_empty());
}
