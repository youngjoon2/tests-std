#![cfg(windows)]
// Test assertions deliberately fail on incorrect fixture setup or output.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use futures::FutureExt;
use gpui::AppContext;
use hbs_project::{
    conversation::{launch::*, *},
    settings::*,
};
use std::sync::Arc;
#[path = "../fixtures/conversation_display.rs"]
mod fixture;

#[test]
fn conversation_rejections_use_human_words_for_every_variant() {
    use hbs_project::knowledge::*;
    for (error, expected) in [
        (Rejection::AlreadyOpen, "이미 열린 대화"),
        (Rejection::ConfirmationRequired, "MCP 상속 안내"),
        (
            Rejection::SupplyMismatch,
            "공급자가 현재 작업공간과 다릅니다",
        ),
        (Rejection::ProjectNotOpen, "열린 프로젝트가 없습니다"),
        (Rejection::ProjectChanged, "프로젝트가 바뀌었습니다"),
        (Rejection::DocumentClosed, "문서가 닫힘"),
        (Rejection::FormatUndecided, "파일 형식 미정"),
        (Rejection::AttachmentLimit, "첨부는 8개까지"),
        (Rejection::DuplicateDocument, "같은 문서를 두 번"),
        (Rejection::ForeignAttachment, "다른 대화에서 만든 첨부"),
        (
            Rejection::IdentifierExhausted,
            "식별 번호를 더 만들 수 없습니다",
        ),
        (Rejection::NotOpen, "대화가 열려 있지 않습니다"),
        (
            Rejection::ConversationUnavailable,
            "대화 연결을 다시 쓸 수 없음",
        ),
        (Rejection::QueueFull, "대기 글이 이미 있습니다"),
        (Rejection::QueueEmpty, "대기 글이 없습니다"),
        (Rejection::TurnNotRunning, "진행 중인 턴이 없습니다"),
        (Rejection::AlreadyCancelling, "이미 취소를 요청한 턴"),
        (
            Rejection::PermissionNotPending,
            "확인을 기다리는 권한 요청이 아닙니다",
        ),
        (
            Rejection::OptionNotSelectable,
            "항상·미지 선택지는 고를 수 없음",
        ),
        (Rejection::ProposalNotFound, "변경 제안을 찾을 수 없습니다"),
        (Rejection::Closed, "대화 서비스가 닫혔습니다"),
    ] {
        assert!(error.to_string().contains(expected));
        assert!(!error.to_string().contains(&format!("{error:?}")));
    }
    for (state, expected) in [
        (KnowledgeState::Absent, "조회 전"),
        (KnowledgeState::Querying, "조회 중"),
        (KnowledgeState::Loaded, "불러온 스냅샷 없음"),
        (KnowledgeState::Failed, "조회 실패"),
        (
            KnowledgeState::Unavailable {
                path: Some("C:/FAKE/knowledge".into()),
                reason: "FAKE reason".into(),
            },
            "FAKE reason · C:/FAKE/knowledge",
        ),
        (
            KnowledgeState::Unavailable {
                path: None,
                reason: "FAKE reason".into(),
            },
            "FAKE reason",
        ),
    ] {
        let error = Rejection::Knowledge {
            state,
            failure: Some(Arc::new(KnowledgeFailure {
                query: KnowledgeQuery::Catalog,
                source: KnowledgeSource {
                    executable: "C:/FAKE/tool.exe".into(),
                    root: "C:/FAKE".into(),
                    default_location: false,
                    profile: KnowledgeProfile::Unsupported,
                },
                error: None,
                description: "FAKE failure description".into(),
            })),
        };
        let text = error.to_string();
        assert!(text.contains(expected), "{text}");
        assert!(text.contains("FAKE failure description"));
        assert!(!text.contains("KnowledgeFailure"));
        assert!(!text.contains("Some("));
    }
}

