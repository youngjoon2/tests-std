//! The selection (`hbs_view_explorer.md` 49.6 item 8, case list "선택"): the kit keeps it by
//! id across sources. A row id holds the snapshot's generation, the entry and the test, so the
//! selection stays on its row when the expansion, the filter or the unsaved entries change
//! and goes when a rescan makes a new generation.

use gpui::TestAppContext;

use super::unsaved::{move_down, open};
use super::{chevron, click, labels, project, ready, selected};

/// The label of the selected row.
fn selected_label(h: &mut crate::support::ExplorerHarness) -> Option<String> {
    let index = selected(h)?;
    Some(h.frame().rows[index].label.to_string())
}

#[gpui::test]
fn the_selection_follows_its_row_until_a_rescan(cx: &mut TestAppContext) {
    let (mut h, scratch, snapshot) = project("explorer-selection", cx);
    let tree = h.tree_focus();
    h.focus(&tree);
    assert!(!h.key("down"));
    assert!(!h.key("down"));
    assert!(!h.key("right"));
    assert!(!h.key("end"));
    assert_eq!(selected(&mut h), Some(4));
    assert_eq!(selected_label(&mut h).as_deref(), Some("README.md"));

    // A chevron press expands a folder above it without selecting: the selected row moves
    // down and stays selected.
    let at = chevron(&mut h, 2);
    click(&mut h, at);
    assert_eq!(
        labels(&h.frame().rows),
        [
            "drafts",
            "tests",
            "전원 시험",
            "power cycle.hbt",
            "boot.hbt",
            "README.md"
        ]
    );
    assert_eq!(selected(&mut h), Some(5));
    assert_eq!(selected_label(&mut h).as_deref(), Some("README.md"));

    // The test row stays selected under a filter that keeps it, and after it.
    let at = chevron(&mut h, 3);
    click(&mut h, at);
    assert!(!h.key("up"));
    assert!(!h.key("up"));
    assert_eq!(selected(&mut h), Some(4));
    assert_eq!(selected_label(&mut h).as_deref(), Some("전원 껐다 켜기"));
    h.set_filter("smoke");
    h.draw();
    assert_eq!(selected(&mut h), Some(3));
    assert_eq!(selected_label(&mut h).as_deref(), Some("전원 껐다 켜기"));
    h.set_filter("");
    h.draw();
    assert_eq!(selected(&mut h), Some(4));

    // A new snapshot of the same scan (its file now has unsaved edits) keeps it.
    let builds = h.frame().builds;
    let power = open(&mut h, &snapshot, r"tests\전원 시험\power cycle.hbt");
    move_down(&mut h, power, 5);
    assert_eq!(h.frame().builds, builds + 1);
    assert_eq!(ready(&mut h).generation(), snapshot.generation());
    assert_eq!(selected(&mut h), Some(4));
    assert_eq!(selected_label(&mut h).as_deref(), Some("전원 껐다 켜기"));

    // A rescan is a new generation: the selection goes, without an event; the expansion,
    // kept by path, stays.
    let project = h.project.clone();
    h.cx.update(|_, cx| project.update(cx, |project, cx| project.rescan(cx)))
        .unwrap();
    h.draw();
    assert_ne!(ready(&mut h).generation(), snapshot.generation());
    assert_eq!(selected(&mut h), None);
    assert_eq!(
        labels(&h.frame().rows),
        [
            "drafts",
            "tests",
            "전원 시험",
            "power cycle.hbt",
            "전원 껐다 켜기",
            "boot.hbt",
            "README.md"
        ]
    );
    scratch.finish();
}
