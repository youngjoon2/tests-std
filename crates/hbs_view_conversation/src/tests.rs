//! TestPlatform only: no desktop input, screenshots, processes or network.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use futures::FutureExt;
use gpui::{EntityInputHandler, Focusable, VisualTestContext, px, size};
use hbs_project::conversation::*;
use hbs_project::settings::*;
#[path = "detail_tests.rs"]
mod detail_tests;
#[path = "../../hbs_project/fixtures/conversation_display.rs"]
mod fixture;

struct Ui<'a> {
    panel: Entity<ConversationPanel>,
    service: Entity<ConversationService>,
    control: script::ScriptControl,
    cx: &'a mut VisualTestContext,
}
impl<'a> Ui<'a> {
    fn new(scene: &'a mut fixture::Scene, load: bool) -> Self {
        std::fs::write(scene.h.tree.0.join("FAKE-entry.js"), b"FAKE ONLY").unwrap();
        if load {
            scene.h.load(false);
        } else {
            let task = scene
                .h
                .cx
                .read(|cx| scene.h.settings.read(cx).submit(SettingsCommand::Reload));
            scene.h.cx.run_until_parked();
            task.now_or_never().unwrap().unwrap();
        }
        for key in [
            SettingKey::Claude,
            SettingKey::CodexNode,
            SettingKey::CodexEntry,
            SettingKey::CodexCli,
        ] {
            let task = scene.h.cx.read(|cx| {
                scene.h.settings.read(cx).submit(SettingsCommand::Set(
                    key,
                    Some(SettingValue::Path(
                        scene
                            .h
                            .tree
                            .0
                            .join(if key == SettingKey::CodexEntry {
                                "FAKE-entry.js"
                            } else {
                                "FAKE-a.exe"
                            })
                            .to_str()
                            .unwrap()
                            .into(),
                    )),
                ))
            });
            scene.h.cx.run_until_parked();
            task.now_or_never().unwrap().unwrap();
        }
        let launch = scene.h.cx.update(|cx| {
            cx.new(|cx| {
                launch::LaunchService::new(
                    scene.h.settings.clone(),
                    &SettingsLocations {
                        settings_directory: Ok(scene.h.tree.0.join("settings")),
                        local_app_data: Ok(scene.h.tree.0.clone()),
                    },
                    cx,
                )
            })
        });
        scene.h.cx.run_until_parked();
        scene.h.cx.update(|cx| {
            install_keymap(cx);
            hbs_ui::install_text_input_keymap(cx).unwrap();
        });
        let workspace = scene.h.workspace.clone();
        let service = scene.h.service.clone();
        let knowledge = scene.h.tree.0.join("FAKE-b.exe");
        let (panel, cx) = scene.h.cx.add_window_view(|window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            ConversationPanel::new(
                workspace,
                service.clone(),
                launch,
                knowledge,
                appearance,
                window,
                cx,
            )
        });
        cx.simulate_resize(size(px(1050.), px(900.)));
        let mut this = Self {
            panel,
            service,
            control: scene.control.clone(),
            cx,
        };
        this.draw();
        this
    }
    fn act(
        &mut self,
        action: impl FnOnce(&mut ConversationPanel, &mut Window, &mut gpui::Context<ConversationPanel>),
    ) {
        self.cx
            .update(|window, cx| self.panel.update(cx, |panel, cx| action(panel, window, cx)));
        self.draw();
    }
    fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|w, cx| w.draw(cx).clear(cx));
    }
    fn open(&mut self, agent: launch::Agent) {
        self.act(|p, w, cx| p.choose(agent, w, cx));
        assert!(
            self.cx
                .update(|_, cx| self.panel.read(cx).confirmation.is_some())
        );
        self.act(|p, w, cx| {
            p.confirm(w, cx);
            p.confirm(w, cx);
        });
    }
    fn set(&mut self, text: &str) {
        self.act(|p, w, cx| {
            p.input
                .update(cx, |i, cx| i.set_value(text, w, cx).unwrap());
            w.focus(&p.input.focus_handle(cx), cx);
        });
    }
    fn key(&mut self, key: &str) {
        self.cx.simulate_keystrokes(key);
        self.draw();
    }
    fn event(&mut self, message: String) {
        self.control
            .push(script::ScriptStep::Event(message))
            .unwrap();
        self.draw();
    }
    fn finish(&mut self, reason: &str) {
        self.control
            .push(script::ScriptStep::Finish(format!(
                r#"{{"jsonrpc":"2.0","id":3,"result":{{"stopReason":"{reason}"}}}}"#
            )))
            .unwrap();
        self.draw();
    }
    fn snapshot(&mut self) -> ConversationSnapshot {
        self.cx
            .update(|_, cx| self.service.read(cx).snapshot().clone())
    }
    fn text(&mut self) -> String {
        self.cx.update(|_, cx| {
            self.panel
                .read(cx)
                .texts()
                .iter()
                .map(|s| s.as_ref())
                .collect::<Vec<_>>()
                .join("\n")
        })
    }
    fn input(&mut self) -> String {
        self.cx
            .update(|_, cx| self.panel.read(cx).input.read(cx).value().to_owned())
    }
    fn notice(&mut self) -> String {
        self.cx
            .update(|_, cx| self.panel.read(cx).notice.to_string())
    }
    fn focus_option(&mut self, option: &str) {
        let (index, focus) = self
            .cx
            .update(|_, cx| self.panel.read(cx).choice_focus(option).unwrap());
        self.act(|p, _, cx| p.list.update(cx, |l, cx| l.select(index, cx).unwrap()));
        self.cx.update(|w, cx| w.focus(&focus, cx));
        self.draw();
    }
    fn header(&mut self) -> String {
        self.cx.update(|_, cx| {
            self.panel
                .read(cx)
                .header
                .iter()
                .map(|s| s.as_ref())
                .collect::<Vec<_>>()
                .join("\n")
        })
    }
    fn close(&mut self) {
        self.act(|p, w, cx| {
            p.close(w, cx);
            p.close(w, cx);
        });
    }
}

