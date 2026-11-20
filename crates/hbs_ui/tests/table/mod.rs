//! The table: frames and keys (S1-CG plan 1.3; package S1-G1b).
//!
//! Contract 46 skeleton: one test per function that answers with the stage stub. Package
//! S1-G1b replaces them with the tests of its acceptance.

use crate::support::Harness;
use gpui::{TestAppContext, div, prelude::*};
use hbs_ui::{
    fixtures::rows::table_columns_valid,
    table::{Table, TableColumns, TableError, TableFrame},
};

fn table(cx: &mut TestAppContext) -> Harness<Table> {
    Harness::new(cx, &[], |appearance, _, cx| {
        let columns = TableColumns::new(table_columns_valid()).unwrap();
        cx.new(|cx| {
            Table::new(
                columns,
                3,
                "행 없음",
                appearance,
                1,
                |row, column, _, _, _| div().child(format!("{row}:{column}")).into_any_element(),
                cx,
            )
        })
    })
}

#[gpui::test]
fn set_row_count_and_select_answer_with_the_stage_stub(cx: &mut TestAppContext) {
    let mut harness = table(cx);
    assert_eq!(
        harness.update(|table, _, cx| table.set_row_count(5, cx)),
        Err(TableError::NotInThisStage)
    );
    assert_eq!(
        harness.update(|table, _, cx| table.select(1, cx)),
        Err(TableError::NotInThisStage)
    );
    assert_eq!(TableError::NotInThisStage.to_string(), "이 단계에 없음");
    harness.read(|table, _| {
        assert_eq!(table.row_count(), 3);
        assert_eq!(table.selected(), None);
    });
}

#[gpui::test]
fn the_skeleton_draws_only_the_stage_stub(cx: &mut TestAppContext) {
    let mut harness = table(cx);
    harness.draw();
    assert_eq!(
        harness.read(|table, _| table.frame()),
        TableFrame::default()
    );
}
