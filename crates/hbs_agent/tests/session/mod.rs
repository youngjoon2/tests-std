use futures::{StreamExt, executor::block_on};
use hbs_agent::{
    Attachment, AttachmentId, DocumentResult,
    acp::{
        Decision, DecisionResult, Denial, Event, Events, Launch, LaunchConfirmation, Resolution,
        StopReason,
    },
    conversation::{Conversation, Open, Step},
};
use hbs_testkit::{Limits, Role, peer, supervise};
use hbs_text::{TextBuffer, TextDocument};
use hbs_wire::knowledge::Snapshot;
use std::{fs, path::Path, time::Duration};

const TRANSCRIPT: &str = include_str!("../../../../fixtures/s6/acp/supervised-turn.script");
const LIMITS: Limits = Limits {
    case: Duration::from_secs(30),
    reap: Duration::from_secs(5),
};
async fn permission(events: &mut Events) -> (hbs_agent::acp::Permission, Resolution) {
    while let Some(event) = events.next().await {
        match event {
            Event::Permission {
                permission,
                resolution,
            } => return (permission, resolution),
            Event::Update { .. } => {
                let decoded = hbs_agent::acp::DisplayEvent::decode(std::sync::Arc::new(event));
                assert!(
                    matches!(decoded.content,hbs_agent::acp::DisplayContent::ToolCall(call) if call.id=="run")
                );
            }
            Event::Transport(_) => continue,
            other => panic!("unexpected session event: {other:?}"),
        }
    }
    panic!("session ended before permission")
}

