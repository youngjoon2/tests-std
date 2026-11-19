// Fatal assertions and fixture failures are intentional in headless tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use gpui::{Focusable, TestAppContext, VisualTestContext, size};
use hbs_project::{
    knowledge::{
        CardFailure, CardFuture, CardQuery, KnowledgeBackend, KnowledgeQuery, KnowledgeSource,
        QueryFuture,
    },
    selection::{Presence, SelectionTarget},
    service::{DocumentCommand, Project},
    settings::{SettingKey, SettingValue, SettingsCommand, SettingsLocations, SettingsService},
};
use hbs_shell::{Panel, PreparedLayout, Rect, Region, Registry, Shell};
#[path = "../fixtures/sample.rs"]
mod sample;
// Existing process-free barrier; every exported fixture member is used below.
#[path = "../../hbs_project/fixtures/cards.rs"]
mod backend;
mod paint;

struct Test {
    cx: VisualTestContext,
    panel: Entity<CommandPanel>,
    workspace: Entity<Workspace>,
    settings: Entity<SettingsService>,
    supply: Entity<KnowledgeSupply>,
    queries: backend::Queries,
    tree: backend::Sandbox,
}
impl Test {
    fn new() -> Self {
        Self::with_app(TestAppContext::single())
    }
    fn with_app(mut app: TestAppContext) -> Self {
        let tree = backend::Sandbox::default();
        std::fs::write(tree.0.join("FAKE.csv"), sample::CSV).unwrap();
        std::fs::write(tree.0.join("FAKE-other.csv"), sample::CSV).unwrap();
        let queries = backend::Queries::default();
        let (workspace, settings, supply) = app.update(|cx| {
            hbs_shell::install_keymap(cx);
            hbs_ui::install_text_input_keymap(cx).unwrap();
            let workspace = cx.new(|_| Workspace::default());
            let settings = cx.new(|cx| {
                SettingsService::new(
                    SettingsLocations {
                        settings_directory: Ok(tree.0.join("settings")),
                        local_app_data: Ok(tree.0.join("FAKE-local")),
                    },
                    cx,
                )
            });
            let supply = cx.new(|cx| {
                KnowledgeSupply::with_backend(
                    settings.clone(),
                    workspace.clone(),
                    Arc::new(queries.clone()),
                    cx,
                )
            });
            (workspace, settings, supply)
        });
        let slot = Rc::new(RefCell::new(None));
        let slot_factory = slot.clone();
        let work = workspace.clone();
        let supplied = supply.clone();
        let prepared = PreparedLayout::prepare(None, &[Rect::new(0., 0., 1600., 1000.)]).unwrap();
        let window = app.open_window(size(px(1300.), px(850.)), move |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            let panel_appearance = appearance.clone();
            let mut registry = Registry::default();
            registry
                .add_panel(Panel::new(
                    "command",
                    "명령 설명",
                    Region::Right,
                    move |window, cx| {
                        let panel = create(work, supplied, panel_appearance, window, cx);
                        *slot_factory.borrow_mut() = Some(panel.clone());
                        panel
                    },
                ))
                .unwrap();
            Shell::new(registry, appearance, prepared, window, cx)
        });
        let panel = slot.borrow_mut().take().unwrap();
        let cx = VisualTestContext::from_window(window.into(), &app);
        let mut test = Self {
            cx,
            panel,
            workspace,
            settings,
            supply,
            queries,
            tree,
        };
        test.cx.update(|window, _| window.activate_window()); // GPUI TestPlatform only.
        test.draw();
        test
    }
    fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
        self.cx.run_until_parked();
    }
    fn open(&mut self, name: &str) {
        let path = self.tree.0.join(name);
        self.cx.update(|_, cx| {
            self.workspace
                .update(cx, |w, cx| w.open_path(path, cx))
                .detach()
        });
        self.draw();
        self.cx
            .update(|_, cx| assert!(self.workspace.read(cx).open_error().is_none()));
    }
    fn begin(&mut self) {
        self.cx.update(|_, cx| {
            drop(self.settings.read(cx).submit(SettingsCommand::Reload));
        });
        self.draw();
        let path = self.tree.0.join("FAKE-a.exe");
        self.cx.update(|_, cx| {
            drop(self.settings.read(cx).submit(SettingsCommand::Set(
                SettingKey::Hilbench,
                Some(SettingValue::Path(path.to_str().unwrap().into())),
            )));
        });
        self.draw();
        self.open("FAKE.csv");
    }
    fn loaded(&mut self, catalog: &[u8]) {
        for bytes in [sample::CAPABILITIES, catalog, sample::STATUS] {
            self.respond(bytes);
        }
        self.cx.update(|_, cx| {
            assert_eq!(
                self.supply.read(cx).snapshot().state,
                KnowledgeState::Loaded
            )
        });
    }
    fn ready(&mut self) {
        self.begin();
        self.loaded(sample::CATALOG);
    }
    fn respond(&mut self, bytes: &[u8]) {
        self.queries.respond(bytes);
        self.draw();
    }
    fn select(&mut self, index: usize) {
        self.cx.update(|_, cx| {
            let w = self.workspace.read(cx);
            let doc = w.visible().unwrap().read(cx).snapshot().clone();
            let selected = w.project().unwrap().read(cx).selection().clone();
            selected.update(cx, |s, cx| {
                s.select(
                    doc.stamp,
                    doc.document.clone(),
                    SelectionTarget::Row(doc.document.rows()[index].id),
                    cx,
                )
            });
        });
        self.draw();
    }
    fn target(&mut self, target: Option<SelectionTarget>) {
        self.cx.update(|_, cx| {
            let w = self.workspace.read(cx);
            let doc = w.visible().unwrap().read(cx).snapshot().clone();
            w.project()
                .unwrap()
                .read(cx)
                .selection()
                .clone()
                .update(cx, |s, cx| {
                    if let Some(target) = target {
                        s.select(doc.stamp, doc.document, target, cx);
                    } else {
                        s.clear(cx);
                    }
                });
        });
        self.draw();
    }
    fn commands(&mut self) -> String {
        self.text(false)
    }
    fn body(&mut self) -> String {
        self.text(true)
    }
    fn text(&mut self, body: bool) -> String {
        self.cx.update(|_, cx| {
            let panel = self.panel.read(cx);
            let rows = if body {
                &panel.body_rows
            } else {
                &panel.command_rows
            }
            .borrow();
            rows.iter()
                .map(|r| format!("{}{}", r.text, r.beside.as_ref().map_or("", |s| s.as_ref())))
                .collect::<Vec<_>>()
                .join("\n")
        })
    }
    fn status(&mut self) -> String {
        self.cx
            .update(|_, cx| self.panel.read(cx).card_status.to_string())
    }
    fn card_calls(&self) -> usize {
        self.queries
            .calls()
            .iter()
            .filter(|c| matches!(c.kind, backend::CallKind::Card(_)))
            .count()
    }
    fn key(&mut self, key: &str) {
        self.cx.simulate_keystrokes(key);
        self.draw();
    }
    fn focus_retry(&mut self) {
        self.cx.update(|window, cx| {
            let focus = self.panel.read(cx).retry_focus.clone();
            window.focus(&focus, cx);
        });
        self.draw();
    }
}

