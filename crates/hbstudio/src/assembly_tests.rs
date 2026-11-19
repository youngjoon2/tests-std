// GPUI TestPlatform only: no native windows, actual user folders, or processes.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::assembly::Studio;
use gpui::{
    Bounds, Context, EntityInputHandler, Focusable, IntoElement, Modifiers, Render, TestAppContext,
    VisualTestContext, Window, div, point, prelude::*, px, size, solid_background,
};
use hbs_project::{
    knowledge::KnowledgeQuery,
    service::Project,
    settings::{SettingKey, SettingsFileState, SettingsProblem, SettingsTheme},
};
use hbs_shell::Region;
use hbs_ui::{
    InputTextStyle, TextInput, UiAppearance,
    theme::{Theme, ThemeMode, Token},
};
use hbs_view_settings::SettingsPanel;
use std::{fs, sync::Arc};

// Assembly uses Peer and knowledge; the shared fixture also has a model harness.
#[allow(dead_code)]
#[path = "../../hbs_project/fixtures/run_control.rs"]
mod run_fixture;
use connection_fixture::knowledge as fixture;
use run_fixture::connection as connection_fixture;

struct Test {
    main: WindowHandle<Shell>,
    workspace: Entity<Workspace>,
    queries: fixture::Queries,
    quit: Rc<Cell<usize>>,
    tree: fixture::Sandbox,
}

impl Test {
    async fn new(cx: &mut TestAppContext, text: Option<&str>, location_error: bool) -> Self {
        Self::with_tree(cx, fixture::Sandbox::default(), text, location_error).await
    }

    async fn with_tree(
        cx: &mut TestAppContext,
        tree: fixture::Sandbox,
        text: Option<&str>,
        location_error: bool,
    ) -> Self {
        Self::with_conversation(cx, tree, text, location_error, None).await
    }

    async fn with_conversation(
        cx: &mut TestAppContext,
        tree: fixture::Sandbox,
        text: Option<&str>,
        location_error: bool,
        conversation: Option<Arc<dyn hbs_project::conversation::ConversationBackend>>,
    ) -> Self {
        Self::with_backends(cx, tree, text, location_error, conversation, None).await
    }

    async fn with_backends(
        cx: &mut TestAppContext,
        tree: fixture::Sandbox,
        text: Option<&str>,
        location_error: bool,
        conversation: Option<Arc<dyn hbs_project::conversation::ConversationBackend>>,
        connection: Option<hbs_project::connection::BackendFactory>,
    ) -> Self {
        if let Some(text) = text {
            fs::create_dir(tree.0.join("settings")).unwrap();
            fs::write(tree.0.join("settings/settings.json"), text).unwrap();
        }
        let locations = SettingsLocations {
            settings_directory: if location_error {
                Err(SettingsProblem::location(
                    "FAKE settings location unavailable",
                ))
            } else {
                Ok(tree.0.join("settings"))
            },
            local_app_data: Ok(tree.0.join("FAKE-local")),
        };
        let workspace = cx.new(|_| Workspace::default());
        let queries = fixture::Queries::default();
        let backend = queries.clone();
        let quit = Rc::new(Cell::new(0));
        let quit_count = quit.clone();
        let startup = cx.update(|cx| {
            initialize(
                cx,
                async move { locations },
                workspace.clone(),
                move |settings, workspace, cx| {
                    KnowledgeSupply::with_backend(settings, workspace, Arc::new(backend), cx)
                },
                move |settings, workspace, knowledge, locations, cx| match connection {
                    Some(backend) => ConnectionService::with_backend(
                        settings, workspace, knowledge, locations, backend, cx,
                    ),
                    None => ConnectionService::new(settings, workspace, knowledge, locations, cx),
                },
                move |workspace, knowledge, locations, cx| match conversation {
                    Some(backend) => workspace.update(cx, |workspace, cx| {
                        workspace.conversation_with_backend(knowledge, locations, backend, cx)
                    }),
                    None => create_conversation(workspace, knowledge, locations, cx),
                },
                move |_| quit_count.set(quit_count.get() + 1),
            )
        });
        // Decision 2: the asynchronous settings load precedes any window.
        assert!(cx.windows().is_empty());
        let (main, _) = startup.await.unwrap();
        assert_eq!(cx.windows(), vec![main.into()]);
        assert!(
            queries.calls().is_empty(),
            "PF-5: startup must not query hilbench"
        );
        Self {
            main,
            workspace,
            queries,
            quit,
            tree,
        }
    }