#[test]
fn confirmation_is_consumed_once_cancel_does_not_open_and_reprepare_reads_current_settings() {
    let mut scene = fixture::Scene::new(false);
    let settings = scene.h.settings.clone();
    let mut ui = Ui::new(&mut scene, true);
    ui.act(|p, w, cx| p.choose(launch::Agent::Claude, w, cx));
    assert!(
        ui.cx
            .update(|_, cx| ui.panel.read(cx).confirmation.is_some())
    );
    ui.act(|p, w, cx| p.dismiss(w, cx));
    assert!(matches!(ui.snapshot().stage, Stage::Closed));
    let task = ui.cx.update(|_, cx| {
        settings
            .read(cx)
            .submit(SettingsCommand::Set(SettingKey::Claude, None))
    });
    ui.draw();
    task.now_or_never().unwrap().unwrap();
    ui.act(|p, w, cx| p.choose(launch::Agent::Claude, w, cx));
    assert!(
        ui.cx
            .update(|_, cx| ui.panel.read(cx).confirmation.is_none())
    );
    ui.open(launch::Agent::Codex);
    assert!(matches!(ui.snapshot().stage, Stage::Open));
    assert!(ui.header().contains("Codex"));
    ui.close();
    assert!(matches!(ui.snapshot().stage, Stage::Ended));
    assert!(ui.header().contains("회수"));
    ui.act(|p, w, cx| p.choose(launch::Agent::Codex, w, cx));
    assert!(
        ui.cx
            .update(|_, cx| ui.panel.read(cx).confirmation.is_some())
    );
    ui.act(|p, w, cx| p.dismiss(w, cx));
}