#[test]
fn selection_catalog_states_and_non_row_guidance() {
    let mut t = Test::new();
    assert!(t.commands().contains("명령 지식 없음 (프로젝트 없음)"));
    t.open("FAKE.csv");
    t.select(0);
    assert!(t.status().contains("사용 불가"));
    assert_eq!(t.card_calls(), 0);
    t.target(None);
    t.begin();
    t.loaded(sample::CATALOG);
    t.select(6);
    assert!(t.status().contains("이 명령 지식에 없음"));
    assert!(
        t.status()
            .contains("설치본이 그 명령을 모른다는 뜻은 아닙니다")
    );
    t.select(5);
    let names = t.commands();
    assert!(
        names.contains("FakeOne")
            && names.contains("FakeTwo")
            && names.contains("일치한 alias: FakeAmbiguous")
    );
    assert!(t.status().contains("모호"));
    t.select(7);
    assert!(t.status().contains("명령 칸을 읽지 못함: 빈 입력"));
    for target in [
        Some(SelectionTarget::TestCase(1)),
        Some(SelectionTarget::Slot(hbs_doc::SlotKey {
            tc: 1,
            sequence: 1,
        })),
        None,
    ] {
        t.target(target);
        assert_eq!(t.status(), presentation::SELECT_ROW);
    }
    assert_eq!(t.card_calls(), 0);
}

