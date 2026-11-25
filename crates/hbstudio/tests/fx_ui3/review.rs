//! FX-UI3 (FR judgment 96 on the FX-AI request 1): the change review opens as a tab of the
//! center (as Zed shows an agent's changes in the editor area), the conversation stays in the
//! auxiliary region, so the two are seen together on a first start. The former places of the
//! FX-AI rule stay: a layout an earlier build saved with the review in the right region or the
//! auxiliary region opens it there.

use gpui::TestAppContext;
use hbs_shell::Region;

use crate::fx_ai::{CONVERSATION, REVIEW};
use crate::scenario::run_title;
use crate::start::shell;
use crate::support::{AppHarness, ScratchApp};

/// The assembly with the engine installed (every panel of stage 3 and later registered), in
/// Korean, from the layout `saved` when one is given.
fn launch(
    cx: &TestAppContext,
    scratch: &ScratchApp,
    saved: Option<hbs_shell::LayoutState>,
) -> AppHarness {
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    if let Some(layout) = saved {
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
    }
    let inputs = crate::support::engine::install(scratch);
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    h
}

/// The panel each region shows after a draw: its active panel when the region is drawn.
fn shown(h: &mut AppHarness) -> [Option<String>; 5] {
    let shell = shell(h);
    h.main_window().draw();
    let frame = h.cx.read(|cx| shell.read(cx).frame());
    Region::ALL.map(|region| {
        frame.regions[region.index()]
            .is_some()
            .then(|| {
                frame.active_panels[region.index()]
                    .as_deref()
                    .map(str::to_owned)
            })
            .flatten()
    })
}

/// Acceptance 3: on a first start, `대화: 열기` and then `검토: 변경 열기` leave the conversation
/// shown in the auxiliary region and the review shown in the center, both drawn at once. Catches
/// the review in the auxiliary region again (FX-AI's place: it took the conversation's place, so
/// the two were never seen together) and a review that hides the conversation.
#[gpui::test]
fn the_conversation_and_the_review_are_seen_together_on_a_first_start(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui3-review-first");
    let mut h = launch(cx, &scratch, None);
    run_title(&mut h, "대화: 열기");
    h.settle();
    run_title(&mut h, "검토: 변경 열기");
    h.settle();
    let regions = shown(&mut h);
    assert_eq!(
        regions[Region::Center.index()].as_deref(),
        Some(REVIEW),
        "{regions:?}"
    );
    assert_eq!(
        regions[Region::Auxiliary.index()].as_deref(),
        Some(CONVERSATION),
        "{regions:?}"
    );
    // The command panel keeps the right region beside them.
    assert_eq!(
        regions[Region::Right.index()].as_deref(),
        Some(hbstudio::PANEL_COMMAND),
        "{regions:?}"
    );
    drop(h);
    scratch.finish();
}

/// The FX-AI rule of former places stays: a layout saved by the build that had the review in the
/// auxiliary region, or by the one before that had it in the right region, opens it there; the
/// conversation then stays where its own rule puts it. Catches either former place dropped (the
/// review moved to the center without a word, judgment 96 wave 3: no hidden move).
#[gpui::test]
fn a_layout_saved_with_the_review_in_a_former_place_opens_it_there(cx: &mut TestAppContext) {
    for (region, name) in [
        (Region::Auxiliary, "fx-ui3-review-saved-aux"),
        (Region::Right, "fx-ui3-review-saved-right"),
    ] {
        let scratch = ScratchApp::new(name);
        let mut layout = hbs_shell::LayoutState::default();
        layout.regions[region.index()].active_panel = Some(REVIEW.into());
        let mut h = launch(cx, &scratch, Some(layout));
        let shell = shell(&h);
        let mut main = h.main_window();
        main.update(|w, cx| shell.update(cx, |s, cx| s.activate_panel(REVIEW, false, w, cx)))
            .unwrap();
        drop(main);
        let regions = shown(&mut h);
        assert_eq!(
            regions[region.index()].as_deref(),
            Some(REVIEW),
            "{region:?}: {regions:?}"
        );
        assert_ne!(
            regions[Region::Center.index()].as_deref(),
            Some(REVIEW),
            "{region:?}: {regions:?}"
        );
        drop(h);
        scratch.finish();
    }
}
