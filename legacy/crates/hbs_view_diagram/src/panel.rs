//! GPUI public observation/task APIs, pinned zed commit
//! e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/app/context.rs
//! (Apache-2.0). Written for this view; no upstream implementation copied.
use crate::{DiagramFrame, DiagramRow, PreparedDiagram, drawing, prepare_analysis};
use gpui::{
    AnyElement, App, Context, Entity, FocusHandle, Focusable, KeyBinding, Render, SharedString,
    Subscription, Task, WeakEntity, Window, actions, div, prelude::*, px,
};
use hbs_plan::Analysis;
use hbs_project::{
    derived::DerivedResult,
    revision::Freshness,
    selection::{Presence, SelectionModel},
    service::{OpenDocument, Project},
    workspace::Workspace,
};
use hbs_ui::{
    Button, FocusRegion, StatusLabel, StatusTone, UiAppearance, focus_handle,
    icons::Icon,
    list::{ListSelection, VirtualList},
    restore_hidden_focus,
    theme::Token,
};
use std::{cell::RefCell, rc::Rc, sync::Arc};

actions!(
    hbs_view_diagram,
    [
        Choose,
        NextSlot,
        PreviousSlot,
        NextCase,
        PreviousCase,
        ToggleDetails,
        CloseDetails
    ]
);
pub const DIAGRAM_CONTEXT: &str = "HbsDiagram";
// T066 decision 12: contextual keys; shell Ctrl-Alt and playback F keys untouched.
pub const KEYMAP: [&str; 7] = [
    "enter",
    "alt-down",
    "alt-up",
    "alt-pagedown",
    "alt-pageup",
    "alt-enter",
    "escape",
];
pub fn install_diagram_keymap(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(KEYMAP[0], Choose, Some("HbsDiagramList")),
        KeyBinding::new(KEYMAP[1], NextSlot, Some(DIAGRAM_CONTEXT)),
        KeyBinding::new(KEYMAP[2], PreviousSlot, Some(DIAGRAM_CONTEXT)),
        KeyBinding::new(KEYMAP[3], NextCase, Some(DIAGRAM_CONTEXT)),
        KeyBinding::new(KEYMAP[4], PreviousCase, Some(DIAGRAM_CONTEXT)),
        KeyBinding::new(KEYMAP[5], ToggleDetails, Some(DIAGRAM_CONTEXT)),
        KeyBinding::new(KEYMAP[6], CloseDetails, Some(DIAGRAM_CONTEXT)),
    ]);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagramState {
    NoDocument,
    Calculating,
    Current,
    Stale,
    Specimen,
}

#[derive(Default)]
struct Displayed {
    prepared: Option<Arc<PreparedDiagram>>,
    highlighted: Option<usize>,
    selected: Option<Arc<DiagramRow>>,
}

pub struct DiagramPanel {
    appearance: Entity<UiAppearance>,
    region: FocusRegion,
    pub(crate) list: Entity<VirtualList>,
    pub(crate) detail_list: Entity<VirtualList>,
    detail_toggle: FocusHandle,
    display: Rc<RefCell<Displayed>>,
    frame: Rc<RefCell<DiagramFrame>>,
    selection: Option<Entity<SelectionModel>>,
    selection_subscription: Option<Subscription>,
    workspace: Option<Entity<Workspace>>,
    document: Option<WeakEntity<OpenDocument>>,
    subscriptions: Vec<Subscription>,
    bound: Option<DerivedResult>,
    requested: Option<DerivedResult>,
    task: Option<Task<()>>,
    token: Arc<()>,
    state: DiagramState,
    detail_open: bool,
    heading: Option<SharedString>,
    status: Vec<SharedString>,
    selection_status: Option<SharedString>,
    error: Option<SharedString>,
}

impl Focusable for DiagramPanel {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.list.read(cx).focus_handle(cx)
    }
}

impl DiagramPanel {
    /// The caller creates the panel's focus region. This view registers no keys.
    pub fn new(
        project: Entity<Project>,
        document: Option<Entity<OpenDocument>>,
        appearance: Entity<UiAppearance>,
        region: FocusRegion,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let selection = project.read(cx).selection().clone();
        let mut panel = Self::empty(appearance, region, window, cx);
        panel.set_selection(Some(selection), window, cx);
        panel.set_document(document, window, cx);
        panel
    }