#[test]
fn unique_alias_fields_raw_params_and_p11_evidence() {
    let mut t = Test::new();
    t.ready();
    t.select(0);
    assert!(t.status().contains("조회 중"));
    let rows = t.commands();
    for value in [
        "FakeComplete",
        "일치한 alias: FakeAlias",
        "FakeKey",
        "Extra = 0",
        "한글",
        "FAKE-role",
        "FAKE-family",
        "FAKE-context",
        "FAKE-effect",
        "Action",
        "직접 대기",
        "지속 자원 시작",
        "수신 구간",
        "HC-226",
        "HC-227",
        "HC-228",
        "HC-229",
        "HC-230",
        "HC-188",
        "프로필: 사용 불가(설치본에 프로필 기능 없음)",
        "명령의 출처 (기본·플러그인): 사용 불가",
        "FAKE-a.exe",
    ] {
        assert!(rows.contains(value), "missing {value}: {rows}");
    }
    assert!(!rows.contains("허용되지"));
    let calls = t.queries.calls();
    assert_eq!(
        calls.last().unwrap().kind,
        backend::CallKind::Card("cmd:FakeComplete".into())
    );
    assert_eq!(
        calls.last().unwrap().source.executable.file_name().unwrap(),
        "FAKE-a.exe"
    );
    t.respond(sample::COMPLETE.as_bytes());
    assert!(t.status().contains("받음"));
    assert!(!t.commands().contains("조회 준비 중"));
    let body = t.body();
    for value in [
        "요청 id: cmd:FakeComplete",
        "응답 id: cmd:FakeReplyDifferent",
        "FAKE-source:1",
        presentation::COMPLETE,
        "HC-162",
        "HC-203",
    ] {
        assert!(body.contains(value), "{value}");
    }
    t.cx.update(|_, cx| {
        let rows = t.panel.read(cx).body_rows.borrow();
        assert_eq!(
            rows.iter()
                .filter(|r| r.content)
                .map(|r| r.text.as_ref())
                .collect::<String>(),
            "가짜 첫 줄\r\n둘째 줄\n끝\r"
        );
        assert_eq!(rows.iter().filter(|r| r.content).count(), 3);
    });
    for _ in 0..3 {
        t.draw();
    }
    assert_eq!(t.card_calls(), 1);
    t.target(None);
    t.select(0);
    assert_eq!(t.card_calls(), 1); // Same knowledge cache; no new backend request.
}

#[test]
fn partial_tokens_remain_raw_and_never_continue() {
    let mut t = Test::new();
    t.ready();
    for (index, bytes, token) in [
        (1, sample::OFFSET, "{ \"fake\":1.00, \"raw\":\"\\u0061\" }"),
        (2, sample::PART, "[\"FAKE-part\", 7.00]"),
    ] {
        t.select(index);
        t.respond(bytes);
        assert!(t.body().contains(presentation::PARTIAL));
        assert!(t.body().contains(token));
        t.draw();
        assert_eq!(t.card_calls(), index);
    }
    // Exercise contact fixture alternatives independently; both token spellings
    // must survive even when the body or id is absent/present differently.
    for bytes in [backend::NEXT_OFFSET, backend::NEXT_PART, backend::COMPLETE] {
        assert!(
            CardQuery::for_command("Fake")
                .decode(bytes.to_vec(), Vec::new(), Some(0))
                .is_ok()
        );
    }
}

