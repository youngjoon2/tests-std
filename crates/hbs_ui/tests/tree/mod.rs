//! The tree: frames, keys and toggle requests (S1-CG plan 1.3; package S1-G1b).
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use crate::support::{Harness, Recorder};
use gpui::{
    Focusable, Modifiers, Pixels, Point, SharedString, TestAppContext, point, prelude::*, px,
};
use hbs_ui::{
    fixtures::rows::{tree_rows_invalid, tree_rows_valid},
    icons::Icon,
    tree::{Tree, TreeError, TreeEvent, TreeFrame, TreeRow},
};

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
    f.set_rows(tree_rows_valid()).unwrap();
    f
}

impl Fixture {
    fn set_rows(&mut self, rows: Vec<TreeRow>) -> Result<(), TreeError> {
        let answer = self.harness.update(|tree, _, cx| tree.set_rows(rows, cx));
        self.harness.draw();
        answer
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

fn file(id: String, depth: u16) -> TreeRow {
    TreeRow {
        label: id.clone().into(),
        id: id.into(),
        depth,
        detail: None,
        icon: Some(Icon::File),
        expanded: None,
    }
}

// --- frames ------------------------------------------------------------------------------

#[gpui::test]
fn fifty_thousand_rows_build_only_the_rows_of_the_viewport(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let rows: Vec<TreeRow> = (0..50_000)
        .map(|i| file(format!("견본 {i}"), if i == 0 { 0 } else { 1 }))
        .collect();
    f.set_rows(rows).unwrap();
    let row_height = f.harness.style().metrics.row_height();
    for id in ["견본 0", "견본 25000", "견본 49999"] {
        f.select(id).unwrap();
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
        let row = frame
            .rows
            .iter()
            .find(|row| row.selected)
            .expect("the selected row is painted");
        assert!(
            row.bounds.top() >= viewport.top() && row.bounds.bottom() <= viewport.bottom(),
            "{row:?} outside {viewport:?}"
        );
    }
}

#[gpui::test]
fn the_frame_records_depth_expansion_and_selection(cx: &mut TestAppContext) {
    let mut f = open_valid(cx);
    let rows = tree_rows_valid();
    let frame = f.frame();
    assert!(!frame.empty);
    let painted: Vec<_> = frame
        .rows
        .iter()
        .map(|row| (row.index, row.depth, row.expanded, row.selected))
        .collect();
    let expected: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(index, row)| (index, row.depth, row.expanded, false))
        .collect();
    assert_eq!(painted, expected);
    f.select("bench/power/voltage").unwrap();
    let marks: Vec<bool> = f.frame().rows.iter().map(|row| row.selected).collect();
    assert_eq!(
        marks,
        [false, false, false, false, true, false, false, false]
    );
    let height = f.harness.style().metrics.row_height();
    for pair in f.frame().rows.windows(2) {
        assert_eq!(pair[0].bounds.bottom(), pair[1].bounds.top());
        assert_eq!(pair[0].bounds.size.height, px(height));
    }
}

#[gpui::test]
fn set_rows_refuses_each_invalid_set_and_changes_nothing(cx: &mut TestAppContext) {
    let mut f = open_valid(cx);
    f.at("bench/power");
    let before = (f.frame(), f.selected());
    for case in tree_rows_invalid() {
        assert_eq!(f.set_rows(case.rows), Err(case.error), "{}", case.name);
        assert_eq!((f.frame(), f.selected()), before, "{}", case.name);
    }
    assert!(f.events.take().is_empty());
}

#[gpui::test]
fn the_selection_survives_set_rows_by_id(cx: &mut TestAppContext) {
    let mut f = open_valid(cx);
    f.at("bench/power");
    let mut rows = tree_rows_valid();
    rows.insert(0, file("first".to_owned(), 0));
    f.set_rows(rows).unwrap();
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
    f.set_rows(rows).unwrap();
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
    assert!(f.events.take().is_empty());
}

// --- keys --------------------------------------------------------------------------------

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
    f.set_rows(Vec::new()).unwrap();
    f.set_rows(tree_rows_valid()).unwrap();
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
        assert_eq!(frame.rows[0].bounds.size.height, px(2. * font as f32));
        assert!(frame.rows.iter().any(|row| row.selected));
    }
}
