//! The filter field (`hbs_view_explorer.md` 49.5, case list "거르기 칸"): text typed into it
//! is the filter of the record and of the rows; a pasted line break is refused and reported;
//! `enter` and `escape` in it do nothing; a toggle request while filtering changes nothing,
//! and the expansion comes back when the filter is emptied.

use gpui::{ClipboardItem, TestAppContext};
use hbs_ui::InputError;
use hbs_view_explorer::{ExplorerEvent, ExplorerRow, ExplorerView};

use super::{double_click, file, folder, labels, painted, project, test_row};

/// What the filter `smoke` keeps of the invented project.
fn smoke() -> Vec<ExplorerRow> {
    vec![
        folder(1, 0, "tests", true),
        folder(2, 1, "전원 시험", true),
        file(3, 2, "power cycle.hbt", Some(true), None),
        test_row(3, 0, 3, "전원 껐다 켜기", Some("smoke power")),
    ]
}

fn closed() -> Vec<ExplorerRow> {
    vec![
        folder(0, 0, "drafts", false),
        folder(1, 0, "tests", false),
        file(5, 0, "README.md", None, None),
    ]
}

#[gpui::test]
fn text_typed_into_the_field_is_the_filter(cx: &mut TestAppContext) {
    let (mut h, scratch, _snapshot) = project("explorer-filter-typing", cx);
    let view = h.view.clone();
    let events = h.record::<ExplorerView, ExplorerEvent>(&view);
    let field = h.filter_focus();
    h.focus(&field);
    h.keys("s m o k e");
    let frame = h.frame();
    assert_eq!(frame.filter.as_ref(), "smoke");
    assert_eq!(frame.rows.to_vec(), smoke());
    h.keys("space p o w e r");
    let frame = h.frame();
    assert_eq!(frame.filter.as_ref(), "smoke power");
    assert_eq!(frame.rows.to_vec(), smoke());
    // A name no test carries: nothing stays, and the tree shows its empty label.
    h.keys("space s l o w");
    let frame = h.frame();
    assert_eq!(frame.filter.as_ref(), "smoke power slow");
    assert!(frame.rows.is_empty(), "{:?}", labels(&frame.rows));
    assert_eq!(frame.tree.map(|tree| tree.empty), Some(true));
    // `enter` and `escape` in the field change nothing.
    let builds = h.frame().builds;
    h.keys("enter");
    h.keys("escape");
    let frame = h.frame();
    assert_eq!(frame.filter.as_ref(), "smoke power slow");
    assert_eq!(frame.builds, builds);
    // Emptying the field shows the folder by its expansion again.
    h.keys("ctrl-a backspace");
    let frame = h.frame();
    assert_eq!(frame.filter.as_ref(), "");
    assert_eq!(frame.rows.to_vec(), closed());
    assert!(events.take().is_empty());
    scratch.finish();
}

#[gpui::test]
fn a_pasted_line_break_is_refused_and_reported(cx: &mut TestAppContext) {
    let (mut h, scratch, _snapshot) = project("explorer-filter-paste", cx);
    let view = h.view.clone();
    let events = h.record::<ExplorerView, ExplorerEvent>(&view);
    let field = h.filter_focus();
    h.focus(&field);
    let builds = h.frame().builds;
    h.cx.write_to_clipboard(ClipboardItem::new_string("smoke\npower".to_owned()));
    h.keys("ctrl-v");
    assert_eq!(
        events.take(),
        [ExplorerEvent::FilterRejected(
            // The harness draws in Korean: the field's refusal is in its window's language.
            InputError::Multiline
                .message_in(hbs_ui::UiLanguage::Korean)
                .into()
        )]
    );
    let frame = h.frame();
    assert_eq!(frame.filter.as_ref(), "");
    assert_eq!(frame.builds, builds);
    assert_eq!(frame.rows.to_vec(), closed());
    // A pasted line without a break is taken.
    h.cx.write_to_clipboard(ClipboardItem::new_string("smoke".to_owned()));
    h.keys("ctrl-v");
    assert!(events.take().is_empty());
    assert_eq!(h.frame().rows.to_vec(), smoke());
    scratch.finish();
}

#[gpui::test]
fn a_toggle_while_filtering_changes_nothing(cx: &mut TestAppContext) {
    let (mut h, scratch, _snapshot) = project("explorer-filter-toggle", cx);
    let tree = h.tree_focus();
    h.focus(&tree);
    // `tests` expanded before the filter.
    assert!(!h.key("down"));
    assert!(!h.key("down"));
    assert!(!h.key("right"));
    let before = h.frame().rows.to_vec();
    assert_eq!(
        labels(&before),
        ["drafts", "tests", "전원 시험", "boot.hbt", "README.md"]
    );
    h.set_filter("smoke");
    h.draw();
    assert_eq!(h.frame().rows.to_vec(), smoke());
    let builds = h.frame().builds;
    // `left` on the expanded folder, `enter` on it, the chevron and a double press of a
    // folder ask to collapse: nothing changes.
    assert!(!h.key("home"));
    assert!(!h.key("left"));
    assert!(!h.key("enter"));
    let at = painted(&mut h, 1).bounds.center();
    double_click(&mut h, at);
    let at = super::chevron(&mut h, 2);
    super::click(&mut h, at);
    let frame = h.frame();
    assert_eq!(frame.rows.to_vec(), smoke());
    assert_eq!(frame.builds, builds);
    // The expansion from before the filter is used again once it is empty.
    h.set_filter("");
    h.draw();
    assert_eq!(h.frame().rows.to_vec(), before);
    scratch.finish();
}
