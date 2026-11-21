//! Showing a registered panel (contract 55, `hbs_shell.md` 55.6): the folder of package S3-GS.
//!
//! Row a0 of contract 55 wrote the surface and this test of its stage marker: until S3-GS
//! writes the body, `activate_panel` answers `ShellError::NotInThisStage`, opens no region and
//! changes neither the shell's record, nor the layout state, nor focus, and sends no
//! `LayoutChanged` (`hbs_shell.md` 55.9). S3-GS rewrites this module with the cases of 55.10.

use crate::support::{ShellHarness, TestView};
use crate::tabs::open;
use gpui::TestAppContext;
use hbs_shell::{LayoutChanged, LayoutState, Panel, Region, ShellError};

#[gpui::test]
fn activating_a_panel_is_not_in_this_stage_and_changes_nothing(cx: &mut TestAppContext) {
    let mut saved = LayoutState::default();
    saved.regions[Region::Bottom.index()].open = false;
    let mut h = ShellHarness::new(cx, Some(saved), |registry, _| {
        for (id, title) in [("output", "출력"), ("problems", "문제")] {
            registry
                .add_panel(Panel::new(id, title, Region::Bottom, move |_, cx| {
                    TestView::new(title, cx)
                }))
                .unwrap();
        }
    });
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    let shell = h.shell.clone();
    let changes = h.record::<_, LayoutChanged>(&shell);
    let before = (h.read(|shell, _| shell.state()), h.frame());
    assert!(!before.0.regions[Region::Bottom.index()].open);
    for focus in [true, false] {
        assert_eq!(
            h.update(|shell, window, cx| shell.activate_panel("problems", focus, window, cx)),
            Err(ShellError::NotInThisStage),
            "{focus}"
        );
        h.draw();
        assert_eq!(
            (h.read(|shell, _| shell.state()), h.frame()),
            before,
            "{focus}"
        );
        assert!(h.is_focused(&doc.focus), "{focus}");
    }
    assert_eq!(changes.take(), []);
}
