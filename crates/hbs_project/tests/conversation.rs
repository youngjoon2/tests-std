#![cfg(windows)]
#![allow(clippy::unwrap_used, clippy::expect_used)]
use futures::FutureExt;
use hbs_agent::{PromptScope, acp, conversation as agent};
use hbs_project::{conversation::*, service::*};
use serde_json::{Value, json};
use std::{fs, sync::Arc};
#[path = "../fixtures/conversation.rs"]
mod fixture;
#[path = "../../hbs_agent/tests/acp_support/peer.rs"]
mod peer;
#[allow(dead_code)]
#[path = "../../hbs_agent/tests/acp_support/mod.rs"]
mod support;

#[test]
fn process_free_injection_gates_confirmation_knowledge_and_queue() {
    let manual = fixture::Manual::default();
    let h = fixture::Harness::new(Some(Arc::new(manual.clone())));
    let duplicate =
        h.cx.update(|cx| {
            h.workspace.update(cx, |w, cx| {
                w.conversation(
                    &h.supply,
                    &hbs_project::settings::SettingsLocations {
                        settings_directory: Ok(h.tree.0.join("settings")),
                        local_app_data: Ok(h.tree.0.clone()),
                    },
                    cx,
                )
            })
        })
        .unwrap();
    assert_eq!(duplicate, h.service);
    assert!(matches!(
        h.open(h.request(), false),
        Err(Rejection::ConfirmationRequired)
    ));
    assert!(matches!(
        h.open(h.request(), true),
        Err(Rejection::Knowledge { .. })
    ));
    h.cx.run_until_parked();
    assert_eq!(manual.0.lock().unwrap().opens, 0);
    assert!(!h.tree.0.join("hbstudio").exists());
    h.load(true);
    h.open(h.request(), true).unwrap();
    h.cx.run_until_parked();
    assert!(matches!(
        h.open(h.request(), true),
        Err(Rejection::AlreadyOpen)
    ));
    let first = h
        .send(Draft {
            message: "first".into(),
            attachments: vec![],
        })
        .unwrap()
        .unwrap();
    h.cx.run_until_parked();
    assert!(
        h.send(Draft {
            message: "queued".into(),
            attachments: vec![]
        })
        .unwrap()
        .is_none()
    );
    assert!(matches!(
        h.send(Draft {
            message: "second queued".into(),
            attachments: vec![]
        }),
        Err(Rejection::QueueFull)
    ));
    h.cx.update(|cx| {
        h.service.update(cx, |s, cx| {
            s.edit_queued(
                Draft {
                    message: "edited".into(),
                    attachments: vec![],
                },
                cx,
            )
        })
    })
    .unwrap();
    h.cx.update(|cx| {
        h.service.update(cx, |s, cx| {
            s.send_now(cx).unwrap();
            s.send_now(cx).unwrap();
        })
    });
    h.cx.run_until_parked();
    assert_eq!(manual.0.lock().unwrap().cancellations, 1);
    assert_eq!(manual.0.lock().unwrap().turns.len(), 1);
    let updates = manual.0.lock().unwrap().updates.clone().unwrap();
    updates.finish(
        first,
        Ok(Arc::new(agent::TurnReport {
            workspace: "C:\\fictional".into(),
            attachments: vec![],
            preparation: Ok(hbs_agent::Resync {
                documents: vec![],
                retired: vec![],
            }),
            prompt: None,
            collection: None,
            extras: vec![],
            cancelled: false,
            usable: true,
        })),
    );
    h.cx.run_until_parked();
    assert_eq!(manual.0.lock().unwrap().turns[1].message, "edited");
    h.send(Draft {
        message: "delete me".into(),
        attachments: vec![],
    })
    .unwrap();
    h.cx.update(|cx| h.service.update(cx, |s, cx| s.delete_queued(cx)));
    assert!(h.cx.read(|cx| h.service.read(cx).queued().is_none()));
    h.close();
    h.cx.run_until_parked();
    assert!(matches!(
        h.open(h.request(), false),
        Err(Rejection::ConfirmationRequired)
    ));
    assert_eq!(manual.0.lock().unwrap().opens, 1);
}