    fn draw(&self, cx: &mut TestAppContext) {
        cx.run_until_parked();
        // WindowHandle<Shell>::update leases the root entity; a draw must
        // instead enter through the window-only TestPlatform context.
        let mut visual = VisualTestContext::from_window(self.main.into(), cx);
        visual.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }

    fn write(&self, text: &str) {
        fs::create_dir_all(self.tree.0.join("settings")).unwrap();
        fs::write(self.tree.0.join("settings/settings.json"), text).unwrap();
    }

    fn open_settings(&self, cx: &mut TestAppContext) -> WindowHandle<SettingsPanel> {
        self.main
            .update(cx, |_, window, _| window.activate_window())
            .unwrap();
        self.draw(cx);
        let mut visual = VisualTestContext::from_window(self.main.into(), cx);
        visual.simulate_keystrokes("ctrl-,");
        cx.run_until_parked();
        let handle = cx.read(|cx| cx.global::<Studio>().settings_window.unwrap());
        let mut settings = VisualTestContext::from_window(handle.into(), cx);
        settings.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
        handle
    }

    fn assert_appearance(&self, cx: &mut TestAppContext, mode: ThemeMode, font: i32) {
        cx.read(|cx| {
            let appearance = cx
                .global::<Studio>()
                .views
                .appearance
                .as_ref()
                .unwrap()
                .read(cx);
            assert_eq!(appearance.mode(), mode);
            assert_eq!(appearance.snapshot().metrics.ui_font_size(), font as f32);
        });
    }

    fn assert_main_paint(&self, cx: &mut TestAppContext, theme: Theme, font: f32) {
        self.main
            .update(cx, |shell, window, _| {
                // Shell status height is 2rem (interface 4), directly recording the
                // loaded UI font in the first submitted layout, before user input.
                assert_eq!(shell.frame().status.unwrap().height, font * 2.);
                assert!(window.painted_quads().iter().any(|quad| {
                    quad.background == solid_background(theme.color(Token::StatusBarBackground))
                }));
            })
            .unwrap();
    }

