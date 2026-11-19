use super::*;
use crate::details::{Command, ViewState};
use hbs_doc::{Edit, SlotKey};
use hbs_project::{
    selection::{Presence, SelectionSnapshot, SelectionTarget},
    service::{DocumentCommand, OpenDocument},
};
use std::sync::Arc;
#[path = "../fixtures/scenes.rs"]
// Consumer tests deliberately use only part of the specimen's scene catalog.
#[allow(dead_code)]
mod scenes;

impl Ui<'_> {
    fn select_scope(
        &mut self,
        project: &Entity<hbs_project::service::Project>,
        document: &Entity<OpenDocument>,
        target: SelectionTarget,
    ) {
        self.cx.update(|_, cx| {
            let snapshot = document.read(cx).snapshot().clone();
            let selection = project.read(cx).selection().clone();
            selection.update(cx, |s, cx| {
                s.select(snapshot.stamp, snapshot.document, target, cx)
            });
        });
        self.draw();
    }
    fn button_key(&mut self, index: usize, key: &str) {
        self.cx.update(|w, cx| {
            let handle = self.panel.read(cx).buttons[index].clone();
            w.focus(&handle, cx);
        });
        self.draw();
        self.key(key);
    }
    fn row_key(&mut self, predicate: impl Fn(&presentation::Row) -> bool, key: &str) {
        let action = self.cx.update(|_, cx| {
            self.panel
                .read(cx)
                .rows()
                .iter()
                .find(|r| predicate(r))
                .unwrap()
                .action
                .clone()
                .unwrap()
        });
        let (index, focus) = self
            .cx
            .update(|_, cx| self.panel.read(cx).action_focus(&action.key).unwrap());
        self.act(|p, _, cx| p.list.update(cx, |l, cx| l.select(index, cx).unwrap()));
        self.cx.update(|w, cx| w.focus(&focus, cx));
        self.draw();
        self.key(key);
    }
    fn raw_text(&mut self) -> String {
        self.cx.update(|_, cx| {
            self.panel
                .read(cx)
                .rows()
                .iter()
                .filter(|r| r.raw)
                .map(|r| r.text.as_ref())
                .collect()
        })
    }
}

#[test]
fn selected_ranges_merge_recapture_remove_and_keep_names_in_sent_history() {
    let mut scene = fixture::Scene::new(false);
    let document = scene.h.document("TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,,,a\n1,2,Fake,,,b\n2,1,Fake,,,c\n");
    let project = scene.h.project.clone();
    let mut ui = Ui::new(&mut scene, true);
    ui.open(launch::Agent::Claude);
    ui.select_scope(&project, &document, SelectionTarget::TestCase(2));
    ui.button_key(14, "enter");
    let first = ui
        .cx
        .update(|_, cx| ui.panel.read(cx).attachments[0].info().clone());
    assert_eq!(
        first.scope,
        PromptScope::Selected(vec![ScopeItem::TestCase(2)])
    );
    ui.button_key(14, "space");
    assert!(ui.notice().contains("이미 붙인 범위"));
    assert_eq!(
        ui.cx
            .update(|_, cx| ui.panel.read(cx).attachments[0].info().id),
        first.id
    );
    ui.select_scope(
        &project,
        &document,
        SelectionTarget::Slot(SlotKey { tc: 2, sequence: 1 }),
    );
    ui.button_key(14, "enter");
    assert!(ui.notice().contains("범위가 겹칩니다"));
    let operation = ui.cx.update(|_, cx| {
        document.read(cx).submit(DocumentCommand::Edit {
            base: None,
            edits: vec![Edit::Replace {
                span: hbs_doc::Span { start: 0, end: 0 },
                text: "# fake edit\n".into(),
            }],
        })
    });
    ui.draw();
    operation.now_or_never().unwrap().unwrap();
    ui.select_scope(
        &project,
        &document,
        SelectionTarget::Slot(SlotKey { tc: 1, sequence: 2 }),
    );
    ui.button_key(14, "enter");
    ui.cx.update(|_, cx| {
        let p = ui.panel.read(cx);
        assert_eq!(p.attachments.len(), 1);
        assert_ne!(p.attachments[0].info().stamp, first.stamp);
        assert_eq!(
            p.attachments[0].info().stamp,
            document.read(cx).snapshot().stamp
        );
        assert_eq!(
            p.attachments[0].info().scope,
            PromptScope::Selected(vec![
                ScopeItem::TestCase(2),
                ScopeItem::Slot(SlotKey { tc: 1, sequence: 2 })
            ])
        );
        assert!(p.chips[0].text.contains("original.csv"));
        assert!(p.chips[0].text.contains("경로:"));
        assert!(p.chips[0].text.contains("TC 1 / Sequence 2"));
    });
    ui.button_key(15, "space");
    assert_eq!(
        ui.cx
            .update(|_, cx| ui.panel.read(cx).attachments[0].info().scope.clone()),
        PromptScope::Selected(vec![ScopeItem::TestCase(2)])
    );
    ui.button_key(14, "enter");
    ui.set("FAKE ranges");
    ui.key("enter");
    assert!(ui.text().contains("original.csv"));
    assert!(ui.text().contains("TC 2"));
    assert!(ui.text().contains("TC 1 / Sequence 2"));
    assert!(!ui.text().contains("문서 전체"));
    ui.close();
}