#[test]
fn login_requirement_and_missing_knowledge_are_original_failures() {
    let mut scene = fixture::Scene::new(true);
    let mut ui = Ui::new(&mut scene, true);
    ui.open(launch::Agent::Codex);
    assert!(matches!(ui.snapshot().stage, Stage::OpenFailed(_)));
    for expected in [
        "벤더 CLI에서 로그인 필요",
        "codex-home",
        "CODEX_HOME",
        "CODEX_PATH",
        "FAKE login required",
    ] {
        assert!(ui.header().contains(expected));
    }
    drop(ui);
    let mut absent = fixture::Scene::new(false);
    let mut ui = Ui::new(&mut absent, false);
    ui.open(launch::Agent::Claude);
    assert!(matches!(
        ui.snapshot().stage,
        Stage::Unavailable(Rejection::Knowledge { .. })
    ));
    assert!(ui.header().contains("명령 지식 없음"));
}

#[test]
fn enter_ime_queue_edit_delete_and_send_now_use_the_service() {
    let mut scene = fixture::Scene::new(false);
    let mut ui = Ui::new(&mut scene, true);
    ui.open(launch::Agent::Claude);
    ui.set("FAKE first");
    ui.act(|p, w, cx| {
        p.input.update(cx, |i, cx| {
            i.replace_and_mark_text_in_range(None, "한", None, w, cx)
        })
    });
    ui.key("enter");
    assert!(ui.snapshot().active.is_none());
    ui.act(|p, w, cx| {
        p.input
            .update(cx, |i, cx| i.replace_text_in_range(None, "한", w, cx))
    });
    ui.key("shift-enter");
    assert!(ui.input().contains('\n'));
    ui.key("enter");
    assert!(ui.input().is_empty());
    assert!(ui.snapshot().active.is_some());
    ui.set("queued");
    ui.key("enter");
    assert!(ui.input().is_empty());
    ui.set("second queue");
    ui.key("enter");
    assert_eq!(ui.input(), "second queue");
    assert!(ui.notice().contains("대기 글이 이미 있습니다"));
    ui.set("");
    ui.act(|p, w, cx| p.edit_queue(w, cx));
    assert_eq!(ui.input(), "queued");
    ui.set("edited");
    ui.key("enter");
    assert_eq!(
        ui.cx
            .update(|_, cx| ui.service.read(cx).queued().unwrap().message.clone()),
        "edited"
    );
    ui.act(|p, w, cx| p.delete_queue(w, cx));
    assert!(ui.cx.update(|_, cx| ui.service.read(cx).queued().is_none()));
    ui.set("next");
    ui.key("enter");
    let id = ui.snapshot().active.unwrap().id;
    ui.act(|p, w, cx| {
        p.send_now(w, cx);
        p.send_now(w, cx);
    });
    assert!(ui.header().contains("취소 요청됨"));
    assert!(!ui.text().contains("\n취소됨\n"));
    ui.finish("cancelled");
    assert_ne!(ui.snapshot().active.unwrap().id, id);
    assert!(ui.text().contains("취소됨"));
    // The next turn can be stopped; the old turn's local latch must not leak.
    ui.act(|p, w, cx| p.cancel(w, cx));
    assert!(ui.snapshot().active.unwrap().cancellation.requested());
    ui.close();
}

