use super::*;
fn report(session: u64, revision: Option<u64>, closed: bool) -> Arc<BenchObservation> {
    Arc::new(BenchObservation {
        session,
        revision,
        closed,
        state: Known::Known(BenchPhase::SafeUnconfirmed),
        fingerprint: None,
        devices: Vec::new(),
        channels: Vec::new(),
        permit: None,
        evidence: Vec::new(),
        detail: None,
    })
}
#[test]
fn an_unsolicited_loss_cannot_be_replaced_by_a_late_reply_or_another_session() {
    let mut data = BenchSnapshot {
        connection: Some(7),
        ..Default::default()
    };
    assert!(data.observed(report(7, Some(2), false)));
    assert!(!data.publish(report(7, Some(1), true)));
    assert!(!data.publish(report(7, None, true)));
    assert!(!data.observed(report(6, Some(9), true)));
    assert_eq!(data.connection, Some(7));
    assert_eq!(data.observation.as_ref().unwrap().revision, Some(2));
    assert!(data.observed(report(7, Some(3), true)));
    assert_eq!(data.connection, None);
    assert!(data.observation.as_ref().unwrap().closed);
}
