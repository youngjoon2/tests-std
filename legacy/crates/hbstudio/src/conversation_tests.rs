//! Production assembly exercised only through GPUI TestPlatform and memory backends.
use super::*;
use futures::{FutureExt, StreamExt, channel::mpsc, future::BoxFuture};
use hbs_project::{
    conversation::*,
    service::{DocumentEvent, OpenDocument, OperationResult},
    settings::SettingValue,
};
use std::{path::PathBuf, sync::Mutex};

#[derive(Default)]
struct Record {
    launches: Vec<LaunchRequest>,
    closes: usize,
}

enum Reply {
    Stage(Stage),
    End(Option<Arc<agent::CloseReport>>),
}

struct Manual {
    record: Arc<Mutex<Record>>,
    replies: Mutex<Option<mpsc::UnboundedReceiver<Reply>>>,
}

impl ConversationBackend for Manual {
    fn run(
        &self,
        input: BackendOpen,
        mut commands: mpsc::UnboundedReceiver<BackendCommand>,
        updates: Updates,
        _: gpui::BackgroundExecutor,
    ) -> BoxFuture<'static, ()> {
        let mut replies = self.replies.lock().unwrap().take().unwrap();
        let record = self.record.clone();
        async move {
            record.lock().unwrap().launches.push(input.launch);
            updates.change(|snapshot| snapshot.stage = Stage::Open);
            loop {
                futures::select_biased! {
                    command = commands.next().fuse() => match command {
                        Some(BackendCommand::Close) => record.lock().unwrap().closes += 1,
                        Some(_) => panic!("unexpected manual conversation command"),
                        None => break,
                    },
                    reply = replies.next().fuse() => match reply {
                        Some(Reply::Stage(stage)) => updates.change(|s| s.stage = stage),
                        Some(Reply::End(Some(report))) => { updates.closed(report); break; },
                        Some(Reply::End(None)) => { updates.change(|s| s.stage = Stage::Ended); break; },
                        None => break,
                    }
                }
            }
        }.boxed()
    }
}

struct Ui {
    cx: VisualTestContext,
    service: Entity<ConversationService>,
    paint: Arc<paint::TextPaint>,
    // The application and service handles must drop before the Sandbox in Test.
    test: Test,
}

