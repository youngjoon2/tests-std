#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use gpui::{Modifiers, VisualTestContext, size};
use hbs_project::{
    connection::{ConnectionStatus, ConnectionUnavailable},
    run::backend::{EndReason, McpEvent, TransportEvent},
    settings::SettingsProblem,
};

// The shared consumer fixture also exposes operations used by model tests.
#[allow(dead_code)]
#[path = "../../hbs_project/fixtures/connection.rs"]
pub mod fixture;

struct Root {
    status: Entity<ConnectionStatusView>,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        hbs_ui::focus_scope(
            "test-root",
            &self.focus,
            self.appearance.read(cx).snapshot(),
        )
        .size_full()
        .flex()
        .flex_col()
        .justify_end()
        .items_start()
        .child(self.status.clone())
    }
}

struct Test {
    harness: fixture::Harness,
    visual: VisualTestContext,
    status: Entity<ConnectionStatusView>,
}

impl Test {
    fn new() -> Self {
        Self::with_harness(fixture::Harness::default())
    }

    fn with_harness(harness: fixture::Harness) -> Self {
        Self::with_width(harness, 2800.)
    }

    fn with_width(mut harness: fixture::Harness, width: f32) -> Self {
        let connection = harness.connection.clone();
        let window = harness
            .cx
            .open_window(size(px(width), px(700.)), move |window, cx| {
                let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
                let status =
                    cx.new(|cx| ConnectionStatusView::new(connection, appearance.clone(), cx));
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                Root {
                    status,
                    appearance,
                    focus,
                }
            });
        let root = window.root(&mut harness.cx).unwrap();
        let status = harness.cx.read(|cx| root.read(cx).status.clone());
        let visual = VisualTestContext::from_window(window.into(), &harness.cx);
        let mut this = Self {
            harness,
            visual,
            status,
        };
        this.draw();
        this
    }

    fn draw(&mut self) {
        self.visual.run_until_parked();
        // Rendering uses the test platform. Never read a native window or image.
        self.visual.update(|window, cx| window.draw(cx).clear(cx));
        self.visual.run_until_parked();
    }

    fn paint(&mut self) -> ConnectionPresentation {
        self.visual
            .update(|_, cx| self.status.read(cx).painted.clone().unwrap())
    }

    fn key(&mut self, key: &str) {
        self.visual.simulate_keystrokes(key);
        self.draw();
    }

    fn click(&mut self, selector: &'static str) {
        let bounds = self.visual.debug_bounds(selector).expect(selector);
        self.visual
            .simulate_mouse_move(bounds.center(), None, Modifiers::none());
        self.visual
            .simulate_click(bounds.center(), Modifiers::none());
        self.draw();
    }

    fn ready(&mut self) {
        self.harness.ready();
        self.draw();
    }

    fn focus_details(&mut self) {
        self.visual.update(|window, cx| {
            let focus = self.status.read(cx).details_focus.clone();
            window.focus(&focus, cx);
        });
        self.draw();
    }
}

#[test]
fn pointer_actions_submit_once_and_preserve_pending_close() {
    let mut t = Test::new();
    assert!(t.paint().summary.contains("사용 불가"));
    assert!(t.paint().summary.contains("프로젝트 없음"));
    assert!(!t.paint().connect_enabled);
    t.click("connection-connect-label");
    assert_eq!(t.harness.peer.connections(), 0);
    assert!(t.harness.queries.calls().is_empty());
    t.ready();
    assert!(t.paint().summary.contains("연결 안 됨"));
    assert!(t.paint().summary.contains("대역 여부 확인 안 됨"));
    assert!(t.paint().summary.contains("연동 미검증"));
    assert!(t.paint().details.contains("작업 폴더:"));
    assert!(t.paint().details.contains("상태 폴더:"));
    assert!(t.paint().details.contains("run-state"));
    assert_eq!(t.harness.peer.connections(), 0);
    let prepare = t.harness.peer.hold_prepare();
    t.click("connection-connect-label");
    assert!(t.paint().summary.contains("연결 중"));
    assert_eq!(t.harness.peer.connections(), 1);
    t.click("connection-connect-label");
    t.key("enter space");
    assert_eq!(t.harness.peer.connections(), 1);
    assert!(!t.paint().connect_enabled);
    assert!(!t.paint().disconnect_enabled);
    prepare.send(()).unwrap();
    t.draw();
    assert!(t.paint().summary.contains("연결됨"));
    assert_eq!(t.paint().connect_label, "다시 연결");
    assert!(t.paint().details.contains("FAKE-a.exe"));
    assert!(t.paint().details.contains("HC-"));
    let closes = t.harness.peer.0.lock().unwrap().closes;
    let close = t.harness.peer.hold_close();
    t.click("connection-disconnect-label");
    assert!(t.paint().summary.contains("끊는 중"));
    assert!(!t.paint().connect_enabled);
    assert!(!t.paint().disconnect_enabled);
    t.click("connection-disconnect-label");
    t.key("space enter");
    assert_eq!(t.harness.peer.0.lock().unwrap().closes, closes + 1);
    assert!(t.paint().summary.contains("끊는 중"));
    close.send(()).unwrap();
    t.draw();
    assert!(t.paint().summary.contains("끊김"));
    assert_eq!(t.harness.peer.connections(), 1);
}

