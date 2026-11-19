#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use gpui::{Focusable, VisualTestContext, px, size};
use hbs_project::{
    run::{Feature, RunId},
    run_control::*,
};
use std::{path::PathBuf, sync::Arc};

#[allow(dead_code)]
#[path = "../../hbs_project/fixtures/run_control.rs"]
pub(crate) mod fixture;
use fixture::*;

#[test]
fn embedded_result_actions_are_reachable_in_a_short_panel() {
    let h = Harness::default();
    h.ready();
    let id = h.running();
    h.stop().unwrap();
    h.cx.run_until_parked();
    let mut t = Test::new(h);
    t.visual.simulate_resize(size(px(340.), px(300.)));
    t.visual.update(|w, cx| {
        let result = t.panel.read(cx).results.clone();
        let focus = result.read(cx).buttons[0].clone();
        w.focus(&focus, cx);
    });
    t.key("enter");
    assert!(t.harness.cx.did_prompt_for_paths());
    t.harness.cx.simulate_path_prompt_response(|_| None);
    t.draw();
    assert!(t.harness.snapshot().records.iter().any(|r| r.id == id));
    let bounds = t.visual.debug_bounds("result-panel").unwrap();
    assert!(bounds.top() >= px(0.) && bounds.top() < px(300.));
}

struct Test {
    harness: Harness,
    visual: VisualTestContext,
    panel: gpui::Entity<RunPanel>,
}
impl Test {
    fn new(mut harness: Harness) -> Self {
        let workspace = harness.workspace.clone();
        let control = harness.control.clone();
        harness
            .cx
            .update(|cx| hbs_ui::install_text_input_keymap(cx).unwrap());
        let window = harness
            .cx
            .open_window(size(px(760.), px(1300.)), move |window, cx| {
                let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
                let panel = RunPanel::new(workspace, control, appearance, window, cx);
                window.focus(&panel.focus_handle(cx), cx);
                panel
            });
        let panel = window.root(&mut harness.cx).unwrap();
        let visual = VisualTestContext::from_window(window.into(), &harness.cx);
        let mut test = Self {
            harness,
            visual,
            panel,
        };
        test.visual.update(|window, _| window.activate_window());
        test.draw();
        test
    }
    fn draw(&mut self) {
        self.visual.run_until_parked();
        self.visual.update(|window, cx| window.draw(cx).clear(cx));
        self.visual.run_until_parked();
    }
    fn key(&mut self, key: &str) {
        self.visual.simulate_keystrokes(key);
        self.draw();
    }
    fn button(&mut self, index: usize, key: &str) {
        self.visual.update(|w, cx| {
            let focus = self.panel.read(cx).buttons[index].clone();
            w.focus(&focus, cx);
        });
        self.key(key);
    }
    fn data(&self) -> Arc<presentation::Prepared> {
        self.visual
            .read(|cx| self.panel.read(cx).display.borrow().clone())
    }
    fn edit(&mut self, index: usize, text: &str, confirm: bool) {
        self.visual.update(|w, cx| {
            let input = self.panel.read(cx).inputs[index].clone();
            input.update(cx, |i, cx| i.set_value(text, w, cx).unwrap());
            w.focus(&input.focus_handle(cx), cx);
        });
        if confirm {
            self.key("enter");
        } else {
            self.draw();
        }
    }
}

#[test]
fn empty_defaults_and_only_enter_confirmed_values_are_sent_once() {
    let h = Harness::default();
    h.ready();
    let mut t = Test::new(h);
    let empty = t.visual.read(|cx| t.panel.read(cx).confirmed_inputs());
    assert!(empty.bench_config.is_none() && empty.elf_path.is_none() && empty.report.is_none());
    t.edit(0, "C:/FAKE/한글 bench.yaml", true);
    t.edit(0, "C:/FAKE/unconfirmed.yaml", false);
    t.edit(1, "C:/FAKE/unconfirmed.elf", false);
    t.edit(2, " csv ", true);
    t.harness.peer.reply(Feature::Start, BUSY);
    t.button(3, "enter");
    assert_eq!(
        t.visual.read(|cx| t.panel.read(cx).notice.clone()).as_ref(),
        "조작 제출됨(완료를 뜻하지 않음)"
    );
    assert!(t.visual.debug_bounds("run-notice").is_some());
    let state = t.harness.peer.jobs.lock().unwrap();
    assert_eq!(state.starts.len(), 1);
    assert_eq!(
        state.starts[0].bench_config,
        Some(PathBuf::from("C:/FAKE/한글 bench.yaml"))
    );
    assert_eq!(state.starts[0].elf_path, None);
    assert_eq!(state.starts[0].report.as_deref(), Some(" csv "));
    drop(state);
    assert_eq!(
        t.data().records[0].lines[0].1.as_ref(),
        "시작되지 않음: busy — FAKE busy reason"
    );
    t.button(0, "space");
    t.edit(2, "", true);
    let cleared = t.visual.read(|cx| t.panel.read(cx).confirmed_inputs());
    assert!(cleared.bench_config.is_none() && cleared.report.is_none());
}

