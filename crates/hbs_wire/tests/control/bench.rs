use super::*;
use serde_json::value::RawValue;

const TRANSCRIPT: &str = include_str!("../../../../fixtures/s4/control/client-edge.peer");

fn body<T: Body>(line: &str, part: &str) -> Result<T, String> {
    let object: std::collections::HashMap<String, Box<RawValue>> =
        serde_json::from_str(&line[2..]).map_err(|error| error.to_string())?;
    let raw = &object[part];
    let received = T::decode(raw).map_err(|error| format!("{error:?}"))?;
    assert!(received.unknown_fields.is_empty());
    assert_eq!(
        received
            .value
            .encode()
            .map_err(|error| format!("{error:?}"))?
            .get(),
        raw.get()
    );
    Ok(received.value)
}

#[test]
fn hand_bench_exchanges_preserve_approval_evidence_and_unconfirmed_channels() {
    let lines: Vec<_> = TRANSCRIPT.lines().collect();
    assert_eq!(lines[0], "hbs-transcript 1 stage 4 bench");
    assert_eq!(lines.len(), 16);
    let query = body::<DiscoveryQuery>(lines[3], "params").unwrap();
    assert_eq!(query.driver, "example");
    let found = body::<DiscoveryResult>(lines[4], "result").unwrap();
    assert_eq!(
        found.candidates,
        [DiscoveryCandidate {
            address: "hid:usb=FFFF:0001:EXAMPLE0001".into(),
            hint: DiscoveryHint {
                serial: Some("EXAMPLE0001".into()),
                ..Default::default()
            }
        }]
    );
    let approval = body::<BenchApproval>(lines[7], "params").unwrap();
    assert_eq!(approval.session, 17);
    assert!(approval.unreadable_protection.is_empty());
    assert_eq!(approval.unverified_safety, ["relay"]);
    assert_eq!(approval.fingerprint, "a".repeat(64));
    let denied = body::<BenchObservation>(lines[8], "result").unwrap();
    assert_eq!(denied.state, Known::Known(BenchPhase::Disarmed));
    assert_eq!(denied.detail.as_deref(), Some("device_approval_missing"));
    for n in [9, 12] {
        assert_eq!(
            body::<BenchConnection>(lines[n], "params").unwrap().session,
            17
        );
    }
    let close = body::<BenchObservation>(lines[13], "result").unwrap();
    assert!(!close.closed);
    assert_eq!(close.state, Known::Known(BenchPhase::SafeUnconfirmed));
    let result = body::<BenchObservation>(lines[11], "result").unwrap();
    assert_eq!(
        (result.session, result.closed, result.fingerprint),
        (17, false, None)
    );
    assert_eq!(result.state, Known::Known(BenchPhase::SafeUnconfirmed));
    assert_eq!(
        result.devices[0].state,
        Known::Known(DevicePhase::NoResponse)
    );
    assert_eq!(
        result.devices[0].identity,
        Known::Known(DeviceIdentity::Unverifiable)
    );
    assert_eq!(
        result.channels[0].outcome,
        Some(Known::Known(ChannelOutcome::Unknown))
    );
    assert_eq!(result.channels[0].detail.as_deref(), Some("deadline"));
}

