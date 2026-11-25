//! `DutProfile::value_at`, `values` and `source_of` (`hbs_bench.md`, `$dut` values), and the
//! widened `limit` with named limits (`hbs_bench.md`, the limit rule): real at contract time.
//! The profiles are built by hand from the builders.

use hbs_bench::fixtures::{dut_ecu_a, dut_ecu_b, dut_profile, rail, role};
use hbs_bench::{
    DutProfile, DutValue, Image, Inherited, Limit, LimitBinding, LimitLookup, Role, RoleLimit, Var,
    VarValue,
};
use hbs_schema::fixtures::{amps, millis, name, type_name, volts};
use hbs_schema::{Quantity, Spanned};
use hbs_text::ByteRange;

fn rpm(mantissa: i128) -> Quantity {
    // A quantity of the product table stands in for a pack unit: the lookup does not read
    // the unit.
    millis(mantissa, 0)
}

/// A profile with a rail, two limits (one without `min`), two variables and an image; role
/// `cooler` binds `speed` to `fan_speed`, role `main` is fed by `vbat` and also binds `power`.
fn profile() -> DutProfile {
    DutProfile {
        limits: vec![
            Limit {
                name: name("fan_speed"),
                min: Some(rpm(100)),
                max: rpm(3000),
            },
            Limit {
                name: name("power"),
                min: None,
                max: volts(40, 0),
            },
        ],
        vars: vec![
            Var {
                name: name("banner"),
                value: VarValue::Text("5 V".to_owned()),
            },
            Var {
                name: name("level"),
                value: VarValue::Quantity(volts(5, 0)),
            },
        ],
        images: vec![Image {
            name: name("app"),
            path: Spanned {
                value: "app.elf".to_owned(),
                range: ByteRange { start: 0, end: 0 },
            },
            sha256: None,
            base: None,
            format: None,
        }],
        ..dut_profile(
            name("rig"),
            vec![rail(
                name("vbat"),
                volts(12, 0),
                volts(6, 0),
                volts(16, 0),
                amps(3, 0),
            )],
            vec![
                Role {
                    limits: vec![RoleLimit {
                        kind: name("speed"),
                        limit: name("fan_speed"),
                    }],
                    ..role(name("cooler"), type_name("demo.fan"), Vec::new())
                },
                Role {
                    feeds: Some(name("vbat")),
                    limits: vec![
                        RoleLimit {
                            kind: name("power"),
                            limit: name("power"),
                        },
                        RoleLimit {
                            kind: name("ghost"),
                            limit: name("no_such_limit"),
                        },
                    ],
                    ..role(name("main"), type_name("supply"), Vec::new())
                },
            ],
        )
    }
}

#[test]
fn value_at_reads_exactly_the_readable_set() {
    let profile = profile();
    let at = |path: &str| profile.value_at(&path.split('.').collect::<Vec<_>>());
    assert_eq!(at("rail.vbat.nominal"), DutValue::Quantity(volts(12, 0)));
    assert_eq!(at("rail.vbat.min"), DutValue::Quantity(volts(6, 0)));
    assert_eq!(at("rail.vbat.max"), DutValue::Quantity(volts(16, 0)));
    assert_eq!(at("rail.vbat.max_current"), DutValue::Quantity(amps(3, 0)));
    assert_eq!(at("limit.fan_speed.min"), DutValue::Quantity(rpm(100)));
    assert_eq!(at("limit.fan_speed.max"), DutValue::Quantity(rpm(3000)));
    // A string is text, even when it reads like a quantity; a quantity is one only as such.
    assert_eq!(at("var.banner"), DutValue::Text("5 V".to_owned()));
    assert_eq!(at("var.level"), DutValue::Quantity(volts(5, 0)));
    assert_eq!(at("image.app"), DutValue::Image(name("app")));
    // Paths of the set that the profile does not hold.
    for missing in [
        "rail.vaux.nominal",
        "limit.power.min",
        "limit.nothing.max",
        "var.alive_id",
        "image.boot",
    ] {
        assert_eq!(at(missing), DutValue::Missing, "{missing}");
    }
    // Every other path, also when a part of it exists.
    for other in [
        "rail.vbat",
        "rail.vbat.typical",
        "rail.vbat.nominal.x",
        "limit.fan_speed",
        "limit.fan_speed.nominal",
        "var",
        "var.banner.x",
        "image.app.path",
        "role.main.type",
        "name",
        "sim",
        "features",
        "",
        "Rail.vbat.nominal",
    ] {
        assert_eq!(at(other), DutValue::NotAValue, "{other}");
    }
    assert_eq!(profile.value_at(&[]), DutValue::NotAValue);
}

