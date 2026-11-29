//! FU-RUN2: the one finder of a bench value's verification evidence, which the monitor's rows,
//! the run panel's role readings and the bench panel's rows use. Hand observations: roles wired
//! to devices listed in another order than their channels, a role with two channels, a channel
//! of no role, a channel whose device the observation does not list, evidence of another kind
//! with a capability's name, a capability with two verification evidences and one that observed
//! nothing; role types the std registry answers with one type, with none, with two majors.
use super::*;
use crate::{
    BenchChannel, BenchEvidence, BenchPhase, DeviceIdentity, DevicePhase, EvidenceSource,
    EvidenceSubject,
};

fn evidence(kind: EvidenceKind, capability: &str, observed: Option<&str>) -> BenchEvidence {
    BenchEvidence {
        kind: Known::Known(kind),
        source: Known::Known(EvidenceSource::Engine),
        subject: EvidenceSubject {
            name: Some(capability.into()),
            ..Default::default()
        },
        unavailable: None,
        requested: None,
        observed: observed.map(|text| EvidenceValue::Text(text.into())),
        origin: None,
        clock: None,
        detail: None,
    }
}

fn level(capability: &str, observed: &str) -> BenchEvidence {
    evidence(EvidenceKind::Verification, capability, Some(observed))
}

fn device(name: &str, evidence: Vec<BenchEvidence>) -> BenchDevice {
    BenchDevice {
        device: name.into(),
        connection: "bus".into(),
        state: Known::Known(DevicePhase::Connected),
        identity: Known::Known(DeviceIdentity::Matched),
        unreadable_protection: None,
        unverified_safety: None,
        evidence,
    }
}

fn channel(device: &str, channel: &str, role: Option<&str>) -> BenchChannel {
    BenchChannel {
        device: device.into(),
        endpoint: "out".into(),
        channel: channel.into(),
        role: role.map(str::to_owned),
        outcome: None,
        detail: None,
    }
}

fn report() -> BenchObservation {
    BenchObservation {
        session: 1,
        revision: Some(1),
        idle_time: None,
        closed: false,
        state: Known::Known(BenchPhase::Disarmed),
        fingerprint: None,
        devices: vec![
            device(
                "a",
                vec![
                    evidence(EvidenceKind::Groups, "base", Some("declared")),
                    level("base", "self_simulated"),
                    level("watchdog", "declared"),
                    evidence(EvidenceKind::Verification, "logging", None),
                ],
            ),
            device(
                "b",
                vec![
                    level("watchdog", "self_simulated"),
                    level("base", "declared"),
                    level("base", "EXAMPLE_LATER"),
                ],
            ),
            device("c", vec![level("base", "EXAMPLE_OTHER_DEVICE")]),
        ],
        channels: vec![
            channel("b", "1", Some("first")),
            channel("a", "1", None),
            channel("a", "2", Some("second")),
            channel("c", "1", Some("first")),
            channel("ghost", "1", Some("third")),
        ],
        permit: None,
        evidence: vec![],
        detail: None,
    }
}

/// Each reading takes the evidence of its own capability (its group, or `base`) on the device of
/// the first channel of its role, as the engine observed it. The slips this catches: a device
/// taken by its place in the list or from a later channel of the role, the group ignored (every
/// reading `base`), evidence of another kind taken for a level, a later evidence of a capability
/// taken over the first, a level made up where the observation says none.
#[test]
fn a_readings_evidence_is_its_capabilitys_on_the_device_its_role_is_wired_to() {
    let report = report();
    let text = |word: &str| Some(EvidenceValue::Text(word.into()));
    for (role, group, expected) in [
        ("first", None, text("declared")),
        ("first", Some("watchdog"), text("self_simulated")),
        ("second", None, text("self_simulated")),
        ("second", Some("watchdog"), text("declared")),
        ("second", Some("logging"), None),
        ("second", Some("absent"), None),
        ("third", None, None),
        ("unwired", None, None),
    ] {
        assert_eq!(
            reading_verification(&report, role, group).cloned(),
            expected,
            "{role} {group:?}"
        );
    }
    assert_eq!(
        capability_verification(&report.devices[1], BASE_CAPABILITY).cloned(),
        text("declared")
    );
    assert_eq!(
        capability_verification(&report.devices[0], "groups_only"),
        None
    );
}