#[test]
fn failure_only_retries_on_user_activation_and_reports_rejection() {
    let mut t = Test::new();
    t.ready();
    t.select(3);
    t.respond(sample::ERROR);
    assert!(t.status().contains("실패"));
    assert!(t.body().contains("FAKE-error") && t.body().contains("FAKE failure"));
    assert!(t.body().contains("stdout 원문") && t.body().contains("stderr 원문"));
    t.draw();
    t.draw();
    assert_eq!(t.card_calls(), 1);
    t.focus_retry();
    t.key("enter");
    assert_eq!(t.card_calls(), 2);
    assert!(t.status().contains("조회 중"));
    t.key("tab");
    t.cx.update(|window, cx| {
        assert!(
            t.panel
                .read(cx)
                .region
                .focus_handle()
                .contains_focused(window, cx)
        )
    });
    t.cx.update(|_, cx| t.panel.update(cx, |p, cx| p.retry(cx)));
    t.draw();
    t.cx.update(|_, cx| assert!(t.panel.read(cx).retry_message.contains("접수 안 됨")));
    assert_eq!(t.card_calls(), 2);
    t.respond(backend::ERROR);
    assert!(t.body().contains("FAKE-unknown-code"));
    t.focus_retry();
    t.key("space");
    assert_eq!(t.card_calls(), 3);
    t.respond(sample::COMPLETE.as_bytes());
}

#[test]
fn reload_marks_old_card_stale_and_requests_new_generation_once() {
    let mut t = Test::new();
    t.ready();
    t.select(0);
    t.respond(sample::COMPLETE.as_bytes());
    t.cx.update(|_, cx| t.supply.update(cx, |s, cx| s.reload(cx)).unwrap());
    t.draw();
    assert!(t.status().contains("낡음"));
    assert!(t.body().contains("가짜 첫 줄"));
    t.select(1);
    assert!(t.status().contains("사용 불가: 지식을 다시 불러오는 중"));
    assert!(t.body().is_empty());
    t.loaded(sample::CATALOG);
    assert!(t.status().contains("조회 중"));
    assert_eq!(t.card_calls(), 2);
    t.respond(sample::PART);
    assert!(!t.status().contains("낡음"));
    assert!(t.body().contains("FAKE part"));
    assert!(!t.body().contains("가짜 첫 줄"));
}

#[test]
fn late_card_does_not_replace_new_selection_or_empty_selection() {
    let mut t = Test::new();
    t.ready();
    t.select(0);
    t.select(1);
    t.respond(sample::COMPLETE.as_bytes());
    assert_eq!(t.card_calls(), 2);
    assert!(!t.body().contains("가짜 첫 줄"));
    t.target(None);
    t.respond(sample::OFFSET);
    assert_eq!(t.status(), presentation::SELECT_ROW);
    assert!(!t.body().contains("FAKE offset"));
    t.select(1);
    assert!(t.body().contains("FAKE offset"));
    assert_eq!(t.card_calls(), 2);
}

