//! The table: frames and keys (S1-CG plan 1.3; package S1-G1b).
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use crate::support::{Harness, Recorder, WINDOW};
use gpui::{Focusable, Modifiers, TestAppContext, div, point, prelude::*, px};
use hbs_ui::{
    fixtures::rows::table_columns_valid,
    table::{Table, TableColumns, TableError, TableEvent, TableFrame},
};
use std::{cell::RefCell, collections::BTreeSet, rc::Rc};

struct Fixture {
    harness: Harness<Table>,
    events: Recorder<TableEvent>,
    /// The rows and columns the cell callback was called for.
    cells: Rc<RefCell<BTreeSet<(usize, usize)>>>,
    backgrounds: Rc<RefCell<BTreeSet<usize>>>,
}

/// A table of `rows` rows over the valid columns of the fixture, with focus in it.
fn open(cx: &mut TestAppContext, rows: usize) -> Fixture {
    let cells = Rc::new(RefCell::new(BTreeSet::new()));
    let counted = cells.clone();
    let backgrounds = Rc::new(RefCell::new(BTreeSet::new()));
    let colored = backgrounds.clone();
    let mut harness = Harness::new(cx, &[], move |appearance, _, cx| {
        let columns = TableColumns::new(table_columns_valid()).unwrap();
        cx.new(|cx| {
            Table::new(
                columns,
                rows,
                "행 없음",
                appearance,
                1,
                move |row, column, _, _, _| {
                    counted.borrow_mut().insert((row, column));
                    div().child(format!("{row}:{column}")).into_any_element()
                },
                cx,
            )
            .with_row_background(move |row| {
                colored.borrow_mut().insert(row);
                hbs_ui::theme::Token::EditorBackground
            })
        })
    });
    let table = harness.part.clone();
    let events = harness.record::<Table, TableEvent>(&table);
    let focus = harness.read(|table, cx| table.focus_handle(cx));
    harness.focus(&focus);
    Fixture {
        harness,
        events,
        cells,
        backgrounds,
    }
}

impl Fixture {
    fn frame(&mut self) -> TableFrame {
        self.harness.read(|table, _| table.frame())
    }

    fn selected(&mut self) -> Option<usize> {
        self.harness.read(|table, _| table.selected())
    }

    fn select(&mut self, row: usize) -> Result<(), TableError> {
        let answer = self.harness.update(|table, _, cx| table.select(row, cx));
        self.harness.draw();
        answer
    }
}

/// The selected row is painted and lies wholly inside the viewport.
fn assert_selected_in_view(frame: &TableFrame, row: usize) {
    assert_eq!(frame.selected, Some(row));
    let viewport = frame.viewport.unwrap();
    let (_, bounds) = frame
        .rows
        .iter()
        .find(|(index, _)| *index == row)
        .unwrap_or_else(|| panic!("row {row} is not painted: {frame:?}"));
    assert!(
        bounds.top() >= viewport.top() && bounds.bottom() <= viewport.bottom(),
        "{bounds:?} outside {viewport:?}"
    );
}

#[gpui::test]
fn fifty_thousand_rows_build_only_the_rows_of_the_viewport(cx: &mut TestAppContext) {
    let mut f = open(cx, 50_000);
    let row_height = f.harness.style().metrics.row_height();
    for row in [0, 25_000, 49_999] {
        f.cells.borrow_mut().clear();
        f.backgrounds.borrow_mut().clear();
        f.select(row).unwrap();
        let frame = f.frame();
        assert_selected_in_view(&frame, row);
        let viewport = frame.viewport.unwrap();
        let fits = (f32::from(viewport.size.height) / row_height).ceil() as usize + 1;
        assert!(!frame.rows.is_empty());
        assert!(
            frame.rows.len() <= fits,
            "{} rows for {fits}",
            frame.rows.len()
        );
        assert!(
            frame.constructed_rows <= frame.rows.len() + 4,
            "built {} for {} painted",
            frame.constructed_rows,
            frame.rows.len()
        );
        // The callback ran for the painted rows only (and for the first row, which the list
        // measures), each with its three columns.
        let painted: BTreeSet<usize> = frame.rows.iter().map(|(index, _)| *index).collect();
        let cells = f.cells.borrow().clone();
        let backgrounds = f.backgrounds.borrow();
        for index in &painted {
            assert!(frame.selected == Some(*index) || backgrounds.contains(index));
        }
        assert!(backgrounds.iter().all(|i| painted.contains(i) || *i == 0));
        for &(index, column) in &cells {
            assert!(column < 3, "column {column}");
            assert!(
                painted.contains(&index) || index == 0,
                "the callback built row {index}, painted {painted:?}"
            );
        }
        assert!(
            cells.len() <= 3 * (painted.len() + 1),
            "{} cells",
            cells.len()
        );
        for (_, bounds) in &frame.rows {
            assert_eq!(bounds.size.height, px(row_height));
        }
    }
}

