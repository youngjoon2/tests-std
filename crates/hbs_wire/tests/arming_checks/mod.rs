//! The independent hand forms agree before the stage-3 record codec is implemented.

#[test]
fn successful_arming_can_preserve_real_checks_and_unchecked_bounds() {
    use hbs_record::fixtures::{TEXT_ARMING_CHECKS, arming_checks};
    use hbs_record::{ArmState, EventBody};
    use hbs_schema::{ClockName, Source};

    assert!(!TEXT_ARMING_CHECKS.contains('\r'));
    assert!(!TEXT_ARMING_CHECKS.starts_with('\u{feff}'));
    assert!(TEXT_ARMING_CHECKS.ends_with('\n'));
    let mut lines = TEXT_ARMING_CHECKS.lines();
    assert_eq!(lines.next(), Some("hbs-lines 1 record"));
    let json: serde_json::Value = serde_json::from_str(lines.next().unwrap()).unwrap();
    assert_eq!(lines.next(), None);
    let event = arming_checks();
    let EventBody::Arm(arm) = event.body else {
        panic!("expected the hand arming event")
    };
    assert_eq!(arm.state, ArmState::Armed);
    assert_eq!(arm.clock, ClockName::Engine);
    assert_eq!(event.source, Source::Simulated);
    let reason = arm.reason.unwrap();
    assert_eq!(reason.kind, "arming_checks");
    assert!(
        reason
            .text
            .as_ref()
            .unwrap()
            .contains("nominal_lower_bound=not_checked")
    );
    assert_eq!(json.as_object().unwrap().len(), 7);
    assert_eq!(json["k"], "arm");
    assert_eq!(json["n"], event.n);
    assert_eq!(json["state"], arm.state.as_str());
    assert_eq!(json["reason"]["kind"], reason.kind);
    assert_eq!(json["reason"]["text"], reason.text.unwrap());
    assert_eq!(json["at"], arm.at.0);
    assert_eq!(json["clock"], arm.clock.as_str());
    assert_eq!(json["source"], event.source.as_str());
}
