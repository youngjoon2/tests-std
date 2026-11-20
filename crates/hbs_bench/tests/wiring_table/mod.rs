//! `resolve_wiring` (`hbs_bench.md` 20), row by row: every role of the profile resolves to one
//! endpoint and channel or gets its problems, in the profile's order, and nothing is picked
//! between two candidates. The example `desk3` with `ecu_a`, and hand-made benches, profiles
//! and opened devices.

use hbs_bench::fixtures::{bench_desk3, dut_ecu_a, dut_ecu_b, dut_profile, opened_desk3, role};
use hbs_bench::{
    Address, Bench, Device, DeviceDecl, DutProfile, DutWiring, EndpointDecl, ResolvedRole, Role,
    RoleType, Wire, WireTarget, Wiring, WiringProblem, resolve_wiring,
};
use hbs_schema::fixtures::{amps, name, type_id, type_name, volts};
use hbs_schema::{Name, Rating, Spanned, TypeId};
use hbs_text::ByteRange;

const AT: ByteRange = ByteRange { start: 0, end: 0 };

/// The role types of `ecu_a` and `ecu_b`, as the registry resolves them.
fn types_ecu() -> Vec<RoleType> {
    [
        ("main", "supply"),
        ("ign", "relay"),
        ("probe", "debugger"),
        ("uart", "console"),
        ("bus", "can"),
    ]
    .into_iter()
    .map(|(role, type_of)| RoleType {
        role: name(role),
        type_id: type_id(type_of, 1),
    })
    .collect()
}

fn resolved(
    role: &str,
    device: &str,
    endpoint: &str,
    channel: Option<&str>,
    groups: &[&str],
    rating: Vec<Rating>,
) -> ResolvedRole {
    ResolvedRole {
        role: name(role),
        device: name(device),
        endpoint: name(endpoint),
        channel: channel.map(str::to_owned),
        groups: groups.iter().map(|group| name(group)).collect(),
        rating,
    }
}

fn psu_rating() -> Vec<Rating> {
    vec![
        Rating {
            kind: name("voltage"),
            min: None,
            max: volts(30, 0),
        },
        Rating {
            kind: name("current"),
            min: None,
            max: amps(3, 0),
        },
    ]
}

/// The example: every role of `ecu_a` resolves on `desk3`, each in the profile's order, with
/// the endpoint's groups and ratings; `ecu_b` takes its own wires of the same bench.
#[test]
fn desk3_resolves_every_role_of_both_profiles() {
    let wiring = resolve_wiring(&bench_desk3(), &dut_ecu_a(), &types_ecu(), &opened_desk3());
    let common = |main: &str, ign: &str| {
        vec![
            resolved(
                "main",
                "psu1",
                "out",
                Some(main),
                &["protection"],
                psu_rating(),
            ),
            resolved(
                "ign",
                "relay1",
                "relays",
                Some(ign),
                &["readback"],
                Vec::new(),
            ),
            resolved(
                "probe",
                "t32",
                "debug",
                None,
                &["flash", "symbols"],
                Vec::new(),
            ),
            resolved("uart", "con1", "serial", None, &[], Vec::new()),
            resolved("bus", "can1", "can", None, &[], Vec::new()),
        ]
    };
    assert_eq!(
        wiring,
        Wiring {
            roles: common("ch1", "2"),
            problems: Vec::new(),
        }
    );
    let wiring = resolve_wiring(&bench_desk3(), &dut_ecu_b(), &types_ecu(), &opened_desk3());
    assert_eq!(wiring.roles, common("ch2", "3"));
    assert!(wiring.problems.is_empty());
}

// ---- hand-made benches ----

fn device(device: &str) -> Device {
    Device {
        name: name(device),
        driver: Spanned {
            value: type_name("acme.drv"),
            range: AT,
        },
        address: Spanned {
            value: Address {
                transport: name("tcp"),
                rest: "localhost:1".to_owned(),
            },
            range: AT,
        },
        unit: None,
        expect: Vec::new(),
        settings: None,
    }
}

/// A wire as `<role> = "<target>"` writes it.
fn wire(role: &str, target: &str) -> Wire {
    let mut pieces = target.split('.');
    let device = name(pieces.next().unwrap_or_default());
    Wire {
        role: name(role),
        target: Spanned {
            value: WireTarget {
                device,
                rest: pieces.map(str::to_owned).collect(),
            },
            range: AT,
        },
    }
}

