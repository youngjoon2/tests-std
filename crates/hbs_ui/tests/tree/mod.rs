//! The tree: frames, keys, toggle requests and the row source (S1-CG plan 1.3, package
//! S1-G1b; the row source of `hbs_ui.md` 46.18, package S2-CGa2).
//!
//! The rows reach the tree through the fixture `RowSource`, which counts what the tree asks
//! it. The bounds on those counts are the evidence that the tree's work follows the painted
//! rows and not the rows of the source (S2-CG decisions 8, OD-46 (b)).
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use crate::support::{Harness, Recorder};
use gpui::{
    Focusable, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, PlatformInput, Point,
    SharedString, TestAppContext, point, prelude::*, px,
};
use hbs_ui::{
    fixtures::rows::{RowSource, tree_rows_valid, tree_sources_invalid},
    icons::Icon,
    tree::{Tree, TreeError, TreeEvent, TreeFrame, TreeRow, TreeSource},
};
use std::rc::Rc;

mod fx_res;
mod fx_ui1b;
mod switches;

struct Fixture {
    harness: Harness<Tree>,
    events: Recorder<TreeEvent>,
}

/// An empty tree with focus in it.
fn open(cx: &mut TestAppContext) -> Fixture {
    let mut harness = Harness::new(cx, &[], |appearance, _, cx| {
        cx.new(|cx| Tree::new("폴더 없음", appearance, 1, cx))
    });
    let tree = harness.part.clone();
    let events = harness.record::<Tree, TreeEvent>(&tree);
    let focus = harness.read(|tree, cx| tree.focus_handle(cx));
    harness.focus(&focus);
    Fixture { harness, events }
}

/// A tree with the valid rows of the fixture.
fn open_valid(cx: &mut TestAppContext) -> Fixture {
    let mut f = open(cx);
    f.show(RowSource::new(tree_rows_valid()));
    f
}

impl Fixture {
    /// Gives the tree `source` without drawing; the returned handle reads its counts.
    fn give(&mut self, source: RowSource) -> Rc<RowSource> {
        let source = Rc::new(source);
        let given: Rc<dyn TreeSource> = source.clone();
        self.harness
            .update(|tree, _, cx| tree.set_source(given, cx));
        source
    }

    /// Gives the tree `source` and returns what `set_source` itself asked of it as (rows,
    /// positions, parents). The counts are read inside the call's update: gpui's test
    /// platform draws the window when an update that notified ends, and that frame's asks are
    /// not the call's.
    fn give_counted(&mut self, source: RowSource) -> (Rc<RowSource>, (usize, usize, usize)) {
        let source = Rc::new(source);
        let given: Rc<dyn TreeSource> = source.clone();
        let counted = source.clone();
        let counts = self.harness.update(move |tree, _, cx| {
            tree.set_source(given, cx);
            (
                counted.rows_asked(),
                counted.positions_asked(),
                counted.parents_asked(),
            )
        });
        (source, counts)
    }

    /// Gives the tree `source` and draws a frame.
    fn show(&mut self, source: RowSource) -> Rc<RowSource> {
        let source = self.give(source);
        self.harness.draw();
        source
    }

    fn select(&mut self, id: &str) -> Result<(), TreeError> {
        let answer = self.harness.update(|tree, _, cx| tree.select(id, cx));
        self.harness.draw();
        answer
    }

    fn selected(&mut self) -> Option<SharedString> {
        self.harness.read(|tree, _| tree.selected())
    }

    fn frame(&mut self) -> TreeFrame {
        self.harness.read(|tree, _| tree.frame())
    }

    /// Selects `id` and forgets the event.
    fn at(&mut self, id: &str) {
        self.select(id).unwrap();
        self.events.take();
    }

    /// The painted rows as (index, fault).
    fn faults(&mut self) -> Vec<(usize, Option<TreeError>)> {
        self.frame()
            .rows
            .iter()
            .map(|row| (row.index, row.fault))
            .collect()
    }

    /// The centre of the painted row `index`.
    fn row_centre(&mut self, index: usize) -> Point<Pixels> {
        let row = self
            .frame()
            .rows
            .into_iter()
            .find(|row| row.index == index)
            .unwrap();
        row.bounds.center()
    }

