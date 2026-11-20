//! Gallery page `표` (S1-CG plan 1.4): a `Table` of 50 000 invented rows with three
//! columns.
//!
//! The entry interface is fixed by contract 46: `TITLE`, and `build`, which `main.rs`
//! calls once when the gallery is created. The page may use the hundred tab indices that
//! start at `tab_base`. The event tests of this page belong in a `#[cfg(test)]` module of
//! this file; `main.rs` draws every page at three font sizes in both themes.

use gpui::{AnyElement, AnyView, App, Context, Entity, SharedString, Window, div, prelude::*};
use hbs_ui::{
    UiAppearance, UiStyle,
    table::{ColumnWidth, Table, TableColumn, TableColumns},
};

pub(crate) const TITLE: &str = "표";

const ROWS: usize = 50_000;

// Contract 46 skeleton: the page shows the table, which draws the text of
// `TableError::NotInThisStage` until package S1-G1b fills the table and this page. The
// stage-end check finds the marker in this comment while the skeleton is left.
pub(crate) fn build(
    appearance: Entity<UiAppearance>,
    tab_base: isize,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    let columns = TableColumns::new(vec![
        column("name", "이름", ColumnWidth::Flex),
        column("kind", "종류", ColumnWidth::Rem(8.)),
        column("size", "크기", ColumnWidth::Rem(6.)),
    ]);
    match columns {
        Ok(columns) => cx
            .new(|cx| Table::new(columns, ROWS, "행 없음", appearance, tab_base, cell, cx))
            .into(),
        Err(error) => cx.new(|_| Refused(error.to_string().into())).into(),
    }
}

fn column(id: &'static str, title: &'static str, width: ColumnWidth) -> TableColumn {
    TableColumn {
        id: id.into(),
        title: title.into(),
        width,
    }
}

/// The invented content of one cell.
fn cell(row: usize, column: usize, _: UiStyle, _: &mut Window, _: &mut App) -> AnyElement {
    let text = match column {
        0 => format!("견본 항목 {row}"),
        1 => ["전원", "통신", "표시"][row % 3].to_owned(),
        _ => format!("{} B", row * 7 % 1000),
    };
    div().child(text).into_any_element()
}

/// The page when the columns are refused: the reason.
struct Refused(SharedString);

impl Render for Refused {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(self.0.clone())
    }
}