#[test]
fn permission_keys_target_first_pending_and_disable_remembered_unknown_choices() {
    let mut scene = fixture::Scene::new(false);
    let mut ui = Ui::new(&mut scene, true);
    ui.open(launch::Agent::Claude);
    ui.set("fake");
    ui.key("enter");
    for (id, tool) in [(31, "first"), (32, "second")] {
        let text = format!(
            r#"{{"jsonrpc":"2.0","id":{id},"method":"session/request_permission","params":{{"sessionId":"fake-session","toolCall":{{"toolCallId":"{tool}","title":"FAKE title","kind":"edit"}},"options":[{{"optionId":"yes","name":"FAKE allow","kind":"allow_once"}},{{"optionId":"no","name":"FAKE reject","kind":"reject_once"}},{{"optionId":"always","name":"FAKE remembered","kind":"allow_always"}},{{"optionId":"future","name":"FAKE unknown","kind":"future"}}]}}}}"#
        );
        ui.event(text);
    }
    assert!(ui.header().contains("도구 first"));
    assert!(ui.text().contains("에이전트 쪽에 기억되어"));
    assert!(ui.text().contains("이 버전이 모르는 값"));
    // TS-1: observe the value actually passed to Button::disabled, independently
    // of the service's rejection of an accidentally enabled remembered choice.
    ui.cx.update(|_, cx| {
        let rows = ui.panel.read(cx).rows();
        for kind in ["allow_always", "future"] {
            let row = rows
                .iter()
                .find(|r| r.text.contains(kind) && r.choice.is_some())
                .unwrap();
            assert!(!row.choice.as_ref().unwrap().selectable);
        }
    });
    assert!(ui.text().contains("권한 · 확인 대기"));
    for option in ["always", "future"] {
        ui.focus_option(option);
        ui.key("space");
        assert!(ui.snapshot().active.unwrap().decisions.is_empty());
    }
    ui.set("");
    ui.act(|p, w, cx| {
        p.input.update(cx, |i, cx| {
            i.replace_and_mark_text_in_range(None, "한", None, w, cx)
        })
    });
    ui.key("shift-alt-a");
    assert!(ui.snapshot().active.unwrap().decisions.is_empty());
    ui.act(|p, w, cx| {
        p.input
            .update(cx, |i, cx| i.replace_text_in_range(None, "한", w, cx))
    });
    ui.key("shift-alt-a");
    let active = ui.snapshot().active.unwrap();
    assert_eq!(active.pending_permissions.len(), 1);
    assert_eq!(active.pending_permissions[0].tool_call_id, "second");
    assert_eq!(active.decisions.len(), 1);
    assert!(ui.text().contains("선택지 yes · 응답 쓰기 완료"));
    ui.key("shift-alt-x");
    ui.key("shift-alt-x");
    assert_eq!(ui.snapshot().active.unwrap().decisions.len(), 2);
    assert!(!ui.header().contains("확인 대기"));
    assert!(ui.text().contains("선택지 no · 응답 쓰기 완료"));
    assert!(ui.text().contains("권한 · 과거 기록"));
    assert!(!ui.text().contains("권한 · 확인 대기"));
    ui.close();
}

#[test]
fn disconnect_after_cancel_never_becomes_confirmed_cancellation() {
    let mut scene = fixture::Scene::new(false);
    let mut ui = Ui::new(&mut scene, true);
    ui.open(launch::Agent::Claude);
    ui.set("fake");
    ui.key("enter");
    ui.act(|p, w, cx| p.cancel(w, cx));
    ui.control.push(script::ScriptStep::Disconnect).unwrap();
    ui.draw();
    assert!(ui.text().contains("취소 요청됨"));
    assert!(!ui.text().contains("\n취소됨\n"));
    assert!(ui.text().contains("응답 없이 연결 종료"));
    assert!(!ui.text().contains("NoResponse"));
    ui.close();
}