    /// The centre of the chevron place of the painted row `index`: the row's padding, one
    /// rem per depth, then a place of one icon.
    fn chevron(&mut self, index: usize) -> Point<Pixels> {
        let metrics = self.harness.style().metrics;
        let row = self
            .frame()
            .rows
            .into_iter()
            .find(|row| row.index == index)
            .unwrap();
        point(
            row.bounds.left()
                + px(metrics.padding()
                    + metrics.rem_pixels(f32::from(row.depth))
                    + metrics.icon_size() / 2.),
            row.bounds.center().y,
        )
    }
}

fn toggle(id: &str, expand: bool) -> TreeEvent {
    TreeEvent::ToggleRequested {
        id: SharedString::from(id.to_owned()),
        expand,
    }
}

fn selected(id: &str) -> TreeEvent {
    TreeEvent::Selected {
        id: SharedString::from(id.to_owned()),
    }
}

fn activated(id: &str) -> TreeEvent {
    TreeEvent::Activated {
        id: SharedString::from(id.to_owned()),
    }
}

fn row(id: &str, depth: u16, label: &str, expanded: Option<bool>) -> TreeRow {
    TreeRow {
        label: SharedString::from(label.to_owned()),
        id: SharedString::from(id.to_owned()),
        depth,
        detail: None,
        icon: Some(if expanded.is_some() {
            Icon::Folder
        } else {
            Icon::File
        }),
        expanded,
    }
}

fn file(id: String, depth: u16) -> TreeRow {
    row(&id, depth, &id, None)
}

/// One expanded folder over `count - 1` files.
fn one_folder(count: usize) -> Vec<TreeRow> {
    (0..count)
        .map(|i| {
            if i == 0 {
                row("견본 0", 0, "견본 0", Some(true))
            } else {
                file(format!("견본 {i}"), 1)
            }
        })
        .collect()
}

// --- the row source: what the tree asks -------------------------------------------------

#[gpui::test]
fn a_frame_of_fifty_thousand_rows_asks_and_builds_only_the_rows_of_the_viewport(
    cx: &mut TestAppContext,
) {
    let mut f = open(cx);
    let source = f.show(RowSource::new(one_folder(50_000)));
    let row_height = f.harness.style().metrics.tree_row_height();
    for id in ["견본 0", "견본 25000", "견본 49999"] {
        f.select(id).unwrap();
        source.forget_asked();
        f.harness.draw();
        let frame = f.frame();
        let viewport = frame.viewport.unwrap();
        let fits = (f32::from(viewport.size.height) / row_height).ceil() as usize + 1;
        assert!(!frame.rows.is_empty());
        assert!(frame.rows.len() <= fits, "{} rows", frame.rows.len());
        assert!(
            frame.constructed <= frame.rows.len() + 4,
            "built {} for {} painted",
            frame.constructed,
            frame.rows.len()
        );
        // Each built row is asked for once, and the row before the first painted one once
        // more to check its depth: the asks follow the painted rows, not the 50 000.
        let asked = source.rows_asked();
        assert!(
            asked >= frame.rows.len() && asked <= frame.constructed + 1,
            "asked {asked} rows for {} built",
            frame.constructed
        );
        let first = frame.rows.iter().map(|row| row.index).min().unwrap();
        for index in source.asked_rows() {
            assert!(
                index == 0
                    || (first.saturating_sub(1)..=first + frame.constructed).contains(&index),
                "row {index} asked; painted from {first}"
            );
        }
        // A position per built row; a parent per built row and one per range for the row
        // before it (one folder: no step back to walk up).
        assert!(source.positions_asked() <= frame.constructed, "{id}");
        assert!(source.parents_asked() <= frame.constructed + 2, "{id}");
        let row = frame
            .rows
            .iter()
            .find(|row| row.selected)
            .expect("the selected row is painted");
        assert!(
            row.bounds.top() >= viewport.top() && row.bounds.bottom() <= viewport.bottom(),
            "{row:?} outside {viewport:?}"
        );
        assert!(frame.rows.iter().all(|row| row.fault.is_none()));
    }
}