#[test]
fn prompt_and_start_descriptions_cover_all_kinds_without_changing_display() {
    let id = AttachmentId(27);
    let slot = hbs_doc::SlotKey { tc: 9, sequence: 4 };
    let document = hbs_doc::Document::parse(b"1,1,Fake,,,\n").unwrap();
    let row = document.rows()[0].id;
    for (error, expected) in [
        (PromptError::DuplicateAttachment(id), "첨부 27가 중복"),
        (
            PromptError::InvalidAttachmentName {
                id,
                name: "FAKE name".into(),
            },
            "FAKE name",
        ),
        (
            PromptError::UnknownAttachment(id),
            "첨부 27를 찾을 수 없습니다",
        ),
        (PromptError::DuplicateScope(id), "범위 지정이 중복"),
        (PromptError::MissingScope(id), "범위가 제공되지 않았습니다"),
        (PromptError::EmptySelection(id), "선택 범위가 비어"),
        (
            PromptError::UnknownTestCase { id, tc: 9 },
            "TC 9가 없습니다",
        ),
        (
            PromptError::UnknownSlot { id, slot },
            "TC 9 / Sequence 4 슬롯이 없습니다",
        ),
        (
            PromptError::DuplicateItem {
                id,
                item: ScopeItem::TestCase(9),
            },
            "같은 범위가 두 번 있습니다: TC 9",
        ),
        (
            PromptError::DuplicateItem {
                id,
                item: ScopeItem::Slot(slot),
            },
            "TC 9 / Sequence 4",
        ),
        (
            PromptError::OverlappingItems { id, slot },
            "TC 9와 그 안의 Sequence 4 슬롯 범위가 겹칩니다",
        ),
        (
            PromptError::MissingRow { id, row },
            "문서 색인에 해당하는 행",
        ),
        (
            PromptError::ContextTooLarge {
                size: 65537,
                limit: 65536,
            },
            "65537바이트, 한도 65536바이트",
        ),
        (
            PromptError::Encoding("FAKE encoding".into()),
            "FAKE encoding",
        ),
    ] {
        let original = error.to_string();
        let failure = TurnFailure::Context(Arc::new(agent::ContextTurnError::Prompt(error)));
        assert!(
            failure.description().contains(expected),
            "{}",
            failure.description()
        );
        assert!(!failure.description().contains("prompt context rejected"));
        assert_eq!(failure.to_string(), original);
    }
    for (error, expected) in [
        (
            agent::TurnStartError::TurnInProgress,
            "이미 진행 중인 턴이 있습니다",
        ),
        (
            agent::TurnStartError::NoPendingTurn,
            "결과를 기다리는 턴이 없습니다",
        ),
        (
            agent::TurnStartError::ConversationUnavailable,
            "사용 불가(대화 연결을 다시 쓸 수 없음)",
        ),
    ] {
        assert_eq!(turn_start_description(&error), expected);
        for failure in [
            TurnFailure::Start(error.clone()),
            TurnFailure::Context(Arc::new(agent::ContextTurnError::Start(error.clone()))),
        ] {
            assert_eq!(failure.description(), expected);
            assert_eq!(failure.to_string(), error.to_string());
        }
    }
}

#[test]
fn workspace_and_resync_descriptions_keep_paths_and_causes() {
    for (kind, expected) in [
        (WorkspaceErrorKind::InvalidRoot, "루트 경로"),
        (WorkspaceErrorKind::InvalidName, "파일 이름을 사용할 수"),
        (WorkspaceErrorKind::DuplicateName, "파일 이름이 중복"),
        (
            WorkspaceErrorKind::DuplicateDocument(AttachmentId(5)),
            "첨부 5가 중복",
        ),
        (WorkspaceErrorKind::NotEmpty, "비어 있지 않습니다"),
        (WorkspaceErrorKind::Link, "링크 또는 재분석 지점"),
        (WorkspaceErrorKind::NotDirectory, "폴더가 아닙니다"),
        (WorkspaceErrorKind::NotFile, "일반 파일이 아닙니다"),
        (WorkspaceErrorKind::NotOwned, "소유한 작업공간임을 확인"),
        (
            WorkspaceErrorKind::CleanupIncomplete,
            "제거를 확인하지 못했습니다",
        ),
        (
            WorkspaceErrorKind::Io(IoFailure {
                kind: std::io::ErrorKind::PermissionDenied,
                raw_os_error: Some(5),
                message: "FAKE denied".into(),
            }),
            "FAKE denied · OS 오류 5",
        ),
        (
            WorkspaceErrorKind::Io(IoFailure {
                kind: std::io::ErrorKind::Other,
                raw_os_error: None,
                message: "FAKE unknown".into(),
            }),
            "FAKE unknown",
        ),
    ] {
        let error = WorkspaceError {
            path: "C:/FAKE/workspace".into(),
            kind,
        };
        let debug = format!("{:?}", error.kind);
        for text in [
            workspace_error_description(&error),
            resync_error_description(&error.into()),
        ] {
            assert!(text.contains(expected));
            assert!(text.contains("C:/FAKE/workspace"));
            assert!(!text.contains(&debug));
        }
    }
    for (kind, expected) in [
        (ResyncErrorKind::Directory, "폴더가 있습니다"),
        (ResyncErrorKind::Occupied, "다른 항목이 차지"),
        (
            ResyncErrorKind::Changed,
            "확인하는 동안 첨부 경로가 바뀌었습니다",
        ),
        (ResyncErrorKind::Other, "항목을 사용할 수 없습니다"),
    ] {
        let text = resync_error_description(&ResyncError {
            path: "C:/FAKE/a.csv".into(),
            kind,
        });
        assert!(text.contains(expected));
        assert!(text.contains("C:/FAKE/a.csv"));
    }
}

