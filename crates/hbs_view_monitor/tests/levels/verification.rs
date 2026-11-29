use super::*;
use hbs_catalog::TypeLookup;
use hbs_station::{
    BenchChannel, BenchDevice, BenchEvidence, BenchObservation, BenchPhase, DeviceIdentity,
    DevicePhase, EvidenceKind, EvidenceSource, EvidenceSubject, EvidenceValue, Known,
};
#[test]
fn each_reading_uses_its_bound_device_and_its_own_capability() {
    let proof = |kind, role: Option<&str>, cap: Option<&str>, value: &str| {
        let role_type = kind == EvidenceKind::RoleType;
        BenchEvidence {
            kind: Known::Known(kind),
            source: Known::Known(EvidenceSource::Engine),
            subject: EvidenceSubject {
                role: role.map(str::to_owned),
                name: cap.map(str::to_owned),
                ..Default::default()
            },
            unavailable: None,
            requested: role_type.then(|| EvidenceValue::Text(value.into())),
            observed: (!role_type).then(|| EvidenceValue::Text(value.into())),
            origin: None,
            clock: None,
            detail: None,
        }
    };
    let mut report = BenchObservation {
        session: 1,
        revision: Some(1),
        idle_time: None,
        closed: false,
        state: Known::Known(BenchPhase::Disarmed),
        fingerprint: None,
        devices: vec![],
        channels: vec![],
        evidence: vec![],
        permit: None,
        detail: None,
    };
    for (role, id, base, group) in [
        ("first", "a", "declared", "self_simulated"),
        ("second", "b", "self_simulated", "declared"),
    ] {
        report
            .evidence
            .push(proof(EvidenceKind::RoleType, Some(role), None, "supply"));
        report.channels.push(BenchChannel {
            device: id.into(),
            endpoint: "out".into(),
            channel: "1".into(),
            role: Some(role.into()),
            outcome: None,
            detail: None,
        });
        report.devices.push(BenchDevice {
            device: id.into(),
            connection: "bus".into(),
            state: Known::Known(DevicePhase::Connected),
            identity: Known::Known(DeviceIdentity::Matched),
            unreadable_protection: None,
            unverified_safety: None,
            evidence: vec![
                proof(EvidenceKind::Verification, None, Some("watchdog"), group),
                proof(EvidenceKind::Verification, None, Some("base"), base),
            ],
        });
    }
    report.devices.reverse();
    let registry = hbs_catalog::fixtures::std_registry();
    let levels = reading_levels(&report, &registry);
    // The engine's evidence each reading takes; its words are the station's (FU-RUN), and a row
    // shows them (`series`'s tests).
    for (role, reading, expected) in [
        ("first", "output", "declared"),
        ("first", "watchdog_state", "self_simulated"),
        ("second", "output", "self_simulated"),
        ("second", "watchdog_state", "declared"),
    ] {
        assert_eq!(
            levels[&(role.into(), reading.into())].verification,
            Some(EvidenceValue::Text(expected.into()))
        );
    }
    // FU-RUN2: every reading of the role's type, with its level class and evidence, is what the
    // station's one finder gives (`bench_readings`, which the run panel uses too). The slip: the
    // monitor finding a role's type or a reading's evidence its own way again (a reading the
    // cases above do not name given another device's or another capability's evidence, or a
    // level class taken from elsewhere).
    let TypeLookup::Found(supply) = registry.lookup(&hbs_schema::TypeName::new("supply").unwrap())
    else {
        panic!("the std registry has `supply`")
    };
    assert_eq!(levels.len(), 2 * supply.readings.len());
    let found: series::Levels = hbs_station::monitor::bench_readings(&report, &registry)
        .map(|r| {
            (
                (r.role.to_owned(), r.reading.name.as_str().to_owned()),
                series::ReadingInfo {
                    level: r.reading.class == ReadingClass::Level,
                    verification: r.verification.cloned(),
                },
            )
        })
        .collect();
    assert_eq!(levels, found);
}
