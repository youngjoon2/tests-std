//! The finder overlay (contract 48; S2-CG plan 6.3 items 1 to 5; package S2-G4): items,
//! query, order and active item by the ranking rule, the empty query, more matches than
//! `FINDER_RESULTS_MAX`, a late batch above `FINDER_FOREGROUND_MAX` dropped, `pending` then
//! items, confirm and dismiss. The cases are the list of `hbs_shell.md` 48.15.
//!
//! Until package S2-G4 rewrites this module it sees the stage marker of S2-CGa row 2 (plan
//! G-1): `open_finder` and `set_finder_items` refuse with `NotInThisStage` and change nothing.
//
// Headless GPUI fixture APIs: Apache-2.0 sources listed in ../../NOTICE.md.

use crate::support::ShellHarness;
use gpui::TestAppContext;
use hbs_shell::{
    FILE_FINDER, FinderEvent, FinderId, FinderItem, FinderSpec, OneLine, Shell, ShellError,
};
use std::sync::Arc;

fn spec() -> FinderSpec {
    FinderSpec {
        id: FinderId::new(FILE_FINDER).unwrap(),
        placeholder: OneLine::new("파일 이름").unwrap(),
        empty: OneLine::new("일치하는 파일 없음").unwrap(),
        items: Arc::new([FinderItem {
            id: "tests/boot.hbt".into(),
            label: OneLine::new("boot.hbt").unwrap(),
            detail: OneLine::new("tests"),
        }]),
        pending: false,
        incomplete: None,
    }
}

#[gpui::test]
fn the_finder_is_not_in_this_stage(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let shell = h.shell.clone();
    let events = h.record::<Shell, FinderEvent>(&shell);
    assert_eq!(
        h.update(|shell, window, cx| shell.open_finder(spec(), window, cx)),
        Err(ShellError::NotInThisStage)
    );
    let id = FinderId::new(FILE_FINDER).unwrap();
    assert_eq!(
        h.update(|shell, _, cx| shell.set_finder_items(&id, spec().items, true, None, cx)),
        Err(ShellError::NotInThisStage)
    );
    h.draw();
    assert_eq!(h.read(|shell, _| shell.overlay()), None);
    assert!(h.read(|shell, _| shell.finder()).is_none());
    assert_eq!(events.take(), []);
    assert_eq!(ShellError::NotInThisStage.to_string(), "이 단계에 없음");
}
