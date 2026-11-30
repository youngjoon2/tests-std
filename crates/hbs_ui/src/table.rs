//! A virtualized table with a fixed header row (contract 46; S1-CG plan 3.3, `hbs_ui.md`
//! 46.17).
//!
//! Fixed-height rows built like the kit's `VirtualList`: the caller's data is not copied,
//! the cell callback is called for visible rows only, one keyboard selection. Columns are a
//! checked value ([`TableColumns`]), so the entity constructor cannot fail.
//
// The uniform-list and paint-probe API patterns are adapted from
// https://github.com/zed-industries/zed, e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/elements/{uniform_list,canvas,div}.rs (Apache-2.0), as this kit's list.
// See ../NOTICE.md. Columns, keys and the frame record are original.

use crate::{
    TruncatedLabel, UiAppearance, UiStyle,
    metrics::FONT_FAMILY,
    scrollbar::{ScrollAxis, Scrollbar},
    theme::Token,
};
use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, Div, Entity, EventEmitter, FocusHandle,
    Focusable, KeyDownEvent, Pixels, Render, ScrollHandle, ScrollStrategy, SharedString,
    UniformListScrollHandle, Window, canvas, div, prelude::*, px, uniform_list,
};
use std::{cell::RefCell, ops::Range, rc::Rc};

type CellRenderer = dyn Fn(usize, usize, UiStyle, &mut Window, &mut App) -> AnyElement;

/// Data grids use bold body text and column separators. Reading tables use muted
/// secondary text. Both keep a fixed header and virtualize the body.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableHeaderStyle {
    #[default]
    Readings,
    Data,
}

impl UiStyle {
    /// Header row for the virtual table and views with their own reading rows.
    pub fn table_header(self, kind: TableHeaderStyle) -> Div {
        let data = kind == TableHeaderStyle::Data;
        div()
            .flex()
            .items_center()
            .flex_shrink_0()
            .w_full()
            .overflow_hidden()
            .h(px(self.metrics.row_height()))
            .bg(self.theme.color(if data {
                Token::TabBarBackground
            } else {
                Token::PanelBackground
            }))
            .font_family(FONT_FAMILY)
            .font_weight(if data {
                gpui::FontWeight::SEMIBOLD
            } else {
                gpui::FontWeight::MEDIUM
            })
            .text_size(px(if data {
                self.metrics.body_size()
            } else {
                self.metrics.secondary_size()
            }))
            .text_color(self.theme.color(Token::TextMuted))
            .border_b_1()
            .border_color(self.theme.color(Token::BorderVariant))
    }
}

/// The width of a column: a fixed number of rem, or a share of what the fixed columns leave.
#[derive(Clone, Debug, PartialEq)]
pub enum ColumnWidth {
    Rem(f32),
    Flex,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableColumn {
    pub id: SharedString,
    pub title: SharedString,
    pub width: ColumnWidth,
}

/// Columns checked by [`TableColumns::new`].
#[derive(Clone, Debug, PartialEq)]
pub struct TableColumns {
    columns: Vec<TableColumn>,
}

impl TableColumns {
    /// Checks the columns in order and refuses the first fault: no column at all; then per
    /// column, a title that is empty or only white space, an id an earlier column has, a rem
    /// width that is not a positive finite number.
    pub fn new(columns: Vec<TableColumn>) -> Result<TableColumns, TableError> {
        if columns.is_empty() {
            return Err(TableError::NoColumns);
        }
        for (index, column) in columns.iter().enumerate() {
            if column.title.trim().is_empty() {
                return Err(TableError::EmptyTitle { index });
            }
            if columns[..index].iter().any(|before| before.id == column.id) {
                return Err(TableError::DuplicateColumn { index });
            }
            if let ColumnWidth::Rem(rem) = column.width
                && !(rem.is_finite() && rem > 0.)
            {
                return Err(TableError::Width { index });
            }
        }
        Ok(TableColumns { columns })
    }