#[test]
fn document_project_and_deleted_row_never_rebind_equal_row_ids() {
    let mut t = Test::new();
    t.ready();
    t.select(0);
    t.respond(sample::COMPLETE.as_bytes());
    t.open("FAKE-other.csv");
    assert!(t.status().contains("다른 문서"));
    assert!(t.body().is_empty());
    t.select(1);
    t.respond(sample::OFFSET);
    t.cx.update(|_, cx| {
        let document = t.workspace.read(cx).visible().unwrap().clone();
        let snapshot = document.read(cx).snapshot();
        let row = &snapshot.document.rows()[1];
        let span = row.span;
        drop(document.read(cx).submit(DocumentCommand::Edit {
            base: None,
            edits: vec![hbs_doc::Edit::Replace {
                span,
                text: String::new(),
            }],
        }));
    });
    t.draw();
    assert!(t.status().contains("없음"));
    t.cx.update(|_, cx| {
        let project = cx.new(|cx| Project::new(t.tree.0.clone(), cx));
        t.workspace
            .update(cx, |w, cx| w.set_project(Some(project), cx));
    });
    t.draw();
    assert_eq!(t.status(), presentation::SELECT_ROW);
    assert!(t.body().is_empty());
    t.loaded(sample::CATALOG);
}

#[test]
fn empty_catalog_and_unavailable_failed_supply_stay_distinct() {
    let mut t = Test::new();
    // With no selected row, only the supply-state row distinguishes these states.
    assert_eq!(
        t.cx.update(|_, cx| t.panel.read(cx).command_rows.borrow()[0].text.clone()),
        "명령 지식 없음 (프로젝트 없음)"
    );
    t.begin();
    t.loaded(sample::EMPTY);
    assert_eq!(t.status(), presentation::SELECT_ROW);
    assert_eq!(
        t.cx.update(|_, cx| t.panel.read(cx).command_rows.borrow()[0].text.clone()),
        "빈 명령 지식 (불러옴, 명령 0개)"
    );
    assert!(!t.commands().contains("명령 지식 없음"));
    t.select(0);
    assert!(t.commands().contains("빈 명령 지식"));
    assert_eq!(t.card_calls(), 0);
    t.cx.update(|_, cx| t.supply.update(cx, |s, cx| s.reload(cx)).unwrap());
    t.draw();
    t.respond(b"{}");
    assert!(t.commands().contains("명령 지식 실패"));
    assert!(t.status().contains("불러온 지식 없음"));
    assert!(!t.commands().contains("빈 명령 지식"));
}

#[test]
fn ten_thousand_lines_construct_only_visible_rows_at_each_position() {
    let mut t = Test::new();
    t.ready();
    t.select(4);
    t.respond(&sample::long_card());
    let list = t.cx.update(|_, cx| t.panel.read(cx).body_list.clone());
    let count = t.cx.update(|_, cx| list.read(cx).count());
    assert!(count >= 10_000);
    for index in [0, count / 2, count - 1] {
        t.cx.update(|_, cx| list.update(cx, |l, cx| l.select(index, cx).unwrap()));
        t.draw();
        t.cx.update(|_, cx| {
            let frame = list.read(cx).frame();
            assert!(
                frame.constructed < 80,
                "{} rows constructed",
                frame.constructed
            );
            assert!(frame.constructed <= frame.painted.len() + 4);
            assert!(frame.painted.iter().any(|(i, _)| *i == index));
            assert!(list.read(cx).scrollbar_frame().is_some());
        });
    }
}

#[test]
fn tab_and_shift_tab_remain_in_panel_and_retry_is_keyboard_accessible() {
    let mut t = Test::new();
    t.ready();
    t.select(3);
    t.respond(sample::ERROR);
    t.focus_retry();
    for key in ["tab", "tab", "tab", "shift-tab", "shift-tab", "shift-tab"] {
        t.key(key);
        t.cx.update(|window, cx| {
            let panel = t.panel.read(cx);
            assert!(panel.region.focus_handle().contains_focused(window, cx));
        });
    }
    t.cx.update(|window, cx| {
        let focus = t.panel.read(cx).body_list.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
    });
    t.key("end");
    t.cx.update(|_, cx| {
        let list = t.panel.read(cx).body_list.read(cx);
        assert_eq!(list.selected(), Some(list.count() - 1));
    });
}

