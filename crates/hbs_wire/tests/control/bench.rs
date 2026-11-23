use super::*;
use serde_json::value::RawValue;

const TRANSCRIPT: &str = include_str!("../../../../fixtures/s4/control/bench.transcript");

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
    assert_eq!(lines.len(), 9);
    assert_eq!(lines[0], "hbs-transcript 2 stage 4 bench");
    for (index, expected) in [
        Method::Discover,
        Method::Arm,
        Method::MakeSafe,
        Method::CloseBench,
    ]
    .iter()
    .enumerate()
    {
        let request: serde_json::Value = serde_json::from_str(&lines[2 * index + 1][2..]).unwrap();
        let reply: serde_json::Value = serde_json::from_str(&lines[2 * index + 2][2..]).unwrap();
        assert_eq!(
            Method::parse(request["method"].as_str().unwrap()),
            Some(*expected)
        );
        assert_eq!(request["id"], reply["id"]);
    }
    assert_eq!(
        body::<DiscoveryQuery>(lines[1], "params").unwrap().driver,
        "example"
    );
    let found = body::<DiscoveryResult>(lines[2], "result").unwrap();
    assert_eq!(
        found.candidates,
        [DiscoveryCandidate {
            address: "hid:usb=FFFF:0001:EXAMPLE0001".into(),
            hint: DiscoveryHint {
                serial: Some("EXAMPLE0001".into()),
                ..DiscoveryHint::default()
            }
        }]
    );
    let approval = body::<BenchApproval>(lines[3], "params").unwrap();
    assert_eq!(approval.session, 17);
    assert!(approval.unreadable_protection.is_empty());
    assert_eq!(approval.unverified_safety, ["relay"]);
    assert_eq!(approval.fingerprint, "a".repeat(64));
    for (n, message) in [(4, "보호 확인 없음"), (8, "채널 확인 없음")] {
        let refusal = body::<ErrorObject>(lines[n], "error").unwrap();
        assert_eq!(refusal.data.kind, Known::Known(ErrorKind::NotSent));
        assert_eq!(refusal.message, message);
    }
    for n in [5, 7] {
        assert_eq!(
            body::<BenchConnection>(lines[n], "params").unwrap().session,
            17
        );
    }
    let result = body::<BenchObservation>(lines[6], "result").unwrap();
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
    assert_eq!(result.channels[0].detail.as_deref(), Some("응답 없음"));
}

#[test]
fn unknown_host_states_remain_raw_and_a_missing_observation_is_an_error() {
    let line = TRANSCRIPT.lines().nth(6).unwrap();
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
        bench: InputFile {
            path: "demo.bench".into(),
            sha256: "b".repeat(64),
        },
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
    let mut lines = text.lines();
    assert_eq!(
        lines.next(),
        Some("hbs-transcript 2 stage 4 bench lifetime")
    );
    let changed = lines.next().unwrap();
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
    let request = body::<BenchPermitRequest>(lines.next().unwrap(), "params").unwrap();
    assert_eq!(request.without_watchdog, Some(true));
    assert_eq!(request.test_bundle, Some("b".repeat(64)));
    assert!(lines.next().is_none());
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
    for field in [
        r#","idle_observed_ns":3500000000"#,
        r#","idle_deadline_ns":10000000000"#,
    ] {
        let bad = RawValue::from_string(line.replace(field, "")).unwrap();
        assert!(BenchObservation::decode(&bad).is_err());
    }
}
