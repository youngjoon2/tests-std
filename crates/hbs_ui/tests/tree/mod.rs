//! The tree: frames, keys and toggle requests (S1-CG plan 1.3; package S1-G1b).
//!
//! Contract 46 skeleton: one test per function that answers with the stage stub. Package
//! S1-G1b replaces them with the tests of its acceptance.

use crate::support::Harness;
use gpui::{TestAppContext, prelude::*};
use hbs_ui::{
    fixtures::rows::tree_rows_valid,
    tree::{Tree, TreeError, TreeFrame},
};

fn tree(cx: &mut TestAppContext) -> Harness<Tree> {
    Harness::new(cx, &[], |appearance, _, cx| {
        cx.new(|cx| Tree::new("폴더 없음", appearance, 1, cx))
    })
}

#[gpui::test]
fn set_rows_and_select_answer_with_the_stage_stub(cx: &mut TestAppContext) {
    let mut harness = tree(cx);
    assert_eq!(
        harness.update(|tree, _, cx| tree.set_rows(tree_rows_valid(), cx)),
        Err(TreeError::NotInThisStage)
    );
    assert_eq!(
        harness.update(|tree, _, cx| tree.select("bench", cx)),
        Err(TreeError::NotInThisStage)
    );
    assert_eq!(TreeError::NotInThisStage.to_string(), "이 단계에 없음");
    assert_eq!(harness.read(|tree, _| tree.selected()), None);
}

#[gpui::test]
fn the_skeleton_draws_only_the_stage_stub(cx: &mut TestAppContext) {
    let mut harness = tree(cx);
    harness.draw();
    assert_eq!(harness.read(|tree, _| tree.frame()), TreeFrame::default());
}