#[test]
fn absent_and_unverified_are_independent_and_wrong_presence_prevents_lookup() {
    let mut t = Test::new();
    t.ready();
    t.select(1);
    t.queries.fail(CardFailure::BackendUnsupported);
    t.draw();
    assert!(t.commands().contains("aliases: 제공 안 됨"));
    assert!(
        t.commands()
            .contains("분류 (제공 안 됨이면 미확정): 제공 안 됨")
    );
    assert!(t.body().contains("주입된 공급자에 카드 조회 구현 없음"));
    t.cx.update(|_, cx| {
        let w = t.workspace.read(cx);
        let document = w.visible().unwrap().read(cx).snapshot().clone();
        let mut selection = w
            .project()
            .unwrap()
            .read(cx)
            .selection()
            .read(cx)
            .selection()
            .unwrap()
            .clone();
        let mut supply = t.supply.read(cx).snapshot().clone();
        let mut loaded = (**supply.loaded.as_ref().unwrap()).clone();
        let mut known = hbs_catalog::Command::new("FakeOffset", hbs_catalog::Evidence::Confirmed);
        known.aliases = hbs_catalog::Knowledge::known(Vec::new());
        known.effect = hbs_catalog::Knowledge::known("".into());
        loaded.catalog = Arc::new(hbs_catalog::Catalog::new(
            loaded.catalog.versions().clone(),
            vec![known],
        ));
        supply.loaded = Some(Arc::new(loaded));
        let data = presentation::command_data(
            Some(document.clone()),
            Some(selection.clone()),
            supply.clone(),
        );
        assert!(
            data.rows
                .iter()
                .any(|r| r.text.contains("빈 목록 (0개) · 알려짐"))
        );
        assert!(
            data.rows
                .iter()
                .any(|r| r.text.contains("빈 문자열 (길이 0) · 알려짐"))
        );
        for presence in [Presence::Checking, Presence::Missing] {
            selection.presence = presence;
            let data = presentation::command_data(
                Some(document.clone()),
                Some(selection.clone()),
                supply.clone(),
            );
            assert!(data.input.is_none());
            assert!(!data.rows.iter().any(|r| r.text.contains("명령 이름:")));
        }
    });
    // The existing barrier catalog is also usable by this consumer.
    t.cx.update(|_, cx| t.supply.update(cx, |s, cx| s.reload(cx)).unwrap());
    t.draw();
    t.loaded(backend::CATALOG);
}

#[test]
fn malformed_command_and_unresolved_params_preserve_raw_input() {
    let mut t = Test::new();
    t.ready();
    let input = "TC#,Sequence,Command,Params,WindowTime,Description\n1,1, FakeComplete ,FakeKey=1,0,FAKE\n1,2,FakeComplete,FakeKey='raw';FakeKey=2,0,FAKE\n1,3,FakeComplete,broken,0,FAKE\n";
    std::fs::write(t.tree.0.join("FAKE-unresolved.csv"), input).unwrap();
    t.open("FAKE-unresolved.csv");
    t.select(0);
    assert!(t.status().contains("미확정 (둘레 공백)"));
    assert!(!t.status().contains("SurroundingWhitespace"));
    assert!(t.commands().contains(" FakeComplete "));
    assert_eq!(t.card_calls(), 0);
    t.select(1);
    assert!(t.commands().contains("Params 미확정: Params 작은따옴표"));
    assert!(t.commands().contains("Params 값 미확정: Params 작은따옴표"));
    assert!(t.commands().contains("FakeKey='raw';FakeKey=2"));
    t.respond(sample::COMPLETE.as_bytes());
    t.select(2);
    assert!(
        t.commands()
            .contains("Params 미확정: Params 쌍 형식 미확정")
    );
    assert!(
        t.commands()
            .contains("Params 값 미확정: Params 쌍 형식 미확정")
    );
    assert!(t.commands().contains("행 Params 원문: broken"));
    assert_eq!(t.card_calls(), 1);
}