#[test]
fn long_reply_builds_only_visible_rows_and_preserves_scrolled_position() {
    let mut scene = fixture::Scene::new(false);
    let mut ui = Ui::new(&mut scene, true);
    ui.open(launch::Agent::Claude);
    ui.set("fake");
    ui.key("enter");
    let text = "FAKE line\\n".repeat(10_000);
    ui.event(fixture::update_message(&format!(
        r#"{{"sessionUpdate":"agent_message_chunk","content":{{"type":"text","text":"{text}"}}}}"#
    )));
    let (count, frame) = ui.cx.update(|_, cx| {
        let list = ui.panel.read(cx).list.read(cx);
        (list.count(), list.frame())
    });
    assert!(count >= 10000);
    assert!(frame.constructed < 100, "{}", frame.constructed);
    assert!(frame.painted.iter().any(|(i, _)| *i + 1 == count));
    ui.cx.update(|w, cx| {
        let list = ui.panel.read(cx).list.clone();
        w.focus(&list.focus_handle(cx), cx);
    });
    ui.key("home");
    let first = ui
        .cx
        .update(|_, cx| ui.panel.read(cx).list.read(cx).frame().painted[0].0);
    ui.event(fixture::update_message(
        r#"{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"tail"}}"#,
    ));
    let after = ui
        .cx
        .update(|_, cx| ui.panel.read(cx).list.read(cx).frame().painted[0].0);
    assert_eq!(first, after);
    assert!(after < 10);
    ui.key("end");
    ui.event(fixture::update_message(
        r#"{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"new tail"}}"#,
    ));
    ui.cx.update(|_, cx| {
        let list = ui.panel.read(cx).list.read(cx);
        assert!(
            list.frame()
                .painted
                .iter()
                .any(|(i, _)| *i + 1 == list.count())
        );
    });
    ui.close();
}

#[test]
fn attachment_chip_keeps_snapshot_and_closed_or_authoring_documents_are_rejected() {
    let mut scene = fixture::Scene::new(false);
    let document = scene
        .h
        .document("TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,,,original\n");
    let workspace = scene.h.workspace.clone();
    let project = scene.h.project.clone();
    let second_path = scene.h.tree.0.join("fake-other.csv");
    std::fs::write(&second_path, "2,1,Fake,,,other\n").unwrap();
    let task = scene
        .h
        .cx
        .update(|cx| project.update(cx, |p, cx| p.open(second_path, cx)));
    scene.h.cx.run_until_parked();
    let second_document = task.now_or_never().unwrap().unwrap();
    scene.h.cx.update(|cx| {
        workspace.update(cx, |w, cx| {
            w.show_document(Some(document.clone()), cx).unwrap()
        })
    });
    let mut ui = Ui::new(&mut scene, true);
    ui.open(launch::Agent::Claude);
    ui.act(|p, _, cx| p.attach(cx));
    ui.cx.update(|_, cx| {
        let p = ui.panel.read(cx);
        assert_eq!(p.attachments.len(), 1);
        assert_eq!(
            p.attachments[0].info().stamp,
            document.read(cx).snapshot().stamp
        );
        assert!(presentation::attachment(p.attachments[0].info()).contains("문서 전체"));
    });
    ui.act(|p, _, cx| p.attach(cx));
    assert!(ui.notice().contains("같은 문서를 두 번"));
    ui.cx.update(|_, cx| {
        workspace.update(cx, |w, cx| {
            w.show_document(Some(second_document), cx).unwrap()
        });
    });
    ui.act(|p, _, cx| p.attach(cx));
    assert!(ui.notice().is_empty());
    assert!(!ui.notice().contains("같은 문서를 두 번"));
    ui.cx.update(|_, cx| {
        let p = ui.panel.read(cx);
        assert_eq!(p.attachments.len(), 2);
        assert_eq!(
            p.attachments[0].info().stamp,
            document.read(cx).snapshot().stamp
        );
        workspace.update(cx, |w, cx| {
            w.show_document(Some(document.clone()), cx).unwrap()
        });
    });
    ui.set("with chip");
    ui.key("enter");
    assert!(ui.text().contains("document-1.csv"));
    ui.act(|p, _, cx| p.attach(cx));
    ui.cx
        .update(|_, cx| project.update(cx, |p, cx| p.close(&document, cx)));
    ui.draw();
    ui.set("keep after rejection");
    ui.key("enter");
    assert_eq!(ui.input(), "keep after rejection");
    assert!(ui.notice().contains("문서가 닫힘"));
    ui.act(|p, _, cx| p.remove_attachment(cx));
    ui.act(|p, _, cx| p.attach(cx));
    assert!(ui.notice().contains("문서가 닫힘"));
    ui.close();
    drop(ui);
    let authoring = scene.h.tree.0.join("fake.hbtc");
    std::fs::write(&authoring, "tc 1\n  slot 1\n    Fake\n").unwrap();
    let task = scene
        .h
        .cx
        .update(|cx| project.update(cx, |p, cx| p.open_authoring(authoring, cx)));
    scene.h.cx.run_until_parked();
    task.now_or_never().unwrap().unwrap();
    let generated_path = scene.h.tree.0.join("fake.csv");
    std::fs::write(&generated_path, "1,1,Fake,,,\n").unwrap();
    let task = scene
        .h
        .cx
        .update(|cx| project.update(cx, |p, cx| p.open(generated_path, cx)));
    scene.h.cx.run_until_parked();
    let generated = task.now_or_never().unwrap().unwrap();
    scene
        .h
        .cx
        .update(|cx| workspace.update(cx, |w, cx| w.show_document(Some(generated), cx).unwrap()));
    // Reuse the same closed service for capture; capture is not a launch.
    let (panel, cx) = scene.h.cx.add_window_view(|w, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
        let launch = cx.new(|cx| {
            launch::LaunchService::new(
                scene.h.settings.clone(),
                &SettingsLocations {
                    settings_directory: Ok(scene.h.tree.0.join("settings")),
                    local_app_data: Ok(scene.h.tree.0.clone()),
                },
                cx,
            )
        });
        ConversationPanel::new(
            workspace,
            scene.h.service.clone(),
            launch,
            scene.h.tree.0.join("FAKE-b.exe"),
            appearance,
            w,
            cx,
        )
    });
    cx.update(|_, cx| panel.update(cx, |p, cx| p.attach(cx)));
    cx.run_until_parked();
    assert!(cx.update(|_, cx| panel.read(cx).notice.contains("파일 형식 미정")));
}

