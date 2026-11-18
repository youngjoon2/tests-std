//! A real one-cell preview in a large document exercises both virtual lists.
//! Input and drawing below use only GPUI's test platform (T105 criterion 17).
use super::*;
use crate::panel::editing::{EditIntent, PreviewPhase};
use hbs_project::slots::SlotPreviewStatus;
use std::time::Instant;

fn draw_settled(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

#[gpui::test]
fn ten_thousand_rows_and_real_preview_stay_virtualized_with_an_open_input(cx: &mut TestAppContext) {
    let started = Instant::now();
    let mut original = HEADER.to_owned();
    for index in 1..=10_000 {
        original.push_str(&format!("1,{index},A,,300,original\n"));
    }
    let tree = Tree::new(&original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    // T077 projection contract: one TC, 10,000 slot heads, 10,000 data rows.
    assert_eq!(
        view.read_with(cx, |panel, cx| panel.list.read(cx).count()),
        20_001
    );
    cx.simulate_keystrokes("home down down ctrl-f2");
    draw_settled(cx);
    view.update_in(cx, |panel, window, cx| {
        assert!(panel.has_draft());
        panel.edit.value.update(cx, |input, cx| {
            input.set_value("preview change", window, cx).unwrap();
        });
    });
    cx.simulate_keystrokes("enter");
    draw_settled(cx);
    let preview_count = view.read_with(cx, |panel, cx| {
        assert_eq!(panel.preview_phase(), PreviewPhase::Ready);
        assert!(panel.can_apply(cx));
        panel.edit.list.read(cx).count()
    });
    document.read_with(cx, |document, _| {
        let SlotPreviewStatus::Ready(preview) = &document.slot_preview().unwrap().status else {
            panic!("one-cell model preview must be ready");
        };
        assert_eq!(preview.cells().len(), 1);
        assert_eq!(preview.cells()[0].column, Column::Description);
        assert_eq!(
            preview.cells()[0].after_value.as_deref(),
            Ok("preview change")
        );
        assert_eq!(document.snapshot().document.source(), original);
    });
    // Interface 2 §14.3: the fake catalog provides no resource/context roles.
    // The model preserves each row's unknown-role reason, including for a single
    // edited cell. This yields a genuinely large preview without K=10,000 edits
    // and their K full reparses (interface 2 §14.5).
    assert!(
        preview_count >= 10_000,
        "actual model preview has {preview_count} rows"
    );

    cx.simulate_keystrokes("ctrl-f2");
    draw_settled(cx);
    view.update_in(cx, |panel, window, cx| {
        assert!(panel.has_draft());
        panel.edit.value.update(cx, |input, cx| {
            input
                .set_value("second unconfirmed input", window, cx)
                .unwrap();
        });
        // T105 decision 2: trying to open another field keeps the sole draft.
        panel.edit_selected(EditIntent::Secondary, window, cx);
        assert_eq!(
            panel.edit.value.read(cx).value(),
            "second unconfirmed input"
        );
        assert_eq!(panel.uncommitted_documents(), vec![document.clone()]);
        assert!(!panel.can_apply(cx));
    });
    draw_settled(cx);

    for (main_index, preview_index) in [
        (2, 0),
        (10_000, preview_count / 2),
        (20_000, preview_count - 1),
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
            // PF-2/T071: only the viewport plus representative measurements are
            // constructed, irrespective of either list's ten-thousand-row count.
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
            assert!(frame.input.is_some());
            assert!(frame.preview_rows.len() < 16);
            assert!(
                frame
                    .preview_rows
                    .iter()
                    .any(|(index, _)| *index == preview_index)
            );
            assert_eq!(
                panel.edit.value.read(cx).value(),
                "second unconfirmed input"
            );
        });
        cx.update(|window, cx| {
            assert!(
                view.read(cx)
                    .edit
                    .value
                    .read(cx)
                    .focus_handle(cx)
                    .is_focused(window)
            );
        });
    }
    // A focused input cancels the draft and preview in one explicit key, and
    // focus returns to the existing list handle rather than an invisible editor.
    cx.simulate_keystrokes("escape");
    draw_settled(cx);
    view.read_with(cx, |panel, _| {
        assert!(!panel.has_draft());
        assert_eq!(panel.preview_phase(), PreviewPhase::None);
        assert!(panel.uncommitted_documents().is_empty());
    });
    cx.update(|window, cx| {
        assert!(
            view.read(cx)
                .list
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        );
    });
    assert_eq!(
        document.read_with(cx, |document, _| document
            .snapshot()
            .document
            .source()
            .to_owned()),
        original
    );
    eprintln!(
        "T105 10000-row draft + real single-cell preview: {:?}",
        started.elapsed()
    );
}
