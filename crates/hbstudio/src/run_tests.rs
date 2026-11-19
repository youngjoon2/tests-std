//! T122 production assembly and close guard, using only memory peers/TestPlatform.
use super::*;
use hbs_project::{
    run::Feature,
    run_control::{Action, ActionPhase, ControlSnapshot, ObservationDisplay, UnavailableKind},
};
use std::time::Duration;

struct RunUi {
    ui: Ui,
    peer: run_fixture::Peer,
    conversation: Arc<Mutex<Record>>,
    replies: mpsc::UnboundedSender<Reply>,
}
impl RunUi {
    fn new() -> Self {
        let peer = run_fixture::Peer::default();
        let injected = peer.clone();
        let (ui, conversation, replies) =
            Ui::manual_with_connection(Some(Arc::new(move || Box::new(injected.clone()))));
        Self {
            ui,
            peer,
            conversation,
            replies,
        }
    }
    fn control(&self) -> Entity<RunControlService> {
        self.ui
            .cx
            .read(|cx| cx.global::<Studio>()._run_control.clone())
    }
    fn snapshot(&self) -> Arc<ControlSnapshot> {
        self.control()
            .read_with(&self.ui.cx, |c, _| c.snapshot().clone())
    }
    fn counts(&self) -> [usize; 6] {
        let jobs = self.peer.jobs.lock().unwrap();
        [
            self.peer.connection.connections(),
            jobs.starts.len(),
            jobs.gets.len(),
            jobs.cancels.len(),
            jobs.summaries.len(),
            self.peer.connection.0.lock().unwrap().closes,
        ]
    }
    fn load(&mut self) {
        self.ui
            .setting(SettingKey::Hilbench, self.ui.test.tree.0.join("FAKE-a.exe"));
        let root = self.ui.test.tree.0.join("FAKE-project");
        fs::create_dir(&root).unwrap();
        let path = root.join("FAKE-run.csv");
        fs::write(&path, hbs_project::fixtures::PLAIN_TC).unwrap();
        let open = self
            .ui
            .test
            .workspace
            .update(&mut self.ui.cx, |w, cx| w.open_path(path, cx));
        self.ui.cx.foreground_executor().block_test(open).unwrap();
        self.ui.draw();
        for _ in 0..3 {
            self.ui.test.queries.succeed(true);
            self.ui.draw();
        }
    }
    fn panel(&mut self) {
        self.ui
            .test
            .main
            .update(&mut self.ui.cx, |shell, window, cx| {
                shell.set_open(Region::Bottom, true, window, cx);
                shell
                    .set_preferred(
                        Region::Bottom,
                        hbs_shell::PreferredSize::HeightRem(70.),
                        window,
                        cx,
                    )
                    .unwrap();
            })
            .unwrap();
        self.ui.draw();
        let bottom = self
            .ui
            .test
            .main
            .read_with(&self.ui.cx, |shell, _| {
                shell.frame().regions[Region::Bottom.index()].unwrap()
            })
            .unwrap();
        self.ui.cx.simulate_click(
            point(px(bottom.x + 40.), px(bottom.y + 16.)),
            Modifiers::none(),
        );
        self.ui.cx.simulate_keystrokes("home right");
        self.ui.draw();
        self.ui
            .test
            .main
            .read_with(&self.ui.cx, |shell, _| {
                assert_eq!(
                    shell.frame().active_panels[Region::Bottom.index()].as_deref(),
                    Some("run")
                )
            })
            .unwrap();
    }
    fn connect(&mut self) {
        self.ui.click("connection-connect-label");
        assert_eq!(self.peer.connection.connections(), 1);
    }
    fn ready(&mut self) {
        self.load();
        self.panel();
        self.connect();
        assert!(self.snapshot().start.is_ok());
    }
    fn start(&mut self) {
        self.ui.click("run-start-label");
    }
    fn running(&mut self) {
        self.peer.reply(Feature::Start, run_fixture::START);
        self.peer.reply(Feature::Get, run_fixture::RUNNING);
        self.start();
        assert_eq!(self.counts(), [1, 1, 1, 0, 0, 1]);
        assert_eq!(
            self.snapshot().records[0].observation,
            ObservationDisplay::Watching
        );
    }
    fn advance(&mut self) {
        self.ui.cx.executor().advance_clock(Duration::from_secs(60));
        self.ui.draw();
    }
    fn conversation(&mut self) {
        self.ui
            .setting(SettingKey::Claude, self.ui.test.tree.0.join("FAKE-a.exe"));
        self.ui.click("agent-0-label");
        self.ui.click("conversation-button-3-label");
        assert!(matches!(self.ui.stage(), Stage::Open));
    }
    fn held_query(&mut self) -> futures::channel::oneshot::Sender<()> {
        let reply = self.peer.hold(Feature::Get, Some(run_fixture::RUNNING));
        self.advance();
        assert!(self.snapshot().operations.iter().any(|op| matches!(op.action, Action::Query(_)) && op.phase == ActionPhase::Waiting));
        reply
    }
}

