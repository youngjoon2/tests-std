#![allow(clippy::unwrap_used)]
// Consumer fixtures compile as integration tests, exercising the public surface.
use super::*;

#[test]
fn event_retention_counts_losses_without_changing_raw_events() {
    let (updates, _changes) = Updates::channel();
    for index in 0..EVENT_LIMIT + 3 {
        updates.event(acp::Event::Transport(hbs_rpc::Event::Stderr(
            index.to_string().into_bytes(),
        )));
    }
    let snapshot = updates.snapshot();
    assert_eq!(snapshot.events.len(), EVENT_LIMIT);
    assert_eq!(snapshot.dropped_events, 3);
    assert!(
        matches!(snapshot.events.front().unwrap().event.as_ref(), acp::Event::Transport(hbs_rpc::Event::Stderr(bytes)) if bytes == b"3")
    );
    assert!(snapshot.usage.is_none());
}

#[test]
fn completed_turn_retention_and_cancellation_require_observed_response() {
    let (updates, _changes) = Updates::channel();
    for index in 0..TURN_LIMIT + 2 {
        let id = TurnId(index as u64);
        updates.begin(id);
        updates.finish(
            id,
            Err(TurnFailure::Start(
                hbs_agent::conversation::TurnStartError::ConversationUnavailable,
            )),
        );
    }
    let snapshot = updates.snapshot();
    assert_eq!(snapshot.turns.len(), TURN_LIMIT);
    assert_eq!(snapshot.dropped_turns, 2);
    assert_eq!(snapshot.turns.front().unwrap().id, TurnId(2));
    assert!(!snapshot.turns.back().unwrap().cancellation_confirmed());
    let id = TurnId(100);
    updates.begin(id);
    updates.finish(
        id,
        Ok(Arc::new(hbs_agent::conversation::TurnReport {
            workspace: "C:\\fictional".into(),
            attachments: vec![],
            preparation: Ok(hbs_agent::Resync {
                documents: vec![],
                retired: vec![],
            }),
            prompt: Some(Err(acp::Error {
                kind: acp::ErrorKind::NoResponse(Box::new(hbs_rpc::EndReason::StdoutClosed)),
                message: None,
                cleanup: None,
            })),
            collection: None,
            extras: vec![],
            cancelled: true,
            usable: false,
        })),
    );
    let snapshot = updates.snapshot();
    assert!(!snapshot.turns.back().unwrap().cancellation_confirmed());
    assert!(matches!(snapshot.stage, Stage::Unusable));
}