#[test]
fn changed_knowledge_marks_the_opening_snapshot_without_replacing_it() {
    let mut scene = fixture::Scene::new(false);
    let supply = scene.h.supply.clone();
    let queries = scene.h.queries.clone();
    let mut ui = Ui::new(&mut scene, true);
    ui.open(launch::Agent::Claude);
    assert!(ui.header().contains("대역 시나리오 제공 안 됨"));
    assert!(!ui.header().contains("지금 불러온 지식과 다름"));
    ui.cx
        .update(|_, cx| supply.update(cx, |s, cx| s.reload(cx)))
        .unwrap();
    ui.draw();
    for _ in 0..3 {
        queries.succeed(true);
        ui.draw();
    }
    assert!(
        ui.header()
            .contains("열 때의 지식(지금 불러온 지식과 다름)")
    );
    assert!(ui.header().contains("대역 시나리오 제공 안 됨"));
    assert!(ui.header().contains("연동 미검증"));
    assert!(ui.cx.update(|_, cx| {
        ui.service
            .read(cx)
            .opening_knowledge()
            .unwrap()
            .surrogate
            .is_none()
    }));
    ui.close();
}

#[test]
fn keyboard_only_picker_confirmation_input_buttons_and_tab_cycle() {
    let mut scene = fixture::Scene::new(false);
    let mut ui = Ui::new(&mut scene, true);
    ui.cx.update(|w, cx| {
        let focus = ui.panel.read(cx).buttons[0].clone();
        w.focus(&focus, cx);
    });
    ui.draw();
    ui.key("enter");
    assert!(
        ui.cx
            .update(|w, cx| ui.panel.read(cx).buttons[3].is_focused(w))
    );
    ui.key("tab");
    assert!(
        ui.cx
            .update(|w, cx| ui.panel.read(cx).buttons[4].is_focused(w))
    );
    ui.key("space");
    assert!(matches!(ui.snapshot().stage, Stage::Closed));
    assert!(
        ui.cx
            .update(|w, cx| ui.panel.read(cx).buttons[0].is_focused(w))
    );
    ui.key("space");
    ui.key("enter");
    assert!(matches!(ui.snapshot().stage, Stage::Open));
    assert!(
        ui.cx
            .update(|w, cx| ui.panel.read(cx).input.focus_handle(cx).is_focused(w))
    );
    ui.set("fake keyboard");
    ui.key("enter");
    // Tab from the input wraps through the region's first visible command.
    ui.key("tab");
    assert!(
        ui.cx
            .update(|w, cx| ui.panel.read(cx).buttons[5].is_focused(w))
    );
    ui.key("tab");
    ui.key("tab");
    ui.key("tab");
    assert!(
        ui.cx
            .update(|w, cx| ui.panel.read(cx).buttons[8].is_focused(w))
    );
    ui.key("space");
    assert!(ui.snapshot().active.unwrap().cancellation.requested());
    ui.key("tab");
    ui.key("enter");
    assert!(matches!(ui.snapshot().stage, Stage::Ended));
}

