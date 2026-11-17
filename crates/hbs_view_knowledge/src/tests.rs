#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use gpui::{TestAppContext, VisualTestContext, size};
use hbs_project::{
    knowledge::{KnowledgeBackend, KnowledgeQuery, KnowledgeSource, QueryFuture},
    service::Project,
    settings::{SettingKey, SettingValue, SettingsCommand, SettingsLocations, SettingsService},
    workspace::Workspace,
};
use hbs_shell::{PreparedLayout, Rect, Registry, Shell, StatusItem};
use std::cell::RefCell;
use std::sync::Arc;
#[path = "../../hbs_project/fixtures/knowledge.rs"]
mod fixture;

struct Test {
    cx: VisualTestContext,
    shell: Entity<Shell>,
    settings: Entity<SettingsService>,
    workspace: Entity<Workspace>,
    supply: Entity<KnowledgeSupply>,
    status: Entity<KnowledgeStatus>,
    queries: fixture::Queries,
    tree: fixture::Sandbox,
}
impl Test {
    fn new() -> Self {
        let tree = fixture::Sandbox::default();
        let mut app = TestAppContext::single();
        app.update(|cx| {
            hbs_shell::install_keymap(cx);
            hbs_ui::install_text_input_keymap(cx).unwrap(); // last; no view bindings
        });
        let queries = fixture::Queries::default();
        let (settings, workspace, supply) = app.update(|cx| {
            let settings = cx.new(|cx| {
                SettingsService::new(
                    SettingsLocations {
                        settings_directory: Ok(tree.0.join("settings")),
                        local_app_data: Ok(tree.0.join("FAKE-local")),
                    },
                    cx,
                )
            });
            let workspace = cx.new(|_| Workspace::default());
            let supply = cx.new(|cx| {
                KnowledgeSupply::with_backend(
                    settings.clone(),
                    workspace.clone(),
                    Arc::new(queries.clone()),
                    cx,
                )
            });
            (settings, workspace, supply)
        });
        let supply_view = supply.clone();
        let created_status = Rc::new(RefCell::new(None));
        let status_slot = created_status.clone();
        // T074 r2 decision 1 / acceptance 10: the actual registry owns creation
        // and the actual Shell is the only root that renders the status item.
        let prepared = PreparedLayout::prepare(None, &[Rect::new(0., 0., 1920., 1080.)]).unwrap();
        let window = app.open_window(size(px(1500.), px(700.)), move |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            let status_appearance = appearance.clone();
            let mut registry = Registry::default();
            let slot = status_slot.clone();
            registry
                .add_status(StatusItem::new("knowledge", move |_, cx| {
                    let status =
                        cx.new(|cx| KnowledgeStatus::new(supply_view, status_appearance, cx));
                    assert!(slot.borrow_mut().replace(status.clone()).is_none());
                    status
                }))
                .unwrap();
            assert!(status_slot.borrow().is_none()); // registration itself has no IO/creation
            Shell::new(registry, appearance, prepared, window, cx)
        });
        let shell = window.root(&mut app).unwrap();
        let status = created_status.borrow_mut().take().unwrap();
        let cx = VisualTestContext::from_window(window.into(), &app);
        let mut t = Self {
            cx,
            shell,
            settings,
            workspace,
            supply,
            status,
            queries,
            tree,
        };
        t.cx.update(|window, _| window.activate_window()); // TestPlatform only
        t.draw();
        t
    }
    fn draw(&mut self) {
        self.cx.run_until_parked();
        // Drive the window without notifying or rendering the item directly.
        // Changed-text assertions below must fail if the observation wiring stops
        // requesting a fresh render; tests must not repair that notification.
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
        self.cx.run_until_parked();
        self.cx.update(|_, cx| {
            let frame = self.shell.read(cx).frame();
            let bar = frame.status.expect("Shell must paint its status bar");
            let status = self.status.read(cx);
            assert!(
                status.painted.is_some(),
                "registered status must render through Shell"
            );
            let bounds = status.bounds.get().expect("status layout probe must paint");
            // These are the test platform's own paint records, not native window reads.
            assert!(f32::from(bounds.top()) >= bar.y);
            assert!(f32::from(bounds.bottom()) <= bar.y + bar.height);
        });
    }
    fn paint(&mut self) -> KnowledgePresentation {
        self.cx
            .update(|_, cx| self.status.read(cx).painted.clone().unwrap())
    }
    fn command(&mut self, command: SettingsCommand) {
        let receipt = self
            .cx
            .update(|_, cx| self.settings.read(cx).submit(command));
        drop(receipt); // service owns the queued operation
        self.draw();
    }
    fn path(&mut self, name: &str) {
        self.command(SettingsCommand::Set(
            SettingKey::Hilbench,
            Some(SettingValue::Path(
                self.tree.0.join(name).to_str().unwrap().into(),
            )),
        ));
    }
    fn project(&mut self) {
        self.cx.update(|_, cx| {
            let project = cx.new(|cx| Project::new(self.tree.0.clone(), cx));
            self.workspace
                .update(cx, |w, cx| w.set_project(Some(project), cx));
        });
        self.draw();
    }
    fn succeed(&mut self, surrogate: bool) {
        for _ in 0..3 {
            self.queries.succeed(surrogate);
            self.draw();
        }
    }
    fn key(&mut self, key: &str) {
        self.cx.simulate_keystrokes(key);
        self.draw();
    }
    fn focus_reload(&mut self) {
        self.cx.update(|window, cx| {
            let focus = self.status.read(cx).reload_focus.clone();
            window.focus(&focus, cx);
        });
        self.draw();
    }
}

