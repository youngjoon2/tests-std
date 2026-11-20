//! A virtualized tree over the rows its caller gives (contract 46; S1-CG plan 3.3,
//! `hbs_ui.md` 46.18).
//!
//! The caller gives the visible rows in order with their depth; the part owns neither the
//! hierarchy nor the expansion state. It reports selection, toggle requests and activation
//! as events.
//
// The uniform-list and paint-probe API patterns are adapted from
// https://github.com/zed-industries/zed, e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/elements/{uniform_list,canvas,div}.rs (Apache-2.0), as this kit's list.
// See ../NOTICE.md. Row checks, keys and the frame record are original.

use crate::{
    TruncatedLabel, UiAppearance,
    icons::Icon,
    metrics::FONT_FAMILY,
    table::{list_key_target, page_rows},
    theme::Token,
};
use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, Entity, EventEmitter, FocusHandle, Focusable,
    KeyDownEvent, Pixels, Render, ScrollStrategy, SharedString, UniformListScrollHandle, Window,
    canvas, div, prelude::*, px, uniform_list,
};
use std::{cell::RefCell, collections::HashMap, fmt, ops::Range, rc::Rc};

/// One visible row. `expanded` is `None` for a leaf, `Some(state)` for a row that can expand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeRow {
    pub id: SharedString,
    pub depth: u16,
    pub label: SharedString,
    pub detail: Option<SharedString>,
    pub icon: Option<Icon>,
    pub expanded: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeError {
    DuplicateId { index: usize },
    DepthJump { index: usize },
    EmptyLabel { index: usize },
    UnknownId,
}

impl fmt::Display for TreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateId { index } => write!(f, "행 {index}의 식별이 앞의 행과 같습니다"),
            Self::DepthJump { index } => write!(
                f,
                "행 {index}의 깊이가 맞지 않습니다: 첫 행은 0이고, 다음 행은 앞 행보다 한 단계까지만 깊어집니다"
            ),
            Self::EmptyLabel { index } => write!(f, "행 {index}의 이름이 비어 있습니다"),
            Self::UnknownId => f.write_str("그 식별의 행이 없습니다"),
        }
    }
}

impl std::error::Error for TreeError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeEvent {
    Selected { id: SharedString },
    ToggleRequested { id: SharedString, expand: bool },
    Activated { id: SharedString },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeRowFrame {
    pub index: usize,
    pub bounds: Bounds<Pixels>,
    pub depth: u16,
    pub expanded: Option<bool>,
    pub selected: bool,
}

/// What the last paint submitted; not a reading of the screen. Empty until a paint.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TreeFrame {
    pub constructed: usize,
    pub rows: Vec<TreeRowFrame>,
    pub viewport: Option<Bounds<Pixels>>,
    pub empty: bool,
}

/// Fixed-height, virtualized rows of a tree with one keyboard selection, kept by id.
///
/// The parent gives it a bounded height. The list keys move the selection; `right`,
/// `left`, `enter` and `space` request toggles, move to a child or a parent, and activate a
/// leaf. A press selects, a press on the chevron requests the toggle, a double press
/// activates. The part reports; the caller owns the hierarchy and the expansion state.
pub struct Tree {
    rows: Vec<TreeRow>,
    /// The row of each id; prepared by `set_rows`.
    index: HashMap<SharedString, usize>,
    /// The nearest earlier row one level up, for each row; prepared by `set_rows`.
    parents: Vec<Option<usize>>,
    selected: Option<usize>,
    empty_label: SharedString,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    frame: Rc<RefCell<TreeFrame>>,
}

impl EventEmitter<TreeEvent> for Tree {}

impl Focusable for Tree {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Tree {
    /// An idle tree without rows and without a selection.
    pub fn new(
        empty_label: impl Into<SharedString>,
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&appearance, |this: &mut Self, _, cx| {
            // A new row height invalidates the pixel offset; keep the selection in view.
            if let Some(index) = this.selected {
                this.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
            }
            cx.notify();
        })
        .detach();
        Self {
            rows: Vec::new(),
            index: HashMap::new(),
            parents: Vec::new(),
            selected: None,
            empty_label: empty_label.into(),
            appearance,
            focus: crate::focus_handle(tab_index, cx),
            scroll: UniformListScrollHandle::new(),
            frame: Rc::new(RefCell::new(TreeFrame::default())),
        }
    }

