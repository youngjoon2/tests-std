//! A registrant's question on the overlay layer (contract 48; S2-CG plan 6.3 item 7; package
//! S2-G4): the answer reported with the registrant's id, and the one-overlay rule. The cases
//! are the list of `hbs_shell.md` 48.15.
//!
//! Until package S2-G4 rewrites this module it sees the stage marker of S2-CGa row 2 (plan
//! G-1): `open_prompt` refuses with `NotInThisStage` and shows nothing.
//
// Headless GPUI fixture APIs: Apache-2.0 sources listed in ../../NOTICE.md.

use crate::support::ShellHarness;
use gpui::{SharedString, TestAppContext};
use hbs_shell::{PromptEvent, Shell, ShellError};
use hbs_ui::modal::ModalSpec;

#[gpui::test]
fn a_question_is_not_in_this_stage(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let shell = h.shell.clone();
    let events = h.record::<Shell, PromptEvent>(&shell);
    let spec = ModalSpec::new(
        "디스크의 파일이 바뀌었습니다".into(),
        "'가.hbt'이(가) 다른 프로그램에서 바뀌었습니다.".into(),
        None,
        ["다시 읽기", "덮어쓰기", "취소"]
            .map(SharedString::new_static)
            .to_vec(),
        2,
        2,
    )
    .unwrap();
    assert_eq!(
        h.update(|shell, window, cx| shell.open_prompt("disk-changed", spec, window, cx)),
        Err(ShellError::NotInThisStage)
    );
    h.draw();
    assert_eq!(h.read(|shell, _| shell.overlay()), None);
    assert_eq!(events.take(), []);
}