#[test]
fn invalid_selection_states_never_become_a_scope() {
    let mut scene = fixture::Scene::new(false);
    let document = scene.h.document("1,1,Fake,,,\n");
    let project = scene.h.project.clone();
    let authoring_path = scene.h.tree.0.join("FAKE-source.hbtc");
    std::fs::write(&authoring_path, "tc 1\n  slot 1\n    Fake\n").unwrap();
    let open = scene
        .h
        .cx
        .update(|cx| project.update(cx, |p, cx| p.open_authoring(authoring_path, cx)));
    scene.h.cx.run_until_parked();
    let authoring = open.now_or_never().unwrap().unwrap();
    let snapshot = scene.h.cx.read(|cx| document.read(cx).snapshot().clone());
    let mut ui = Ui::new(&mut scene, true);
    ui.open(launch::Agent::Claude);
    ui.button_key(14, "enter");
    assert!(ui.notice().contains("선택한 범위가 없습니다"));
    ui.select_scope(
        &project,
        &document,
        SelectionTarget::Row(snapshot.document.rows()[0].id),
    );
    ui.button_key(14, "enter");
    assert!(ui.notice().contains("행 선택은 붙일 수 없습니다"));
    ui.select_scope(&project, &document, SelectionTarget::TestCase(99));
    ui.button_key(14, "enter");
    assert!(ui.notice().contains("선택 범위가 문서에 없습니다"));
    let mut selection = SelectionSnapshot {
        origin: snapshot.stamp.clone(),
        stamp: snapshot.stamp.clone(),
        target: SelectionTarget::TestCase(1),
        presence: Presence::Checking,
    };
    assert!(
        panel::attachments::selected_item(&selection, &snapshot.stamp)
            .unwrap_err()
            .contains("확인 중")
    );
    selection.presence = Presence::Present;
    let other = hbs_project::revision::RevisionStamp::new(
        hbs_project::revision::DocumentId::new(),
        hbs_project::revision::EditorId::new(),
        snapshot.stamp.revision(),
    );
    assert!(
        panel::attachments::selected_item(&selection, &other)
            .unwrap_err()
            .contains("revision이 다릅니다")
    );
    ui.act(|panel, _, cx| {
        let selection = project.read(cx).selection().clone();
        selection.update(cx, |s, cx| {
            s.select(
                snapshot.stamp.clone(),
                snapshot.document.clone(),
                SelectionTarget::TestCase(1),
                cx,
            )
        });
        panel.attach_selection(cx);
    });
    assert!(ui.notice().contains("확인 중"));
    ui.cx.update(|_, cx| {
        let plan = authoring.read(cx).snapshot().plan.as_ref().unwrap().clone();
        let selection = project.read(cx).selection().clone();
        selection.update(cx, |s, cx| {
            s.select(
                plan.stamp.clone(),
                plan.document.clone(),
                SelectionTarget::TestCase(1),
                cx,
            )
        });
    });
    ui.draw();
    ui.button_key(14, "enter");
    assert!(ui.notice().contains("파일 형식 미정"));
    assert!(
        ui.cx
            .update(|_, cx| ui.panel.read(cx).attachments.is_empty())
    );
    ui.close();
}