fn scripted(h: &fixture::Harness, turns: Value) -> LaunchRequest {
    let mut plan = support::plan(turns);
    plan["journal"] = json!(h.tree.0.join("journal.jsonl"));
    plan["startup_probe"] = json!(h.tree.0.join("startup.json"));
    fs::write(h.tree.0.join("plan.json"), plan.to_string()).unwrap();
    let mut request = h.request();
    request.executable = std::env::current_exe().unwrap();
    request.args = ["--exact", "peer::entry", "--nocapture", "--quiet"]
        .map(Into::into)
        .into();
    request.environment = vec![(
        "HBS_TEST_ACP_PLAN".into(),
        h.tree.0.join("plan.json").into_os_string(),
    )];
    request.knowledge_executable = std::env::current_exe().unwrap();
    request
}
fn journal(h: &fixture::Harness) -> Vec<Value> {
    fs::read_to_string(h.tree.0.join("journal.jsonl"))
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect()
}
fn turn_done(h: &mut fixture::Harness, id: TurnId) {
    h.until(|s| s.turns.iter().any(|t| t.id == id));
}
fn edit(h: &fixture::Harness, document: &gpui::Entity<OpenDocument>, text: &str) {
    let operation = h.cx.read(|cx| {
        let doc = document.read(cx);
        doc.submit(DocumentCommand::Edit {
            base: Some(doc.snapshot().stamp.clone()),
            edits: vec![hbs_doc::Edit::Replace {
                span: hbs_doc::Span {
                    start: 0,
                    end: doc.snapshot().document.as_bytes().len(),
                },
                text: text.into(),
            }],
        })
    });
    h.cx.run_until_parked();
    operation.now_or_never().unwrap().unwrap();
}

