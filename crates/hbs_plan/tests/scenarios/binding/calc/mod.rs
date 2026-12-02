//! The binding of the widened code commands (contract change P2-C, ADR 0059; `hbs_plan.md`,
//! "따르는 차원과 계산 출처"): a `quantity` argument takes a quantity of any dimension, a
//! `like:<a>` argument one of the dimension `a` got (`dimension-mismatch` otherwise, nothing
//! checked when `a`'s value has a finding), and an output that follows an argument has the type
//! the call gives it, so a `let` of it and a condition on it are checked with that type; an
//! output of a type that is no quantity takes `==` without a tolerance. The commands are
//! declared here by hand in the shape of the calc pack's. Each test names its slip.

use hbs_bench::fixtures::dut_ecu_a;
use hbs_catalog::fixtures::parts_two_dimensions;
use hbs_catalog::{
    CodeDeclaration, CodeOutput, CodeOutputKind, CodeParameter, ManifestPart, PackPart, PackPlace,
    PackState, PinFit, Registry, RegistryParts,
};
use hbs_schema::fixtures::{digest, name, type_name};
use hbs_schema::{Dimension, Name, Origin, Spanned, UnitTable, ValueType};
use hbs_text::ByteRange;

use super::support::{Declarations, at, binding_of, written};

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

fn computed(id: &str, params: Vec<CodeParameter>, kind: CodeOutputKind) -> CodeDeclaration {
    CodeDeclaration {
        id: token(id),
        roles: Vec::new(),
        params,
        outputs: vec![CodeOutput {
            name: name("value"),
            kind: Some(kind),
            origin: Origin::Computed,
            class: token("level"),
        }],
        effects: Vec::new(),
        host_only: true,
        source: "independent test declaration".into(),
    }
}

fn follows(param: &str) -> Spanned<Name> {
    Spanned {
        value: name(param),
        range: ByteRange { start: 0, end: 1 },
    }
}

/// The pack `lab` with `lab.diff@1` (`a: quantity`, `b: like:a`, an output like `a`),
/// `lab.bits@1` (two integers, an integer output), `lab.capture@1` (a text and a `unit`, an
/// output in that unit) and `lab.split@1` (an integer, two integer outputs: no one value of it;
/// package CALC-G), beside the pack `alpha`.
pub(super) fn calc_registry() -> Registry {
    let pack = PackPart {
        place: PackPlace::Project,
        folder: "lab".to_owned(),
        manifest: Some(ManifestPart {
            csv_map: None,
            id: type_name("lab"),
            version: "1.0.0".to_owned(),
            license: "MIT".to_owned(),
            has_program_driver: false,
            code_commands: vec![
                computed(
                    "lab.diff@1",
                    vec![param("a", "quantity"), param("b", "like:a")],
                    CodeOutputKind::Like(follows("a")),
                ),
                computed(
                    "lab.bits@1",
                    vec![param("value", "int"), param("mask", "int")],
                    CodeOutputKind::Type(token("int")),
                ),
                computed(
                    "lab.capture@1",
                    vec![param("text", "text"), param("unit", "unit")],
                    CodeOutputKind::LikeUnit(follows("unit")),
                ),
                CodeDeclaration {
                    outputs: ["low", "high"]
                        .map(|output| CodeOutput {
                            name: name(output),
                            kind: Some(CodeOutputKind::Type(token("int"))),
                            origin: Origin::Computed,
                            class: token("level"),
                        })
                        .to_vec(),
                    ..computed(
                        "lab.split@1",
                        vec![param("value", "int")],
                        CodeOutputKind::Type(token("int")),
                    )
                },
            ],
            drivers: Vec::new(),
        }),
        state: PackState::Enabled,
        digest: Some(digest('e')),
        pin: PinFit::NotPinned,
        types: Vec::new(),
        groups: Vec::new(),
        problems: Vec::new(),
    };
    let Some(alpha) = parts_two_dimensions().packs.into_iter().next() else {
        panic!("the fixture has the pack alpha");
    };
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

fn declarations() -> Declarations {
    Declarations {
        registry: calc_registry(),
        run: dut_ecu_a(),
        listed: Vec::new(),
    }
}

/// The type of the slot named `slot`.
fn slot_type(plan: &hbs_plan::Plan, slot: &str) -> Option<ValueType> {
    plan.slots()
        .iter()
        .find(|found| found.name.as_str() == slot)
        .and_then(|found| found.value_type.clone())
}

/// The calc shape binds without a finding: a difference of two voltages is a voltage (so
/// `$dv <= 200 mV` is a comparison of voltages), the unit of a `unit` argument gives its
/// output's dimension, and an integer output takes `==` without a tolerance. The slips: an
/// output that follows an argument left without a type (every condition on it refused), a
/// typed output asked for a tolerance.
#[test]
fn a_computed_output_has_the_type_its_call_gives() {
    let file = written(
        "test T\n  let dv = call lab.diff a=12V b=11900mV\n  expect $dv <= 200 mV\n  expect call lab.bits value=255 mask=240 == 240\n  let n = call lab.capture text=\"VBAT=5\" unit=mV\n  expect $n <= 6 V\n  let i = call lab.diff a=$dv b=1V\n",
        '1',
    );
    let plan = declarations().build(&[file.source()], &[]);
    assert_eq!(binding_of(&plan, &file.document), []);
    assert_eq!(
        slot_type(&plan, "dv"),
        Some(ValueType::Quantity(Dimension::Voltage))
    );
    assert_eq!(
        slot_type(&plan, "n"),
        Some(ValueType::Quantity(Dimension::Voltage))
    );
    assert_eq!(
        slot_type(&plan, "i"),
        Some(ValueType::Quantity(Dimension::Voltage))
    );
}

/// The findings of the following dimensions, each on the value that has it: a `like:a`
/// argument of another dimension than `a`'s (written, or a `$name` of a computed current), a
/// `quantity` argument that is no quantity (`value-type`), a unit the table does not have in
/// `a` and nothing on `b` that follows it, a condition on a computed voltage against a current,
/// a quantity output with `==` and no tolerance. The slips: `like:` not held (a volt minus an
/// ampere planned), a finding on a value that leans on another's finding, the output of a
/// follow checked as another dimension.
#[test]
fn a_following_argument_of_another_dimension_stops_the_plan() {
    let file = written(
        "test T\n  call lab.diff a=1V b=1A\n  call lab.diff a=5 b=1V\n  let i = call lab.diff a=1A b=2A\n  call lab.diff a=1V b=$i\n  call lab.diff a=1Q b=1A\n  let dv = call lab.diff a=12V b=11V\n  expect $dv <= 200 mA\n  expect call lab.diff a=1V b=1V == 0V\n  let n = call lab.capture text=\"V=5\" unit=mV\n  expect $n <= 6 A\n",
        '2',
    );
    let plan = declarations().build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(2, "1A", "dimension-mismatch"),
            at(3, "5", "value-type"),
            at(5, "$i", "dimension-mismatch"),
            at(6, "Q", "unit-unknown"),
            at(8, "200 mA", "dimension-mismatch"),
            at(9, "==", "eq-needs-tolerance"),
            at(11, "6 A", "dimension-mismatch"),
        ]
    );
}