    pub(crate) fn for_workspace(
        workspace: Entity<Workspace>,
        appearance: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let region = FocusRegion::new(0, cx);
        let mut panel = Self::empty(appearance, region, window, cx);
        cx.observe_in(&workspace, window, |this, _, window, cx| {
            this.sync_workspace(window, cx)
        })
        .detach();
        panel.workspace = Some(workspace);
        panel.sync_workspace(window, cx);
        panel.update_status(cx);
        panel
    }

    fn sync_workspace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(workspace) = &self.workspace else {
            return;
        };
        let workspace = workspace.read(cx);
        let visible = workspace.visible().cloned();
        let selection = workspace
            .project()
            .map(|project| project.read(cx).selection().clone());
        if selection != self.selection {
            self.set_selection(selection, window, cx);
        }
        if visible.as_ref().map(Entity::downgrade) != self.document {
            self.set_document(visible, window, cx);
        }
    }

    fn set_selection(
        &mut self,
        selection: Option<Entity<SelectionModel>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selection_subscription = selection.as_ref().map(|selection| {
            cx.observe_in(selection, window, |this, _, window, cx| {
                this.sync_selection(window, cx)
            })
        });
        self.selection = selection;
        self.sync_selection(window, cx);
    }

    /// The same renderer without model observation, for a caller-owned in-memory
    /// Analysis. Preparing its display also runs in the background.
    pub fn from_analysis(
        analysis: Arc<Analysis>,
        heading: impl Into<SharedString>,
        appearance: Entity<UiAppearance>,
        region: FocusRegion,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut panel = Self::empty(appearance, region, window, cx);
        panel.set_analysis(analysis, heading, window, cx);
        panel
    }

    pub fn set_analysis(
        &mut self,
        analysis: Arc<Analysis>,
        heading: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.set_document(None, window, cx);
        self.heading = Some(heading.into());
        self.state = DiagramState::Calculating;
        self.prepare(analysis, None, window, cx);
        self.update_status(cx);
        cx.notify();
    }

    fn empty(
        appearance: Entity<UiAppearance>,
        region: FocusRegion,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let display: Rc<RefCell<Displayed>> = Rc::new(RefCell::new(Displayed::default()));
        let frame = Rc::new(RefCell::new(DiagramFrame::default()));
        let data = display.clone();
        let painted = frame.clone();
        let app_style = appearance.clone();
        let owner = cx.weak_entity();
        let list = cx.new(|cx| {
            VirtualList::new(
                0,
                "표시할 계획 행 없음",
                appearance.clone(),
                0,
                move |index, style, _, cx| {
                    let data = data.borrow();
                    let Some(prepared) = &data.prepared else {
                        return div().into_any_element();
                    };
                    let Some(row) = prepared.rows.get(index).cloned() else {
                        return div().into_any_element();
                    };
                    let original = Arc::downgrade(prepared);
                    let owner = owner.clone();
                    let content = drawing::row(
                        index,
                        row,
                        style,
                        app_style.clone(),
                        painted.clone(),
                        data.highlighted == Some(index),
                    );
                    let _ = cx;
                    div()
                        .id(("diagram-item", index))
                        .size_full()
                        .child(content)
                        .on_click(move |_, window, cx| {
                            let _ = owner.update(cx, |panel: &mut Self, cx| {
                                let same = panel.display.borrow().prepared.as_ref().is_some_and(
                                    |current| {
                                        original
                                            .upgrade()
                                            .is_some_and(|old| Arc::ptr_eq(&old, current))
                                    },
                                );
                                if same {
                                    panel.choose_index(index, window, cx);
                                }
                            });
                        })
                        .into_any_element()
                },
                cx,
            )
        });
        let data = display.clone();
        let detail_appearance = appearance.clone();
        list.update(cx, |list, cx| list.set_scrollbar(true, cx));
        let detail_list = cx.new(|cx| {
            VirtualList::new(
                0,
                "항목을 고르면 자세한 사실을 볼 수 있음",
                appearance.clone(),
                2,
                move |index, _, _, cx| {
                    let text = data
                        .borrow()
                        .selected
                        .as_ref()
                        .and_then(|row| row.detail(index))
                        .cloned();
                    match text {
                        Some(text) => {
                            drawing::detail_line(index, text, detail_appearance.clone(), cx)
                        }
                        None => div().into_any_element(),
                    }
                },
                cx,
            )
        });
        detail_list.update(cx, |list, cx| list.set_scrollbar(true, cx));
        cx.subscribe_in(&list, window, |this, _, event: &ListSelection, _, cx| {
            this.inspect(event.index, cx);
        })
        .detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        cx.on_release(|this, cx| {
            let mut display = this.display.borrow_mut();
            let retired = (
                display.prepared.take(),
                display.selected.take(),
                this.bound.take(),
                this.requested.take(),
            );
            cx.background_executor()
                .spawn(async move { drop(retired) })
                .detach();
        })
        .detach();
        Self {
            appearance,
            region,
            list,
            detail_list,
            detail_toggle: focus_handle(1, cx),
            display,
            frame,
            selection: None,
            selection_subscription: None,
            workspace: None,
            document: None,
            subscriptions: Vec::new(),
            bound: None,
            requested: None,
            task: None,
            token: Arc::new(()),
            state: DiagramState::NoDocument,
            detail_open: false,
            heading: None,
            status: Vec::new(),
            selection_status: None,
            error: None,
        }
    }

    /// Drop all observation subscriptions and weak document references on switch.
    /// Closing the project's document also clears this panel without retaining it.
    pub fn set_document(
        &mut self,
        document: Option<Entity<OpenDocument>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.subscriptions.clear();
        self.document = document.as_ref().map(Entity::downgrade);
        self.token = Arc::new(());
        self.task = None;
        self.heading = None;
        self.selection_status = None;
        self.error = None;
        let old_display = {
            let mut display = self.display.borrow_mut();
            (display.prepared.take(), display.selected.take())
        };
        let old = (self.bound.take(), self.requested.take(), old_display);
        cx.background_executor()
            .spawn(async move { drop(old) })
            .detach();
        self.display.borrow_mut().highlighted = None;
        self.list.update(cx, |list, cx| {
            list.clear_selection(cx);
            list.set_count(0, cx);
        });
        self.close_details(window, cx);
        self.detail_list
            .update(cx, |list, cx| list.set_count(0, cx));
        if let Some(document) = document {
            let derived = document.read(cx).derived().clone();
            self.subscriptions
                .push(cx.observe_in(&document, window, |this, _, window, cx| {
                    this.refresh(window, cx)
                }));
            self.subscriptions
                .push(cx.observe_in(&derived, window, |this, _, window, cx| {
                    this.refresh(window, cx)
                }));
            self.subscriptions.push(cx.observe_release_in(
                &document,
                window,
                |this, _, window, cx| this.set_document(None, window, cx),
            ));
            self.refresh(window, cx);
        } else {
            self.state = DiagramState::NoDocument;
            self.update_status(cx);
            cx.notify();
        }
    }

    pub fn state(&self) -> DiagramState {
        self.state
    }
    #[cfg(test)]
    pub(crate) fn set_test_fonts(
        &mut self,
        ui: hbs_ui::metrics::FontSize,
        content: hbs_ui::metrics::FontSize,
        cx: &mut Context<Self>,
    ) {
        self.appearance
            .update(cx, |appearance, cx| appearance.set_fonts(ui, content, cx));
    }
    pub fn prepared(&self) -> Option<Arc<PreparedDiagram>> {
        self.display.borrow().prepared.clone()
    }
    pub fn frame(&self) -> DiagramFrame {
        self.frame.borrow().clone()
    }
    pub fn highlighted(&self) -> Option<usize> {
        self.display.borrow().highlighted
    }

    fn current(&self, cx: &App) -> bool {
        let Some(document) = self.document.as_ref().and_then(WeakEntity::upgrade) else {
            return false;
        };
        let document = document.read(cx);
        let derived = document.derived().read(cx);
        self.bound.as_ref().is_some_and(|bound| {
            bound.stamp.freshness(&document.snapshot().stamp) == Freshness::Current
                && bound.stamp.freshness(derived.input_stamp()) == Freshness::Current
                && &bound.catalog_generation == derived.catalog_generation()
        })
    }

    pub(crate) fn refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.document.as_ref().and_then(WeakEntity::upgrade) else {
            self.set_document(None, window, cx);
            return;
        };
        let latest = document.read(cx).derived().read(cx).last_applied().cloned();
        self.state = if self.bound.is_none() {
            DiagramState::Calculating
        } else if self.current(cx) {
            DiagramState::Current
        } else {
            DiagramState::Stale
        };
        if let Some(latest) = latest {
            let already = self.requested.as_ref().is_some_and(|old| {
                old.stamp == latest.stamp && old.catalog_generation == latest.catalog_generation
            });
            if !already {
                self.prepare(latest.analysis.clone(), Some(latest), window, cx);
            }
        }
        self.sync_selection(window, cx);
        self.update_status(cx);
        cx.notify();
    }

    fn prepare(
        &mut self,
        analysis: Arc<Analysis>,
        bound: Option<DerivedResult>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let previous = std::mem::replace(&mut self.requested, bound.clone());
        cx.background_executor()
            .spawn(async move { drop(previous) })
            .detach();
        let token = Arc::new(());
        self.token = token.clone();
        let calculation = cx
            .background_executor()
            .spawn(async move { Arc::new(prepare_analysis(&analysis)) });
        self.task = Some(cx.spawn_in(window, async move |this, cx| {
            let prepared = calculation.await;
            let result = cx.update(|window, cx| {
                this.update(cx, |panel, cx| {
                    if Arc::ptr_eq(&panel.token, &token) {
                        panel.apply_prepared(prepared.clone(), bound.clone(), window, cx);
                    }
                })
            });
            // Closing the window/entity cancels observation, not an application
            // failure. Dispose large results on the background executor.
            let _ = result;
            cx.background_executor()
                .spawn(async move { drop((prepared, bound)) })
                .detach();
        }));
    }

    fn apply_prepared(
        &mut self,
        prepared: Arc<PreparedDiagram>,
        bound: Option<DerivedResult>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let old_selected_target = self
            .display
            .borrow()
            .selected
            .as_ref()
            .map(|row| row.target);
        let same_editor = match (&self.bound, &bound) {
            (Some(old), Some(new)) => {
                old.stamp.document_id() == new.stamp.document_id()
                    && old.stamp.editor_id() == new.stamp.editor_id()
            }
            (None, None) => true,
            _ => false,
        };
        let selected_target = old_selected_target.filter(|_| same_editor);
        let selected = selected_target.and_then(|target| prepared.index_of(target));
        if old_selected_target.is_some() && selected.is_none() {
            self.close_details(window, cx);
        }
        let previous = self.display.borrow_mut().prepared.replace(prepared.clone());
        let previous_bound = std::mem::replace(&mut self.bound, bound);
        cx.background_executor()
            .spawn(async move { drop((previous, previous_bound)) })
            .detach();
        self.list.update(cx, |list, cx| {
            list.clear_selection(cx);
            list.set_count(prepared.rows.len(), cx);
        });
        let old_selected = self.display.borrow_mut().selected.take();
        cx.background_executor()
            .spawn(async move { drop(old_selected) })
            .detach();
        self.detail_list.update(cx, |list, cx| {
            list.clear_selection(cx);
            list.set_count(0, cx);
        });
        self.state = if self.document.is_none() {
            DiagramState::Specimen
        } else if self.current(cx) {
            DiagramState::Current
        } else {
            DiagramState::Stale
        };
        if let Some(index) = selected {
            self.select_cursor(index, cx);
        }
        self.sync_selection(window, cx);
        self.update_status(cx);
        cx.notify();
    }

    fn update_status(&mut self, cx: &App) {
        // Fixed vocabulary: brief decisions 7–9; ux.md §3, 문서 03 §4 L58.
        let mut status = vec![
            "계획(Studio 계산)".into(),
            "증거 표시는 판정 완료가 아니다".into(),
        ];
        if let Some(heading) = &self.heading {
            status.push(heading.clone());
        }
        match self.state {
            DiagramState::NoDocument => status.push("보일 문서 없음".into()),
            DiagramState::Calculating => status.push("계산 중".into()),
            DiagramState::Stale => {
                if let Some(result) = &self.bound {
                    let before_reload = self
                        .document
                        .as_ref()
                        .and_then(WeakEntity::upgrade)
                        .is_some_and(|document| {
                            result.stamp.editor_id()
                                != document.read(cx).snapshot().stamp.editor_id()
                        });
                    let context = if before_reload {
                        "다시 읽기 전, "
                    } else {
                        ""
                    };
                    status.push(
                        format!(
                            "낡음({context}기준 {}) · 갱신 중 · 이전 결과이므로 공유 선택을 보낼 수 없음",
                            result.stamp.revision()
                        )
                        .into(),
                    );
                }
            }
            DiagramState::Current | DiagramState::Specimen => {}
        }
        if let Some(prepared) = &self.display.borrow().prepared {
            if let Some(catalog) = &prepared.catalog_status {
                status.push(catalog.clone());
            }
            if prepared.unknown_waits > 0 {
                status.push(
                    format!(
                        "대기 성격 제공 안 됨/미확정 {}행: 조건 대기인지 모름",
                        prepared.unknown_waits
                    )
                    .into(),
                );
            }
            if prepared.incomplete_order {
                status.push("순서가 불완전함: 전체 TC 범위의 자리 못 정한 행 참조".into());
            }
            if prepared.unverified {
                status.push("연동 미검증 · 계산 가정과 공급 근거는 자세한 사실에서 확인".into());
            }
        }
        self.status = status;
    }

    fn inspect(&mut self, index: usize, cx: &mut Context<Self>) {
        let selected = self
            .display
            .borrow()
            .prepared
            .as_ref()
            .and_then(|data| data.rows.get(index))
            .cloned();
        let count = selected.as_ref().map_or(0, |row| row.detail_count());
        self.display.borrow_mut().selected = selected;
        self.detail_list.update(cx, |list, cx| {
            list.clear_selection(cx);
            list.set_count(count, cx);
        });
        cx.notify();
    }

    fn select_cursor(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Err(error) = self.list.update(cx, |list, cx| list.select(index, cx)) {
            self.error = Some(format!("항목 이동 실패: {error}").into());
        }
        self.inspect(index, cx);
    }

    pub(crate) fn choose_index(
        &mut self,
        index: usize,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_cursor(index, cx);
        if !self.current(cx) {
            if self.document.is_some() {
                self.state = DiagramState::Stale;
                self.update_status(cx);
                cx.notify();
            }
            return;
        }
        let target = self
            .display
            .borrow()
            .prepared
            .as_ref()
            .and_then(|data| data.rows.get(index))
            .map(|row| row.target);
        if let (Some(target), Some(selection), Some(document)) = (
            target,
            &self.selection,
            self.document.as_ref().and_then(WeakEntity::upgrade),
        ) {
            let snapshot = document.read(cx).snapshot();
            let stamp = snapshot.stamp.clone();
            let document = snapshot.document.clone();
            selection.update(cx, |selection, cx| {
                selection.select(stamp, document, target, cx)
            });
        }
    }

    fn sync_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.display.borrow_mut().highlighted = None;
        self.selection_status = None;
        let selection = self
            .selection
            .as_ref()
            .and_then(|entity| entity.read(cx).selection())
            .cloned();
        if let Some(selection) = selection
            && let Some(bound) = &self.bound
            && selection.stamp == bound.stamp
        {
            match selection.presence {
                Presence::Checking | Presence::Missing => {
                    self.selection_status = Some(
                        if selection.presence == Presence::Checking {
                            "공유 선택 확인 중"
                        } else {
                            "공유 선택의 항목이 없음"
                        }
                        .into(),
                    );
                    self.list.update(cx, |list, cx| list.clear_selection(cx));
                    if selection.presence == Presence::Missing {
                        self.close_details(window, cx);
                        let old = self.display.borrow_mut().selected.take();
                        cx.background_executor()
                            .spawn(async move { drop(old) })
                            .detach();
                        self.detail_list
                            .update(cx, |list, cx| list.set_count(0, cx));
                    }
                }
                Presence::Present if self.current(cx) => {
                    let index = self
                        .display
                        .borrow()
                        .prepared
                        .as_ref()
                        .and_then(|data| data.index_of(selection.target));
                    self.display.borrow_mut().highlighted = index;
                    if let Some(index) = index {
                        self.select_cursor(index, cx);
                    }
                }
                Presence::Present => {}
            }
        }
        // Cursor and confirmed shared highlight are separate. Missing never
        // chooses a neighbor; it only removes the confirmed highlight.
        self.list.update(cx, |_, cx| cx.notify());
        cx.notify();
    }

    fn jump(&mut self, cases: bool, forward: bool, cx: &mut Context<Self>) {
        let current = self.list.read(cx).selected();
        let destination = self.display.borrow().prepared.as_ref().and_then(|data| {
            let headings = if cases { &data.cases } else { &data.slots };
            if forward {
                let start =
                    current.map_or(0, |index| headings.partition_point(|entry| *entry <= index));
                headings.get(start).copied()
            } else {
                let end = current.map_or(headings.len(), |index| {
                    headings.partition_point(|entry| *entry < index)
                });
                end.checked_sub(1)
                    .and_then(|index| headings.get(index))
                    .copied()
            }
        });
        if let Some(index) = destination {
            self.select_cursor(index, cx);
        }
    }

    fn toggle_details(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.detail_open {
            self.close_details(window, cx);
        } else {
            self.detail_open = true;
            window.focus(&self.detail_list.read(cx).focus_handle(cx), cx);
            cx.notify();
        }
    }
    fn close_details(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        restore_hidden_focus(
            &self.detail_list.read(cx).focus_handle(cx),
            &self.list.read(cx).focus_handle(cx),
            window,
            cx,
        );
        self.detail_open = false;
        cx.notify();
    }
}

