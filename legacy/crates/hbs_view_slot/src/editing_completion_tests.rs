//! Receipt completion must not erase required preview or discarded-input notices.
use super::*;
use crate::panel::editing::{EditIntent, PreviewPhase};

fn settle_completion(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn preview_description(view: &Entity<SlotPanel>, value: &str, cx: &mut VisualTestContext) {
    view.update_in(cx, |panel, window, cx| {
        panel
            .list
            .update(cx, |list, cx| list.select(2, cx).unwrap());
        panel.edit_selected(EditIntent::Description, window, cx);
        assert!(panel.has_draft());
        panel.edit.value.update(cx, |input, cx| {
            input.set_value(value, window, cx).unwrap();
        });
        panel.confirm_edit(window, cx);
    });
    settle_completion(cx);
    assert_eq!(
        view.read_with(cx, |panel, _| panel.preview_phase()),
        PreviewPhase::Ready
    );
}

#[gpui::test]
fn undo_receipt_preserves_stale_preview_explanation(cx: &mut TestAppContext) {
    let original = format!("{HEADER}1,1,A,,300,base\n");
    let tree = Tree::new(&original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    preview_description(&view, "first applied edit", cx);
    view.update_in(cx, |panel, window, cx| panel.apply_preview(window, cx));
    settle_completion(cx);
    assert_eq!(
        view.read_with(cx, |panel, _| panel.preview_phase()),
        PreviewPhase::Applied
    );
    assert!(document.read_with(cx, |document, _| document.snapshot().can_undo));

    preview_description(&view, "second unsubmitted preview", cx);
    // T105 decisions 7–8: Undo changes the input stamp, so the retained preview
    // must continue explaining its staleness even after Undo's receipt arrives.
    cx.simulate_keystrokes("ctrl-z");
    settle_completion(cx);
    assert_eq!(
        document.read_with(cx, |document, _| document
            .snapshot()
            .document
            .source()
            .to_owned()),
        original,
    );
    view.read_with(cx, |panel, cx| {
        assert_eq!(panel.preview_phase(), PreviewPhase::Stale);
        assert!(!panel.can_apply(cx));
        assert_eq!(panel.uncommitted_documents(), vec![document.clone()]);
        let frame = panel.editing_frame();
        assert!(!frame.can_apply);
        assert!(frame.status.unwrap().contains("다시 계산해야 함"));
        assert!(!frame.preview_rows.is_empty());
    });
}

#[gpui::test]
fn apply_receipt_preserves_notice_for_a_new_draft_discarded_by_its_publication(
    cx: &mut TestAppContext,
) {
    let original = format!("{HEADER}1,1,A,,300,base\n");
    let tree = Tree::new(&original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    preview_description(&view, "accepted preview", cx);
    view.update_in(cx, |panel, window, cx| {
        panel.apply_preview(window, cx);
        // Interface 2 §14.4: submitting has not yet published changed bytes.
        assert_eq!(panel.preview_phase(), PreviewPhase::Submitted);
        assert_eq!(document.read(cx).snapshot().document.source(), original);
        panel.edit_selected(EditIntent::Description, window, cx);
        assert!(panel.has_draft());
        panel.edit.value.update(cx, |input, cx| {
            input
                .set_value("new unconfirmed input", window, cx)
                .unwrap();
        });
        assert_eq!(panel.uncommitted_documents(), vec![document.clone()]);
    });
    // T105 decision 2: the first operation's publication invalidates this newer
    // draft. The later receipt must keep the explicit discarded-input notice.
    settle_completion(cx);
    assert_eq!(
        document.read_with(cx, |document, _| document
            .snapshot()
            .document
            .source()
            .to_owned()),
        format!("{HEADER}1,1,A,,300,accepted preview\n"),
    );
    view.read_with(cx, |panel, _| {
        assert!(!panel.has_draft());
        assert_eq!(panel.preview_phase(), PreviewPhase::Applied);
        assert!(panel.uncommitted_documents().is_empty());
        let status = panel.editing_frame().status.unwrap();
        assert!(status.contains("확정 전 입력을 버렸습니다"));
        assert!(status.contains("문서에 반영됨"));
    });
}