impl Ui {
    fn new(backend: Arc<dyn ConversationBackend>) -> Self {
        Self::with_connection(backend, None)
    }
    fn with_connection(
        backend: Arc<dyn ConversationBackend>,
        connection: Option<hbs_project::connection::BackendFactory>,
    ) -> Self {
        let paint = Arc::new(paint::TextPaint::default());
        let mut app = TestAppContext::build_with_text_system(
            gpui::TestDispatcher::new(0),
            None,
            paint.clone(),
        );
        let tree = fixture::Sandbox::default();
        let test = app
            .foreground_executor()
            .clone()
            .block_test(Test::with_backends(
                &mut app,
                tree,
                None,
                false,
                Some(backend),
                connection,
            ));
        let service = app.update(|cx| {
            let knowledge = cx.global::<Studio>()._knowledge.clone();
            let locations = SettingsLocations {
                settings_directory: Ok(test.tree.0.join("settings")),
                local_app_data: Ok(test.tree.0.join("FAKE-local")),
            };
            create_conversation(&test.workspace, &knowledge, &locations, cx).unwrap()
        });
        let cx = VisualTestContext::from_window(test.main.into(), &app);
        let mut ui = Self {
            test,
            cx,
            service,
            paint,
        };
        ui.cx.simulate_resize(size(px(3000.), px(2200.)));
        ui.cx.update(|window, _| window.activate_window());
        ui.test
            .main
            .update(&mut ui.cx, |shell, window, cx| {
                shell.set_open(Region::Auxiliary, true, window, cx);
                shell
                    .set_preferred(
                        Region::Auxiliary,
                        hbs_shell::PreferredSize::HeightRem(80.),
                        window,
                        cx,
                    )
                    .unwrap();
                shell
                    .set_preferred(
                        Region::Right,
                        hbs_shell::PreferredSize::WidthRem(65.),
                        window,
                        cx,
                    )
                    .unwrap();
            })
            .unwrap();
        ui.draw();
        ui
    }
    fn manual() -> (Self, Arc<Mutex<Record>>, mpsc::UnboundedSender<Reply>) {
        Self::manual_with_connection(None)
    }
    fn manual_with_connection(
        connection: Option<hbs_project::connection::BackendFactory>,
    ) -> (Self, Arc<Mutex<Record>>, mpsc::UnboundedSender<Reply>) {
        let (send, receive) = mpsc::unbounded();
        let record = Arc::new(Mutex::new(Record::default()));
        let backend = Arc::new(Manual {
            record: record.clone(),
            replies: Mutex::new(Some(receive)),
        });
        (Self::with_connection(backend, connection), record, send)
    }
    fn draw(&mut self) {
        self.cx.run_until_parked();
        if !self.closed() {
            self.cx.update(|window, cx| window.draw(cx).clear(cx));
            self.cx.run_until_parked();
        }
    }
    fn closed(&self) -> bool {
        !self.cx.windows().contains(&self.test.main.into())
    }
    fn stage(&self) -> Stage {
        self.service
            .read_with(&self.cx, |s, _| s.snapshot().stage.clone())
    }
    fn click(&mut self, selector: &'static str) {
        let bounds = self.cx.debug_bounds(selector).expect(selector);
        self.cx.simulate_click(bounds.center(), Modifiers::none());
        self.draw();
    }
    fn text(&self, text: &str) {
        let lines = self.paint.painted();
        assert!(
            lines.iter().any(|line| line.contains(text)),
            "missing {text:?}: {lines:?}"
        );
    }
    fn setting(&mut self, key: SettingKey, path: PathBuf) {
        let operation = self.cx.read(|cx| {
            cx.global::<Studio>()
                .settings
                .read(cx)
                .submit(SettingsCommand::Set(
                    key,
                    Some(SettingValue::Path(path.to_str().unwrap().into())),
                ))
        });
        self.cx.foreground_executor().block_test(operation).unwrap();
        self.draw();
    }
    fn load(&mut self) {
        self.setting(SettingKey::Hilbench, self.test.tree.0.join("FAKE-a.exe"));
        self.cx.update(|_, cx| {
            let project = cx.new(|cx| Project::new(self.test.tree.0.clone(), cx));
            self.test
                .workspace
                .update(cx, |w, cx| w.set_project(Some(project), cx));
        });
        self.draw();
        for _ in 0..3 {
            self.test.queries.succeed(true);
            self.draw();
        }
        assert_eq!(self.test.queries.calls().len(), 3);
    }
    fn open(&mut self) {
        self.load();
        self.setting(SettingKey::Claude, self.test.tree.0.join("FAKE-a.exe"));
        self.click("agent-0-label");
        self.text("MCP 서버");
        self.text("연동 미검증");
        self.click("conversation-button-3-label");
        assert!(matches!(self.stage(), Stage::Open));
    }
    fn close(&mut self) {
        if self.cx.simulate_close() {
            self.cx.update(|w, _| w.remove_window());
        }
        self.draw();
    }
    fn menu_close(&mut self) {
        self.cx.simulate_keystrokes("ctrl-alt-m");
        self.draw();
        self.cx.simulate_keystrokes("end enter");
        self.draw();
    }
    fn answer(&mut self, label: &str) {
        self.cx.simulate_prompt_answer(label);
        self.draw();
    }
    fn detail(&self) -> String {
        self.cx.pending_prompt().unwrap().1
    }
    fn end(&mut self, sender: &mpsc::UnboundedSender<Reply>, report: Option<agent::CloseReport>) {
        sender
            .unbounded_send(Reply::End(report.map(Arc::new)))
            .unwrap();
        self.draw();
    }
    fn dirty(&mut self) -> Entity<OpenDocument> {
        let path = self.test.tree.0.join("FAKE-unsaved.csv");
        self.dirty_at(path)
    }
    fn dirty_at(&mut self, path: PathBuf) -> Entity<OpenDocument> {
        fs::write(&path, b"").unwrap();
        let open = self
            .test
            .workspace
            .update(&mut self.cx, |w, cx| w.open_path(path, cx));
        self.cx.foreground_executor().block_test(open).unwrap();
        self.draw();
        self.click("source-button-4");
        self.click("source-button-12");
        self.cx.simulate_input("# FAKE edited");
        self.cx.simulate_keystrokes("enter");
        self.draw();
        let document = self
            .test
            .workspace
            .read_with(&self.cx, |w, _| w.visible().unwrap().clone());
        assert!(document.read_with(&self.cx, |d, _| d.snapshot().dirty));
        document
    }
}