impl Render for DiagramPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        // Only a fixed number of status labels and two list entities. Item
        // allocation and geometry are delegated to visible-list callbacks.
        *self.frame.borrow_mut() = DiagramFrame {
            status: self
                .status
                .iter()
                .chain(self.selection_status.iter())
                .chain(self.error.iter())
                .cloned()
                .collect(),
            rows: Vec::new(),
        };
        let mut header = div().flex().flex_col().flex_shrink_0().overflow_hidden();
        for text in self
            .status
            .iter()
            .chain(self.selection_status.iter())
            .chain(self.error.iter())
        {
            header = header.child(status_label(text.clone(), self.appearance.clone()));
        }
        let owner = cx.weak_entity();
        let mut content = div()
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .bg(style.theme.color(Token::EditorBackground))
            .child(header)
            .child(
                Button::new(
                    "diagram-details",
                    "자세한 사실 (Alt+Enter) · 슬롯 Alt+↑/↓ · TC Alt+PageUp/PageDown",
                    &self.detail_toggle,
                    self.appearance.clone(),
                )
                .on_activate(move |window, cx| {
                    let _ = owner.update(cx, |this, cx| this.toggle_details(window, cx));
                }),
            );
        let painted = self.frame.clone();
        let mut body = div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(
                gpui::canvas(
                    |_, _, _| {},
                    move |_, _, _, _| painted.borrow_mut().rows.clear(),
                )
                .absolute()
                .size_full(),
            )
            .child(
                div()
                    .key_context("HbsDiagramList")
                    .flex_1()
                    .min_h_0()
                    .child(self.list.clone()),
            );
        if self.detail_open {
            body = body.child(
                div()
                    .id("diagram-facts")
                    .debug_selector(|| "diagram-facts".into())
                    .h(px(style.metrics.rem_pixels(10.)))
                    .min_h_0()
                    .flex_shrink_0()
                    .child(self.detail_list.clone()),
            );
        }
        content = content.child(body);
        self.region
            .element("diagram", style, content)
            .size_full()
            .key_context(DIAGRAM_CONTEXT)
            .on_action(cx.listener(|this, _: &Choose, window, cx| {
                if let Some(index) = this.list.read(cx).selected() {
                    this.choose_index(index, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &NextSlot, _, cx| this.jump(false, true, cx)))
            .on_action(cx.listener(|this, _: &PreviousSlot, _, cx| this.jump(false, false, cx)))
            .on_action(cx.listener(|this, _: &NextCase, _, cx| this.jump(true, true, cx)))
            .on_action(cx.listener(|this, _: &PreviousCase, _, cx| this.jump(true, false, cx)))
            .on_action(
                cx.listener(|this, _: &ToggleDetails, window, cx| this.toggle_details(window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &CloseDetails, window, cx| this.close_details(window, cx)),
            )
    }
}

fn status_label(text: SharedString, appearance: Entity<UiAppearance>) -> AnyElement {
    match StatusLabel::new(text, Icon::Info, StatusTone::Info, appearance) {
        Ok(label) => label.into_any_element(),
        // This is an internal vocabulary error, not a fallback for user data.
        Err(error) => div()
            .child(format!("상태 문구 오류: {error}"))
            .into_any_element(),
    }
}