#[gpui::test]
fn giving_a_source_asks_only_for_the_selected_ids_row(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let first = f.show(RowSource::new(one_folder(50_000)));
    first.forget_asked();
    // Without a selection the tree asks the new source nothing at all, and the old one
    // nothing either.
    let mut rows = one_folder(50_000);
    let (second, counts) = f.give_counted(RowSource::new(rows.clone()));
    assert_eq!(counts, (0, 0, 0));
    assert_eq!(first.rows_asked(), 0);
    f.harness.draw();
    f.at("견본 30000");
    // With a selection: its id's position, that row and the row before it, and their
    // parents. Nothing in proportion to the 50 000 rows, old or new.
    rows.insert(1, file("새 견본".to_owned(), 1));
    second.forget_asked();
    let (_third, (rows_asked, positions_asked, parents_asked)) =
        f.give_counted(RowSource::new(rows));
    assert!(rows_asked <= 2, "{rows_asked}");
    assert!(positions_asked <= 2, "{positions_asked}");
    assert!(parents_asked <= 2, "{parents_asked}");
    assert_eq!(second.rows_asked(), 0, "the old source is not read");
    f.harness.draw();
    assert_eq!(f.selected().as_deref(), Some("견본 30000"));
    let marks: Vec<usize> = f
        .frame()
        .rows
        .iter()
        .filter(|row| row.selected)
        .map(|row| row.index)
        .collect();
    assert_eq!(marks, [30_001], "the selection moved with its row");
    assert!(f.events.take().is_empty(), "a kept selection is no event");
}

#[gpui::test]
fn left_goes_to_a_far_parent_through_the_source_without_scanning(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let source = f.show(RowSource::new(one_folder(50_000)));
    f.at("견본 49999");
    source.forget_asked();
    assert!(!f.harness.key("left"));
    assert_eq!(f.events.take(), [selected("견본 0")]);
    // The key asks for the selected row, the row before it and the parent the source names;
    // the frames drawn after it ask for the rows around the two ends. No row in between is
    // asked for, as a walk up the rows would.
    let asked = source.asked_rows();
    assert!(!asked.is_empty());
    for index in asked {
        assert!(!(100..49_900).contains(&index), "row {index} asked");
    }
}

// --- frames ------------------------------------------------------------------------------

#[gpui::test]
fn the_frame_records_depth_expansion_selection_and_no_fault(cx: &mut TestAppContext) {
    let mut f = open_valid(cx);
    let rows = tree_rows_valid();
    let frame = f.frame();
    assert!(!frame.empty);
    let painted: Vec<_> = frame
        .rows
        .iter()
        .map(|row| (row.index, row.depth, row.expanded, row.selected, row.fault))
        .collect();
    let expected: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(index, row)| (index, row.depth, row.expanded, false, None))
        .collect();
    assert_eq!(painted, expected);
    f.select("bench/power/voltage").unwrap();
    let marks: Vec<bool> = f.frame().rows.iter().map(|row| row.selected).collect();
    assert_eq!(
        marks,
        [false, false, false, false, true, false, false, false]
    );
    let height = px(f.harness.style().metrics.tree_row_height());
    let pixel = f.harness.cx.update(|w, _| px(1. / w.scale_factor()));
    for pair in f.frame().rows.windows(2) {
        assert_eq!(pair[0].bounds.bottom(), pair[1].bounds.top());
        assert!((pair[0].bounds.size.height - height).abs() <= pixel);
    }
}

#[gpui::test]
fn the_selection_survives_a_new_source_by_id(cx: &mut TestAppContext) {
    let mut f = open_valid(cx);
    f.at("bench/power");
    let mut rows = tree_rows_valid();
    rows.insert(0, file("first".to_owned(), 0));
    f.show(RowSource::new(rows));
    assert_eq!(f.selected().as_deref(), Some("bench/power"));
    let marks: Vec<usize> = f
        .frame()
        .rows
        .iter()
        .filter(|row| row.selected)
        .map(|row| row.index)
        .collect();
    assert_eq!(marks, [4], "the selection moved with its row");
    let rows: Vec<TreeRow> = tree_rows_valid()
        .into_iter()
        .filter(|row| !row.id.starts_with("bench/power"))
        .collect();
    f.show(RowSource::new(rows));
    assert_eq!(f.selected(), None);
    assert!(f.frame().rows.iter().all(|row| !row.selected));
    assert!(
        f.events.take().is_empty(),
        "a kept or dropped selection is no event"
    );
}