#[test]
fn scripted_session_reviews_only_the_copy_refuses_execute_and_cancels_once() {
    if supervise(
        "session::scripted_session_reviews_only_the_copy_refuses_execute_and_cancels_once",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let home = std::env::current_dir().unwrap();
    let workspace = home.join("edits");
    let knowledge = home.join("knowledge");
    fs::create_dir(&workspace).unwrap();
    fs::create_dir(&knowledge).unwrap();
    let snapshot_path = knowledge.join("snapshot.json");
    let peer_source = std::env::current_exe().unwrap();
    let peer_source = peer_source
        .parent()
        .and_then(Path::parent)
        .unwrap()
        .join("hbs-peer.exe");
    let executable = home.join("scripted-agent.exe");
    fs::copy(peer_source, &executable).unwrap();
    let snapshot = Snapshot::decode(include_bytes!(
        "../../../../fixtures/s6/knowledge/snapshot-v2.json"
    ))
    .unwrap();
    let text = |s: &Path| serde_json::to_string(s.to_str().unwrap()).unwrap();
    let script = TRANSCRIPT
        .replace("%EDIT_DIR%", &text(&workspace))
        .replace("%SERVER%", &text(&executable))
        .replace("%SNAPSHOT%", &text(&snapshot_path));
    fs::write(peer::script_path(&executable), &script).unwrap();
    let opts = Open {
        launch: Launch {
            executable: executable.clone(),
            args: vec![],
            workspace: workspace.clone(),
            environment: vec![],
            confirmation: Some(LaunchConfirmation::UserConfirmedMcpInheritance),
        },
        knowledge_executable: executable.clone(),
        snapshot_path: snapshot_path.clone(),
        snapshot,
        meta: None,
    };
    let before = b"# original\r\n";
    let after = b"# proposed\r\n";
    let original = home.join("original.hbt");
    fs::write(&original, before).unwrap();
    let buffer = TextBuffer::new(TextDocument::parse(before).unwrap());
    let attachment = Attachment {
        id: AttachmentId(4),
        name: "edit.hbt".into(),
        revision: buffer.revision(),
        document: buffer.snapshot(),
    };
    block_on(async {
        let opening = Conversation::open(opts).await.unwrap();
        let mut events = opening.events;
        let mut conversation = opening.completion.await.unwrap();
        assert_eq!(conversation.session.id, "example");
        let prompt =
            serde_json::value::to_raw_value(&hbs_wire::acp::prompt_text("review")).unwrap();
        let mut turn = conversation
            .turn(vec![attachment.clone()], std::slice::from_ref(&prompt))
            .unwrap();
        let (request, resolution) = permission(&mut events).await;
        assert!(matches!(resolution, Resolution::AwaitingDecision));
        assert_eq!(request.tool_call_id, "edit");
        let copy = workspace.join("edit.hbt");
        assert_eq!(fs::read(&copy).unwrap(), before);
        fs::write(&copy, after).unwrap();
        let decision = turn
            .decide(request.token, Decision::Select("once".into()))
            .unwrap()
            .await;
        assert!(matches!(decision,DecisionResult::Replied(reply) if reply.written.is_ok()));
        let (merged, resolution) = permission(&mut events).await;
        assert_eq!(merged.title.as_deref(), Some("Example operation"));
        assert!(
            matches!(resolution,Resolution::Rejected{reason:Denial::Execute,reply} if reply.written.is_ok())
        );
        let report = turn.await.unwrap();
        assert_eq!(
            report.prompt.unwrap().unwrap().stop_reason,
            StopReason::EndTurn
        );
        let collected = report.collection.unwrap().unwrap();
        let DocumentResult::Proposal(proposal) = &collected.documents[0].result else {
            panic!("changed copy missing")
        };
        assert_eq!(proposal.base_revision, buffer.revision());
        assert_eq!(proposal.base.as_bytes(), before);
        assert_eq!(proposal.target.as_bytes(), after);
        assert_eq!(fs::read(&original).unwrap(), before);
        let mut turn = conversation.turn(vec![attachment], &[prompt]).unwrap();
        let (_, resolution) = permission(&mut events).await;
        assert!(matches!(resolution, Resolution::AwaitingDecision));
        let cancelled = turn.cancel().unwrap().await;
        assert!(cancelled.notification.is_ok());
        assert_eq!(cancelled.permissions.len(), 1);
        let report = turn.await.unwrap();
        assert!(report.cancelled);
        assert_eq!(
            report.prompt.unwrap().unwrap().stop_reason,
            StopReason::Cancelled
        );
        let close = conversation.close().await;
        assert!(matches!(close.process, Step::Finished(Ok(_))));
        assert!(matches!(close.workspace, Step::Finished(Ok(()))));
        assert!(matches!(close.snapshot, Step::Finished(Ok(()))));
    });
    assert!(!workspace.exists());
    assert!(!snapshot_path.exists());
    assert_eq!(fs::read(&original).unwrap(), before);
    let journal = fs::read_to_string(peer::journal_path(&executable)).unwrap();
    let observed: Vec<serde_json::Value> = journal
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let expected: Vec<serde_json::Value> = script
        .lines()
        .filter_map(|l| l.strip_prefix("> "))
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(observed, expected);
}

#[test]
fn configuration_sends_only_the_current_peer_choice_and_replaces_its_list() {
    use hbs_agent::acp::{Client, ConfigControl, ErrorKind, SessionOptions};
    if supervise(
        "session::configuration_sends_only_the_current_peer_choice_and_replaces_its_list",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let cwd = std::env::current_dir().unwrap();
    let executable = cwd.join("scripted-config.exe");
    let binary = std::env::current_exe().unwrap();
    fs::copy(
        binary
            .parent()
            .and_then(Path::parent)
            .unwrap()
            .join("hbs-peer.exe"),
        &executable,
    )
    .unwrap();
    let script = include_str!("../../../../fixtures/s6/acp/config.script").replace(
        "%EDIT_DIR%",
        &serde_json::to_string(cwd.to_str().unwrap()).unwrap(),
    );
    fs::write(peer::script_path(&executable), &script).unwrap();
    block_on(async {
        let (mut client, mut events) = Client::launch(Launch {
            executable: executable.clone(),
            args: vec![],
            environment: vec![],
            workspace: cwd,
            confirmation: Some(LaunchConfirmation::UserConfirmedMcpInheritance),
        })
        .await
        .unwrap();
        client.initialize().unwrap().await.unwrap();
        let session = client
            .new_session(SessionOptions::default())
            .unwrap()
            .await
            .unwrap();
        let options = session.config.unwrap();
        assert_eq!(options.len(), 2);
        assert!(
            matches!(&options[0].control,ConfigControl::Select{choices,..} if choices.len()==2 && choices[1].group.as_deref()==Some("Example group"))
        );
        assert!(
            matches!(&options[1].control,ConfigControl::Unknown{raw,..} if raw.contains("\"custom\":12"))
        );
        assert!(matches!(
            client
                .set_config("engine", "unreported")
                .await
                .unwrap_err()
                .kind,
            ErrorKind::OptionNotSelectable
        ));
        let replacement = client.set_config("engine", "large").await.unwrap().unwrap();
        assert_eq!(replacement.len(), 1);
        assert!(replacement[0].offers("large"));
        assert!(!replacement[0].offers("light"));
        while let Some(event) = events.next().await {
            if matches!(event, Event::Update { .. }) {
                break;
            }
        }
        assert_eq!(client.configuration(), Some(vec![]));
        assert!(matches!(
            client.set_config("engine", "large").await.unwrap_err().kind,
            ErrorKind::OptionNotSelectable
        ));
        client.close().await.unwrap();
    });
    let actual: Vec<serde_json::Value> = fs::read_to_string(peer::journal_path(&executable))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let expected: Vec<serde_json::Value> = script
        .lines()
        .filter_map(|l| l.strip_prefix("> "))
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(actual, expected);
}

mod control;
mod lifecycle;
