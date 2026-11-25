//! Package FX-UI1b (judgment 96, wave 2): what the tree's rows give the reader. The label keeps
//! its place beside a long detail (FR-UXA-22), a long tree shows its scroll bar (FR-UXA-23), and
//! the selected row's text can be copied (FR-UXB-13).

use super::{Fixture, one_folder, open, row};
use gpui::{SharedString, TestAppContext};
use hbs_ui::fixtures::rows::RowSource;
use hbs_ui::tree::TreeRow;

/// A leaf row with `label` and `detail`.
fn with_detail(id: &str, label: &str, detail: &str) -> TreeRow {
    TreeRow {
        detail: Some(SharedString::from(detail.to_owned())),
        ..row(id, 0, label, None)
    }
}

fn width(f: &mut Fixture, selector: &'static str) -> f32 {
    match f.harness.bounds(selector) {
        Some(bounds) => f32::from(bounds.size.width),
        None => panic!("{selector} was not painted"),
    }
}

/// FR-UXA-22: catches a detail that takes the row's width before the label. A short label
/// beside a detail far longer than the row is as wide as beside a one-letter detail, and the
/// detail is cut in the place that is left. Before FX-UI1b the label was laid out from a basis
/// of 0 and the detail took its whole width first.
#[gpui::test]
fn a_long_detail_does_not_push_the_label_out(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let detail = "낡음 ".repeat(400);
    f.show(RowSource::new(vec![
        with_detail("a", "문제 · 텍스트 · line-invalid · 3:1", &detail),
        with_detail("b", "문제 · 텍스트 · line-invalid · 3:1", "x"),
    ]));
    let row_width = f32::from(f.frame().rows[0].bounds.size.width);
    let label = width(&mut f, "tree-label-0");
    let alone = width(&mut f, "tree-label-1");
    let shown_detail = width(&mut f, "tree-detail-0");
    assert!(
        label > 0. && (label - alone).abs() < 1.,
        "{label} beside a long detail, {alone} beside a short one"
    );
    assert!(
        shown_detail > 0. && shown_detail < row_width - label,
        "{shown_detail} of {row_width}"
    );
    // A label longer than the row takes at most its share and leaves the detail a place.
    let long = "가".repeat(400);
    f.show(RowSource::new(vec![with_detail("c", &long, &detail)]));
    let label = width(&mut f, "tree-label-0");
    let shown_detail = width(&mut f, "tree-detail-0");
    assert!(label <= row_width * 0.6 + 1., "{label} of {row_width}");
    assert!(shown_detail > 0., "the detail has no place");
}

/// FR-UXA-23: catches a tree with no scroll bar. A tree of more rows than fit shows the bar;
/// one that fits and an empty one show none. Before FX-UI1b the tree had no bar at all.
#[gpui::test]
fn a_tree_longer_than_its_view_shows_a_scroll_bar(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.show(RowSource::new(one_folder(500)));
    let bar = f.harness.read(|tree, _| tree.scrollbar_frame());
    let Some(bar) = bar else {
        panic!("no scroll bar over 500 rows")
    };
    assert!(bar.thumb.size.height < bar.track.size.height);
    f.show(RowSource::new(one_folder(2)));
    assert!(f.harness.read(|tree, _| tree.scrollbar_frame()).is_none());
    f.show(RowSource::new(Vec::new()));
    assert!(f.harness.read(|tree, _| tree.scrollbar_frame()).is_none());
}

/// FR-UXB-13: catches a tree whose rows cannot be copied. Ctrl+C on the selected row puts its
/// label and detail on the clipboard; without a selection the clipboard is left as it was.
/// Before FX-UI1b the tree took no Ctrl+C and the clipboard kept its text.
#[gpui::test]
fn ctrl_c_copies_the_selected_row(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.show(RowSource::new(vec![
        with_detail("run", "2026-11-25 10:00 UTC", "C:\runs\0001 · 종료 코드 0"),
        row("plain", 0, "벤치", None),
    ]));
    f.harness.set_clipboard("전");
    f.harness.key("ctrl-c");
    assert_eq!(f.harness.clipboard().as_deref(), Some("전"));
    f.at("run");
    f.harness.key("ctrl-c");
    assert_eq!(
        f.harness.clipboard().as_deref(),
        Some("2026-11-25 10:00 UTC · C:\runs\0001 · 종료 코드 0")
    );
    f.at("plain");
    f.harness.key("ctrl-c");
    assert_eq!(f.harness.clipboard().as_deref(), Some("벤치"));
}