#[test]
fn each_document_has_its_own_chip_and_limit_is_visible() {
    let mut scene = fixture::Scene::new(false);
    let project = scene.h.project.clone();
    let workspace = scene.h.workspace.clone();
    let mut documents = vec![];
    for index in 0..=ATTACHMENT_LIMIT {
        let path = scene.h.tree.0.join(format!("FAKE-{index}.csv"));
        std::fs::write(&path, "1,1,Fake,,,\n").unwrap();
        let task = scene
            .h
            .cx
            .update(|cx| project.update(cx, |p, cx| p.open(path, cx)));
        scene.h.cx.run_until_parked();
        documents.push(task.now_or_never().unwrap().unwrap());
    }
    let mut ui = Ui::new(&mut scene, true);
    ui.open(launch::Agent::Claude);
    for (i, document) in documents.iter().enumerate() {
        ui.cx.update(|_, cx| {
            workspace.update(cx, |w, cx| {
                w.show_document(Some(document.clone()), cx).unwrap()
            })
        });
        ui.button_key(5, "enter");
        if i < ATTACHMENT_LIMIT {
            assert!(ui.notice().is_empty());
        } else {
            assert!(ui.notice().contains("첨부는 8개까지"));
        }
    }
    let remove = ui.cx.update(|_, cx| {
        let p = ui.panel.read(cx);
        assert_eq!(p.chips.len(), ATTACHMENT_LIMIT);
        assert!(p.chips[0].text.contains("FAKE-0.csv"));
        p.chips[0].focus.clone()
    });
    ui.cx.update(|w, cx| w.focus(&remove, cx));
    ui.key("space");
    assert_eq!(ui.cx.update(|_, cx| ui.panel.read(cx).chips.len()), 7);
    ui.set("FAKE many");
    ui.key("enter");
    assert!(!ui.text().contains("FAKE-0.csv"));
    for index in 1..ATTACHMENT_LIMIT {
        assert!(ui.text().contains(&format!("FAKE-{index}.csv")));
    }
    ui.close();
}

#[test]
fn tool_details_preserve_contents_locations_and_each_fields_original_event() {
    let mut scene = fixture::Scene::new(false);
    let mut ui = Ui::new(&mut scene, true);
    ui.open(launch::Agent::Claude);
    ui.set("FAKE tool");
    ui.key("enter");
    let original = scenes::update(scenes::TOOL_DETAIL);
    let status = scenes::update(
        r#"{"sessionUpdate":"tool_call_update","toolCallId":"fake-tool","status":"completed"}"#,
    );
    ui.event(original.clone());
    ui.event(status.clone());
    ui.row_key(
        |r| {
            r.action
                .as_ref()
                .is_some_and(|a| matches!(a.command, Command::Tool(_)))
        },
        "enter",
    );
    let text = ui.text();
    for expected in [
        "FAKE text",
        "image",
        "FAKE opaque",
        "이전 글",
        "FAKE old",
        "새 글",
        "FAKE new",
        "새 파일",
        "변경 제안 아님",
        "Studio가 적용하지 않음",
        "터미널 fake-terminal",
        "터미널 출력 제공 안 됨",
        "future-content",
        "이 버전이 모르는 값",
        "줄 7",
        "줄 제공 안 됨",
    ] {
        assert!(text.contains(expected), "missing {expected}: {text}");
    }
    for (field, raw) in [
        ("title", &original),
        ("kind", &original),
        ("status", &status),
        ("content", &original),
        ("locations", &original),
    ] {
        ui.row_key(|r| r.text == format!("{field} · 출처 사건"), "space");
        assert_eq!(&ui.raw_text(), raw);
        ui.row_key(
            |r| {
                r.action
                    .as_ref()
                    .is_some_and(|a| matches!(a.command, Command::Back))
            },
            "enter",
        );
    }
    ui.event(scenes::update(
        r#"{"sessionUpdate":"tool_call_update","toolCallId":"missing"}"#,
    ));
    ui.row_key(
        |r| {
            r.action
                .as_ref()
                .is_some_and(|a| matches!(a.command, Command::Tool(_)))
                && r.action.as_ref().unwrap().label == "펼치기"
        },
        "space",
    );
    for field in ["title", "kind", "status", "content", "locations"] {
        assert!(
            ui.text()
                .contains(&format!("{field} · 제공 안 됨 · 출처 사건 제공 안 됨"))
        );
    }
    ui.close();
}

