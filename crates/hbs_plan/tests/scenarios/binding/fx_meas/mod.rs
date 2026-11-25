//! The plan's part of package FX-MEAS (judgment 99, GEN-V-09): `$dut.role.<role>.rail.<field>`
//! reads the field of the rail the role feeds (`hbs_bench.md` 18.1), through the one path of
//! `$dut.` values: bound as a `$dut.` value, `dut-value-missing` where the profile holds none,
//! offered by completion. Each test names the change it catches.

use hbs_bench::fixtures::dut_ecu_a;
use hbs_catalog::fixtures::std_registry;
use hbs_plan::{
    CandidateKind, CompletionInput, DutInput, PlanNodeKind, PlanTestExpr, PlanValue, complete,
};
use hbs_schema::fixtures::{name, volts};
use hbs_schema::{DiagnosticData, Value};
use hbs_script::CompareOp;

use super::support::{Declarations, at, binding_of, written};

/// The test of the first `expect` outside a window of the first test's body.
fn expected_test(plan: &hbs_plan::Plan) -> PlanTestExpr {
    let body = &plan.tests()[0].body;
    let Some(PlanNodeKind::Check(check)) = body
        .iter()
        .map(|node| &node.kind)
        .find(|kind| matches!(kind, PlanNodeKind::Check(_)))
    else {
        panic!("the test expects: {body:?}");
    };
    check.test.clone()
}

/// `ecu_a`'s `main` feeds `vbat` (6 V .. 16 V): a condition over the role's rail binds the
/// rail's values, with the path as written, and no finding stands. Catches: the path refused
/// as no value (the gap of GEN-V-09), a value of another rail or field.
#[test]
fn a_condition_over_the_rail_a_role_feeds_binds_that_rails_values() {
    let file = written(
        "uses supply main\ntest T\n  expect main.voltage in $dut.role.main.rail.min .. $dut.role.main.rail.max\n",
        'a',
    );
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert!(plan.diagnostics().is_empty(), "{:?}", plan.diagnostics());
    assert_eq!(
        expected_test(&plan),
        PlanTestExpr::InRange {
            low: PlanValue::Dut {
                path: "role.main.rail.min".to_owned(),
                value: Value::Quantity(volts(6, 0)),
            },
            high: PlanValue::Dut {
                path: "role.main.rail.max".to_owned(),
                value: Value::Quantity(volts(16, 0)),
            },
        }
    );
    let other = written(
        "uses supply main\ntest T\n  expect main.voltage > $dut.role.main.rail.nominal\n",
        'b',
    );
    let plan = Declarations::ecu_a().build(&[other.source()], &[]);
    assert!(plan.diagnostics().is_empty(), "{:?}", plan.diagnostics());
    assert_eq!(
        expected_test(&plan),
        PlanTestExpr::Compare {
            op: CompareOp::Gt,
            value: PlanValue::Dut {
                path: "role.main.rail.nominal".to_owned(),
                value: Value::Quantity(volts(12, 0)),
            },
        }
    );
}

/// A role without `feeds` (`ecu_a`'s `uart`) and a role the profile does not declare hold no
/// rail: each is `dut-value-missing` of the run's profile on its token, like a rail the profile
/// does not hold. Catches: a role without `feeds` read as some rail, an unknown role bound.
#[test]
fn a_role_without_feeds_and_an_unknown_role_are_dut_value_missing() {
    let file = written(
        "uses supply main\ntest T\n  expect main.voltage > $dut.role.uart.rail.min\n  expect main.voltage > $dut.role.ghost.rail.min\n  expect main.voltage > $dut.role.main.rail.typical\n",
        'a',
    );
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(3, "$dut.role.uart.rail.min", "dut-value-missing"),
            at(4, "$dut.role.ghost.rail.min", "dut-value-missing"),
            at(5, "$dut.role.main.rail.typical", "dut-value-missing"),
        ]
    );
    for found in plan.diagnostics() {
        assert_eq!(
            found.data,
            DiagnosticData::Profile {
                profile: name("ecu_a"),
                limit: None
            }
        );
    }
}

/// Completion of a quantity's place offers the rail paths of the roles that feed one, after
/// the profile's other values, and only those of a role with `feeds`. Catches: completion that
/// does not offer the path the plan binds, a role without `feeds` offered.
#[test]
fn completion_offers_the_rail_of_each_role_that_feeds_one() {
    let text = "uses supply main\ntest T\n  expect main.voltage > $dut.ro";
    let file = written(text, 'a');
    let registry = std_registry();
    let run = dut_ecu_a();
    let completion = complete(&CompletionInput {
        files: &[file.source()],
        file: 0,
        offset: text.len(),
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &run,
            procedures: None,
        }),
        layers: hbs_plan::ProcedureLayers::default(),
    });
    let offered: Vec<(&str, CandidateKind)> = completion
        .candidates
        .iter()
        .map(|candidate| (candidate.label.as_str(), candidate.kind))
        .collect();
    assert_eq!(
        offered,
        [
            ("$dut.role.main.rail.nominal", CandidateKind::DutValue),
            ("$dut.role.main.rail.min", CandidateKind::DutValue),
            ("$dut.role.main.rail.max", CandidateKind::DutValue),
        ]
    );
}
