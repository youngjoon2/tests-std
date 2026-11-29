//! Package FU-GB: the assembly binds its review and test-format commands to the shell's keys
//! (`hbs_shell::Command::bound_to`), so the shell holds neither id. The test-format key is
//! pressed by `test_formats`, and both keys are shown in the palette by `fx_ui1b::chrome`.

use gpui::TestAppContext;
use hbs_shell::Region;

use crate::fx_ai::REVIEW;
use crate::start::shell;
use crate::support::{AppHarness, ScratchApp};

/// The center's active panel after a draw, when the center is drawn.
fn center(h: &mut AppHarness) -> Option<String> {
    let shell = shell(h);
    h.main_window().draw();
    let frame = h.cx.read(|cx| shell.read(cx).frame());
    let index = Region::Center.index();
    frame.regions[index]
        .and(frame.active_panels[index].as_deref())
        .map(str::to_owned)
}

/// `ctrl-shift-r` shows the review in the center, as `검토: 변경 열기` does. Catches the review's
/// command not bound to the shell's key: the shell runs no command by the review's id, so the
/// key would do nothing.
#[gpui::test]
fn the_review_key_runs_the_assemblys_review_command(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fu-gb-review-key");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = AppHarness::start(cx, scratch.inputs()).unwrap();
    h.settle();
    let before = center(&mut h);
    assert_ne!(before.as_deref(), Some(REVIEW), "{before:?}");
    crate::scenario::press(&mut h, "ctrl-shift-r");
    h.settle();
    assert_eq!(center(&mut h).as_deref(), Some(REVIEW));
    drop(h);
    scratch.finish();
}
