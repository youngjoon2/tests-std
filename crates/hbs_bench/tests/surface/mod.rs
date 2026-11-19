//! The traits the contract lists for each public type. A derive that goes missing stops this
//! module from compiling.

use hbs_bench::fixtures::{dut_board_a, sim_board_a};
use hbs_bench::{
    BenchKind, DutProfile, InitialState, LimitBinding, LimitLookup, Rail, Role, Rule, RuleEffect,
    SimModel,
};

fn plain<T: Clone + std::fmt::Debug + PartialEq + Eq>() {}
fn copied<T: Copy>() {}

#[test]
fn every_type_is_plain_data() {
    plain::<DutProfile>();
    plain::<Rail>();
    plain::<Role>();
    plain::<LimitBinding>();
    plain::<LimitLookup>();
    plain::<SimModel>();
    plain::<InitialState>();
    plain::<Rule>();
    plain::<RuleEffect>();
    plain::<BenchKind>();
    copied::<BenchKind>();
}

/// The fields are public: a profile and a model are assembled and taken apart outside the
/// crate.
#[test]
fn every_field_is_public() {
    let DutProfile {
        name,
        sim,
        rails,
        roles,
    } = dut_board_a();
    let Rail {
        name: rail,
        nominal: _,
        min: _,
        max: _,
        max_current: _,
    } = rails[0].clone();
    let Role {
        name: role,
        type_name: _,
        needs: _,
        feeds,
    } = roles[0].clone();
    assert_eq!(name.as_str(), "board_a");
    assert!(sim.is_some());
    assert_eq!(rail.as_str(), "vbat");
    assert_eq!(role.as_str(), "main");
    assert_eq!(feeds, Some(rail));

    let SimModel { initial, rules } = sim_board_a();
    assert!(initial.is_empty());
    let Rule {
        when,
        after: _,
        effects,
    } = rules[0].clone();
    assert_eq!(when.len(), 2);
    assert_eq!(effects.len(), 1);
}