    pub fn as_slice(&self) -> &[TableColumn] {
        &self.columns
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableError {
    NoColumns,
    EmptyTitle { index: usize },
    DuplicateColumn { index: usize },
    Width { index: usize },
    RowOutOfRange { row: usize, count: usize },
}

impl TableError {
    pub fn message_in(&self, lang: crate::UiLanguage) -> String {
        match self {
            Self::NoColumns => lang
                .label("The table has no columns", "표에 열이 없습니다")
                .into(),
            Self::EmptyTitle { index } => crate::ui_format!(
                lang,
                "The title of column {index} is empty",
                "열 {index}의 제목이 비어 있습니다"
            ),
            Self::DuplicateColumn { index } => crate::ui_format!(
                lang,
                "Column {index} has the id of an earlier column",
                "열 {index}의 식별이 앞의 열과 같습니다"
            ),
            Self::Width { index } => crate::ui_format!(
                lang,
                "The width of column {index} is not a positive finite rem value",
                "열 {index}의 너비가 양의 유한한 rem 값이 아닙니다"
            ),
            Self::RowOutOfRange { row, count } => crate::ui_format!(
                lang,
                "Row {row} is outside the {count} rows",
                "행 번호 {row}는 행 {count}개의 밖에 있습니다"
            ),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableEvent {
    Selected { row: usize },
    Activated { row: usize },
}

/// What the last paint submitted; not a reading of the screen. Empty until a paint.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableFrame {
    pub constructed_rows: usize,
    pub header: Option<Bounds<Pixels>>,
    pub columns: Vec<Bounds<Pixels>>,
    pub rows: Vec<(usize, Bounds<Pixels>)>,
    pub selected: Option<usize>,
    pub viewport: Option<Bounds<Pixels>>,
    pub empty: bool,
}

/// A fixed header row over fixed-height, virtualized rows with one keyboard selection.
///
/// The parent gives it a bounded height. Keys as the kit's list (`up`, `down`, `home`,
/// `end`, `pageup`, `pagedown`) move the selection and bring it into view; `enter` activates
/// the selected row. A press selects a row, a double press activates it, the wheel scrolls.
pub struct Table {
    header_style: TableHeaderStyle,
    right_aligned_headers: std::collections::BTreeSet<usize>,
    columns: TableColumns,
    row_count: usize,
    selected: Option<usize>,
    empty_label: SharedString,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    horizontal: ScrollHandle,
    vertical_bar: Scrollbar,
    horizontal_bar: Scrollbar,
    min_width_rem: f32,
    cell: Rc<CellRenderer>,
    row_background: Box<dyn Fn(usize) -> Token>,
    frame: Rc<RefCell<TableFrame>>,
}

impl EventEmitter<TableEvent> for Table {}

impl Focusable for Table {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Table {
    /// An idle table of `row_count` rows without a selection. `cell(row, column, ..)` builds
    /// the content of one cell; it is called for visible rows only, inside the table's
    /// drawing (it must not read or update the table), and must be cheap.
    pub fn new(
        columns: TableColumns,
        row_count: usize,
        empty_label: impl Into<SharedString>,
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        cell: impl Fn(usize, usize, UiStyle, &mut Window, &mut App) -> AnyElement + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = crate::focus_handle(tab_index, cx);
        Self::with_focus(columns, row_count, empty_label, appearance, focus, cell, cx)
    }

    /// Builds a table for a view that keeps keyboard focus while switching presentations.
    pub fn with_focus(
        columns: TableColumns,
        row_count: usize,
        empty_label: impl Into<SharedString>,
        appearance: Entity<UiAppearance>,
        focus: FocusHandle,
        cell: impl Fn(usize, usize, UiStyle, &mut Window, &mut App) -> AnyElement + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&appearance, |this: &mut Self, _, cx| {
            // A new row height invalidates the pixel offset; keep the selection in view.
            if let Some(row) = this.selected {
                this.scroll.scroll_to_item(row, ScrollStrategy::Nearest);
            }
            cx.notify();
        })
        .detach();
        let scroll = UniformListScrollHandle::new();
        let horizontal = ScrollHandle::new();
        Self {
            columns,
            row_count,
            selected: None,
            empty_label: empty_label.into(),
            header_style: TableHeaderStyle::Readings,
            right_aligned_headers: Default::default(),
            appearance,
            focus,
            vertical_bar: Scrollbar::new(ScrollAxis::Vertical, scroll.clone()),
            horizontal_bar: Scrollbar::new(ScrollAxis::Horizontal, horizontal.clone()),
            scroll,
            horizontal,
            min_width_rem: 0.,
            cell: Rc::new(cell),
            row_background: Box::new(|_| Token::GhostBackground),
            frame: Rc::new(RefCell::new(TableFrame::default())),
        }
    }

    /// The base colour for the entire row, including cell padding and unused width.
    /// Called only for rows the virtual list builds. Hover and selection take precedence.
    pub fn with_row_background(mut self, background: impl Fn(usize) -> Token + 'static) -> Self {
        self.row_background = Box::new(background);
        self
    }

    pub fn with_header_style(mut self, style: TableHeaderStyle) -> Self {
        self.header_style = style;
        self
    }

    /// The minimum width of the full header and body in UI rem. A narrower viewport
    /// scrolls the two together. Flexible columns share any width left by fixed columns.
    pub fn with_min_width_rem(mut self, width: f32) -> Self {
        self.min_width_rem = width;
        self
    }

    /// Align a column name to the right edge, for instance above right-aligned row numbers.
    pub fn with_right_aligned_header(mut self, column: usize) -> Self {
        self.right_aligned_headers.insert(column);
        self
    }

    pub fn row_count(&self) -> usize {
        self.row_count
    }

    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    pub fn frame(&self) -> TableFrame {
        self.frame.borrow().clone()
    }

    /// Changes the number of rows; a selection the new count removes becomes `None`. The
    /// caller owns what a row means; it clears the selection itself before reordering.
    pub fn set_row_count(
        &mut self,
        count: usize,
        cx: &mut Context<Self>,
    ) -> Result<(), TableError> {
        self.row_count = count;
        if self.selected.is_some_and(|row| row >= count) {
            self.selected = None;
        }
        cx.notify();
        Ok(())
    }

    /// Selects an existing row and brings it into view; `RowOutOfRange` otherwise, and
    /// nothing changes. Emits `Selected` when the selection changed.
    pub fn select(&mut self, row: usize, cx: &mut Context<Self>) -> Result<(), TableError> {
        if row >= self.row_count {
            return Err(TableError::RowOutOfRange {
                row,
                count: self.row_count,
            });
        }
        let changed = self.selected != Some(row);
        self.selected = Some(row);
        self.scroll.scroll_to_item(row, ScrollStrategy::Nearest);
        if changed {
            cx.emit(TableEvent::Selected { row });
        }
        cx.notify();
        Ok(())
    }

    fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let m = event.keystroke.modifiers;
        if m.control || m.alt || m.platform || m.function || m.shift {
            return;
        }
        let key = event.keystroke.key.as_str();
        if key == "enter" {
            if let Some(row) = self.selected {
                if !event.is_held {
                    cx.emit(TableEvent::Activated { row });
                }
                cx.stop_propagation();
            }
            return;
        }
        let page = page_rows(self.frame.borrow().viewport, &self.appearance, cx);
        if let Some(row) = list_key_target(key, self.selected, self.row_count, page)
            && self.select(row, cx).is_ok()
        {
            cx.stop_propagation();
        }
    }

    fn rows(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        self.frame.borrow_mut().constructed_rows += range.len();
        range
            .map(|row| {
                let painted = self.frame.clone();
                let selected = self.selected == Some(row);
                let mut element = div()
                    .id(row)
                    .relative()
                    .w_full()
                    .h(px(metrics.row_height()))
                    .overflow_hidden()
                    .flex()
                    .bg(if selected {
                        style.selected_row_color()
                    } else {
                        theme.color((self.row_background)(row))
                    })
                    .when(!selected, |row| {
                        row.hover(move |row| row.bg(theme.color(Token::GhostHover)))
                    })
                    .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                        window.focus(&this.focus, cx);
                        // The row belongs to the frame of the press; the count may have
                        // changed since, so the call keeps its check.
                        if this.select(row, cx).is_ok() && event.click_count() >= 2 {
                            cx.emit(TableEvent::Activated { row });
                        }
                    }));
                for (column, spec) in self.columns.as_slice().iter().enumerate() {
                    element = element.child(
                        table_cell(&spec.width, style, self.header_style)
                            .child((self.cell)(row, column, style, window, cx)),
                    );
                }
                element
                    .child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, window, _| {
                                if selected {
                                    style.paint_selected_row_outline(bounds, window);
                                }
                                painted.borrow_mut().rows.push((row, bounds));
                            },
                        )
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full(),
                    )
                    .into_any_element()
            })
            .collect()
    }
}

