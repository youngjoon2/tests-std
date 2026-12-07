//! FR-UXA-15 (judgment 96 D-15): a refused layout is announced, and the registered panels of
//! the center (welcome, pack manager) stay usable for the run.

use gpui::TestAppContext;
use hbs_view_welcome::WelcomeAction;

use crate::lang::painted;
use crate::start::{launch, shell};
use crate::support::ScratchApp;

/// Catches a center that shows only the restore message while no document tab is active. With
/// a UI state whose layout the shell refuses (a left region below its minimum), the center
/// paints the message and, below it, the welcome panel with its three actions. Before FX-UI1 the
/// message took the panel's place for the whole run.
#[gpui::test]
fn a_refused_layout_keeps_the_welcome_panel_usable(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1-refused-layout");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut layout = hbs_shell::LayoutState::default();
    layout.regions[hbs_shell::Region::Left.index()].preferred =
        hbs_shell::PreferredSize::WidthRem(1.);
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
    let message =
        h.cx.read(|cx| {
            shell(&h)
                .read(cx)
                .restore_message(hbs_ui::UiLanguage::Korean)
        })
        .expect("a refused layout");
    let mut main = h.main_window();
    main.draw();
    assert!(painted(&mut main, &message), "{message}");
    for action in WelcomeAction::ALL {
        let label = action.label(hbs_ui::UiLanguage::Korean);
        assert!(painted(&mut main, label), "{label}");
    }
    drop(main);
    drop(h);
    scratch.finish();
}