    fn assert_registered_panel_paint(&self, cx: &mut TestAppContext, theme: Theme, font: f32) {
        let mut visual = VisualTestContext::from_window(self.main.into(), cx);
        visual.simulate_resize(size(px(1920.), px(1080.)));
        self.main
            .update(cx, |_, window, _| window.activate_window())
            .unwrap();
        self.draw(cx);
        // T103 acceptance 2: observe the actual registered views through Shell.
        // Button labels have a one-em line box; their buttons are two rem tall.
        assert_button_paint(&mut visual, "explorer-button-5-label", theme, font);
        assert_button_paint(&mut visual, "knowledge-details-label", theme, font);
        for selector in ["explorer-button-5-icon", "knowledge-details-icon"] {
            assert_eq!(
                visual.debug_bounds(selector).unwrap().size,
                size(px(font), px(font))
            );
        }
        self.main
            .update(cx, |shell, window, _| {
                let left = shell.frame().regions[Region::Left.index()].unwrap();
                let bounds = Bounds::new(
                    point(px(left.x), px(left.y)),
                    size(px(left.width), px(left.height)),
                )
                .scale(window.scale_factor());
                assert!(
                    window.painted_quads().iter().any(|quad| {
                        quad.bounds == bounds
                            && quad.background
                                == solid_background(theme.color(Token::PanelBackground))
                    }),
                    "explorer must paint its own current panel background"
                );
            })
            .unwrap();
        // Bottom now has its own tab bar. Locate Center through the shell's
        // submitted region, not the kit's shared tab-bar diagnostic name.
        let center = self
            .main
            .read_with(cx, |shell, _| {
                shell.frame().regions[Region::Center.index()].unwrap()
            })
            .unwrap();
        let tabs = Bounds::new(
            point(px(center.x), px(center.y)),
            size(px(center.width), px(font * 2.)),
        );
        // A page arrow is at most two rem wide. This point enters a tab with or
        // without overflow; Home/Right/End then select the intended panel.
        visual.simulate_click(
            point(tabs.left() + px(font * 3.), tabs.center().y),
            Modifiers::none(),
        );
        for (key, panel, selector) in [
            ("home", "source", "source-button-0-label"),
            ("right", "slot", "slot-fold-label"),
            ("end", "diagram", "diagram-details-label"),
        ] {
            visual.simulate_keystrokes(key);
            self.draw(cx);
            assert_button_paint(&mut visual, selector, theme, font);
            self.main
                .update(cx, |shell, window, cx| {
                    let frame = shell.frame();
                    assert_eq!(
                        frame.active_panels[Region::Center.index()].as_deref(),
                        Some(panel)
                    );
                    let center = frame.regions[Region::Center.index()].unwrap();
                    let body = Bounds::new(
                        point(px(center.x), px(center.y + font * 2.)),
                        size(px(center.width), px(center.height - font * 2.)),
                    )
                    .scale(window.scale_factor());
                    assert!(
                        window.painted_quads().iter().any(|quad| {
                            quad.bounds == body
                                && quad.background
                                    == solid_background(theme.color(Token::EditorBackground))
                        }),
                        "{panel} must paint its own current editor background"
                    );
                    let views = &cx.global::<Studio>().views;
                    match panel {
                        "source" => assert!(
                            !views
                                .source
                                .as_ref()
                                .unwrap()
                                .read(cx)
                                .painted_lines()
                                .is_empty()
                        ),
                        "slot" => {
                            let rows = views.slot.as_ref().unwrap().read(cx).frame().rows;
                            assert!(!rows.is_empty());
                        }
                        "diagram" => {
                            let rows = views.diagram.as_ref().unwrap().read(cx).frame().rows;
                            assert!(!rows.is_empty());
                            assert!(
                                rows.iter()
                                    .all(|row| row.bounds.size.height == px(font * 2.))
                            );
                        }
                        _ => unreachable!("fixed test panels"),
                    }
                })
                .unwrap();
        }
    }

    fn status(&self, cx: &TestAppContext) -> String {
        cx.read(|cx| {
            cx.global::<Studio>()
                .views
                .settings
                .as_ref()
                .unwrap()
                .read(cx)
                .text()
                .into()
        })
    }

    fn knowledge_summary(&self, cx: &TestAppContext) -> String {
        cx.read(|cx| {
            cx.global::<Studio>()
                .views
                .knowledge
                .as_ref()
                .unwrap()
                .read(cx)
                .presentation()
                .summary
                .to_string()
        })
    }
}

fn assert_button_paint(
    visual: &mut VisualTestContext,
    selector: &'static str,
    theme: Theme,
    font: f32,
) {
    let label = visual.debug_bounds(selector).expect(selector);
    assert_eq!(
        label.size.height,
        px(font),
        "{selector}: rendered label font"
    );
    visual.update(|window, _| {
        let center = label.scale(window.scale_factor()).center();
        assert!(
            window.painted_quads().iter().any(|quad| {
                quad.bounds.left() <= center.x
                    && center.x <= quad.bounds.right()
                    && quad.bounds.top() <= center.y
                    && center.y <= quad.bounds.bottom()
                    && quad.bounds.size.height == px(font * 2.).scale(window.scale_factor())
                    && quad.background == solid_background(theme.color(Token::ElementBackground))
            }),
            "{selector}: rendered button must use the current font and theme"
        );
    });
}

