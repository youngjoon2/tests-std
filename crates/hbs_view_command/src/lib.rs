//! Selected-row command information for a shell `Region::Right` panel.
//!
//! Assembly: `Panel::new("command", "명령 설명", Region::Right,
//! move |window, cx| hbs_view_command::create(workspace, supply, appearance, window, cx))`.
//! Keep the supplied Workspace/KnowledgeSupply alive in assembly. The view never
//! creates settings, knowledge, appearance, or IO services. It has no app key
//! bindings: install the application's bindings before `install_text_input_keymap`.
mod presentation;

use gpui::{
    App, Context, Entity, FocusHandle, IntoElement, Render, SharedString, Subscription, Window,
    div, prelude::*, px,
};
use hbs_project::{
    knowledge::{CardResult, CardState, KnowledgeState, KnowledgeSupply, LoadedKnowledge},
    revision::RevisionStamp,
    selection::{SelectionModel, SelectionSnapshot},
    service::OpenDocument,
    workspace::Workspace,
};
use hbs_ui::{
    Button, FocusRegion, TruncatedLabel, UiAppearance, focus_handle, icons::Icon,
    list::VirtualList, theme::Token,
};
use presentation::{CommandData, DisplayRow};
use std::{cell::RefCell, rc::Rc, sync::Arc};

type Rows = Arc<Vec<DisplayRow>>;
type RowStore = Rc<RefCell<Rows>>;

#[derive(Clone)]
struct SourceKey {
    stamp: Option<RevisionStamp>,
    selection: Option<SelectionSnapshot>,
    knowledge: Option<Arc<LoadedKnowledge>>,
    state: KnowledgeState,
    failure: Option<Arc<hbs_project::knowledge::KnowledgeFailure>>,
    has_project: bool,
}
fn same_arc<T>(a: &Option<Arc<T>>, b: &Option<Arc<T>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    }
}
impl PartialEq for SourceKey {
    fn eq(&self, other: &Self) -> bool {
        self.stamp == other.stamp
            && self.selection == other.selection
            && same_arc(&self.knowledge, &other.knowledge)
            && self.state == other.state
            && same_arc(&self.failure, &other.failure)
            && self.has_project == other.has_project
    }
}

/// A renderable panel. All unbounded preparation and retired row destruction run
/// on the background executor. Only observations and explicit retry issue work.
pub struct CommandPanel {
    workspace: Entity<Workspace>,
    supply: Entity<KnowledgeSupply>,
    appearance: Entity<UiAppearance>,
    document: Option<Entity<OpenDocument>>,
    selection: Option<Entity<SelectionModel>>,
    document_observer: Option<Subscription>,
    selection_observer: Option<Subscription>,
    source: Option<SourceKey>,
    generation: Arc<()>,
    card_generation: Arc<()>,
    data: CommandData,
    command_rows: RowStore,
    body_rows: RowStore,
    command_list: Entity<VirtualList>,
    body_list: Entity<VirtualList>,
    result: Option<Arc<CardResult>>,
    requested: Option<(Arc<LoadedKnowledge>, usize, Option<SelectionSnapshot>)>,
    card_status: SharedString,
    retry_message: SharedString,
    retry_available: bool,
    retry_focus: FocusHandle,
    region: FocusRegion,
}

/// Captures directly in the shell's `(window, cx)` factory; no key registration needed.
pub fn create(
    workspace: Entity<Workspace>,
    supply: Entity<KnowledgeSupply>,
    appearance: Entity<UiAppearance>,
    _window: &mut Window,
    cx: &mut App,
) -> Entity<CommandPanel> {
    let panel = cx.new(|cx| CommandPanel::new(workspace, supply, appearance, cx));
    panel.update(cx, |this, cx| this.refresh(cx));
    panel
}

