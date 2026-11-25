//! Package FX-RES (judgment 97 4): a tree that allows marks lets a person mark several rows with
//! Ctrl and Shift, by pointer and by keyboard, besides the one selection; a mark is not a choice.

use super::{Fixture, file, open, selected};
use gpui::{Modifiers, SharedString, TestAppContext};
use hbs_ui::fixtures::rows::RowSource;
use hbs_ui::tree::TreeMarked;

/// Five leaf rows `r0`..`r4`.
fn five() -> RowSource {
    RowSource::new((0..5).map(|i| file(format!("r{i}"), 0)).collect())
}

fn marked(f: &mut Fixture) -> Vec<String> {
    f.harness
        .read(|tree, _| tree.marked())
        .iter()
        .map(SharedString::to_string)
        .collect()
}

/// The painted rows' marks, in row order.
fn painted_marks(f: &mut Fixture) -> Vec<bool> {
    let mut rows = f.frame().rows;
    rows.sort_by_key(|row| row.index);
    rows.iter().map(|row| row.marked).collect()
}

/// A tree opened with marks allowed and the five rows shown.
fn marking(cx: &mut TestAppContext) -> (Fixture, crate::support::Recorder<TreeMarked>) {
    let mut f = open(cx);
    let tree = f.harness.part.clone();
    let marks = f.harness.record::<_, TreeMarked>(&tree);
    f.harness.update(|tree, _, cx| tree.allow_marks(cx));
    f.show(five());
    (f, marks)
}

/// Catches marks that a tree gives without being asked to: Ctrl and Shift with a press or a
/// key mark nothing in a tree of one selection, and the press selects as before.
#[gpui::test]
fn a_tree_without_marks_allowed_marks_nothing(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.show(five());
    let at = f.row_centre(2);
    f.harness.click(at, Modifiers::control());
    // Not the tree's keys: they go on to the window.
    assert!(f.harness.key("shift-down"));
    assert!(f.harness.key("ctrl-space"));
    assert!(marked(&mut f).is_empty());
    assert_eq!(f.events.take(), [selected("r2")]);
    assert!(painted_marks(&mut f).iter().all(|mark| !mark));
}

/// Catches a keyboard that cannot mark (Shift with a list key, Ctrl with a list key to move,
/// Ctrl+Space), a mark that is sent as a choice (`Selected`), and a choice that leaves the
/// marks. A plain press selects with no mark; Shift+Down twice marks the three rows from it;
/// Ctrl+Down moves without marking; Ctrl+Space marks and unmarks the selected row; a plain key
/// is a choice and clears the marks. Each change of the marks is one `TreeMarked`.
#[gpui::test]
fn the_keyboard_marks_a_range_and_single_rows_and_a_choice_clears_them(cx: &mut TestAppContext) {
    let (mut f, marks) = marking(cx);
    let first = f.row_centre(0);
    f.harness.click(first, Modifiers::none());
    assert_eq!(f.events.take(), [selected("r0")]);
    assert!(marked(&mut f).is_empty());
    assert!(!f.harness.key("shift-down"));
    assert!(!f.harness.key("shift-down"));
    assert_eq!(marked(&mut f), ["r0", "r1", "r2"]);
    assert_eq!(marks.take().len(), 2);
    assert!(!f.harness.key("ctrl-down"));
    assert_eq!(marked(&mut f), ["r0", "r1", "r2"]);
    assert!(marks.take().is_empty());
    assert!(!f.harness.key("ctrl-space"));
    assert_eq!(marked(&mut f), ["r0", "r1", "r2", "r3"]);
    assert!(!f.harness.key("ctrl-space"));
    assert_eq!(marked(&mut f), ["r0", "r1", "r2"]);
    assert_eq!(marks.take().len(), 2);
    assert!(f.events.take().is_empty(), "a mark was sent as a choice");
    f.harness.draw();
    assert_eq!(painted_marks(&mut f), [true, true, true, false, false]);
    // The selection moved with the marks; a plain key chooses from there and clears them.
    assert!(!f.harness.key("down"));
    assert_eq!(f.events.take(), [selected("r4")]);
    assert!(marked(&mut f).is_empty());
    assert_eq!(marks.take().len(), 1);
}

/// Catches a pointer that cannot mark: Ctrl with a press marks one row more, Shift with a press
/// marks the range from the last row Ctrl or a choice started at; neither is a choice. Then a
/// new source keeps the marks of the rows it still has, by id.
#[gpui::test]
fn ctrl_and_shift_presses_mark_and_the_marks_follow_their_ids(cx: &mut TestAppContext) {
    let (mut f, marks) = marking(cx);
    let (one, three, four) = (f.row_centre(1), f.row_centre(3), f.row_centre(4));
    f.harness.click(one, Modifiers::control());
    f.harness.click(three, Modifiers::control());
    assert_eq!(marked(&mut f), ["r1", "r3"]);
    f.harness.click(four, Modifiers::shift());
    assert_eq!(marked(&mut f), ["r3", "r4"]);
    assert!(f.events.take().is_empty(), "a mark was sent as a choice");
    assert_eq!(marks.take().len(), 3);
    // The rows again without r3 and in another order: r4 stays marked where it is now.
    f.show(RowSource::new(
        ["r4", "r0", "r1", "r2"]
            .into_iter()
            .map(|id| file(id.to_owned(), 0))
            .collect(),
    ));
    assert_eq!(marked(&mut f), ["r4"]);
    assert_eq!(marks.take().len(), 1);
    assert_eq!(painted_marks(&mut f), [true, false, false, false]);
    f.harness.update(|tree, _, cx| tree.clear_marks(cx));
    assert!(marked(&mut f).is_empty());
    assert_eq!(marks.take().len(), 1);
}
