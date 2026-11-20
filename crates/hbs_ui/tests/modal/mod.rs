//! The modal: frames, focus trap and answers (S1-CG plan 1.3; package S1-G1b).
//!
//! Contract 46 skeleton: the drawing of the box is the stage stub. Package S1-G1b replaces
//! this test with the tests of its acceptance.

use crate::support::Harness;
use gpui::{TestAppContext, prelude::*};
use hbs_ui::modal::{Modal, ModalError, ModalFrame, ModalSpec};

#[gpui::test]
fn the_skeleton_draws_only_the_stage_stub(cx: &mut TestAppContext) {
    let spec = ModalSpec::new(
        "견본 확인".into(),
        "견본 질문입니다.".into(),
        None,
        vec!["확인".into(), "취소".into()],
        1,
        1,
    )
    .unwrap();
    let mut harness = Harness::new(cx, &[], move |appearance, window, cx| {
        cx.new(|cx| Modal::new(spec, appearance, window, cx))
    });
    harness.draw();
    assert_eq!(
        harness.read(|modal, _| modal.frame()),
        ModalFrame::default()
    );
    assert_eq!(ModalError::NotInThisStage.to_string(), "이 단계에 없음");
}