#[gpui::test]
fn the_header_and_its_columns_share_the_width_by_their_widths(cx: &mut TestAppContext) {
    let mut f = open(cx, 3);
    let metrics = f.harness.style().metrics;
    let frame = f.frame();
    let header = frame.header.unwrap();
    let viewport = frame.viewport.unwrap();
    assert_eq!(header.size.height, px(metrics.row_height()));
    assert!(
        header.bottom() <= viewport.top(),
        "the header sits above the rows"
    );
    assert_eq!(frame.columns.len(), 3);
    // name: Flex, kind: 8 rem, size: 6 rem (the fixture).
    let widths: Vec<f32> = frame
        .columns
        .iter()
        .map(|column| f32::from(column.size.width))
        .collect();
    assert_eq!(widths[1], metrics.rem_pixels(8.));
    assert_eq!(widths[2], metrics.rem_pixels(6.));
    assert_eq!(
        widths[0],
        f32::from(header.size.width) - metrics.rem_pixels(14.),
        "the flexible column takes what the fixed ones leave"
    );
    for pair in frame.columns.windows(2) {
        assert_eq!(pair[0].right(), pair[1].left(), "{pair:?}");
    }
    assert_eq!(frame.columns[0].left(), header.left());
    assert_eq!(frame.columns[2].right(), header.right());
    for (_, row) in &frame.rows {
        assert_eq!((row.left(), row.right()), (header.left(), header.right()));
    }
    assert!(!frame.empty);
    assert!(header.right() <= px(f32::from(WINDOW.width)));
}

#[gpui::test]
fn the_list_keys_move_the_selection_and_enter_activates(cx: &mut TestAppContext) {
    let mut f = open(cx, 100);
    let selected = |row| [TableEvent::Selected { row }];
    // Without a selection `enter` does nothing and is not taken.
    assert!(f.harness.key("enter"));
    assert!(f.events.take().is_empty());
    assert!(!f.harness.key("down"));
    assert_eq!(f.events.take(), selected(0));
    assert!(!f.harness.key("down"));
    assert_eq!(f.events.take(), selected(1));
    assert!(!f.harness.key("up"));
    assert_eq!(f.events.take(), selected(0));
    assert!(!f.harness.key("up"), "the first row stops");
    assert!(f.events.take().is_empty());
    assert!(!f.harness.key("end"));
    assert_eq!(f.events.take(), selected(99));
    assert_selected_in_view(&f.frame(), 99);
    assert!(!f.harness.key("down"), "the last row stops");
    assert!(f.events.take().is_empty());
    assert!(!f.harness.key("home"));
    assert_eq!(f.events.take(), selected(0));
    let viewport = f.frame().viewport.unwrap();
    let page =
        (f32::from(viewport.size.height) / f.harness.style().metrics.row_height()).floor() as usize;
    assert!(!f.harness.key("pagedown"));
    assert_eq!(f.events.take(), selected(page));
    assert_selected_in_view(&f.frame(), page);
    assert!(!f.harness.key("pageup"));
    assert_eq!(f.events.take(), selected(0));
    assert!(!f.harness.key("enter"));
    assert_eq!(f.events.take(), [TableEvent::Activated { row: 0 }]);
    // Keys with modifiers are not the table's.
    assert!(f.harness.key("shift-down"));
    assert!(f.events.take().is_empty());
}