/// FX-MEAS (GEN-V-09): `role.<r>.rail.<field>` reads the field of the rail the role feeds, so a
/// common test names the rail of the supply on every board without knowing the rail's name.
/// Catches: the path read as `NotAValue` (the gap), a field of another rail, a field mixed up.
#[test]
fn a_role_reads_the_four_fields_of_the_rail_it_feeds() {
    let mut profile = profile();
    profile.rails.push(rail(
        name("vaux"),
        volts(5, 0),
        volts(4, 0),
        volts(6, 0),
        amps(1, 0),
    ));
    let at =
        |profile: &DutProfile, path: &str| profile.value_at(&path.split('.').collect::<Vec<_>>());
    for (field, want) in [
        ("nominal", volts(12, 0)),
        ("min", volts(6, 0)),
        ("max", volts(16, 0)),
        ("max_current", amps(3, 0)),
    ] {
        assert_eq!(
            at(&profile, &format!("role.main.rail.{field}")),
            DutValue::Quantity(want),
            "{field}"
        );
        assert_eq!(
            at(&profile, &format!("role.main.rail.{field}")),
            at(&profile, &format!("rail.vbat.{field}")),
            "{field}"
        );
    }
    // Another board feeds the role from another rail: the same path reads that rail.
    profile.roles[1].feeds = Some(name("vaux"));
    assert_eq!(
        at(&profile, "role.main.rail.min"),
        DutValue::Quantity(volts(4, 0))
    );
}

/// A role without `feeds` holds no rail: `Missing`, as a rail the profile does not hold. A role
/// the profile does not declare, a field that is not a rail's and every other `role` path are
/// `NotAValue`, the rule every `role` path had before. Catches: an unknown role or another
/// field read as a value, a role without `feeds` read as `NotAValue` or as some rail.
#[test]
fn a_role_without_feeds_is_missing_and_other_role_paths_are_no_value() {
    let mut profile = profile();
    let at =
        |profile: &DutProfile, path: &str| profile.value_at(&path.split('.').collect::<Vec<_>>());
    for field in ["nominal", "min", "max", "max_current"] {
        assert_eq!(
            at(&profile, &format!("role.cooler.rail.{field}")),
            DutValue::Missing,
            "{field}"
        );
        assert_eq!(
            at(&profile, &format!("role.ghost.rail.{field}")),
            DutValue::NotAValue,
            "{field}"
        );
    }
    for other in [
        "role",
        "role.main",
        "role.main.rail",
        "role.main.rail.typical",
        "role.main.rail.min.x",
        "role.main.feeds",
        "role.main.type",
        "role.main.limit.power.max",
        "role.Main.rail.min",
        "Role.main.rail.min",
    ] {
        assert_eq!(at(&profile, other), DutValue::NotAValue, "{other}");
    }
    // A role that names a rail the profile does not hold (a decoded profile has the finding
    // `rail-unknown` for it) holds no value either.
    profile.roles[1].feeds = Some(name("vaux"));
    assert_eq!(at(&profile, "role.main.rail.min"), DutValue::Missing);
    assert!(
        profile
            .values()
            .iter()
            .all(|(path, _)| !path.starts_with("role.")),
        "{:?}",
        profile.values()
    );
}

/// `values` lists every path `value_at` answers with a value, in the order of the description
/// document, and nothing else.
#[test]
fn values_lists_every_readable_path_in_order() {
    let profile = profile();
    let listed = profile.values();
    let paths: Vec<&str> = listed.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "rail.vbat.nominal",
            "rail.vbat.min",
            "rail.vbat.max",
            "rail.vbat.max_current",
            "limit.fan_speed.min",
            "limit.fan_speed.max",
            "limit.power.max",
            "var.banner",
            "var.level",
            "image.app",
            // FX-MEAS (GEN-V-09): the rail `main` feeds; `cooler` feeds none.
            "role.main.rail.nominal",
            "role.main.rail.min",
            "role.main.rail.max",
            "role.main.rail.max_current",
        ]
    );
    for (path, value) in &listed {
        let split: Vec<&str> = path.split('.').collect();
        assert_eq!(profile.value_at(&split), *value, "{path}");
    }
    let ecu_b: Vec<String> = dut_ecu_b()
        .values()
        .into_iter()
        .map(|(path, _)| path)
        .collect();
    assert!(ecu_b.contains(&"var.boot_banner".to_owned()));
    // Judgment D-27: `ecu_b` keeps `ecu_a`'s `alive_id`.
    assert!(ecu_b.contains(&"var.alive_id".to_owned()));
}