    /// The id of the selected row.
    pub fn selected(&self) -> Option<SharedString> {
        self.selected.map(|index| self.rows[index].id.clone())
    }

    pub fn frame(&self) -> TreeFrame {
        self.frame.borrow().clone()
    }

    /// Replaces the visible rows. Checked row by row before anything changes, and refused as
    /// a whole at the first fault: a first row deeper than 0 or a row more than one level
    /// deeper than the row before (`DepthJump`), an id of an earlier row (`DuplicateId`), a
    /// label that is empty or only white space (`EmptyLabel`). The selection survives by id;
    /// a selected id that is gone becomes `None` without an event.
    pub fn set_rows(
        &mut self,
        rows: Vec<TreeRow>,
        cx: &mut Context<Self>,
    ) -> Result<(), TreeError> {
        let mut index = HashMap::with_capacity(rows.len());
        let mut parents = Vec::with_capacity(rows.len());
        // The nearest earlier row of each depth up to the current one.
        let mut ancestors: Vec<usize> = Vec::new();
        for (at, row) in rows.iter().enumerate() {
            let depth = usize::from(row.depth);
            if depth > ancestors.len() {
                return Err(TreeError::DepthJump { index: at });
            }
            if index.insert(row.id.clone(), at).is_some() {
                return Err(TreeError::DuplicateId { index: at });
            }
            if row.label.trim().is_empty() {
                return Err(TreeError::EmptyLabel { index: at });
            }
            ancestors.truncate(depth);
            parents.push(ancestors.last().copied());
            ancestors.push(at);
        }
        let selected = self
            .selected
            .and_then(|old| index.get(&self.rows[old].id).copied());
        self.rows = rows;
        self.index = index;
        self.parents = parents;
        self.selected = selected;
        if let Some(index) = selected {
            self.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
        }
        cx.notify();
        Ok(())
    }

    /// Selects the row with `id` and brings it into view; `UnknownId` when no row has it,
    /// and nothing changes. Emits `Selected` when the selection changed.
    pub fn select(&mut self, id: &str, cx: &mut Context<Self>) -> Result<(), TreeError> {
        let index = *self.index.get(id).ok_or(TreeError::UnknownId)?;
        self.select_index(index, cx);
        Ok(())
    }

    fn select_index(&mut self, index: usize, cx: &mut Context<Self>) {
        let changed = self.selected != Some(index);
        self.selected = Some(index);
        self.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
        if changed {
            cx.emit(TreeEvent::Selected {
                id: self.rows[index].id.clone(),
            });
        }
        cx.notify();
    }

    fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let m = event.keystroke.modifiers;
        if m.control || m.alt || m.platform || m.function || m.shift {
            return;
        }
        let key = event.keystroke.key.as_str();
        if matches!(key, "right" | "left" | "enter" | "space") {
            let Some(index) = self.selected else {
                return;
            };
            let row = &self.rows[index];
            let id = row.id.clone();
            match (key, row.expanded) {
                ("right", Some(false)) => cx.emit(TreeEvent::ToggleRequested { id, expand: true }),
                ("right", Some(true)) => {
                    let depth = row.depth;
                    if self
                        .rows
                        .get(index + 1)
                        .is_some_and(|child| child.depth == depth + 1)
                    {
                        self.select_index(index + 1, cx);
                    }
                }
                ("left", Some(true)) => cx.emit(TreeEvent::ToggleRequested { id, expand: false }),
                ("left", _) => {
                    if let Some(parent) = self.parents[index] {
                        self.select_index(parent, cx);
                    }
                }
                ("enter" | "space", Some(expanded)) if !event.is_held => {
                    cx.emit(TreeEvent::ToggleRequested {
                        id,
                        expand: !expanded,
                    })
                }
                ("enter" | "space", None) if !event.is_held => cx.emit(TreeEvent::Activated { id }),
                _ => {}
            }
            cx.stop_propagation();
            return;
        }
        let page = page_rows(self.frame.borrow().viewport, &self.appearance, cx);
        if let Some(index) = list_key_target(key, self.selected, self.rows.len(), page) {
            self.select_index(index, cx);
            cx.stop_propagation();
        }
    }

    fn render_rows(
        &mut self,
        range: Range<usize>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        self.frame.borrow_mut().constructed += range.len();
        range
            .filter_map(|index| {
                let row = self.rows.get(index)?;
                let selected = self.selected == Some(index);
                let depth = row.depth;
                let expanded = row.expanded;
                let id = row.id.clone();
                let mut chevron = div()
                    .id(("tree-chevron", index))
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .size(px(metrics.icon_size()));
                if let Some(open) = expanded {
                    // The shape tells the state: down when expanded, right when collapsed.
                    chevron = chevron
                        .cursor_pointer()
                        .child(if open { Icon::Down } else { Icon::Next }.draw(
                            theme,
                            Token::Icon,
                            metrics,
                        ))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            window.focus(&this.focus, cx);
                            cx.emit(TreeEvent::ToggleRequested {
                                id: id.clone(),
                                expand: !open,
                            });
                            cx.stop_propagation();
                        }));
                }
                let painted = self.frame.clone();
                let mut element = div()
                    .id(index)
                    .relative()
                    .w_full()
                    .h(px(metrics.row_height()))
                    .overflow_hidden()
                    .flex()
                    .items_center()
                    .gap(px(metrics.space()))
                    .pl(px(metrics.padding() + metrics.rem_pixels(f32::from(depth))))
                    .pr(px(metrics.padding()))
                    .bg(theme.color(if selected {
                        Token::GhostSelected
                    } else {
                        Token::GhostBackground
                    }))
                    .hover(move |element| element.bg(theme.color(Token::GhostHover)))
                    .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                        window.focus(&this.focus, cx);
                        // The row belongs to the frame of the press; the rows may have
                        // changed since, so the index is checked again.
                        if index < this.rows.len() {
                            this.select_index(index, cx);
                            if event.click_count() >= 2 {
                                let id = this.rows[index].id.clone();
                                cx.emit(TreeEvent::Activated { id });
                            }
                        }
                    }))
                    .child(chevron);
                if let Some(icon) = row.icon {
                    element = element.child(div().flex().flex_shrink_0().child(icon.draw(
                        theme,
                        Token::Icon,
                        metrics,
                    )));
                }
                element = element.child(
                    TruncatedLabel::new(
                        ("tree-label", index),
                        row.label.clone(),
                        self.appearance.clone(),
                    )
                    .content_style(true),
                );
                if let Some(detail) = &row.detail {
                    element = element.child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .text_color(theme.color(Token::TextMuted))
                            .child(detail.clone()),
                    );
                }
                Some(
                    element
                        .child(
                            canvas(
                                |_, _, _| {},
                                move |bounds, _, _, _| {
                                    painted.borrow_mut().rows.push(TreeRowFrame {
                                        index,
                                        bounds,
                                        depth,
                                        expanded,
                                        selected,
                                    })
                                },
                            )
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full(),
                        )
                        .into_any_element(),
                )
            })
            .collect()
    }
}

impl Render for Tree {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        *self.frame.borrow_mut() = TreeFrame {
            empty: self.rows.is_empty(),
            ..TreeFrame::default()
        };
        let viewport = self.frame.clone();
        let mut root = div()
            .id("tree")
            .track_focus(&self.focus)
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(theme.color(Token::PanelBackground))
            .text_color(theme.color(Token::Text))
            .font_family(FONT_FAMILY)
            .text_size(px(metrics.content_font_size()))
            // The largest content font (24) still fits the smallest row (2 * 12), as in the
            // kit's list.
            .line_height(px(metrics.content_font_size()))
            .border(px(metrics.line()))
            .border_color(theme.color(if self.focus.is_focused(window) {
                Token::BorderFocused
            } else {
                Token::BorderTransparent
            }))
            .on_key_down(cx.listener(Self::on_key))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, _, _| viewport.borrow_mut().viewport = Some(bounds),
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            );
        root = if self.rows.is_empty() {
            root.child(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(theme.color(Token::TextMuted))
                    .child(self.empty_label.clone()),
            )
        } else {
            root.child(
                uniform_list(
                    "tree-rows",
                    self.rows.len(),
                    cx.processor(Self::render_rows),
                )
                .track_scroll(&self.scroll)
                .flex_1()
                .min_h_0()
                .w_full(),
            )
        };
        root
    }
}
