//! Process-free specimen. Gate builds/tests it; only the user opens the window.
#![cfg_attr(windows, windows_subsystem = "windows")]
use gpui::{
    AppContext, Bounds, Context, Entity, FocusHandle, Render, SharedString, Subscription, Window,
    WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use hbs_project::{
    conversation::{script::*, *},
    knowledge::*,
    service::{DocumentCommand, OpenDocument, OpenedSource, Project},
    settings::*,
    workspace::Workspace,
};
use hbs_ui::{
    Button, TruncatedLabel, UiAppearance, focus_handle, focus_scope,
    list::VirtualList,
    menu::{Menu, MenuEntry},
};
use hbs_view_review::{ReviewPanel, create, install_keymap};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

const NAMES: &[&str] = &[
    "슬롯·번호·BOM·미확정·주석",
    "바뀌지 않음",
    "없어짐",
    "UTF-8 아님",
    "크기 한도 초과",
    "제안 밖 파일·폴더",
    "편집 뒤 낡음",
    "문서 닫힘",
    "반영과 문서 되돌리기",
];
const BASE: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,,,first\r\n# A\n1,1,Fake,,,second\n# B\n1,2,Fake,,,third\n1,3,Fake,,,fourth\n# C\n1,4,Fake,,,renumber\n# D\n2,1,Fake,,,known\n# E\n3,1,Fake,,,safe\n# F\n# comment\n\n# final\n";
const TARGET: &str = "\u{feff}TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,,,FIRST\r\n# A\n1,1,Fake,,,SECOND\n# B\n1,2,Fake,,,THIRD\n1,3,Fake,,,FOURTH\n# C\n1,5,Fake,,,renumber\n# D\n2,1,Fake,,,\"⟦미확정:  \"\"FAKE\"\"  ⟧ ⟦미확정 깨짐\"\n# E\n3,1,Fake,,,SAFE\n# F\n# COMMENT\n \n# final\n";
struct Knowledge;
impl KnowledgeBackend for Knowledge {
    fn query(&self, _: KnowledgeSource, query: KnowledgeQuery) -> QueryFuture {
        Box::pin(async move {
            let bytes: &[u8] = match query {
                KnowledgeQuery::Capabilities => br#"{"schema":"FAKE","features":{},"hbstudio_surrogate":{"scenario":"FAKE-review"}}"#,
                KnowledgeQuery::Catalog => br#"{"schema":"FAKE","tool":"FAKE","commands":[{"name":"Fake"}]}"#,
                KnowledgeQuery::KbStatus => br#"{"schema_version":1,"ok":true,"data":{}}"#,
            };
            query.decode(bytes.to_vec(), vec![], Some(0))
        })
    }
}
struct Episode {
    service: Entity<ConversationService>,
    control: ScriptControl,
    _workspace: Entity<Workspace>,
    project: Entity<Project>,
    supply: Entity<KnowledgeSupply>,
    _settings: Entity<SettingsService>,
    _observations: Vec<Subscription>,
    panel: Entity<ReviewPanel>,
    root: PathBuf,
    document: Option<Entity<OpenDocument>>,
    opening: bool,
    sent: bool,
    finished: bool,
}
struct Specimen {
    root: PathBuf,
    serial: usize,
    generation: usize,
    source_generation: usize,
    scene: usize,
    appearance: Entity<UiAppearance>,
    menu: Entity<Menu>,
    focus: FocusHandle,
    undo: FocusHandle,
    episode: Option<Episode>,
    retired: Vec<Episode>,
    error: SharedString,
    source: Entity<VirtualList>,
    source_rows: Rc<RefCell<Vec<SharedString>>>,
}
impl Specimen {
    fn new(root: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let menu = cx.new(|cx| {
            Menu::new(
                "가짜 장면 선택",
                NAMES.iter().map(|s| MenuEntry::new(*s)).collect(),
                appearance.clone(),
                0,
                cx,
            )
        });
        cx.subscribe_in(&menu, window, |s, _, e, w, cx| s.switch(e.index, w, cx))
            .detach();
        let source_rows = Rc::new(RefCell::new(vec![]));
        let rows: Rc<RefCell<Vec<SharedString>>> = source_rows.clone();
        let a = appearance.clone();
        let source = cx.new(|cx| {
            let mut list = VirtualList::new(
                0,
                "가짜 문서 준비 중",
                appearance.clone(),
                2,
                move |i, _, _, _| {
                    TruncatedLabel::new(("fake-source", i), rows.borrow()[i].clone(), a.clone())
                        .into_any_element()
                },
                cx,
            );
            list.set_scrollbar(true, cx);
            list
        });
        let mut s = Self {
            root,
            serial: 0,
            generation: 0,
            source_generation: 0,
            scene: 0,
            appearance,
            menu,
            focus: cx.focus_handle(),
            undo: focus_handle(1, cx),
            episode: None,
            retired: vec![],
            error: "".into(),
            source,
            source_rows,
        };
        s.switch(0, window, cx);
        s
    }
    fn switch(&mut self, scene: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(old) = self.episode.take() {
            let _ = old.service.update(cx, |s, cx| s.close(cx));
            self.retired.push(old);
        }
        self.retired
            .retain(|e| !matches!(e.service.read(cx).snapshot().stage, Stage::Ended));
        self.scene = scene;
        self.error = "".into();
        self.serial += 1;
        let generation = self.serial;
        self.generation = generation;
        let root = self.root.join(generation.to_string());
        let prepare_root = root.clone();
        let task = cx
            .background_executor()
            .spawn(async move { prepare_scene(&prepare_root).map_err(|e| e.to_string()) });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |s, window, cx| {
                if s.generation != generation {
                    return;
                }
                match result {
                    Ok(()) => s.ready(root, window, cx),
                    Err(error) => {
                        s.error = error.into();
                        cx.notify();
                    }
                }
            });
        })
        .detach();
        cx.notify();
    }
    fn ready(&mut self, root: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let locations = SettingsLocations {
            settings_directory: Ok(root.join("settings")),
            local_app_data: Ok(root.clone()),
        };
        let settings = cx.new(|cx| SettingsService::new(locations.clone(), cx));
        let workspace = cx.new(|_| Workspace::default());
        let project = cx.new(|cx| Project::new(root.clone(), cx));
        workspace.update(cx, |w, cx| w.set_project(Some(project.clone()), cx));
        let supply = cx.new(|cx| {
            KnowledgeSupply::with_backend(
                settings.clone(),
                workspace.clone(),
                Arc::new(Knowledge),
                cx,
            )
        });
        let (backend, control) = ScriptBackend::new(OpeningScript {
            initialization:
                r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":1,"agentCapabilities":{}}}"#
                    .into(),
            session: r#"{"jsonrpc":"2.0","id":2,"result":{"sessionId":"FAKE-review"}}"#.into(),
        });
        let service = match workspace.update(cx, |w, cx| {
            w.conversation_with_backend(&supply, &locations, backend, cx)
        }) {
            Ok(service) => service,
            Err(e) => {
                self.error = e.to_string().into();
                return;
            }
        };
        let panel = create(
            workspace.clone(),
            service.clone(),
            self.appearance.clone(),
            window,
            cx,
        );
        panel.update(cx, |p, cx| p.mark_as_fixture(cx));
        let observations = vec![
            cx.observe(&supply, |s, _, cx| s.advance(cx)),
            cx.observe(&service, |s, _, cx| s.advance(cx)),
        ];
        let open = project.update(cx, |p, cx| p.open(root.join("FAKE.csv"), cx));
        let reload = settings.read(cx).submit(SettingsCommand::Reload);
        self.episode = Some(Episode {
            service,
            control,
            _workspace: workspace,
            project,
            supply,
            _settings: settings,
            _observations: observations,
            panel,
            root,
            document: None,
            opening: false,
            sent: false,
            finished: false,
        });
        let generation = self.generation;
        cx.spawn(async move |this, cx| {
            let loaded = reload.await;
            let document = open.await;
            let _ = this.update(cx, |s, cx| {
                if s.generation != generation {
                    return;
                }
                if let Err(e) = loaded {
                    s.error = e.to_string().into();
                }
                match document {
                    Ok(doc) => {
                        let observation = cx.observe(&doc, |s, _, cx| s.source(cx));
                        if let Some(e) = &mut s.episode {
                            e.document = Some(doc);
                            e._observations.push(observation);
                        }
                        s.source(cx);
                        s.advance(cx);
                    }
                    Err(e) => s.error = e.to_string().into(),
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn advance(&mut self, cx: &mut Context<Self>) {
        let Some(e) = &mut self.episode else {
            return;
        };
        if !e.opening && e.supply.read(cx).snapshot().state == KnowledgeState::Loaded {
            e.opening = true;
            let request = LaunchRequest {
                agent_name: "FAKE script".into(),
                executable: e.root.join("FAKE-only.exe"),
                args: vec![],
                environment: vec![],
                meta: None,
                isolation_options: vec![],
                knowledge_executable: e.root.join("FAKE-only.exe"),
            };
            if let Err(error) = e.service.update(cx, |s, cx| {
                s.open(
                    request,
                    Some(acp::LaunchConfirmation::UserConfirmedMcpInheritance),
                    cx,
                )
            }) {
                self.error = error.to_string().into();
            }
        }
        if !e.sent
            && matches!(e.service.read(cx).snapshot().stage, Stage::Open)
            && let Some(doc) = &e.document
        {
            e.sent = true;
            let attached = e.service.update(cx, |s, cx| {
                s.capture(
                    &OpenedSource::Csv(doc.clone()),
                    PromptScope::WholeDocument,
                    cx,
                )
            });
            match attached {
                Ok(attached) => {
                    let id = attached.info().id;
                    match e.service.update(cx, |s, cx| {
                        s.send(
                            Draft {
                                message: "FAKE review scene".into(),
                                attachments: vec![attached],
                            },
                            cx,
                        )
                    }) {
                        Ok(_) => {
                            if e.control.push(ScriptStep::Collect { response: r#"{"jsonrpc":"2.0","id":3,"result":{"stopReason":"end_turn"}}"#.into(), edits: edits(self.scene, id) }).is_err() { self.error = "가짜 대본 채널 닫힘".into(); }
                        }
                        Err(error) => self.error = error.to_string().into(),
                    }
                }
                Err(error) => self.error = error.to_string().into(),
            }
        }
        if !e.finished && !e.service.read(cx).snapshot().turns.is_empty() {
            e.finished = true;
            if let Some(doc) = &e.document {
                if self.scene == 6 {
                    let operation = doc.read(cx).submit(DocumentCommand::Edit {
                        base: None,
                        edits: vec![hbs_doc::Edit::Replace {
                            span: hbs_doc::Span { start: 0, end: 0 },
                            text: "# FAKE later edit\n".into(),
                        }],
                    });
                    cx.spawn(async move |_, _| {
                        let _ = operation.await;
                    })
                    .detach();
                } else if self.scene == 7 {
                    e.project.update(cx, |p, cx| p.close(doc, cx));
                }
            }
        }
        cx.notify();
    }
    fn source(&mut self, cx: &mut Context<Self>) {
        self.source_generation += 1;
        let source_generation = self.source_generation;
        let Some(e) = &self.episode else {
            return;
        };
        let Some(doc) = &e.document else {
            return;
        };
        let snapshot = doc.read(cx).snapshot().clone();
        let generation = self.generation;
        let task = cx.background_executor().spawn(async move {
            snapshot
                .document
                .source()
                .split_inclusive('\n')
                .map(|s| SharedString::from(s.to_owned()))
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let rows = task.await;
            let _ = this.update(cx, |s, cx| {
                if s.generation == generation && s.source_generation == source_generation {
                    let count = rows.len();
                    *s.source_rows.borrow_mut() = rows;
                    s.source.update(cx, |l, cx| l.set_count(count, cx));
                    cx.notify();
                }
            });
        })
        .detach();
    }
    fn undo(&mut self, cx: &mut Context<Self>) {
        if let Some(doc) = self.episode.as_ref().and_then(|e| e.document.as_ref()) {
            let operation = doc.read(cx).submit(DocumentCommand::Undo);
            cx.spawn(async move |this, cx| {
                let result = operation.await;
                let _ = this.update(cx, |s, cx| {
                    s.error = hbs_project::proposal_review::apply_result_description(
                        &ApplyResult::Applied(result),
                        None,
                    )
                    .into();
                    cx.notify();
                });
            })
            .detach();
        }
    }
}
impl Render for Specimen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let weak = cx.weak_entity();
        let mut content = focus_scope(
            "review-specimen",
            &self.focus,
            self.appearance.read(cx).snapshot(),
        )
        .size_full()
        .flex()
        .flex_col()
        .child(
            div().flex().child(self.menu.clone()).child(
                Button::new(
                    "document-undo",
                    "가짜 문서 되돌리기",
                    &self.undo,
                    self.appearance.clone(),
                )
                .on_activate(move |_, cx| {
                    let _ = weak.update(cx, |s, cx| s.undo(cx));
                }),
            ),
        )
        .child("가짜 자료 · 메뉴 선택 → 단위 검토·반영 → 아래 문서 원문 확인 → 문서 되돌리기")
        .child(self.error.clone());
        if let Some(e) = &self.episode {
            content = content.child(div().flex_1().min_h_0().child(e.panel.clone()));
        }
        content
            .child("가짜 문서의 현재 원문(저장하지 않음)")
            .child(div().h(px(180.)).child(self.source.clone()))
    }
}
fn edits(scene: usize, id: AttachmentId) -> Vec<ScriptEdit> {
    match scene {
        1 => vec![],
        2 => vec![ScriptEdit::RemoveAttachment { id }],
        3 => vec![ScriptEdit::WriteAttachment {
            id,
            bytes: vec![0xff, 0x80, 0, 0x41],
        }],
        4 => vec![ScriptEdit::ResizeAttachment {
            id,
            size: 1_048_577,
        }],
        5 => vec![
            ScriptEdit::ExtraFile {
                name: "FAKE-extra.txt".into(),
                bytes: b"FAKE".to_vec(),
            },
            ScriptEdit::ExtraDirectory {
                name: "FAKE-folder".into(),
            },
        ],
        _ => vec![ScriptEdit::WriteAttachment {
            id,
            bytes: TARGET.as_bytes().to_vec(),
        }],
    }
}
fn prepare_scene(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir(root)?;
    std::fs::create_dir(root.join("settings"))?;
    std::fs::write(root.join("FAKE-only.exe"), b"FAKE ONLY; NOT EXECUTED")?;
    std::fs::write(root.join("FAKE.csv"), BASE)?;
    let path = root
        .join("FAKE-only.exe")
        .to_str()
        .ok_or("fake path is not Unicode")?
        .replace('\\', "/");
    std::fs::write(
        root.join("settings/settings.json"),
        format!(r#"{{"hilbench_path":"{path}"}}"#),
    )?;
    Ok(())
}
fn prepare(parent: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    for serial in 0u64.. {
        let root = parent.join(format!("fake-review-{}-{serial}", std::process::id()));
        match std::fs::create_dir(&root) {
            Ok(()) => return Ok(root),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.into()),
        }
    }
    Err("fake folder serial exhausted".into())
}
fn main() {
    let root = match std::env::current_exe()
        .map_err(|e| e.to_string())
        .and_then(|p| {
            p.parent()
                .ok_or("견본 폴더 없음".into())
                .and_then(|p| prepare(p).map_err(|e| e.to_string()))
        }) {
        Ok(root) => root,
        Err(e) => {
            eprintln!("견본 준비 실패: {e}");
            return;
        }
    };
    gpui_platform::application().run(move |cx| {
        install_keymap(cx);
        if let Err(e) = hbs_ui::install_text_input_keymap(cx) {
            eprintln!("{e}");
            cx.quit();
            return;
        }
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        if let Err(e) = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1400.), px(950.)),
                    cx,
                ))),
                ..Default::default()
            },
            |w, cx| {
                w.set_window_title("변경 검토 · 가짜 자료");
                cx.new(|cx| Specimen::new(root, w, cx))
            },
        ) {
            eprintln!("견본 창 생성 실패: {e}");
            cx.quit();
        }
    });
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)] // Contract assertions.
    use super::*;
    use gpui::TestAppContext;
    #[test]
    fn all_menu_scenes_collect_without_processes_and_document_undo_restores_bytes() {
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
        for scene in 0..NAMES.len() {
            cx.update(|w, cx| view.update(cx, |s, cx| s.switch(scene, w, cx)));
            cx.run_until_parked();
            cx.update(|_, cx| {
                let s = view.read(cx);
                assert!(s.error.is_empty(), "{}", s.error);
                let e = s.episode.as_ref().unwrap();
                assert!(e.finished);
                let snapshot = e.service.read(cx).snapshot();
                assert_eq!(snapshot.turns.len(), 1);
                let turn = &snapshot.turns[0];
                let text =
                    hbs_project::proposal_review::collection_text(turn.result.as_ref().unwrap());
                assert_eq!(text.documents.len(), 1);
                if matches!(scene, 0 | 6 | 7 | 8) {
                    assert_eq!(turn.proposals.len(), 1);
                }
                if scene == 6 {
                    assert!(matches!(
                        e.service.read(cx).proposal_availability(
                            turn.id,
                            *turn.proposals.keys().next().unwrap(),
                            cx
                        ),
                        Ok(ProposalAvailability::Stale)
                    ));
                }
                if scene == 7 {
                    assert!(matches!(
                        e.service.read(cx).proposal_availability(
                            turn.id,
                            *turn.proposals.keys().next().unwrap(),
                            cx
                        ),
                        Ok(ProposalAvailability::DocumentClosed)
                    ));
                }
            });
        }
        let apply = cx.update(|_, cx| {
            let e = view.read(cx).episode.as_ref().unwrap();
            let service = e.service.clone();
            let turn = service.read(cx).snapshot().turns[0].id;
            let id = *service.read(cx).snapshot().turns[0]
                .proposals
                .keys()
                .next()
                .unwrap();
            service.update(cx, |s, cx| s.apply(turn, id, vec![0], cx))
        });
        cx.run_until_parked();
        drop(apply);
        cx.update(|_, cx| view.update(cx, |s, cx| s.undo(cx)));
        cx.run_until_parked();
        cx.update(|_, cx| {
            let e = view.read(cx).episode.as_ref().unwrap();
            assert_eq!(
                e.document
                    .as_ref()
                    .unwrap()
                    .read(cx)
                    .snapshot()
                    .document
                    .source(),
                BASE
            );
        });
        cx.update(|_, cx| {
            view.update(cx, |s, cx| {
                if let Some(e) = &s.episode {
                    e.service.update(cx, |s, cx| s.close(cx)).unwrap();
                }
                for e in &s.retired {
                    if !matches!(e.service.read(cx).snapshot().stage, Stage::Ended) {
                        let _ = e.service.update(cx, |s, cx| s.close(cx));
                    }
                }
            })
        });
        cx.run_until_parked();
        cx.update(|_, cx| {
            view.update(cx, |s, _| {
                s.episode = None;
                s.retired.clear();
            })
        });
        cx.run_until_parked();
        assert!(root.canonicalize().unwrap().starts_with(parent));
        std::fs::remove_dir_all(root).unwrap();
    }
}