#[test]
fn long_alias_collection_is_virtual_and_every_candidate_remains_reachable() {
    let mut t = Test::new();
    t.begin();
    let mut catalog = String::from("{\"schema\":\"FAKE\",\"tool\":\"FAKE\",\"commands\":[");
    for i in 0..1000 {
        if i > 0 {
            catalog.push(',');
        }
        catalog.push_str(&format!(
            "{{\"name\":\"FakeCandidate{i}\",\"aliases\":[\"FakeAlias\"]}}"
        ));
    }
    catalog.push_str("]}");
    t.loaded(catalog.as_bytes());
    t.select(0);
    assert!(t.status().contains("모호"));
    let text = t.commands();
    assert!(text.contains("FakeCandidate0") && text.contains("FakeCandidate999"));
    assert_eq!(t.card_calls(), 0);
    let list = t.cx.update(|_, cx| t.panel.read(cx).command_list.clone());
    let count = t.cx.update(|_, cx| list.read(cx).count());
    assert!(count >= 3000);
    for index in [0, count / 2, count - 1] {
        t.cx.update(|_, cx| list.update(cx, |l, cx| l.select(index, cx).unwrap()));
        t.draw();
        t.cx.update(|_, cx| {
            let frame = list.read(cx).frame();
            assert!(frame.constructed < 80);
            assert!(frame.painted.iter().any(|(i, _)| *i == index));
        });
    }
}

#[test]
fn card_unavailable_reason_and_stale_failure_retry_rejection_are_visible() {
    let mut t = Test::new();
    t.ready();
    t.select(3);
    t.respond(sample::ERROR);
    t.cx.update(|_, cx| t.supply.update(cx, |s, cx| s.reload(cx)).unwrap());
    t.draw();
    t.focus_retry();
    t.key("enter");
    t.cx.update(|_, cx| assert!(t.panel.read(cx).retry_message.contains("접수 안 됨")));
    assert_eq!(t.card_calls(), 1);
    // An explicit selection during supply reload is rejected by the model.
    t.cx.update(|_, cx| {
        t.supply
            .update(cx, |s, cx| s.request_card("FakeFailure", cx))
    });
    t.draw();
    assert!(t.status().contains("사용 불가: 지식을 다시 불러오는 중"));
    t.loaded(sample::CATALOG);
    t.respond(sample::COMPLETE.as_bytes());
}

#[test]
fn physical_body_lines_paint_without_false_ellipsis_and_keep_long_line_tooltip() {
    let paint = Arc::new(paint::TextPaint::default());
    let app =
        TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, paint.clone());
    let mut t = Test::with_app(app);
    t.ready();
    t.select(0);
    let long = "긴 본문 ".repeat(200);
    let reply = format!(
        "{{\"schema_version\":1,\"ok\":true,\"data\":{{\"id\":\"FAKE\",\"body\":\"가짜 CRLF\\r\\n가짜 LF\\n가짜 CR\\r\\r\\n\\n\\r{long}\\r\\n끝\"}}}}"
    );
    t.respond(reply.as_bytes());
    let (list, rows) = t.cx.update(|_, cx| {
        let panel = t.panel.read(cx);
        (panel.body_list.clone(), panel.body_rows.borrow().clone())
    });
    let content = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| r.content)
        .collect::<Vec<_>>();
    assert_eq!(
        content
            .iter()
            .map(|(_, r)| r.text.as_ref())
            .collect::<String>(),
        format!("가짜 CRLF\r\n가짜 LF\n가짜 CR\r\r\n\n\r{long}\r\n끝")
    );
    assert_eq!(
        content
            .iter()
            .map(|(_, r)| r.label_text())
            .collect::<Vec<_>>(),
        vec![
            "가짜 CRLF",
            "가짜 LF",
            "가짜 CR",
            "",
            "",
            "",
            long.as_str(),
            "끝"
        ]
    );
    // Exercise the real list callback and label kit at every physical row.
    for (index, _) in content {
        t.cx.update(|_, cx| list.update(cx, |l, cx| l.select(index, cx).unwrap()));
        t.draw();
        t.cx.update(|_, cx| {
            assert!(
                list.read(cx)
                    .frame()
                    .painted
                    .iter()
                    .any(|(i, _)| *i == index)
            );
        });
    }
    let painted = paint.painted();
    for short in ["가짜 CRLF", "가짜 LF", "가짜 CR", "끝"] {
        assert!(
            painted.iter().any(|s| s.as_ref() == short),
            "missing paint {short}: {painted:?}"
        );
        assert!(!painted.iter().any(|s| s.as_ref() == format!("{short}…")));
    }
    assert!(
        !painted.iter().any(|s| s.as_ref() == "…"),
        "empty physical rows must paint no ellipsis"
    );
    assert!(!painted.iter().any(|s| s.as_ref() == long));
    assert!(
        painted
            .iter()
            .any(|s| s.starts_with("긴 본문 ") && s.ends_with('…') && s.len() < long.len())
    );
    // TruncatedLabel's tooltip receives this complete, unelided line.
    assert!(
        rows.iter()
            .any(|r| r.label_text().as_ref() == long && r.text.as_ref() == format!("{long}\r\n"))
    );
}