#[test]
fn every_start_rejection_keeps_model_description_and_connection_guidance() {
    use UnavailableKind::*;
    for kind in [
        Checking,
        NoDocument,
        AuthoringDocument,
        NotConnected,
        ConnectionBusy,
        Unsaved,
        ExternalChange,
        RetainedRun,
        StartTool,
        Storage,
        InProgress,
    ] {
        let v = presentation::AvailabilityText::new(&Err(Rejection {
            kind,
            description: "FAKE model description".into(),
            original: None,
        }));
        assert!(!v.enabled);
        assert_eq!(v.text.as_ref(), "FAKE model description");
        assert_eq!(
            v.connection_help,
            matches!(kind, NotConnected | ConnectionBusy)
        );
    }
    let mut t = Test::new(Harness::default());
    assert!(!t.data().start.enabled);
    t.button(3, "enter space");
    assert!(t.harness.peer.jobs.lock().unwrap().starts.is_empty());
    t.harness.project("workspace");
    t.harness.open("FAKE.csv", hbs_project::fixtures::PLAIN_TC);
    t.draw();
    assert!(t.data().start.connection_help);
    t.button(3, "space");
    assert!(t.harness.peer.jobs.lock().unwrap().starts.is_empty());
    t.harness.connect();
    t.harness.open("FAKE.hbtc", hbs_project::fixtures::PLAIN_TC);
    t.draw();
    assert!(!t.data().start.enabled);
    assert!(t.data().start.text.contains("형식"));
}

#[test]
fn cancellation_is_single_request_and_acceptance_is_not_terminal() {
    let h = Harness::default();
    h.ready();
    h.running();
    let mut t = Test::new(h);
    let record = &t.data().records[0];
    assert_eq!(record.lines[8].1.as_ref(), "1e2");
    assert_eq!(record.lines[9].1.as_ref(), "reporting");
    assert_eq!(record.lines[10].1.as_ref(), "01");
    assert_eq!(record.lines[11].1.as_ref(), "002");
    assert_eq!(record.lines[3].1.as_ref(), "관찰 중");
    let release = t.harness.peer.hold(Feature::Cancel, Some(ACCEPTED));
    t.button(7, "space");
    assert_eq!(
        t.visual.read(|cx| t.panel.read(cx).notice.clone()).as_ref(),
        "조작 제출됨(완료를 뜻하지 않음)"
    );
    assert!(
        t.data().records[0].lines[6]
            .1
            .contains("응답을 기다리는 중")
    );
    t.button(7, "enter space");
    assert_eq!(t.harness.peer.jobs.lock().unwrap().cancels.len(), 1);
    release.send(()).unwrap();
    t.draw();
    assert_eq!(
        t.data().records[0].lines[6].1.as_ref(),
        "취소 요청 수락: terminal 조회로 끝을 확인"
    );
    assert_eq!(t.data().records[0].lines[3].1.as_ref(), "관찰 중");
    assert!(!t.data().records[0].actions[0].enabled);
    t.harness.peer.reply(Feature::Get, CANCELLED);
    t.harness.peer.reply(Feature::Summary, SUMMARY);
    t.harness.advance(1);
    t.draw();
    assert_eq!(t.data().records[0].lines[2].1.as_ref(), "cancelled");
    assert_eq!(t.data().records[0].lines[3].1.as_ref(), "terminal 관측");
    assert_eq!(
        t.data().records[0].lines[7].1.as_ref(),
        "요약 받음: 종합 판정 아님"
    );
    assert_eq!(t.data().schedule, "다음 조회 예약 없음");
}

