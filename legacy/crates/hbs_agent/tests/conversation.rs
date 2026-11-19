//! T046 public coordinator fixture. Only the scripted peer executable is launched.
#![cfg(windows)]
#![allow(clippy::unwrap_used, clippy::expect_used)]
#[path = "acp_support/peer.rs"]
mod peer;
// Shared T032 fixture exports include helpers used only by the ACP suite.
#[allow(dead_code)]
#[path = "acp_support/mod.rs"]
mod support;

use futures::FutureExt;
use hbs_agent::{
    ApplyError, Attachment, AttachmentId, AttachmentScope, DocumentResult, EntryKind, PromptScope,
    ResyncErrorKind, ScopeItem, WORKSPACE_MARKER, WorkspaceErrorKind, acp::*, conversation::*,
    fixtures,
};
use hbs_doc::{Document, Edit, Editor, SlotKey, Span};
use hbs_knowledge_mcp::{Snapshot, Surrogate, decode_snapshot, encode_snapshot, server_args};
use serde_json::{Value, json};
use std::{fs, os::windows::fs::OpenOptionsExt, path::PathBuf};
use support::{Process, bounded, drive, next_permission, permission, raw, text_prompt};

struct Tree {
    root: PathBuf,
    snapshot: PathBuf,
    plan: PathBuf,
    journal: PathBuf,
    probe: PathBuf,
}
impl Tree {
    fn new() -> Self {
        let base = bounded::directory("conversation 한글 공백")
            .canonicalize()
            .unwrap();
        let root = base.join("작업 공간");
        fs::create_dir(&root).unwrap();
        Self {
            root,
            snapshot: base.join("지식 snapshot.json"),
            plan: base.join("plan.json"),
            journal: base.join("journal.jsonl"),
            probe: base.join("startup.json"),
        }
    }
    fn options(&self, turns: Value) -> Open {
        let mut plan = support::plan(turns);
        plan["journal"] = json!(self.journal);
        plan["startup_probe"] = json!(self.probe);
        plan["require_files"] = json!([self.root.join(WORKSPACE_MARKER), self.snapshot]);
        fs::write(&self.plan, plan.to_string()).unwrap();
        Open {
            launch: Launch {
                executable: std::env::current_exe().unwrap(),
                args: ["--exact", "peer::entry", "--nocapture", "--quiet"]
                    .map(Into::into)
                    .into(),
                workspace: self.root.clone(),
                environment: vec![(
                    "HBS_TEST_ACP_PLAN".into(),
                    self.plan.clone().into_os_string(),
                )],
                confirmation: Some(LaunchConfirmation::UserConfirmedMcpInheritance),
            },
            knowledge_executable: std::env::current_exe().unwrap(),
            snapshot_path: self.snapshot.clone(),
            snapshot: snapshot(),
            meta: None,
        }
    }
    async fn open(&self, turns: Value) -> (Conversation, Events) {
        let opening = Conversation::open(self.options(turns)).await.unwrap();
        let Opening {
            completion,
            mut events,
        } = opening;
        let conversation = drive(&mut events, completion).await.0.unwrap();
        (conversation, events)
    }
    fn journal(&self) -> Vec<Value> {
        fs::read_to_string(&self.journal)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }
    fn prompt_count(&self) -> usize {
        self.journal()
            .iter()
            .filter(|m| m["method"] == "session/prompt")
            .count()
    }
    async fn close(&self, conversation: Conversation) {
        let process = Process::open(conversation.pid());
        let report = conversation.close().await;
        // T046 decision 6 / AC12: process reclamation precedes both removals.
        assert!(
            matches!(report.process, Step::Finished(Ok(_))),
            "{report:?}"
        );
        assert!(
            matches!(report.workspace, Step::Finished(Ok(()))),
            "{report:?}"
        );
        assert!(
            matches!(report.snapshot, Step::Finished(Ok(()))),
            "{report:?}"
        );
        assert!(process.ended());
        assert!(!self.root.exists());
        assert!(!self.snapshot.exists());
    }
}
fn snapshot() -> Snapshot {
    // Handwritten interface 11 §2 empty snapshot, not a guessed runner format.
    decode_snapshot(br#"{"format_version":1,"surrogate":{"status":"not_declared"},"versions":{"runner":{"status":"not_provided"},"catalog":{"status":"not_provided"},"kb":{"status":"not_provided"}},"commands":[]}"#).unwrap()
}
fn editor() -> Editor {
    Editor::new(Document::parse(fixtures::BASE).unwrap())
}
fn attach(id: u64, name: &str, editor: &Editor) -> Attachment {
    Attachment {
        id: AttachmentId(id),
        name: name.into(),
        document: editor.snapshot(),
        revision: editor.revision(),
    }
}
fn replace(editor: &mut Editor, text: &str) {
    editor
        .apply(&[Edit::Replace {
            span: Span {
                start: 0,
                end: editor.document().as_bytes().len(),
            },
            text: text.into(),
        }])
        .unwrap();
}
fn prompt_ok(report: &TurnReport) {
    assert!(report.preparation.is_ok(), "{report:?}");
    assert!(matches!(report.prompt, Some(Ok(_))), "{report:?}");
    assert!(matches!(report.collection, Some(Ok(_))), "{report:?}");
}

fn expected_t062_context() -> &'static str {
    // Handwritten from T062 decision 5's five promises and the fixture's lines
    // 2/4 (decision 4, HC-149). Do not derive expectations from prompt helpers.
    concat!(
        "Studio 문맥\n",
        "붙인 파일은 사용자 파일의 사본입니다. 변경은 사용자가 검토해 고른 구간만 원본 문서에 반영됩니다.\n",
        "범위는 이번 턴에 붙인 사본의 물리 행 번호(1부터)를 가리키는 안내입니다. 파일 전체가 붙으며, 범위 밖 변경도 제안에 포함됩니다.\n",
        "ID, payload, 기대값, 관측 시간처럼 모르는 값은 지어내지 말고 그 값 자리에 ⟦미확정: <이유>⟧를 쓰십시오. 예시값을 실제 DUT 값으로 채우지 마십시오.\n",
        "명령 이름과 허용 키는 hbstudio-knowledge 지식 도구로 확인하십시오. 도구가 알려 주지 않는 것은 미확정으로 두십시오.\n",
        "TC에 장비 초기화·실행·Flash를 자동으로 붙이지 마십시오.\n",
        "붙인 파일과 범위:\n",
        "- 파일: \"case.csv\"\n",
        "  범위:\n",
        "    - TC 1 / Sequence 10: 물리 행 2, 4\n",
    )
}