fn make_list(
    rows: RowStore,
    appearance: Entity<UiAppearance>,
    order: isize,
    cx: &mut App,
) -> Entity<VirtualList> {
    cx.new(|cx| {
        let labels = appearance.clone();
        let mut list = VirtualList::new(
            0,
            "표시할 항목 없음",
            appearance,
            order,
            move |index, style, _, _| {
                let rows = rows.borrow();
                let mut element = div()
                    .flex()
                    .size_full()
                    .items_center()
                    .gap(px(style.metrics.space()));
                if let Some(row) = rows.get(index) {
                    if !row.content {
                        element = element.child(Icon::Info.draw(
                            style.theme,
                            Token::IconMuted,
                            style.metrics,
                        ));
                    }
                    element = element.child(
                        TruncatedLabel::new(("value", index), row.text.clone(), labels.clone())
                            .content_style(row.content),
                    );
                    if let Some(right) = &row.beside {
                        element = element.child(
                            TruncatedLabel::new(("params", index), right.clone(), labels.clone())
                                .content_style(true),
                        );
                    }
                }
                element.into_any_element()
            },
            cx,
        );
        list.set_scrollbar(true, cx);
        list
    })
}

impl CommandPanel {
    fn new(
        workspace: Entity<Workspace>,
        supply: Entity<KnowledgeSupply>,
        appearance: Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&workspace, |this, _, cx| this.refresh(cx))
            .detach();
        cx.observe(&supply, |this, _, cx| this.refresh(cx)).detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        cx.on_release(|this, cx| {
            let commands = std::mem::take(&mut *this.command_rows.borrow_mut());
            let body = std::mem::take(&mut *this.body_rows.borrow_mut());
            let data = std::mem::take(&mut this.data);
            let result = this.result.take();
            let source = this.source.take();
            let requested = this.requested.take();
            cx.background_executor()
                .spawn(async move {
                    drop((commands, body, data, result, source, requested));
                })
                .detach();
        })
        .detach();
        let command_rows = Rc::new(RefCell::new(Arc::new(Vec::new())));
        let body_rows = Rc::new(RefCell::new(Arc::new(Vec::new())));
        Self {
            command_list: make_list(command_rows.clone(), appearance.clone(), 0, cx),
            body_list: make_list(body_rows.clone(), appearance.clone(), 1, cx),
            command_rows,
            body_rows,
            workspace,
            supply,
            appearance,
            document: None,
            selection: None,
            document_observer: None,
            selection_observer: None,
            source: None,
            generation: Arc::new(()),
            card_generation: Arc::new(()),
            data: CommandData::default(),
            result: None,
            requested: None,
            card_status: presentation::SELECT_ROW.into(),
            retry_message: "".into(),
            retry_available: false,
            retry_focus: focus_handle(2, cx),
            region: FocusRegion::new(0, cx),
        }
    }

    fn replace_rows(
        store: &RowStore,
        list: &Entity<VirtualList>,
        rows: Rows,
        cx: &mut Context<Self>,
    ) {
        let count = rows.len();
        let retired = store.replace(rows);
        cx.background_spawn(async move {
            drop(retired);
        })
        .detach();
        list.update(cx, |list, cx| {
            list.clear_selection(cx);
            list.set_count(count, cx);
        });
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let workspace = self.workspace.read(cx);
        let document = workspace.visible().cloned();
        let selection = workspace.project().map(|p| p.read(cx).selection().clone());
        if self.document != document {
            self.document_observer = document
                .as_ref()
                .map(|doc| cx.observe(doc, |this, _, cx| this.refresh(cx)));
            self.document = document;
        }
        if self.selection != selection {
            self.selection_observer = selection
                .as_ref()
                .map(|s| cx.observe(s, |this, _, cx| this.refresh(cx)));
            self.selection = selection;
        }
        let document = self
            .document
            .as_ref()
            .map(|d| d.read(cx).snapshot().clone());
        let selected = self
            .selection
            .as_ref()
            .and_then(|s| s.read(cx).selection().cloned());
        let supply = self.supply.read(cx).snapshot().clone();
        let key = SourceKey {
            stamp: document.as_ref().map(|d| d.stamp.clone()),
            selection: selected.clone(),
            knowledge: supply.loaded.clone(),
            state: supply.state.clone(),
            failure: supply.failure.clone(),
            has_project: supply.has_project,
        };
        if self.source.as_ref() != Some(&key) {
            // Clear prior command content synchronously. Old-card provenance is
            // retained only for a reload of the same selected row, always stale.
            let same_selection = self
                .source
                .as_ref()
                .is_some_and(|old| old.stamp == key.stamp && old.selection == key.selection);
            if !same_selection {
                self.requested = None;
                self.clear_card(cx);
                self.data.banner = "명령 설명 · 정보 준비 중".into();
            }
            let retired_source = self.source.replace(key);
            cx.background_spawn(async move {
                drop(retired_source);
            })
            .detach();
            let token = Arc::new(());
            self.generation = token.clone();
            self.data.input = None;
            Self::replace_rows(
                &self.command_rows,
                &self.command_list,
                Arc::new(vec![DisplayRow::new("고른 명령의 정보 준비 중")]),
                cx,
            );
            let task = cx.background_spawn(async move {
                presentation::command_data(document, selected, supply)
            });
            cx.spawn(async move |view, cx| {
                let data = task.await;
                let mut data = Some(data);
                let _ = view.update(cx, |this, cx| {
                    if !Arc::ptr_eq(&this.generation, &token) {
                        return;
                    }
                    // Re-read inputs before publishing even if their observation
                    // callbacks have not run yet.
                    this.refresh(cx);
                    if !Arc::ptr_eq(&this.generation, &token) {
                        return;
                    }
                    if let Some(data) = data.take() {
                        this.publish(data, cx);
                    }
                });
                if let Some(data) = data {
                    cx.background_executor()
                        .spawn(async move {
                            drop(data);
                        })
                        .detach();
                }
            })
            .detach();
        }
        self.refresh_card(cx);
        cx.notify();
    }

    fn publish(&mut self, data: CommandData, cx: &mut Context<Self>) {
        Self::replace_rows(
            &self.command_rows,
            &self.command_list,
            data.rows.clone(),
            cx,
        );
        let old = std::mem::replace(&mut self.data, data);
        cx.background_spawn(async move {
            drop(old);
        })
        .detach();
        if let (Some(input), Some(index), Some(source)) =
            (&self.data.input, self.data.index, &self.source)
        {
            if source.state == KnowledgeState::Loaded
                && let Some(knowledge) = &source.knowledge
            {
                let same = self.requested.as_ref().is_some_and(|(k, i, selection)| {
                    Arc::ptr_eq(k, knowledge) && *i == index && *selection == source.selection
                });
                if !same {
                    self.requested = Some((knowledge.clone(), index, source.selection.clone()));
                    self.retry_message = "".into();
                    self.supply
                        .update(cx, |s, cx| s.request_card(input.clone(), cx));
                }
            } else if self.requested.is_none() {
                self.card_status = hbs_project::knowledge::CardUnavailable::KnowledgeReloading
                    .description()
                    .into();
            }
        } else {
            self.requested = None;
            self.clear_card(cx);
            self.card_status = self.data.card_reason.clone();
        }
        self.refresh_card(cx);
        cx.notify();
    }

    fn clear_card(&mut self, cx: &mut Context<Self>) {
        self.card_generation = Arc::new(());
        let retired = self.result.take();
        cx.background_spawn(async move {
            drop(retired);
        })
        .detach();
        Self::replace_rows(&self.body_rows, &self.body_list, Arc::new(Vec::new()), cx);
        self.card_status = presentation::SELECT_ROW.into();
        self.retry_available = false;
        self.retry_message = "".into();
    }

    fn refresh_card(&mut self, cx: &mut Context<Self>) {
        if self.requested.is_none() {
            return;
        }
        let supply = self.supply.read(cx);
        let card = supply.card_snapshot();
        self.retry_available = card.state == CardState::Failed;
        self.card_status = if card.stale {
            format!(
                "KB 카드: 낡음 · 지식이 바뀜. 새 요청의 결과로 바뀝니다{}",
                card.unavailable
                    .map_or(String::new(), |r| format!(" · {}", r.description()))
            )
            .into()
        } else {
            match card.state {
                CardState::Absent => "KB 카드: 요청 전".into(),
                CardState::Querying => "KB 카드: 조회 중".into(),
                CardState::Received => "KB 카드: 받음".into(),
                CardState::Failed => "KB 카드: 실패 · 원인과 원문을 아래에 표시함".into(),
                CardState::Unavailable => card
                    .unavailable
                    .map_or("KB 카드: 사용 불가 (이유 제공 안 됨)", |r| {
                        r.description()
                    })
                    .into(),
            }
        };
        let result = card.result.clone();
        if same_arc(&self.result, &result) {
            return;
        }
        let retired = std::mem::replace(&mut self.result, result.clone());
        cx.background_spawn(async move {
            drop(retired);
        })
        .detach();
        self.card_generation = Arc::new(());
        Self::replace_rows(&self.body_rows, &self.body_list, Arc::new(Vec::new()), cx);
        if let Some(result) = result {
            let token = self.card_generation.clone();
            let task = cx.background_spawn(async move { presentation::card_rows(&result) });
            cx.spawn(async move |view, cx| {
                let rows = task.await;
                let mut rows = Some(rows);
                let _ = view.update(cx, |this, cx| {
                    this.refresh(cx);
                    if Arc::ptr_eq(&token, &this.card_generation)
                        && let Some(rows) = rows.take()
                    {
                        Self::replace_rows(&this.body_rows, &this.body_list, rows, cx);
                        cx.notify();
                    }
                });
                if let Some(rows) = rows {
                    cx.background_executor()
                        .spawn(async move {
                            drop(rows);
                        })
                        .detach();
                }
            })
            .detach();
        }
    }

    fn retry(&mut self, cx: &mut Context<Self>) {
        let accepted = self.supply.update(cx, |s, cx| s.retry_card(cx));
        self.retry_message = if accepted {
            "다시 시도 접수됨"
        } else {
            "다시 시도 접수 안 됨: 현재 선택·지식·카드 상태가 바뀌었거나 조회 중입니다"
        }
        .into();
        self.refresh(cx);
    }
}

