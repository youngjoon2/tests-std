//! The safe declarations and effects of contract 24 (`hbs_catalog.md` 16.2) that the binding
//! of S2-N9a takes, where the binding of contract 43 gave `call-output-unavailable` on the type token
//! (S2-C plan W-2 (a); S2-C decisions 28): a type whose safe state the role chooses binds with
//! the profile's word or the type's default, a type without one binds as `NoneDeclared`, and a
//! safe verb whose effect depends on the role takes the effect toward safe. A fixed safe state
//! binds as in stage 1.

use hbs_bench::fixtures::dut_board_a;
use hbs_catalog::fixtures::supply_v1;
use hbs_catalog::{DeviceType, EffectDecl, Registry, SafeDecl, SafePosition};
use hbs_plan::{PlanRole, RoleSafe};
use hbs_schema::fixtures::name;
use hbs_schema::{EffectClass, UnitTable};

use crate::support::build_with;

const TEXT: &str = "uses supply main\n\ntest Power\n  main.off\n";

fn registry_of(kind: DeviceType) -> Registry {
    Registry::new(vec![kind], UnitTable::product())
        .unwrap_or_else(|error| panic!("one type is a registry: {error:?}"))
}

/// The one role of `TEXT` bound with this type: no finding, a plan that runs.
fn the_role_with(kind: DeviceType) -> PlanRole {
    let built = build_with(TEXT, &registry_of(kind), &dut_board_a());
    assert!(
        built.plan.diagnostics().is_empty(),
        "{:?}",
        built.plan.diagnostics()
    );
    let [role] = built.plan.roles() else {
        panic!("one role: {:?}", built.plan.roles());
    };
    let role = role.clone();
    assert!(built.plan.into_runnable().is_ok());
    role
}

#[test]
fn a_safe_state_the_role_chooses_binds_with_the_types_default() {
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
    // `board_a`'s role writes no `safe` word: the default's state, and no position.
    let role = the_role_with(supply);
    assert_eq!(role.position, None);
    let Some(safe) = role.reach() else {
        panic!("the default position reaches its state: {:?}", role.safe);
    };
    assert_eq!(
        (safe.verb.clone(), safe.effect),
        (name("off"), EffectClass::DeEnergize)
    );
}

#[test]
fn a_type_without_a_safe_state_binds_as_none_declared() {
    let mut supply = supply_v1();
    supply.safe = SafeDecl::None;
    assert_eq!(the_role_with(supply).safe, RoleSafe::NoneDeclared);
}

#[test]
fn a_safe_verb_whose_effect_depends_on_the_role_takes_the_effect_toward_safe() {
    let mut supply = supply_v1();
    for verb in &mut supply.verbs {
        if verb.name == name("off") {
            verb.effect = EffectDecl::BySafeSide {
                toward_safe: EffectClass::DeEnergize,
                otherwise: EffectClass::Energize,
            };
        }
    }
    let role = the_role_with(supply);
    assert_eq!(
        role.reach().map(|safe| safe.effect),
        Some(EffectClass::DeEnergize)
    );
}

/// The stage-1 type binds as before: no finding, one role, a plan that runs.
#[test]
fn a_fixed_safe_state_binds_as_in_stage_one() {
    let built = build_with(TEXT, &registry_of(supply_v1()), &dut_board_a());
    assert!(built.plan.diagnostics().is_empty());
    assert_eq!(built.plan.roles().len(), 1);
    assert!(built.plan.into_runnable().is_ok());
}