#[test]
fn source_of_names_the_ancestor_from_inherited() {
    let profile = DutProfile {
        inherited: vec![
            Inherited {
                path: "rail.vbat".to_owned(),
                from: name("base"),
            },
            Inherited {
                path: "sim".to_owned(),
                from: name("older"),
            },
        ],
        ..profile()
    };
    assert_eq!(profile.source_of("rail.vbat"), Some(&name("base")));
    assert_eq!(profile.source_of("sim"), Some(&name("older")));
    assert_eq!(profile.source_of("rail"), None);
    assert_eq!(profile.source_of("limit.fan_speed"), None);
    assert_eq!(dut_ecu_a().source_of("sim"), None);
}

/// A kind bound in a role's `limits` is bound to the named limit, with its paths; without a
/// `min` there is no `min_origin`.
#[test]
fn a_named_limit_binds_its_kind_with_its_paths() {
    let profile = profile();
    assert_eq!(
        profile.limit(&name("cooler"), &name("speed")),
        LimitLookup::Bound(LimitBinding {
            kind: name("speed"),
            min: Some(rpm(100)),
            max: rpm(3000),
            origin: "limit.fan_speed.max".to_owned(),
            min_origin: Some("limit.fan_speed.min".to_owned()),
        })
    );
    assert_eq!(
        profile.limit(&name("main"), &name("power")),
        LimitLookup::Bound(LimitBinding {
            kind: name("power"),
            min: None,
            max: volts(40, 0),
            origin: "limit.power.max".to_owned(),
            min_origin: None,
        })
    );
}

/// `feeds` still binds `voltage` and `current` of a role that also has named limits; a kind
/// bound nowhere is unbound, and a binding to a limit the profile does not have binds
/// nothing. No role is `NoSuchRole`.
#[test]
fn the_other_kinds_follow_feeds_or_are_unbound() {
    let profile = profile();
    let LimitLookup::Bound(voltage) = profile.limit(&name("main"), &name("voltage")) else {
        panic!("main is fed by vbat");
    };
    assert_eq!(voltage.origin, "rail.vbat.max");
    assert_eq!(
        profile.limit(&name("main"), &name("ghost")),
        LimitLookup::Unbound
    );
    assert_eq!(
        profile.limit(&name("cooler"), &name("voltage")),
        LimitLookup::Unbound
    );
    assert_eq!(
        profile.limit(&name("cooler"), &name("Speed")),
        LimitLookup::Unbound
    );
    assert_eq!(
        profile.limit(&name("fan"), &name("speed")),
        LimitLookup::NoSuchRole
    );
}

/// The order of the limit rule (`hbs_bench.md` 3, step 2 before steps 3 to 5) on a hand-made
/// role that is fed by `vbat` and also names limits for `voltage` and `current`, which a
/// decoded profile never holds (`limit-binding-conflict`): the `limits` entry is read first,
/// and an entry that names a limit the profile does not have is `Unbound` without falling
/// through to `feeds`. The same role without the entries is bound by `feeds` for both kinds,
/// so the answers above come from the entries.
#[test]
fn a_limits_entry_comes_before_feeds_also_when_its_limit_is_missing() {
    let fed = |limits: Vec<RoleLimit>| DutProfile {
        limits: vec![Limit {
            name: name("lim"),
            min: Some(volts(8, 0)),
            max: volts(14, 0),
        }],
        ..dut_profile(
            name("rig"),
            vec![rail(
                name("vbat"),
                volts(12, 0),
                volts(6, 0),
                volts(16, 0),
                amps(3, 0),
            )],
            vec![Role {
                feeds: Some(name("vbat")),
                limits,
                ..role(name("main"), type_name("supply"), Vec::new())
            }],
        )
    };
    let both = fed(vec![
        RoleLimit {
            kind: name("voltage"),
            limit: name("lim"),
        },
        RoleLimit {
            kind: name("current"),
            limit: name("no_such_limit"),
        },
    ]);
    assert_eq!(
        both.limit(&name("main"), &name("voltage")),
        LimitLookup::Bound(LimitBinding {
            kind: name("voltage"),
            min: Some(volts(8, 0)),
            max: volts(14, 0),
            origin: "limit.lim.max".to_owned(),
            min_origin: Some("limit.lim.min".to_owned()),
        })
    );
    assert_eq!(
        both.limit(&name("main"), &name("current")),
        LimitLookup::Unbound
    );

    let only_feeds = fed(Vec::new());
    assert_eq!(
        only_feeds.limit(&name("main"), &name("voltage")),
        LimitLookup::Bound(LimitBinding {
            kind: name("voltage"),
            min: Some(volts(6, 0)),
            max: volts(16, 0),
            origin: "rail.vbat.max".to_owned(),
            min_origin: Some("rail.vbat.min".to_owned()),
        })
    );
    assert_eq!(
        only_feeds.limit(&name("main"), &name("current")),
        LimitLookup::Bound(LimitBinding {
            kind: name("current"),
            min: None,
            max: amps(3, 0),
            origin: "rail.vbat.max_current".to_owned(),
            min_origin: None,
        })
    );
}