#[test]
fn tab_enter_space_reach_actions_and_details_without_app_bindings() {
    let mut t = Test::new();
    t.ready();
    t.key("tab");
    assert!(
        t.visual
            .update(|window, cx| t.status.read(cx).connect_focus.is_focused(window))
    );
    t.key("tab tab");
    assert!(
        t.visual
            .update(|window, cx| t.status.read(cx).details_focus.is_focused(window))
    );
    t.key("enter");
    assert!(t.visual.update(|_, cx| t.status.read(cx).open));
    t.key("down pagedown home escape");
    assert!(!t.visual.update(|_, cx| t.status.read(cx).open));
    let prepare = t.harness.peer.hold_prepare();
    t.key("shift-tab shift-tab enter");
    assert_eq!(t.harness.peer.connections(), 1);
    assert!(t.paint().summary.contains("연결 중"));
    t.key("space");
    assert_eq!(t.harness.peer.connections(), 1);
    prepare.send(()).unwrap();
    t.draw();
    let closes = t.harness.peer.0.lock().unwrap().closes;
    let close = t.harness.peer.hold_close();
    t.key("tab space");
    assert_eq!(t.harness.peer.0.lock().unwrap().closes, closes + 1);
    assert!(t.paint().summary.contains("끊는 중"));
    close.send(()).unwrap();
    t.draw();
    t.focus_details();
    t.key("space");
    assert!(t.visual.update(|_, cx| t.status.read(cx).open));
    t.key("tab");
    assert!(!t.visual.update(|_, cx| t.status.read(cx).open));
}

#[test]
fn surrogate_and_changed_setting_follow_the_same_session() {
    let mut t = Test::new();
    t.ready();
    t.click("connection-connect-label");
    assert!(t.paint().summary.contains("대역 여부 확인 안 됨"));
    t.harness.knowledge(true);
    t.draw();
    assert!(t.paint().summary.contains("대역 fake-query-complete"));
    t.harness.path("FAKE-b.exe");
    t.draw();
    assert!(t.paint().summary.contains("다시 연결하면 적용"));
    assert!(t.paint().summary.contains("대역 fake-query-complete"));
    assert_eq!(t.harness.peer.connections(), 1);
    t.harness.knowledge(false);
    t.draw();
    assert!(t.paint().summary.contains("대역 fake-query-complete"));
    t.click("connection-connect-label");
    assert_eq!(t.harness.peer.connections(), 2);
    assert!(t.paint().summary.contains("연결됨"));
    assert!(!t.paint().summary.contains("다시 연결하면 적용"));
    assert!(!t.paint().summary.contains("대역"));
    assert!(!t.paint().summary.contains("실제 hilbench"));
    assert!(t.paint().summary.contains("연동 미검증"));
}

#[test]
fn action_failure_keeps_original_description_and_rejection_is_immediate() {
    let mut t = Test::new();
    t.ready();
    t.harness.peer.0.lock().unwrap().connect_error =
        Some(fixture::Peer::failure(t.harness.tree.0.join("workspace")));
    t.click("connection-connect-label");
    let snapshot = t.harness.snapshot();
    let original = snapshot.failure.unwrap().description.clone();
    assert!(t.paint().summary.contains("사용 불가"));
    assert!(t.paint().details.contains(&original));
    assert_eq!(t.harness.peer.connections(), 1);
    t.draw();
    assert_eq!(t.harness.peer.connections(), 1);
    t.visual.update(|_, cx| {
        // A button already drawn as available can race a workspace change.
        t.harness
            .workspace
            .update(cx, |workspace, cx| workspace.set_project(None, cx));
        t.status
            .update(cx, |view, cx| view.request(ConnectionAction::Connect, cx));
        assert_eq!(
            t.status.read(cx).presentation.rejection.as_deref(),
            Some("프로젝트 없음")
        );
    });
    t.draw();
    assert!(t.paint().summary.contains("요청 거절: 프로젝트 없음"));
    assert_eq!(t.harness.peer.connections(), 1);
}