/// Identical box geometry in the fixed header and every virtual body row.
fn table_cell(width: &ColumnWidth, style: UiStyle, kind: TableHeaderStyle) -> Div {
    let cell = div()
        .h_full()
        .overflow_hidden()
        .flex()
        .items_center()
        .px(px(style.metrics.padding()))
        .when(kind == TableHeaderStyle::Data, |cell| {
            cell.border_r_1()
                .border_color(style.theme.color(Token::BorderVariant))
        });
    match width {
        ColumnWidth::Rem(rem) => cell.w(px(style.metrics.rem_pixels(*rem))).flex_shrink_0(),
        ColumnWidth::Flex => cell.flex_1().min_w_0(),
    }
}

/// The rows a page holds: whole rows of the last painted viewport, at least one.
pub(crate) fn page_rows(
    viewport: Option<Bounds<Pixels>>,
    appearance: &Entity<UiAppearance>,
    cx: &App,
) -> usize {
    let row = appearance.read(cx).snapshot().metrics.row_height();
    viewport.map_or(1, |viewport| {
        (f32::from(viewport.size.height) / row).floor().max(1.) as usize
    })
}

/// The row a list key moves a selection to, as in the kit's list: `down` from no selection
/// is the first row and `up` the last; `home` and `end` are the ends; `pagedown` and
/// `pageup` move by `page` rows from the selection (or the first row) and stop at the ends.
/// `None` for another key and for an empty list. Shared by the table and the tree.
pub(crate) fn list_key_target(
    key: &str,
    selected: Option<usize>,
    count: usize,
    page: usize,
) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(match key {
        "down" => selected.map_or(0, |row| row.saturating_add(1).min(last)),
        "up" => selected.map_or(last, |row| row.saturating_sub(1)),
        "home" => 0,
        "end" => last,
        "pagedown" => selected.unwrap_or(0).saturating_add(page).min(last),
        "pageup" => selected.unwrap_or(0).saturating_sub(page),
        _ => return None,
    })
}

