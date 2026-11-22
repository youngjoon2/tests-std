#![cfg(test)]

use std::{path::PathBuf, time::Duration};

use hbs_link::{EndpointHost, EndpointLaunch, EndpointRole, LinkErrorKind};
use hbs_schema::Name;

#[test]
fn hosting_contract_has_no_executable_body_before_the_wave() {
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
    assert_eq!(
        host.launch(launch).unwrap_err().kind,
        LinkErrorKind::NotInThisStage
    );
    assert_eq!(
        host.control(&name, hbs_link::ControlRequest::Shutdown)
            .unwrap_err()
            .kind,
        LinkErrorKind::NotInThisStage
    );
    assert_eq!(
        host.safety(hbs_engine::SafetyEffect::EndAdapter { connection: name })
            .unwrap_err()
            .kind,
        LinkErrorKind::NotInThisStage
    );
    assert_eq!(
        host.next(Duration::ZERO).unwrap_err().kind,
        LinkErrorKind::NotInThisStage
    );
}

#[test]
fn only_the_two_stage_three_levels_and_verdict_words_are_exposed() {
    use hbs_link::conformance::{CapabilityLevel, Verdict, level_text};
    assert_eq!(
        CapabilityLevel::ALL,
        [CapabilityLevel::Declared, CapabilityLevel::SelfSimulated]
    );
    assert_eq!(level_text(CapabilityLevel::Declared), "선언됨");
    assert_eq!(
        level_text(CapabilityLevel::SelfSimulated),
        "자기 시뮬레이션과 일치"
    );
    assert_eq!(Verdict::Passed.as_str(), "passed");
    assert_eq!(Verdict::Failed.as_str(), "failed");
    assert_eq!(
        hbs_link::conformance::decode_vectors("hbs-vectors 1\n")
            .unwrap_err()
            .kind,
        LinkErrorKind::NotInThisStage
    );
}

#[cfg(feature = "fixtures")]
#[test]
fn conformance_and_practice_stubs_cannot_launch_or_grant_a_level() {
    use hbs_link::conformance::{ConformanceKey, ConformanceRequest, ConformanceSession, judge};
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
        LinkErrorKind::NotInThisStage
    );
    let request = ConformanceRequest {
        executable: PathBuf::from("unopened-driver.exe"),
        pack_dir: PathBuf::from("unopened-pack"),
        key,
        descriptor: hbs_bench::fixtures::descriptor_relay8(),
        vectors: Vec::new(),
    };
    assert_eq!(
        ConformanceSession::open(request).unwrap_err().kind,
        LinkErrorKind::NotInThisStage
    );
    assert_eq!(
        hbs_link::fixtures::practice(Vec::new()).unwrap_err().kind,
        LinkErrorKind::NotInThisStage
    );
}
