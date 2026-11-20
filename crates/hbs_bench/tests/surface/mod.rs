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
        extends,
        sim,
        procedures,
        features,
        safe_order,
        pause_limit,
        idle_limit,
        allow_unguarded,
        identify,
        rails,
        limits,
        roles,
        images,
        vars,
        inherited,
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
        switches,
        limits: role_limits,
        safe,
        flash_regions,
        target,
    } = roles[0].clone();
    assert_eq!(name.as_str(), "board_a");
    assert!(sim.is_some());
    assert_eq!(rail.as_str(), "vbat");
    assert_eq!(role.as_str(), "main");
    assert_eq!(feeds, Some(rail));
    // Contract 23: `board_a` declares none of the members it adds.
    assert_eq!(extends, None);
    assert_eq!(procedures, None);
    assert!(features.is_empty());
    assert_eq!(safe_order, None);
    assert_eq!(pause_limit, None);
    assert_eq!(idle_limit, None);
    assert!(allow_unguarded.is_empty());
    assert!(identify.is_empty());
    assert!(limits.is_empty());
    assert!(images.is_empty());
    assert!(vars.is_empty());
    assert!(inherited.is_empty());
    assert_eq!(switches, None);
    assert!(role_limits.is_empty());
    assert_eq!(safe, None);
    assert!(flash_regions.is_empty());
    assert_eq!(target, None);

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

/// The types of contract 23 are plain data too; the small enums and versions are copied.
#[test]
fn the_types_of_contract_23_are_plain_data() {
    use hbs_bench::{
        Address, Bench, BoundSource, CodeCommandDecl, CommandEntry, Device, DeviceDecl, DriverBody,
        DriverDecl, DutLayer, DutValue, DutWiring, EffectiveLimit, EndpointDecl, FingerprintError,
        IdentityNote, Image, Inherited, IntersectError, Limit, OutputSchema, PackManifest, PackPin,
        ParamSchema, Project, RatingCheck, ResolvedRole, RoleLimit, RoleType, RunSpec, TypePin,
        UnguardedRef, Var, VarValue, Version, VersionReq, Wire, WireTarget, Wiring, WiringProblem,
    };
    plain::<Limit>();
    plain::<RoleLimit>();
    plain::<UnguardedRef>();
    plain::<Image>();
    plain::<Var>();
    plain::<VarValue>();
    plain::<Inherited>();
    plain::<DutValue>();
    plain::<DutLayer>();
    plain::<Bench>();
    plain::<Device>();
    plain::<Address>();
    plain::<Wire>();
    plain::<WireTarget>();
    plain::<DutWiring>();
    plain::<EndpointDecl>();
    plain::<DeviceDecl>();
    plain::<RoleType>();
    plain::<ResolvedRole>();
    plain::<WiringProblem>();
    plain::<Wiring>();
    plain::<EffectiveLimit>();
    plain::<BoundSource>();
    plain::<RatingCheck>();
    plain::<IntersectError>();
    plain::<IdentityNote>();
    plain::<FingerprintError>();
    plain::<Version>();
    plain::<VersionReq>();
    plain::<Project>();
    plain::<PackPin>();
    plain::<TypePin>();
    plain::<PackManifest>();
    plain::<DriverDecl>();
    plain::<DriverBody>();
    plain::<RunSpec>();
    plain::<CommandEntry>();
    plain::<CodeCommandDecl>();
    plain::<ParamSchema>();
    plain::<OutputSchema>();
    copied::<BoundSource>();
    copied::<Version>();
    copied::<VersionReq>();
}