#[test]
fn disconnected_reasons_and_recent_events_are_prepared_by_the_model() {
    let mut t = Test::new();
    t.ready();
    t.click("connection-connect-label");
    t.harness
        .peer
        .event(McpEvent::Transport(TransportEvent::Stderr(
            b"FAKE event detail".to_vec(),
        )));
    t.draw();
    assert!(t.paint().summary.contains("연결됨"));
    assert!(t.paint().details.contains("FAKE event detail"));
    t.harness.peer.end(EndReason::StdoutClosed);
    t.draw();
    assert!(t.paint().summary.contains("끊김"));
    assert!(!t.paint().summary.contains("StdoutClosed"));
    t.click("connection-connect-label");
    t.harness.peer.stream_end();
    t.draw();
    assert!(t.paint().summary.contains("끊김"));
    assert!(!t.paint().summary.contains("StreamEnded"));
    assert!(t.paint().connect_enabled);
}

#[test]
fn unavailable_location_setting_and_storage_keep_reasons_and_disable_connect() {
    let mut location = Test::with_harness(fixture::Harness::new(|_| {
        Err(SettingsProblem::location("FAKE location failure"))
    }));
    location.harness.project("workspace");
    location.draw();
    assert!(location.paint().summary.contains("FAKE location failure"));
    assert!(!location.paint().connect_enabled);
    assert_eq!(location.harness.peer.connections(), 0);
    let mut setting = Test::new();
    setting.ready();
    setting.harness.path("FAKE-missing.exe");
    setting.draw();
    assert!(setting.paint().summary.contains("사용 불가"));
    assert!(setting.paint().details.contains("FAKE-missing.exe"));
    assert!(!setting.paint().connect_enabled);
    setting.focus_details();
    setting.key("tab enter space");
    assert_eq!(setting.harness.peer.connections(), 0);
    let mut storage = Test::with_harness(fixture::Harness::new(|root| Ok(root.join("workspace"))));
    storage.ready();
    assert!(matches!(
        storage.harness.snapshot().status,
        ConnectionStatus::Unavailable(ConnectionUnavailable::Storage(_))
    ));
    assert!(storage.paint().details.contains("workspace"));
    assert!(storage.paint().summary.contains("사용 불가"));
    assert!(!storage.paint().connect_enabled);
    assert_eq!(storage.harness.peer.connections(), 0);
}

#[test]
fn long_unavailable_reason_keeps_actions_visible_at_the_left_of_a_narrow_item() {
    let harness = fixture::Harness::new(|_| {
        Err(SettingsProblem::location(
            "FAKE location failure ".repeat(20),
        ))
    });
    let mut t = Test::with_width(harness, 400.);
    t.harness.project("workspace");
    t.draw();
    let connect = t.visual.debug_bounds("connection-connect-label").unwrap();
    let disconnect = t
        .visual
        .debug_bounds("connection-disconnect-label")
        .unwrap();
    let summary = t.visual.debug_bounds("connection-details-label").unwrap();
    let width = t.visual.update(|window, _| window.viewport_size().width);
    assert!(connect.left() >= px(0.));
    assert!(connect.right() <= disconnect.left());
    assert!(disconnect.right() <= summary.left());
    assert!(disconnect.right() <= width);
    assert!(
        summary.right() > width,
        "the reason must exercise an oversized item"
    );
    // Disabled buttons retain the kit's Tab stops but cannot submit a request.
    t.key("tab enter space");
    assert!(
        t.visual
            .update(|window, cx| t.status.read(cx).connect_focus.is_focused(window))
    );
    t.key("tab enter space");
    assert!(
        t.visual
            .update(|window, cx| t.status.read(cx).disconnect_focus.is_focused(window))
    );
    assert_eq!(t.harness.peer.connections(), 0);
    assert_eq!(t.harness.peer.0.lock().unwrap().closes, 0);
    t.key("tab enter");
    assert!(t.visual.update(|_, cx| t.status.read(cx).open));
}
