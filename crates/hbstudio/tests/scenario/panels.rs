//! The panels (`hbstudio.md` 49.22, 49.26 "패널"; S2-CG plan 7.4 item 1, OD-7): `탐색` and
//! `개요` on the left in that order, `개요` over the run's analysis; no `개요` without pack
//! places.

use gpui::TestAppContext;
use hbs_shell::Region;
use hbs_view_source::OutlineState;

use super::{
    EXPLORER_PANEL, OUTLINE_PANEL, outline_frame, shell, start_scenario, write_left_panel,
};
use crate::support::{AppHarness, ScratchApp};

/// The left region's active panel as the main window's last paint shows it.
fn left_panel(h: &mut AppHarness) -> Option<String> {
    h.main_window().draw();
    let active = h.cx.read(|cx| shell(h).read(cx).frame().active_panels);
    active[Region::Left.index()]
        .as_ref()
        .map(ToString::to_string)
}

/// Catches an outline panel that is not registered, not on the left, or before the explorer
/// (the shell shows a region's first panel when the layout names none), or one made without
/// the analysis service.
#[gpui::test]
fn the_explorer_and_then_the_outline_are_on_the_left(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-scenario-panels");
    let mut h = start_scenario(cx, &scratch, None);
    assert_eq!(left_panel(&mut h).as_deref(), Some(EXPLORER_PANEL));
    // Made with the run's analysis: no document is selected yet, so `열린 문서 없음`, not
    // `쓸 수 없음(분석이 이어지지 않음)`.
    assert_eq!(outline_frame(&h).state, OutlineState::NoDocument);
    drop(h);
    scratch.finish();
}

/// Catches an outline panel registered in another region: a layout that names it on the left
/// shows it there.
#[gpui::test]
fn a_layout_that_names_the_outline_shows_it_on_the_left(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-scenario-panels-outline");
    let mut h = start_scenario(cx, &scratch, Some(OUTLINE_PANEL));
    assert_eq!(left_panel(&mut h).as_deref(), Some(OUTLINE_PANEL));
    drop(h);
    scratch.finish();
}

/// Catches an outline panel registered without the analysis (49.20 item 3): without pack
/// places there is no outline, and a layout that names it shows no such panel.
#[gpui::test]
fn without_pack_places_there_is_no_outline(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-scenario-panels-none");
    write_left_panel(&scratch, OUTLINE_PANEL);
    let mut h = AppHarness::start(cx, scratch.inputs()).unwrap();
    h.settle();
    assert!(h.read(|assembly, _| assembly.outline()).is_none());
    assert_ne!(left_panel(&mut h).as_deref(), Some(OUTLINE_PANEL));
    drop(h);
    scratch.finish();
}