#[test]
fn card_failures_use_readable_reasons_and_lossless_hex_excerpts() {
    let mut t = Test::new();
    t.ready();
    t.select(0);
    t.respond(sample::COMPLETE.as_bytes());
    let base =
        t.cx.update(|_, cx| t.panel.read(cx).result.as_ref().unwrap().clone());
    for (stdout, exit, kind, detail) in [
        (
            Vec::new(),
            0,
            "표준 출력이 비어 있음",
            "stdout 원문: 빈 문자열 (길이 0)",
        ),
        (
            vec![0x61, 0xff, 0x80],
            0,
            "응답이 UTF-8이 아님",
            "UTF-8 오류 시작 위치: 1 바이트",
        ),
        (b"{FAKE".to_vec(), 0, "JSON 문법 오류", "stdout 원문: {FAKE"),
        (
            br#"{"schema_version":1,"ok":true,"data":{"body":123}}"#.to_vec(),
            0,
            "응답 필드 형식 오류",
            "형식이 맞지 않는 응답 위치:",
        ),
        (
            sample::ERROR.to_vec(),
            0,
            "조회 도구가 실패를 응답함",
            "도구 오류 원문: FAKE failure\r\noriginal",
        ),
        (
            sample::COMPLETE.as_bytes().to_vec(),
            2,
            "응답과 종료 상태가 맞지 않음",
            "프로세스 종료 코드: 2",
        ),
    ] {
        let result = CardResult {
            request: base.request.clone(),
            requested_id: base.requested_id.clone(),
            outcome: CardQuery::for_command("FakeComplete").decode(
                stdout,
                vec![0xfe, 0x00, 0xab],
                Some(exit),
            ),
        };
        assert!(result.outcome.is_err());
        let rows = presentation::card_rows(&result);
        let text = rows
            .iter()
            .map(|r| r.text.as_ref())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains(&format!("카드 실패 종류: {kind}")), "{text}");
        assert!(text.contains(detail), "{text}");
        assert!(
            text.contains("stderr 원문: UTF-8 아님 · 원문 바이트 (16진수): FE 00 AB"),
            "{text}"
        );
        assert!(
            !text.contains("query failed:")
                && !text.contains("Some(")
                && !text.contains("Envelope {"),
            "{text}"
        );
        if kind == "응답이 UTF-8이 아님" {
            assert!(text.contains("stdout 원문: UTF-8 아님 · 원문 바이트 (16진수): 61 FF 80"));
        }
    }
}