/// A bench with these devices and these common wires, and these wires of profile `p`.
fn bench(devices: &[&str], common: &[(&str, &str)], of_p: &[(&str, &str)]) -> Bench {
    let wires = |list: &[(&str, &str)]| {
        list.iter()
            .map(|(role, target)| wire(role, target))
            .collect()
    };
    Bench {
        name: name("desk"),
        devices: devices.iter().map(|one| device(one)).collect(),
        wiring: wires(common),
        dut_wiring: vec![DutWiring {
            dut: name("p"),
            wires: wires(of_p),
        }],
    }
}

/// Profile `p` with these roles: name, type name and needed groups.
fn profile(roles: &[(&str, &str, &[&str])]) -> DutProfile {
    dut_profile(
        name("p"),
        Vec::new(),
        roles
            .iter()
            .map(|(role_name, type_of, needs)| -> Role {
                role(
                    name(role_name),
                    type_name(type_of),
                    needs.iter().map(|group| name(group)).collect(),
                )
            })
            .collect(),
    )
}

fn endpoint(id: &str, type_of: TypeId, groups: &[&str], channels: &[&str]) -> EndpointDecl {
    EndpointDecl {
        id: name(id),
        type_id: type_of,
        groups: groups.iter().map(|group| name(group)).collect(),
        channels: channels
            .iter()
            .map(|channel| (*channel).to_owned())
            .collect(),
        rating: Vec::new(),
    }
}

/// `psu`: one `supply@1` endpoint `out` with channels `ch1`, `ch2` and the group `protection`;
/// `dbg`: one `debugger@1` endpoint `debug` without channels; `twin`: two `supply@1`
/// endpoints; `dual`: a `supply@1` endpoint `out` with the channel `a`, and a `relay@1`
/// endpoint `a`.
fn opened() -> Vec<DeviceDecl> {
    let supply = || type_id("supply", 1);
    vec![
        DeviceDecl {
            device: name("psu"),
            endpoints: vec![endpoint("out", supply(), &["protection"], &["ch1", "ch2"])],
        },
        DeviceDecl {
            device: name("dbg"),
            endpoints: vec![endpoint("debug", type_id("debugger", 1), &[], &[])],
        },
        DeviceDecl {
            device: name("twin"),
            endpoints: vec![
                endpoint("left", supply(), &[], &[]),
                endpoint("right", supply(), &[], &[]),
            ],
        },
        DeviceDecl {
            device: name("dual"),
            endpoints: vec![
                endpoint("out", supply(), &[], &["a"]),
                endpoint("a", type_id("relay", 1), &[], &[]),
            ],
        },
    ]
}

fn types(roles: &[(&str, TypeId)]) -> Vec<RoleType> {
    roles
        .iter()
        .map(|(role, type_of)| RoleType {
            role: name(role),
            type_id: type_of.clone(),
        })
        .collect()
}

/// One role `r` of type `supply@1` wired to `target`, resolved on [`opened`].
fn one_supply(target: &str) -> Wiring {
    let devices = ["psu", "dbg", "twin", "dual", "spare"];
    resolve_wiring(
        &bench(&devices, &[("r", target)], &[]),
        &profile(&[("r", "supply", &[])]),
        &types(&[("r", type_id("supply", 1))]),
        &opened(),
    )
}

fn problem_of(wiring: &Wiring) -> &[WiringProblem] {
    assert!(wiring.roles.is_empty(), "{:?}", wiring.roles);
    &wiring.problems
}

fn r() -> Name {
    name("r")
}

/// A role without a wire is `Unwired`; a role wired twice (common and per profile, or twice
/// per profile) is `Duplicate` with both targets in the order of `wires_for`: nothing
/// overrides.
#[test]
fn unwired_and_duplicate_roles() {
    let wiring = resolve_wiring(
        &bench(&["psu"], &[], &[]),
        &profile(&[("r", "supply", &[])]),
        &types(&[("r", type_id("supply", 1))]),
        &opened(),
    );
    assert_eq!(problem_of(&wiring), [WiringProblem::Unwired { role: r() }]);
    let wiring = resolve_wiring(
        &bench(&["psu"], &[("r", "psu.ch1")], &[("r", "psu.ch2")]),
        &profile(&[("r", "supply", &[])]),
        &types(&[("r", type_id("supply", 1))]),
        &opened(),
    );
    assert_eq!(
        problem_of(&wiring),
        [WiringProblem::Duplicate {
            role: r(),
            targets: vec!["psu.ch1".to_owned(), "psu.ch2".to_owned()],
        }]
    );
}