#[test]
fn run_registration_shares_connection_and_control_and_retains_hidden_records() {
    let mut r = RunUi::new();
    assert_eq!(r.counts(), [0; 6]);
    assert!(r.ui.test.queries.calls().is_empty());
    assert!(!r.ui.test.tree.0.join("FAKE-local").exists());
    r.ui.test
        .main
        .read_with(&r.ui.cx, |shell, cx| {
            assert_eq!(
                shell.frame().active_panels[Region::Bottom.index()].as_deref(),
                Some("problems")
            );
            assert!(cx.global::<Studio>().views.run.is_some());
        })
        .unwrap();
    r.load();
    r.panel();
    assert_eq!(
        r.snapshot().start.as_ref().unwrap_err().kind,
        UnavailableKind::NotConnected
    );
    r.start();
    assert_eq!(r.counts(), [0; 6]);
    r.connect();
    assert!(r.snapshot().start.is_ok());
    // Isolate the run header from the other panels' integration notices. A
    // new font size forces actual glyph painting in this assembled frame.
    r.ui.test
        .main
        .update(&mut r.ui.cx, |shell, window, cx| {
            for region in [Region::Left, Region::Right, Region::Auxiliary] {
                shell.set_open(region, false, window, cx);
            }
        })
        .unwrap();
    let painted = r.ui.paint.painted().len();
    let font = r.ui.cx.read(|cx| {
        cx.global::<Studio>()
            .settings
            .read(cx)
            .submit(SettingsCommand::Set(
                SettingKey::UiFont,
                Some(SettingValue::Font(21)),
            ))
    });
    r.ui.cx.foreground_executor().block_test(font).unwrap();
    r.ui.draw();
    let lines = r.ui.paint.painted();
    let frame = &lines[painted..];
    assert!(
        frame.iter().any(|s| s.as_ref() == "연동 미검증"),
        "{frame:?}"
    );
    assert!(
        frame
            .iter()
            .any(|s| s.as_ref() == "MCP mock 결과(실장비 결과 아님)"),
        "{frame:?}"
    );
    assert!(
        frame.iter().any(|s| s.contains("대역 fake-query-complete")),
        "{frame:?}"
    );
    let before =
        r.ui.cx
            .read(|cx| cx.global::<Studio>().views.run.clone().unwrap());
    r.running();
    assert!(r.snapshot().records[0].result.run.job.is_some());
    r.ui.test
        .main
        .update(&mut r.ui.cx, |shell, window, cx| {
            shell.set_open(Region::Bottom, false, window, cx)
        })
        .unwrap();
    r.ui.draw();
    let id = r.snapshot().records[0].id;
    r.panel();
    assert_eq!(
        before,
        r.ui.cx
            .read(|cx| cx.global::<Studio>().views.run.clone().unwrap())
    );
    assert_eq!(r.snapshot().records[0].id, id);
    r.ui.close();
    assert!(r.ui.closed());
    assert!(!r.ui.cx.has_pending_prompt());
    let counts = r.counts();
    r.advance();
    assert_eq!(r.counts(), counts);
    assert_eq!(counts, [1, 1, 1, 0, 0, 1]);
}

#[test]
fn stopped_record_closes_without_a_new_request_or_confirmation() {
    let mut r = RunUi::new();
    r.ready();
    r.running();
    r.control()
        .update(&mut r.ui.cx, |c, cx| c.stop_observing(cx))
        .unwrap();
    r.ui.draw();
    assert_eq!(
        r.snapshot().records[0].observation,
        ObservationDisplay::Stopped
    );
    let counts = r.counts();
    r.ui.close();
    assert!(r.ui.closed());
    assert!(!r.ui.cx.has_pending_prompt());
    r.advance();
    assert_eq!(r.counts(), counts);
}

#[test]
fn held_query_closes_after_reply_without_another_query_cancel_or_disconnect() {
    let mut r = RunUi::new();
    r.ready();
    r.running();
    let reply = r.held_query();
    let counts = r.counts();
    r.ui.close();
    assert!(!r.ui.closed());
    assert!(!r.ui.cx.has_pending_prompt());
    r.advance();
    assert_eq!(r.counts(), counts);
    reply.send(()).unwrap();
    r.ui.draw();
    assert!(r.ui.closed());
    r.advance();
    assert_eq!(r.counts(), counts);
}

