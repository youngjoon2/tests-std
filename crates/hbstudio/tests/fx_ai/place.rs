//! The right dock alternates between Command and Conversation. The review remains a
//! central tab. Restore the auxiliary conversation placement written by earlier builds.

use gpui::TestAppContext;
use hbs_shell::Region;

use super::{CONVERSATION, REVIEW};
use crate::start::shell;
use crate::support::{AppHarness, ScratchApp};

/// The assembly with the engine installed, so that every panel of stage 3 and later (the command
/// panel among them) is registered.
fn launch(cx: &TestAppContext, scratch: &ScratchApp) -> AppHarness {
    let inputs = crate::support::engine::install(scratch);
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    h
}

/// Makes `id` the active panel of its region and answers, after a draw, the region it is shown
/// in and the panel the right region shows.
fn show(h: &mut AppHarness, id: &str) -> (Option<Region>, Option<String>) {
    let shell = shell(h);
    let mut main = h.main_window();
    main.update(|w, cx| shell.update(cx, |s, cx| s.activate_panel(id, false, w, cx)))
        .unwrap();
    main.draw();
    let frame = h.cx.read(|cx| shell.read(cx).frame());
    let region = Region::ALL.into_iter().find(|r| {
        frame.active_panels[r.index()].as_deref() == Some(id) && frame.regions[r.index()].is_some()
    });
    (
        region,
        frame.active_panels[Region::Right.index()]
            .as_ref()
            .map(|p| p.to_string()),
    )
}

/// A fresh layout switches its right dock to conversation without hiding the center review.
#[gpui::test]
fn the_right_dock_switches_to_conversation_beside_the_center_review(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ai-place-first");
    let mut h = launch(cx, &scratch);
    assert_eq!(
        show(&mut h, hbstudio::PANEL_COMMAND),
        (Some(Region::Right), Some(hbstudio::PANEL_COMMAND.into()))
    );
    for (id, region) in [(CONVERSATION, Region::Right), (REVIEW, Region::Center)] {
        assert_eq!(
            show(&mut h, id),
            (Some(region), Some(CONVERSATION.into())),
            "{id}"
        );
    }
    drop(h);
    scratch.finish();
}

/// Restore a saved conversation in the auxiliary dock beside the right command panel.
#[gpui::test]
fn a_layout_saved_with_the_conversation_in_the_auxiliary_dock_opens_it_there(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("fx-ai-place-saved");
    let mut layout = hbs_shell::LayoutState::default();
    layout.regions[Region::Auxiliary.index()].active_panel = Some(CONVERSATION.into());
    let state = hbs_workspace::UiState {
        conversation_choices: Default::default(),
        layout: Some(hbs_shell::layout_to_text(&layout)),
        layout_rejected: None,
        recent_folders: Vec::new(),
        session: None,
        expansions: Vec::new(),
        columns: Default::default(),
        breakpoints: Vec::new(),
    };
    scratch.write(
        &scratch.ui_state_file(),
        hbs_workspace::ui_state_to_text(&state).unwrap().as_bytes(),
    );
    let mut h = launch(cx, &scratch);
    let first = h.cx.read(|cx| shell(&h).read(cx).frame());
    assert_eq!(
        first.active_panels[Region::Auxiliary.index()].as_deref(),
        Some(CONVERSATION)
    );
    // The review is a tab of the center (FX-UI3), so the two are seen together.
    assert_eq!(
        show(&mut h, REVIEW),
        (Some(Region::Center), Some(hbstudio::PANEL_COMMAND.into()))
    );
    assert_eq!(
        show(&mut h, CONVERSATION),
        (
            Some(Region::Auxiliary),
            Some(hbstudio::PANEL_COMMAND.into())
        )
    );
    assert_eq!(
        show(&mut h, hbstudio::PANEL_COMMAND),
        (Some(Region::Right), Some(hbstudio::PANEL_COMMAND.into()))
    );
    drop(h);
    scratch.finish();
}
