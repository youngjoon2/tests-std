//! The sections `멈춘 까닭` and `이름` of the Inspect tab (package UXR-T1, `ux.md` 7.2): the verdict
//! lines that stopped the halt and the names of its place, each a table, with one selection over
//! both. Enter and a double press go to the row's line, Ctrl+C copies the row's words. The rows are
//! made with the panel's snapshot ([`crate::inspection`]) and only drawn here. They are few (the
//! engine's bound of names and [`crate::INSPECTION_ROWS_MAX`] verdict lines) and stand in the
//! tab's one scrolling column, so the list is not a virtual one.
use crate::inspection::{InspectMore, InspectRow, InspectRowKind};
use gpui::{
    Bounds, ClickEvent, Context, Div, Entity, EventEmitter, FocusHandle, KeyDownEvent, Pixels,
    Render, ScrollHandle, SharedString, Window, canvas, div, prelude::*, px,
};
use hbs_ui::{
    TruncatedLabel, UiAppearance, UiPhrase, UiStyle,
    metrics::Space,
    scrollbar::{ScrollAxis, Scrollbar},
    table::{TableHeaderStyle, list_key_target},
    theme::Token,
};
use std::{cell::RefCell, rc::Rc, sync::Arc};

/// A column: its title and its width at the default UI size. The flexible column takes the
/// rest, at least its width. Column widths, not spacing steps.
struct Column {
    title: UiPhrase,
    width: f32,
    flex: bool,
    code: bool,
}
const fn column(english: &'static str, korean: &'static str, width: f32) -> Column {
    Column {
        title: UiPhrase::new(english, korean),
        width,
        flex: false,
        code: false,
    }
}
const fn code(column: Column, flex: bool) -> Column {
    Column {
        code: true,
        flex,
        ..column
    }
}
const VERDICT_COLUMNS: [Column; 7] = [
    column("Verdict", "판정", 64.),
    code(column("Expected", "기대", 112.), true),
    code(column("Observed", "관측", 72.), false),
    column("Origin", "출처", 96.),
    column("Source", "원천", 80.),
    column("Clock", "시계", 96.),
    column("Line", "줄", 104.),
];
const NAME_COLUMNS: [Column; 5] = [
    column("Name", "이름", 112.),
    code(column("Value", "값", 96.), true),
    column("Origin", "출처", 96.),
    column("Source", "원천", 80.),
    column("Line", "줄", 104.),
];

/// The titles of the sections.
pub(crate) const STOPPED_BY: UiPhrase = UiPhrase::new("Stopped by", "멈춘 까닭");
pub(crate) const NAMES: UiPhrase = UiPhrase::new("Names", "이름");
/// The tooltip of the section `이름` (`ux.md` 7.2).
const NAMES_TIP: UiPhrase = UiPhrase::new(
    "A name's value has no time. Its evidence interval and clock are on that let line of the results.",
    "이름의 값에는 시각이 없다. 그 값의 증거 구간과 시계는 결과의 그 let 줄에 있다.",
);

/// A person asks for the line of a row: Enter on it or a double press.
pub(crate) struct RowActivated(pub usize);

pub(crate) struct InspectRows {
    look: Entity<UiAppearance>,
    focus: FocusHandle,
    rows: Arc<[InspectRow]>,
    more: InspectMore,
    selected: Option<usize>,
    /// The tab's scrolling column, which a key brings the selected row into view of.
    column: ScrollHandle,
    horizontal: ScrollHandle,
    bar: Scrollbar,
    /// Where each row was last painted.
    painted: Rc<RefCell<Vec<Option<Bounds<Pixels>>>>>,
}

impl EventEmitter<RowActivated> for InspectRows {}

