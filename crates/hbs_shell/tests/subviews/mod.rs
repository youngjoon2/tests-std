//! The subviews of a document tab (contract 55, `hbs_shell.md` 55.4): the folder of package
//! S3-GS.
//!
//! Row a0 of contract 55 wrote the surface and these tests of its stage marker: until S3-GS
//! writes the bodies, opening a tab with subviews and choosing a subview answer
//! `TabError::NotInThisStage` and change neither the shell's record, nor the layout state, nor
//! focus, and send no event (`hbs_shell.md` 55.9). S3-GS rewrites this module with the cases of
//! 55.10.

use crate::support::{ShellHarness, TestView};
use crate::tabs::{open, tab_id};
use gpui::TestAppContext;
use hbs_shell::{DocumentTab, OneLine, Subview, SubviewId, TabError, TabEvent};

fn subview_id(text: &'static str) -> SubviewId {
    SubviewId::new(text).unwrap()
}

/// A tab of three subviews, built the way a registrant builds the tab of a test.
fn three_subviews(h: &mut ShellHarness, id: &str) -> DocumentTab {
    let id = tab_id(id);
    h.cx.update(|_, cx| {
        let [source, steps, diagram] = [
            ("source", "원문"),
            ("steps", "단계"),
            ("diagram", "다이어그램"),
        ]
        .map(|(subview, label)| {
            Subview::new(
                subview_id(subview),
                OneLine::new(label).unwrap(),
                TestView::new(label, cx),
                cx,
            )
        });
        DocumentTab::with_subviews(id, "시험.hbt", source, [steps, diagram])
    })
}

#[gpui::test]
fn opening_a_tab_with_subviews_is_not_in_this_stage_and_changes_nothing(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let doc = open(&mut h, "doc-1", "설정.toml", false);
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    let before = (h.read(|shell, _| (shell.state(), shell.tabs())), h.frame());
    let tab = three_subviews(&mut h, "doc-2");
    assert_eq!(
        h.update(|shell, window, cx| shell.open_tab(tab, window, cx)),
        Err(TabError::NotInThisStage)
    );
    h.draw();
    assert_eq!(
        (h.read(|shell, _| (shell.state(), shell.tabs())), h.frame()),
        before
    );
    assert_eq!(h.read(|shell, _| shell.subview(&tab_id("doc-2"))), None);
    assert!(h.is_focused(&doc.focus));
    assert_eq!(events.take(), []);
}

#[gpui::test]
fn choosing_a_subview_is_not_in_this_stage_and_changes_nothing(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    let before = (h.read(|shell, _| shell.state()), h.frame());
    assert_eq!(
        h.update(|shell, window, cx| shell.set_subview(&doc.id, &subview_id("steps"), window, cx)),
        Err(TabError::NotInThisStage)
    );
    h.draw();
    assert_eq!((h.read(|shell, _| shell.state()), h.frame()), before);
    assert!(h.is_focused(&doc.focus));
    assert_eq!(events.take(), []);
}