#[gpui::test]
async fn startup_loads_dark_twenty_before_the_first_main_paint(cx: &mut TestAppContext) {
    let test = Test::new(cx, Some(r#"{"theme":"dark","ui_font_size":20}"#), false).await;
    // Acceptance 1: snapshot already has disk values when the window is returned.
    test.assert_appearance(cx, ThemeMode::Dark, 20);
    cx.read(|cx| {
        assert_eq!(
            cx.global::<Studio>().settings.read(cx).snapshot().file,
            SettingsFileState::Ready
        );
    });
    test.draw(cx);
    test.assert_main_paint(cx, Theme::Dark, 20.);
    assert!(!test.status(cx).contains("읽는 중"));
    assert!(test.knowledge_summary(cx).contains("프로젝트 없음"));
}

#[gpui::test]
async fn startup_without_settings_uses_defaults_without_creating_a_file(cx: &mut TestAppContext) {
    let test = Test::new(cx, None, false).await;
    test.assert_appearance(cx, ThemeMode::System, 16);
    cx.read(|cx| {
        assert_eq!(
            cx.global::<Studio>().settings.read(cx).snapshot().file,
            SettingsFileState::Missing
        );
    });
    test.draw(cx);
    assert!(!test.tree.0.join("settings/settings.json").exists());
    // T103 fix-r2 / acceptance 1: disclose defaults in the registered status item.
    assert_eq!(test.status(cx), "설정 파일 없음 · 기본값 사용");
}

#[gpui::test]
async fn startup_broken_settings_keeps_cause_and_defaults(cx: &mut TestAppContext) {
    let test = Test::new(cx, Some("{ FAKE broken JSON"), false).await;
    test.assert_appearance(cx, ThemeMode::System, 16);
    test.draw(cx);
    let description = cx.read(|cx| {
        let snapshot = cx.global::<Studio>().settings.read(cx).snapshot();
        let SettingsFileState::Broken(problem) = &snapshot.file else {
            panic!("broken settings")
        };
        problem.description()
    });
    assert!(test.status(cx).contains("기본값으로 그림"));
    assert!(test.status(cx).contains(&description));
    assert_eq!(
        fs::read_to_string(test.tree.0.join("settings/settings.json")).unwrap(),
        "{ FAKE broken JSON"
    );
}

#[gpui::test]
async fn startup_location_error_keeps_cause_and_defaults(cx: &mut TestAppContext) {
    let test = Test::new(cx, None, true).await;
    test.assert_appearance(cx, ThemeMode::System, 16);
    test.draw(cx);
    assert!(
        test.status(cx)
            .contains("FAKE settings location unavailable")
    );
    assert!(test.status(cx).contains("위치를 알 수 없음"));
    // T103 fix-r2: the location cause and actual default use must both survive.
    assert!(test.status(cx).contains("기본값 사용"));
    assert!(cx.read(|cx| matches!(
        cx.global::<Studio>().settings.read(cx).snapshot().file,
        SettingsFileState::LocationUnavailable(_)
    )));
}

#[gpui::test]
async fn settings_shortcut_reloads_each_open_and_focuses_one_window(cx: &mut TestAppContext) {
    let test = Test::new(cx, Some(r#"{"theme":"dark","ui_font_size":20}"#), false).await;
    test.write(r#"{"theme":"light","ui_font_size":18}"#);
    let first = test.open_settings(cx);
    test.assert_appearance(cx, ThemeMode::Light, 18); // open Reload
    assert_eq!(cx.windows().len(), 2);
    first
        .update(cx, |panel, window, cx| {
            assert!(panel.focus_handle(cx).is_focused(window));
            assert!(window.is_window_active());
        })
        .unwrap();
    let mut settings = VisualTestContext::from_window(first.into(), cx);
    settings.simulate_keystrokes("tab");
    settings.update(|window, cx| window.draw(cx).clear(cx));
    first
        .update(cx, |panel, window, cx| {
            let region = panel.focus_handle(cx);
            assert!(region.contains_focused(window, cx));
            assert!(!region.is_focused(window), "Tab must enter a control");
        })
        .unwrap();
    // Decision 4: settings window has no Shell key context, so Ctrl+, is inert.
    test.write(r#"{"theme":"dark","ui_font_size":21}"#);
    settings.simulate_keystrokes("ctrl-,");
    cx.run_until_parked();
    test.assert_appearance(cx, ThemeMode::Light, 18);
    let second = test.open_settings(cx);
    assert_eq!(first, second);
    assert_eq!(cx.windows().len(), 2);
    test.assert_appearance(cx, ThemeMode::Dark, 21); // bring-forward Reload
    second
        .update(cx, |panel, window, cx| {
            assert!(panel.focus_handle(cx).is_focused(window))
        })
        .unwrap();
}

#[gpui::test]
async fn settings_keyboard_edits_update_both_windows_through_one_service(cx: &mut TestAppContext) {
    let test = Test::new(cx, Some(r#"{"theme":"dark","ui_font_size":20}"#), false).await;
    let path = test.tree.0.join("FAKE-appearance.csv");
    fs::write(&path, hbs_project::fixtures::PLAIN_TC).unwrap();
    test.workspace
        .update(cx, |workspace, cx| workspace.open_path(path, cx))
        .await
        .unwrap();
    test.assert_registered_panel_paint(cx, Theme::Dark, 20.);
    let handle = test.open_settings(cx);
    let mut settings = VisualTestContext::from_window(handle.into(), cx);
    // Search, three categories, then the theme menu. Open it and choose light.
    settings.simulate_keystrokes("tab tab tab tab tab enter");
    settings.update(|window, cx| window.draw(cx).clear(cx));
    settings.simulate_keystrokes("down enter");
    cx.run_until_parked();
    test.assert_appearance(cx, ThemeMode::Light, 20);
    // From the menu trigger: reset theme, UI number, UI minus, UI plus.
    settings.simulate_keystrokes("tab tab tab tab enter");
    cx.run_until_parked();
    test.assert_appearance(cx, ThemeMode::Light, 21);
    test.draw(cx);
    test.assert_main_paint(cx, Theme::Light, 21.);
    settings.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert!(window.painted_quads().iter().any(|quad| {
            quad.background == solid_background(Theme::Light.color(Token::PanelBackground))
        }));
    });
    cx.read(|cx| {
        let snapshot = cx.global::<Studio>().settings.read(cx).snapshot();
        assert_eq!(snapshot.theme(), SettingsTheme::Light);
        assert_eq!(snapshot.font(SettingKey::UiFont), 21);
    });
    assert!(
        fs::read_to_string(test.tree.0.join("settings/settings.json"))
            .unwrap()
            .contains("21")
    );
    test.assert_registered_panel_paint(cx, Theme::Light, 21.);
}

#[gpui::test]
async fn closing_settings_discards_unconfirmed_path_input(cx: &mut TestAppContext) {
    let test = Test::new(cx, Some("{}"), false).await;
    let handle = test.open_settings(cx);
    let original = fs::read(test.tree.0.join("settings/settings.json")).unwrap();
    let mut settings = VisualTestContext::from_window(handle.into(), cx);
    // Search, appearance, integration; choose integration, then pass the file
    // category to reach the first path TextInput in the new content.
    settings.simulate_keystrokes("tab tab tab enter");
    settings.update(|window, cx| window.draw(cx).clear(cx));
    // No Enter, Tab away, or explicit confirmation follows this edit.
    settings.simulate_keystrokes("tab tab");
    settings.simulate_input("C:\\FAKE-ONLY\\unconfirmed.exe");
    settings.update(|window, cx| window.draw(cx).clear(cx));
    handle
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();
    assert_eq!(
        fs::read(test.tree.0.join("settings/settings.json")).unwrap(),
        original
    );
    cx.read(|cx| {
        let snapshot = cx.global::<Studio>().settings.read(cx).snapshot();
        assert!(matches!(
            snapshot.item(SettingKey::Hilbench),
            hbs_project::settings::ItemState::Empty
        ));
    });
    assert_eq!(cx.windows(), vec![test.main.into()]);
    assert_eq!(test.quit.get(), 0);
}

#[gpui::test]
async fn settings_close_keeps_main_and_main_close_removes_settings(cx: &mut TestAppContext) {
    let test = Test::new(cx, Some("{}"), false).await;
    let first = test.open_settings(cx);
    first
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();
    assert_eq!(cx.windows(), vec![test.main.into()]);
    assert_eq!(test.quit.get(), 0);
    assert!(cx.read(|cx| cx.global::<Studio>().settings_window.is_none()));
    let reopened = test.open_settings(cx);
    assert_ne!(reopened, first);
    let mut main = VisualTestContext::from_window(test.main.into(), cx);
    assert!(
        main.simulate_close(),
        "clean main must pass existing CloseGuard"
    );
    test.main
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();
    assert!(cx.windows().is_empty());
    assert_eq!(test.quit.get(), 1);
    assert!(reopened.read_with(cx, |_, _| ()).is_err());
}

struct ImeHost {
    input: Entity<TextInput>,
}
impl Render for ImeHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .key_context("Shell")
            .child(self.input.clone())
    }
}

#[gpui::test]
async fn settings_shortcut_is_suppressed_by_a_real_composition_event(cx: &mut TestAppContext) {
    let _test = Test::new(cx, Some("{}"), false).await;
    // A kit field under Shell context isolates the app binding from unrelated
    // source editing setup while dispatching actual TestPlatform key events.
    let (host, visual) = cx.add_window_view(|window, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let input = cx.new(|cx| TextInput::new(appearance, InputTextStyle::Ui, 0, window, cx));
        window.activate_window();
        window.focus(&input.read(cx).focus_handle(cx), cx);
        ImeHost { input }
    });
    visual.run_until_parked();
    let input = host.read_with(visual, |host, _| host.input.clone());
    visual.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, "한", Some(1..1), window, cx)
        });
        window.draw(cx).clear(cx);
    });
    visual.simulate_keystrokes("ctrl-,");
    visual.run_until_parked();
    assert!(visual.read(|cx| cx.global::<Studio>().settings_window.is_none()));
    assert_eq!(
        input.read_with(visual, |input, _| input.composition().map(str::to_owned)),
        Some("한".into())
    );
    visual.update(|window, cx| {
        input.update(cx, |input, cx| input.unmark_text(window, cx));
        window.draw(cx).clear(cx);
    });
    visual.simulate_keystrokes("ctrl-,");
    visual.run_until_parked();
    assert!(visual.read(|cx| cx.global::<Studio>().settings_window.is_some()));
}

