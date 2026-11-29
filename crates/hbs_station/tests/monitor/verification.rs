//! FU-RUN2: the one finder of a bench value's verification evidence, which the monitor's rows
//! and the bench panel's rows use. Hand observations: roles wired to devices listed in another
//! order than their channels, a role with two channels, a channel of no role, a channel whose
//! device the observation does not list, evidence of another kind with a capability's name, a
//! capability with two verification evidences and one that observed nothing.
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