#[gpui::test]
fn select_refuses_an_unknown_id_and_changes_nothing(cx: &mut TestAppContext) {
    let mut f = open_valid(cx);
    f.at("notes");
    assert_eq!(f.select("nothing"), Err(TreeError::UnknownId));
    assert_eq!(f.selected().as_deref(), Some("notes"));
    assert!(f.events.take().is_empty());
    f.select("profiles").unwrap();
    f.select("profiles").unwrap();
    assert_eq!(f.events.take(), [selected("profiles")]);
}

#[gpui::test]
fn an_empty_tree_shows_its_label_and_takes_no_key(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let frame = f.frame();
    assert!(frame.empty);
    assert!(frame.rows.is_empty());
    assert_eq!(frame.constructed, 0);
    for key in [
        "down", "up", "home", "end", "right", "left", "enter", "space",
    ] {
        assert!(f.harness.key(key), "{key}");
    }
    assert_eq!(f.selected(), None);
    // A source without rows is the empty tree as well.
    f.show(RowSource::new(tree_rows_valid()));
    f.at("notes");
    f.show(RowSource::new(Vec::new()));
    let frame = f.frame();
    assert!(frame.empty && frame.rows.is_empty());
    assert_eq!(f.selected(), None);
    assert!(f.harness.key("down"));
    assert!(f.events.take().is_empty());
}

// --- faulty rows -------------------------------------------------------------------------

#[gpui::test]
fn each_faulty_row_is_drawn_in_its_place_with_its_fault(cx: &mut TestAppContext) {
    let mut f = open(cx);
    for case in tree_sources_invalid() {
        let count = case.source.len();
        f.show(case.source);
        let frame = f.frame();
        assert!(!frame.empty, "{}", case.name);
        // Every row is painted in its place, the faulty one included, and only it carries
        // a fault.
        let expected: Vec<(usize, Option<TreeError>)> = (0..count)
            .map(|index| (index, (index == case.row).then_some(case.error)))
            .collect();
        assert_eq!(f.faults(), expected, "{}", case.name);
        let height = px(f.harness.style().metrics.tree_row_height());
        let pixel = f.harness.cx.update(|w, _| px(1. / w.scale_factor()));
        for pair in frame.rows.windows(2) {
            assert_eq!(
                pair[0].bounds.bottom(),
                pair[1].bounds.top(),
                "{}",
                case.name
            );
            assert!(
                (pair[0].bounds.size.height - height).abs() <= pixel,
                "{}",
                case.name
            );
        }
    }
    assert!(f.events.take().is_empty());
}

#[gpui::test]
fn a_missing_row_is_drawn_as_a_leaf_of_depth_0_and_the_row_after_it_names_it(
    cx: &mut TestAppContext,
) {
    let mut f = open(cx);
    let rows = vec![
        row("a", 0, "가", Some(true)),
        row("a/b", 1, "나", None),
        row("a/c", 1, "다", None),
    ];
    // A source that claims one more row than it gives: the hole is its last row.
    f.show(RowSource::new(rows.clone()).with_len(4));
    let last = f
        .frame()
        .rows
        .into_iter()
        .find(|row| row.index == 3)
        .unwrap();
    assert_eq!(
        (last.depth, last.expanded, last.fault),
        (0, None, Some(TreeError::MissingRow { index: 3 }))
    );
    // A source with a hole at row 1: the row after it cannot be checked against it.
    struct Hole(Vec<TreeRow>);
    impl TreeSource for Hole {
        fn len(&self) -> usize {
            self.0.len() + 1
        }
        fn row(&self, index: usize) -> Option<TreeRow> {
            match index {
                1 => None,
                0 => self.0.first().cloned(),
                _ => self.0.get(index - 1).cloned(),
            }
        }
        fn position(&self, id: &str) -> Option<usize> {
            let at = self.0.iter().position(|row| row.id == id)?;
            Some(if at == 0 { 0 } else { at + 1 })
        }
        fn parent(&self, index: usize) -> Option<usize> {
            (index > 0).then_some(0)
        }
    }
    let hole: Rc<dyn TreeSource> = Rc::new(Hole(rows));
    f.harness.update(|tree, _, cx| tree.set_source(hole, cx));
    f.harness.draw();
    assert_eq!(
        f.faults(),
        [
            (0, None),
            (1, Some(TreeError::MissingRow { index: 1 })),
            (2, Some(TreeError::MissingRow { index: 1 })),
            (3, None),
        ]
    );
    assert_eq!(
        f.select("a/b"),
        Err(TreeError::MissingRow { index: 1 }),
        "the row after the hole cannot be checked"
    );
    assert_eq!(f.select("a/c"), Ok(()));
    assert_eq!(f.events.take(), [selected("a/c")]);
}

