use crate::presentation::{self, Action, Input, Prepared};
use gpui::{
    App, Context, Entity, FocusHandle, Focusable, Render, SharedString, Subscription, Task,
    WeakEntity, Window, div, prelude::*, px, svg,
};
use hbs_project::{
    inspection::{InspectionDocument, InspectionService},
    revision::DocumentId,
    service::{DocumentCommand, OpenDocument, OperationResult, Project},
    workspace::Workspace,
};
use hbs_ui::{
    Button, FocusRegion, TruncatedLabel, UiAppearance, focus_handle, icons::Icon,
    list::VirtualList, restore_hidden_focus, theme::Token,
};
use std::{cell::RefCell, rc::Rc, sync::Arc};

#[derive(Clone, Copy)]
pub(crate) enum List {
    Studio,
    Hilbench,
    Candidates,
}
impl List {
    fn rows(self, data: &Prepared) -> &[presentation::Row] {
        match self {
            Self::Studio => &data.studio,
            Self::Hilbench => &data.hilbench,
            Self::Candidates => &data.candidates,
        }
    }
}

pub struct ProblemsPanel {
    workspace: Entity<Workspace>,
    appearance: Entity<UiAppearance>,
    project: Option<WeakEntity<Project>>,
    document: Option<WeakEntity<OpenDocument>>,
    service: Option<Entity<InspectionService>>,
    fixture: Option<Entity<InspectionService>>,
    tracked: Vec<(DocumentId, WeakEntity<OpenDocument>)>,
    project_observation: Option<Subscription>,
    document_observations: Vec<Subscription>,
    service_observation: Option<Subscription>,
    region: FocusRegion,
    pub(crate) buttons: [FocusHandle; 3],
    pub(crate) lists: [Entity<VirtualList>; 3],
    pub(crate) display: Rc<RefCell<Arc<Prepared>>>,
    desired: Option<(Arc<()>, Input)>,
    generation: Arc<()>,
    working: bool,
    task: Option<Task<()>>,
    save_task: Option<Task<()>>,
    saving: bool,
    expanded: bool,
    chosen: Option<usize>,
    pub(crate) studio_status: SharedString,
    hilbench_status: SharedString,
    pub(crate) notice: SharedString,
}

impl Focusable for ProblemsPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.buttons[0].clone()
    }
}

impl ProblemsPanel {
    pub fn new(
        workspace: Entity<Workspace>,
        appearance: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::build(workspace, appearance, None, window, cx)
    }

    /// Explicit process-free specimen seam, also used by consumer tests.
    /// Always labels the panel as fake data. Production assembly uses `create`.
    /// This is never selected as a fallback when a RunService is unavailable.
    pub fn for_fixture(
        workspace: Entity<Workspace>,
        appearance: Entity<UiAppearance>,
        inspections: Entity<InspectionService>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::build(workspace, appearance, Some(inspections), window, cx)
    }

