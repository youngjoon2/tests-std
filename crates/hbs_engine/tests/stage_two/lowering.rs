//! The lowering of `Engine::new` (description document, section 16.2 item 1): a plan that holds
//! one form of contract 25 beyond the stage-1 shapes is `NotInThisStage`, and the same plan
//! without that form is taken. Every case is the base text with one line changed (or one
//! declaration that gives the role another safe form), built from its text with
//! `hbs_plan::build` against the declarations the engine is then given. So a lowering that lets
//! one form through answers the case `Ok` or `ContextMismatch`, never `NotInThisStage`, and the
//! test names the form.
//!
//! Not reachable through `build`, so not here: a vendor action (the binding answers
//! `unresolved`, so the plan is not runnable), a window under an action whose anchor is not the
//! action (the binding gives every window under an action that anchor), and a `$name` value on
//! its own (a name is filled in only by `let`, `for each` or `start`, which are forms this engine
//! does not lower either).

use hbs_bench::fixtures::dut_board_a;
use hbs_bench::{DutProfile, Var, VarValue};
use hbs_catalog::fixtures::supply_v1;
use hbs_catalog::{
    DeviceType, Param, Reading, ReadingClass, ReadingField, Registry, SafeDecl, SafePosition,
};
use hbs_engine::EngineError;
use hbs_plan::{DutInput, PlanInput, RunnablePlan, SourceFile};
use hbs_schema::fixtures::{amps, digest, millis, name};
use hbs_schema::{Digest, Nanos, Origin, Spanned, Value, ValueType};
use hbs_text::{ByteRange, TextDocument};

use super::{answer, registry_of};
use crate::lines::P;

/// The base: every line is a form this engine runs (one file scope, an action with one window
/// of `expect` and `always`, `wait D`, an `expect` outside a window, a test teardown).
const BASE: &str = "\
uses supply main

test Lowered
  main.set voltage=12V limit=2A
  main.on
    within 1 s
      expect main.current in 0.1 A .. 0.5 A
      always main.voltage in 11 V .. 13 V
  wait 100 ms
  expect main.output == on
  teardown
    main.off
";

/// One form each, as `(form, the line of BASE it replaces, its replacement)`. The replacement
/// may be several lines, or keep the line and add one.
const ONE_FORM: &[(&str, &str, &str)] = &[
    (
        "never in a window",
        "      always main.voltage in 11 V .. 13 V\n",
        "      never main.voltage > 13 V\n",
    ),
    (
        "for D (a hold)",
        "      expect main.current in 0.1 A .. 0.5 A\n",
        "      expect main.current in 0.1 A .. 0.5 A for 200 ms\n",
    ),
    (
        "a window with a delay",
        "    within 1 s\n",
        "    within 100 ms .. 1 s\n",
    ),
    ("a full window", "    within 1 s\n", "    within 1 s full\n"),
    (
        "let in a window",
        "      always main.voltage in 11 V .. 13 V\n",
        "      always main.voltage in 11 V .. 13 V\n      let seen = main.voltage\n",
    ),
    (
        "a second window",
        "  wait 100 ms\n",
        "    within 2 s\n      always main.voltage in 11 V .. 13 V\n  wait 100 ms\n",
    ),
    (
        "an argument from the profile",
        "  main.set voltage=12V limit=2A\n",
        "  main.set voltage=$dut.rail.vbat.nominal limit=2A\n",
    ),
    (
        "an argument the type's default fills",
        "  main.set voltage=12V limit=2A\n",
        "  main.set voltage=12V\n",
    ),
    (
        "a wait from the profile",
        "  wait 100 ms\n",
        "  wait $dut.var.settle\n",
    ),
    (
        "a window length from the profile",
        "    within 1 s\n",
        "    within $dut.var.settle\n",
    ),
    (
        "a window value from the profile",
        "      always main.voltage in 11 V .. 13 V\n",
        "      always main.voltage < $dut.rail.vbat.max\n",
    ),
    (
        "a check value from the profile",
        "  expect main.output == on\n",
        "  expect main.output == on\n  expect main.voltage < $dut.rail.vbat.max\n",
    ),
    (
        "a reading with arguments",
        "  expect main.output == on\n",
        "  expect main.output == on\n  expect main.reg addr=1 == 0\n",
    ),
    (
        "an event reading (occurs)",
        "      always main.voltage in 11 V .. 13 V\n",
        "      always main.voltage in 11 V .. 13 V\n      expect main.trip\n",
    ),
    (
        "near (+-)",
        "      always main.voltage in 11 V .. 13 V\n",
        "      always main.voltage == 12 V +- 1 V\n",
    ),
    (
        "contains",
        "  expect main.output == on\n",
        "  expect main.output == on\n  expect main.banner contains \"OK\"\n",
    ),
    (
        "matches",
        "  expect main.output == on\n",
        "  expect main.output == on\n  expect main.banner matches \"O.\"\n",
    ),
    (
        "watch",
        "test Lowered\n",
        "test Lowered\n  watch always main.voltage in 11 V .. 13 V\n",
    ),
    (
        "a skipped test (needs)",
        "test Lowered\n",
        "test Lowered\n  needs fan\n",
    ),
    (
        "on fail continue",
        "test Lowered\n",
        "test Lowered\n  on fail continue\n",
    ),
    (
        "a file setup",
        "test Lowered\n",
        "setup\n  main.off\n\ntest Lowered\n",
    ),
    (
        "a file teardown",
        "test Lowered\n",
        "teardown\n  main.off\n\ntest Lowered\n",
    ),
    (
        "step",
        "  wait 100 ms\n",
        "  step Settle\n    wait 100 ms\n",
    ),
    (
        "wait until",
        "  wait 100 ms\n",
        "  wait until main.current > 0.1 A timeout 1 s\n",
    ),
    (
        "let outside a window",
        "  wait 100 ms\n",
        "  let idle = main.current\n",
    ),
    (
        "a window at block position",
        "  wait 100 ms\n",
        "  within 500 ms\n    always main.voltage in 11 V .. 13 V\n",
    ),
    ("repeat", "  wait 100 ms\n", "  repeat 2\n    wait 100 ms\n"),
];

