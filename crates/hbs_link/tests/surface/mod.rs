#![cfg(test)]

use std::{path::PathBuf, time::Duration};

use hbs_link::{EndpointHost, EndpointLaunch, EndpointRole, LinkErrorKind};
use hbs_schema::Name;

#[test]
fn invalid_launch_and_unknown_endpoint_are_explicit_errors() {
    let mut host = EndpointHost::new();
    let name = Name::new("fixture").unwrap();
    let launch = EndpointLaunch {
        name: name.clone(),
        executable: PathBuf::from("unopened-fixture.exe"),
        args: Vec::new(),
        pack_dir: PathBuf::from("unopened-pack"),
        environment: Vec::new(),
        role: EndpointRole::Simulator,
    };
    assert_eq!(host.launch(launch).unwrap_err().kind, LinkErrorKind::Launch);
    assert_eq!(
        host.control(&name, hbs_link::ControlRequest::Shutdown)
            .unwrap_err()
            .kind,
        LinkErrorKind::UnknownEndpoint
    );
    assert_eq!(
        host.safety(hbs_engine::SafetyEffect::EndAdapter { connection: name })
            .unwrap_err()
            .kind,
        LinkErrorKind::UnknownEndpoint
    );
    assert!(host.next(Duration::ZERO).unwrap().is_none());
}

#[test]
fn only_the_two_stage_three_levels_and_verdict_words_are_exposed() {
    use hbs_link::conformance::{CapabilityLevel, Verdict, level_text_in};
    use hbs_schema::language::Language::{English, Korean};
    assert_eq!(
        CapabilityLevel::ALL,
        [CapabilityLevel::Declared, CapabilityLevel::SelfSimulated]
    );
    // Judgment D-17: the level words are a pair of the two languages.
    assert_eq!(level_text_in(CapabilityLevel::Declared, Korean), "선언됨");
    assert_eq!(
        level_text_in(CapabilityLevel::SelfSimulated, Korean),
        "자기 시뮬레이션과 일치"
    );
    assert_eq!(
        level_text_in(CapabilityLevel::Declared, English),
        "Declared"
    );
    assert_eq!(
        level_text_in(CapabilityLevel::SelfSimulated, English),
        "Matches own simulation"
    );
    assert_eq!(Verdict::Passed.as_str(), "passed");
    assert_eq!(Verdict::Failed.as_str(), "failed");
    assert_eq!(
        hbs_link::conformance::decode_vectors("hbs-vectors 1\n")
            .unwrap_err()
            .kind,
        LinkErrorKind::InvalidVector
    );
}

#[cfg(feature = "fixtures")]
#[test]
fn empty_conformance_cannot_grant_a_level_and_empty_practice_has_no_peer() {
    use hbs_link::conformance::{
        ConformanceKey, ConformanceRequest, ConformanceSession, Declarations, TwinSource, judge,
    };
    let manifest = hbs_bench::fixtures::manifest_relay8();
    let key = ConformanceKey {
        pack: manifest.id,
        version: manifest.version,
        pack_digest: hbs_schema::Digest::new(
            "sha256:0000000000000000000000000000000000000000000000000000000000000000",
        )
        .unwrap(),
        driver: manifest.drivers[0].id.clone(),
    };
    assert_eq!(
        judge(key.clone(), &[], Vec::new()).unwrap_err().kind,
        LinkErrorKind::InvalidVector
    );
    let request = ConformanceRequest {
        executable: PathBuf::from("unopened-driver.exe"),
        pack_dir: PathBuf::from("unopened-pack"),
        program: hbs_link::conformance::DriverProgram::Descriptor("relay.driver.toml".into()),
        declarations: Declarations {
            types: Vec::new(),
            settings: Vec::new(),
            target: Vec::new(),
            units: hbs_schema::UnitTable::product(),
            twin: TwinSource {
                executable: PathBuf::from("unopened-sim.exe"),
                inputs: Vec::new(),
                registry_digest: key.pack_digest.clone(),
            },
        },
        key,
        peer: hbs_link::conformance::TestPeer::Descriptor(Box::new(
            hbs_bench::fixtures::descriptor_relay8(),
        )),
        vectors: Vec::new(),
    };
    assert_eq!(
        ConformanceSession::open(request).unwrap_err().kind,
        LinkErrorKind::InvalidVector
    );
    let mut host = hbs_link::fixtures::practice(Vec::new()).unwrap();
    assert!(host.next(Duration::ZERO).unwrap().is_none());
}

/// The pack process starts under its own bound, longer than a command's call deadline, which no
/// longer holds the start (contract change P3-C2, judgment J199). Catches a bound typed otherwise
/// than `hbs_link.md` ("P3-C2") and a start bound that would again fit inside the call deadline.
#[test]
fn a_pack_process_starts_under_its_own_bound() {
    assert_eq!(hbs_link::PACK_START_DEADLINE_MS, 30_000);
    assert_eq!(hbs_link::CALL_DEADLINE_MS, 5_000);
    const _: () = assert!(hbs_link::PACK_START_DEADLINE_MS > hbs_link::CALL_DEADLINE_MS);
}
