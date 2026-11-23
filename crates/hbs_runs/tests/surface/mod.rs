use gpui::{AppContext, TestAppContext};
use hbs_runs::{HistoryState, Runs};
use std::sync::Arc;

#[gpui::test]
fn unopened_history_and_absent_requests_are_distinct_from_an_empty_read(cx: &mut TestAppContext) {
    let runs = cx.new(Runs::new);
    let first = cx.update(|cx| runs.read(cx).snapshot());
    let second = cx.update(|cx| runs.read(cx).snapshot());
    assert!(Arc::ptr_eq(&first, &second));
    assert!(matches!(first.history, HistoryState::NotRead));
    assert!(first.current.is_none() && first.last.is_none());
}
