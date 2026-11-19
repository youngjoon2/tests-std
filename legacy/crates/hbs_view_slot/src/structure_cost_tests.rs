//! T112 criterion 9: an actual TC duplication preview in a 10,000-row document.
//! A small TC limits model edits; the full impact list still exercises a large
//! virtual preview. No native window, screenshot, timer, or desktop input is used.
use super::*;
use crate::panel::editing::PreviewPhase;
use hbs_project::slots::SlotPreviewStatus;
use std::time::Instant;

fn draw_settled(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

#[gpui::test]
fn ten_thousand_row_document_tc_duplication_keeps_both_lists_virtualized(cx: &mut TestAppContext) {
    let started = Instant::now();
    let mut original = format!("{HEADER}1,1,A,,300,copy me\n");
    for sequence in 1..=9_999 {
        original.push_str(&format!("2,{sequence},A,,300,other\n"));
    }
    let tree = Tree::new(&original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    // Document 03 §1: two TC heads, 10,000 slot heads and 10,000 data rows.
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).count()),
        20_002
    );
    cx.simulate_keystrokes("home alt-d");
    draw_settled(cx);
    view.update_in(cx, |panel, window, cx| {
        assert!(panel.has_draft());
        assert_eq!(panel.edit.key.read(cx).value(), "");
        assert_eq!(panel.uncommitted_documents(), vec![document.clone()]);
        panel.edit.key.update(cx, |input, cx| {
            input.set_value("3", window, cx).unwrap();
        });
    });
    cx.simulate_keystrokes("enter");
    draw_settled(cx);

    let preview_count = view.read_with(cx, |panel, cx| {
        assert_eq!(panel.preview_phase(), PreviewPhase::Ready);
        assert!(panel.can_apply(cx));
        assert_eq!(panel.uncommitted_documents(), vec![document.clone()]);
        panel.edit.list.read(cx).count()
    });
    document.read_with(cx, |document, _| {
        let SlotPreviewStatus::Ready(preview) = &document.slot_preview().unwrap().status else {
            panic!("TC duplication must produce a ready model preview");
        };
        // Interface 2 §14.1: TC changes, original Sequence and four cells stay.
        assert_eq!(preview.inserted().len(), 1);
        assert_eq!(preview.inserted()[0].source, "3,1,A,,300,copy me\n");
        assert!(preview.removed().is_empty());
        assert!(preview.moved().is_empty());
        assert_eq!(preview.impacts().before.plan.rows.len(), 10_000);
        assert_eq!(preview.impacts().after.plan.rows.len(), 10_001);
        assert_eq!(document.snapshot().document.source(), original);
        assert!(!document.snapshot().can_undo);
    });
    // Interface 2 §14.3: the supplied catalog omits lifecycle/context roles, so
    // the actual model retains each row's unknown-role reason in the impacts.
    // Interface 2 §14.5: K actual edits each reparse the whole input. Duplicating
    // a one-row TC avoids 10,000 reparses while still testing a huge real list.
    assert!(
        preview_count >= 10_000,
        "actual TC duplication preview has {preview_count} rows"
    );

    for (main_index, preview_index) in [
        (0, 0),
        (10_000, preview_count / 2),
        (20_001, preview_count - 1),
    ] {
        view.update(cx, |panel, cx| {
            panel
                .list
                .update(cx, |list, cx| list.select(main_index, cx).unwrap());
            panel
                .edit
                .list
                .update(cx, |list, cx| list.select(preview_index, cx).unwrap());
        });
        draw_settled(cx);
        view.read_with(cx, |panel, cx| {
            let main = panel.list.read(cx);
            let preview = panel.edit.list.read(cx);
            let main_frame = main.frame();
            let preview_frame = preview.frame();
            // PF-2 / T071: viewport rows plus bounded representative measures.
            assert!(
                main_frame.constructed > 0 && main_frame.constructed < 40,
                "{main_frame:?}"
            );
            assert!(main_frame.constructed <= main_frame.painted.len() + 4);
            assert!(
                main_frame
                    .painted
                    .iter()
                    .any(|(index, _)| *index == main_index)
            );
            assert!(panel.frame().rows.len() < 40);
            assert!(main.scrollbar_frame().is_some());
            assert!(
                preview_frame.constructed > 0 && preview_frame.constructed < 16,
                "{preview_frame:?}"
            );
            assert!(preview_frame.constructed <= preview_frame.painted.len() + 4);
            assert!(
                preview_frame
                    .painted
                    .iter()
                    .any(|(index, _)| *index == preview_index)
            );
            assert!(preview.scrollbar_frame().is_some());
            let frame = panel.editing_frame();
            assert!(frame.preview_rows.len() < 16);
            assert!(
                frame
                    .preview_rows
                    .iter()
                    .any(|(index, _)| *index == preview_index)
            );
        });
    }

    cx.simulate_keystrokes("escape");
    draw_settled(cx);
    view.read_with(cx, |panel, _| {
        assert!(!panel.has_draft());
        assert_eq!(panel.preview_phase(), PreviewPhase::None);
        assert!(panel.uncommitted_documents().is_empty());
    });
    document.read_with(cx, |document, _| {
        assert_eq!(document.snapshot().document.source(), original);
        assert!(!document.snapshot().can_undo);
    });
    eprintln!(
        "T112 10000-row document + TC duplication preview: {:?}",
        started.elapsed()
    );
}