#[gpui::test]
fn a_faulty_row_takes_the_selection_but_is_named_to_no_one(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.show(RowSource::new(vec![
        row("a", 0, "가", Some(true)),
        row("a/b", 1, " ", Some(false)),
        row("a/c", 1, "다", None),
    ]));
    let fault = TreeError::EmptyLabel { index: 1 };
    assert_eq!(f.faults(), [(0, None), (1, Some(fault)), (2, None)]);
    // The list keys move onto it like any row; no event names it, and `selected` is none.
    f.at("a");
    assert!(!f.harness.key("down"));
    assert!(f.events.take().is_empty());
    assert_eq!(f.selected(), None);
    let marks: Vec<bool> = f.frame().rows.iter().map(|row| row.selected).collect();
    assert_eq!(marks, [false, true, false], "the tree shows where it is");
    // The row's own keys are taken and do nothing.
    for key in ["right", "left", "enter", "space"] {
        assert!(!f.harness.key(key), "{key}");
    }
    assert!(f.events.take().is_empty());
    assert_eq!(f.selected(), None);
    // Leaving it names the next row.
    assert!(!f.harness.key("down"));
    assert_eq!(f.events.take(), [selected("a/c")]);
    // `select` gives the fault and changes nothing.
    assert_eq!(f.select("a/b"), Err(fault));
    assert_eq!(f.selected().as_deref(), Some("a/c"));
    // A press selects it without an event; its chevron and a double press do nothing.
    let centre = f.row_centre(1);
    f.harness.click(centre, Modifiers::none());
    assert!(f.events.take().is_empty());
    assert_eq!(f.selected(), None);
    let chevron = f.chevron(1);
    f.harness.click(chevron, Modifiers::none());
    assert!(f.events.take().is_empty());
    f.harness.double_click(centre);
    assert!(f.events.take().is_empty());
    // A new source drops a selection on a faulty row: there is no id to follow.
    f.show(RowSource::new(tree_rows_valid()));
    assert_eq!(f.selected(), None);
    assert!(f.frame().rows.iter().all(|row| !row.selected));
    assert!(f.events.take().is_empty());
}

#[gpui::test]
fn a_row_whose_id_leads_elsewhere_is_never_named_by_that_id(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.show(RowSource::new(vec![
        row("a", 0, "가", Some(true)),
        row("a/b", 1, "나", None),
        row("a", 1, "다", None),
    ]));
    assert_eq!(
        f.faults(),
        [
            (0, None),
            (1, None),
            (2, Some(TreeError::DuplicateId { index: 2 }))
        ]
    );
    // The id belongs to the first row; selecting it never reaches the third.
    assert_eq!(f.select("a"), Ok(()));
    assert_eq!(f.events.take(), [selected("a")]);
    assert!(!f.harness.key("end"));
    assert!(f.events.take().is_empty(), "the third row is not named `a`");
    let centre = f.row_centre(2);
    f.harness.double_click(centre);
    assert!(f.events.take().is_empty());
}