#[test]
fn context_turn_preserves_prompt_and_blocks_only_marked_changes() {
    if bounded::supervise("conversation-tests") {
        return;
    }
    bounded::block_on(async {
        let tree = Tree::new();
        // T062 decisions 2–5 / AC1,2,9: fabricated data. BOM + CRLF,
        // repeated slot at physical lines 2 and 4, no final newline.
        let initial = concat!(
            "\u{feff}TC#,Sequence,Command,Params,WindowTime,Description\r\n",
            "1,10,Fake,Value=base,,first\r\n",
            "1,20,Fake,,,keep\r\n",
            "1,10,Fake,Value=other,,last",
        );
        let changed = concat!(
            "\u{feff}TC#,Sequence,Command,Params,WindowTime,Description\r\n",
            "1,10,Fake,Value=⟦미확정: 사용자 확인⟧,,first\r\n",
            "1,20,Fake,,,keep\r\n",
            "1,10,Fake,Value=edited,,last",
        );
        let accepted = concat!(
            "\u{feff}TC#,Sequence,Command,Params,WindowTime,Description\r\n",
            "1,10,Fake,Value=base,,first\r\n",
            "1,20,Fake,,,keep\r\n",
            "1,10,Fake,Value=edited,,last",
        );
        let turns = json!([
            [
                {"assert_file":{"path":"case.csv","content":initial}},
                {"write":{"path":"case.csv","content":changed}},
                {"result":r#"{"stopReason":"end_turn"}"#}
            ],
            [{"result":r#"{"stopReason":"end_turn"}"#}]
        ]);
        let (mut conversation, mut events) = tree.open(turns).await;
        let mut current = Editor::new(Document::from_text(initial));
        let revision = current.revision();
        let ids: Vec<_> = current.document().rows().iter().map(|r| r.id).collect();
        let scopes = [AttachmentScope {
            id: AttachmentId(1),
            scope: PromptScope::Selected(vec![ScopeItem::Slot(SlotKey {
                tc: 1,
                sequence: 10,
            })]),
        }];
        let message = "\t수정해 주세요.\r\n공백 보존  \n🙂";
        let turn = conversation
            .turn_with_context(vec![attach(1, "case.csv", &current)], &scopes, message)
            .unwrap();
        let report = drive(&mut events, turn).await.0.unwrap();
        prompt_ok(&report);
        let collection = report.collection.as_ref().unwrap().as_ref().unwrap();
        let DocumentResult::Proposal(proposal) = &collection.documents[0].result else {
            panic!("missing proposal");
        };
        assert_eq!(proposal.base_revision(), revision);
        assert_eq!(proposal.diff().base_source(), initial);
        assert_eq!(proposal.diff().target_source(), changed);
        assert_eq!(proposal.diff().changes().len(), 2);
        assert_eq!(proposal.unknown_markers().len(), 1);
        let marker = &proposal.unknown_markers()[0];
        assert_eq!((marker.change_index, marker.line), (0, 2));
        assert_eq!(proposal.unknown_reason(marker), Some(" 사용자 확인"));
        assert_eq!(
            &changed[marker.span.start..marker.span.end],
            "⟦미확정: 사용자 확인⟧"
        );
        assert!(matches!(
            proposal.apply(&mut current, &[0, 1]),
            Err(ApplyError::Unconfirmed { changes }) if changes == [0]
        ));
        assert_eq!(current.document().source(), initial);
        assert_eq!(current.revision(), revision);
        assert_eq!(
            current
                .document()
                .rows()
                .iter()
                .map(|r| r.id)
                .collect::<Vec<_>>(),
            ids
        );
        proposal.apply(&mut current, &[1]).unwrap();
        assert_eq!(current.document().source(), accepted);
        current.undo().unwrap();
        assert_eq!(current.document().source(), initial);

        let journal = tree.journal();
        let prompt = journal
            .iter()
            .find(|m| m["method"] == "session/prompt")
            .unwrap();
        let blocks = prompt["params"]["prompt"].as_array().unwrap();
        // ACP excerpts §2.2/§4, T062 decision 5: exactly two text blocks.
        assert_eq!(blocks.len(), 2);
        assert_eq!(
            blocks[0],
            json!({"type":"text","text":expected_t062_context()})
        );
        assert_eq!(
            blocks[0]["text"].as_str().unwrap().as_bytes(),
            expected_t062_context().as_bytes()
        );
        assert_eq!(blocks[1], json!({"type":"text","text":message}));
        assert!(
            !blocks[0]["text"]
                .as_str()
                .unwrap()
                .contains(tree.root.to_str().unwrap())
        );

        // Decision 5: next turn starts context anew, including zero attachments.
        let turn = conversation
            .turn_with_context(vec![], &[], "다음 턴")
            .unwrap();
        prompt_ok(&drive(&mut events, turn).await.0.unwrap());
        let journal = tree.journal();
        let prompts: Vec<_> = journal
            .iter()
            .filter(|m| m["method"] == "session/prompt")
            .collect();
        assert_eq!(prompts.len(), 2);
        let context = prompts[1]["params"]["prompt"][0]["text"].as_str().unwrap();
        assert!(!context.contains("case.csv"));
        assert!(context.contains("⟦미확정: <이유>⟧"));
        tree.close(conversation).await;
    });
}

#[test]
fn context_scope_errors_start_neither_resync_nor_prompt() {
    if bounded::supervise("conversation-tests") {
        return;
    }
    bounded::block_on(async {
        let tree = Tree::new();
        let current = Editor::new(Document::from_text(
            "TC#,Sequence,Command,Params,WindowTime,Description\n1,10,Fake,,,\n",
        ));
        let turns = json!([[{"result":r#"{"stopReason":"end_turn"}"#}]]);
        let (mut conversation, mut events) = tree.open(turns).await;
        let slot = ScopeItem::Slot(SlotKey {
            tc: 1,
            sequence: 10,
        });
        // T062 decision 4 / AC3: unknown TC, unknown slot, duplicate,
        // TC/slot overlap and foreign attachment each prevent transmission.
        let invalid = [
            (1, vec![ScopeItem::TestCase(2)]),
            (
                1,
                vec![ScopeItem::Slot(SlotKey {
                    tc: 1,
                    sequence: 11,
                })],
            ),
            (1, vec![slot, slot]),
            (1, vec![ScopeItem::TestCase(1), slot]),
            (2, vec![ScopeItem::TestCase(1)]),
        ];
        for (id, items) in invalid {
            let scopes = [AttachmentScope {
                id: AttachmentId(id),
                scope: PromptScope::Selected(items),
            }];
            assert!(matches!(
                conversation.turn_with_context(
                    vec![attach(1, "case.csv", &current)],
                    &scopes,
                    "原文"
                ),
                Err(ContextTurnError::Prompt(_))
            ));
            assert!(!tree.root.join("case.csv").exists());
            assert!(matches!(
                conversation.resume_turn(),
                Err(TurnStartError::NoPendingTurn)
            ));
        }
        // One valid response is a transport barrier: all prior requests would
        // appear earlier in the peer's journal. No timing/sleep assertion.
        let scopes = [AttachmentScope {
            id: AttachmentId(1),
            scope: PromptScope::WholeDocument,
        }];
        let turn = conversation
            .turn_with_context(vec![attach(1, "case.csv", &current)], &scopes, "확인")
            .unwrap();
        prompt_ok(&drive(&mut events, turn).await.0.unwrap());
        assert_eq!(tree.prompt_count(), 1);
        tree.close(conversation).await;
    });
}

#[test]
fn open_two_turns_keep_one_workspace_revision_and_snapshot() {
    if bounded::supervise("conversation-tests") {
        return;
    }
    bounded::block_on(async {
        let tree = Tree::new();
        let initial = std::str::from_utf8(fixtures::BASE).unwrap();
        let changed = std::str::from_utf8(fixtures::TARGET).unwrap();
        let second = "\u{feff}# user edit\r\n# no final newline";
        let turns = json!([
            [{"assert_file":{"path":"fake.csv","content":initial}}, {"write":{"path":"fake.csv","content":changed}},
             {"write":{"path":"root-extra.bin","content":"synthetic root"}}, {"mkdir":"subdir"},
             {"write":{"path":"subdir/child.bin","content":"synthetic child"}}, {"result":r#"{"stopReason":"end_turn"}"#}],
            [{"assert_file":{"path":"fake.csv","content":second}}, {"result":r#"{"stopReason":"end_turn"}"#}]
        ]);
        let mut options = tree.options(turns);
        let meta = r#"{"synthetic":{"x":1,"x":2},"number":1.23000000000000009}"#;
        options.meta = Some(raw(meta));
        let knowledge = options.knowledge_executable.clone();
        let opening = Conversation::open(options).await.unwrap();
        let Opening {
            completion,
            mut events,
        } = opening;
        let mut conversation = drive(&mut events, completion).await.0.unwrap();
        let process = Process::open(conversation.pid());
        let probe: Value = serde_json::from_slice(&fs::read(&tree.probe).unwrap()).unwrap();
        // Decisions 6/8/12, AC1: empty attachment set and snapshot BEFORE launch.
        // GetCurrentDirectory may omit the verbatim prefix. Compare the actual
        // directory identity spelling after canonicalizing both fixture paths.
        assert_eq!(
            fs::canonicalize(probe["cwd"].as_str().unwrap()).unwrap(),
            tree.root
        );
        assert_eq!(probe["entries"], json!([WORKSPACE_MARKER]));
        assert_eq!(
            fs::read(&tree.snapshot).unwrap(),
            encode_snapshot(&snapshot()).unwrap()
        );
        let journal = tree.journal();
        assert_eq!(journal[0]["method"], "initialize");
        assert_eq!(journal[0]["params"]["clientCapabilities"], json!({}));
        assert_eq!(journal[1]["method"], "session/new");
        assert_eq!(journal[1]["params"]["cwd"], json!(tree.root));
        let expected_args: Vec<_> = server_args(&tree.snapshot)
            .unwrap()
            .into_iter()
            .map(|a| a.into_string().unwrap())
            .collect();
        assert_eq!(
            journal[1]["params"]["mcpServers"],
            json!([{"name":"hbstudio-knowledge","command":knowledge,"args":expected_args,"env":[]}])
        );
        assert!(fs::read_to_string(&tree.journal).unwrap().contains(meta));

        let mut current = editor();
        let revision = current.revision();
        let turn = conversation
            .turn(vec![attach(1, "fake.csv", &current)], &text_prompt())
            .unwrap();
        let first = drive(&mut events, turn).await.0.unwrap();
        prompt_ok(&first);
        assert_eq!(first.workspace, tree.root);
        assert_eq!(first.attachments[0].path, tree.root.join("fake.csv"));
        assert_eq!(
            first.preparation.as_ref().unwrap().documents[0].base_revision,
            revision
        );
        let collection = first.collection.as_ref().unwrap().as_ref().unwrap();
        let DocumentResult::Proposal(proposal) = &collection.documents[0].result else {
            panic!("missing proposal");
        };
        assert_eq!(proposal.base_revision(), revision);
        // Decisions 4/5: collection does not apply or lock the caller's document.
        assert_eq!(current.document().as_bytes(), fixtures::BASE);
        for path in ["root-extra.bin", "subdir/child.bin"] {
            let group = first
                .extras
                .iter()
                .find(|g| g.path == tree.root.join(path))
                .unwrap();
            assert_eq!(group.entries.len(), 1);
            assert_eq!(group.entries[0].kind, EntryKind::File);
            assert!(group.errors.is_empty());
            assert!(group.preparation_failure.is_none());
        }
        replace(&mut current, second);
        assert!(matches!(
            proposal.apply(&mut current, &[0]),
            Err(ApplyError::Stale { .. })
        ));
        let turn = conversation
            .turn(vec![attach(1, "fake.csv", &current)], &text_prompt())
            .unwrap();
        let second_report = drive(&mut events, turn).await.0.unwrap();
        prompt_ok(&second_report);
        let collection = second_report.collection.unwrap().unwrap();
        assert_eq!(collection.documents[0].base_revision, current.revision());
        assert!(matches!(
            collection.documents[0].result,
            DocumentResult::Unchanged
        ));
        assert_eq!(
            fs::read(&tree.snapshot).unwrap(),
            encode_snapshot(&snapshot()).unwrap()
        );
        assert_eq!(tree.prompt_count(), 2);
        tree.close(conversation).await;
        assert!(process.ended());
    });
}

#[test]
fn absent_confirmation_or_invalid_startup_inputs_leave_no_launched_peer() {
    if bounded::supervise("conversation-tests") {
        return;
    }
    bounded::block_on(async {
        for case in 0..7 {
            let tree = Tree::new();
            let mut options = tree.options(json!([]));
            match case {
                0 => options.launch.confirmation = None,
                1 => options.knowledge_executable = "relative.exe".into(),
                2 => options.knowledge_executable = tree.root.join("missing.exe"),
                3 => options.snapshot_path = tree.root.join("inside.json"),
                4 => fs::write(&tree.snapshot, b"preexisting fake bytes").unwrap(),
                5 => fs::write(tree.root.join("occupied"), b"preexisting fake bytes").unwrap(),
                6 => {
                    options.snapshot.surrogate = Surrogate::Declared {
                        scenario: "x".repeat(hbs_knowledge_mcp::MAX_SNAPSHOT_BYTES),
                    }
                }
                _ => unreachable!(),
            }
            let error = Conversation::open(options)
                .await
                .err()
                .expect("startup must fail");
            // T046 decisions 6/8/11/14, AC2: validation never launches the fake peer.
            match case {
                0 => assert!(matches!(error.cause, OpenFailure::ConfirmationRequired)),
                1 | 2 => assert!(matches!(error.cause, OpenFailure::KnowledgeExecutable(_))),
                3 | 4 => assert!(matches!(error.cause, OpenFailure::Snapshot(_))),
                5 => assert!(matches!(error.cause, OpenFailure::Workspace(_))),
                6 => assert!(matches!(error.cause, OpenFailure::SnapshotEncoding(_))),
                _ => unreachable!(),
            }
            assert!(!tree.journal.exists());
            assert!(!tree.probe.exists());
            assert!(!tree.root.join(WORKSPACE_MARKER).exists());
            if case == 4 {
                assert_eq!(fs::read(&tree.snapshot).unwrap(), b"preexisting fake bytes");
            } else {
                assert!(!tree.snapshot.exists());
            }
            if case == 5 {
                assert_eq!(
                    fs::read(tree.root.join("occupied")).unwrap(),
                    b"preexisting fake bytes"
                );
            }
        }
    });
}

#[test]
fn initialization_and_session_rejections_reap_and_report_original_error() {
    if bounded::supervise("conversation-tests") {
        return;
    }
    bounded::block_on(async {
        for field in ["initialize_error", "new_error"] {
            let tree = Tree::new();
            let options = tree.options(json!([]));
            let mut plan: Value = serde_json::from_slice(&fs::read(&tree.plan).unwrap()).unwrap();
            plan[field] =
                json!(r#"{"code":-32099,"message":"synthetic failure","data":{"x":1,"x":2}}"#);
            fs::write(&tree.plan, plan.to_string()).unwrap();
            let Opening {
                completion,
                mut events,
            } = Conversation::open(options).await.unwrap();
            let error = drive(&mut events, completion).await.0.err().unwrap();
            // AC3: preserve failure and every cleanup stage, never retry startup.
            let OpenFailure::Acp(cause) = error.cause else {
                panic!("wrong error");
            };
            assert!(matches!(cause.kind, ErrorKind::Rejected { .. }));
            assert!(cause.message.unwrap().raw().contains(r#""x":1,"x":2"#));
            assert!(matches!(error.cleanup.process, Step::Finished(Ok(_))));
            assert!(matches!(error.cleanup.workspace, Step::Finished(Ok(()))));
            assert!(matches!(error.cleanup.snapshot, Step::Finished(Ok(()))));
            assert!(!tree.root.exists());
            assert!(!tree.snapshot.exists());
            assert_eq!(
                tree.journal().len(),
                if field == "initialize_error" { 1 } else { 2 }
            );
        }
    });
}

#[test]
fn permissions_suspend_then_decide_or_cancel_and_dropped_turn_resumes() {
    if bounded::supervise("conversation-tests") {
        return;
    }
    bounded::block_on(async {
        let tree = Tree::new();
        let (mut conversation, mut events) = tree.open(json!([
            [{"send":permission("choice", "edit", &[], true)}, {"receive":1}, {"write":{"path":"fake.csv","content":"# accepted\n"}}, {"result":r#"{"stopReason":"end_turn"}"#}],
            [{"send":permission("cancel-a", "edit", &[], true)}, {"send":permission("cancel-b", "read", &[], true)}, {"receive":3},
             {"send":permission("cancel-barrier", "read", &[], true)}, {"receive":1},
             {"write":{"path":"fake.csv","content":"# cancelled but changed\n"}}, {"result":r#"{"stopReason":"cancelled"}"#}],
            [{"send":permission("automatic", "execute", &[], false)}, {"receive":2}, {"result":r#"{"stopReason":"end_turn"}"#}],
            [{"result":r#"{"stopReason":"end_turn"}"#}]
        ])).await;
        let current = editor();
        let mut turn = conversation
            .turn(vec![attach(1, "fake.csv", &current)], &text_prompt())
            .unwrap();
        let (request, resolution) = next_permission(&mut events).await;
        assert!(matches!(resolution, Resolution::AwaitingDecision));
        assert!((&mut turn).now_or_never().is_none());
        // Decisions 2/9/14: caller selects once; no automatic/always approval.
        assert!(matches!(
            turn.decide(request.token, Decision::Select("always".into())),
            Err(Error {
                kind: ErrorKind::OptionNotSelectable,
                ..
            })
        ));
        let decision = turn
            .decide(request.token, Decision::Select("yes".into()))
            .unwrap()
            .await;
        assert!(matches!(
            decision,
            DecisionResult::Replied(PermissionReply {
                written: Ok(()),
                ..
            })
        ));
        assert!(turn.decide(request.token, Decision::Reject).is_err());
        let report = drive(&mut events, turn).await.0.unwrap();
        prompt_ok(&report);
        assert!(!report.cancelled);

        let mut turn = conversation
            .turn(vec![attach(1, "fake.csv", &current)], &text_prompt())
            .unwrap();
        next_permission(&mut events).await;
        next_permission(&mut events).await;
        assert!((&mut turn).now_or_never().is_none());
        drop(turn);
        let busy = conversation.turn(vec![], &text_prompt()).err().unwrap();
        assert_eq!(busy, TurnStartError::TurnInProgress);
        assert_eq!(
            fs::read(tree.root.join("fake.csv")).unwrap(),
            fixtures::BASE
        );
        let mut resumed = conversation.resume_turn().unwrap();
        // The peer cannot finish until Events answers cancel-barrier. Neither
        // the cancellation write receipts nor an unpolled Turn keep it active.
        // Do not drive Events until the duplicate cancellation is checked.
        let cancellation = resumed.cancel().unwrap().await;
        assert!(cancellation.notification.is_ok());
        assert_eq!(cancellation.permissions.len(), 2);
        assert!(
            cancellation
                .permissions
                .iter()
                .all(|r| r.outcome == PermissionOutcome::Cancelled && r.written.is_ok())
        );
        assert!(matches!(
            resumed.cancel(),
            Err(Error {
                kind: ErrorKind::AlreadyCancelled,
                ..
            })
        ));
        let (barrier, resolution) = next_permission(&mut events).await;
        assert_eq!(
            barrier.request.field("id").unwrap().get(),
            "\"cancel-barrier\""
        );
        assert!(matches!(
            resolution,
            Resolution::TurnCancelled(PermissionReply {
                outcome: PermissionOutcome::Cancelled,
                written: Ok(()),
                ..
            })
        ));
        let report = drive(&mut events, &mut resumed).await.0.unwrap();
        // Interface 9: once the response is observed there is no active turn,
        // even though the cancellation marker remains on the report.
        assert!(matches!(
            resumed.cancel(),
            Err(Error {
                kind: ErrorKind::WrongPhase,
                ..
            })
        ));
        drop(resumed);
        prompt_ok(&report);
        assert!(report.cancelled);
        assert!(matches!(
            report.collection.unwrap().unwrap().documents[0].result,
            DocumentResult::Proposal(_)
        ));
        assert_eq!(current.document().as_bytes(), fixtures::BASE);
        let turn = conversation.turn(vec![], &text_prompt()).unwrap();
        let report = drive(&mut events, turn).await.0.unwrap();
        assert!(report.cancelled); // Automatic no-reject cancellation also survives response.
        assert!(report.usable);
        let turn = conversation.turn(vec![], &text_prompt()).unwrap();
        let report = drive(&mut events, turn).await.0.unwrap();
        prompt_ok(&report);
        assert!(!report.cancelled); // A new prompt resets the preceding cancellation.
        let journal = tree.journal();
        assert_eq!(
            journal
                .iter()
                .filter(|m| m["method"] == "session/cancel")
                .count(),
            2
        );
        for id in ["cancel-a", "cancel-b", "cancel-barrier"] {
            let replies: Vec<_> = journal.iter().filter(|m| m["id"] == id).collect();
            assert_eq!(replies.len(), 1);
            assert_eq!(
                replies[0]["result"],
                json!({"outcome":{"outcome":"cancelled"}})
            );
        }
        assert_eq!(tree.prompt_count(), 4);
        tree.close(conversation).await;
    });
}

#[test]
fn preparation_errors_skip_prompt_and_collection_and_preserve_extra_origin() {
    if bounded::supervise("conversation-tests") {
        return;
    }
    bounded::block_on(async {
        let tree = Tree::new();
        let (mut conversation, mut events) = tree.open(json!([
            [{"write":{"path":"occupied.csv","content":"# peer extra"}}, {"result":r#"{"stopReason":"end_turn"}"#}],
            [{"result":r#"{"stopReason":"end_turn"}"#}]
        ])).await;
        let current = editor();
        let turn = conversation
            .turn(vec![attach(1, "old.csv", &current)], &text_prompt())
            .unwrap();
        prompt_ok(&drive(&mut events, turn).await.0.unwrap());
        let turn = conversation
            .turn(
                vec![attach(2, "a.csv", &current), attach(2, "b.csv", &current)],
                &text_prompt(),
            )
            .unwrap();
        let report = drive(&mut events, turn).await.0.unwrap();
        // Decision 10 / AC8: whole-input errors and per-document failures differ.
        assert!(matches!(
            report.preparation,
            Err(hbs_agent::WorkspaceError {
                kind: WorkspaceErrorKind::DuplicateDocument(_),
                ..
            })
        ));
        assert!(report.prompt.is_none());
        assert!(report.collection.is_none());
        let turn = conversation
            .turn(vec![attach(3, "occupied.csv", &current)], &text_prompt())
            .unwrap();
        let report = drive(&mut events, turn).await.0.unwrap();
        let preparation = report.preparation.unwrap();
        assert_eq!(
            preparation.documents[0].result.as_ref().unwrap_err().kind,
            ResyncErrorKind::Occupied
        );
        assert_eq!(preparation.retired.len(), 1);
        assert!(preparation.retired[0].result.is_ok());
        assert!(report.prompt.is_none());
        assert!(report.collection.is_none());
        assert_eq!(tree.prompt_count(), 1);
        let turn = conversation.turn(vec![], &text_prompt()).unwrap();
        let report = drive(&mut events, turn).await.0.unwrap();
        prompt_ok(&report);
        let extra = report
            .extras
            .iter()
            .find(|e| e.path == tree.root.join("occupied.csv"))
            .unwrap();
        // Decision 13: failed resync attribution survives the skipped turn.
        assert_eq!(
            extra.preparation_failure.as_ref().unwrap().kind,
            ResyncErrorKind::Occupied
        );
        assert_eq!(extra.entries.len(), 1);
        assert_eq!(
            fs::read(tree.root.join("occupied.csv")).unwrap(),
            b"# peer extra"
        );
        assert_eq!(tree.prompt_count(), 2);
        tree.close(conversation).await;
    });
}

#[test]
fn retired_locked_file_blocks_but_retired_directory_warns_and_continues() {
    if bounded::supervise("conversation-tests") {
        return;
    }
    bounded::block_on(async {
        let tree = Tree::new();
        let (mut conversation, mut events) = tree
            .open(json!([
                [{"result":r#"{"stopReason":"end_turn"}"#}],
                [{"result":r#"{"stopReason":"end_turn"}"#}]
            ]))
            .await;
        let current = editor();
        let turn = conversation
            .turn(vec![attach(1, "retired.csv", &current)], &text_prompt())
            .unwrap();
        prompt_ok(&drive(&mut events, turn).await.0.unwrap());
        let path = tree.root.join("retired.csv");
        let locked = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        let turn = conversation.turn(vec![], &text_prompt()).unwrap();
        let report = drive(&mut events, turn).await.0.unwrap();
        // Decision 10: old bytes may remain, so do not send a prompt or collect.
        assert!(matches!(
            report.preparation.unwrap().retired[0].result,
            Err(hbs_agent::ResyncError {
                kind: ResyncErrorKind::Workspace(WorkspaceErrorKind::Io(_)),
                ..
            })
        ));
        assert!(report.prompt.is_none());
        assert!(report.collection.is_none());
        assert_eq!(tree.prompt_count(), 1);
        drop(locked);
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        fs::write(path.join("child"), b"synthetic agent directory").unwrap();
        let turn = conversation.turn(vec![], &text_prompt()).unwrap();
        let report = drive(&mut events, turn).await.0.unwrap();
        prompt_ok(&report);
        assert_eq!(
            report.preparation.unwrap().retired[0]
                .result
                .as_ref()
                .unwrap_err()
                .kind,
            ResyncErrorKind::Directory
        );
        assert!(report.extras.iter().any(|e| e.path == path));
        assert_eq!(tree.prompt_count(), 2);
        tree.close(conversation).await;
    });
}

#[test]
fn prompt_rejection_is_reusable_but_response_loss_reaps_and_disables() {
    if bounded::supervise("conversation-tests") {
        return;
    }
    bounded::block_on(async {
        let tree = Tree::new();
        let (mut conversation, mut events) = tree
            .open(json!([
                [{"error":r#"{"code":-32090,"message":"synthetic prompt refusal"}"#}],
                [{"write":{"path":"fake.csv","content":"# before EOF\n"}}, {"exit":7}]
            ]))
            .await;
        let process = Process::open(conversation.pid());
        let current = editor();
        let turn = conversation
            .turn(vec![attach(1, "fake.csv", &current)], &text_prompt())
            .unwrap();
        let report = drive(&mut events, turn).await.0.unwrap();
        assert!(matches!(
            report.prompt,
            Some(Err(Error {
                kind: ErrorKind::Rejected {
                    operation: Operation::Prompt,
                    ..
                },
                ..
            }))
        ));
        assert!(report.collection.unwrap().is_ok());
        assert!(report.usable);
        let turn = conversation
            .turn(vec![attach(1, "fake.csv", &current)], &text_prompt())
            .unwrap();
        let report = drive(&mut events, turn).await.0.unwrap();
        // AC8: EOF is not a normal stop; collect only after transport termination.
        assert!(matches!(
            report.prompt,
            Some(Err(Error {
                kind: ErrorKind::NoResponse(_),
                cleanup: Some(Ok(_)),
                ..
            }))
        ));
        assert!(!report.usable);
        assert!(process.ended());
        assert!(matches!(
            report.collection.unwrap().unwrap().documents[0].result,
            DocumentResult::Proposal(_)
        ));
        assert_eq!(
            conversation.turn(vec![], &text_prompt()).err().unwrap(),
            TurnStartError::ConversationUnavailable
        );
        let closed = conversation.close().await;
        assert!(matches!(
            closed.process,
            Step::Finished(Ok(hbs_rpc::Exit { code: Some(7) }))
        ));
        assert!(matches!(closed.workspace, Step::Finished(Ok(()))));
        assert!(matches!(closed.snapshot, Step::Finished(Ok(()))));
        assert!(!tree.root.exists());
        assert!(!tree.snapshot.exists());
        assert_eq!(tree.prompt_count(), 2);
    });
}

#[test]
fn collection_and_workspace_cleanup_failure_do_not_hide_snapshot_cleanup() {
    if bounded::supervise("conversation-tests") {
        return;
    }
    bounded::block_on(async {
        let tree = Tree::new();
        let (mut conversation, mut events) = tree.open(json!([
            [{"write":{"path":WORKSPACE_MARKER,"content":"synthetic invalid owner"}}, {"result":r#"{"stopReason":"end_turn"}"#}]
        ])).await;
        let process = Process::open(conversation.pid());
        let turn = conversation.turn(vec![], &text_prompt()).unwrap();
        let report = drive(&mut events, turn).await.0.unwrap();
        // AC8/12: collect failure has no proposal; failed cleanup is not success.
        assert!(matches!(report.prompt, Some(Ok(_))));
        assert!(matches!(
            report.collection,
            Some(Err(hbs_agent::WorkspaceError {
                kind: WorkspaceErrorKind::NotOwned,
                ..
            }))
        ));
        assert!(report.extras.is_empty());
        let closed = conversation.close().await;
        assert!(matches!(closed.process, Step::Finished(Ok(_))));
        let Step::Finished(Err(failure)) = closed.workspace else {
            panic!("cleanup should fail");
        };
        assert_eq!(failure.cause.kind, WorkspaceErrorKind::NotOwned);
        assert_eq!(failure.remaining_root, tree.root);
        assert!(matches!(closed.snapshot, Step::Finished(Ok(()))));
        assert!(process.ended());
        assert!(tree.root.exists());
        assert!(!tree.snapshot.exists());
        // Only these test-owned objects remain; the bounded supervisor removes
        // the worker's exclusively created target subtree after successful exit.
        assert_eq!(fs::read_dir(&tree.root).unwrap().count(), 1);
        assert_eq!(
            fs::read(tree.root.join(WORKSPACE_MARKER)).unwrap(),
            b"synthetic invalid owner"
        );
    });
}