impl Drop for Ui {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }
        // Release project storage before Sandbox drops. Closed TestPlatform
        // windows no longer refresh the views retained by the Studio global.
        self.test.workspace.update(&mut self.cx, |workspace, cx| {
            workspace.set_project(None, cx)
        });
        self.cx.run_until_parked();
        self.cx.quit();
        self.cx.cx.update(|cx| cx.clear_globals());
        self.cx.run_until_parked();
    }
}

fn complete() -> agent::CloseReport {
    agent::CloseReport {
        workspace_path: PathBuf::from("C:/FAKE/workspace"),
        snapshot_path: PathBuf::from("C:/FAKE/snapshot.json"),
        process: agent::Step::Finished(Ok(rpc::Exit { code: Some(0) })),
        preparation: agent::Step::NotNeeded,
        workspace: agent::Step::Finished(Ok(())),
        snapshot: agent::Step::Finished(Ok(())),
    }
}

#[test]
fn startup_registers_auxiliary_without_opening_querying_or_creating_agent_folders() {
    let (mut ui, record, _) = Ui::manual();
    assert!(record.lock().unwrap().launches.is_empty());
    assert!(ui.test.queries.calls().is_empty());
    assert!(!ui.test.tree.0.join("FAKE-local").exists());
    ui.text("AI 대화");
    ui.text("Claude");
    ui.text("Codex");
    ui.text("Copilot");
    ui.text("사용 불가");
    ui.click("agent-0-label");
    assert!(ui.cx.debug_bounds("conversation-button-3-label").is_none());
    ui.test
        .main
        .read_with(&ui.cx, |shell, cx| {
            assert_eq!(
                shell
                    .frame()
                    .active_panels
                    .map(|p| p.map(|s| s.to_string())),
                [
                    Some("explorer".into()),
                    Some("source".into()),
                    Some("command".into()),
                    Some("problems".into()),
                    Some("conversation".into())
                ]
            );
            assert!(cx.global::<Studio>().views.conversation.is_some());
        })
        .unwrap();
    ui.close();
    assert!(ui.closed());
    assert_eq!(record.lock().unwrap().closes, 0);
}

#[test]
fn registered_picker_opens_workspace_service_with_sibling_knowledge_executable() {
    let (mut ui, record, sender) = Ui::manual();
    ui.open();
    let record = record.lock().unwrap();
    assert_eq!(record.launches.len(), 1);
    assert_eq!(
        record.launches[0].knowledge_executable,
        std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .join("hbs_knowledge_mcp.exe")
    );
    drop(record);
    assert_eq!(ui.test.queries.calls().len(), 3);
    ui.test
        .main
        .update(&mut ui.cx, |shell, window, cx| {
            shell.set_open(Region::Auxiliary, false, window, cx)
        })
        .unwrap();
    ui.draw();
    assert!(matches!(ui.stage(), Stage::Open));
    ui.close();
    assert!(!ui.closed());
    ui.end(&sender, Some(complete()));
    assert!(ui.closed());
}

#[test]
fn native_and_menu_close_send_once_and_wait_for_ended_without_extra_confirmation() {
    for menu in [false, true] {
        let (mut ui, record, sender) = Ui::manual();
        ui.open();
        if menu {
            ui.menu_close();
        } else {
            ui.close();
        }
        assert_eq!(record.lock().unwrap().closes, 1);
        assert!(matches!(ui.stage(), Stage::Closing));
        assert!(!ui.closed());
        assert!(!ui.cx.has_pending_prompt());
        ui.end(&sender, Some(complete()));
        assert!(ui.closed());
        assert!(!ui.cx.has_pending_prompt());
        assert_eq!(ui.test.quit.get(), 1);
    }
}

