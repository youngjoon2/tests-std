//! User-opened fake-data specimen. Gate only builds and tests it.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod support;
use gpui::{
    AppContext, Bounds, Context, Entity, FocusHandle, Render, Subscription, Task, Window,
    WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use hbs_project::{
    connection::{ConnectionService, ConnectionStatus},
    knowledge::KnowledgeSupply,
    run::{MockRun, RunModel},
    run_control::{ConfirmedInputs, ObservationDisplay, RunControlService},
    service::{OpenDocument, Project},
    settings::{SettingKey, SettingValue, SettingsCommand, SettingsLocations, SettingsService},
    slots::{RowField, SlotCommand, SlotPreviewStatus},
    workspace::Workspace,
};
use hbs_ui::{
    Button, UiAppearance, focus_handle, focus_scope, install_text_input_keymap,
    menu::{Menu, MenuEntry},
};
use hbs_view_run::RunPanel;
use std::{cell::Cell, process::ExitCode, rc::Rc, sync::Arc, time::Duration};
use support::{Peer, Scene};

struct Session {
    document: Entity<OpenDocument>,
    root: std::path::PathBuf,
    connection: Entity<ConnectionService>,
    control: Entity<RunControlService>,
    peer: Peer,
    scene: Scene,
    connect_requested: bool,
    start_requested: bool,
    local_requested: bool,
    _subscriptions: Vec<Subscription>,
}
struct Specimen {
    #[cfg(test)]
    paths: Vec<std::path::PathBuf>,
    panel: Option<Entity<RunPanel>>,
    session: Option<Session>,
    menu: Entity<Menu>,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    buttons: [FocusHandle; 4],
    selection_text: String,
    status: String,
    generation: usize,
    loading: Option<Task<()>>,
}
impl Specimen {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let menu = cx.new(|cx| {
            Menu::new(
                "가짜 장면 선택",
                Scene::ALL.map(|s| MenuEntry::new(s.name())).into(),
                appearance.clone(),
                0,
                cx,
            )
        });
        cx.subscribe_in(&menu, window, |this, _, event, window, cx| {
            if let Some(scene) = Scene::ALL.get(event.index) {
                this.load(*scene, window, cx);
            }
        })
        .detach();
        let mut this = Self {
            #[cfg(test)]
            paths: Vec::new(),
            panel: None,
            session: None,
            menu,
            appearance,
            focus: cx.focus_handle(),
            buttons: [1, 2, 3, 4].map(|i| focus_handle(i, cx)),
            selection_text: "공유 선택 없음".into(),
            status: String::new(),
            generation: 0,
            loading: None,
        };
        this.load(Scene::Disconnected, window, cx);
        this
    }
    fn load(&mut self, scene: Scene, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        if let Some(session) = self.session.take() {
            session.peer.release();
        }
        self.panel = None;
        self.generation += 1;
        let generation = self.generation;
        self.status = format!("가짜 자료 · {} 준비 중", scene.name());
        let prepare = cx
            .background_executor()
            .spawn(async move { support::prepare(scene) });
        self.loading = Some(cx.spawn_in(window, async move |this, cx| {
            let result: Result<(), String> = async {
                let root = prepare.await?;
                let peer = Peer::new(scene)?;
                let (settings, project, workspace, connection, control) = cx
                    .update(|_, cx| {
                        let locations = SettingsLocations {
                            settings_directory: Ok(root.join("settings")),
                            local_app_data: Ok(root.join("state")),
                        };
                        let settings = cx.new(|cx| SettingsService::new(locations.clone(), cx));
                        let project = cx.new(|cx| Project::new(root.join("project"), cx));
                        let workspace = cx.new(|_| Workspace::default());
                        let knowledge = cx.new(|cx| {
                            KnowledgeSupply::with_backend(
                                settings.clone(),
                                workspace.clone(),
                                Arc::new(support::NoKnowledge),
                                cx,
                            )
                        });
                        let factory = peer.clone();
                        let connection = cx.new(|cx| {
                            ConnectionService::with_backend(
                                settings.clone(),
                                workspace.clone(),
                                knowledge,
                                &locations,
                                Arc::new(move || Box::new(factory.clone())),
                                cx,
                            )
                        });
                        let control = cx.new(|cx| {
                            RunControlService::new(workspace.clone(), connection.clone(), cx)
                        });
                        (settings, project, workspace, connection, control)
                    })
                    .map_err(|e| e.to_string())?;
                for command in [
                    SettingsCommand::Reload,
                    SettingsCommand::Set(
                        SettingKey::Hilbench,
                        Some(SettingValue::Path(
                            root.join("FAKE.exe").to_string_lossy().into_owned(),
                        )),
                    ),
                ] {
                    let operation = cx
                        .update(|_, cx| settings.read(cx).submit(command))
                        .map_err(|e| e.to_string())?;
                    operation.await.map_err(|e| e.to_string())?;
                }
                let name = if scene == Scene::Authoring {
                    "FAKE.hbtc"
                } else {
                    "FAKE.csv"
                };
                let open = cx
                    .update(|_, cx| project.update(cx, |p, cx| p.open(name.into(), cx)))
                    .map_err(|e| e.to_string())?;
                let document = open.await.map_err(|e| e.to_string())?;
                if scene == Scene::Restored {
                    let snapshot = cx
                        .update(|_, cx| document.read(cx).snapshot().clone())
                        .map_err(|e| e.to_string())?;
                    let executor = cx.background_executor().clone();
                    let worker = executor.clone();
                    let root = root.clone();
                    executor
                        .spawn(async move {
                            let (mut model, driver) = RunModel::with_backend(
                                root.join("project"),
                                Some(&root.join("state/hbstudio/run-state")),
                                Box::new(Peer::new(Scene::Ready)?),
                            );
                            let driver = worker.spawn(driver);
                            model
                                .connect(Some(root.join("FAKE.exe")))
                                .await
                                .map_err(|e| e.to_string())?;
                            model
                                .start(
                                    &snapshot.disk,
                                    &snapshot.document,
                                    snapshot.stamp,
                                    MockRun {
                                        script: snapshot.disk.path().to_path_buf(),
                                        bench_config: None,
                                        elf_path: None,
                                        report: None,
                                    },
                                    Duration::ZERO,
                                )
                                .await
                                .map_err(|e| e.to_string())?;
                            model.close().await.map_err(|e| e.to_string())?;
                            drop(model);
                            drop(driver);
                            Ok::<(), String>(())
                        })
                        .await?;
                }
                this.update_in(cx, |s, window, cx| {
                    if s.generation != generation {
                        return;
                    }
                    #[cfg(test)]
                    s.paths.push(root.clone());
                    let selection = project.read(cx).selection().clone();
                    let subscriptions = vec![
                        cx.observe(&connection, |s, _, cx| s.drive(cx)),
                        cx.observe(&control, |s, _, cx| s.drive(cx)),
                        cx.observe(&selection, |s, selection, cx| {
                            s.selection_text =
                                match selection.read(cx).selection().map(|s| s.target) {
                                    Some(hbs_project::selection::SelectionTarget::Row(row)) => s
                                        .session
                                        .as_ref()
                                        .and_then(|session| {
                                            session.document.read(cx).snapshot().document.row(row)
                                        })
                                        .map_or_else(
                                            || "공유 선택 행 없음".into(),
                                            |r| format!("공유 선택: 지금 문서 물리 줄 {}", r.line),
                                        ),
                                    Some(hbs_project::selection::SelectionTarget::Slot(slot)) => {
                                        format!(
                                            "공유 선택: TC# {} / Sequence {}",
                                            slot.tc, slot.sequence
                                        )
                                    }
                                    Some(hbs_project::selection::SelectionTarget::TestCase(tc)) => {
                                        format!("공유 선택: TC# {tc}")
                                    }
                                    None => "공유 선택 없음".into(),
                                };
                            cx.notify();
                        }),
                    ];
                    s.panel = Some(cx.new(|cx| {
                        RunPanel::for_fixture(
                            workspace.clone(),
                            control.clone(),
                            s.appearance.clone(),
                            window,
                            cx,
                        )
                    }));
                    s.session = Some(Session {
                        document: document.clone(),
                        root: root.clone(),
                        connection,
                        control,
                        peer,
                        scene,
                        connect_requested: false,
                        start_requested: false,
                        local_requested: false,
                        _subscriptions: subscriptions,
                    });
                    workspace.update(cx, |w, cx| {
                        w.set_project(Some(project), cx);
                        if let Err(e) = w.show_document(Some(document.clone()), cx) {
                            s.status = e.to_string();
                        }
                    });
                    if scene == Scene::Unsaved {
                        s.edit(document, cx);
                    }
                    s.status = format!(
                        "가짜 자료 · {} · 조회 간격은 실제 1초, 메모리 상대만 사용",
                        scene.name()
                    );
                    if let Some(name) = scene.result_file() {
                        s.status = format!(
                            "가짜 자료 · {} · RESULT 고르기로 선택: {}",
                            scene.name(),
                            root.join("results").join(name).display()
                        );
                    }
                    s.selection_text = "공유 선택 없음".into();
                    cx.notify();
                })
                .map_err(|e| e.to_string())?;
                Ok(())
            }
            .await;
            if let Err(error) = result {
                let _ = this.update(cx, |s, cx| {
                    if s.generation == generation {
                        s.status = error;
                        cx.notify();
                    }
                });
            }
        }));
        cx.notify();
    }
    fn drive(&mut self, cx: &mut Context<Self>) {
        let Some(s) = &mut self.session else {
            return;
        };
        if !s.connect_requested
            && s.scene != Scene::Disconnected
            && matches!(
                s.connection.read(cx).snapshot().status,
                ConnectionStatus::NotConnected
            )
        {
            s.connect_requested = true;
            if let Err(e) = s.connection.update(cx, |c, cx| c.connect(cx)) {
                self.status = e.to_string();
            }
        }
        let snapshot = s.control.read(cx).snapshot().clone();
        if s.scene.starts() && !s.start_requested && snapshot.start.is_ok() {
            s.start_requested = true;
            if let Err(e) = s
                .control
                .update(cx, |c, cx| c.start(ConfirmedInputs::default(), cx))
            {
                self.status = e.description;
            }
        }
        if !s.local_requested
            && snapshot.operations.is_empty()
            && let Some(record) = snapshot.records.first()
            && record.observation == ObservationDisplay::Watching
        {
            let result = match s.scene {
                Scene::Stopped => {
                    s.local_requested = true;
                    s.control.update(cx, |c, cx| c.stop_observing(cx))
                }
                Scene::Forget => {
                    s.local_requested = true;
                    s.control.update(cx, |c, cx| c.forget(record.id, cx))
                }
                _ => Ok(()),
            };
            if let Err(e) = result {
                self.status = e.description;
            }
        }
        cx.notify();
    }
    fn delete_fixture_result(&mut self, cx: &mut Context<Self>) {
        let Some(session) = &self.session else {
            return;
        };
        let path = session
            .control
            .read(cx)
            .snapshot()
            .records
            .iter()
            .find_map(|r| r.result.selected.as_ref().map(|s| s.path.clone()));
        let Some(path) = path else {
            self.status = "먼저 가짜 RESULT를 고르세요".into();
            cx.notify();
            return;
        };
        let allowed = [
            "FAKE 한글 mixed.csv",
            "FAKE-large.csv",
            "FAKE-unbound.csv",
            "FAKE-open.csv",
        ];
        if !allowed
            .iter()
            .any(|name| path == session.root.join("results").join(name))
        {
            self.status = "이 견본이 만든 RESULT 파일만 지울 수 있음".into();
            cx.notify();
            return;
        }
        let generation = self.generation;
        let work = cx
            .background_executor()
            .spawn(async move { std::fs::remove_file(path).map_err(|e| e.to_string()) });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |s, cx| {
                if s.generation == generation {
                    s.status = result.map_or_else(
                        |e| e,
                        |()| {
                            "가짜 파일 지움 · 다시 잇기는 보관 바이트, 다시 읽기는 파일 오류".into()
                        },
                    );
                    cx.notify();
                }
            });
        })
        .detach();
    }
    fn edit(&mut self, document: Entity<OpenDocument>, cx: &mut Context<Self>) {
        let snapshot = document.read(cx).snapshot();
        let Some(row) = snapshot.document.rows().first().map(|r| r.id) else {
            self.status = "가짜 행 없음".into();
            return;
        };
        let stamp = snapshot.stamp.clone();
        cx.observe(&document, move |s, d, cx| {
            let ready = d
                .read(cx)
                .slot_preview()
                .filter(|p| matches!(p.status, SlotPreviewStatus::Ready(_)))
                .map(|p| p.id.clone());
            if let Some(id) = ready {
                match d.update(cx, |d, cx| d.apply_slot_preview(&id, cx)) {
                    Ok(operation) => {
                        cx.spawn(async move |_, _| {
                            let _ = operation.await;
                        })
                        .detach();
                    }
                    Err(e) => {
                        s.status = e.to_string();
                        cx.notify();
                    }
                }
            }
        })
        .detach();
        document.update(cx, |d, cx| {
            d.request_slot_preview(
                stamp,
                SlotCommand::SetRow {
                    row,
                    field: RowField::Description,
                    value: "FAKE unsaved".into(),
                },
                cx,
            );
        });
    }
}
impl Render for Specimen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let release = cx.weak_entity();
        let connect = release.clone();
        let edit = release.clone();
        let delete = release.clone();
        let mut root = focus_scope("specimen", &self.focus, self.appearance.read(cx).snapshot())
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .flex_shrink_0()
                    .child(self.menu.clone())
                    .child(
                        Button::new(
                            "fake-release",
                            "가짜 조회 응답 풀기",
                            &self.buttons[0],
                            self.appearance.clone(),
                        )
                        .on_activate(move |_, cx| {
                            let _ = release.update(cx, |s, _| {
                                if let Some(session) = &s.session {
                                    session.peer.release();
                                }
                            });
                        }),
                    )
                    .child(
                        Button::new(
                            "fake-connect",
                            "가짜 상대 연결",
                            &self.buttons[1],
                            self.appearance.clone(),
                        )
                        .on_activate(move |_, cx| {
                            let _ = connect.update(cx, |s, cx| {
                                if let Some(session) = &s.session
                                    && let Err(e) =
                                        session.connection.update(cx, |c, cx| c.connect(cx))
                                {
                                    s.status = e.to_string();
                                    cx.notify();
                                }
                            });
                        }),
                    )
                    .child(
                        Button::new(
                            "fake-edit",
                            "가짜 문서 편집",
                            &self.buttons[2],
                            self.appearance.clone(),
                        )
                        .on_activate(move |_, cx| {
                            let _ = edit.update(cx, |s, cx| {
                                if let Some(session) = &s.session {
                                    let document = session.document.clone();
                                    s.edit(document, cx);
                                }
                            });
                        }),
                    )
                    .child(
                        Button::new(
                            "fake-delete-result",
                            "가짜 선택 파일 지우기",
                            &self.buttons[3],
                            self.appearance.clone(),
                        )
                        .on_activate(move |_, cx| {
                            let _ = delete.update(cx, |s, cx| s.delete_fixture_result(cx));
                        }),
                    ),
            )
            .child(div().flex_shrink_0().child(self.status.clone()))
            .child(div().flex_shrink_0().child(self.selection_text.clone()));
        if let Some(panel) = &self.panel {
            root = root.child(div().flex_1().min_h_0().child(panel.clone()));
        }
        root
    }
}
fn main() -> ExitCode {
    let failed = Rc::new(Cell::new(false));
    let failure = failed.clone();
    gpui_platform::application().run(move |cx| {
        if let Err(error) = install_text_input_keymap(cx) {
            eprintln!("{error}");
            failure.set(true);
            cx.quit();
            return;
        }
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        if let Err(error) = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(900.), px(900.)),
                    cx,
                ))),
                ..Default::default()
            },
            |window, cx| {
                window.set_window_title("가짜 자료 · 실행 패널 개발용 견본");
                cx.new(|cx| Specimen::new(window, cx))
            },
        ) {
            eprintln!("{error:#}");
            failure.set(true);
            cx.quit();
        }
    });
    if failed.get() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, VisualTestContext};
    use hbs_project::run_control::{CancelDisplay, StartDisplay, UnavailableKind};

    #[test]
    fn every_menu_scene_uses_the_model_and_restored_scene_reads_saved_intent() {
        let mut cx = TestAppContext::single();
        cx.update(|cx| install_text_input_keymap(cx).unwrap());
        let window = cx.open_window(size(px(800.), px(900.)), Specimen::new);
        let view = window.root(&mut cx).unwrap();
        let mut visual = VisualTestContext::from_window(window.into(), &cx);
        visual.run_until_parked();
        for scene in Scene::ALL {
            view.update_in(&mut visual, |s, w, cx| s.load(scene, w, cx));
            visual.run_until_parked();
            let control = view.read_with(&visual, |s, _| {
                assert!(s.session.is_some(), "{}: {}", scene.name(), s.status);
                s.session.as_ref().unwrap().control.clone()
            });
            let read = || control.read_with(&visual, |c, _| c.snapshot().clone());
            let snapshot = read();
            match scene {
                Scene::Disconnected => assert_eq!(
                    snapshot.start.as_ref().unwrap_err().kind,
                    UnavailableKind::NotConnected
                ),
                Scene::Ready => assert!(snapshot.start.is_ok()),
                Scene::Unsaved => assert_eq!(
                    snapshot.start.as_ref().unwrap_err().kind,
                    UnavailableKind::Unsaved
                ),
                Scene::Authoring => assert_eq!(
                    snapshot.start.as_ref().unwrap_err().kind,
                    UnavailableKind::AuthoringDocument
                ),
                Scene::Busy => assert_eq!(snapshot.records[0].start, StartDisplay::NotStarted),
                Scene::LostStart => assert_eq!(snapshot.records[0].start, StartDisplay::Unknown),
                Scene::NotFound => assert_eq!(
                    snapshot.records[0].observation,
                    ObservationDisplay::NotFound
                ),
                Scene::Stopped => {
                    assert_eq!(snapshot.records[0].observation, ObservationDisplay::Stopped)
                }
                Scene::Forget => assert!(snapshot.records.is_empty()),
                Scene::Restored => {
                    assert_eq!(snapshot.records[0].observation, ObservationDisplay::Stopped);
                    assert_eq!(snapshot.records[0].last_query_at, None);
                    assert!(snapshot.records[0].actions.resume.is_ok());
                    control.update(&mut visual, |c, cx| {
                        c.resume_observing(snapshot.records[0].id, cx).unwrap()
                    });
                    visual.run_until_parked();
                    assert_eq!(
                        control.read_with(&visual, |c, _| c.snapshot().records[0].observation),
                        ObservationDisplay::Watching
                    );
                }
                Scene::Lifecycle => {
                    assert_eq!(
                        snapshot.records[0].observation,
                        ObservationDisplay::Watching
                    );
                    for _ in 0..2 {
                        cx.executor().advance_clock(Duration::from_secs(1));
                        visual.run_until_parked();
                    }
                    assert_eq!(
                        control.read_with(&visual, |c, _| c.snapshot().records[0].observation),
                        ObservationDisplay::Terminal
                    );
                }
                Scene::QueryHold => {
                    cx.executor().advance_clock(Duration::from_secs(1));
                    visual.run_until_parked();
                    assert!(control.read_with(&visual, |c, _| {
                        c.snapshot()
                            .operations
                            .iter()
                            .any(|o| o.description == "조회 응답을 기다리는 중")
                    }));
                    view.read_with(&visual, |s, _| s.session.as_ref().unwrap().peer.release());
                    visual.run_until_parked();
                }
                Scene::CancelAccepted | Scene::LostCancel => {
                    control.update(&mut visual, |c, cx| {
                        c.cancel(snapshot.records[0].id, cx).unwrap()
                    });
                    visual.run_until_parked();
                    let expected = if scene == Scene::CancelAccepted {
                        CancelDisplay::Accepted
                    } else {
                        CancelDisplay::Unknown
                    };
                    assert_eq!(
                        control.read_with(&visual, |c, _| c.snapshot().records[0].cancel),
                        expected
                    );
                    assert_eq!(
                        control.read_with(&visual, |c, _| c.snapshot().records[0].observation),
                        ObservationDisplay::Watching
                    );
                    cx.executor().advance_clock(Duration::from_secs(1));
                    visual.run_until_parked();
                    if scene == Scene::CancelAccepted {
                        assert_eq!(
                            control.read_with(&visual, |c, _| c.snapshot().records[0].observation),
                            ObservationDisplay::Terminal
                        );
                    }
                }
                Scene::ResultMixed
                | Scene::ResultReading
                | Scene::ResultUnbound
                | Scene::ResultOpenQuote
                | Scene::ResultReadFailure
                | Scene::ResultEdited => {
                    assert!(snapshot.records[0].result.selected.is_none());
                    let path = view.read_with(&visual, |s, _| {
                        s.session
                            .as_ref()
                            .unwrap()
                            .root
                            .join("results")
                            .join(scene.result_file().unwrap())
                    });
                    let task = control.update(&mut visual, |c, cx| {
                        c.select_result(snapshot.records[0].id, path, cx).unwrap()
                    });
                    visual.run_until_parked();
                    drop(task);
                    assert!(control.read_with(&visual, |c, _| {
                        c.snapshot().records[0]
                            .result
                            .text
                            .result
                            .as_ref()
                            .unwrap()
                            .file
                            .is_some()
                    }));
                    if scene == Scene::ResultReadFailure {
                        view.update(&mut visual, |s, cx| s.delete_fixture_result(cx));
                        visual.run_until_parked();
                        drop(control.update(&mut visual, |c, cx| {
                            c.reread_result(snapshot.records[0].id, cx).unwrap()
                        }));
                        visual.run_until_parked();
                        assert_eq!(
                            control.read_with(&visual, |c, _| c.snapshot().records[0]
                                .result
                                .text
                                .result
                                .as_ref()
                                .unwrap()
                                .kind),
                            hbs_project::results::ResultFileDisplay::ReadFailed
                        );
                    }
                    if scene == Scene::ResultEdited {
                        view.update(&mut visual, |s, cx| {
                            s.edit(s.session.as_ref().unwrap().document.clone(), cx)
                        });
                        visual.run_until_parked();
                        drop(control.update(&mut visual, |c, cx| {
                            c.relink_result(snapshot.records[0].id, cx).unwrap()
                        }));
                        visual.run_until_parked();
                        assert_eq!(
                            control.read_with(&visual, |c, _| c.snapshot().records[0]
                                .result
                                .text
                                .result
                                .as_ref()
                                .unwrap()
                                .file
                                .as_ref()
                                .unwrap()
                                .current),
                            "지금 문서와 다름: 실행 당시 행만"
                        );
                    }
                }
            }
        }
        let paths = view.update(&mut visual, |s, _| {
            s.panel = None;
            s.session = None;
            std::mem::take(&mut s.paths)
        });
        visual.run_until_parked();
        let exe = std::env::current_exe().unwrap();
        let parent = std::fs::canonicalize(exe.parent().unwrap()).unwrap();
        for path in paths {
            let path = std::fs::canonicalize(path).unwrap();
            assert!(path.starts_with(&parent) && path != parent);
            std::fs::remove_dir_all(path).unwrap();
        }
    }
}
