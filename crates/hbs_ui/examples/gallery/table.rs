//! Gallery page `표` (S1-CG plan 1.4): a `Table` of 50 000 invented rows with three
//! columns.
//!
//! The entry interface is fixed by contract 46: `TITLE`, and `build`, which `main.rs`
//! calls once when the gallery is created. The page may use the hundred tab indices that
//! start at `tab_base`. The event tests of this page belong in a `#[cfg(test)]` module of
//! this file; `main.rs` draws every page at three font sizes in both themes.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/app/test_context.rs
// (Apache-2.0), as `main.rs` does. See ../../NOTICE.md.

use gpui::{AnyElement, AnyView, App, Context, Entity, SharedString, Window, div, prelude::*, px};
use hbs_ui::{
    TruncatedLabel, UiAppearance,
    table::{ColumnWidth, Table, TableColumn, TableColumns, TableEvent},
};

pub(crate) const TITLE: &str = "표";

const ROWS: usize = 50_000;

pub(crate) fn build(
    appearance: Entity<UiAppearance>,
    tab_base: isize,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    match columns() {
        Ok(columns) => cx
            .new(|cx| TablePage::new(columns, appearance, tab_base, cx))
            .into(),
        Err(error) => cx
            .new(|_| Refused(error.message_in(crate::PAGE_LANGUAGE).into()))
            .into(),
    }
}

fn columns() -> Result<TableColumns, hbs_ui::table::TableError> {
    TableColumns::new(vec![
        column("name", "이름", ColumnWidth::Flex),
        column("kind", "종류", ColumnWidth::Rem(8.)),
        column("size", "크기", ColumnWidth::Rem(6.)),
    ])
}

fn column(id: &'static str, title: &'static str, width: ColumnWidth) -> TableColumn {
    TableColumn {
        id: id.into(),
        title: title.into(),
        width,
    }
}

/// The invented text of one cell.
fn text(row: usize, column: usize) -> String {
    match column {
        0 => format!("견본 항목 {row} — 아주 긴 이름으로 잘리는 모양을 보이는 칸"),
        1 => ["전원", "통신", "표시"][row % 3].to_owned(),
        _ => format!("{}바이트", row * 7 % 1000),
    }
}

/// The table and the last thing it reported.
struct TablePage {
    appearance: Entity<UiAppearance>,
    table: Entity<Table>,
    status: SharedString,
}

impl TablePage {
    fn new(
        columns: TableColumns,
        appearance: Entity<UiAppearance>,
        tab_base: isize,
        cx: &mut Context<Self>,
    ) -> Self {
        let labels = appearance.clone();
        let table = cx.new(|cx| {
            Table::new(
                columns,
                ROWS,
                "행 없음",
                appearance.clone(),
                tab_base,
                move |row, column, _, _, _| -> AnyElement {
                    TruncatedLabel::new(("cell", column), text(row, column), labels.clone())
                        .content_style(true)
                        .into_any_element()
                },
                cx,
            )
        });
        cx.subscribe(&table, |this, _, event: &TableEvent, cx| {
            this.status = match event {
                TableEvent::Selected { row } => format!("선택: 행 {row}"),
                TableEvent::Activated { row } => format!("열기: 행 {row}"),
            }
            .into();
            cx.notify();
        })
        .detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        Self {
            appearance,
            table,
            status: "아직 고르지 않음 · 두 번 누르기나 Enter로 열기".into(),
        }
    }
}

impl Render for TablePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let metrics = self.appearance.read(cx).snapshot().metrics;
        div()
            .flex()
            .flex_col()
            .gap(px(metrics.space()))
            .p(px(metrics.padding()))
            .size_full()
            .min_h_0()
            .child(div().flex_shrink_0().child(self.status.clone()))
            .child(div().flex_1().min_h_0().child(self.table.clone()))
    }
}

/// The page when the columns are refused: the reason.
struct Refused(SharedString);

impl Render for Refused {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(self.0.clone())
    }
}

#[cfg(test)]
// In-memory events and frames only; no native window is opened.
#[allow(
    clippy::unwrap_used,
    reason = "test setup and assertions unwrap on purpose: a value that is not there fails the test"
)]
mod tests {
    use super::*;
    use gpui::{Focusable, TestAppContext, VisualTestContext, size};

    fn open(cx: &mut TestAppContext) -> (Entity<TablePage>, VisualTestContext) {
        cx.update(|cx| hbs_ui::install_text_input_keymap(cx).unwrap());
        let window = cx.open_window(size(px(800.), px(600.)), |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            TablePage::new(columns().unwrap(), appearance, 100, cx)
        });
        let page = window.root(cx).unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.update(|window, cx| {
            window.activate_window();
            let focus = page.read(cx).table.read(cx).focus_handle(cx);
            window.focus(&focus, cx);
        });
        draw(&mut cx);
        (page, cx)
    }

    fn draw(cx: &mut VisualTestContext) {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }

    fn status(page: &Entity<TablePage>, cx: &mut VisualTestContext) -> String {
        cx.update(|_, cx| page.read(cx).status.to_string())
    }

    #[gpui::test]
    fn the_page_records_the_selection_and_the_activation(cx: &mut TestAppContext) {
        let (page, mut cx) = open(cx);
        cx.simulate_keystrokes("down");
        draw(&mut cx);
        assert_eq!(status(&page, &mut cx), "선택: 행 0");
        cx.simulate_keystrokes("enter");
        draw(&mut cx);
        assert_eq!(status(&page, &mut cx), "열기: 행 0");
        cx.simulate_keystrokes("end");
        draw(&mut cx);
        assert_eq!(status(&page, &mut cx), format!("선택: 행 {}", ROWS - 1));
        let frame = cx.update(|_, cx| page.read(cx).table.read(cx).frame());
        assert_eq!(frame.selected, Some(ROWS - 1));
        assert!(frame.constructed_rows <= frame.rows.len() + 4, "{frame:?}");
        assert_eq!(frame.columns.len(), 3);
    }
}
