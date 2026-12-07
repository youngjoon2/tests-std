//! Package UXR-W3I (contract change UXR-C4, `hbs_wire.md` "UXR-C4"): `permit.manage`, from the
//! hand transcript `fixtures/s16/control/permits.transcript`.
use super::*;
const HAND: &str = include_str!("../../../../fixtures/s16/control/permits.transcript");
/// The body of a transcript line: its `params`, `result` or `error` member.
fn body(line: &str) -> &str {
    let (_, body) = line
        .split_once("\"params\":")
        .or_else(|| line.split_once("\"result\":"))
        .or_else(|| line.split_once("\"error\":"))
        .unwrap_or_else(|| panic!("no body: {line}"));
    body.strip_suffix('}')
        .unwrap_or_else(|| panic!("no end: {line}"))
}
fn entry(permit: &str, expires_utc: i64, expired: bool) -> PermitEntry {
    PermitEntry {
        permit: permit.into(),
        bench: "example_bench".into(),
        profile: "example_profile".into(),
        devices: vec![PermitDevice {
            device: "supply".into(),
            identity: Known::Known(DeviceIdentity::Matched),
        }],
        expires_utc,
        expired: Some(expired),
        test_bundle: None,
        without_watchdog: false,
    }
}
/// Each line of the hand transcript reads to the values written here by hand and writes back to
/// its bytes: the `list` request without a permit, the answer with its moment and a permit
/// before its expiry and an expired one (two devices, a test bundle, the watchdog exception),
/// the `revoke` of the expired one and the answer of the one left with the id revoked, and the
/// refusal of an id the file does not hold (`permit_unknown`, the host's reason in both
/// languages). Catches a member renamed or reordered, the expiry state dropped or invented, the
/// method spelling misspelt, and an identity state read as another.
#[test]
fn the_permits_are_listed_and_one_revoked_with_their_bytes() {
    let mut lines = HAND.lines();
    assert!(
        lines
            .next()
            .unwrap()
            .starts_with("hbs-transcript 1 control")
    );
    let ask = lines.next().unwrap();
    assert!(ask.contains("\"method\":\"permit.manage\""));
    assert_eq!(
        Method::parse("permit.manage"),
        Some(Method::PermitManage),
        "{ask}"
    );
    let list = PermitAction {
        operation: Known::Known(PermitOperation::List),
        permit: None,
    };
    check(list, body(ask));
    let mut expired = entry("expired_permit", 1_800_000_000, true);
    expired.devices.push(PermitDevice {
        device: "scope".into(),
        identity: Known::Known(DeviceIdentity::Mismatched),
    });
    expired.test_bundle = Some(format!("sha256:{}", "d".repeat(64)));
    expired.without_watchdog = true;
    let live = entry("example_permit", 2_000_000_000, false);
    check(
        PermitReport {
            listed_utc: Some(1_900_000_000),
            permits: vec![live.clone(), expired],
            revoked: None,
        },
        body(lines.next().unwrap()),
    );
    check(
        PermitAction {
            operation: Known::Known(PermitOperation::Revoke),
            permit: Some("expired_permit".into()),
        },
        body(lines.next().unwrap()),
    );
    check(
        PermitReport {
            listed_utc: Some(1_900_000_001),
            permits: vec![live],
            revoked: Some("expired_permit".into()),
        },
        body(lines.next().unwrap()),
    );
    check(
        PermitAction {
            operation: Known::Known(PermitOperation::Revoke),
            permit: Some("absent_permit".into()),
        },
        body(lines.next().unwrap()),
    );
    let refused = body(lines.next().unwrap());
    let error = ErrorObject::decode(&raw(refused)).unwrap().value;
    assert_eq!(
        (error.code, error.message.as_str()),
        (106, "invalid_request")
    );
    assert_eq!(error.data.kind, Known::Known(ErrorKind::InvalidRequest));
    assert_eq!(error.data.detail.as_deref(), Some("permit_unknown"));
    let reason = error.data.reason.as_deref().unwrap();
    assert_eq!(
        (reason.english.as_str(), reason.korean.as_str()),
        ("Permit absent_permit not found", "허가 absent_permit 없음")
    );
    check(error, refused);
    assert!(lines.next().is_none());
}

/// The shapes the codec keeps or refuses: an operation of a later version is held as its text;
/// an answer with an expiry state but no moment, or a moment with an entry that says nothing,
/// is refused both ways; a test bundle not in the digest's form is refused; an identity of a
/// later version is held. Catches an expiry state written without the moment it was judged at
/// (the screen would show passed or not passed with no clock), and a bundle in another form.
#[test]
fn the_permit_answer_keeps_its_expiry_state_with_its_moment() {
    let later = PermitAction::decode(&raw(r#"{"operation":"renew","permit":"x"}"#))
        .unwrap()
        .value;
    assert_eq!(later.operation, Known::Unrecognized("renew".into()));
    let one = r#"{"permit":"p","bench":"b","profile":"d","devices":[{"device":"supply","identity":"later"}],"expires_utc":5"#;
    let untimed = PermitReport::decode(&raw(&format!(
        r#"{{"permits":[{one},"without_watchdog":false}}]}}"#
    )))
    .unwrap()
    .value;
    assert_eq!(untimed.listed_utc, None);
    assert_eq!(untimed.permits[0].expired, None);
    assert_eq!(
        untimed.permits[0].devices[0].identity,
        Known::Unrecognized("later".into())
    );
    for text in [
        format!(r#"{{"permits":[{one},"expired":true,"without_watchdog":false}}]}}"#),
        format!(r#"{{"listed_utc":4,"permits":[{one},"without_watchdog":false}}]}}"#),
        format!(
            r#"{{"listed_utc":4,"permits":[{one},"expired":false,"test_bundle":"dddd","without_watchdog":false}}]}}"#
        ),
    ] {
        assert!(PermitReport::decode(&raw(&text)).is_err(), "{text}");
    }
    let mut timed = untimed.clone();
    timed.permits[0].expired = Some(true);
    assert!(
        timed.encode().is_err(),
        "an expiry state without its moment"
    );
    let mut moment = untimed;
    moment.listed_utc = Some(4);
    assert!(
        moment.encode().is_err(),
        "a moment with an entry that says nothing"
    );
}
