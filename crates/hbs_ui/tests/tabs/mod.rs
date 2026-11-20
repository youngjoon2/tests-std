//! The widened tab strip: dirty and close marks, causes of a selection, paging marks (S1-CG plan 1.3; package S1-G1b).
//!
//! Contract 46 skeleton: one test per function that answers with the stage stub. Package
//! S1-G1b replaces it with the tests of its acceptance.

use crate::support::Harness;
use gpui::{TestAppContext, prelude::*};
use hbs_ui::{
    fixtures::rows::tab_items,
    tabs::{TabBar, TabItem, TabItemError},
};

#[gpui::test]
fn set_items_answers_with_the_stage_stub_and_changes_nothing(cx: &mut TestAppContext) {
    let mut harness = Harness::new(cx, &[], |appearance, _, cx| {
        cx.new(|cx| TabBar::new(vec!["첫 탭".into(), "둘째 탭".into()], appearance, 1, cx))
    });
    assert_eq!(
        harness.update(|bar, window, cx| bar.set_items(tab_items(), window, cx)),
        Err(TabItemError::NotInThisStage)
    );
    assert_eq!(TabItemError::NotInThisStage.to_string(), "이 단계에 없음");
    assert_eq!(
        harness.read(|bar, _| bar.items().to_vec()),
        [TabItem::new("첫 탭"), TabItem::new("둘째 탭")]
    );
}
