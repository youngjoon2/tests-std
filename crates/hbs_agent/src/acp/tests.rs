// Deterministic malformed-input survey and in-flight request boundary.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use hbs_rpc::Message;

#[test]
fn hand_turn_retains_speaker_content_and_rejects_execute_even_with_a_permission_card() {
    let mut lines = include_str!("../../../../fixtures/s6/acp/turn-v1.jsonl").lines();
    let init_request = Message::parse(lines.next().unwrap().as_bytes()).unwrap();
    assert_eq!(
        wire::initialize_params().unwrap().get(),
        init_request.field("params").unwrap().get()
    );
    ReplayDecoder::initialization(lines.next().unwrap()).unwrap();
    let session = ReplayDecoder::session(lines.next().unwrap()).unwrap();
    assert_eq!(session.id, "example-session");
    let mut replay = ReplayDecoder::new(session.id);
    let chunk = DisplayEvent::decode(Arc::new(replay.event(lines.next().unwrap()).unwrap()));
    assert!(matches!(chunk.content,DisplayContent::Chunk(MessageChunk {
        speaker:Speaker::Agent,content:ContentBlock::Text(ref text), ..
    }) if text=="예시 답"));
    let Event::Permission { permission, .. } = replay.event(lines.next().unwrap()).unwrap() else {
        panic!("expected permission")
    };
    assert_eq!(
        policy::denial(&permission, std::path::Path::new("example-copy")),
        Some(Denial::Execute)
    );
    assert_eq!(reject_option(&permission).as_deref(), Some("reject"));
    let refusal = Message::parse(lines.next().unwrap().as_bytes()).unwrap();
    let body: serde_json::Value =
        serde_json::from_str(refusal.field("result").unwrap().get()).unwrap();
    assert_eq!(body["outcome"]["optionId"], "reject");
    assert_eq!(
        ReplayDecoder::turn(lines.next().unwrap())
            .unwrap()
            .stop_reason,
        StopReason::EndTurn
    );
    assert_eq!(lines.next(), None);
}
#[test]
fn duplicate_cancellation_depends_on_response_state_not_caller_polling() {
    // Interface 9: AlreadyCancelled belongs to an active turn. Completion is
    // observed from the shared response even if the caller has not polled it.
    let (complete, response_receiver) = futures::channel::oneshot::channel();
    let pending_response = async move { response_receiver.await.unwrap() }
        .boxed()
        .shared();
    let caller_response = pending_response.clone();
    let mut client = Client {
        state: Arc::new(Mutex::new(State {
            connection: None, // Both rejection paths must stop before any IO.
            phase: Phase::Ready,
            workspace: "synthetic-workspace".into(),
            session: None,
            opening_response: None,
            config: None,
            config_stamp: Arc::new(()),
            active: Some(Active {
                response: pending_response,
                cancelled: true,
            }),
            turn_cancelled: true,
            permissions: BTreeMap::new(),
            peer_ids: BTreeMap::new(),
            next_token: 1,
        })),
        pid: 0,
    };
    assert!(matches!(
        client.cancel(),
        Err(Error {
            kind: ErrorKind::AlreadyCancelled,
            ..
        })
    ));
    complete
        .send(Ok(Message::parse(include_bytes!(
            "../../../../fixtures/s6/acp/cancelled.json"
        ))
        .unwrap()))
        .unwrap();
    assert!(matches!(
        client.cancel(),
        Err(Error {
            kind: ErrorKind::WrongPhase,
            ..
        })
    ));
    assert!(client.is_cancelled());
    assert_eq!(
        wire::turn(caller_response.now_or_never().unwrap().unwrap())
            .unwrap()
            .stop_reason,
        StopReason::Cancelled
    );
}
