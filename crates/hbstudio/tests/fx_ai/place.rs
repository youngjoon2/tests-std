//! FR-UXB-24 (design 16 6.2 "자리는 보조 영역이다", UC-6.1, `ux.md` 1): the conversation is a
//! panel of the auxiliary region and the command panel keeps the right region; a layout an
//! earlier build saved with the conversation on the right opens it there (judgment 96 wave 3,
//! decision 1: no hidden move). The review was a panel of the auxiliary region too, until
//! FX-UI3 made it a tab of the center (FR judgment 96 on the FX-AI request 1;
//! `fx_ui3::review`).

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

/// Catches the conversation or the review registered in the right region again (then the
/// command panel is hidden while one of them is shown), and either of them not drawn. Since
/// FX-UI3 the review is a tab of the center.
#[gpui::test]
fn the_conversation_and_the_review_open_in_the_auxiliary_region_beside_the_command_panel(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("fx-ai-place-first");
    let mut h = launch(cx, &scratch);
    assert_eq!(
        show(&mut h, hbstudio::PANEL_COMMAND),
        (Some(Region::Right), Some(hbstudio::PANEL_COMMAND.into()))
    );
    for (id, region) in [(CONVERSATION, Region::Auxiliary), (REVIEW, Region::Center)] {
        assert_eq!(
            show(&mut h, id),
            (Some(region), Some(hbstudio::PANEL_COMMAND.into())),
            "{id}"
        );
    }
    drop(h);
    scratch.finish();
}

/// Catches a saved layout whose right region shows the conversation opened with the
/// conversation moved to the auxiliary region (a hidden move) or with an empty right region.
#[gpui::test]
fn a_layout_saved_with_the_conversation_on_the_right_opens_it_there(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ai-place-saved");
    let mut layout = hbs_shell::LayoutState::default();
    layout.regions[Region::Right.index()].active_panel = Some(CONVERSATION.into());
    let state = hbs_workspace::UiState {
        conversation_choices: Default::default(),
        layout: Some(hbs_shell::layout_to_text(&layout)),
        layout_rejected: None,
        recent_folders: Vec::new(),
        session: None,
    };
    scratch.write(
        &scratch.ui_state_file(),
        hbs_workspace::ui_state_to_text(&state).unwrap().as_bytes(),
    );
    let mut h = launch(cx, &scratch);
    let first = h.cx.read(|cx| shell(&h).read(cx).frame());
    assert_eq!(
        first.active_panels[Region::Right.index()].as_deref(),
        Some(CONVERSATION)
    );
    // The review is a tab of the center (FX-UI3), so the two are seen together.
    assert_eq!(
        show(&mut h, REVIEW),
        (Some(Region::Center), Some(CONVERSATION.into()))
    );
    assert_eq!(
        show(&mut h, CONVERSATION),
        (Some(Region::Right), Some(CONVERSATION.into()))
    );
    assert_eq!(
        show(&mut h, hbstudio::PANEL_COMMAND),
        (Some(Region::Right), Some(hbstudio::PANEL_COMMAND.into()))
    );
    drop(h);
    scratch.finish();
}