#[test]
fn held_start_keeps_job_id_allows_at_most_one_query_then_never_queries_again() {
    let mut r = RunUi::new();
    r.ready();
    let start = r.peer.hold(Feature::Start, Some(run_fixture::START));
    let query = r.peer.hold(Feature::Get, Some(run_fixture::RUNNING));
    r.start();
    assert!(
        r.snapshot()
            .operations
            .iter()
            .any(|op| op.action == Action::Start && op.phase == ActionPhase::Waiting)
    );
    r.ui.close();
    assert!(!r.ui.closed());
    assert_eq!(r.counts(), [1, 1, 0, 0, 0, 1]);
    start.send(()).unwrap();
    r.ui.draw();
    let counts = r.counts();
    assert!(counts[2] <= 1, "T122 r2: at most one automatic query");
    assert_eq!(
        [counts[0], counts[1], counts[3], counts[4], counts[5]],
        [1, 1, 0, 0, 1]
    );
    assert_eq!(
        r.snapshot().records[0]
            .result
            .run
            .job
            .as_ref()
            .unwrap()
            .as_str(),
        " FAKE-job / exact "
    );
    if counts[2] == 1 {
        assert!(!r.ui.closed());
    }
    let _ = query.send(());
    r.ui.draw();
    assert!(r.ui.closed());
    r.advance();
    assert_eq!(r.counts(), counts);
}

#[test]
fn repeated_run_close_keeps_one_prompt_and_wait_or_leave_never_resends() {
    for leave in [false, true] {
        let mut r = RunUi::new();
        r.ready();
        r.running();
        let reply = r.held_query();
        let counts = r.counts();
        r.ui.close();
        r.ui.menu_close();
        let detail = r.ui.detail();
        assert!(detail.contains("조회 응답을 기다리는 중"));
        assert!(detail.contains("보낸 조작의 응답을 받지 않은 채 닫습니다. 그 조작은 다시 보내지 않으며 다음 실행에서 결과 불명이나 이전 시도로 남을 수 있습니다."));
        r.ui.close();
        assert_eq!(r.ui.detail(), detail);
        r.ui.answer(if leave {
            "기다리지 않고 닫기"
        } else {
            "기다리기"
        });
        assert_eq!(r.ui.closed(), leave);
        assert_eq!(r.counts(), counts);
        reply.send(()).unwrap();
        r.ui.draw();
        assert!(r.ui.closed());
        r.advance();
        assert_eq!(r.counts(), counts);
    }
}

#[test]
fn conversation_and_run_wait_together_and_one_leave_choice_abandons_both() {
    for finish_conversation_first in [false, true] {
        let mut r = RunUi::new();
        r.ready();
        r.conversation();
        r.running();
        let reply = r.held_query();
        let counts = r.counts();
        r.ui.close();
        assert_eq!(r.conversation.lock().unwrap().closes, 1);
        if finish_conversation_first {
            r.ui.end(&r.replies, Some(complete()));
            assert!(!r.ui.closed());
            reply.send(()).unwrap();
            r.ui.draw();
        } else {
            reply.send(()).unwrap();
            r.ui.draw();
            assert!(!r.ui.closed());
            r.ui.end(&r.replies, Some(complete()));
        }
        assert!(r.ui.closed());
        assert_eq!(r.counts(), counts);
    }
    let mut r = RunUi::new();
    r.ready();
    r.conversation();
    r.running();
    let reply = r.held_query();
    r.ui.close();
    r.ui.close();
    let detail = r.ui.detail();
    assert!(detail.contains("정리 결과를 아직 모릅니다"));
    assert!(detail.contains("조회 응답을 기다리는 중"));
    r.ui.menu_close();
    assert_eq!(r.ui.detail(), detail);
    r.ui.answer("기다리지 않고 닫기");
    assert!(r.ui.closed());
    assert_eq!(r.conversation.lock().unwrap().closes, 1);
    reply.send(()).unwrap();
    r.ui.end(&r.replies, Some(complete()));
    assert_eq!(r.counts(), [1, 1, 2, 0, 0, 1]);
}

#[test]
fn document_cancel_and_save_failure_leave_run_observation_untouched() {
    for save_fails in [false, true] {
        let mut r = RunUi::new();
        r.ready();
        let document =
            r.ui.dirty_at(r.ui.test.tree.0.join("FAKE-project/FAKE-unsaved.csv"));
        if save_fails {
            let path = document.read_with(&r.ui.cx, |d, _| d.snapshot().disk.path().to_owned());
            fs::write(path, b"# FAKE external\n").unwrap();
        }
        let path = r.ui.test.tree.0.join("FAKE-project/FAKE-run.csv");
        let open =
            r.ui.test
                .workspace
                .update(&mut r.ui.cx, |w, cx| w.open_path(path, cx));
        r.ui.cx.foreground_executor().block_test(open).unwrap();
        r.ui.draw();
        r.running();
        let counts = r.counts();
        r.ui.close();
        r.ui.answer(if save_fails {
            "저장하고 닫기"
        } else {
            "취소"
        });
        if save_fails {
            assert!(r.ui.detail().contains("바깥 변경"));
            r.ui.answer("확인");
        }
        assert!(!r.ui.closed());
        assert_eq!(r.counts(), counts);
        assert_eq!(
            r.snapshot().records[0].observation,
            ObservationDisplay::Watching
        );
        assert!(r.snapshot().next_query_at.is_some());
        r.peer.reply(Feature::Get, run_fixture::RUNNING);
        r.ui.cx.executor().advance_clock(Duration::from_secs(1));
        r.ui.draw();
        assert_eq!(r.counts(), [1, 1, 2, 0, 0, 1]);
        r.ui.close();
        r.ui.answer("저장하지 않고 닫기");
        assert!(r.ui.closed());
    }
}