    fn build(
        workspace: Entity<Workspace>,
        appearance: Entity<UiAppearance>,
        fixture: Option<Entity<InspectionService>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let display = Rc::new(RefCell::new(Arc::new(Prepared::default())));
        let lists = [List::Studio, List::Hilbench, List::Candidates].map(|kind| {
            let data = display.clone();
            let painted = Rc::new(RefCell::new(std::sync::Weak::<Prepared>::new()));
            let painted_rows = painted.clone();
            let appearance = appearance.clone();
            let row_appearance = appearance.clone();
            let list = cx.new(|cx| {
                let mut list = VirtualList::new(
                    0,
                    "표시할 항목 없음(검사 통과를 뜻하지 않음)",
                    appearance,
                    3 + kind as isize,
                    move |index, style, _, _| {
                        let data = data.borrow();
                        *painted_rows.borrow_mut() = Arc::downgrade(&data);
                        let Some(row) = kind.rows(&data).get(index) else {
                            return div().into_any_element();
                        };
                        let content = div()
                            .flex()
                            .size_full()
                            .items_center()
                            .min_w_0()
                            .gap(px(style.metrics.space()))
                            .child(Icon::Info.draw(style.theme, Token::IconMuted, style.metrics))
                            .child(TruncatedLabel::new(
                                ("problem-text", index),
                                row.text.clone(),
                                row_appearance.clone(),
                            ));
                        if row.location.is_empty() {
                            content.into_any_element()
                        } else {
                            content
                                .child(
                                    div().w_1_2().min_w_0().flex().child(
                                        TruncatedLabel::new(
                                            ("problem-location", index),
                                            row.location.clone(),
                                            row_appearance.clone(),
                                        )
                                        .color(Token::TextMuted),
                                    ),
                                )
                                .into_any_element()
                        }
                    },
                    cx,
                );
                list.set_scrollbar(true, cx);
                list
            });
            cx.subscribe_in(&list, window, move |this, _, event, window, cx| {
                if painted
                    .borrow()
                    .upgrade()
                    .is_some_and(|seen| Arc::ptr_eq(&seen, &this.display.borrow()))
                {
                    this.choose(kind, event.index, window, cx);
                }
            })
            .detach();
            list
        });
        cx.observe_in(&workspace, window, |this, _, window, cx| {
            this.sync_workspace(window, cx)
        })
        .detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        cx.on_release(|this, cx| {
            this.untrack_all(cx);
            let data = std::mem::replace(
                &mut *this.display.borrow_mut(),
                Arc::new(Prepared::default()),
            );
            let desired = this.desired.take();
            cx.background_executor()
                .spawn(async move {
                    drop((data, desired));
                })
                .detach();
        })
        .detach();
        let mut panel = Self {
            workspace,
            appearance,
            project: None,
            document: None,
            service: None,
            fixture,
            tracked: Vec::new(),
            project_observation: None,
            document_observations: Vec::new(),
            service_observation: None,
            region: FocusRegion::new(0, cx),
            buttons: [
                focus_handle(0, cx),
                focus_handle(1, cx),
                focus_handle(2, cx),
            ],
            lists,
            display,
            desired: None,
            generation: Arc::new(()),
            working: false,
            task: None,
            save_task: None,
            saving: false,
            expanded: false,
            chosen: None,
            studio_status: "보일 문서 없음".into(),
            hilbench_status: "보일 문서 없음".into(),
            notice: "".into(),
        };
        panel.sync_workspace(window, cx);
        panel
    }

    fn untrack_all(&mut self, cx: &mut App) {
        if let Some(service) = &self.service {
            for (id, _) in self.tracked.drain(..) {
                service.update(cx, |s, cx| s.untrack(&id, cx));
            }
        }
    }

