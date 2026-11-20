//! The safe declarations and effects of contract 24 that this binder does not implement yet
//! (`hbs_catalog.md` 18, S2-C plan W-2): a type whose safe state the role chooses, a type
//! without one, and a safe verb whose effect depends on the role give one `not-supported-yet`
//! of layer `binding` on the type token of the `uses` line, the role is not bound, and the
//! plan does not run. A fixed safe state binds as in stage 1.

use hbs_bench::fixtures::dut_board_a;
use hbs_catalog::fixtures::supply_v1;
use hbs_catalog::{DeviceType, EffectDecl, Registry, SafeDecl, SafePosition};
use hbs_plan::PlanKind;
use hbs_schema::fixtures::name;
use hbs_schema::{EffectClass, Layer, UnitTable};

use crate::support::build_with;

const TEXT: &str = "uses supply main\n\ntest Power\n  main.off\n";

fn registry_of(kind: DeviceType) -> Registry {
    Registry::new(vec![kind], UnitTable::product())
        .unwrap_or_else(|error| panic!("one type is a registry: {error:?}"))
}

fn the_safe_state_of(kind: DeviceType) {
    let built = build_with(TEXT, &registry_of(kind), &dut_board_a());
    let findings: Vec<(&str, Layer, &str)> = built
        .plan
        .diagnostics()
        .iter()
        .map(|diagnostic| {
            let text = &TEXT[diagnostic.range.start..diagnostic.range.end];
            (diagnostic.kind.0, diagnostic.layer, text)
        })
        .collect();
    assert_eq!(
        findings,
        [(PlanKind::NotSupportedYet.as_str(), Layer::Binding, "supply")]
    );
    assert_eq!(built.plan.diagnostics()[0].range, built.at(1, "supply", 1));
    assert!(built.plan.roles().is_empty());
    assert!(built.plan.into_runnable().is_err());
}

#[test]
fn a_safe_state_the_role_chooses_is_not_bound_yet() {
    let mut supply = supply_v1();
    let SafeDecl::Fixed(off) = supply.safe.clone() else {
        panic!("supply@1 has one fixed safe state");
    };
    supply.safe = SafeDecl::ByRole {
        positions: vec![SafePosition {
            word: name("off"),
            reach: Some(off),
        }],
        default: Some(name("off")),
    };
    the_safe_state_of(supply);
}

#[test]
fn a_type_without_a_safe_state_is_not_bound_yet() {
    let mut supply = supply_v1();
    supply.safe = SafeDecl::None;
    the_safe_state_of(supply);
}

#[test]
fn a_safe_verb_whose_effect_depends_on_the_role_is_not_bound_yet() {
    let mut supply = supply_v1();
    for verb in &mut supply.verbs {
        if verb.name == name("off") {
            verb.effect = EffectDecl::BySafeSide {
                toward_safe: EffectClass::DeEnergize,
                otherwise: EffectClass::Energize,
            };
        }
    }
    the_safe_state_of(supply);
}

/// The stage-1 type binds as before: no finding, one role, a plan that runs.
#[test]
fn a_fixed_safe_state_binds_as_in_stage_one() {
    let built = build_with(TEXT, &registry_of(supply_v1()), &dut_board_a());
    assert!(built.plan.diagnostics().is_empty());
    assert_eq!(built.plan.roles().len(), 1);
    assert!(built.plan.into_runnable().is_ok());
}