#[test]
fn panel_close_is_not_resent_by_window_close() {
    let (mut ui, record, sender) = Ui::manual();
    ui.open();
    ui.click("conversation-button-12-label");
    assert_eq!(record.lock().unwrap().closes, 1);
    assert!(matches!(ui.stage(), Stage::Closing));
    ui.close();
    assert!(!ui.closed());
    assert!(!ui.cx.has_pending_prompt());
    assert_eq!(record.lock().unwrap().closes, 1);
    ui.end(&sender, Some(complete()));
    assert!(ui.closed());
}

#[test]
fn incomplete_cleanup_and_missing_report_require_acknowledgement() {
    let mut failed = complete();
    failed.preparation = agent::Step::Finished(Err(WorkspaceError {
        path: PathBuf::from("C:/FAKE/marker"),
        kind: WorkspaceErrorKind::CleanupIncomplete,
    }));
    let mut unreaped = complete();
    unreaped.process = agent::Step::ProcessNotReaped;
    let mut retained = complete();
    retained.workspace = agent::Step::NotNeeded;
    retained.snapshot = agent::Step::NotNeeded;
    for report in [Some(failed), Some(unreaped), Some(retained), None] {
        let (mut ui, _, sender) = Ui::manual();
        ui.open();
        ui.close();
        let expected = report
            .as_ref()
            .map(close_summary)
            .unwrap_or_else(|| "닫기 결과 제공 안 됨(정리 완료 아님)".into());
        ui.end(&sender, report);
        assert!(!ui.closed());
        assert_eq!(ui.detail(), expected);
        ui.close();
        assert_eq!(ui.detail(), expected);
        ui.answer("확인");
        assert!(ui.closed());
    }
}

#[test]
fn documents_cancel_discard_and_save_precede_conversation_close() {
    for answer in ["취소", "저장하지 않고 닫기", "저장하고 닫기"] {
        let (mut ui, record, sender) = Ui::manual();
        ui.open();
        let document = ui.dirty();
        let saved = Rc::new(Cell::new(false));
        let seen = saved.clone();
        let service = ui.service.clone();
        ui.cx.update(|_, cx| {
            cx.subscribe(&document, move |_, event: &DocumentEvent, cx| {
                if matches!(event.0.result, OperationResult::Saving) {
                    assert!(matches!(service.read(cx).snapshot().stage, Stage::Open));
                }
                if matches!(event.0.result, OperationResult::Saved(Ok(_))) {
                    seen.set(true);
                }
            })
            .detach()
        });
        ui.close();
        assert_eq!(record.lock().unwrap().closes, 0);
        assert!(ui.detail().contains("FAKE-unsaved.csv"));
        ui.answer(answer);
        assert_eq!(record.lock().unwrap().closes, usize::from(answer != "취소"));
        assert!(!ui.closed());
        assert_eq!(saved.get(), answer == "저장하고 닫기");
        assert_eq!(
            fs::read(ui.test.tree.0.join("FAKE-unsaved.csv")).unwrap(),
            if answer == "저장하고 닫기" {
                b"# FAKE edited\n".as_slice()
            } else {
                b""
            }
        );
        if answer == "취소" {
            assert!(matches!(ui.stage(), Stage::Open));
            ui.close();
            ui.answer("저장하지 않고 닫기");
        }
        ui.end(&sender, Some(complete()));
        assert!(ui.closed());
    }
}

#[test]
fn repeated_close_can_keep_waiting_or_leave_without_claiming_cleanup() {
    for leave in [false, true] {
        let (mut ui, record, sender) = Ui::manual();
        ui.open();
        ui.close();
        ui.menu_close();
        let detail = ui.detail();
        assert!(detail.contains("정리 결과를 아직 모릅니다"));
        assert!(!detail.contains("완료"));
        ui.close();
        assert_eq!(ui.detail(), detail);
        ui.answer(if leave {
            "기다리지 않고 닫기"
        } else {
            "기다리기"
        });
        assert_eq!(ui.closed(), leave);
        assert_eq!(record.lock().unwrap().closes, 1);
        assert!(!ui.cx.has_pending_prompt());
        assert!(matches!(ui.stage(), Stage::Closing));
        ui.end(&sender, Some(complete()));
        assert!(ui.closed());
    }
}