fn role_type(role: &str, requested: EvidenceValue) -> BenchEvidence {
    BenchEvidence {
        kind: Known::Known(EvidenceKind::RoleType),
        source: Known::Known(EvidenceSource::Profile),
        subject: EvidenceSubject {
            role: Some(role.into()),
            ..Default::default()
        },
        unavailable: None,
        requested: Some(requested),
        observed: None,
        origin: None,
        clock: None,
        detail: None,
    }
}

/// The registry's share and the observation's, in one finder (FU-RUN2): each role the
/// observation types gets every reading of its type, in the observation's order, each with the
/// evidence of the reading's own capability on the role's device. A role whose type is not one
/// type of the registry (missing, ambiguous, no type name, no text) has no readings. The slips
/// this catches: every reading given the `base` level (the type's group not read), a reading of
/// a group the device has no evidence for given another capability's level, a type guessed for
/// a name the registry does not answer with one type, readings of a role typed by no evidence.
#[test]
fn every_reading_of_a_typed_role_takes_its_own_capabilitys_evidence() {
    let mut report = report();
    report.evidence = vec![
        role_type("first", EvidenceValue::Text("supply".into())),
        role_type("second", EvidenceValue::Text("supply".into())),
        role_type("third", EvidenceValue::Text("supply".into())),
        role_type(
            "unknown_type",
            EvidenceValue::Text("EXAMPLE_NO_TYPE".into()),
        ),
        role_type("no_name", EvidenceValue::Text("not a type name".into())),
        role_type("no_text", EvidenceValue::Integer(1)),
    ];
    let registry = hbs_catalog::fixtures::std_registry();
    let TypeLookup::Found(supply) = registry.lookup(&hbs_schema::TypeName::new("supply").unwrap())
    else {
        panic!("the std registry has one `supply`")
    };
    let group = |r: &Reading| r.group.as_ref().map(|g| g.as_str().to_owned());
    // The case has a reading of each kind: base, `watchdog`, and a group the devices have no
    // evidence for.
    for wanted in [None, Some("watchdog".to_owned())] {
        assert!(
            supply.readings.iter().any(|r| group(r) == wanted),
            "{wanted:?}"
        );
    }
    assert!(
        supply
            .readings
            .iter()
            .any(|r| group(r).is_some_and(|g| g != "watchdog"))
    );
    let text = |word: &str| Some(EvidenceValue::Text(word.into()));
    let expected: Vec<(String, String, Option<EvidenceValue>)> = [
        ("first", "declared", "self_simulated"),
        ("second", "self_simulated", "declared"),
    ]
    .into_iter()
    .map(|(role, base, watchdog)| (role, text(base), text(watchdog)))
    .chain([("third", None, None)])
    .flat_map(|(role, base, watchdog)| {
        supply.readings.iter().map(move |r| {
            let level = match group(r).as_deref() {
                None => base.clone(),
                Some("watchdog") => watchdog.clone(),
                Some(_) => None,
            };
            (role.to_owned(), r.name.as_str().to_owned(), level)
        })
    })
    .collect();
    let found: Vec<(String, String, Option<EvidenceValue>)> = bench_readings(&report, &registry)
        .map(|r| {
            (
                r.role.to_owned(),
                r.reading.name.as_str().to_owned(),
                r.verification.cloned(),
            )
        })
        .collect();
    assert_eq!(found, expected);
    // A bare name two majors have is no type: no reading.
    let two = hbs_catalog::fixtures::registry_two_majors();
    assert_eq!(bench_readings(&report, &two).count(), 0);
}
