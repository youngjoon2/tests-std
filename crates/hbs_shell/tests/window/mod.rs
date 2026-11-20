//! Closing the window (contract 48; S2-CG plan 6.3 item 6; package S2-G4): each answer of
//! the confirmation, `모두 저장` confirmed only after `report_saved` for every tab, a failed
//! save or an edit that cancels, a tab that becomes clean without a report, and a second
//! close request after a cancelled one. The cases are the list of `hbs_shell.md` 48.15.
//!
//! Until package S2-G4 rewrites this module it sees the stage marker of S2-CGa row 2 (plan
//! G-1): `request_close_window` refuses with `NotInThisStage`, asks nothing and reports
//! nothing.
//
// Headless GPUI fixture APIs: Apache-2.0 sources listed in ../../NOTICE.md.

use crate::support::ShellHarness;
use crate::tabs::open;
use gpui::TestAppContext;
use hbs_shell::{Shell, ShellError, TabEvent, WindowEvent};

#[gpui::test]
fn closing_the_window_is_not_in_this_stage(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    open(&mut h, "doc-a", "가.hbt", true);
    let shell = h.shell.clone();
    let windows = h.record::<Shell, WindowEvent>(&shell);
    let tabs = h.record::<Shell, TabEvent>(&shell);
    assert_eq!(
        h.update(|shell, window, cx| shell.request_close_window(window, cx)),
        Err(ShellError::NotInThisStage)
    );
    h.draw();
    assert_eq!(h.read(|shell, _| shell.overlay()), None);
    assert_eq!(windows.take(), []);
    assert_eq!(tabs.take(), []);
}
