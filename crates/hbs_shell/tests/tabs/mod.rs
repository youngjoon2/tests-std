//! Document tabs: open, activate, titles and dirty marks, closing with the unsaved-changes confirmation, the tab keys, focus, and the layout state (S1-CG plan 1.3; package S1-G2).
//!
//! Contract 46 skeleton: one test per function that answers with the stage stub. Package
//! S1-G2 replaces them with the tests of its acceptance.

use crate::support::{ShellHarness, TestView};
use gpui::{SharedString, TestAppContext};
use hbs_shell::{DocumentTab, Panel, Region, TabError, TabEvent, TabId};

fn tab_id(text: &'static str) -> TabId {
    TabId::new(text).unwrap()
}

/// A shell with one registered center panel.
fn shell(cx: &mut TestAppContext) -> ShellHarness {
    ShellHarness::new(cx, None, |registry, _| {
        registry
            .add_panel(Panel::new("primary", "기본", Region::Center, |_, cx| {
                TestView::new("기본", cx)
            }))
            .unwrap();
    })
}

/// Nothing was opened or activated, the center still shows the registered panel, and no
/// tab event went out.
fn assert_unchanged(h: &mut ShellHarness, events: Vec<TabEvent>) {
    h.draw();
    assert!(events.is_empty(), "{events:?}");
    h.read(|shell, _| {
        assert!(shell.tabs().is_empty());
        assert_eq!(shell.active_tab(), None);
        assert_eq!(shell.overlay(), None);
        assert!(shell.confirmation().is_none());
    });
    assert_eq!(
        h.frame().active_panels[Region::Center.index()].as_deref(),
        Some("primary")
    );
}

#[gpui::test]
fn open_tab_answers_with_the_stage_stub_and_opens_nothing(cx: &mut TestAppContext) {
    let mut h = shell(cx);
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    let view = h.cx.update(|_, cx| TestView::new("문서", cx));
    let tab = h
        .cx
        .update(|_, cx| DocumentTab::new(tab_id("doc-1"), "벤치 시험 1.hbt", view, cx).dirty(true));
    assert_eq!(
        h.update(|shell, window, cx| shell.open_tab(tab, window, cx)),
        Err(TabError::NotInThisStage)
    );
    assert_eq!(TabError::NotInThisStage.to_string(), "이 단계에 없음");
    assert_unchanged(&mut h, events.take());
}

#[gpui::test]
fn activate_tab_answers_with_the_stage_stub(cx: &mut TestAppContext) {
    let mut h = shell(cx);
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    assert_eq!(
        h.update(|shell, window, cx| shell.activate_tab(&tab_id("doc-1"), window, cx)),
        Err(TabError::NotInThisStage)
    );
    assert_unchanged(&mut h, events.take());
}

#[gpui::test]
fn set_tab_title_answers_with_the_stage_stub(cx: &mut TestAppContext) {
    let mut h = shell(cx);
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    assert_eq!(
        h.update(|shell, _, cx| {
            shell.set_tab_title(
                &tab_id("doc-1"),
                SharedString::from("새 제목.hbt"),
                Some("견본 폴더 / 새 제목.hbt".into()),
                cx,
            )
        }),
        Err(TabError::NotInThisStage)
    );
    assert_unchanged(&mut h, events.take());
}

#[gpui::test]
fn set_tab_dirty_answers_with_the_stage_stub(cx: &mut TestAppContext) {
    let mut h = shell(cx);
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    assert_eq!(
        h.update(|shell, _, cx| shell.set_tab_dirty(&tab_id("doc-1"), true, cx)),
        Err(TabError::NotInThisStage)
    );
    assert_unchanged(&mut h, events.take());
}

#[gpui::test]
fn request_close_tab_answers_with_the_stage_stub(cx: &mut TestAppContext) {
    let mut h = shell(cx);
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    assert_eq!(
        h.update(|shell, window, cx| shell.request_close_tab(&tab_id("doc-1"), window, cx)),
        Err(TabError::NotInThisStage)
    );
    assert_unchanged(&mut h, events.take());
}

#[gpui::test]
fn discard_tab_answers_with_the_stage_stub(cx: &mut TestAppContext) {
    let mut h = shell(cx);
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    assert_eq!(
        h.update(|shell, window, cx| shell.discard_tab(&tab_id("doc-1"), window, cx)),
        Err(TabError::NotInThisStage)
    );
    assert_unchanged(&mut h, events.take());
}