/// `supply@1` of stage 1 with members the cases need and the base does not use: a default for
/// `set`'s `limit`, a level reading with a query argument (`reg addr=`), a level reading of
/// text (`banner`), and an event reading (`trip`).
fn wide_supply() -> DeviceType {
    let mut kind = supply_v1();
    if let Some(set) = kind
        .verbs
        .iter_mut()
        .find(|verb| verb.name.as_str() == "set")
        && let Some(limit) = set
            .params
            .iter_mut()
            .find(|param| param.name.as_str() == "limit")
    {
        limit.required = false;
        limit.default = Some(Value::Quantity(amps(2, 0)));
    } else {
        panic!("supply@1 has set with limit");
    }
    let field = |field: &str, value_type: ValueType| ReadingField {
        name: name(field),
        value_type,
        unit: None,
        limit: None,
        not_known: Vec::new(),
    };
    let reading = |reading: &str, class: ReadingClass, value_type: ValueType| Reading {
        name: name(reading),
        group: None,
        class,
        origin: Origin::Measured,
        fields: vec![field(reading, value_type)],
        default_field: None,
        params: Vec::new(),
        poll_period: (class == ReadingClass::Level).then_some(Nanos(P)),
        derived: None,
        title: None,
        help: None,
    };
    let mut reg = reading("reg", ReadingClass::Level, ValueType::Int);
    reg.params.push(Param {
        name: name("addr"),
        value_type: ValueType::Int,
        limit: None,
        required: true,
        default: None,
        primary: false,
        range: None,
        filter: None,
        help: None,
    });
    kind.readings.push(reg);
    kind.readings
        .push(reading("banner", ReadingClass::Level, ValueType::Text));
    kind.readings.push(reading(
        "trip",
        ReadingClass::Event,
        ValueType::Enum(vec![name("over")]),
    ));
    kind
}

/// `board_a` with a duration it names `settle`.
fn board() -> DutProfile {
    let mut dut = dut_board_a();
    dut.vars.push(Var {
        name: name("settle"),
        value: VarValue::Quantity(millis(100, 0)),
    });
    dut
}