#[test]
fn shell_registered_status_tracks_project_path_and_keyboard_reload() {
    let mut t = Test::new();
    assert_eq!(t.paint().icon, Icon::Minus);
    assert!(t.paint().summary.contains("없음 (프로젝트 없음)"));
    assert!(t.queries.calls().is_empty()); // decision 7: creation has no queries
    t.project();
    assert_eq!(t.paint().icon, Icon::Warning);
    assert!(t.paint().summary.contains("설정 경로 확인 중"));
    t.command(SettingsCommand::Reload);
    assert!(t.paint().summary.contains("사용 불가"));
    assert!(t.paint().details.contains("설정 경로:"));
    assert!(t.queries.calls().is_empty()); // decision 2
    t.path("FAKE-a.exe");
    assert_eq!(t.paint().icon, Icon::Info);
    assert!(t.paint().summary.contains("조회 중"));
    assert!(t.paint().details.contains("조회 시작 시각:"));
    assert!(t.paint().details.contains("FAKE-a.exe"));
    assert!(t.paint().details.contains("타임아웃 없음"));
    t.succeed(true);
    let paint = t.paint();
    assert!(paint.summary.contains("불러옴 (명령 4개)"));
    assert!(paint.summary.contains("대역 fake-query-complete"));
    assert!(paint.summary.contains("연동 미검증")); // P-3
    assert!(paint.details.contains("기본 설치 위치: 아니오"));
    for name in ["runner", "catalog", "KB"] {
        assert!(paint.details.contains(&format!("{name} 판: 제공 안 됨")));
    }
    assert!(
        paint
            .details
            .contains("프로필: 사용 불가(설치본에 프로필 기능 없음)")
    ); // ADR 0013
    t.focus_reload();
    t.key("enter");
    assert!(t.paint().summary.contains("다시 불러오는 중"));
    assert!(t.paint().summary.contains("대역 fake-query-complete"));
    assert_eq!(t.queries.calls().len(), 4);
    t.key("space");
    assert_eq!(t.queries.calls().len(), 4); // keyboard cannot resubmit a flight
    t.queries.respond(b"FAKE broken response");
    t.draw();
    assert_eq!(t.paint().icon, Icon::Error);
    assert!(t.paint().summary.contains("실패 (capabilities)"));
    assert!(t.paint().details.contains("FAKE broken response"));
    assert!(t.paint().details.contains("FAKE diagnostic stderr"));
    assert!(!t.paint().summary.contains("대역"));
    t.key("space");
    t.succeed(false);
    assert!(t.paint().summary.contains("연동 미검증"));
    assert!(!t.paint().summary.contains("대역")); // absence never becomes 'real installation'
    t.path("FAKE-b.exe");
    assert!(t.paint().summary.contains("조회 중"));
    assert!(t.paint().details.contains("FAKE-b.exe"));
    t.succeed(false);
    t.path("FAKE-missing.exe");
    assert!(t.paint().summary.contains("사용 불가"));
    assert!(!t.paint().reload_enabled);
    t.focus_reload();
    let calls = t.queries.calls().len();
    t.key("enter");
    assert_eq!(t.queries.calls().len(), calls);
}

#[test]
fn details_open_scroll_and_close_by_keyboard_while_query_keeps_running() {
    let mut t = Test::new();
    t.command(SettingsCommand::Reload);
    t.path("FAKE-a.exe");
    t.project();
    t.cx.update(|window, cx| {
        let focus = t.status.read(cx).details_focus.clone();
        window.focus(&focus, cx);
    });
    t.draw();
    t.key("enter");
    assert!(t.cx.update(|_, cx| t.status.read(cx).open));
    t.key("down");
    t.key("pagedown");
    t.key("escape");
    assert!(!t.cx.update(|_, cx| t.status.read(cx).open));
    assert_eq!(t.queries.calls().len(), 1);
    t.succeed(true);
    assert!(t.paint().summary.contains("불러옴"));
    assert!(t.cx.update(|_, cx| t.supply.read(cx).snapshot().loaded.is_some()));
}