#[test]
fn usage_absent_numeric_cost_and_malformed_are_not_interchangeable() {
    let scene = fixture::Scene::new(false);
    scene.open();
    scene.start("fake");
    assert_eq!(
        presentation::prepare(&scene.h.snapshot()).usage,
        "사용량: 제공 안 됨"
    );
    scene.update(r#"{"sessionUpdate":"usage_update","used":12,"size":100,"cost":{"amount":1.2300,"currency":"FAKE"}}"#);
    assert_eq!(
        presentation::prepare(&scene.h.snapshot()).usage,
        "사용량: 12 / 100 · 비용 1.2300 FAKE"
    );
    scene.update(r#"{"sessionUpdate":"usage_update","used":"bad","size":100}"#);
    assert!(
        presentation::prepare(&scene.h.snapshot())
            .usage
            .contains("형태 오류")
    );
    scene.h.close();
    scene.h.cx.run_until_parked();
}

#[test]
fn permission_button_and_reject_without_option_keep_actual_decision_results() {
    let mut scene = fixture::Scene::new(false);
    let mut ui = Ui::new(&mut scene, true);
    ui.open(launch::Agent::Claude);
    ui.set("fake");
    ui.key("enter");
    ui.event(r#"{"jsonrpc":"2.0","id":101,"method":"session/request_permission","params":{"sessionId":"fake-session","toolCall":{"toolCallId":"t","title":"FAKE","kind":"read"},"options":[{"optionId":"yes","name":"FAKE allow","kind":"allow_once"}]}}"#.into());
    ui.focus_option("yes");
    ui.key("enter");
    assert_eq!(ui.snapshot().active.unwrap().decisions.len(), 1);
    assert!(ui.text().contains("선택지 yes · 응답 쓰기 완료"));
    ui.event(r#"{"jsonrpc":"2.0","id":102,"method":"session/request_permission","params":{"sessionId":"fake-session","toolCall":{"toolCallId":"other","title":"FAKE","kind":"read"},"options":[{"optionId":"yes","name":"FAKE allow","kind":"allow_once"}]}}"#.into());
    ui.set("");
    ui.key("shift-alt-x");
    let active = ui.snapshot().active.unwrap();
    assert!(active.cancellation.requested());
    assert!(matches!(
        active.decisions[1].result,
        Ok(acp::DecisionResult::NoRejectOption(_))
    ));
    assert!(ui.text().contains("reject_once 제공 안 됨"));
    ui.act(|p, w, cx| {
        p.cancel(w, cx);
        p.send_now(w, cx);
    });
    assert!(ui.notice().is_empty());
    assert!(
        ui.cx
            .update(|_, cx| ui.service.read(cx).last_rejection().is_none())
    );
    ui.close();
}

#[test]
fn truncated_history_keeps_current_permissions_and_reports_missing_front() {
    let scene = fixture::Scene::new(false);
    scene.open();
    scene.start("fake");
    scene.permission(120, "old-card");
    for _ in 0..(DISPLAY_ITEM_LIMIT + 1) {
        scene.update(r#"{"sessionUpdate":"notice","severity":"info","title":"FAKE bounded"}"#);
    }
    let prepared = presentation::prepare(&scene.h.snapshot());
    assert!(prepared.rows.iter().any(|r| r.text.contains("앞부분 잘림")));
    assert!(
        prepared
            .rows
            .iter()
            .any(|r| r.text.contains("앞선 카드 기록 잘림"))
    );
    assert!(
        prepared
            .rows
            .iter()
            .any(|r| r.choice.as_ref().is_some_and(|c| c.selectable)
                && r.text.contains("FAKE allow"))
    );
    scene.h.close();
    scene.h.cx.run_until_parked();
}

#[test]
fn unknown_tool_and_status_remain_visible_with_the_original_values() {
    let scene = fixture::Scene::new(false);
    scene.open();
    scene.start("fake");
    scene.update(r#"{"sessionUpdate":"tool_call","toolCallId":"t","title":"FAKE","kind":"future-kind","status":"future-status"}"#);
    let prepared = presentation::prepare(&scene.h.snapshot());
    for raw in ["future-kind", "future-status"] {
        assert!(
            prepared
                .rows
                .iter()
                .any(|r| r.text.contains(raw) && r.text.contains("이 버전이 모르는 값"))
        );
    }
    scene.h.close();
    scene.h.cx.run_until_parked();
}

#[test]
fn display_covers_streams_tools_plans_notices_raw_usage_and_results() {
    let scene = fixture::Scene::new(false);
    scene.open();
    scene.start("FAKE user");
    scene.all_updates();
    scene.permission(70, "t");
    scene.finish("refusal");
    let view = presentation::prepare(&scene.h.snapshot());
    let text = view
        .rows
        .iter()
        .map(|r| r.text.as_ref())
        .collect::<Vec<_>>()
        .join("\n");
    for expected in [
        "FAKE user",
        "echo",
        "one",
        "thought",
        "edit · 편집",
        "in_progress · 진행 중",
        "FAKE edit",
        "step",
        "FAKE notice",
        "future_update",
        "형태 오류",
        "refusal",
        "다음 프롬프트에 포함되지 않음",
        "FAKE always",
    ] {
        assert!(text.contains(expected), "missing {expected}");
    }
    assert!(view.usage.contains("형태 오류"));
    scene.h.close();
    scene.h.cx.run_until_parked();
}

#[test]
fn all_stop_reasons_and_unknown_keep_raw_values() {
    for (raw, expected) in [
        ("end_turn", "추가 도구"),
        ("max_tokens", "토큰 상한"),
        ("max_turn_requests", "모델 요청"),
        ("refusal", "거절"),
        ("cancelled", "보고한 턴 취소"),
        ("FAKE-future", "이 버전이 모르는 값"),
    ] {
        let scene = fixture::Scene::new(false);
        scene.open();
        scene.start("fake");
        scene.finish(raw);
        let view = presentation::prepare(&scene.h.snapshot());
        assert!(
            view.rows
                .iter()
                .any(|r| r.text.contains(raw) && r.text.contains(expected))
        );
        scene.h.close();
        scene.h.cx.run_until_parked();
    }
}

#[test]
fn fragments_preserve_page_text_without_joining_or_dropping_lines() {
    let original = format!("{}\n{}", "한😀".repeat(5000), "fake\n".repeat(10000));
    let mut rows = Vec::new();
    presentation::fragments(&original, &mut rows);
    assert_eq!(
        rows.iter().map(|r| r.text.as_ref()).collect::<String>(),
        original
    );
    assert!(rows.iter().all(|r| r.text.chars().count() <= 80));
}