    fn sync_workspace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let project = self.workspace.read(cx).project().cloned();
        let project_changed =
            self.project.as_ref().map(|p| p.entity_id()) != project.as_ref().map(Entity::entity_id);
        if project_changed {
            self.untrack_all(cx);
            self.service_observation = None;
            self.service = None;
            self.project = project.as_ref().map(Entity::downgrade);
            self.project_observation = project.as_ref().map(|p| {
                cx.observe_in(p, window, |this, _, window, cx| {
                    this.sync_workspace(window, cx)
                })
            });
        }
        let service = self.fixture.clone().or_else(|| {
            let run = project.as_ref()?.read(cx).run()?.clone();
            Some(run.update(cx, |run, cx| run.inspections(cx)))
        });
        if self.service.as_ref().map(Entity::entity_id) != service.as_ref().map(Entity::entity_id) {
            self.untrack_all(cx);
            self.service_observation = service
                .as_ref()
                .map(|s| cx.observe_in(s, window, |this, _, window, cx| this.refresh(window, cx)));
            self.service = service;
        }
        // Track previously visible open documents until they close. Switching tabs
        // preserves their last result; replacing the project releases all entries.
        if let Some(service) = &self.service {
            let open = project.as_ref().map(|p| {
                p.read(cx)
                    .documents()
                    .iter()
                    .map(Entity::entity_id)
                    .collect::<Vec<_>>()
            });
            self.tracked.retain(|(id, document)| {
                let keep = open
                    .as_ref()
                    .is_some_and(|docs| docs.contains(&document.entity_id()));
                if !keep {
                    service.update(cx, |s, cx| s.untrack(id, cx));
                }
                keep
            });
        }
        let document = self.workspace.read(cx).visible().cloned();
        let document_changed = self.document.as_ref().map(|d| d.entity_id())
            != document.as_ref().map(Entity::entity_id);
        if document_changed || project_changed {
            self.document_observations.clear();
            self.document = document.as_ref().map(Entity::downgrade);
            self.chosen = None;
            self.notice = "".into();
            self.clear_lists(window, cx);
            if let Some(document) = &document {
                self.document_observations.push(cx.observe_in(
                    document,
                    window,
                    |this, _, window, cx| this.refresh(window, cx),
                ));
                let derived = document.read(cx).derived().clone();
                self.document_observations.push(cx.observe_in(
                    &derived,
                    window,
                    |this, _, window, cx| this.refresh(window, cx),
                ));
            }
        }
        if let (Some(document), Some(service)) = (document, &self.service) {
            let id = document.read(cx).snapshot().stamp.document_id().clone();
            if !self.tracked.iter().any(|(tracked, _)| tracked == &id) {
                service.update(cx, |s, cx| {
                    s.track(InspectionDocument::Csv(document.clone()), cx)
                });
                self.tracked.push((id, document.downgrade()));
            }
        }
        self.refresh(window, cx);
    }

    fn clear_lists(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let candidate_focus = self.lists[2].read(cx).focus_handle(cx);
        let main_focus = self.lists[1].read(cx).focus_handle(cx);
        restore_hidden_focus(&candidate_focus, &main_focus, window, cx);
        for list in &self.lists {
            list.update(cx, |list, cx| {
                list.clear_selection(cx);
                list.set_count(0, cx);
            });
        }
        let retired = std::mem::replace(
            &mut *self.display.borrow_mut(),
            Arc::new(Prepared::default()),
        );
        cx.background_executor()
            .spawn(async move {
                drop(retired);
            })
            .detach();
    }

    pub(crate) fn refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let document = self.document.as_ref().and_then(WeakEntity::upgrade);
        let snapshot = document.as_ref().map(|d| d.read(cx).snapshot());
        let current = snapshot.map(|s| s.stamp.clone());
        let derived = document.as_ref().map(|d| d.read(cx).derived().read(cx));
        let inspection = current
            .as_ref()
            .and_then(|stamp| self.service.as_ref()?.read(cx).state(stamp.document_id()))
            .cloned();
        let same_result = inspection
            .as_ref()
            .and_then(|s| s.result.as_ref())
            .zip(self.display.borrow().result.as_ref())
            .is_some_and(|(a, b)| Arc::ptr_eq(a, b));
        if !same_result {
            self.chosen = None;
        }
        let input = Input {
            current: current.clone(),
            derived: derived.and_then(|d| d.last_applied()).cloned(),
            studio_freshness: derived.and_then(|d| d.last_freshness()),
            updating: derived.is_some_and(|d| d.is_updating()),
            inspection,
            expanded: self.expanded,
            chosen: self.chosen,
            previous: self.display.borrow().clone(),
        };
        // Update freshness immediately, even while a large text projection is busy.
        let displayed = self.display.borrow();
        self.studio_status = match (&displayed.studio_stamp, &current) {
            (Some(stamp), Some(current)) => presentation::revision_label(
                stamp,
                current,
                input.studio_freshness == Some(hbs_project::revision::Freshness::Stale)
                    || displayed.studio_generation.as_ref()
                        != derived.map(|d| d.catalog_generation()),
            )
            .into(),
            (_, Some(_)) => "결과 없음 · 갱신 중".into(),
            _ => "보일 문서 없음".into(),
        };
        if input.updating {
            self.studio_status = format!("{} · 갱신 중", self.studio_status).into();
        }
        self.hilbench_status = match (&displayed.result, &current) {
            (Some(result), Some(current)) => {
                presentation::revision_label(&result.stamp, current, false).into()
            }
            (_, Some(_)) => "결과 없음 · 연동 미검증".into(),
            _ => "보일 문서 없음".into(),
        };
        if input.inspection.as_ref().is_some_and(|s| s.in_progress) {
            self.hilbench_status = format!("진행 중 · {}", self.hilbench_status).into();
        }
        drop(displayed);
        self.generation = Arc::new(());
        let retired = self.desired.replace((self.generation.clone(), input));
        cx.background_executor()
            .spawn(async move {
                drop(retired);
            })
            .detach();
        self.start_job(window, cx);
        cx.notify();
    }

    fn start_job(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.working {
            return;
        }
        let Some((generation, input)) = self.desired.take() else {
            return;
        };
        self.working = true;
        let work = cx
            .background_executor()
            .spawn(async move { Arc::new(presentation::prepare(input)) });
        self.task = Some(cx.spawn_in(window, async move |this, cx| {
            let prepared = work.await;
            let _ = cx.update(|window, cx| {
                this.update(cx, |panel, cx| {
                    panel.working = false;
                    if Arc::ptr_eq(&panel.generation, &generation) {
                        if prepared.candidates.is_empty() {
                            restore_hidden_focus(
                                &panel.lists[2].read(cx).focus_handle(cx),
                                &panel.lists[1].read(cx).focus_handle(cx),
                                window,
                                cx,
                            );
                        }
                        // Do not auto-select a candidate or transfer the previous index
                        // into a replacement diagnostic list.
                        for (kind, list) in [List::Studio, List::Hilbench, List::Candidates]
                            .into_iter()
                            .zip(&panel.lists)
                        {
                            list.update(cx, |list, cx| {
                                if !prepared.unchanged[kind as usize] {
                                    list.clear_selection(cx);
                                }
                                list.set_count(kind.rows(&prepared).len(), cx);
                            });
                        }
                        panel.studio_status = prepared.studio_status.clone();
                        panel.hilbench_status = prepared.hilbench_status.clone();
                        let retired =
                            std::mem::replace(&mut *panel.display.borrow_mut(), prepared.clone());
                        cx.background_executor()
                            .spawn(async move {
                                drop(retired);
                            })
                            .detach();
                    }
                    panel.start_job(window, cx);
                    cx.notify();
                })
            });
            cx.background_executor()
                .spawn(async move {
                    drop(prepared);
                })
                .detach();
        }));
    }

    fn current_document(&self, cx: &App) -> Option<Entity<OpenDocument>> {
        let visible = self.workspace.read(cx).visible()?;
        (self.document.as_ref()?.entity_id() == visible.entity_id()).then(|| visible.clone())
    }

    pub(crate) fn choose(
        &mut self,
        kind: List,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(document) = self.current_document(cx) else {
            return;
        };
        let current = document.read(cx).snapshot();
        let displayed = self.display.borrow().clone();
        let Some(row) = kind.rows(&displayed).get(index) else {
            return;
        };
        let same_result = self
            .service
            .as_ref()
            .and_then(|s| s.read(cx).state(current.stamp.document_id()))
            .is_some_and(|s| {
                s.result
                    .as_ref()
                    .zip(displayed.result.as_ref())
                    .is_some_and(|(a, b)| Arc::ptr_eq(a, b))
            });
        if !matches!(kind, List::Studio)
            && !same_result
            && (row.diagnostic.is_some() || row.action != Action::None)
        {
            self.notice = "검사 결과가 바뀜: 새 결과에서 다시 선택".into();
            cx.notify();
            return;
        }
        let permitted = match kind {
            List::Studio => displayed.studio_stamp.as_ref().is_some_and(|s| {
                s.document_id() == current.stamp.document_id()
                    && s.editor_id() == current.stamp.editor_id()
            }),
            _ => {
                displayed.current.as_ref() == Some(&current.stamp)
                    && (!matches!(kind, List::Candidates) || self.chosen == displayed.chosen)
                    && self
                        .service
                        .as_ref()
                        .and_then(|s| s.read(cx).state(current.stamp.document_id()))
                        .is_some_and(|s| {
                            s.current_links(&current.stamp).is_some()
                                && s.result
                                    .as_ref()
                                    .zip(displayed.result.as_ref())
                                    .is_some_and(|(a, b)| Arc::ptr_eq(a, b))
                        })
            }
        };
        match row.action {
            Action::Candidates(_) => {
                self.notice = "모호: 후보를 골라야 행이 선택됨".into();
            }
            Action::Select(target) if permitted => {
                let stamp = current.stamp.clone();
                let source = current.document.clone();
                if let Some(project) = self.workspace.read(cx).project() {
                    let selection = project.read(cx).selection().clone();
                    selection.update(cx, |selection, cx| {
                        selection.select(stamp, source, target, cx)
                    });
                    self.notice = row.location.clone();
                }
            }
            Action::Select(_) => {
                self.notice = match kind {
                    List::Studio => "다시 읽기 전 결과: 행 이동 안 됨".into(),
                    _ => "연결 준비 중: 현재 문서에 맞는 연결을 기다림".into(),
                }
            }
            Action::None => self.notice = row.location.clone(),
        }
        if matches!(kind, List::Hilbench)
            && let Some(diagnostic) = row.diagnostic
        {
            if self.chosen != Some(diagnostic) {
                restore_hidden_focus(
                    &self.lists[2].read(cx).focus_handle(cx),
                    &self.lists[1].read(cx).focus_handle(cx),
                    window,
                    cx,
                );
                self.lists[2].update(cx, |list, cx| {
                    list.clear_selection(cx);
                    list.set_count(0, cx);
                });
            }
            self.chosen = Some(diagnostic);
            self.refresh(window, cx);
        }
        cx.notify();
    }

    pub(crate) fn request(&mut self, save: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.saving {
            return;
        }
        let (Some(document), Some(service)) = (self.current_document(cx), self.service.clone())
        else {
            return;
        };
        let id = document.read(cx).snapshot().stamp.document_id().clone();
        let state = service.read(cx).state(&id);
        let enabled = if save {
            presentation::can_save(state)
        } else {
            presentation::can_request(state)
        };
        if !enabled {
            return;
        }
        self.notice = "".into();
        if !save {
            if let Err(error) = service.update(cx, |s, cx| s.request(&id, cx)) {
                self.notice = error.to_string().into();
            }
            self.refresh(window, cx);
            return;
        }
        self.saving = true;
        let editor = document.read(cx).snapshot().stamp.clone();
        let operation = document.read(cx).submit(DocumentCommand::Save);
        let workspace = self.workspace.downgrade();
        self.save_task = Some(cx.spawn_in(window, async move |this, cx| {
            let receipt = operation.await;
            let _ = cx.update(|window, cx| {
                this.update(cx, |panel, cx| {
                    panel.saving = false;
                    match receipt {
                        Ok(receipt) if matches!(receipt.result, OperationResult::Saved(Ok(_))) => {
                            // A close/reload/project switch while saving must not inspect
                            // an unrelated editor, even if the path and revision match.
                            let active = workspace
                                .upgrade()
                                .and_then(|w| w.read(cx).visible().cloned());
                            let same = active.as_ref().is_some_and(|d| {
                                let stamp = &d.read(cx).snapshot().stamp;
                                stamp.document_id() == editor.document_id()
                                    && stamp.editor_id() == editor.editor_id()
                            }) && panel
                                .service
                                .as_ref()
                                .is_some_and(|s| s.entity_id() == service.entity_id());
                            if same {
                                if let Err(error) = service.update(cx, |s, cx| s.request(&id, cx)) {
                                    panel.notice = error.to_string().into();
                                }
                            } else {
                                panel.notice = "저장 뒤 보이는 문서가 바뀜: 검사 요청 안 함".into();
                            }
                        }
                        Ok(receipt) => {
                            panel.notice =
                                format!("저장 실패·충돌: {:?} · 검사 요청 안 함", receipt.result)
                                    .into()
                        }
                        Err(error) => {
                            panel.notice = format!("저장 실패: {error} · 검사 요청 안 함").into()
                        }
                    }
                    panel.refresh(window, cx);
                })
            });
        }));
        cx.notify();
    }

    fn toggle_raw(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.expanded = !self.expanded;
        self.refresh(window, cx);
    }
}