#[gpui::test]
fn a_press_on_a_row_drawn_from_an_earlier_source_does_nothing(cx: &mut TestAppContext) {
    let mut f = open_valid(cx);
    let readme = f.row_centre(2);
    // The new source is given and the press comes in the same update, before any frame of
    // the new source: it lands on a row of the old frame.
    let mut rows = tree_rows_valid();
    rows.insert(0, file("first".to_owned(), 0));
    let given: Rc<dyn TreeSource> = Rc::new(RowSource::new(rows));
    let tree = f.harness.part.clone();
    f.harness.cx.update(|window, cx| {
        tree.update(cx, |tree, cx| tree.set_source(given, cx));
        let down = MouseDownEvent {
            position: readme,
            modifiers: Modifiers::none(),
            button: MouseButton::Left,
            click_count: 1,
            first_mouse: false,
        };
        let up = MouseUpEvent {
            position: readme,
            modifiers: Modifiers::none(),
            button: MouseButton::Left,
            click_count: 1,
        };
        window.dispatch_event(PlatformInput::MouseDown(down), cx);
        window.dispatch_event(PlatformInput::MouseUp(up), cx);
    });
    f.harness.draw();
    assert!(f.events.take().is_empty());
    assert_eq!(f.selected(), None);
    // After the frame the same place is the row now there.
    f.harness.click(readme, Modifiers::none());
    assert_eq!(f.events.take(), [selected("bench/link")]);
}

// --- keys --------------------------------------------------------------------------------

#[gpui::test]
fn paging_uses_the_number_of_tree_rows_in_the_viewport(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.harness.cx.simulate_resize(gpui::size(px(480.), px(228.)));
    f.show(RowSource::new(
        (0..80).map(|i| file(i.to_string(), 0)).collect(),
    ));
    let frame = f.frame();
    let height = frame.viewport.unwrap().size.height;
    let row_height = frame.rows[0].bounds.size.height;
    let page = (f32::from(height) / f32::from(row_height)).floor() as usize;
    assert!((8..20).contains(&page));
    f.at("0");
    f.harness.key("pagedown");
    assert_eq!(f.selected().unwrap().as_ref(), page.to_string());
    f.harness.key("pageup");
    assert_eq!(f.selected().as_deref(), Some("0"));
    f.harness.update(|tree, _, cx| tree.allow_marks(cx));
    f.harness.key("shift-pagedown");
    assert_eq!(f.selected().unwrap().as_ref(), page.to_string());
    f.harness.key("ctrl-pageup");
    assert_eq!(f.selected().as_deref(), Some("0"));
}

#[gpui::test]
fn the_list_keys_move_the_selection(cx: &mut TestAppContext) {
    let mut f = open_valid(cx);
    assert!(!f.harness.key("down"));
    assert_eq!(f.events.take(), [selected("bench")]);
    assert!(!f.harness.key("down"));
    assert_eq!(f.events.take(), [selected("bench/link")]);
    assert!(!f.harness.key("end"));
    assert_eq!(f.events.take(), [selected("notes")]);
    assert!(!f.harness.key("down"), "the last row stops");
    assert!(f.events.take().is_empty());
    assert!(!f.harness.key("up"));
    assert_eq!(f.events.take(), [selected("profiles")]);
    assert!(!f.harness.key("home"));
    assert_eq!(f.events.take(), [selected("bench")]);
    assert!(!f.harness.key("pagedown"));
    assert_eq!(
        f.events.take(),
        [selected("notes")],
        "a page beyond the end stops"
    );
    assert!(!f.harness.key("pageup"));
    assert_eq!(f.events.take(), [selected("bench")]);
    assert!(
        f.harness.key("shift-down"),
        "a key with a modifier is not the tree's"
    );
}