/// A device the bench does not have is `DeviceUnknown`; one the bench has but that is not
/// opened is `NotOpened`.
#[test]
fn a_device_off_the_bench_or_not_opened() {
    assert_eq!(
        problem_of(&one_supply("nowhere.ch1")),
        [WiringProblem::DeviceUnknown {
            role: r(),
            target: "nowhere.ch1".to_owned(),
        }]
    );
    assert_eq!(
        problem_of(&one_supply("spare")),
        [WiringProblem::NotOpened {
            role: r(),
            target: "spare".to_owned(),
        }]
    );
}

/// Without a segment: the one endpoint of the role's type id; none is `TypeNotOffered`,
/// several `Ambiguous`, and an endpoint with channels `ChannelMissing` (never "the first
/// channel").
#[test]
fn a_device_alone_finds_the_one_endpoint_of_the_role_type() {
    assert_eq!(
        problem_of(&one_supply("dbg")),
        [WiringProblem::TypeNotOffered {
            role: r(),
            target: "dbg".to_owned(),
        }]
    );
    assert_eq!(
        problem_of(&one_supply("twin")),
        [WiringProblem::Ambiguous {
            role: r(),
            target: "twin".to_owned(),
        }]
    );
    assert_eq!(
        problem_of(&one_supply("psu")),
        [WiringProblem::ChannelMissing {
            role: r(),
            target: "psu".to_owned(),
        }]
    );
    let wiring = resolve_wiring(
        &bench(&["dbg"], &[("probe", "dbg")], &[]),
        &profile(&[("probe", "debugger", &[])]),
        &types(&[("probe", type_id("debugger", 1))]),
        &opened(),
    );
    assert_eq!(
        wiring.roles,
        vec![resolved("probe", "dbg", "debug", None, &[], Vec::new())]
    );
}

/// One segment is an endpoint id of the device or a channel of the one endpoint of the role's
/// type: both readings are `Ambiguous`, neither `EndpointUnknown`; an endpoint with channels
/// named without one is `ChannelMissing`.
#[test]
fn one_segment_is_an_endpoint_or_a_channel() {
    assert_eq!(
        one_supply("psu.ch2").roles,
        vec![resolved(
            "r",
            "psu",
            "out",
            Some("ch2"),
            &["protection"],
            Vec::new()
        )]
    );
    assert_eq!(
        one_supply("twin.left").roles,
        vec![resolved("r", "twin", "left", None, &[], Vec::new())]
    );
    assert_eq!(
        problem_of(&one_supply("psu.out")),
        [WiringProblem::ChannelMissing {
            role: r(),
            target: "psu.out".to_owned(),
        }]
    );
    assert_eq!(
        problem_of(&one_supply("dual.a")),
        [WiringProblem::Ambiguous {
            role: r(),
            target: "dual.a".to_owned(),
        }]
    );
    assert_eq!(
        problem_of(&one_supply("psu.ch9")),
        [WiringProblem::EndpointUnknown {
            role: r(),
            target: "psu.ch9".to_owned(),
        }]
    );
}

/// Two segments are an endpoint and its channel.
#[test]
fn two_segments_are_an_endpoint_and_a_channel() {
    assert_eq!(
        one_supply("psu.out.ch1").roles,
        vec![resolved(
            "r",
            "psu",
            "out",
            Some("ch1"),
            &["protection"],
            Vec::new()
        )]
    );
    assert_eq!(
        problem_of(&one_supply("psu.nope.ch1")),
        [WiringProblem::EndpointUnknown {
            role: r(),
            target: "psu.nope.ch1".to_owned(),
        }]
    );
    assert_eq!(
        problem_of(&one_supply("psu.out.ch9")),
        [WiringProblem::ChannelUnknown {
            role: r(),
            target: "psu.out.ch9".to_owned(),
        }]
    );
}