#[gpui::test]
fn a_press_selects_a_row_and_a_double_press_activates_it(cx: &mut TestAppContext) {
    let mut f = open(cx, 10);
    let root = f.harness.root_focus();
    f.harness.focus(&root);
    let (row, bounds) = f.frame().rows[2];
    assert_eq!(row, 2);
    f.harness.click(bounds.center(), Modifiers::none());
    assert_eq!(f.events.take(), [TableEvent::Selected { row: 2 }]);
    let focus = f.harness.read(|table, cx| table.focus_handle(cx));
    assert!(f.harness.is_focused(&focus), "a press focuses the table");
    let (_, bounds) = f.frame().rows[4];
    f.harness.double_click(bounds.center());
    assert_eq!(
        f.events.take(),
        [
            TableEvent::Selected { row: 4 },
            TableEvent::Activated { row: 4 }
        ]
    );
    assert_eq!(f.frame().selected, Some(4));
}

#[gpui::test]
fn the_wheel_scrolls_the_rows(cx: &mut TestAppContext) {
    let mut f = open(cx, 1_000);
    let viewport = f.frame().viewport.unwrap();
    assert_eq!(f.frame().rows[0].0, 0);
    let row_height = f.harness.style().metrics.row_height();
    f.harness
        .wheel(viewport.center(), point(px(0.), px(-10. * row_height)));
    let first = f.frame().rows[0].0;
    assert!(first >= 9, "the first painted row is {first}");
    assert!(f.events.take().is_empty(), "scrolling selects nothing");
}

#[gpui::test]
fn the_row_count_drops_a_selection_it_removes_and_select_checks_the_row(cx: &mut TestAppContext) {
    let mut f = open(cx, 10);
    f.select(5).unwrap();
    assert_eq!(f.events.take(), [TableEvent::Selected { row: 5 }]);
    assert_eq!(
        f.harness.update(|table, _, cx| table.set_row_count(8, cx)),
        Ok(())
    );
    f.harness.draw();
    assert_eq!(
        f.selected(),
        Some(5),
        "a row that is still there stays selected"
    );
    assert_eq!(
        f.harness.update(|table, _, cx| table.set_row_count(3, cx)),
        Ok(())
    );
    f.harness.draw();
    assert_eq!(f.selected(), None);
    assert_eq!(f.frame().selected, None);
    assert!(
        f.events.take().is_empty(),
        "a dropped selection is not an event"
    );
    assert_eq!(
        f.select(3),
        Err(TableError::RowOutOfRange { row: 3, count: 3 })
    );
    assert_eq!(f.selected(), None);
    assert_eq!(f.harness.read(|table, _| table.row_count()), 3);
    f.select(2).unwrap();
    f.select(2).unwrap();
    assert_eq!(
        f.events.take(),
        [TableEvent::Selected { row: 2 }],
        "selecting the selected row again is no new event"
    );
}

#[gpui::test]
fn an_empty_table_shows_its_label_and_selects_nothing(cx: &mut TestAppContext) {
    let mut f = open(cx, 0);
    let frame = f.frame();
    assert!(frame.empty);
    assert!(frame.rows.is_empty());
    assert_eq!(frame.constructed_rows, 0);
    assert!(frame.header.is_some(), "the header stays");
    for key in ["down", "up", "home", "end", "pagedown", "enter"] {
        assert!(f.harness.key(key), "{key} is not taken by an empty table");
    }
    assert_eq!(f.selected(), None);
    assert_eq!(
        f.select(0),
        Err(TableError::RowOutOfRange { row: 0, count: 0 })
    );
    assert_eq!(
        f.harness.update(|table, _, cx| table.set_row_count(2, cx)),
        Ok(())
    );
    f.harness.draw();
    assert!(!f.frame().empty);
    assert_eq!(f.frame().rows.len(), 2);
}

#[gpui::test]
fn the_rows_follow_the_font_and_keep_the_selection_in_view(cx: &mut TestAppContext) {
    let mut f = open(cx, 50_000);
    f.select(40_000).unwrap();
    for font in [12, 24, 16] {
        f.harness.fonts(font, font);
        let frame = f.frame();
        assert_selected_in_view(&frame, 40_000);
        assert_eq!(frame.rows[0].1.size.height, px(2. * font as f32));
        assert_eq!(frame.header.unwrap().size.height, px(2. * font as f32));
    }
}