#[test]
fn scripted_conversation_snapshot_unsaved_proposals_permissions_queue_and_cleanup() {
    let _serial = support::serial();
    if support::bounded::supervise("t093-conversation-tests") {
        return;
    }
    let mut h = fixture::Harness::new(None);
    h.load(true);
    let base = "# saved\n1,1,Fake,,,one\n1,2,Fake,,,keep\n1,3,Fake,,,three\n";
    let unsaved = base.replace("saved", "unsaved");
    let changed = unsaved
        .replace("one", "changed")
        .replace("three", "⟦미확정: 사용자 확인⟧");
    let doc = h.document(base);
    edit(&h, &doc, &unsaved);
    let attached = h.attach(&doc, PromptScope::WholeDocument);
    let name = attached.info().name.clone();
    let attachment_id = attached.info().id;
    let request = scripted(
        &h,
        json!([
            [ {"assert_file":{"path":name,"content":unsaved}}, {"write":{"path":name,"content":changed}},
              {"write":{"path":"unattached.txt","content":"FAKE extra"}},
              {"send":support::update("agent_message_chunk")},
              {"send":support::update("tool_call")},
              {"send":r#"{"jsonrpc":"2.0","method":"_future","params":{"n":1.23000}}"#},
              {"result":r#"{"stopReason":"end_turn"}"#} ],
            [ {"send":support::permission("permission-one", "edit", &[], true)}, {"receive":1}, {"result":r#"{"stopReason":"end_turn"}"#} ],
            [ {"send":support::permission("permission-two", "edit", &[], true)}, {"receive":2}, {"result":r#"{"stopReason":"cancelled"}"#} ],
            [ {"result":r#"{"stopReason":"new_reason"}"#} ],
            [ {"exit":7} ]
        ]),
    );
    h.open(request, true).unwrap();
    h.until(|s| matches!(s.stage, Stage::Open));
    let opened = h.snapshot().opened.unwrap();
    let startup_wire = journal(&h);
    let new_session = startup_wire
        .iter()
        .find(|message| message["method"] == "session/new")
        .unwrap();
    assert_eq!(
        new_session["params"]["mcpServers"][0]["args"],
        json!(["--snapshot", opened.snapshot_path])
    );
    let encoded = fs::read(&opened.snapshot_path).unwrap();
    let decoded = hbs_knowledge_mcp::decode_snapshot(&encoded).unwrap();
    let original =
        h.cx.read(|cx| h.supply.read(cx).snapshot().loaded.clone().unwrap());
    let expected = hbs_knowledge_mcp::Snapshot {
        catalog: (*original.catalog).clone(),
        surrogate: hbs_knowledge_mcp::Surrogate::Declared {
            scenario: original.surrogate.clone().unwrap(),
        },
    };
    assert_eq!(
        hbs_knowledge_mcp::encode_snapshot(&decoded).unwrap(),
        hbs_knowledge_mcp::encode_snapshot(&expected).unwrap()
    );
    assert_eq!(
        decoded.surrogate,
        hbs_knowledge_mcp::Surrogate::Declared {
            scenario: original.surrogate.clone().unwrap()
        }
    );
    let startup: Value =
        serde_json::from_slice(&fs::read(h.tree.0.join("startup.json")).unwrap()).unwrap();
    assert_eq!(startup["cwd"], json!(opened.workspace));
    assert_eq!(startup["entries"], json!([hbs_agent::WORKSPACE_MARKER]));
    h.cx.update(|cx| h.supply.update(cx, |s, cx| s.reload(cx)))
        .unwrap();
    h.cx.run_until_parked();
    h.loaded(false);
    assert!(h.cx.read(|cx| h.service.read(cx).knowledge_changed()));
    assert_eq!(fs::read(&opened.snapshot_path).unwrap(), encoded);
    let first = h
        .send(Draft {
            message: "unsaved proposal".into(),
            attachments: vec![attached],
        })
        .unwrap()
        .unwrap();
    turn_done(&mut h, first);
    h.until(|snapshot| snapshot.events.iter().any(|event| matches!(event.event.as_ref(), acp::Event::UnknownNotification(message) if message.raw().contains("_future"))));
    let snap = h.snapshot();
    let result = snap
        .turns
        .iter()
        .find(|t| t.id == first)
        .unwrap()
        .result
        .as_ref()
        .unwrap();
    assert!(!result.cancelled);
    assert!(result.extras.iter().any(|extra| {
        extra
            .path
            .file_name()
            .is_some_and(|name| name == "unattached.txt")
    }));
    assert_eq!(
        result
            .collection
            .as_ref()
            .unwrap()
            .as_ref()
            .unwrap()
            .documents
            .len(),
        1
    );
    let events: Vec<_> = snap
        .events
        .iter()
        .filter_map(|e| match e.event.as_ref() {
            acp::Event::Update { kind, .. } => Some(format!("{kind:?}")),
            acp::Event::UnknownNotification(m) => Some(m.raw().into()),
            _ => None,
        })
        .collect();
    assert!(events[0].contains("agent_message_chunk"));
    assert!(events[1].contains("tool_call"));
    assert!(events[2].contains("1.23000"));
    assert!(snap.usage.is_none());
    let proposal = &snap.turns[0].proposals[&attachment_id];
    assert_eq!(proposal.diff().base_source(), unsaved);
    let marked = proposal.unknown_markers()[0].change_index;
    let all: Vec<_> = (0..proposal.diff().changes().len()).collect();
    let applied = h.cx.update(|cx| {
        h.service
            .update(cx, |s, cx| s.apply(first, attachment_id, all.clone(), cx))
    });
    h.cx.run_until_parked();
    assert!(
        matches!(applied.now_or_never().unwrap(), ApplyResult::Applied(Ok(receipt)) if matches!(&receipt.result, OperationResult::Edited(Err(ServiceError::Proposal(hbs_agent::ApplyError::Unconfirmed { .. })))))
    );
    let safe: Vec<_> = all.into_iter().filter(|n| *n != marked).collect();
    let applied = h.cx.update(|cx| {
        h.service
            .update(cx, |s, cx| s.apply(first, attachment_id, safe, cx))
    });
    h.cx.run_until_parked();
    assert!(
        matches!(applied.now_or_never().unwrap(), ApplyResult::Applied(Ok(receipt)) if matches!(receipt.result, OperationResult::Edited(Ok(_))))
    );
    let undo = h.cx.read(|cx| doc.read(cx).submit(DocumentCommand::Undo));
    h.cx.run_until_parked();
    undo.now_or_never().unwrap().unwrap();
    assert_eq!(
        h.cx.read(|cx| doc.read(cx).snapshot().document.source().to_string()),
        unsaved
    );
    assert!(matches!(
        h.cx.read(|cx| h
            .service
            .read(cx)
            .proposal_availability(first, attachment_id, cx))
            .unwrap(),
        ProposalAvailability::Stale
    ));
    let stale = h.cx.update(|cx| {
        h.service
            .update(cx, |s, cx| s.apply(first, attachment_id, vec![0], cx))
    });
    h.cx.run_until_parked();
    assert!(
        matches!(stale.now_or_never().unwrap(), ApplyResult::Applied(Ok(r)) if matches!(r.result, OperationResult::Edited(Err(ServiceError::Stale { .. }))))
    );
    let second = h
        .send(Draft {
            message: "permission".into(),
            attachments: vec![],
        })
        .unwrap()
        .unwrap();
    h.until(|s| {
        s.active
            .as_ref()
            .is_some_and(|a| !a.pending_permissions.is_empty())
    });
    let token = h.snapshot().active.unwrap().pending_permissions[0].token;
    assert!(matches!(
        h.cx.update(|cx| h.service.update(cx, |s, cx| s.decide(
            first,
            token,
            acp::Decision::Select("yes".into()),
            cx
        ))),
        Err(Rejection::PermissionNotPending)
    ));
    assert!(matches!(
        h.cx.update(|cx| h.service.update(cx, |s, cx| s.decide(
            second,
            token,
            acp::Decision::Select("always".into()),
            cx
        ))),
        Err(Rejection::OptionNotSelectable)
    ));
    h.cx.update(|cx| {
        h.service.update(cx, |s, cx| {
            s.decide(second, token, acp::Decision::Select("yes".into()), cx)
        })
    })
    .unwrap();
    turn_done(&mut h, second);
    assert!(
        matches!(&h.snapshot().turns.back().unwrap().controls.as_ref().unwrap().decisions[0].result, Ok(acp::DecisionResult::Replied(reply)) if reply.written.is_ok())
    );
    let third = h
        .send(Draft {
            message: "cancel".into(),
            attachments: vec![],
        })
        .unwrap()
        .unwrap();
    h.until(|s| {
        s.active
            .as_ref()
            .is_some_and(|a| !a.pending_permissions.is_empty())
    });
    h.send(Draft {
        message: "next".into(),
        attachments: vec![],
    })
    .unwrap();
    h.cx.update(|cx| {
        h.service.update(cx, |s, cx| {
            s.send_now(cx).unwrap();
            s.send_now(cx).unwrap();
        })
    });
    h.until(|s| s.turns.iter().any(|t| t.id == TurnId(third.0 + 1)));
    let snap = h.snapshot();
    let cancelled = snap.turns.iter().find(|t| t.id == third).unwrap();
    assert!(
        cancelled
            .controls
            .as_ref()
            .unwrap()
            .cancellation
            .requested()
    );
    assert!(cancelled.result.as_ref().unwrap().cancelled);
    assert!(
        !snap
            .turns
            .back()
            .unwrap()
            .result
            .as_ref()
            .unwrap()
            .cancelled
    );
    assert!(
        matches!(&snap.turns.back().unwrap().result.as_ref().unwrap().prompt, Some(Ok(result)) if result.stop_reason == acp::StopReason::Unknown("new_reason".into()))
    );
    let wire = journal(&h);
    assert_eq!(
        wire.iter()
            .filter(|m| m["method"] == "session/cancel")
            .count(),
        1
    );
    assert_eq!(
        wire.iter()
            .filter(|m| m["result"]["outcome"]["outcome"] == "cancelled")
            .count(),
        1
    );
    let last = h
        .send(Draft {
            message: "disconnect".into(),
            attachments: vec![],
        })
        .unwrap()
        .unwrap();
    turn_done(&mut h, last);
    let snap = h.snapshot();
    assert!(matches!(snap.stage, Stage::Unusable));
    assert!(
        matches!(&snap.turns.back().unwrap().result.as_ref().unwrap().prompt, Some(Err(e)) if matches!(e.kind, acp::ErrorKind::NoResponse(_)) && e.cleanup.is_some())
    );
    assert!(matches!(
        h.send(Draft {
            message: "refused".into(),
            attachments: vec![]
        }),
        Err(Rejection::ConversationUnavailable)
    ));
    h.cx.update(|cx| h.project.update(cx, |p, cx| p.close(&doc, cx)));
    let reopened = h.cx.update(|cx| {
        h.project
            .update(cx, |p, cx| p.open(h.tree.0.join("original.csv"), cx))
    });
    h.cx.run_until_parked();
    assert_ne!(reopened.now_or_never().unwrap().unwrap(), doc);
    let closed_apply = h.cx.update(|cx| {
        h.service
            .update(cx, |s, cx| s.apply(first, attachment_id, vec![0], cx))
    });
    assert!(matches!(
        closed_apply.now_or_never().unwrap(),
        ApplyResult::Rejected(Rejection::DocumentClosed)
    ));
    assert!(matches!(
        h.cx.read(|cx| h
            .service
            .read(cx)
            .proposal_availability(first, attachment_id, cx))
            .unwrap(),
        ProposalAvailability::DocumentClosed
    ));
    h.close();
    h.until(|s| matches!(s.stage, Stage::Ended));
    let close = h.snapshot().close.unwrap();
    assert!(matches!(close.process, agent::Step::Finished(Ok(_))));
    assert!(matches!(close.workspace, agent::Step::Finished(Ok(()))));
    assert!(matches!(close.snapshot, agent::Step::Finished(Ok(()))));
    assert!(!opened.workspace.exists());
    assert!(!opened.snapshot_path.exists());
}

#[test]
fn unavailable_locations_failed_knowledge_and_oversized_snapshot_never_launch() {
    use hbs_project::settings::SettingsProblem;
    for location in [
        Err(SettingsProblem::location("FAKE missing known folder")),
        Ok(std::path::absolute(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../target/t093-fictional-missing-base"),
        )
        .unwrap()),
    ] {
        let mut h = fixture::Harness::with_local(None, Some(location));
        h.load(false);
        h.open(h.request(), true).unwrap();
        h.until(|s| matches!(s.stage, Stage::OpenFailed(_)));
        assert!(
            matches!(h.snapshot().stage, Stage::OpenFailed(e) if matches!(e.as_ref(), OpenFailure::Location(_)))
        );
        assert!(!h.tree.0.join("hbstudio").exists());
    }
    let mut h = fixture::Harness::new(None);
    h.load(false);
    h.cx.update(|cx| h.supply.update(cx, |s, cx| s.reload(cx)))
        .unwrap();
    h.cx.run_until_parked();
    assert!(matches!(
        h.open(h.request(), true),
        Err(Rejection::Knowledge {
            state: hbs_project::knowledge::KnowledgeState::Querying,
            ..
        })
    ));
    h.queries.respond(b"{broken");
    h.cx.run_until_parked();
    assert!(matches!(
        h.open(h.request(), true),
        Err(Rejection::Knowledge {
            state: hbs_project::knowledge::KnowledgeState::Failed,
            ..
        })
    ));
    assert!(!h.tree.0.join("hbstudio").exists());
    h.cx.update(|cx| h.supply.update(cx, |s, cx| s.reload(cx)))
        .unwrap();
    h.cx.run_until_parked();
    h.queries.succeed(false);
    h.cx.run_until_parked();
    // A small fixed test budget, just over the snapshot's 64 KiB contract.
    let bytes = fixture::knowledge::bytes(hbs_project::knowledge::KnowledgeQuery::Catalog, false);
    let mut catalog: Value = serde_json::from_slice(bytes).unwrap();
    catalog["commands"][0]["effect"] = json!("x".repeat(65_537));
    h.queries.respond(&serde_json::to_vec(&catalog).unwrap());
    h.cx.run_until_parked();
    h.queries.succeed(false);
    h.cx.run_until_parked();
    h.open(h.request(), true).unwrap();
    h.until(|s| matches!(s.stage, Stage::OpenFailed(_)));
    assert!(
        matches!(h.snapshot().stage, Stage::OpenFailed(e) if matches!(e.as_ref(), OpenFailure::Agent(agent::OpenError { cause: agent::OpenFailure::SnapshotEncoding(error), .. }) if error.kind == hbs_knowledge_mcp::SnapshotErrorKind::TooLarge))
    );
    assert!(matches!(h.snapshot().empty_root_cleanup, Some(Ok(()))));
    assert_eq!(
        fs::read_dir(h.tree.0.join("hbstudio/conversations"))
            .unwrap()
            .count(),
        0
    );
}

#[test]
fn scripted_scope_format_idle_permission_cancelled_proposal_and_fresh_directory() {
    let _serial = support::serial();
    if support::bounded::supervise("t093-conversation-tests") {
        return;
    }
    let mut h = fixture::Harness::new(None);
    h.load(false);
    let doc = h.document("1,1,Fake,,,base\n");
    let invalid = h.attach(
        &doc,
        PromptScope::Selected(vec![hbs_agent::ScopeItem::TestCase(99)]),
    );
    let valid = h.attach(&doc, PromptScope::WholeDocument);
    let id = valid.info().id;
    let name = valid.info().name.clone();
    let request = scripted(
        &h,
        json!([
            [{"result":r#"{"stopReason":"end_turn"}"#}, {"send":support::permission("idle-permission", "edit", &[], true)}, {"receive":1}, {"send":r#"{"jsonrpc":"2.0","method":"_fixture/idle-received"}"#}],
            [{"assert_file":{"path":name,"content":"1,1,Fake,,,base\n"}}, {"write":{"path":name,"content":"1,1,Fake,,,cancelled-change\n"}}, {"send":support::permission("cancel-proposal", "edit", &[], true)}, {"receive":2}, {"result":r#"{"stopReason":"cancelled"}"#}]
        ]),
    );
    h.open(request, true).unwrap();
    h.until(|s| matches!(s.stage, Stage::Open));
    let boot = h
        .send(Draft {
            message: "idle barrier".into(),
            attachments: vec![],
        })
        .unwrap()
        .unwrap();
    turn_done(&mut h, boot);
    h.until(|s| s.events.iter().any(|e| matches!(e.event.as_ref(), acp::Event::UnknownNotification(m) if m.raw().contains("_fixture/idle-received"))));
    assert!(h.snapshot().events.iter().any(|e| matches!(
        e.event.as_ref(),
        acp::Event::InactivePermission {
            written: Ok(()),
            ..
        }
    )));
    let opened = h.snapshot().opened.unwrap();
    let invalid_turn = h
        .send(Draft {
            message: "invalid scope".into(),
            attachments: vec![invalid],
        })
        .unwrap()
        .unwrap();
    turn_done(&mut h, invalid_turn);
    assert!(
        matches!(&h.snapshot().turns.back().unwrap().result, Err(TurnFailure::Context(error)) if matches!(error.as_ref(), agent::ContextTurnError::Prompt(hbs_agent::PromptError::UnknownTestCase { tc: 99, .. })))
    );
    assert!(!opened.workspace.join("document-1.csv").exists());
    fs::create_dir(opened.workspace.join(&name)).unwrap();
    let failed_prepare = h
        .send(Draft {
            message: "occupied attachment".into(),
            attachments: vec![valid.clone()],
        })
        .unwrap()
        .unwrap();
    turn_done(&mut h, failed_prepare);
    let failed = h.snapshot().turns.back().unwrap().result.clone().unwrap();
    assert!(failed.prompt.is_none() && failed.collection.is_none());
    assert!(
        failed
            .preparation
            .as_ref()
            .unwrap()
            .documents
            .iter()
            .any(|d| d.result.is_err())
    );
    fs::remove_dir(opened.workspace.join(&name)).unwrap();
    let authoring_path = h.tree.0.join("fake.hbtc");
    fs::write(&authoring_path, "tc 1\n  slot 1\n    Fake\n").unwrap();
    let authoring = h.cx.update(|cx| {
        h.project
            .update(cx, |p, cx| p.open_authoring(authoring_path, cx))
    });
    h.cx.run_until_parked();
    let authoring = authoring.now_or_never().unwrap().unwrap();
    assert!(matches!(
        h.cx.update(|cx| h.service.update(cx, |s, cx| s.capture(
            &OpenedSource::Authoring(authoring),
            PromptScope::WholeDocument,
            cx
        ))),
        Err(Rejection::FormatUndecided)
    ));
    let generated_path = h.tree.0.join("fake.csv");
    fs::write(&generated_path, "1,1,Fake,,,\n").unwrap();
    let generated =
        h.cx.update(|cx| h.project.update(cx, |p, cx| p.open(generated_path, cx)));
    h.cx.run_until_parked();
    let generated = generated.now_or_never().unwrap().unwrap();
    assert!(matches!(
        h.cx.update(|cx| h.service.update(cx, |s, cx| s.capture(
            &OpenedSource::Csv(generated),
            PromptScope::WholeDocument,
            cx
        ))),
        Err(Rejection::FormatUndecided)
    ));
    let turn = h
        .send(Draft {
            message: "cancelled proposal".into(),
            attachments: vec![valid],
        })
        .unwrap()
        .unwrap();
    h.until(|s| {
        s.active
            .as_ref()
            .is_some_and(|a| !a.pending_permissions.is_empty())
    });
    h.cx.update(|cx| h.service.update(cx, |s, cx| s.cancel(cx)))
        .unwrap();
    turn_done(&mut h, turn);
    assert!(h.snapshot().turns.back().unwrap().cancellation_confirmed());
    assert_eq!(
        journal(&h)
            .iter()
            .filter(|m| m["method"] == "session/prompt")
            .count(),
        2
    );
    let applied =
        h.cx.update(|cx| h.service.update(cx, |s, cx| s.apply(turn, id, vec![0], cx)));
    h.cx.run_until_parked();
    assert!(
        matches!(applied.now_or_never().unwrap(), ApplyResult::Applied(Ok(r)) if matches!(r.result, OperationResult::Edited(Ok(_))))
    );
    assert_eq!(
        h.cx.read(|cx| doc.read(cx).snapshot().document.source().to_string()),
        "1,1,Fake,,,cancelled-change\n"
    );
    h.close();
    h.until(|s| matches!(s.stage, Stage::Ended));
    // Files left under the common parent are never reused or removed by opening.
    fs::create_dir(&opened.workspace).unwrap();
    fs::write(opened.workspace.join("foreign"), b"preserve").unwrap();
    fs::write(&opened.snapshot_path, b"foreign snapshot").unwrap();
    let request = scripted(
        &h,
        json!([[{"send":support::permission("close-after-decision", "edit", &[], true)}, {"receive":1}]]),
    );
    assert!(matches!(
        h.open(request.clone(), false),
        Err(Rejection::ConfirmationRequired)
    ));
    h.open(request, true).unwrap();
    h.until(|s| matches!(s.stage, Stage::Open));
    let next = h.snapshot().opened.unwrap();
    assert_ne!(next.workspace, opened.workspace);
    assert_ne!(next.snapshot_path, opened.snapshot_path);
    assert_eq!(
        fs::read(opened.workspace.join("foreign")).unwrap(),
        b"preserve"
    );
    assert_eq!(
        fs::read(&opened.snapshot_path).unwrap(),
        b"foreign snapshot"
    );
    let interrupted = h
        .send(Draft {
            message: "close while pending".into(),
            attachments: vec![],
        })
        .unwrap()
        .unwrap();
    h.until(|snapshot| {
        snapshot
            .active
            .as_ref()
            .is_some_and(|active| !active.pending_permissions.is_empty())
    });
    let permission = h.snapshot().active.unwrap().pending_permissions[0].token;
    h.cx.update(|cx| {
        h.service.update(cx, |service, cx| {
            service
                .decide(
                    interrupted,
                    permission,
                    acp::Decision::Select("yes".into()),
                    cx,
                )
                .unwrap();
            service.close(cx).unwrap();
        })
    });
    h.until(|s| matches!(s.stage, Stage::Ended));
    let closed = h.snapshot().closed_turn.unwrap();
    assert_eq!(closed.id, interrupted);
    assert_eq!(closed.decisions.len(), 1);
    assert!(!h.snapshot().turns.iter().any(|turn| turn.id == interrupted));
    h.cx.update(|cx| h.service.update(cx, |s, cx| s.forget_turn(turn, cx)))
        .unwrap();
    assert!(!h.snapshot().turns.iter().any(|t| t.id == turn));
}

#[test]
fn scripted_authentication_failure_preserves_cleanup_and_raw_error() {
    let _serial = support::serial();
    if support::bounded::supervise("t093-conversation-tests") {
        return;
    }
    let mut h = fixture::Harness::new(None);
    h.load(false);
    let request = scripted(&h, json!([]));
    let path = h.tree.0.join("plan.json");
    let mut plan: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    plan["initialize_error"] =
        json!(r#"{"code":-32000,"message":"FAKE login required","data":{"future":1.23000}}"#);
    fs::write(path, plan.to_string()).unwrap();
    h.open(request, true).unwrap();
    h.until(|s| matches!(s.stage, Stage::OpenFailed(_)));
    let Stage::OpenFailed(error) = h.snapshot().stage else {
        panic!()
    };
    assert!(error.authentication_required());
    let OpenFailure::Agent(error) = error.as_ref() else {
        panic!()
    };
    assert!(
        matches!(&error.cause, agent::OpenFailure::Acp(e) if e.message.as_ref().unwrap().raw().contains("1.23000"))
    );
    assert!(matches!(
        error.cleanup.process,
        agent::Step::Finished(Ok(_))
    ));
    assert!(matches!(
        error.cleanup.workspace,
        agent::Step::Finished(Ok(()))
    ));
    assert!(matches!(
        error.cleanup.snapshot,
        agent::Step::Finished(Ok(()))
    ));
    assert!(!error.cleanup.workspace_path.exists());
    assert!(!error.cleanup.snapshot_path.exists());
}