impl Render for CommandPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.retry_available {
            hbs_ui::restore_hidden_focus(
                &self.retry_focus,
                &self.region.focus_handle(),
                window,
                cx,
            );
        }
        let style = self.appearance.read(cx).snapshot();
        let line = |id, text| {
            div()
                .h(px(style.metrics.row_height()))
                .flex_shrink_0()
                .flex()
                .items_center()
                .child(Icon::Info.draw(style.theme, Token::Icon, style.metrics))
                .child(TruncatedLabel::new(id, text, self.appearance.clone()))
        };
        let mut content = div()
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .bg(style.theme.color(Token::PanelBackground))
            .child(line("command-heading", self.data.banner.clone()))
            .child(div().flex_1().min_h_0().child(self.command_list.clone()))
            .child(line("card-status", self.card_status.clone()));
        if self.retry_available {
            let weak = cx.weak_entity();
            content = content.child(
                Button::new(
                    "retry-card",
                    "다시 시도",
                    &self.retry_focus,
                    self.appearance.clone(),
                )
                .icon(Icon::Refresh)
                .on_activate(move |_, cx| {
                    let _ = weak.update(cx, |this, cx| this.retry(cx));
                }),
            );
        }
        if !self.retry_message.is_empty() {
            content = content.child(line("retry-message", self.retry_message.clone()));
        }
        content = content.child(div().flex_1().min_h_0().child(self.body_list.clone()));
        self.region
            .element("command-panel", style, content)
            .size_full()
    }
}

#[cfg(test)]
mod tests;