impl InspectRows {
    pub fn new(
        look: Entity<UiAppearance>,
        column: ScrollHandle,
        tab: isize,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&look, |_, _, cx| cx.notify()).detach();
        let horizontal = ScrollHandle::new();
        Self {
            look,
            focus: hbs_ui::focus_handle(tab, cx),
            rows: Arc::from([]),
            more: InspectMore::default(),
            selected: None,
            column,
            bar: Scrollbar::new(ScrollAxis::Horizontal, horizontal.clone()),
            horizontal,
            painted: Rc::default(),
        }
    }

    /// Shows `rows`. The selection stays on the same row (the same kind and first cell of the
    /// same line); it goes when that row is gone.
    pub fn show(&mut self, rows: Arc<[InspectRow]>, more: InspectMore, cx: &mut Context<Self>) {
        if self.rows == rows && self.more == more {
            return;
        }
        let same = |a: &InspectRow, b: &InspectRow| {
            a.kind == b.kind
                && a.step == b.step
                && (a.kind != InspectRowKind::Name || a.cells.first() == b.cells.first())
        };
        self.selected = self
            .selected
            .and_then(|i| self.rows.get(i))
            .and_then(|was| rows.iter().position(|row| same(row, was)));
        self.rows = rows;
        self.more = more;
        self.painted.borrow_mut().clear();
        cx.notify();
    }

    pub fn rows(&self) -> &Arc<[InspectRow]> {
        &self.rows
    }

    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// Selects `row` and moves the tab's column so that it is in view as last painted.
    fn select(&mut self, row: usize, cx: &mut Context<Self>) {
        if row >= self.rows.len() {
            return;
        }
        self.selected = Some(row);
        if let Some(Some(at)) = self.painted.borrow().get(row) {
            let view = self.column.bounds();
            let mut offset = self.column.offset();
            if at.top() < view.top() {
                offset.y += view.top() - at.top();
            } else if at.bottom() > view.bottom() {
                offset.y -= at.bottom() - view.bottom();
            }
            self.column.set_offset(offset);
        }
        cx.notify();
    }

    fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        if key.modifiers == gpui::Modifiers::control() && key.key == "c" {
            if let Some(row) = self.selected.and_then(|i| self.rows.get(i)) {
                hbs_ui::clipboard::write_text(row.text.to_string(), cx);
                cx.stop_propagation();
            }
            return;
        }
        if key.modifiers != gpui::Modifiers::default() {
            return;
        }
        if key.key == "enter" {
            if let Some(row) = self.selected {
                if !event.is_held {
                    cx.emit(RowActivated(row));
                }
                cx.stop_propagation();
            }
            return;
        }
        let height = self.look.read(cx).snapshot().metrics.row_height();
        let view = f32::from(self.column.bounds().size.height);
        let page = (view / height).floor().max(1.) as usize;
        if let Some(row) = list_key_target(&key.key, self.selected, self.rows.len(), page) {
            self.select(row, cx);
            cx.stop_propagation();
        }
    }

    fn title(
        &self,
        id: &'static str,
        title: UiPhrase,
        tip: Option<UiPhrase>,
        style: UiStyle,
    ) -> Div {
        let label = TruncatedLabel::new(id, title.text(style.language), self.look.clone())
            .secondary()
            .font_weight(gpui::FontWeight::SEMIBOLD);
        div()
            .flex()
            .items_center()
            .h(px(style.metrics.row_height()))
            .px(style.metrics.start_line())
            .child(match tip {
                Some(tip) => label.with_tooltip(tip.text(style.language)),
                None => label,
            })
    }

    fn cell(column: &Column, style: UiStyle) -> Div {
        let cell = div()
            .min_w_0()
            .overflow_hidden()
            .pr(style.metrics.gap(Space::Gap));
        let width = style.metrics.scaled_px(column.width);
        if column.flex {
            cell.flex_1().min_w(width)
        } else {
            cell.flex_none().w(width)
        }
    }

    fn header(&self, columns: &[Column], style: UiStyle) -> Div {
        style
            .table_header(TableHeaderStyle::Readings)
            .px(style.metrics.start_line())
            .children(columns.iter().map(|column| {
                Self::cell(column, style)
                    .child(hbs_ui::painted_text(column.title.text(style.language)))
            }))
    }

    /// One row: its cells in `columns`, or its one cell across the section.
    fn row(
        &self,
        index: usize,
        columns: &[Column],
        style: UiStyle,
        focused: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let Some(row) = self.rows.get(index) else {
            return div().into_any_element();
        };
        let selected = self.selected == Some(index);
        let painted = self.painted.clone();
        let label = |column: usize, text: &SharedString| {
            TruncatedLabel::new(("inspect-cell", column), text.clone(), self.look.clone())
                .with_tooltip(row.text.clone())
        };
        let element = div()
            .id(("inspect-row", index))
            .debug_selector(move || format!("inspect-row-{index}"))
            .relative()
            .flex()
            .items_center()
            .w_full()
            .h(px(style.metrics.row_height()))
            .px(style.metrics.start_line())
            .when(selected, |row| row.bg(style.selected_row_color()))
            .when(!selected, |row| {
                row.hover(move |row| row.bg(style.theme.color(Token::GhostHover)))
            })
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                window.focus(&this.focus, cx);
                this.select(index, cx);
                // The row belongs to the frame of the press; the rows may have changed since.
                if event.click_count() >= 2 && index < this.rows.len() {
                    cx.emit(RowActivated(index));
                }
            }));
        let element = if columns.is_empty() {
            element.children(row.cells.iter().take(1).map(|text| label(0, text)))
        } else {
            element.children(columns.iter().zip(row.cells.iter()).enumerate().map(
                |(j, (column, text))| {
                    let text = label(j, text);
                    Self::cell(column, style)
                        .debug_selector(move || format!("inspect-row-{index}-{j}"))
                        .child(if column.code { text.code() } else { text })
                },
            ))
        };
        element
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        if selected {
                            style.paint_selected_row_outline(bounds, focused, window);
                        }
                        let mut painted = painted.borrow_mut();
                        if painted.len() <= index {
                            painted.resize(index + 1, None);
                        }
                        painted[index] = Some(bounds);
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .into_any_element()
    }

    /// The rows of `kind`, by their places among all.
    fn of(&self, kind: InspectRowKind) -> impl Iterator<Item = usize> + use<> {
        let rows = self.rows.clone();
        (0..rows.len()).filter(move |i| rows[*i].kind == kind)
    }

    fn more(&self, id: &'static str, words: Option<&SharedString>, style: UiStyle) -> Option<Div> {
        let words = words?;
        Some(
            div()
                .flex()
                .items_center()
                .h(px(style.metrics.row_height()))
                .px(style.metrics.start_line())
                .child(
                    TruncatedLabel::new(id, words.clone(), self.look.clone())
                        .secondary()
                        .color(Token::TextMuted),
                ),
        )
    }
}

