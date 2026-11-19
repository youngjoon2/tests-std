//! `DutProfile::limit`: the binding that `feeds` gives a role (contract 16, the limit rule
//! of `feeds`). It is real at contract time.

use hbs_bench::fixtures::{dut_board_a, dut_no_feeds, dut_two_roles};
use hbs_bench::{LimitBinding, LimitLookup};
use hbs_schema::fixtures::{amps, name, volts};

/// Limit kind `voltage` is bound to the rail's `min` and `max`, named by their profile
/// paths.
#[test]
fn voltage_is_bound_to_the_minimum_and_maximum_of_the_fed_rail() {
    assert_eq!(
        dut_board_a().limit(&name("main"), &name("voltage")),
        LimitLookup::Bound(LimitBinding {
            kind: name("voltage"),
            min: Some(volts(6, 0)),
            max: volts(16, 0),
            origin: "rail.vbat.max".to_owned(),
            min_origin: Some("rail.vbat.min".to_owned()),
        })
    );
}

/// Limit kind `current` is bound to the rail's `max_current`; it has no minimum.
#[test]
fn current_is_bound_to_the_maximum_current_of_the_fed_rail_without_a_minimum() {
    assert_eq!(
        dut_board_a().limit(&name("main"), &name("current")),
        LimitLookup::Bound(LimitBinding {
            kind: name("current"),
            min: None,
            max: amps(3, 0),
            origin: "rail.vbat.max_current".to_owned(),
            min_origin: None,
        })
    );
}

/// The nominal voltage bounds nothing.
#[test]
fn the_nominal_voltage_is_neither_bound() {
    let LimitLookup::Bound(binding) = dut_board_a().limit(&name("main"), &name("voltage")) else {
        panic!("voltage is not bound");
    };
    assert_ne!(binding.min, Some(volts(12, 0)));
    assert_ne!(binding.max, volts(12, 0));
}

/// No kind is bound by its likeness to another: `feeds` binds exactly `voltage` and
/// `current`, letter case included.
#[test]
fn every_other_limit_kind_is_unbound() {
    let profile = dut_board_a();
    for kind in [
        "power",
        "Voltage",
        "CURRENT",
        "voltage_max",
        "max_current",
        "nominal",
    ] {
        assert_eq!(
            profile.limit(&name("main"), &name(kind)),
            LimitLookup::Unbound,
            "{kind}"
        );
    }
}

/// Plan 1.4, `unbound_runtime`: a role that no rail feeds has no limit of any kind. Nothing
/// is defaulted (ADR 0021).
#[test]
fn a_role_without_feeds_is_unbound_for_every_kind() {
    let profile = dut_no_feeds();
    for kind in ["voltage", "current"] {
        assert_eq!(
            profile.limit(&name("main"), &name(kind)),
            LimitLookup::Unbound,
            "{kind}"
        );
    }
}

#[test]
fn a_role_the_profile_does_not_have_is_no_such_role() {
    let profile = dut_board_a();
    for role in ["aux", "Main", "vbat"] {
        assert_eq!(
            profile.limit(&name(role), &name("voltage")),
            LimitLookup::NoSuchRole,
            "{role}"
        );
    }
}

/// A `feeds` that names no rail of the profile binds nothing. A decoded profile never has
/// one (`rail-unknown`); a profile built by hand can.
#[test]
fn a_feeds_that_names_no_rail_of_the_profile_is_unbound() {
    let mut profile = dut_board_a();
    profile.roles[0].feeds = Some(name("vaux"));
    assert_eq!(
        profile.limit(&name("main"), &name("voltage")),
        LimitLookup::Unbound
    );
}

/// Each role is bound to the rail it feeds, and the origins name that rail.
#[test]
fn each_of_two_roles_is_bound_to_its_own_rail() {
    let profile = dut_two_roles();
    assert_eq!(
        profile.limit(&name("aux"), &name("voltage")),
        LimitLookup::Bound(LimitBinding {
            kind: name("voltage"),
            min: Some(volts(45, 1)),
            max: volts(55, 1),
            origin: "rail.vaux.max".to_owned(),
            min_origin: Some("rail.vaux.min".to_owned()),
        })
    );
    assert_eq!(
        profile.limit(&name("aux"), &name("current")),
        LimitLookup::Bound(LimitBinding {
            kind: name("current"),
            min: None,
            max: amps(1, 0),
            origin: "rail.vaux.max_current".to_owned(),
            min_origin: None,
        })
    );
    let LimitLookup::Bound(main) = profile.limit(&name("main"), &name("voltage")) else {
        panic!("main is not bound");
    };
    assert_eq!(main.origin, "rail.vbat.max");
}

/// The lookup reads the role's `feeds`, not the order of the rails.
#[test]
fn the_rail_is_found_by_name_whatever_its_place() {
    let mut profile = dut_two_roles();
    profile.rails.reverse();
    let LimitLookup::Bound(main) = profile.limit(&name("main"), &name("current")) else {
        panic!("main is not bound");
    };
    assert_eq!(main.max, amps(3, 0));
    assert_eq!(main.origin, "rail.vbat.max_current");
}