#[test]
fn pending_query_exposes_queued_cancel_and_unknown_without_retry() {
    let h = Harness::default();
    h.ready();
    h.running();
    let release_query = h.peer.hold(Feature::Get, Some(RUNNING));
    h.advance(1);
    let release_cancel = h.peer.hold(Feature::Cancel, None);
    let mut t = Test::new(h);
    assert!(
        t.data()
            .operations
            .iter()
            .any(|s| s.as_ref() == "조회 응답을 기다리는 중")
    );
    t.button(7, "enter");
    assert!(
        t.data().records[0].lines[6]
            .1
            .contains("실행 큐에서 기다리는 중")
    );
    assert_eq!(t.harness.peer.jobs.lock().unwrap().cancels.len(), 0);
    release_query.send(()).unwrap();
    t.draw();
    release_cancel.send(()).unwrap();
    t.draw();
    assert!(t.data().records[0].lines[6].1.contains("결과 불명"));
    t.button(7, "space");
    assert_eq!(t.harness.peer.jobs.lock().unwrap().cancels.len(), 1);
    t.button(9, "space");
    let renders = t.visual.read(|cx| t.panel.read(cx).renders);
    let gets = t.harness.peer.jobs.lock().unwrap().gets.len();
    t.harness.advance(3600);
    assert_eq!(t.visual.read(|cx| t.panel.read(cx).renders), renders);
    assert_eq!(t.harness.peer.jobs.lock().unwrap().gets.len(), gets);
}

#[test]
fn stop_resume_and_confirmed_forget_are_local_and_keyboard_reachable() {
    let h = Harness::default();
    h.ready();
    let id = h.running();
    let mut t = Test::new(h);
    t.button(9, "enter");
    assert_eq!(t.data().records[0].lines[3].1.as_ref(), "관찰 멈춤");
    assert_eq!(t.data().schedule, "다음 조회 예약 없음");
    let connections = t.harness.peer.connection.connections();
    t.harness.peer.reply(Feature::Get, NOT_FOUND);
    t.button(8, "space");
    assert!(t.data().records[0].lines[3].1.contains("찾지 못함"));
    assert_eq!(t.harness.peer.connection.connections(), connections);
    assert_eq!(t.harness.peer.jobs.lock().unwrap().gets.len(), 2);
    t.button(10, "enter");
    assert_eq!(t.harness.snapshot().records[0].id, id);
    t.key("tab enter");
    assert_eq!(
        t.visual.read(|cx| t.panel.read(cx).notice.clone()).as_ref(),
        "조작 제출됨(완료를 뜻하지 않음)"
    );
    assert!(t.harness.snapshot().records.is_empty());
    assert!(t.harness.peer.jobs.lock().unwrap().cancels.is_empty());
}

#[test]
fn lost_start_retains_unknown_and_notices_without_resending() {
    let h = Harness::default();
    h.ready();
    let release = h.peer.hold(Feature::Start, None);
    let mut t = Test::new(h);
    t.button(3, "space");
    t.button(3, "enter");
    assert!(
        t.data().records[0].lines[0]
            .1
            .contains("응답을 기다리는 중")
    );
    release.send(()).unwrap();
    t.draw();
    assert_eq!(
        t.data().records[0].lines[0].1.as_ref(),
        "시작 결과 불명: 다시 보내지 않음"
    );
    assert_eq!(t.data().records[0].lines[8].1.as_ref(), "제공 안 됨");
    assert_eq!(t.data().integration_notice, "연동 미검증");
    let integration = t.visual.debug_bounds("run-integration").unwrap();
    assert!(integration.size.width > px(0.) && integration.size.height > px(0.));
    assert!(t.visual.debug_bounds("run-result-notice").is_some());
    assert_eq!(t.data().result_notice, "MCP mock 결과(실장비 결과 아님)");
    t.button(3, "space");
    t.harness.advance(3600);
    assert_eq!(t.harness.peer.jobs.lock().unwrap().starts.len(), 1);
}