impl Render for ProblemsPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let data = self.display.borrow();
        let state = self.current_document(cx).and_then(|d| {
            let id = d.read(cx).snapshot().stamp.document_id().clone();
            self.service.as_ref()?.read(cx).state(&id).map(|s| {
                (
                    presentation::can_request(Some(s)),
                    presentation::can_save(Some(s)),
                    s.in_progress,
                )
            })
        });
        let owner = cx.weak_entity();
        let save_owner = owner.clone();
        let raw_owner = owner.clone();
        let controls = div()
            .flex()
            .flex_shrink_0()
            .child(
                Button::new(
                    "inspect",
                    "hilbench 검사",
                    &self.buttons[0],
                    self.appearance.clone(),
                )
                .disabled(self.saving || !state.is_some_and(|s| s.0))
                .on_activate(move |w, cx| {
                    let _ = owner.update(cx, |p, cx| p.request(false, w, cx));
                }),
            )
            .child(
                Button::new(
                    "save-inspect",
                    "저장 후 검사",
                    &self.buttons[1],
                    self.appearance.clone(),
                )
                .disabled(self.saving || !state.is_some_and(|s| s.1))
                .on_activate(move |w, cx| {
                    let _ = save_owner.update(cx, |p, cx| p.request(true, w, cx));
                }),
            )
            .child(
                Button::new(
                    "raw-inspection",
                    if self.expanded {
                        "원문 접기"
                    } else {
                        "원문 펼치기"
                    },
                    &self.buttons[2],
                    self.appearance.clone(),
                )
                .on_activate(move |w, cx| {
                    let _ = raw_owner.update(cx, |p, cx| p.toggle_raw(w, cx));
                }),
            )
            .child(TruncatedLabel::new(
                "availability",
                if self.saving {
                    "저장 중: 성공 확인 뒤 검사".into()
                } else if state.is_some_and(|s| s.2) {
                    "사용 불가(진행 중)".into()
                } else if self.working {
                    "사용 가능 여부 표시 갱신 중".into()
                } else {
                    data.availability.clone()
                },
                self.appearance.clone(),
            ));
        let heading = |id, icon, title: &'static str, status: SharedString| {
            div()
                .flex()
                .flex_shrink_0()
                .h(px(style.metrics.row_height()))
                .items_center()
                .child(icon)
                .child(title)
                .child(TruncatedLabel::new(id, status, self.appearance.clone()))
        };
        let studio = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(heading(
                "studio-status",
                Icon::Search
                    .draw(style.theme, Token::Icon, style.metrics)
                    .into_any_element(),
                "Studio 검사",
                self.studio_status.clone(),
            ))
            .child(div().flex_1().min_h_0().child(self.lists[0].clone()));
        // Original local vector, no external asset dependency. The kit does not
        // contain a shield; all colors/sizes still come from its theme tokens.
        let shield = svg()
            .data(include_bytes!("../assets/shield.svg").as_slice())
            .size(px(style.metrics.icon_size()))
            .text_color(style.theme.color(Token::Icon))
            .into_any_element();
        let mut hilbench = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .border_l_1()
            .border_color(style.theme.color(Token::Border))
            .child(heading(
                "hilbench-status",
                shield,
                "hilbench 검사",
                self.hilbench_status.clone(),
            ))
            .child(div().flex_1().min_h_0().child(self.lists[1].clone()));
        if !data.candidates.is_empty() {
            hilbench = hilbench
                .child(div().flex_shrink_0().child(data.detail_title.clone()))
                .child(div().flex_1().min_h_0().child(self.lists[2].clone()));
        }
        let mut content = div()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .bg(style.theme.color(Token::PanelBackground))
            .font_family(hbs_ui::metrics::FONT_FAMILY)
            .text_size(px(style.metrics.ui_font_size()))
            .text_color(style.theme.color(Token::Text));
        if self.fixture.is_some() {
            content = content.child(
                div()
                    .flex_shrink_0()
                    .child("가짜 자료 · 개발용 견본 · 실제 hilbench 아님"),
            );
        }
        content = content.child(controls).child(
            div()
                .flex()
                .flex_1()
                .min_h_0()
                .child(studio)
                .child(hilbench),
        );
        if !self.notice.is_empty() {
            content = content.child(TruncatedLabel::new(
                "problem-notice",
                self.notice.clone(),
                self.appearance.clone(),
            ));
        }
        if self.working {
            content = content.child(div().flex_shrink_0().child("표시 갱신 중"));
        }
        self.region.element("problems", style, content).size_full()
    }
}