/// The endpoint's type id must be the role's, name and major (`TypeMismatch`); every group
/// the role needs must be offered, each missing one a `GroupMissing` (no degraded run).
#[test]
fn the_endpoint_offers_the_role_type_and_its_groups() {
    for wanted in [type_id("supply", 2), type_id("relay", 1)] {
        let wiring = resolve_wiring(
            &bench(&["psu"], &[("r", "psu.out.ch1")], &[]),
            &profile(&[("r", "supply", &[])]),
            &types(&[("r", wanted.clone())]),
            &opened(),
        );
        assert_eq!(
            problem_of(&wiring),
            [WiringProblem::TypeMismatch {
                role: r(),
                target: "psu.out.ch1".to_owned(),
                wanted,
                offered: type_id("supply", 1),
            }]
        );
    }
    let wiring = resolve_wiring(
        &bench(&["psu"], &[("r", "psu.ch1")], &[]),
        &profile(&[("r", "supply", &["protection", "trim", "sense"])]),
        &types(&[("r", type_id("supply", 1))]),
        &opened(),
    );
    let missing = |group: &str| WiringProblem::GroupMissing {
        role: r(),
        target: "psu.ch1".to_owned(),
        group: name(group),
    };
    assert_eq!(problem_of(&wiring), [missing("trim"), missing("sense")]);
}

/// Two roles on one device, endpoint and channel: the later one is `ChannelShared` with the
/// earlier; the earlier resolves. Also for an endpoint without channels.
#[test]
fn a_shared_channel_is_a_problem_of_the_later_role() {
    let supply = type_id("supply", 1);
    let debugger = type_id("debugger", 1);
    let wiring = resolve_wiring(
        &bench(
            &["psu", "dbg"],
            &[
                ("a", "psu.ch1"),
                ("b", "psu.out.ch1"),
                ("c", "dbg"),
                ("d", "dbg.debug"),
            ],
            &[],
        ),
        &profile(&[
            ("a", "supply", &[]),
            ("b", "supply", &[]),
            ("c", "debugger", &[]),
            ("d", "debugger", &[]),
        ]),
        &types(&[
            ("a", supply.clone()),
            ("b", supply),
            ("c", debugger.clone()),
            ("d", debugger),
        ]),
        &opened(),
    );
    assert_eq!(
        wiring,
        Wiring {
            roles: vec![
                resolved("a", "psu", "out", Some("ch1"), &["protection"], Vec::new()),
                resolved("c", "dbg", "debug", None, &[], Vec::new()),
            ],
            problems: vec![
                WiringProblem::ChannelShared {
                    role: name("b"),
                    target: "psu.out.ch1".to_owned(),
                    with: name("a"),
                },
                WiringProblem::ChannelShared {
                    role: name("d"),
                    target: "dbg.debug".to_owned(),
                    with: name("c"),
                },
            ],
        }
    );
}

/// The drivers' `target` schemas come with `DeviceDecl` in stage 3: in stage 2 a role's
/// `target` is held against none, so a role with one resolves (`probe` of `ecu_a` has one),
/// and `TargetInvalid` is not given. A role the caller gave no type is `TypeNotOffered`: there
/// is no type to find an endpoint of.
#[test]
fn a_target_is_held_against_no_schema_and_a_role_without_a_type_is_not_offered() {
    let profile = dut_ecu_a();
    assert!(profile.roles[2].target.is_some());
    let wiring = resolve_wiring(&bench_desk3(), &profile, &types_ecu(), &opened_desk3());
    assert!(wiring.roles.iter().any(|role| role.role == name("probe")));
    assert!(wiring.problems.is_empty());

    let only_main: Vec<RoleType> = types_ecu().into_iter().take(1).collect();
    let wiring = resolve_wiring(&bench_desk3(), &dut_ecu_a(), &only_main, &opened_desk3());
    assert_eq!(
        wiring
            .roles
            .iter()
            .map(|role| role.role.as_str())
            .collect::<Vec<_>>(),
        vec!["main"]
    );
    let not_offered = |role: &str, target: &str| WiringProblem::TypeNotOffered {
        role: name(role),
        target: target.to_owned(),
    };
    assert_eq!(
        wiring.problems,
        vec![
            not_offered("ign", "relay1.2"),
            not_offered("probe", "t32"),
            not_offered("uart", "con1"),
            not_offered("bus", "can1"),
        ]
    );
}