#[test]
fn ten_thousand_records_build_only_visible_rows_and_tab_visits_inputs() {
    let h = Harness::default();
    h.ready();
    h.peer.reply(Feature::Start, BUSY);
    h.start(ConfirmedInputs::default()).unwrap();
    h.cx.run_until_parked();
    let mut t = Test::new(h);
    let mut snapshot = t.harness.snapshot().as_ref().clone();
    t.visual.update(|_, cx| {
        t.panel.update(cx, |p, cx| {
            let prototype = snapshot.records[0].clone();
            snapshot.records = (0..10_000)
                .map(|i| {
                    let mut r = prototype.clone();
                    r.id = RunId(i);
                    r
                })
                .collect();
            *p.display.borrow_mut() = Arc::new(presentation::prepare(&snapshot));
            p.list.update(cx, |list, cx| {
                list.set_count(10_000, cx);
                list.select(5000, cx).unwrap();
            });
            cx.notify();
        })
    });
    t.draw();
    let frame = t.visual.read(|cx| t.panel.read(cx).list.read(cx).frame());
    assert!(frame.constructed > 0 && frame.constructed < 15);
    assert!(frame.painted.len() <= 7);
    t.visual
        .update(|w, cx| w.focus(&t.panel.focus_handle(cx), cx));
    t.key("tab");
    assert!(
        t.visual
            .update(|w, cx| t.panel.read(cx).inputs[0].focus_handle(cx).is_focused(w))
    );
    t.key("tab tab");
    assert!(
        t.visual
            .update(|w, cx| t.panel.read(cx).inputs[1].focus_handle(cx).is_focused(w))
    );
}

#[test]
fn restored_record_requires_connection_then_resumes_exact_job_without_connecting() {
    let h = Harness::default();
    h.ready();
    h.running();
    h.stop().unwrap();
    h.cx.run_until_parked();
    h.project("other-workspace");
    h.project("workspace");
    let mut t = Test::new(h);
    assert_eq!(t.data().records[0].lines[3].1.as_ref(), "관찰 멈춤");
    assert!(!t.data().records[0].actions[1].enabled);
    assert_eq!(t.data().records[0].lines[5].1.as_ref(), "제공 안 됨");
    t.button(8, "enter");
    assert_eq!(t.harness.peer.jobs.lock().unwrap().gets.len(), 1);
    t.harness.connect();
    t.draw();
    let connections = t.harness.peer.connection.connections();
    t.harness.peer.reply(Feature::Get, UNKNOWN_JOB);
    t.button(8, "space");
    assert_eq!(t.harness.peer.connection.connections(), connections);
    let jobs = t.harness.peer.jobs.lock().unwrap();
    assert_eq!(jobs.gets.len(), 2);
    assert_eq!(jobs.gets[0], jobs.gets[1]);
    assert_eq!(jobs.starts.len(), 1);
    assert!(t.data().records[0].lines[3].1.contains("찾지 못함"));
}

#[test]
fn summary_wait_missing_rejected_and_unknown_use_model_text() {
    for (reply, expected) in [
        (Some(NOT_FOUND), "요약을 찾지 못함"),
        (Some(BUSY), "요약 요청 거절"),
        (None, "요약 결과 불명"),
    ] {
        let h = Harness::default();
        h.ready();
        h.running();
        h.peer.reply(Feature::Get, CANCELLED);
        let release = h.peer.hold(Feature::Summary, reply);
        h.advance(1);
        let mut t = Test::new(h);
        assert_eq!(
            t.data().records[0].lines[7].1.as_ref(),
            "요약 응답을 기다리는 중"
        );
        release.send(()).unwrap();
        t.draw();
        assert!(t.data().records[0].lines[7].1.starts_with(expected));
    }
    // The view is a text consumer, including restored/unavailable branches that
    // do not require another request. Enum changes must not synthesize a verdict.
    let h = Harness::default();
    h.ready();
    h.running();
    for state in [
        SummaryDisplay::BeforeSummary,
        SummaryDisplay::Requested,
        SummaryDisplay::PreviousAttempt,
        SummaryDisplay::Unavailable,
        SummaryDisplay::Received,
        SummaryDisplay::NotFound,
        SummaryDisplay::Rejected,
        SummaryDisplay::Unknown,
    ] {
        let mut snapshot = h.snapshot().as_ref().clone();
        snapshot.records[0].summary = state;
        snapshot.records[0].summary_text = "FAKE exact model summary".into();
        assert_eq!(
            presentation::prepare(&snapshot).records[0].lines[7]
                .1
                .as_ref(),
            "FAKE exact model summary"
        );
    }
}