#[test]
fn ended_during_repeat_prompt_never_stacks_dialogs_and_respects_leave() {
    for leave in [false, true] {
        let (mut ui, _, sender) = Ui::manual();
        ui.open();
        ui.close();
        ui.close();
        let waiting = ui.detail();
        ui.end(&sender, None);
        assert_eq!(ui.detail(), waiting);
        assert!(!ui.closed());
        ui.answer(if leave {
            "기다리지 않고 닫기"
        } else {
            "기다리기"
        });
        assert_eq!(ui.closed(), leave);
        if !leave {
            assert_eq!(ui.detail(), "닫기 결과 제공 안 됨(정리 완료 아님)");
            ui.answer("확인");
        }
        assert!(ui.closed());
    }
}

#[test]
fn opening_and_unusable_are_closed_once() {
    for stage in [Stage::Opening, Stage::Unusable] {
        let (mut ui, record, sender) = Ui::manual();
        ui.open();
        sender.unbounded_send(Reply::Stage(stage)).unwrap();
        ui.draw();
        ui.close();
        assert_eq!(record.lock().unwrap().closes, 1);
        assert!(!ui.closed());
        ui.end(&sender, Some(complete()));
        assert!(ui.closed());
    }
}

#[test]
fn executable_resolution_preserves_cause_and_never_checks_sibling_existence() {
    let expected = PathBuf::from("C:/FAKE-NO-INSTALL/hbs_knowledge_mcp.exe");
    assert_eq!(
        knowledge_executable(Ok(PathBuf::from("C:/FAKE-NO-INSTALL/hbstudio.exe"))).unwrap(),
        expected
    );
    let error =
        knowledge_executable(Err(std::io::Error::other("FAKE current exe failure"))).unwrap_err();
    assert!(error.contains("현재 실행 파일 위치를 얻지 못했습니다"));
    assert!(error.contains("FAKE current exe failure"));
    assert!(
        knowledge_executable(Ok(PathBuf::from("C:/")))
            .unwrap_err()
            .contains("부모 폴더")
    );
}

