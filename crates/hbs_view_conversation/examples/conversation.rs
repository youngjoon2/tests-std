//! Process-free specimen; built by gate, opened only by the user.
#![cfg_attr(windows, windows_subsystem = "windows")]
#[path = "../fixtures/scenes.rs"]
mod scenes;
use gpui::{
    AppContext, Bounds, Context, Entity, FocusHandle, Render, SharedString, Subscription, Window,
    WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use hbs_project::{
    conversation::{launch::LaunchService, script::*, *},
    knowledge::KnowledgeSupply,
    service::Project,
    settings::*,
    workspace::Workspace,
};
use hbs_ui::{
    Button, UiAppearance, focus_handle, focus_scope,
    menu::{Menu, MenuEntry},
};
use hbs_view_conversation::{ConversationPanel, create, install_keymap};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

struct Episode {
    panel: Entity<ConversationPanel>,
    service: Entity<ConversationService>,
    control: ScriptControl,
    results: Arc<scenes::ScriptResults>,
    _supply: Entity<KnowledgeSupply>,
    _settings: Entity<SettingsService>,
    _workspace: Entity<Workspace>,
    _observation: Subscription,
}
struct Specimen {
    root: PathBuf,
    appearance: Entity<UiAppearance>,
    menu: Entity<Menu>,
    focus: FocusHandle,
    next: FocusHandle,
    selection_buttons: [FocusHandle; 5],
    episode: Option<Episode>,
    scene: usize,
    seen: Option<TurnId>,
    error: SharedString,
}
impl Specimen {
    fn new(root: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let menu = cx.new(|cx| {
            Menu::new(
                "가짜 장면 선택",
                scenes::NAMES.iter().map(|s| MenuEntry::new(*s)).collect(),
                appearance.clone(),
                0,
                cx,
            )
        });
        cx.subscribe_in(&menu, window, |this, _, event, window, cx| {
            this.switch(event.index, window, cx)
        })
        .detach();
        let mut this = Self {
            root,
            appearance,
            menu,
            focus: cx.focus_handle(),
            next: focus_handle(1, cx),
            selection_buttons: std::array::from_fn(|i| focus_handle(i as isize + 2, cx)),
            episode: None,
            scene: 0,
            seen: None,
            error: "".into(),
        };
        this.switch(0, window, cx);
        this
    }
    fn switch(&mut self, scene: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(old) = self.episode.take()
            && matches!(
                old.service.read(cx).snapshot().stage,
                Stage::Open | Stage::Opening | Stage::Unusable
            )
        {
            let _ = old.service.update(cx, |s, cx| s.close(cx));
        }
        self.scene = scene;
        self.seen = None;
        self.error = "".into();
        let root = self.root.join(scene.to_string());
        let locations = SettingsLocations {
            settings_directory: Ok(root.join("settings")),
            local_app_data: Ok(root.clone()),
        };
        let settings = cx.new(|cx| SettingsService::new(locations.clone(), cx));
        let workspace = cx.new(|_| Workspace::default());
        let supply = cx.new(|cx| {
            KnowledgeSupply::with_backend(
                settings.clone(),
                workspace.clone(),
                Arc::new(scenes::Knowledge),
                cx,
            )
        });
        let project = cx.new(|cx| Project::new(root.clone(), cx));
        workspace.update(cx, |w, cx| w.set_project(Some(project.clone()), cx));
        let (backend, control) = scenes::ScriptResults::new(OpeningScript {
            initialization: scenes::INITIALIZATION.into(),
            session: if scene == 1 {
                scenes::AUTH
            } else {
                scenes::SESSION
            }
            .into(),
        });
        let service = match workspace.update(cx, |w, cx| {
            w.conversation_with_backend(&supply, &locations, backend.clone(), cx)
        }) {
            Ok(value) => value,
            Err(error) => {
                self.error = error.to_string().into();
                return;
            }
        };
        let launch = cx.new(|cx| LaunchService::new(settings.clone(), &locations, cx));
        let panel = create(
            workspace.clone(),
            service.clone(),
            launch,
            root.join("FAKE-only.exe"),
            self.appearance.clone(),
            window,
            cx,
        );
        panel.update(cx, |p, cx| p.mark_as_fixture(cx));
        let observation = cx.observe(&service, |this, service, cx| {
            if let Some(active) = &service.read(cx).snapshot().active
                && this.seen != Some(active.id)
            {
                this.seen = Some(active.id);
                if let Some(episode) = &this.episode {
                    if this.scene == 14
                        && let Some(attachment) =
                            service.read(cx).draft(active.id).and_then(|draft| {
                                draft.attachments.iter().find(|a| {
                                    a.info().scope
                                        == PromptScope::Selected(vec![ScopeItem::TestCase(99)])
                                })
                            })
                    {
                        if let Err(error) =
                            episode.results.finish(Err(TurnFailure::Context(Arc::new(
                                agent::ContextTurnError::Prompt(PromptError::UnknownTestCase {
                                    id: attachment.info().id,
                                    tc: 99,
                                }),
                            ))))
                        {
                            this.error = error.into();
                        }
                        return;
                    }
                    for step in scenes::steps(this.scene) {
                        if episode.control.push(step).is_err() {
                            this.error = "가짜 대본 채널 닫힘".into();
                            break;
                        }
                    }
                }
            }
            cx.notify();
        });
        let open = workspace.update(cx, |w, cx| w.open_path(root.join("FAKE.csv"), cx));
        let other = project.update(cx, |p, cx| p.open(root.join("FAKE-other.csv"), cx));
        let reload = settings.read(cx).submit(SettingsCommand::Reload);
        cx.spawn(async move |this, cx| {
            let result = reload.await;
            let document = open.await;
            let other = other.await;
            let _ = this.update(cx, |s, cx| {
                if let Err(error) = result {
                    s.error = error.to_string().into();
                }
                if let Err(error) = document {
                    s.error = error.to_string().into();
                }
                if let Err(error) = other {
                    s.error = error.to_string().into();
                }
                cx.notify();
            });
        })
        .detach();
        self.episode = Some(Episode {
            panel,
            service,
            control,
            results: backend,
            _supply: supply,
            _settings: settings,
            _workspace: workspace,
            _observation: observation,
        });
        cx.notify();
    }
    fn select(&mut self, action: usize, cx: &mut Context<Self>) {
        use hbs_project::selection::SelectionTarget;
        let Some(episode) = &self.episode else {
            return;
        };
        let workspace = episode._workspace.clone();
        let Some(project) = workspace.read(cx).project().cloned() else {
            return;
        };
        let Some(document) = workspace.read(cx).visible().cloned() else {
            return;
        };
        if action == 3 {
            let other = project
                .read(cx)
                .documents()
                .iter()
                .find(|candidate| **candidate != document)
                .cloned();
            if let Err(error) = workspace.update(cx, |w, cx| w.show_document(other, cx)) {
                self.error = error.to_string().into();
            }
        } else if action == 4 {
            let result = episode.service.update(cx, |service, cx| {
                let attachment = service.capture(
                    &hbs_project::service::OpenedSource::Csv(document),
                    PromptScope::Selected(vec![ScopeItem::TestCase(99)]),
                    cx,
                )?;
                service.send(
                    Draft {
                        message: "FAKE 없는 TC 결과 장면".into(),
                        attachments: vec![attachment],
                    },
                    cx,
                )
            });
            if let Err(error) = result {
                self.error = error.to_string().into();
            }
        } else {
            let target = match action {
                0 => SelectionTarget::TestCase(2),
                1 => SelectionTarget::Slot(hbs_doc::SlotKey { tc: 1, sequence: 2 }),
                _ => SelectionTarget::Slot(hbs_doc::SlotKey { tc: 2, sequence: 1 }),
            };
            let snapshot = document.read(cx).snapshot().clone();
            let selection = project.read(cx).selection().clone();
            selection.update(cx, |s, cx| {
                s.select(snapshot.stamp, snapshot.document, target, cx)
            });
        }
        cx.notify();
    }
}
impl Render for Specimen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let weak = cx.entity().downgrade();
        let mut content = focus_scope("conversation-specimen", &self.focus, self.appearance.read(cx).snapshot()).size_full().flex().flex_col()
            .child(div().flex().child(self.menu.clone()).child(Button::new("next-script", "대본 다음 사건", &self.next, self.appearance.clone()).on_activate(move |_, cx| {
                let _ = weak.update(cx, |s, cx| {
                    if let Some(episode) = &s.episode
                        && episode.control.push(scenes::finish(if s.scene == 10 { "cancelled" } else { "end_turn" })).is_err() { s.error = "가짜 대본 채널 닫힘".into();
                    }
                    cx.notify();
                });
            })))
            .child(scenes::NAMES[self.scene])
            .child("가짜 자료 · 에이전트 선택 → 띄우기 → 글 보내기. 권한/취소 장면은 ‘대본 다음 사건’으로 완료")
            .child(self.error.clone());
        if self.scene >= 13 {
            let mut controls = div().flex().flex_wrap();
            for (i, label) in [
                "TC 2 선택",
                "TC 1 / Sequence 2 선택",
                "TC 2 / Sequence 1 선택(겹침)",
                "다른 문서 보기",
                "없는 TC 99 보내기(거절 대본)",
            ]
            .into_iter()
            .enumerate()
            {
                let weak = cx.entity().downgrade();
                controls = controls.child(
                    Button::new(
                        ("scene-selection", i),
                        label,
                        &self.selection_buttons[i],
                        self.appearance.clone(),
                    )
                    .disabled(i == 4 && self.scene != 14)
                    .on_activate(move |_, cx| {
                        let _ = weak.update(cx, |s, cx| s.select(i, cx));
                    }),
                );
            }
            content = content.child(controls).child("선택 후 ‘선택 TC·슬롯 붙이기’. 다른 문서를 본 뒤 ‘보이는 CSV 붙이기’. 도구·원문·지식은 패널 단추로 펼칩니다");
        }
        if let Some(episode) = &self.episode {
            content = content.child(div().flex_1().min_h_0().child(episode.panel.clone()));
        }
        content
    }
}
fn prepare(parent: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let mut serial = 0u64;
    let root = loop {
        let path = parent.join(format!("fake-conversation-{}-{serial}", std::process::id()));
        match std::fs::create_dir(&path) {
            Ok(()) => break path,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => serial += 1,
            Err(e) => return Err(e.into()),
        }
    };
    for scene in 0..scenes::NAMES.len() {
        let folder = root.join(scene.to_string());
        std::fs::create_dir_all(folder.join("settings"))?;
        std::fs::write(
            folder.join("FAKE-only.exe"),
            b"NOT EXECUTABLE; FAKE PATH OBSERVATION ONLY",
        )?;
        std::fs::write(folder.join("FAKE.csv"), scenes::CSV)?;
        std::fs::write(folder.join("FAKE-other.csv"), scenes::CSV)?;
        std::fs::write(folder.join("FAKE-entry.js"), b"FAKE ONLY; NOT EXECUTED")?;
        let path = folder
            .join("FAKE-only.exe")
            .to_str()
            .ok_or("fake path is not Unicode")?
            .replace('\\', "/");
        let knowledge = if scene == 2 {
            format!("{path}.missing")
        } else {
            path.clone()
        };
        let entry = folder
            .join("FAKE-entry.js")
            .to_str()
            .ok_or("fake path is not Unicode")?
            .replace('\\', "/");
        let json = format!(
            r#"{{"claude_path":"{path}","codex_node_path":"{path}","codex_entry_path":"{entry}","codex_cli_path":"{path}","hilbench_path":"{knowledge}"}}"#
        );
        std::fs::write(folder.join("settings/settings.json"), json)?;
    }
    Ok(root)
}
fn main() {
    let root = match std::env::current_exe()
        .map_err(|e| e.to_string())
        .and_then(|exe| {
            exe.parent()
                .ok_or("견본 실행 파일 폴더 없음".into())
                .and_then(|p| prepare(p).map_err(|e| e.to_string()))
        }) {
        Ok(root) => root,
        Err(error) => {
            eprintln!("견본 준비 실패: {error}");
            return;
        }
    };
    gpui_platform::application().run(move |cx| {
        install_keymap(cx);
        if let Err(error) = hbs_ui::install_text_input_keymap(cx) {
            eprintln!("{error}");
            cx.quit();
            return;
        }
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        if let Err(error) = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1050.), px(900.)),
                    cx,
                ))),
                ..Default::default()
            },
            |window, cx| {
                window.set_window_title("AI 대화 패널 · 가짜 자료");
                cx.new(|cx| Specimen::new(root, window, cx))
            },
        ) {
            eprintln!("견본 창 생성 실패: {error}");
            cx.quit();
        }
    });
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use gpui::TestAppContext;
    #[test]
    fn specimen_prepares_fake_settings_and_every_menu_scene_without_processes() {
        let parent = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .canonicalize()
            .unwrap();
        let root = prepare(&parent).unwrap();
        let mut app = TestAppContext::single();
        app.update(|cx| {
            install_keymap(cx);
            hbs_ui::install_text_input_keymap(cx).unwrap();
        });
        let (view, cx) = app.add_window_view(|w, cx| Specimen::new(root.clone(), w, cx));
        cx.simulate_resize(size(px(1050.), px(900.)));
        cx.run_until_parked();
        for scene in 0..scenes::NAMES.len() {
            cx.update(|w, cx| view.update(cx, |s, cx| s.switch(scene, w, cx)));
            cx.run_until_parked();
            cx.update(|_, cx| {
                let s = view.read(cx);
                assert_eq!(s.scene, scene);
                assert!(s.error.is_empty(), "{}", s.error);
                let episode = s.episode.as_ref().unwrap();
                let state = episode._supply.read(cx).snapshot();
                if scene == 2 {
                    assert_ne!(state.state, hbs_project::knowledge::KnowledgeState::Loaded);
                } else {
                    assert_eq!(state.state, hbs_project::knowledge::KnowledgeState::Loaded);
                }
                let settings = episode._settings.read(cx).snapshot();
                assert!(matches!(
                    settings.codex_availability(),
                    CodexAvailability::FilesPresent
                ));
                assert!(matches!(
                    episode.service.read(cx).snapshot().stage,
                    Stage::Closed
                ));
            });
        }
        cx.update(|_, cx| view.update(cx, |s, _| s.episode = None));
        cx.run_until_parked();
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn specimen_range_controls_and_missing_tc_result_use_only_the_script() {
        let parent = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .canonicalize()
            .unwrap();
        let root = prepare(&parent).unwrap();
        let mut app = TestAppContext::single();
        app.update(|cx| {
            install_keymap(cx);
            hbs_ui::install_text_input_keymap(cx).unwrap();
        });
        let (view, cx) = app.add_window_view(|w, cx| Specimen::new(root.clone(), w, cx));
        cx.run_until_parked();
        cx.update(|w, cx| view.update(cx, |s, cx| s.switch(14, w, cx)));
        cx.run_until_parked();
        for (action, expected) in [
            (0, hbs_project::selection::SelectionTarget::TestCase(2)),
            (
                1,
                hbs_project::selection::SelectionTarget::Slot(hbs_doc::SlotKey {
                    tc: 1,
                    sequence: 2,
                }),
            ),
            (
                2,
                hbs_project::selection::SelectionTarget::Slot(hbs_doc::SlotKey {
                    tc: 2,
                    sequence: 1,
                }),
            ),
        ] {
            cx.update(|_, cx| view.update(cx, |s, cx| s.select(action, cx)));
            cx.run_until_parked();
            cx.update(|_, cx| {
                let episode = view.read(cx).episode.as_ref().unwrap();
                let project = episode._workspace.read(cx).project().unwrap().read(cx);
                let selected = project.selection().read(cx).selection().unwrap();
                assert_eq!(selected.target, expected);
                assert_eq!(selected.presence, hbs_project::selection::Presence::Present);
            });
        }
        cx.update(|_, cx| view.update(cx, |s, cx| s.select(3, cx)));
        cx.run_until_parked();
        cx.update(|_, cx| {
            let episode = view.read(cx).episode.as_ref().unwrap();
            assert!(
                episode
                    ._workspace
                    .read(cx)
                    .visible()
                    .unwrap()
                    .read(cx)
                    .snapshot()
                    .disk
                    .path()
                    .ends_with("FAKE-other.csv")
            );
            let launch = LaunchRequest {
                agent_name: "FAKE".into(),
                executable: root.join("14/FAKE-only.exe"),
                args: vec![],
                environment: vec![],
                meta: None,
                isolation_options: vec![],
                knowledge_executable: root.join("14/FAKE-only.exe"),
            };
            let service = episode.service.clone();
            service
                .update(cx, |s, cx| {
                    s.open(
                        launch,
                        Some(acp::LaunchConfirmation::UserConfirmedMcpInheritance),
                        cx,
                    )
                })
                .unwrap();
        });
        cx.run_until_parked();
        cx.update(|_, cx| view.update(cx, |s, cx| s.select(4, cx)));
        cx.run_until_parked();
        cx.update(|_, cx| {
            let service = view.read(cx).episode.as_ref().unwrap().service.clone();
            let result = &service.read(cx).snapshot().turns.back().unwrap().result;
            assert!(
                result
                    .as_ref()
                    .unwrap_err()
                    .description()
                    .contains("TC 99가 없습니다")
            );
            service.update(cx, |s, cx| s.close(cx)).unwrap();
        });
        cx.run_until_parked();
        cx.update(|_, cx| view.update(cx, |s, _| s.episode = None));
        cx.run_until_parked();
        std::fs::remove_dir_all(root).unwrap();
    }
}
