//! The forms of contract 25 that `Engine::new` takes (description document, section 16.2 item
//! 1, as row r1 of S2-N14 leaves it): every form the binding gives is taken, and the engine
//! walks the plan IR itself, with no lowering to the stage-1 shape. The one form not run yet is
//! the observation of an event reading, which needs the barriers and watermarks of bundle B:
//! `NotInThisStage`. Every case is a base text with one line changed, built from its text with
//! `hbs_plan::build` against the declarations the engine is then given.

use hbs_bench::fixtures::dut_board_a;
use hbs_bench::{DutProfile, Var, VarValue};
use hbs_catalog::fixtures::supply_v1;
use hbs_catalog::{
    DeviceType, Param, Reading, ReadingClass, ReadingField, Registry, SafeDecl, SafePosition,
};
use hbs_engine::EngineError;
use hbs_schema::fixtures::{amps, millis, name};
use hbs_schema::{Nanos, Origin, Spanned, UnitTable, Value, ValueType};
use hbs_text::ByteRange;

use super::{answer, runnable};

/// The poll period of every reading of `supply@1`.
const P: u64 = 100_000_000;

/// The base: a file scope, an action with one window of `expect` and `always`, `wait D`, an
/// `expect` outside a window, a test teardown.
const BASE: &str = "\
uses supply main

test Forms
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

/// One form each, as `(form, the line of BASE it replaces, its replacement)`.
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
        "a reading with arguments",
        "  expect main.output == on\n",
        "  expect main.output == on\n  expect main.reg addr=1 == 0\n",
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
        "  expect main.output == on\n  expect main.banner matches \"O*\"\n",
    ),
    (
        "watch",
        "test Forms\n",
        "test Forms\n  watch always main.voltage in 11 V .. 13 V\n",
    ),
    (
        "a skipped test (needs)",
        "test Forms\n",
        "test Forms\n  needs fan\n",
    ),
    (
        "on fail continue",
        "test Forms\n",
        "test Forms\n  on fail continue\n",
    ),
    (
        "a file setup",
        "test Forms\n",
        "setup\n  main.off\n\ntest Forms\n",
    ),
    (
        "a file teardown",
        "test Forms\n",
        "teardown\n  main.off\n\ntest Forms\n",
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
        "  let idle = main.current\n  expect main.current >= $idle\n",
    ),
    (
        "a window at block position",
        "  wait 100 ms\n",
        "  within 500 ms\n    always main.voltage in 11 V .. 13 V\n",
    ),
    ("repeat", "  wait 100 ms\n", "  repeat 2\n    wait 100 ms\n"),
    (
        "for each",
        "  wait 100 ms\n",
        "  for each d in 10 ms, 20 ms\n    wait $d\n",
    ),
];

/// `supply@1` of stage 1 with members the cases need: a default for `set`'s `limit`, a level
/// reading with a query argument (`reg addr=`), a level reading of text (`banner`), an event
/// reading (`trip`).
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

fn registry_of(kind: DeviceType) -> Registry {
    match Registry::new(vec![kind], UnitTable::product()) {
        Ok(registry) => registry,
        Err(error) => panic!("a registry of one type: {error:?}"),
    }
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

fn engine_answer(texts: &[&str], registry: &Registry, dut: &DutProfile) -> Result<(), EngineError> {
    answer(
        runnable(texts, registry, dut),
        registry.clone(),
        dut.clone(),
    )
}

/// The base and every text that differs from it in one form of contract 25 are taken. Catches:
/// an engine that keeps the stage-1 lowering and refuses one of these forms, or answers it with
/// `ContextMismatch` (a fit that does not know the form).
#[test]
fn every_form_of_contract_25_but_an_event_observer_is_taken() {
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
        assert_eq!(engine_answer(&[&text], &registry, &dut), Ok(()), "{form}");
    }
}

/// An observation of an event reading is not run by this row: `NotInThisStage`, before the
/// fit (a profile that does not fit is not named). Catches: an event observer judged as a
/// level, the stage answer after the fit.
#[test]
fn an_event_observer_is_not_in_this_row() {
    let registry = registry_of(wide_supply());
    let dut = board();
    let text = BASE.replacen(
        "      always main.voltage in 11 V .. 13 V\n",
        "      always main.voltage in 11 V .. 13 V\n      expect main.trip\n",
        1,
    );
    assert_eq!(
        engine_answer(&[&text], &registry, &dut),
        Err(EngineError::NotInThisStage)
    );
    let mut misfit = dut.clone();
    misfit.roles[0].type_name = hbs_schema::fixtures::type_name("relay");
    assert_eq!(
        answer(
            runnable(&[&text], &registry, &dut),
            registry.clone(),
            misfit
        ),
        Err(EngineError::NotInThisStage)
    );
}

/// Two test files are two file scopes of one run (OD-66 (a)), taken.
#[test]
fn two_file_scopes_are_taken() {
    let registry = registry_of(wide_supply());
    let dut = board();
    let second = BASE.replacen("test Forms\n", "test Forms again\n", 1);
    assert_eq!(engine_answer(&[BASE, &second], &registry, &dut), Ok(()));
}

/// A role whose type declares no safe state, and a role whose position chooses its safe state,
/// fit (the safe state of the role's position, `RoleSafe::NoneDeclared` and a position of
/// `SafeDecl::ByRole`). A position the profile gives that is not the plan's does not fit.
/// Catches: the stage-1 fit that took a fixed safe state only (row d2's answer).
#[test]
fn a_safe_state_of_the_roles_position_fits() {
    let dut = board();
    let mut none = wide_supply();
    none.safe = SafeDecl::None;
    assert_eq!(engine_answer(&[BASE], &registry_of(none), &dut), Ok(()));
    let mut by_role = wide_supply();
    let SafeDecl::Fixed(off) = by_role.safe.clone() else {
        panic!("supply@1 has one fixed safe state");
    };
    by_role.safe = SafeDecl::ByRole {
        positions: vec![
            SafePosition {
                word: name("off"),
                reach: Some(off),
            },
            SafePosition {
                word: name("left"),
                reach: None,
            },
        ],
        default: None,
    };
    let positioned = |word: &str| {
        let mut dut = dut.clone();
        dut.roles[0].safe = Some(Spanned {
            value: name(word),
            range: ByteRange { start: 0, end: 0 },
        });
        dut
    };
    let registry = registry_of(by_role);
    assert_eq!(
        engine_answer(&[BASE], &registry, &positioned("off")),
        Ok(())
    );
    let plan = runnable(&[BASE], &registry, &positioned("off"));
    assert_eq!(
        answer(plan, registry.clone(), positioned("left")),
        Err(EngineError::ContextMismatch { role: name("main") })
    );
}
