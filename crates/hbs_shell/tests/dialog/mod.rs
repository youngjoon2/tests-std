//! The registrant's dialog (contract 55, `hbs_shell.md` 55.5): the folder of package S3-GS.
//!
//! Row a0 of contract 55 wrote the surface and these tests of its stage marker: until S3-GS
//! writes the bodies, opening and closing a dialog answer `ShellError::NotInThisStage`, show no
//! overlay and change neither the shell's record, nor the layout state, nor focus
//! (`hbs_shell.md` 55.9). S3-GS rewrites this module with the cases of 55.10.

use crate::support::{ShellHarness, TestView};
use crate::tabs::open;
use gpui::TestAppContext;
use hbs_shell::{DialogId, ShellError};

fn dialog_id() -> DialogId {
    DialogId::new("run.settings").unwrap()
}

#[gpui::test]
fn opening_a_dialog_is_not_in_this_stage_and_shows_nothing(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    let before = (h.read(|shell, _| shell.state()), h.frame());
    let view = h.cx.update(|_, cx| TestView::new("실행 설정", cx));
    assert_eq!(
        h.update(|shell, window, cx| shell.open_dialog(dialog_id(), view, window, cx)),
        Err(ShellError::NotInThisStage)
    );
    h.draw();
    assert_eq!(h.read(|shell, _| shell.overlay()), None);
    assert_eq!((h.read(|shell, _| shell.state()), h.frame()), before);
    assert_eq!(h.frame().overlay, None);
    assert!(h.is_focused(&doc.focus));
}

#[gpui::test]
fn closing_a_dialog_is_not_in_this_stage_and_changes_nothing(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    let before = (h.read(|shell, _| shell.state()), h.frame());
    assert_eq!(
        h.update(|shell, window, cx| shell.close_dialog(&dialog_id(), window, cx)),
        Err(ShellError::NotInThisStage)
    );
    h.draw();
    assert_eq!(h.read(|shell, _| shell.overlay()), None);
    assert_eq!((h.read(|shell, _| shell.state()), h.frame()), before);
    assert!(h.is_focused(&doc.focus));
}