#[test]
fn turn_response_descriptions_cover_every_acp_kind_and_preserve_evidence() {
    use acp::{ErrorKind as K, Invalid, InvalidKind};
    let invalid = Invalid {
        field: "FAKE.field".into(),
        kind: InvalidKind::MissingField,
    };
    let transport = rpc::Error {
        kind: rpc::ErrorKind::Write,
        operation: "FAKE write".into(),
        detail: "FAKE cause".into(),
        path: Some("C:/FAKE/file".into()),
        excerpt: vec![],
    };
    for (kind, expected) in [
        (
            K::Transport(Box::new(transport.clone())),
            "쓰기 실패 · FAKE write · FAKE cause · C:/FAKE/file",
        ),
        (
            K::NoResponse(Box::new(rpc::EndReason::StdoutClosed)),
            "응답 없이 연결 종료: 출력 통로 닫힘",
        ),
        (
            K::NoResponse(Box::new(rpc::EndReason::OwnerDropped)),
            "연결 소유자 해제",
        ),
        (
            K::NoResponse(Box::new(rpc::EndReason::Fault(transport.clone()))),
            "FAKE cause",
        ),
        (
            K::Rejected {
                operation: acp::Operation::Initialize,
                authentication_required: false,
            },
            "초기화 요청을 에이전트가 거절",
        ),
        (
            K::Rejected {
                operation: acp::Operation::NewSession,
                authentication_required: true,
            },
            "사용 불가(벤더 CLI에서 로그인 필요)",
        ),
        (
            K::Rejected {
                operation: acp::Operation::Prompt,
                authentication_required: false,
            },
            "턴 요청을 에이전트가 거절",
        ),
        (
            K::VersionMismatch {
                received: rpc::RawValue::from_string("123".into()).unwrap(),
            },
            "받은 값: 123",
        ),
        (K::Invalid(invalid.clone()), "FAKE.field · 필수 필드 없음"),
        (
            K::InvalidPrompt {
                index: 7,
                problem: Invalid {
                    field: "FAKE.field".into(),
                    kind: InvalidKind::WrongType,
                },
            },
            "프롬프트 항목 7 오류: FAKE.field · 필드 타입 오류",
        ),
        (K::WorkspaceNotUnicode, "경로를 유니코드로 표현"),
        (K::LaunchNotConfirmed, "띄우기 전 확인이 필요"),
        (
            K::InvalidSessionOptions(Invalid {
                field: "FAKE.option".into(),
                kind: InvalidKind::InvalidValue,
            }),
            "세션 옵션 오류: FAKE.option · 필드 값 오류",
        ),
        (
            K::Invalid(Invalid {
                field: "FAKE.field".into(),
                kind: InvalidKind::DuplicateKey {
                    key: "FAKE.key".into(),
                },
            }),
            "겹친 키: FAKE.key",
        ),
        (K::WrongPhase, "현재 대화 단계에서는 요청할 수 없습니다"),
        (K::TurnInProgress, "이미 진행 중인 턴"),
        (K::AlreadyCancelled, "이미 취소를 요청한 턴"),
        (
            K::PermissionNotPending,
            "확인을 기다리는 권한 요청이 아닙니다",
        ),
        (K::OptionNotSelectable, "선택할 수 없는 권한 항목"),
    ] {
        let error = acp::Error {
            kind,
            message: None,
            cleanup: Some(Err(Box::new(transport.clone()))),
        };
        let text = acp_error_description(&error);
        assert!(text.contains(expected), "{text}");
        assert!(text.contains("프로세스 회수 실패: 쓰기 실패"));
        assert!(!text.contains("Error {"));
        assert!(!text.contains("NoResponse"));
    }
    let raw = r#"{"jsonrpc":"2.0","id":3,"error":{"code":-1,"message":"FAKE denial"}}"#;
    let error = acp::ReplayDecoder::turn(raw).unwrap_err();
    assert!(acp_error_description(&error).contains(raw));
}

fn transcript(scene: &fixture::Scene, id: TurnId) -> Arc<Transcript> {
    scene.h.snapshot().display.turns[&id].clone()
}
fn text(pages: &TextPages) -> String {
    pages.pages.iter().map(|s| s.as_ref()).collect()
}
fn tool(t: &Transcript) -> &ToolCard {
    t.items
        .iter()
        .find_map(|i| match &i.content {
            TranscriptContent::Tool(c) => Some(c.as_ref()),
            _ => None,
        })
        .unwrap()
}
fn result(t: &Transcript) -> &TurnDisplayResult {
    t.items
        .iter()
        .find_map(|i| match &i.content {
            TranscriptContent::Result(r) => Some(r.as_ref()),
            _ => None,
        })
        .unwrap()
}

