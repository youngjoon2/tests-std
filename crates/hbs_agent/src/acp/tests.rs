// Deterministic malformed-input survey and in-flight request boundary.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use hbs_rpc::Message;

#[test]
fn hand_turn_retains_speaker_content_and_serializes_the_named_execute_refusal() {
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
    assert_eq!(
        hbs_wire::acp::permission_reply(reject_option(&permission).as_deref()),
        body
    );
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
                scopes: policy::TurnScopes::default(),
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

#[test]
fn scope_updates_replace_only_present_fields_and_expire_with_the_turn() {
    let raw = include_str!("../../../../fixtures/s6/acp/id-only-permission.json");
    let permission =
        || wire::permission(&Message::parse(raw.as_bytes()).unwrap(), PermissionToken(2)).unwrap();
    let root = std::path::Path::new(r"C:\EXAMPLE\copies");
    let mut scopes = policy::TurnScopes::default();
    let mut p = permission();
    assert_eq!(scopes.permission(&mut p), None);
    assert_eq!(policy::denial(&p, root), Some(Denial::UnknownKind));
    let update = |kind: Option<&str>, paths: Option<Vec<String>>| {
        Ok((
            "example".into(),
            policy::Scope {
                kind: kind.map(str::to_owned),
                title: None,
                locations: paths,
            },
        ))
    };
    scopes.remember(update(
        Some("other"),
        Some(vec![r"C:\EXAMPLE\elsewhere".into()]),
    ));
    scopes.remember(update(Some("read"), None));
    let mut p = permission();
    scopes.permission(&mut p);
    assert_eq!(policy::denial(&p, root), Some(Denial::OutsideWorkspace));
    scopes.remember(update(Some("other"), Some(Vec::new())));
    assert_eq!(scopes.current_denial("example", root), None);
    scopes.remember(update(Some("future"), None));
    assert_eq!(
        scopes.current_denial("example", root),
        Some(Denial::UnknownKind)
    );
    assert_eq!(
        policy::TurnScopes::default().current_denial("example", root),
        Some(Denial::ScopeUnavailable)
    );
}

/// FR-FNB-29: an `edit`, `delete` or `move` request that does not say where it acts (no
/// locations, or an empty list) is refused, since nothing shows it stays in the copy folder;
/// one whose every location is inside the copy is offered. Kinds that change no file need no
/// location, and a location outside the copy is still refused as outside. Catches the request
/// without a location that was offered with its allow choice.
#[test]
fn a_file_change_without_a_location_in_the_copy_is_refused() {
    let raw = include_str!("../../../../fixtures/s6/acp/id-only-permission.json");
    let root = std::path::Path::new(r"C:\EXAMPLE\copies");
    let inside = vec![r"C:\EXAMPLE\copies\example.hbt".to_owned()];
    let outside = vec![r"C:\EXAMPLE\elsewhere\example.hbt".to_owned()];
    let judged = |kind: &str, locations: Option<Vec<String>>| {
        let mut p =
            wire::permission(&Message::parse(raw.as_bytes()).unwrap(), PermissionToken(3)).unwrap();
        p.kind = Some(kind.to_owned());
        p.locations = locations;
        policy::denial(&p, root)
    };
    for kind in [acp_names::EDIT, acp_names::DELETE, acp_names::MOVE] {
        assert_eq!(judged(kind, None), Some(Denial::NoLocation), "{kind}");
        assert_eq!(
            judged(kind, Some(Vec::new())),
            Some(Denial::NoLocation),
            "{kind}"
        );
        assert_eq!(judged(kind, Some(inside.clone())), None, "{kind}");
        assert_eq!(
            judged(kind, Some(outside.clone())),
            Some(Denial::OutsideWorkspace),
            "{kind}"
        );
    }
    for kind in [
        acp_names::READ,
        acp_names::SEARCH,
        acp_names::THINK,
        acp_names::FETCH,
        acp_names::SWITCH_MODE,
        acp_names::OTHER,
    ] {
        assert_eq!(judged(kind, None), None, "{kind}");
    }
    // The same rule on the turn's merged scope: a later update that names the copy offers it.
    let mut scopes = policy::TurnScopes::default();
    let update = |paths: Option<Vec<String>>| {
        Ok((
            "example".into(),
            policy::Scope {
                kind: Some(acp_names::EDIT.into()),
                title: None,
                locations: paths,
            },
        ))
    };
    scopes.remember(update(None));
    assert_eq!(
        scopes.current_denial("example", root),
        Some(Denial::NoLocation)
    );
    scopes.remember(update(Some(inside)));
    assert_eq!(scopes.current_denial("example", root), None);
}

#[test]
fn a_minimal_initialize_response_has_empty_capabilities_and_claude_strict_meta_is_transmitted() {
    let minimal = include_str!("../../../../fixtures/s6/acp/minimal-init.json");
    let init = ReplayDecoder::initialization(minimal).unwrap();
    assert_eq!(init.capabilities.get(), "{}");
    let options = SessionOptions {
        mcp_servers: vec![],
        meta: Some(
            hbs_rpc::RawValue::from_string(hbs_wire::acp::CLAUDE_STRICT_META.into()).unwrap(),
        ),
    };
    let body = wire::session_params("example-copy", &options).unwrap();
    assert_eq!(
        body.get(),
        include_str!("../../../../fixtures/s6/acp/claude-session.json")
    );
}