#[test]
fn run_wait_prompt_defaults_to_wait_and_lost_response_keeps_the_window() {
    let mut r = RunUi::new();
    r.ready();
    r.running();
    let reply = r.held_query();
    r.ui.close();
    let recorded = Rc::new(std::cell::RefCell::new(Vec::new()));
    let buttons = recorded.clone();
    r.ui.cx.update(|_, cx| {
        cx.set_prompt_builder(move |_, _, _, answers, handle, window, cx| {
            buttons.borrow_mut().push(answers.to_vec());
            let view = cx.new(|cx| PromptProbe(cx.focus_handle()));
            handle.with_view(view, window, cx)
        })
    });
    r.ui.close();
    r.ui.menu_close();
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
    let replacement = r.ui.cx.update(|window, cx| {
        window.prompt(
            gpui::PromptLevel::Info,
            "FAKE replacement",
            None,
            &[gpui::PromptButton::cancel("FAKE cancel")],
            cx,
        )
    });
    r.ui.draw();
    assert!(!r.ui.closed());
    assert_eq!(r.counts(), [1, 1, 2, 0, 0, 1]);
    drop(replacement);
    r.ui.cx.update(|_, cx| cx.reset_prompt_builder());
    reply.send(()).unwrap();
    r.ui.draw();
    assert!(r.ui.closed());
    assert_eq!(r.counts(), [1, 1, 2, 0, 0, 1]);
}

#[test]
fn connection_prepare_and_disconnect_are_not_added_to_close_waits() {
    let mut r = RunUi::new();
    r.load();
    let prepare = r.peer.connection.hold_prepare();
    r.connect();
    let counts = r.counts();
    r.ui.close();
    assert!(r.ui.closed());
    assert_eq!(r.counts(), counts);
    prepare.send(()).unwrap();
    r.ui.draw();
    drop(r);

    let mut r = RunUi::new();
    r.ready();
    r.running();
    let disconnect = r.peer.connection.hold_close();
    r.ui.click("connection-disconnect-label");
    let counts = r.counts();
    r.ui.close();
    assert!(r.ui.closed());
    assert_eq!(r.counts(), counts);
    disconnect.send(()).unwrap();
    r.ui.draw();
}

#[test]
fn pending_result_file_request_is_not_a_close_operation() {
    let mut r = RunUi::new();
    r.ready();
    r.running();
    r.control()
        .update(&mut r.ui.cx, |c, cx| c.stop_observing(cx))
        .unwrap();
    r.ui.draw();
    let id = r.snapshot().records[0].id;
    let run = r.ui.cx.read(|cx| {
        cx.global::<Studio>()
            ._connection
            .read(cx)
            .run()
            .unwrap()
            .clone()
    });
    let (send, receive) = futures::channel::oneshot::channel::<()>();
    r.ui.cx.read(|cx| {
        run.read(cx)
            .execute(
                move |_| {
                    Box::pin(async move {
                        let _ = receive.await;
                    })
                },
                cx,
            )
            .detach()
    });
    let path = r.ui.test.tree.0.join("FAKE-result.csv");
    fs::write(&path, run_fixture::RESULT_BYTES).unwrap();
    let result = r
        .control()
        .update(&mut r.ui.cx, |c, cx| c.select_result(id, path, cx))
        .unwrap();
    r.ui.draw();
    assert!(r.snapshot().operations.is_empty());
    assert!(
        r.control()
            .read_with(&r.ui.cx, |c, _| c.result_snapshot().operations.iter().any(
                |op| matches!(
                    op.state,
                    hbs_project::run_control::ResultActionState::Waiting
                )
            ))
    );
    let counts = r.counts();
    r.ui.close();
    assert!(r.ui.closed());
    assert_eq!(r.counts(), counts);
    send.send(()).unwrap();
    r.ui.draw();
    r.ui.cx.foreground_executor().block_test(result).unwrap();
    drop(run);
}
