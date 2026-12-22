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
        command_sets,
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
        aliases,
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
    assert!(command_sets.is_empty());
    assert!(aliases.is_empty());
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
        IdentityNote, Image, Inherited, IntersectError, Limit, OutputKind, OutputSchema,
        PackManifest, PackPin, ParamSchema, Project, RatingCheck, ResolvedRole, RoleLimit,
        RoleType, RunSpec, TypePin, UnguardedRef, Var, VarValue, Version, VersionReq, Wire,
        WireTarget, Wiring, WiringProblem,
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
    plain::<OutputKind>();
    copied::<BoundSource>();
    copied::<Version>();
    copied::<VersionReq>();
}

/// The types of contract change S3-CB (`hbs_bench.md` 31.1): plain data; the address, its
/// problem and the image format are `Copy`, and the address is `Hash` (a lock's key).
#[test]
fn the_types_of_s3_cb_are_plain_data() {
    use hbs_bench::{
        AddressProblem, IdentityGap, IdentityState, ImageFormat, ReportedIdentity, TransportAddress,
    };
    fn hashed<T: std::hash::Hash>() {}
    plain::<TransportAddress>();
    plain::<AddressProblem>();
    plain::<ReportedIdentity>();
    plain::<IdentityState>();
    plain::<IdentityGap>();
    plain::<ImageFormat>();
    copied::<hbs_bench::UsbTransport>();
    plain::<hbs_bench::UsbSelection>();
    copied::<AddressProblem>();
    copied::<ImageFormat>();
    hashed::<TransportAddress>();
}

/// The members S3-CB adds are public: an effective limit and an image are assembled and taken
/// apart outside the crate.
#[test]
fn the_members_s3_cb_adds_are_public() {
    use hbs_bench::{BoundSource, EffectiveLimit, Image, ImageFormat};
    use hbs_schema::Spanned;
    use hbs_schema::fixtures::volts;
    let EffectiveLimit {
        min_from,
        rating_min,
        ..
    } = EffectiveLimit {
        kind: hbs_schema::fixtures::name("voltage"),
        min: Some(volts(6, 0)),
        max: volts(16, 0),
        max_from: BoundSource::Limit,
        origin: "rail.vbat.max".to_owned(),
        min_origin: Some("rail.vbat.min".to_owned()),
        min_from: Some(BoundSource::Rating),
        rating_min: Some(volts(6, 0)),
    };
    assert_eq!(min_from, Some(BoundSource::Rating));
    assert_eq!(rating_min, Some(volts(6, 0)));
    let Image { format, .. } = Image {
        name: hbs_schema::fixtures::name("app"),
        path: Spanned {
            value: "app.bin".to_owned(),
            range: hbs_text::ByteRange { start: 0, end: 0 },
        },
        sha256: None,
        base: Some(0),
        format: Some(ImageFormat::Binary),
    };
    assert_eq!(format, Some(ImageFormat::Binary));
}