#[gpui::test]
async fn project_open_starts_injected_knowledge_and_updates_registered_status(
    cx: &mut TestAppContext,
) {
    let test = Test::new(cx, Some("{}"), false).await;
    let path = test
        .tree
        .0
        .join("FAKE-a.exe")
        .to_str()
        .unwrap()
        .replace('\\', "\\\\");
    test.write(&format!(r#"{{"hilbench_path":"{path}"}}"#));
    let operation = cx.update(|cx| {
        cx.global::<Studio>()
            .settings
            .read(cx)
            .submit(SettingsCommand::Reload)
    });
    operation.await.unwrap();
    assert!(test.queries.calls().is_empty());
    cx.update(|cx| {
        let project = cx.new(|cx| Project::new(test.tree.0.clone(), cx));
        test.workspace
            .update(cx, |workspace, cx| workspace.set_project(Some(project), cx));
    });
    test.draw(cx);
    assert_eq!(test.queries.calls().len(), 1);
    assert!(test.knowledge_summary(cx).contains("조회 중"));
    for expected in [
        KnowledgeQuery::Capabilities,
        KnowledgeQuery::Catalog,
        KnowledgeQuery::KbStatus,
    ] {
        assert_eq!(test.queries.calls().last().unwrap().1, expected);
        test.queries.succeed(true);
        test.draw(cx);
    }
    assert_eq!(test.queries.calls().len(), 3);
    let summary = test.knowledge_summary(cx);
    assert!(summary.contains("불러옴 (명령 4개)"));
    assert!(summary.contains("대역 fake-query-complete"));
    assert!(summary.contains("연동 미검증"));
}

#[path = "conversation_tests.rs"]
mod conversations;
#[path = "../../hbs_view_command/src/tests/paint.rs"]
mod paint;
#[path = "assembly_panel_tests.rs"]
mod panels;
#[path = "settings_window/tests.rs"]
mod settings_keys;