#[test]
fn explicit_refresh_detects_external_change_and_failure_is_visible() {
    let h = Harness::default();
    h.ready();
    let mut t = Test::new(h);
    std::fs::write(
        t.harness.tree.0.join("workspace/FAKE.csv"),
        b"FAKE external replacement",
    )
    .unwrap();
    assert!(t.data().start.enabled);
    t.button(4, "enter");
    assert!(!t.data().start.enabled);
    assert!(t.data().start.text.contains("바깥 변경"));
    t.button(3, "space");
    assert!(t.harness.peer.jobs.lock().unwrap().starts.is_empty());
    // An action prepared before the availability check can still be rejected by
    // the model's final check; the original description must survive publication.
    t.harness.start(ConfirmedInputs::default()).unwrap();
    t.draw();
    assert!(t.data().failure.contains("바깥 변경"));
}

#[test]
fn narrow_panel_tabs_reveal_actions_and_forget_confirmation_without_native_input() {
    let h = Harness::default();
    h.ready();
    h.running();
    let mut t = Test::new(h);
    t.visual.simulate_resize(size(px(340.), px(300.)));
    t.button(10, "space");
    t.key("tab");
    let bounds = t.visual.debug_bounds("run-forget-confirm-label").unwrap();
    assert!(
        bounds.top() >= px(0.) && bounds.bottom() <= px(300.),
        "confirmation top={} bottom={}",
        f32::from(bounds.top()),
        f32::from(bounds.bottom())
    );
    t.key("tab enter");
    assert_eq!(t.harness.snapshot().records.len(), 1);
    t.button(3, "enter");
    let bounds = t.visual.debug_bounds("run-start-label").unwrap();
    assert!(bounds.top() >= px(0.) && bounds.bottom() <= px(300.));
}

#[test]
fn obsolete_project_controls_cannot_act_on_reused_local_record_ids() {
    let h = Harness::default();
    h.ready();
    let id = h.running();
    let mut t = Test::new(h);
    t.button(10, "enter");
    // Change the project before model/view observations have run. An old drawn
    // action must be rejected at the synchronous boundary as well.
    t.visual.update(|_, cx| {
        let project = cx.new(|cx| {
            hbs_project::service::Project::new(t.harness.tree.0.join("other-workspace"), cx)
        });
        t.harness
            .workspace
            .update(cx, |w, cx| w.set_project(Some(project), cx));
        t.panel
            .update(cx, |p, cx| p.request(Action::Forget(id), cx));
    });
    t.draw();
    assert!(t.data().records.is_empty());
    t.harness.project("workspace");
    t.draw();
    assert_eq!(t.data().records[0].id, id);
    assert_eq!(t.data().records[0].lines[3].1.as_ref(), "관찰 멈춤");
    assert!(t.harness.peer.jobs.lock().unwrap().cancels.is_empty());
}

#[test]
fn numeric_hundred_remains_raw_while_reporting_is_still_watching() {
    const HUNDRED: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"status\":\"running\",\"progress\":100,\"phase\":\"reporting\"}}"}]}}"#;
    let h = Harness::default();
    h.ready();
    h.peer.reply(Feature::Start, START);
    h.peer.reply(Feature::Get, HUNDRED);
    h.start(ConfirmedInputs::default()).unwrap();
    h.cx.run_until_parked();
    let t = Test::new(h);
    assert_eq!(t.data().records[0].lines[8].1.as_ref(), "100");
    assert_eq!(t.data().records[0].lines[3].1.as_ref(), "관찰 중");
    assert_eq!(t.data().records[0].lines[7].1.as_ref(), "요약 요청 전");
    assert_eq!(t.data().records[0].lines[10].1.as_ref(), "제공 안 됨");
    assert!(
        t.data().records[0]
            .lines
            .iter()
            .all(|(_, s)| !s.contains("PASS") && !s.contains("완료"))
    );
}
