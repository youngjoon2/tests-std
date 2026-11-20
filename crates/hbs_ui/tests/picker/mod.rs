//! The picker: frames, keys, composition, the matcher tables (S1-CG plan 1.3; package S1-G1b).
//!
//! Contract 46 skeleton: one test per function that answers with the stage stub. Package
//! S1-G1b replaces them with the tests of its acceptance.

use crate::support::Harness;
use gpui::{TestAppContext, prelude::*};
use hbs_ui::picker::{Picker, PickerContent, PickerError, PickerItem};

#[gpui::test]
fn set_items_answers_with_the_stage_stub_and_changes_nothing(cx: &mut TestAppContext) {
    let mut harness = Harness::new(cx, &[], |appearance, window, cx| {
        cx.new(|cx| {
            Picker::new(
                appearance,
                "견본 명령 찾기",
                "일치하는 견본 없음",
                1,
                window,
                cx,
            )
        })
    });
    let answer =
        harness.update(|picker, _, cx| picker.set_items("", vec![PickerItem::new("a", "가")], cx));
    assert_eq!(answer, Err(PickerError::NotInThisStage));
    assert_eq!(PickerError::NotInThisStage.to_string(), "이 단계에 없음");
    harness.read(|picker, _| {
        assert_eq!(picker.active_index(), None);
        assert_eq!(picker.frame().content, PickerContent::Searching);
    });
}

#[gpui::test]
fn the_skeleton_draws_only_the_stage_stub(cx: &mut TestAppContext) {
    let mut harness = Harness::new(cx, &[], |appearance, window, cx| {
        cx.new(|cx| {
            Picker::new(
                appearance,
                "견본 명령 찾기",
                "일치하는 견본 없음",
                1,
                window,
                cx,
            )
        })
    });
    harness.draw();
    let frame = harness.read(|picker, _| picker.frame());
    assert_eq!((frame.constructed, frame.rows.len()), (0, 0));
    assert_eq!((frame.bounds, frame.viewport), (None, None));
}