#[gpui::test]
fn right_and_left_request_toggles_or_move_to_a_child_and_a_parent(cx: &mut TestAppContext) {
    let mut f = open_valid(cx);
    // A collapsed row asks to expand and keeps its selection.
    f.at("bench/link");
    assert!(!f.harness.key("right"));
    assert_eq!(f.events.take(), [toggle("bench/link", true)]);
    assert_eq!(f.selected().as_deref(), Some("bench/link"));
    // An expanded row moves to its first child.
    f.at("bench");
    assert!(!f.harness.key("right"));
    assert_eq!(f.events.take(), [selected("bench/link")]);
    // A leaf: `right` does nothing.
    f.at("bench/readme");
    assert!(!f.harness.key("right"));
    assert!(f.events.take().is_empty());
    // `left` on a leaf or a collapsed row moves to the parent.
    f.at("bench/power/voltage");
    assert!(!f.harness.key("left"));
    assert_eq!(f.events.take(), [selected("bench/power")]);
    f.at("bench/link");
    assert!(!f.harness.key("left"));
    assert_eq!(f.events.take(), [selected("bench")]);
    // `left` on an expanded row asks to collapse.
    f.at("bench/power");
    assert!(!f.harness.key("left"));
    assert_eq!(f.events.take(), [toggle("bench/power", false)]);
    // A row of depth 0 has no parent.
    f.at("notes");
    assert!(!f.harness.key("left"));
    assert!(f.events.take().is_empty());
    assert_eq!(f.selected().as_deref(), Some("notes"));
}

#[gpui::test]
fn enter_and_space_toggle_a_row_that_can_expand_and_activate_a_leaf(cx: &mut TestAppContext) {
    let mut f = open_valid(cx);
    for key in ["enter", "space"] {
        f.at("bench");
        assert!(!f.harness.key(key));
        assert_eq!(f.events.take(), [toggle("bench", false)], "{key}");
        f.at("profiles");
        assert!(!f.harness.key(key));
        assert_eq!(f.events.take(), [toggle("profiles", true)], "{key}");
        f.at("bench/power/limit");
        assert!(!f.harness.key(key));
        assert_eq!(f.events.take(), [activated("bench/power/limit")], "{key}");
    }
    // Without a selection these keys are not the tree's.
    f.show(RowSource::new(Vec::new()));
    f.show(RowSource::new(tree_rows_valid()));
    assert_eq!(f.selected(), None);
    assert!(f.harness.key("enter"));
    assert!(f.harness.key("right"));
    assert!(f.events.take().is_empty());
}

// --- pointer -----------------------------------------------------------------------------

#[gpui::test]
fn a_press_selects_a_chevron_press_toggles_and_a_double_press_activates(cx: &mut TestAppContext) {
    let mut f = open_valid(cx);
    let root = f.harness.root_focus();
    f.harness.focus(&root);
    let readme = f.frame().rows[2].bounds;
    f.harness.click(readme.center(), Modifiers::none());
    assert_eq!(f.events.take(), [selected("bench/readme")]);
    let focus = f.harness.read(|tree, cx| tree.focus_handle(cx));
    assert!(f.harness.is_focused(&focus), "a press focuses the tree");
    // The chevron of the collapsed `bench/link` (depth 1) asks to expand and selects
    // nothing.
    let chevron = f.chevron(1);
    f.harness.click(chevron, Modifiers::none());
    assert_eq!(f.events.take(), [toggle("bench/link", true)]);
    assert_eq!(f.selected().as_deref(), Some("bench/readme"));
    // The chevron of the expanded `bench/power` asks to collapse.
    let chevron = f.chevron(3);
    f.harness.click(chevron, Modifiers::none());
    assert_eq!(f.events.take(), [toggle("bench/power", false)]);
    let limit = f.frame().rows[5].bounds;
    f.harness.double_click(limit.center());
    assert_eq!(
        f.events.take(),
        [
            selected("bench/power/limit"),
            activated("bench/power/limit")
        ]
    );
    // A double press on a row that can expand activates it as well.
    let profiles = f.frame().rows[6].bounds;
    f.harness.double_click(profiles.center());
    assert_eq!(
        f.events.take(),
        [selected("profiles"), activated("profiles")]
    );
}

#[gpui::test]
fn the_rows_follow_the_font(cx: &mut TestAppContext) {
    let mut f = open_valid(cx);
    f.at("notes");
    for font in [12, 24, 16] {
        f.harness.fonts(font, font);
        let frame = f.frame();
        let height = 1.6 * font as f32;
        assert_eq!(f.harness.style().metrics.tree_row_height(), height);
        let pixel = f.harness.cx.update(|w, _| px(1. / w.scale_factor()));
        assert!((frame.rows[0].bounds.size.height - px(height)).abs() <= pixel);
        assert!(frame.rows.iter().any(|row| row.selected));
    }
}