#[test]
fn permission_shortcut_uses_registered_conversation_context_once() {
    let (backend, control) = script::ScriptBackend::new(script::OpeningScript {
        initialization: r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":1,"agentCapabilities":{},"agentInfo":{"name":"FAKE"}}}"#.into(),
        session: r#"{"jsonrpc":"2.0","id":2,"result":{"sessionId":"fake-session"}}"#.into(),
    });
    let mut ui = Ui::new(backend);
    ui.open();
    ui.service
        .update(&mut ui.cx, |s, cx| {
            s.send(
                Draft {
                    message: "FAKE prompt".into(),
                    attachments: vec![],
                },
                cx,
            )
        })
        .unwrap();
    ui.draw();
    control.push(script::ScriptStep::Event(r#"{"jsonrpc":"2.0","id":9,"method":"session/request_permission","params":{"sessionId":"fake-session","toolCall":{"toolCallId":"FAKE-tool","title":"FAKE permission","kind":"edit"},"options":[{"optionId":"yes","name":"FAKE allow","kind":"allow_once"},{"optionId":"no","name":"FAKE reject","kind":"reject_once"}]}}"#.into())).unwrap();
    ui.draw();
    assert_eq!(
        ui.service.read_with(&ui.cx, |s, _| s
            .snapshot()
            .active
            .as_ref()
            .unwrap()
            .pending_permissions
            .len()),
        1
    );
    ui.cx.update(|window, cx| {
        let panel = cx.global::<Studio>().views.conversation.as_ref().unwrap();
        window.focus(&panel.read(cx).focus_handle(cx), cx);
    });
    ui.draw();
    ui.cx.simulate_keystrokes("shift-alt-a shift-alt-a");
    ui.draw();
    ui.service.read_with(&ui.cx, |s, _| {
        let active = s.snapshot().active.as_ref().unwrap();
        assert!(active.pending_permissions.is_empty());
        assert_eq!(active.decisions.len(), 1);
        assert!(matches!(&active.decisions[0].result,
            Ok(acp::DecisionResult::Replied(acp::PermissionReply {
                outcome: acp::PermissionOutcome::Selected(id), written: Ok(()), ..
            })) if id == "yes"));
    });
    ui.close();
    ui.answer("확인"); // ScriptBackend explicitly supplies NotNeeded, never deletion proof.
    assert!(ui.closed());
}

#[test]
fn picker_observes_the_launch_service_retained_by_studio() {
    let (mut ui, record, _) = Ui::manual();
    let local = ui.test.tree.0.join("FAKE-local/hbstudio");
    fs::create_dir_all(&local).unwrap();
    let entry = ui.test.tree.0.join("FAKE-entry.js");
    fs::write(&entry, b"FAKE ONLY").unwrap();
    ui.setting(SettingKey::CodexNode, ui.test.tree.0.join("FAKE-a.exe"));
    ui.setting(SettingKey::CodexCli, ui.test.tree.0.join("FAKE-a.exe"));
    ui.setting(SettingKey::CodexEntry, entry);
    let launch = ui.cx.read(|cx| cx.global::<Studio>()._launch.clone());
    assert!(launch.read_with(&ui.cx, |l, _| matches!(
        l.statuses()[1].availability,
        launch::Availability::Ready(_)
    )));
    // Only this entity is refreshed: a second launch service in the panel would
    // retain its Ready picker and incorrectly allow opening a confirmation.
    let home = local.join("codex-home");
    fs::write(&home, b"FAKE not a directory").unwrap();
    launch.update(&mut ui.cx, |launch, cx| launch.refresh(cx));
    ui.draw();
    assert!(launch.read_with(&ui.cx, |l, _| matches!(
        l.statuses()[1].availability,
        launch::Availability::Unavailable(_)
    )));
    ui.text("사용 불가(전용 폴더)");
    ui.click("agent-1-label");
    assert!(ui.cx.debug_bounds("conversation-button-3-label").is_none());
    fs::remove_file(home).unwrap();
    launch.update(&mut ui.cx, |launch, cx| launch.refresh(cx));
    ui.draw();
    ui.click("agent-1-label");
    assert!(ui.cx.debug_bounds("conversation-button-3-label").is_some());
    ui.click("conversation-button-4-label");
    assert!(record.lock().unwrap().launches.is_empty());
    ui.close();
    assert!(ui.closed());
}

#[test]
fn conversation_keymap_is_installed_once_before_ime_protection() {
    let (mut ui, _, _) = Ui::manual();
    ui.cx.read(|cx| {
        let bindings = cx.key_bindings();
        let bindings = bindings.borrow();
        for key in ["shift-alt-a", "shift-alt-x"] {
            let key = [gpui::Keystroke::parse(key).unwrap()];
            let context = [gpui::KeyContext::parse("HbsConversation").unwrap()];
            assert_eq!(bindings.bindings_for_input(&key, &context).0.len(), 1);
            let composing = [
                gpui::KeyContext::parse("HbsConversation").unwrap(),
                gpui::KeyContext::parse("HbsTextInput composing").unwrap(),
            ];
            assert!(bindings.bindings_for_input(&key, &composing).0.is_empty());
            assert!(
                bindings
                    .bindings_for_input(&key, &[gpui::KeyContext::parse("Shell").unwrap()])
                    .0
                    .is_empty()
            );
        }
    });
    ui.close();
}

#[test]
fn document_save_failure_keeps_conversation_open_until_later_discard() {
    let (mut ui, record, sender) = Ui::manual();
    ui.open();
    ui.dirty();
    fs::write(
        ui.test.tree.0.join("FAKE-unsaved.csv"),
        b"# FAKE external\n",
    )
    .unwrap();
    ui.close();
    ui.answer("저장하고 닫기");
    assert!(ui.detail().contains("바깥 변경"));
    assert!(matches!(ui.stage(), Stage::Open));
    assert_eq!(record.lock().unwrap().closes, 0);
    ui.answer("확인");
    assert!(!ui.closed());
    ui.close();
    ui.answer("저장하지 않고 닫기");
    assert_eq!(record.lock().unwrap().closes, 1);
    ui.end(&sender, Some(complete()));
    assert!(ui.closed());
}

#[test]
fn nonlive_conversation_stages_preserve_synchronous_close() {
    for stage in [
        Stage::Closed,
        Stage::Unavailable(Rejection::Closed),
        Stage::Ended,
        Stage::OpenFailed(Arc::new(OpenFailure::Location(LocationError {
            path: None,
            reason: "FAKE open failure".into(),
        }))),
    ] {
        let (mut ui, record, sender) = Ui::manual();
        ui.open();
        sender.unbounded_send(Reply::Stage(stage)).unwrap();
        ui.draw();
        assert!(ui.cx.simulate_close());
        ui.cx.update(|window, _| window.remove_window());
        ui.draw();
        assert!(ui.closed());
        assert_eq!(record.lock().unwrap().closes, 0);
        assert!(!ui.cx.has_pending_prompt());
    }
}

#[gpui::test]
async fn conversation_creation_rejection_is_startup_failure_with_original_cause(
    cx: &mut TestAppContext,
) {
    let tree = fixture::Sandbox::default();
    let locations = SettingsLocations {
        settings_directory: Ok(tree.0.join("settings")),
        local_app_data: Ok(tree.0.join("FAKE-local")),
    };
    let workspace = cx.new(|_| Workspace::default());
    let queries = fixture::Queries::default();
    let backend = queries.clone();
    let start = cx.update(|cx| {
        initialize(
            cx,
            async move { locations },
            workspace,
            move |settings, workspace, cx| {
                KnowledgeSupply::with_backend(settings, workspace, Arc::new(backend), cx)
            },
            ConnectionService::new,
            |_, _, _, _| Err(Rejection::SupplyMismatch),
            |_| {},
        )
    });
    let error = start.await.unwrap_err();
    assert_eq!(
        error,
        format!("대화 서비스 시작 실패: {}", Rejection::SupplyMismatch)
    );
    assert!(cx.windows().is_empty());
    assert!(queries.calls().is_empty());
    assert!(!tree.0.join("FAKE-local").exists());
}

struct PromptProbe(gpui::FocusHandle);
impl gpui::EventEmitter<gpui::PromptResponse> for PromptProbe {}
impl Focusable for PromptProbe {
    fn focus_handle(&self, _: &App) -> gpui::FocusHandle {
        self.0.clone()
    }
}
impl Render for PromptProbe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

#[test]
fn repeated_close_prompt_has_safe_buttons_and_dropped_response_keeps_waiting() {
    let (mut ui, record, sender) = Ui::manual();
    ui.open();
    ui.close();
    let recorded = Rc::new(std::cell::RefCell::new(Vec::new()));
    let buttons = recorded.clone();
    ui.cx.update(|_, cx| {
        cx.set_prompt_builder(move |_, _, _, answers, handle, window, cx| {
            buttons.borrow_mut().push(answers.to_vec());
            let view = cx.new(|cx| PromptProbe(cx.focus_handle()));
            handle.with_view(view, window, cx)
        })
    });
    ui.close();
    ui.close();
    {
        let buttons = recorded.borrow();
        assert_eq!(buttons.len(), 1);
        assert_eq!(
            buttons[0]
                .iter()
                .map(|b| b.label().to_string())
                .collect::<Vec<_>>(),
            ["기다리기", "기다리지 않고 닫기"]
        );
        assert!(matches!(buttons[0][0], gpui::PromptButton::Cancel(_)));
        assert!(!matches!(
            buttons[0][1],
            gpui::PromptButton::Cancel(_) | gpui::PromptButton::Ok(_)
        ));
    }
    // Replace only the GPUI test prompt to drop its sender without answering.
    let replacement = ui.cx.update(|window, cx| {
        window.prompt(
            gpui::PromptLevel::Info,
            "FAKE replacement",
            None,
            &[gpui::PromptButton::cancel("FAKE cancel")],
            cx,
        )
    });
    ui.draw();
    assert!(!ui.closed());
    assert!(matches!(ui.stage(), Stage::Closing));
    assert_eq!(record.lock().unwrap().closes, 1);
    drop(replacement);
    ui.cx.update(|_, cx| cx.reset_prompt_builder());
    ui.end(&sender, Some(complete()));
    assert!(ui.closed());
}

#[test]
fn settings_window_stays_until_conversation_teardown_allows_main_close() {
    let (mut ui, _, sender) = Ui::manual();
    ui.open();
    ui.cx.simulate_keystrokes("ctrl-,");
    ui.draw();
    let settings = ui
        .cx
        .read(|cx| cx.global::<Studio>().settings_window.unwrap());
    assert_eq!(ui.cx.windows().len(), 2);
    ui.close();
    assert!(settings.read_with(&ui.cx, |_, _| ()).is_ok());
    ui.end(&sender, None);
    assert!(settings.read_with(&ui.cx, |_, _| ()).is_ok());
    ui.answer("확인");
    assert!(ui.cx.windows().is_empty());
    assert_eq!(ui.test.quit.get(), 1);
}

#[path = "run_tests.rs"]
mod runs;

#[test]
fn each_unconfirmed_cleanup_path_requires_its_own_report() {
    for workspace in [false, true] {
        let (mut ui, _, sender) = Ui::manual();
        ui.open();
        ui.close();
        let mut report = complete();
        if workspace {
            report.workspace = agent::Step::NotNeeded;
        } else {
            report.snapshot = agent::Step::NotNeeded;
        }
        let expected = close_summary(&report);
        ui.end(&sender, Some(report));
        assert!(!ui.closed());
        assert_eq!(ui.detail(), expected);
        assert!(ui.detail().contains(if workspace {
            "작업공간 경로(제거 확인 안 됨)"
        } else {
            "스냅샷 경로(제거 확인 안 됨)"
        }));
        ui.answer("확인");
        assert!(ui.closed());
    }
}

#[test]
fn dropped_cleanup_report_is_not_acknowledgement_and_next_close_repeats_it() {
    let (mut ui, _, sender) = Ui::manual();
    ui.open();
    ui.close();
    let reports = Rc::new(std::cell::RefCell::new(Vec::new()));
    let captured = reports.clone();
    ui.cx.update(|_, cx| {
        cx.set_prompt_builder(move |_, _, detail, _, handle, window, cx| {
            captured.borrow_mut().push(detail.map(str::to_owned));
            let view = cx.new(|cx| PromptProbe(cx.focus_handle()));
            handle.with_view(view, window, cx)
        })
    });
    ui.end(&sender, None);
    assert_eq!(
        reports.borrow().as_slice(),
        &[Some("닫기 결과 제공 안 됨(정리 완료 아님)".into())]
    );
    let replacement = ui.cx.update(|window, cx| {
        window.prompt(
            gpui::PromptLevel::Info,
            "FAKE replacement",
            None,
            &[gpui::PromptButton::cancel("FAKE cancel")],
            cx,
        )
    });
    ui.draw();
    assert!(!ui.closed());
    drop(replacement);
    ui.cx.update(|_, cx| cx.reset_prompt_builder());
    ui.close();
    assert_eq!(ui.detail(), "닫기 결과 제공 안 됨(정리 완료 아님)");
    ui.answer("확인");
    assert!(ui.closed());
}

#[test]
fn rejected_conversation_close_exposes_cause_and_allows_explicit_exit_without_retry() {
    let (mut ui, record, sender) = Ui::manual();
    ui.open();
    // Backend drops its command receiver without claiming Ended or cleanup.
    drop(sender);
    ui.draw();
    assert!(matches!(ui.stage(), Stage::Open));
    ui.close();
    assert!(!ui.closed());
    let detail = ui.detail();
    assert!(detail.contains(&format!("대화 닫기 요청 실패: {}", Rejection::Closed)));
    assert!(detail.contains("정리 결과를 확인하지 못했습니다(정리 완료 아님)"));
    assert!(detail.contains("경로 제공 안 됨(제거 확인 안 됨)"));
    ui.close();
    assert_eq!(ui.detail(), detail);
    ui.answer("기다리기");
    assert!(!ui.closed());
    ui.close();
    assert_eq!(ui.detail(), detail);
    ui.answer("기다리지 않고 닫기");
    assert!(ui.closed());
    assert_eq!(record.lock().unwrap().closes, 0);
}