impl Render for Table {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        *self.frame.borrow_mut() = TableFrame {
            selected: self.selected,
            empty: self.row_count == 0,
            ..TableFrame::default()
        };
        let mut header = style
            .table_header(self.header_style)
            .border_0()
            .id("table-header")
            .relative();
        for (column, spec) in self.columns.as_slice().iter().enumerate() {
            let painted = self.frame.clone();
            header = header.child(
                table_cell(&spec.width, style, self.header_style)
                    .relative()
                    .child(
                        TruncatedLabel::new(
                            ("table-column", column),
                            spec.title.clone(),
                            self.appearance.clone(),
                        )
                        .table_heading(
                            self.header_style,
                            self.right_aligned_headers.contains(&column),
                        )
                        .color(Token::TextMuted),
                    )
                    .child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, _, _| painted.borrow_mut().columns.push(bounds),
                        )
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full(),
                    ),
            );
        }
        let painted = self.frame.clone();
        header = header.child(
            canvas(
                |_, _, _| {},
                move |bounds, _, _, _| painted.borrow_mut().header = Some(bounds),
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        );
        let viewport = self.frame.clone();
        let horizontal = self.horizontal.clone();
        // The line under the header belongs to the body, so the header is one row high and
        // the viewport is where the rows are.
        let body = div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_hidden()
            .border_t(px(metrics.line()))
            .border_color(theme.color(Token::Border))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, _, _| {
                        viewport.borrow_mut().viewport =
                            Some(bounds.intersect(&horizontal.bounds()))
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            );
        let body = if self.row_count == 0 {
            body.flex()
                .items_center()
                .justify_center()
                .text_color(theme.color(Token::TextMuted))
                .child(self.empty_label.clone())
        } else {
            body.child(
                uniform_list("table-rows", self.row_count, cx.processor(Self::rows))
                    .track_scroll(&self.scroll)
                    .size_full(),
            )
        };
        let contents = div()
            .flex()
            .flex_col()
            .size_full()
            .min_w(px(metrics.rem_pixels(self.min_width_rem)))
            .child(header)
            .child(body);
        if self.row_count == 0 {
            self.vertical_bar.clear();
        }
        div()
            .id("table")
            .track_focus(&self.focus)
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(theme.color(Token::EditorBackground))
            .text_color(theme.color(Token::Text))
            .font_family(FONT_FAMILY)
            .text_size(px(metrics.body_size()))
            .line_height(gpui::relative(1.))
            .border(px(metrics.line()))
            .border_color(theme.color(
                if self.focus.is_focused(window) && window.last_input_was_keyboard() {
                    Token::BorderFocused
                } else {
                    Token::BorderTransparent
                },
            ))
            .on_key_down(cx.listener(Self::on_key))
            .child(
                div()
                    .id("table-horizontal")
                    .size_full()
                    .min_h_0()
                    .min_w_0()
                    .overflow_x_scroll()
                    .track_scroll(&self.horizontal)
                    .child(contents),
            )
            .when(self.row_count > 0, |table| {
                table.child(self.vertical_bar.element(style))
            })
            .child(self.horizontal_bar.element(style))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::label_text::take_painted_labels;

    #[gpui::test]
    fn truncated_code_cells_show_every_ink_row_of_underscores_descenders_and_accents(
        cx: &mut gpui::TestAppContext,
    ) {
        use gpui::{RenderGlyphParams, StyledText, TestAppContext};

        const WORDS: &str = "ecu_a flag=false pg café";
        let native = gpui_platform::current_platform(false).text_system();
        let mut app =
            TestAppContext::build_with_text_system(cx.dispatcher.clone(), None, native.clone());
        let layout = Rc::new(RefCell::new(None));
        let observed = layout.clone();
        let (table, window) = app.add_window_view(move |w, cx| {
            crate::install_fonts(cx).unwrap();
            let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
            let columns = TableColumns::new(vec![TableColumn {
                id: "original".into(),
                title: "Original".into(),
                width: ColumnWidth::Flex,
            }])
            .unwrap();
            Table::new(
                columns,
                1,
                "Empty",
                appearance,
                0,
                move |_, _, style, _, _| {
                    let words = StyledText::new(WORDS);
                    *observed.borrow_mut() = Some(words.layout().clone());
                    div()
                        .debug_selector(|| "clipped-code-cell".into())
                        .w_full()
                        .min_w_0()
                        .truncate()
                        .font_family(crate::metrics::CODE_FONT_FAMILY)
                        .text_size(px(style.metrics.content_font_size()))
                        .child(words)
                        .into_any_element()
                },
                cx,
            )
            .with_header_style(TableHeaderStyle::Data)
        });
        let appearance = table.read_with(window, |t, _| t.appearance.clone());
        for (ui, content) in [(14, 15), (18, 19), (12, 24)] {
            appearance.update(window, |look, cx| {
                look.set_fonts(
                    crate::metrics::FontSize::new(ui).unwrap(),
                    crate::metrics::FontSize::new(content).unwrap(),
                    cx,
                )
            });
            window.update(|w, cx| w.draw(cx).clear(cx));
            let cell = window.debug_bounds("clipped-code-cell").unwrap();
            let row = table.read_with(window, |t, _| t.frame().rows[0].1);
            let clip = cell.intersect(&row);
            let layout = layout.borrow();
            let layout = layout.as_ref().unwrap();
            let line = &layout.line_layouts()[0].unwrapped_layout;
            let origin = layout.position_for_index(0).unwrap();
            let baseline =
                origin.y + (layout.line_height() - line.ascent - line.descent) / 2. + line.ascent;
            let scale = window.update(|w, _| w.scale_factor());
            for ch in ['_', 'g', 'p', 'é'] {
                let (run, glyph) = line
                    .runs
                    .iter()
                    .find_map(|run| {
                        run.glyphs
                            .iter()
                            .find(|g| WORDS[g.index..].starts_with(ch))
                            .map(|g| (run, g))
                    })
                    .unwrap();
                let params = RenderGlyphParams {
                    font_id: run.font_id,
                    glyph_id: glyph.id,
                    font_size: line.font_size,
                    subpixel_variant: Default::default(),
                    scale_factor: scale,
                    is_emoji: false,
                    subpixel_rendering: false,
                    dilation: 0,
                };
                let bounds = native.glyph_raster_bounds(&params).unwrap();
                let (size, alpha) = native.rasterize_glyph(&params, bounds).unwrap();
                assert_eq!(alpha.len(), (size.width.0 * size.height.0) as usize);
                assert!(alpha.iter().any(|a| *a > 0));
                let top = (f32::from(baseline + glyph.position.y) * scale).round()
                    + bounds.top().0 as f32;
                for (y, pixels) in alpha.chunks_exact(size.width.0 as usize).enumerate() {
                    if pixels.iter().any(|a| *a > 0) {
                        let y = top + y as f32;
                        assert!(
                            y >= (f32::from(clip.top()) * scale).floor()
                                && y < (f32::from(clip.bottom()) * scale).ceil(),
                            "{ch} ink y={y} outside {clip:?} at UI {ui}/content {content}"
                        );
                    }
                }
            }
        }
    }

    #[gpui::test]
    fn dragging_both_bars_reaches_the_last_column_and_row_under_the_fixed_header(
        cx: &mut gpui::TestAppContext,
    ) {
        use gpui::{Modifiers, MouseButton, Point, VisualTestContext, point, size};

        fn draw(cx: &mut VisualTestContext) {
            cx.update(|window, cx| window.draw(cx).clear(cx));
        }
        fn drag(cx: &mut VisualTestContext, from: Point<Pixels>, to: Point<Pixels>) {
            cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
            draw(cx);
            cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
            draw(cx);
            cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
            draw(cx);
        }

        let (table, window) = cx.add_window_view(|w, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
            let columns = TableColumns::new(
                [
                    ("Line", ColumnWidth::Rem(6.)),
                    ("Body", ColumnWidth::Flex),
                    ("End", ColumnWidth::Rem(8.)),
                ]
                .map(|(title, width)| TableColumn {
                    id: title.into(),
                    title: title.into(),
                    width,
                })
                .to_vec(),
            )
            .unwrap();
            Table::new(
                columns,
                50_000,
                "Empty",
                appearance,
                0,
                |row, column, _, _, _| {
                    div()
                        .size_full()
                        .debug_selector(move || format!("table-value-{row}-{column}"))
                        .into_any_element()
                },
                cx,
            )
            .with_min_width_rem(40.)
        });
        window.simulate_resize(size(px(320.), px(200.)));
        draw(window);
        let (before, horizontal, vertical) = table.read_with(window, |t, _| {
            (
                t.frame(),
                t.horizontal_bar.frame().unwrap(),
                t.vertical_bar.frame().unwrap(),
            )
        });
        let header = before.header.unwrap();
        let viewport = before.viewport.unwrap();
        assert!(horizontal.content >= 560. && horizontal.viewport < 320.);
        assert!(vertical.content > vertical.viewport);
        assert!((vertical.track.right() - viewport.right()).abs() <= px(1.));
        assert!(vertical.track.top() >= header.bottom());
        assert_eq!(before.rows[0].0, 0);
        assert!(before.constructed_rows < 25);

        let thumb = horizontal.thumb_hit.center();
        drag(
            window,
            thumb,
            point(horizontal.track.right() - px(1.), thumb.y),
        );
        let (right, vertical) =
            table.read_with(window, |t, _| (t.frame(), t.vertical_bar.frame().unwrap()));
        let moved = right.header.unwrap();
        assert_eq!(moved.top(), header.top());
        assert!(moved.left() < header.left());
        assert_eq!(right.rows[0].0, 0);
        assert_eq!(right.rows[0].1.left(), moved.left());
        let last_column = right.columns.last().unwrap();
        let last_cell = window.debug_bounds("table-value-0-2").unwrap();
        assert!(
            last_column.left() >= viewport.left()
                && last_column.right() <= viewport.right() + px(1.)
        );
        assert!(last_cell.left() >= last_column.left() && last_cell.right() <= last_column.right());

        let thumb = vertical.thumb_hit.center();
        drag(
            window,
            thumb,
            point(thumb.x, vertical.track.bottom() - px(1.)),
        );
        let end = table.read_with(window, |t, _| t.frame());
        assert_eq!(end.header, Some(moved));
        assert!(end.rows.iter().any(|(row, _)| *row == 49_999));
        assert!(end.constructed_rows < 25);
        assert!(window.debug_bounds("table-value-49999-2").is_some());
        assert_eq!(end.selected, None);

        window.simulate_resize(size(px(680.), px(200.)));
        table.update(window, |t, cx| t.set_row_count(1, cx).unwrap());
        draw(window);
        table.read_with(window, |t, _| {
            assert!(t.horizontal_bar.frame().is_none());
            assert!(t.vertical_bar.frame().is_none());
            let frame = t.frame();
            assert_eq!(frame.header.unwrap().left(), frame.viewport.unwrap().left());
            assert_eq!(frame.rows[0].0, 0);
        });
    }

    #[gpui::test]
    fn data_headers_use_body_type_and_align_the_number_over_its_column(
        cx: &mut gpui::TestAppContext,
    ) {
        let (table, window) = cx.add_window_view(|w, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
            let columns = TableColumns::new(
                ["#", "Command"]
                    .map(|title| TableColumn {
                        id: title.into(),
                        title: title.into(),
                        width: ColumnWidth::Rem(6.),
                    })
                    .to_vec(),
            )
            .expect("two valid columns");
            Table::new(
                columns,
                1,
                "Empty",
                appearance,
                0,
                |_, column, _, _, _| {
                    if column == 0 {
                        div()
                            .w_full()
                            .flex()
                            .justify_end()
                            .child(
                                div()
                                    .debug_selector(|| "table-number-value".to_owned())
                                    .w(px(7.))
                                    .h(px(10.)),
                            )
                            .into_any_element()
                    } else {
                        div().into_any_element()
                    }
                },
                cx,
            )
            .with_header_style(TableHeaderStyle::Data)
            .with_right_aligned_header(0)
        });
        for kind in [TableHeaderStyle::Data, TableHeaderStyle::Readings] {
            window.update(|w, cx| {
                table.update(cx, |table, cx| {
                    table.header_style = kind;
                    cx.notify();
                });
                take_painted_labels();
                w.draw(cx).clear(cx);
            });
            let labels = take_painted_labels();
            let number = labels
                .iter()
                .find(|r| r.source.as_ref() == "#")
                .expect("painted number header");
            let command = labels
                .iter()
                .find(|r| r.source.as_ref() == "Command")
                .expect("painted command header");
            let frame = table.read_with(window, |table, _| table.frame());
            let columns = frame.columns;
            let body_number = window
                .debug_bounds("table-number-value")
                .expect("body number");
            assert!(
                (number.text_right - body_number.right()).abs() <= px(1.),
                "the shaped # and body figures end at the same inset"
            );
            let metrics = crate::metrics::UiMetrics::default();
            let header = frame.header.expect("header row");
            for row in [header, frame.rows[0].1] {
                window.update(|w, _| {
                    let scale = w.scale_factor();
                    // The figure ends one cell inset before the inside of the separator.
                    let inner = (body_number.right() + px(metrics.padding())).scale(scale);
                    let has_rule = w.painted_quads().iter().any(|quad| {
                        let edge = quad.border_widths.right;
                        quad.bounds.top() == row.top().scale(scale)
                            && quad.bounds.size.height == row.size.height.scale(scale)
                            && ((quad.bounds.right() - edge).0 - inner.0).abs() <= 1.
                            && edge == px(1.).scale(scale)
                    });
                    assert_eq!(
                        has_rule,
                        kind == TableHeaderStyle::Data,
                        "{kind:?}, row {row:?}"
                    );
                });
            }
            let size = if kind == TableHeaderStyle::Data {
                metrics.body_size()
            } else {
                metrics.secondary_size()
            };
            assert_eq!(number.font_size, px(size));
            assert_eq!(command.font_size, px(size));
            assert!(
                (columns[0].right() - number.bounds.right() - px(metrics.padding())).abs()
                    <= px(1.)
            );
            assert!(
                (command.bounds.left() - columns[1].left() - px(metrics.padding())).abs() <= px(1.)
            );
        }
    }
}