fn opening_error_types(error: &agent::OpenError) {
    if let agent::OpenFailure::SnapshotEncoding(error) = &error.cause {
        let _: &SnapshotError = error;
        match error.kind {
            SnapshotErrorKind::Missing
            | SnapshotErrorKind::ReadFailed
            | SnapshotErrorKind::TooLarge
            | SnapshotErrorKind::InvalidUtf8
            | SnapshotErrorKind::UnsupportedVersion
            | SnapshotErrorKind::Shape => {}
        }
    }
    if let agent::OpenFailure::SnapshotArguments(error) = &error.cause {
        match error {
            LaunchArgsError::Shape | LaunchArgsError::AbsolutePathRequired => {}
        }
    }
}

#[test]
fn model_names_cover_launch_confirmation_capture_queue_controls_and_close() {
    let scene = fixture::Scene::new(false);
    let h = &scene.h;
    assert!(matches!(
        h.open(h.request(), false),
        Err(Rejection::ConfirmationRequired)
    ));
    h.load(false);
    let executable = h.tree.0.join("FAKE-a.exe");
    let set = h.cx.read(|cx| {
        h.settings.read(cx).submit(SettingsCommand::Set(
            SettingKey::Claude,
            Some(SettingValue::Path(executable.to_str().unwrap().into())),
        ))
    });
    h.cx.run_until_parked();
    set.now_or_never().unwrap().unwrap();
    let launch = h.cx.update(|cx| {
        cx.new(|cx| {
            LaunchService::new(
                h.settings.clone(),
                &SettingsLocations {
                    settings_directory: Ok(h.tree.0.join("settings")),
                    local_app_data: Ok(h.tree.0.clone()),
                },
                cx,
            )
        })
    });
    h.cx.run_until_parked();
    h.cx.read(|cx| {
        assert!(matches!(
            launch.read(cx).statuses()[0].availability,
            Availability::Ready(_)
        ))
    });
    let prepared = h.cx.read(|cx| {
        launch
            .read(cx)
            .prepare(Agent::Claude, h.tree.0.join("FAKE-b.exe"), cx)
    });
    h.cx.run_until_parked();
    let prepared = prepared.now_or_never().unwrap().unwrap();
    assert_eq!(prepared.details.verification(), "연동 미검증");
    h.open(prepared.request, true).unwrap();
    h.cx.run_until_parked();
    let document = h.document("1,1,Fake,,,x\n");
    let whole = h.attach(&document, PromptScope::WholeDocument);
    let selected = h.attach(
        &document,
        PromptScope::Selected(vec![ScopeItem::Slot(hbs_doc::SlotKey {
            tc: 1,
            sequence: 1,
        })]),
    );
    let id = h
        .send(Draft {
            message: "user original".into(),
            attachments: vec![selected],
        })
        .unwrap()
        .unwrap();
    h.cx.run_until_parked();
    assert!(
        matches!(&transcript(&scene,id).items[0].content, TranscriptContent::User { text: t, attachments } if text(t) == "user original" && matches!(&attachments[0].scope, PromptScope::Selected(_)))
    );
    assert!(
        h.send(Draft {
            message: "queued".into(),
            attachments: vec![whole]
        })
        .unwrap()
        .is_none()
    );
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
    h.cx.update(|cx| h.service.update(cx, |s, cx| s.delete_queued(cx)));
    assert!(h.cx.read(|cx| h.service.read(cx).queued().is_none()));
    scene.permission(8, "t");
    let permission = h.snapshot().active.unwrap().pending_permissions[0].clone();
    assert_eq!(
        permission
            .options
            .iter()
            .map(|o| o.kind.clone())
            .collect::<Vec<_>>(),
        vec![
            acp::OptionKind::AllowOnce,
            acp::OptionKind::RejectOnce,
            acp::OptionKind::AllowAlways,
            acp::OptionKind::RejectAlways,
            acp::OptionKind::Unknown("future".into())
        ]
    );
    for option in ["always", "never", "future"] {
        assert!(matches!(
            h.cx.update(|cx| h.service.update(cx, |s, cx| s.decide(
                id,
                permission.token,
                acp::Decision::Select(option.into()),
                cx
            ))),
            Err(Rejection::OptionNotSelectable)
        ));
    }
    h.cx.update(|cx| {
        h.service.update(cx, |s, cx| {
            s.decide(
                id,
                permission.token,
                acp::Decision::Select("yes".into()),
                cx,
            )
        })
    })
    .unwrap();
    h.cx.run_until_parked();
    assert!(
        matches!(&tool(&transcript(&scene,id)).permissions[0].decision.as_ref().unwrap().result, Ok(acp::DecisionResult::Replied(reply)) if reply.outcome == acp::PermissionOutcome::Selected("yes".into()))
    );
    scene.permission(9, "t");
    let token = h.snapshot().active.unwrap().pending_permissions[0].token;
    h.cx.update(|cx| {
        h.service
            .update(cx, |s, cx| s.decide(id, token, acp::Decision::Reject, cx))
    })
    .unwrap();
    h.cx.run_until_parked();
    assert!(
        matches!(&tool(&transcript(&scene,id)).permissions[1].decision.as_ref().unwrap().result, Ok(acp::DecisionResult::Replied(reply)) if reply.outcome == acp::PermissionOutcome::Selected("no".into()))
    );
    h.send(Draft {
        message: "next".into(),
        attachments: vec![],
    })
    .unwrap();
    h.cx.update(|cx| h.service.update(cx, |s, cx| s.send_now(cx)))
        .unwrap();
    h.cx.run_until_parked();
    assert!(h.snapshot().active.unwrap().cancellation.requested());
    scene.finish("cancelled");
    assert!(result(&transcript(&scene, id)).cancellation_confirmed);
    assert!(h.snapshot().active.is_some());
    h.cx.update(|cx| h.service.update(cx, |s, cx| s.cancel(cx)))
        .unwrap();
    h.cx.run_until_parked();
    let closing_id = h.snapshot().active.unwrap().id;
    h.close();
    h.cx.run_until_parked();
    let s = h.snapshot();
    assert!(matches!(s.stage, Stage::Ended));
    assert!(matches!(
        s.close.as_ref().unwrap().process,
        agent::Step::NotNeeded
    ));
    assert!(result(&transcript(&scene, closing_id)).closed);
    // Name every snapshot field through the model boundary, including raw evidence.
    let ConversationSnapshot {
        stage: _,
        opened,
        active,
        events,
        dropped_events,
        turns,
        dropped_turns,
        usage,
        last_cancellation,
        close,
        closed_turn,
        empty_root_cleanup,
        display,
    } = s;
    assert!(
        opened.is_some()
            && active.is_none()
            && !events.is_empty()
            && dropped_events == 0
            && !turns.is_empty()
            && dropped_turns == 0
            && usage.is_none()
            && last_cancellation.is_some()
            && close.is_some()
            && closed_turn.is_some()
            && empty_root_cleanup.is_none()
            && display.usage.is_none()
    );
    h.cx.read(|cx| {
        let s = h.service.read(cx);
        assert!(
            s.launch_notice().is_some()
                && s.opening_knowledge().is_some()
                && !s.knowledge_changed()
                && s.draft(id).is_some()
                && s.last_apply().is_none()
        );
    });
}