impl Render for InspectRows {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.look.read(cx).snapshot();
        let focused = self.focus.is_focused(window);
        let ring = focused && window.last_input_was_keyboard();
        let mut sections = div().flex().flex_col().w_full();
        let mut columns_width = 0f32;
        let mut widen = |columns: &[Column]| {
            let total = columns.iter().map(|c| c.width).sum::<f32>();
            columns_width = columns_width.max(total);
        };
        let stop: Vec<usize> = self.of(InspectRowKind::Stop).collect();
        if !stop.is_empty() {
            sections = sections.child(self.title("inspect-stop-title", STOPPED_BY, None, style));
            for index in stop {
                sections = sections.child(self.row(index, &[], style, focused, cx));
            }
            let verdicts: Vec<usize> = self.of(InspectRowKind::Verdict).collect();
            if !verdicts.is_empty() {
                widen(&VERDICT_COLUMNS);
                sections = sections.child(self.header(&VERDICT_COLUMNS, style));
                for index in verdicts {
                    sections =
                        sections.child(self.row(index, &VERDICT_COLUMNS, style, focused, cx));
                }
            }
            sections =
                sections.children(self.more("inspect-stop-more", self.more.stop.as_ref(), style));
        }
        let names: Vec<usize> = self.of(InspectRowKind::Name).collect();
        if !names.is_empty() {
            widen(&NAME_COLUMNS);
            sections = sections
                .child(self.title("inspect-names-title", NAMES, Some(NAMES_TIP), style))
                .child(self.header(&NAME_COLUMNS, style));
            for index in names {
                sections = sections.child(self.row(index, &NAME_COLUMNS, style, focused, cx));
            }
            sections =
                sections.children(self.more("inspect-names-more", self.more.names.as_ref(), style));
        }
        let least = style.metrics.scaled_px(columns_width) + style.metrics.start_line() * 2.;
        hbs_ui::focus_scope("run-inspect-rows", &self.focus, style)
            .debug_selector(|| "run-inspect-rows".into())
            .relative()
            .flex_none()
            .w_full()
            .min_w_0()
            .border(px(style.metrics.line()))
            .border_color(style.theme.color(if ring {
                Token::BorderFocused
            } else {
                Token::BorderTransparent
            }))
            .on_key_down(cx.listener(Self::on_key))
            .child(
                div()
                    .id("inspect-rows-scroll")
                    .w_full()
                    .overflow_x_scroll()
                    .track_scroll(&self.horizontal)
                    .pb(style.metrics.gap(Space::Gap))
                    .child(sections.min_w(least)),
            )
            .child(self.bar.element(style))
    }
}