/// The runnable plan of these test files, in this order, one file scope each.
fn runnable(texts: &[&str], registry: &Registry, dut: &DutProfile) -> RunnablePlan {
    let documents: Vec<TextDocument> = texts
        .iter()
        .map(|text| match TextDocument::parse(text.as_bytes()) {
            Ok(document) => document,
            Err(error) => panic!("the case text is not a document: {error:?}"),
        })
        .collect();
    let scripts: Vec<_> = documents.iter().map(hbs_script::parse).collect();
    let digests: Vec<Digest> = ['c', 'd', 'e'].into_iter().map(digest).collect();
    let files: Vec<SourceFile<'_>> = documents
        .iter()
        .zip(&scripts)
        .zip(&digests)
        .map(|((document, script), digest)| SourceFile::new(document, script, digest))
        .collect();
    let inputs: Vec<PlanInput<'_>> = files
        .iter()
        .map(|file| PlanInput {
            files: std::slice::from_ref(file),
            pack_groups: &[],
            registry,
            dut: Some(DutInput {
                profile: dut,
                procedures: None,
            }),
            listed: &[],
        })
        .collect();
    match hbs_plan::build_run(&inputs).into_runnable() {
        Ok(plan) => plan,
        Err(plan) => panic!(
            "the planner refuses the case: {:?} {:?}",
            plan.diagnostics(),
            plan.foreign_diagnostics()
        ),
    }
}

/// What `Engine::new` answers for these texts against these declarations.
fn engine_answer(texts: &[&str], registry: &Registry, dut: &DutProfile) -> Result<(), EngineError> {
    answer(
        runnable(texts, registry, dut),
        registry.clone(),
        dut.clone(),
    )
}

/// The base is taken, and every text that differs from it in one form of contract 25 is
/// `NotInThisStage`. Catches: a lowering that lets any one of these forms through (a `never`
/// lowered to `always`, a hold, a delay, `full` or a second window dropped, a value from the
/// profile or a default read as written, a reading with arguments, an event, `+-`, `contains`
/// or `matches` judged as a level, a `watch`, a skipped test, `on fail continue`, a file
/// `setup` or `teardown`, or a node of another kind dropped or run as stage 1 runs it).
#[test]
fn a_plan_that_differs_from_a_stage_one_plan_in_one_form_is_not_in_this_stage() {
    let registry = registry_of(wide_supply());
    let dut = board();
    assert_eq!(engine_answer(&[BASE], &registry, &dut), Ok(()));
    for (form, line, replacement) in ONE_FORM {
        assert_eq!(
            BASE.matches(line).count(),
            1,
            "{form}: the line it replaces"
        );
        let text = BASE.replacen(line, replacement, 1);
        assert_eq!(
            engine_answer(&[&text], &registry, &dut),
            Err(EngineError::NotInThisStage),
            "{form}"
        );
    }
}

/// Two test files are two file scopes, beyond the one scope of stage 1, though each file alone
/// is taken.
#[test]
fn two_file_scopes_are_not_in_this_stage() {
    let registry = registry_of(wide_supply());
    let dut = board();
    let second = BASE.replacen("test Lowered\n", "test Lowered again\n", 1);
    assert_eq!(engine_answer(&[&second], &registry, &dut), Ok(()));
    assert_eq!(
        engine_answer(&[BASE, &second], &registry, &dut),
        Err(EngineError::NotInThisStage)
    );
}

/// A role whose safe state is not one verb and its confirm condition for every role: the type
/// declares none (`RoleSafe::NoneDeclared`), or the role names a position of a type whose safe
/// state the role chooses (`PlanRole::position`). The base text, built against such a type,
/// is `NotInThisStage` before the fit; a lowering that let the role through would answer it
/// `ContextMismatch` (the fit takes a fixed safe state only).
#[test]
fn a_role_without_the_stage_one_safe_state_is_not_in_this_stage() {
    let dut = board();
    let mut none = wide_supply();
    none.safe = SafeDecl::None;
    assert_eq!(
        engine_answer(&[BASE], &registry_of(none), &dut),
        Err(EngineError::NotInThisStage)
    );
    let mut by_role = wide_supply();
    let SafeDecl::Fixed(off) = by_role.safe.clone() else {
        panic!("supply@1 has one fixed safe state");
    };
    by_role.safe = SafeDecl::ByRole {
        positions: vec![SafePosition {
            word: name("off"),
            reach: Some(off),
        }],
        default: None,
    };
    let mut positioned = dut.clone();
    positioned.roles[0].safe = Some(Spanned {
        value: name("off"),
        range: ByteRange { start: 0, end: 0 },
    });
    assert_eq!(
        engine_answer(&[BASE], &registry_of(by_role), &positioned),
        Err(EngineError::NotInThisStage)
    );
}