#[test]
fn streaming_merges_messages_tool_patches_permissions_and_last_plan() {
    let scene = fixture::Scene::new(false);
    scene.open();
    scene.update(r#"{"sessionUpdate":"notice","severity":"info","title":"outside"}"#);
    assert_eq!(scene.h.snapshot().display.outside_turn.items.len(), 1);
    let id = scene.start("user");
    for t in ["one", "two", "three"] {
        scene.update(&format!(r#"{{"sessionUpdate":"agent_message_chunk","messageId":"m","content":{{"type":"text","text":"{t}"}}}}"#));
    }
    let before = transcript(&scene, id);
    assert!(
        matches!(&before.items[1].content,TranscriptContent::Text { text:t,.. } if text(t)=="onetwothree")
    );
    scene.update(r#"{"sessionUpdate":"agent_message_chunk","messageId":"new","content":{"type":"text","text":"new"}}"#);
    assert_eq!(transcript(&scene, id).items.len(), 3);
    scene.update(fixture::UPDATES[3]);
    scene.permission(10, "t");
    scene.update(fixture::UPDATES[4]);
    scene.update(r#"{"sessionUpdate":"tool_call_update","toolCallId":"t","status":"completed","title":"done"}"#);
    let t = transcript(&scene, id);
    let c = tool(&t);
    assert_eq!(
        t.items
            .iter()
            .filter(|i| matches!(i.content, TranscriptContent::Tool(_)))
            .count(),
        1
    );
    assert_eq!(&*c.title.as_ref().unwrap().value, "done");
    assert_eq!(*c.kind.as_ref().unwrap().value, acp::ToolKind::Edit);
    assert_eq!(
        *c.status.as_ref().unwrap().value,
        acp::ToolStatus::Completed
    );
    assert!(matches!(
        &c.content.as_ref().unwrap().value[0],
        acp::ToolContent::Diff {
            old_text: acp::OldText::NewFile,
            ..
        }
    ));
    assert_eq!(
        c.locations.as_ref().unwrap().value[0].path,
        "C:\\FAKE\\a.csv"
    );
    assert!(matches!(
        c.permissions[0].resolution,
        acp::Resolution::AwaitingDecision
    ));
    scene.update(fixture::UPDATES[5]);
    scene.update(r#"{"sessionUpdate":"plan","entries":[{"content":"done","priority":"low","status":"completed"}]}"#);
    let t = transcript(&scene, id);
    assert_eq!(
        t.items
            .iter()
            .filter(|i| matches!(i.content, TranscriptContent::Plan { .. }))
            .count(),
        1
    );
    assert!(t.items.iter().any(
        |i| matches!(&i.content,TranscriptContent::Plan{entries,..} if entries[0].content=="done")
    ));
    assert!(
        matches!(&before.items[1].content,TranscriptContent::Text{text:t,..} if text(t)=="onetwothree")
    );
    scene.finish("end_turn");
    scene.h.close();
    scene.h.cx.run_until_parked();
}

#[test]
fn script_exposes_all_variants_invalid_usage_auth_stop_reasons_and_disconnect() {
    let auth = fixture::Scene::new(true);
    auth.open();
    if let Stage::OpenFailed(failure) = auth.h.snapshot().stage
        && let OpenFailure::Agent(error) = failure.as_ref()
    {
        opening_error_types(error);
    } else {
        panic!("expected the original opening error");
    }
    assert!(matches!(auth.h.snapshot().stage,Stage::OpenFailed(e) if e.authentication_required()));
    let scene = fixture::Scene::new(false);
    scene.open();
    let id = scene.start("all");
    scene.all_updates();
    let t = transcript(&scene, id);
    assert!(t.items.iter().any(|i|matches!(&i.content,TranscriptContent::Raw(e) if matches!(e.content,acp::DisplayContent::Malformed(_)))));
    assert!(t.items.iter().any(|i|matches!(&i.content,TranscriptContent::Raw(e) if matches!(&e.content,acp::DisplayContent::Raw(acp::UpdateKind::Unknown(k)) if k=="future_update"))));
    assert!(matches!(
        scene.h.snapshot().display.usage.as_ref().unwrap().content,
        acp::DisplayContent::Malformed(_)
    ));
    for (i, (reason, expected)) in [
        ("end_turn", acp::StopReason::EndTurn),
        ("max_tokens", acp::StopReason::MaxTokens),
        ("max_turn_requests", acp::StopReason::MaxTurnRequests),
        ("refusal", acp::StopReason::Refusal),
        ("cancelled", acp::StopReason::Cancelled),
        ("future", acp::StopReason::Unknown("future".into())),
    ]
    .into_iter()
    .enumerate()
    {
        let turn = if i == 0 { id } else { scene.start("next") };
        scene.finish(reason);
        let t = transcript(&scene, turn);
        let r = result(&t);
        assert_eq!(
            r.report
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap()
                .prompt
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap()
                .stop_reason,
            expected
        );
    }
    let id = scene.start("disconnect");
    scene
        .h
        .cx
        .update(|cx| scene.h.service.update(cx, |s, cx| s.cancel(cx)))
        .unwrap();
    scene.h.cx.run_until_parked();
    assert!(scene.h.snapshot().active.unwrap().cancellation.requested());
    scene.disconnect();
    let t = transcript(&scene, id);
    let r = result(&t);
    assert!(
        !r.cancellation_confirmed && r.cancellation.as_ref().is_some_and(CancelState::requested)
    );
    assert!(matches!(scene.h.snapshot().stage, Stage::Unusable));
    assert!(matches!(
        &r.report.as_ref().unwrap().as_ref().unwrap().prompt,
        Some(Err(acp::Error {
            kind: acp::ErrorKind::NoResponse(_),
            ..
        }))
    ));
    scene.h.close();
    scene.h.cx.run_until_parked();
}

#[test]
fn transcript_survives_raw_eviction_and_has_independent_visible_limits() {
    let scene = fixture::Scene::new(false);
    scene.open();
    let id = scene.start("user");
    let chunk = r#"{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"가"}}"#;
    for _ in 0..140 {
        scene.update(chunk);
    }
    let s = scene.h.snapshot();
    assert_eq!(s.events.len(), EVENT_LIMIT);
    assert_eq!(s.dropped_events, 12);
    assert!(
        matches!(&transcript(&scene,id).items[1].content,TranscriptContent::Text{text:t,..} if text(t)=="가".repeat(140))
    );
    let large = "x".repeat(16384);
    for _ in 0..130 {
        scene.update(&format!(r#"{{"sessionUpdate":"agent_message_chunk","content":{{"type":"text","text":"{large}"}}}}"#));
    }
    let t = transcript(&scene, id);
    assert!(t.retained_bytes <= DISPLAY_BYTE_LIMIT);
    assert!(
        matches!(&t.items[0].content,TranscriptContent::Truncated(c) if c.bytes>0 && c.items>0)
    );
    for _ in 0..(DISPLAY_ITEM_LIMIT + 3) {
        scene.update(r#"{"sessionUpdate":"notice","severity":"info","title":"bounded"}"#);
    }
    let t = transcript(&scene, id);
    assert!(t.items.len() <= DISPLAY_ITEM_LIMIT + 1);
    assert!(matches!(&t.items[0].content,TranscriptContent::Truncated(c) if c.items>=4));
    scene.finish("end_turn");
    for _ in 0..TURN_LIMIT {
        scene.start("next");
        scene.finish("end_turn");
    }
    let s = scene.h.snapshot();
    assert_eq!(s.turns.len(), TURN_LIMIT);
    assert_eq!(s.display.turns.len(), TURN_LIMIT);
    assert!(!s.display.turns.contains_key(&id));
    let forget = s.turns[0].id;
    scene
        .h
        .cx
        .update(|cx| {
            scene
                .h
                .service
                .update(cx, |s, cx| s.forget_turn(forget, cx))
        })
        .unwrap();
    scene.h.cx.run_until_parked();
    assert!(!scene.h.snapshot().display.turns.contains_key(&forget));
    scene.h.close();
    scene.h.cx.run_until_parked();
}

#[test]
fn added_error_displays_preserve_original_causes_and_paths() {
    let location = LocationError {
        path: Some("C:/FAKE/location".into()),
        reason: "FAKE original location cause".into(),
    };
    for message in [
        location.to_string(),
        OpenFailure::Location(location).to_string(),
    ] {
        assert!(message.contains("FAKE original location cause"));
        assert!(message.contains("FAKE/location"));
    }
    let without_path = LocationError {
        path: None,
        reason: "FAKE missing location".into(),
    };
    assert_eq!(
        without_path.to_string(),
        "대화 자리 오류: FAKE missing location"
    );
    let scene = fixture::Scene::new(true);
    scene.open();
    let Stage::OpenFailed(failure) = scene.h.snapshot().stage else {
        panic!("expected open error")
    };
    let OpenFailure::Agent(original) = failure.as_ref() else {
        panic!("expected agent error")
    };
    assert!(failure.to_string().contains(&original.to_string()));
    assert!(failure.to_string().contains("스냅샷 경로(제거 확인 안 됨)"));
    let start = agent::TurnStartError::ConversationUnavailable;
    assert_eq!(
        TurnFailure::Start(start.clone()).to_string(),
        start.to_string()
    );
    let context = Arc::new(agent::ContextTurnError::Start(start));
    assert_eq!(
        TurnFailure::Context(context.clone()).to_string(),
        context.to_string()
    );
}

#[test]
fn launch_descriptions_cover_each_variant_without_losing_invalid_setting_text() {
    let problem = SettingsProblem::location("FAKE settings cause");
    let input = InputProblem::Paths(vec![
        PathProblem {
            key: SettingKey::Claude,
            state: PathState::Checking,
            item: ItemState::Loading,
        },
        PathProblem {
            key: SettingKey::CodexNode,
            state: PathState::Unavailable {
                path: Some("C:/FAKE/path".into()),
                reason: "FAKE unavailable".into(),
            },
            item: ItemState::Invalid {
                raw: "FAKE original value".into(),
                problem: problem.clone(),
            },
        },
        PathProblem {
            key: SettingKey::CodexEntry,
            state: PathState::Unavailable {
                path: None,
                reason: "FAKE absent".into(),
            },
            item: ItemState::FileError(problem.clone()),
        },
        PathProblem {
            key: SettingKey::CodexCli,
            state: PathState::FilePresent {
                path: "C:/FAKE/file".into(),
                default_location: false,
            },
            item: ItemState::Empty,
        },
    ]);
    let text = unavailable_description(&Unavailable::Input(input));
    for expected in [
        "확인 중",
        "FAKE/path",
        "FAKE unavailable",
        "FAKE original value",
        "FAKE settings cause",
        "FAKE absent",
        "FAKE/file",
    ] {
        assert!(text.contains(expected), "{expected}");
    }
    assert_eq!(
        InputProblem::Location(problem.clone()).to_string(),
        problem.to_string()
    );
    assert!(
        InputProblem::MissingPathState(SettingKey::Claude)
            .to_string()
            .contains("경로 판정 제공 안 됨")
    );
    let home = WorkspaceError {
        path: "C:/FAKE/home".into(),
        kind: WorkspaceErrorKind::NotDirectory,
    };
    assert!(unavailable_description(&Unavailable::Home(home.clone())).contains(&home.to_string()));
    assert!(
        unavailable_description(&Unavailable::InvalidMeta("FAKE metadata cause".into()))
            .contains("FAKE metadata cause")
    );
    let undecided = Agent::Copilot
        .resolve(launch_line::Inputs::<InputProblem> {
            claude: Ok("C:/FAKE/file".into()),
            codex: Err(InputProblem::MissingPathState(SettingKey::CodexCli)),
            local_app_data: Ok("C:/FAKE/home".into()),
        })
        .unwrap_err();
    let text = unavailable_description(&undecided);
    assert!(text.contains("HC-244") && text.contains("미정") && text.contains("연동 미검증"));
}

#[test]
fn close_summary_distinguishes_not_needed_finished_error_and_unreaped() {
    let error = WorkspaceError {
        path: "C:/FAKE/workspace".into(),
        kind: WorkspaceErrorKind::NotOwned,
    };
    let mut report = agent::CloseReport {
        workspace_path: "C:/FAKE/workspace".into(),
        snapshot_path: "C:/FAKE/snapshot.json".into(),
        process: agent::Step::NotNeeded,
        preparation: agent::Step::NotNeeded,
        workspace: agent::Step::NotNeeded,
        snapshot: agent::Step::NotNeeded,
    };
    let text = close_summary(&report);
    assert!(
        text.contains("필요 없음(삭제 증거 아님)")
            && text.contains("FAKE/workspace")
            && text.contains("FAKE/snapshot.json")
    );
    report.process = agent::Step::ProcessNotReaped;
    report.preparation = agent::Step::Finished(Err(error.clone()));
    report.workspace = agent::Step::Finished(Err(CleanupError {
        cause: error.clone(),
        remaining_root: report.workspace_path.clone(),
        remaining: Box::default(),
    }));
    report.snapshot = agent::Step::Finished(Err(error.clone()));
    let text = close_summary(&report);
    assert!(text.contains("회수 미확인"));
    assert!(text.contains(&error.to_string()));
    report.process = agent::Step::Finished(Ok(rpc::Exit { code: None }));
    report.preparation = agent::Step::Finished(Ok(()));
    report.workspace = agent::Step::Finished(Ok(()));
    report.snapshot = agent::Step::Finished(Ok(()));
    assert_eq!(
        close_summary(&report),
        "회수: 완료\n준비 되돌리기: 완료\n작업공간: 완료\n스냅샷: 완료"
    );
}

#[test]
fn control_descriptions_preserve_write_failures_and_historical_resolution() {
    let scene = fixture::Scene::new(false);
    scene.open();
    let id = scene.start("fake");
    scene.permission(88, "tool");
    let card = transcript(&scene, id);
    let permission = tool(&card).permissions[0].clone();
    assert_eq!(permission_summary(&permission), "당시 사건: 확인 대기");
    assert_eq!(CancelState::NotRequested.description(), "취소 요청 안 함");
    assert_eq!(CancelState::Sending.description(), "취소 요청 전송 중");
    let error = acp::Error {
        kind: acp::ErrorKind::WrongPhase,
        message: None,
        cleanup: None,
    };
    assert!(
        CancelState::Written(Err(error.clone()))
            .description()
            .contains(&error.to_string())
    );
    let receipt = DecisionReceipt {
        token: permission.permission.token,
        result: Err(error.clone()),
    };
    assert!(receipt.description().contains(&error.to_string()));
    scene
        .h
        .cx
        .update(|cx| {
            scene.h.service.update(cx, |s, cx| {
                s.decide(
                    id,
                    permission.permission.token,
                    acp::Decision::Select("yes".into()),
                    cx,
                )
            })
        })
        .unwrap();
    scene.h.cx.run_until_parked();
    assert!(
        permission_summary(&tool(&transcript(&scene, id)).permissions[0])
            .contains("선택지 yes · 응답 쓰기 완료")
    );
    scene.permission(89, "other");
    scene
        .h
        .cx
        .update(|cx| scene.h.service.update(cx, |s, cx| s.cancel(cx)))
        .unwrap();
    scene.h.cx.run_until_parked();
    assert_eq!(
        scene
            .h
            .snapshot()
            .active
            .unwrap()
            .cancellation
            .description(),
        "취소 요청됨"
    );
    let t = transcript(&scene, id);
    assert!(
        t.items
            .iter()
            .filter_map(|i| match &i.content {
                TranscriptContent::Tool(c) if c.id == "other" => Some(c),
                _ => None,
            })
            .any(|c| permission_summary(&c.permissions[0]).contains("권한 요청 취소"))
    );
    scene.h.close();
    scene.h.cx.run_until_parked();
}