#[test]
fn unknown_host_states_remain_raw_and_a_missing_observation_is_an_error() {
    let line = TRANSCRIPT.lines().nth(11).unwrap();
    let original = line[line.find(r#"{"session""#).unwrap()..]
        .strip_suffix('}')
        .unwrap();
    let changed = original
        .replace("safe_unconfirmed", "future_state")
        .replace("unresponsive", "new_device_state");
    let reply = BenchObservation::decode(&raw(&changed)).unwrap().value;
    assert_eq!(reply.state, Known::Unrecognized("future_state".into()));
    assert_eq!(
        reply.devices[0].state,
        Known::Unrecognized("new_device_state".into())
    );
    assert_eq!(
        (
            reply.devices[0].unreadable_protection,
            reply.devices[0].unverified_safety
        ),
        (Some(true), Some(false))
    );
    assert_eq!(reply.encode().unwrap().get(), changed);
    let older = original.replace(
        r#""unreadable_protection":true,"unverified_safety":false,"#,
        "",
    );
    let prior = BenchObservation::decode(&raw(&older)).unwrap().value;
    assert_eq!(
        (
            prior.devices[0].unreadable_protection,
            prior.devices[0].unverified_safety
        ),
        (None, None)
    );
    let missing = original.replace(r#""closed":false,"#, "");
    assert_eq!(
        BenchObservation::decode(&raw(&missing)).unwrap_err(),
        hbs_wire::WireError::Missing { field: "closed" }
    );
}

#[test]
fn bench_files_require_a_profile_for_both_directions() {
    let empty = BenchFiles {
        manual: None,
        bench: InputFile {
            path: "demo.bench".into(),
            sha256: "b".repeat(64),
        },
        bench_local: None,
        profile_chain: vec![],
    };
    assert!(empty.encode().is_err());
    let message = format!(
        r#"{{"bench":{{"path":"demo.bench","sha256":"{}"}},"profile_chain":[]}}"#,
        "b".repeat(64)
    );
    assert_eq!(
        BenchFiles::decode(&raw(&message)).unwrap_err(),
        hbs_wire::WireError::WrongType {
            field: "profile_chain"
        }
    );
}

#[test]
fn idle_channel_loss_and_an_explicit_permit_exception_use_distinct_wire_evidence() {
    let text = include_str!("../../../../fixtures/s4/control/lifetime.transcript");
    let changed = TRANSCRIPT.lines().nth(10).unwrap();
    let packet: serde_json::Value = serde_json::from_str(&changed[2..]).unwrap();
    assert_eq!(packet["method"], "bench.changed");
    assert!(packet.get("id").is_none());
    let observed = body::<BenchObservation>(changed, "params").unwrap();
    assert_eq!(observed.revision, Some(9));
    assert!(!observed.closed);
    assert_eq!(
        observed.channels[0].outcome,
        Some(Known::Known(ChannelOutcome::Unknown))
    );
    let request = body::<BenchPermitRequest>(text.lines().nth(3).unwrap(), "params").unwrap();
    assert_eq!(request.without_watchdog, Some(true));
    assert_eq!(request.test_bundle, Some("b".repeat(64)));
    let old = format!(
        r#"{{"approval":{{"session":17,"fingerprint":"{}","unreadable_protection":[],"unverified_safety":[]}},"expires_utc":2000000000}}"#,
        "a".repeat(64)
    );
    let legacy = BenchPermitRequest::decode(&raw(&old)).unwrap().value;
    assert_eq!(legacy.without_watchdog, None);
    assert_eq!(legacy.test_bundle, None);
    assert_eq!(legacy.encode().unwrap().get(), old);
}

#[test]
fn an_idle_deadline_and_its_sample_are_optional_together_and_survive_the_control_body() {
    let line = include_str!("../../../../fixtures/s4/control/idle-observation.json").trim();
    let received =
        BenchObservation::decode(RawValue::from_string(line.to_owned()).unwrap().as_ref()).unwrap();
    assert!(received.unknown_fields.is_empty());
    assert_eq!(
        received.value.idle_time,
        Some(hbs_wire::control::BenchIdleTime {
            observed_ns: 3500000000,
            deadline_ns: 10000000000
        })
    );
    assert_eq!(received.value.encode().unwrap().get(), line);
    for (field, missing) in [
        (r#","idle_observed_ns":3500000000"#, "idle_observed_ns"),
        (r#","idle_deadline_ns":10000000000"#, "idle_deadline_ns"),
    ] {
        let bad = RawValue::from_string(line.replace(field, "")).unwrap();
        assert_eq!(
            BenchObservation::decode(&bad).unwrap_err(),
            hbs_wire::WireError::Missing { field: missing }
        );
    }
}

#[test]
fn bench_file_order_and_optional_observation_values_match_hand_bytes() {
    let digest = "a".repeat(64);
    let file = |name: &str| InputFile {
        path: name.into(),
        sha256: digest.clone(),
    };
    check(BenchFiles{manual:None,bench:file("station"),bench_local:None, profile_chain: vec![file("dut"),file("parent")]},
        &r#"{"bench":{"path":"station","sha256":"DIGEST"},"profile_chain":[{"path":"dut","sha256":"DIGEST"},{"path":"parent","sha256":"DIGEST"}]}"#.replace("DIGEST",&digest));
    check(BenchObservation {
        session: 17,revision:Some(8),idle_time:None,closed:false,state:Known::Known(BenchPhase::Armed),
        fingerprint:Some(digest.clone()), devices:vec![], channels:vec![],permit:Some("example-permit".into()),
        evidence:vec![BenchEvidence{
            kind: Known::Known(EvidenceKind::RatingMax), source: Known::Known(EvidenceSource::BenchDriver),
            subject: EvidenceSubject{ endpoint: Some("ep1".into()), name:Some("voltage".into()), ..Default::default() },
            requested: Some(EvidenceValue::Quantity{value:hbs_schema::Decimal::parse("4").unwrap(),unit:"V".into()}),
            observed: Some(EvidenceValue::Quantity{value:hbs_schema::Decimal::parse("3").unwrap(),unit:"V".into()}),
            origin: Some(Known::Known(hbs_schema::Origin::Measured)), clock:Some(Known::Known(hbs_schema::ClockName::Adapter)), unavailable:None, detail:Some("EXAMPLE".into())
        }],
        detail:Some("example-note".into()),
    }, &r#"{"session":17,"revision":8,"closed":false,"state":"armed","fingerprint":"DIGEST","devices":[],"channels":[],"permit":"example-permit","evidence":[{"kind":"rating_max","source":"bench_driver","subject":{"endpoint":"ep1","name":"voltage"},"requested":{"type":"quantity","value":4,"unit":"V"},"observed":{"type":"quantity","value":3,"unit":"V"},"origin":"measured","clock":"adapter","detail":"EXAMPLE"}],"detail":"example-note"}"#.replace("DIGEST",&digest));
}

#[test]
fn only_the_bench_target_carries_a_session_on_read_and_write() {
    let base = r#"{"tests":[{"path":"case","sha256":"D"}],"profile_chain":[{"path":"dut","sha256":"D"}],"input_sha256":"D","target":"simulated","selection":{"tests":[],"tags":[]},"output_parent":"runs"}"#.replace("\"D\"", &format!("\"{}\"", "b".repeat(64)));
    let mut value = Start::decode(&raw(&base)).unwrap().value;
    let session = r#","bench_session":17"#;
    let with = base.replace(r#","selection""#, &format!("{session},\"selection\""));
    let missing = hbs_wire::WireError::Missing {
        field: "bench_session",
    };
    let extra = hbs_wire::WireError::WrongType {
        field: "bench_session",
    };
    value.bench_session = Some(17);
    assert_eq!(value.encode().unwrap_err(), extra);
    assert_eq!(Start::decode(&raw(&with)).unwrap_err(), extra);
    value.target = Known::Known(Target::Bench);
    check(value.clone(), &with.replace("simulated", "bench"));
    value.bench_session = None;
    assert_eq!(value.encode().unwrap_err(), missing);
    assert_eq!(
        Start::decode(&raw(&base.replace("simulated", "bench"))).unwrap_err(),
        missing
    );
}

#[test]
fn discovery_lists_accept_4096_and_refuse_4097_in_each_direction() {
    let candidate = DiscoveryCandidate {
        address: "serial:location=EXAMPLE".into(),
        hint: DiscoveryHint::default(),
    };
    let hand = r#"{"address":"serial:location=EXAMPLE","hint":{}}"#;
    for n in [4096usize, 4097] {
        for issues in [false, true] {
            let result = if issues {
                DiscoveryResult {
                    candidates: vec![],
                    issues: vec![DiscoveryIssue::new(DiscoveryIssueKind::SerialForm); n],
                }
            } else {
                DiscoveryResult {
                    candidates: vec![candidate.clone(); n],
                    issues: vec![],
                }
            };
            let text = if issues {
                format!(
                    r#"{{"candidates":[],"issues":[{}]}}"#,
                    vec![r#"{"kind":"serial_form"}"#; n].join(",")
                )
            } else {
                format!(r#"{{"candidates":[{}]}}"#, vec![hand; n].join(","))
            };
            if n == 4096 {
                check(result, &text);
            } else {
                assert!(matches!(
                    result.encode(),
                    Err(hbs_wire::WireError::Unencodable { .. })
                ));
                assert_eq!(
                    DiscoveryResult::decode(&raw(&text)).unwrap_err(),
                    hbs_wire::WireError::WrongType {
                        field: if issues { "issues" } else { "candidates" }
                    }
                );
            }
        }
    }
}

#[test]
fn future_evidence_retains_raw_value_source_and_clock_and_known_numbers_remain_numbers() {
    let line = r#"{"session":0,"closed":false,"state":"disarmed","devices":[],"channels":[],"evidence":[{"kind":"later_kind","source":"later_source","subject":{"role":"supply"},"observed":{"type":"later_type","value":[9,true]},"clock":"later_clock"}]}"#;
    let value = BenchObservation::decode(&raw(line)).unwrap().value;
    let evidence = &value.evidence[0];
    assert_eq!(evidence.kind, Known::Unrecognized("later_kind".into()));
    assert_eq!(evidence.source, Known::Unrecognized("later_source".into()));
    assert_eq!(
        evidence.clock,
        Some(Known::Unrecognized("later_clock".into()))
    );
    assert!(
        matches!(&evidence.observed,Some(EvidenceValue::Unrecognized{kind,raw}) if kind=="later_type" && raw.get()=="[9,true]")
    );
    assert_eq!(value.encode().unwrap().get(), line);
    for (good, bad) in [
        (
            r#"{"type":"int","value":-2}"#,
            r#"{"type":"int","value":"-2"}"#,
        ),
        (
            r#"{"type":"quantity","value":3.25,"unit":"V"}"#,
            r#"{"type":"quantity","value":"3.25","unit":"V"}"#,
        ),
    ] {
        let replace = |v| line.replace(r#"{"type":"later_type","value":[9,true]}"#, v);
        let valid = replace(good);
        assert_eq!(
            BenchObservation::decode(&raw(&valid))
                .unwrap()
                .value
                .encode()
                .unwrap()
                .get(),
            valid
        );
        assert!(BenchObservation::decode(&raw(&replace(bad))).is_err());
    }
}

#[test]
fn every_frozen_evidence_spelling_decodes_to_its_own_variant_and_reencodes_byte_exactly() {
    use hbs_wire::control::{EvidenceKind as K, EvidenceSource as S};
    const FIXTURE: &str =
        include_str!("../../../../fixtures/s4/control/evidence-vocabulary.transcript");
    let mut lines = FIXTURE.lines();
    assert_eq!(
        lines.next(),
        Some("hbs-transcript 1 stage 4 evidence vocabulary")
    );
    let files = body::<BenchFiles>(lines.next().unwrap(), "params").unwrap();
    assert_eq!(files.bench.path, "example.bench.toml");
    let report = body::<BenchObservation>(lines.next().unwrap(), "result").unwrap();
    assert!(lines.next().is_none());
    let kinds = [
        K::BenchName,
        K::ProfileName,
        K::DeclaredIdle,
        K::DeclaredPause,
        K::Unguarded,
        K::RoleType,
        K::Feeds,
        K::Switches,
        K::SafePosition,
        K::RoleLimit,
        K::FlashRegion,
        K::ProfileValue,
        K::DeclaredOrder,
        K::Image,
        K::Driver,
        K::PackVersion,
        K::OpenEffects,
        K::PackTrust,
        K::Address,
        K::IdentityField,
        K::Wiring,
        K::OpenSent,
        K::OpenReceived,
        K::ControlLine,
        K::Groups,
        K::IdentityRaw,
        K::ProtectionReadback,
        K::RatingMin,
        K::RatingMax,
        K::Verification,
        K::DeadlineMs,
        K::T1Ms,
        K::T2Ms,
        K::EofDeadlineMs,
        K::LatencyMs,
        K::InJob,
        K::KillOnClose,
        K::Breakaway,
        K::EffectiveOrder,
        K::PauseNs,
        K::IdleNs,
        K::PlanStored,
        K::WorstSafeMs,
        K::HardwareProtection,
        K::SoftwareOnly,
        K::ProtectionRequest,
        K::ReadbackMember,
        K::ArmingCall,
        K::CallResult,
        K::CallValue,
        K::SafeRevision,
        K::SafeOutcome,
        K::SafeTarget,
        K::DelayMs,
        K::GraceMs,
        K::ConnectionFact,
        K::DeviceFact,
        K::ChannelFact,
        K::AdapterVersion,
        K::FirstExchangeFailure,
    ];
    let sources = [
        S::BenchFile,
        S::Profile,
        S::DriverDeclaration,
        S::Engine,
        S::BenchDriver,
        S::File,
        S::HostRecord,
    ];
    assert_eq!(report.evidence.len(), kinds.len());
    for ((row, kind), source) in report
        .evidence
        .iter()
        .zip(kinds)
        .zip(sources.into_iter().cycle())
    {
        assert_eq!(row.kind, Known::Known(kind));
        assert_eq!(row.source, Known::Known(source));
    }
}

#[test]
fn discovery_issue_keeps_original_metadata_and_an_unknown_future_kind() {
    let line = r#"{"candidates":[],"issues":[{"kind":"interface_os_error","index":7,"operation":"read_property_size","code":13,"detail":"EXAMPLE original"},{"kind":"future_issue","address":"EXAMPLE:raw","transport":"serial"}]}"#;
    let result = DiscoveryResult::decode(&raw(line)).unwrap().value;
    assert_eq!(
        result.issues[0],
        DiscoveryIssue {
            index: Some(7),
            operation: Some("read_property_size".into()),
            code: Some(13),
            detail: Some("EXAMPLE original".into()),
            ..DiscoveryIssue::new(DiscoveryIssueKind::InterfaceOsError)
        }
    );
    assert_eq!(
        result.issues[1].kind,
        Known::Unrecognized("future_issue".into())
    );
    assert_eq!(result.encode().unwrap().get(), line);
}

#[test]
fn missing_and_unreadable_files_remain_distinct_from_a_manual_observation() {
    for (word, reason) in [
        ("file_missing", EvidenceAbsence::FileMissing),
        ("file_unreadable", EvidenceAbsence::FileUnreadable),
    ] {
        let line = r#"{"session":1,"closed":false,"state":"disarmed","devices":[],"channels":[],"evidence":[{"kind":"bench_name","source":"manual_session","subject":{},"unavailable":"REASON"}]}"#.replace("REASON",word);
        let notice = BenchObservation::decode(&raw(&line)).unwrap().value;
        assert_eq!(notice.evidence[0].unavailable, Some(Known::Known(reason)));
        assert_eq!(
            notice.evidence[0].source,
            Known::Known(EvidenceSource::ManualSession)
        );
        check(notice, &line);
    }
}