#[test]
fn every_event_entry_opens_verbatim_raw_and_large_raw_is_virtual() {
    let mut scene = fixture::Scene::new(false);
    let mut ui = Ui::new(&mut scene, true);
    ui.open(launch::Agent::Claude);
    ui.set("FAKE raw");
    ui.key("enter");
    for (body, label) in [
        (
            r#"{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"FAKE first"}}"#,
            "최근 글 조각",
        ),
        (
            r#"{"sessionUpdate":"agent_message_chunk","content":{"type":"image","data":"FAKE","mimeType":"FAKE"}}"#,
            "콘텐츠",
        ),
        (
            r#"{"sessionUpdate":"plan","entries":[{"content":"FAKE step","priority":"high","status":"pending"}]}"#,
            "계획",
        ),
        (
            r#"{"sessionUpdate":"notice","severity":"info","title":"FAKE notice"}"#,
            "알림",
        ),
        (
            r#"{"sessionUpdate":"FAKE-future","value":1.2300}"#,
            "원문 사건",
        ),
    ] {
        let raw = format!(" \t{} \r\n", scenes::update(body));
        ui.event(raw.clone());
        ui.row_key(|r| r.text == format!("{label} · 출처 사건"), "enter");
        assert_eq!(ui.raw_text(), raw);
        ui.row_key(
            |r| {
                r.action
                    .as_ref()
                    .is_some_and(|a| matches!(a.command, Command::Back))
            },
            "space",
        );
    }
    // Real newlines in JSON whitespace, not decoded text: exactly 10,000 lines.
    let raw = format!(
        "{}{}",
        " \n".repeat(10_000),
        scenes::update(r#"{"sessionUpdate":"notice","severity":"info","title":"FAKE large"}"#)
    );
    ui.event(raw.clone());
    let action = ui.cx.update(|_, cx| {
        ui.panel
            .read(cx)
            .rows()
            .iter()
            .rev()
            .find(|r| r.text == "알림 · 출처 사건")
            .unwrap()
            .action
            .clone()
            .unwrap()
    });
    ui.act(|p, w, cx| p.activate(action, w, cx));
    assert_eq!(ui.raw_text(), raw);
    ui.cx.update(|_, cx| {
        let list = ui.panel.read(cx).list.read(cx);
        assert!(list.count() > 10000);
        assert!(list.frame().constructed < 100);
    });
    ui.row_key(
        |r| {
            r.action
                .as_ref()
                .is_some_and(|a| matches!(a.command, Command::Back))
        },
        "enter",
    );
    ui.control.push(script::ScriptStep::Disconnect).unwrap();
    ui.draw();
    let transport = ui.cx.update(|_, cx| ui.panel.read(cx).rows().iter().filter_map(|r| r.action.as_ref()).find(|a| matches!(&a.command, Command::Raw(e) if matches!(e.event.as_ref(), acp::Event::Transport(_)))).unwrap().clone());
    ui.act(|p, w, cx| p.activate(transport, w, cx));
    assert!(ui.text().contains("전송 사건 · 원문 메시지 제공 안 됨"));
    ui.close();
}

#[test]
fn knowledge_detail_uses_opening_snapshot_and_remembered_options_are_disabled() {
    let mut scene = fixture::Scene::new(false);
    let supply = scene.h.supply.clone();
    let queries = scene.h.queries.clone();
    let mut ui = Ui::new(&mut scene, true);
    ui.open(launch::Agent::Claude);
    ui.button_key(13, "space");
    let text = ui.text();
    for expected in [
        "실행 파일:",
        "프로젝트 root:",
        "기본 설치 위치: 아니오",
        "프로필: 사용 불가",
        "명령 수:",
        "대역 시나리오 제공 안 됨",
        "근거 계약 ID: HC-",
        "runner 판: 제공 안 됨",
        "catalog 판: 제공 안 됨",
        "KB 판: 제공 안 됨",
        "연동 미검증",
    ] {
        assert!(text.contains(expected), "missing {expected}");
    }
    ui.cx
        .update(|_, cx| supply.update(cx, |s, cx| s.reload(cx)))
        .unwrap();
    ui.draw();
    for _ in 0..3 {
        queries.succeed(true);
        ui.draw();
    }
    assert!(ui.text().contains("지금 불러온 지식과 다름"));
    assert!(ui.text().contains("대역 시나리오 제공 안 됨"));
    ui.row_key(
        |r| {
            r.action
                .as_ref()
                .is_some_and(|a| matches!(a.command, Command::Back))
        },
        "enter",
    );
    ui.set("FAKE");
    ui.key("enter");
    ui.event(scenes::permission(99, "FAKE"));
    ui.cx.update(|_, cx| {
        let rows = ui.panel.read(cx).rows();
        for kind in ["allow_always", "reject_always", "future"] {
            let row = rows
                .iter()
                .find(|r| r.text.contains(kind) && r.choice.is_some())
                .unwrap();
            assert!(!row.choice.as_ref().unwrap().selectable);
        }
    });
    ui.close();
}

#[test]
fn scripted_missing_tc_and_preparation_collection_response_errors_are_human_readable() {
    let (backend, control) = scenes::ScriptResults::new(script::OpeningScript {
        initialization: scenes::INITIALIZATION.into(),
        session: scenes::SESSION.into(),
    });
    let mut scene = fixture::Scene {
        h: fixture::Harness::new(Some(backend.clone())),
        control,
    };
    let document = scene.h.document("1,1,Fake,,,\n");
    let mut ui = Ui::new(&mut scene, true);
    ui.open(launch::Agent::Claude);
    let attachment = ui.cx.update(|_, cx| {
        ui.service.update(cx, |s, cx| {
            s.capture(
                &hbs_project::service::OpenedSource::Csv(document),
                PromptScope::Selected(vec![ScopeItem::TestCase(99)]),
                cx,
            )
            .unwrap()
        })
    });
    let attachment_id = attachment.info().id;
    let revision = attachment.info().stamp.revision();
    ui.act(|p, _, _| p.attachments.push(attachment));
    ui.set("FAKE nonexistent TC");
    ui.key("enter");
    backend
        .finish(Err(TurnFailure::Context(Arc::new(
            agent::ContextTurnError::Prompt(PromptError::UnknownTestCase {
                id: attachment_id,
                tc: 99,
            }),
        ))))
        .unwrap();
    ui.draw();
    assert!(ui.text().contains("TC 99가 없습니다"));
    assert!(!ui.text().contains("UnknownTestCase"));
    let workspace_error = WorkspaceError {
        path: "C:/FAKE/a.csv".into(),
        kind: WorkspaceErrorKind::NotFile,
    };
    for preparation in [
        Err(workspace_error.clone()),
        Ok(Resync {
            documents: vec![ResyncedDocument {
                id: attachment_id,
                name: "FAKE prepared.csv".into(),
                base_revision: revision,
                result: Err(ResyncError {
                    path: "C:/FAKE/a.csv".into(),
                    kind: ResyncErrorKind::Occupied,
                }),
            }],
            retired: vec![RetiredAttachment {
                id: attachment_id,
                name: "FAKE retired.csv".into(),
                result: Err(ResyncError {
                    path: "C:/FAKE/old.csv".into(),
                    kind: ResyncErrorKind::Changed,
                }),
            }],
        }),
    ] {
        ui.set("FAKE failed report");
        ui.key("enter");
        backend
            .finish(Ok(Arc::new(agent::TurnReport {
                workspace: "C:/FAKE".into(),
                attachments: vec![],
                preparation,
                prompt: Some(Err(acp::Error {
                    kind: acp::ErrorKind::WrongPhase,
                    message: None,
                    cleanup: None,
                })),
                collection: Some(Err(workspace_error.clone())),
                extras: vec![],
                cancelled: false,
                usable: true,
            })))
            .unwrap();
        ui.draw();
    }
    let text = ui.text();
    for expected in [
        "준비 실패:",
        "일반 파일이 아닙니다",
        "다른 항목이 차지",
        "첨부 경로가 바뀌었습니다",
        "수집 실패:",
        "현재 대화 단계에서는 요청할 수 없습니다",
    ] {
        assert!(text.contains(expected), "{text}");
    }
    for debug in ["NotFile", "Occupied", "WrongPhase", "Workspace("] {
        assert!(!text.contains(debug));
    }
    // Preparation remains separate from the original Display evidence.
    let prepared = presentation::prepare_view(&ui.snapshot(), &ViewState::default());
    assert!(prepared.rows.iter().any(|r| r.text.contains("턴 결과")));
    ui.close();
}

#[test]
fn large_diff_expands_into_virtual_rows_without_calculating_a_change_set() {
    let mut scene = fixture::Scene::new(false);
    let mut ui = Ui::new(&mut scene, true);
    ui.open(launch::Agent::Claude);
    ui.set("FAKE diff");
    ui.key("enter");
    let lines = "FAKE new\\n".repeat(10_000);
    ui.event(scenes::update(&format!(r#"{{"sessionUpdate":"tool_call","toolCallId":"large","title":"FAKE large diff","kind":"edit","content":[{{"type":"diff","path":"C:/FAKE/large.csv","oldText":"FAKE old","newText":"{lines}"}}]}}"#)));
    ui.row_key(
        |row| {
            row.action
                .as_ref()
                .is_some_and(|a| matches!(a.command, Command::Tool(_)))
        },
        "space",
    );
    ui.cx.update(|_, cx| {
        let panel = ui.panel.read(cx);
        assert_eq!(
            panel
                .rows()
                .iter()
                .filter(|row| row.text == "FAKE new\n")
                .count(),
            10_000
        );
        assert!(
            panel
                .rows()
                .iter()
                .any(|row| row.text.contains("변경 제안 아님"))
        );
        assert!(panel.list.read(cx).frame().constructed < 100);
    });
    ui.close();
}
