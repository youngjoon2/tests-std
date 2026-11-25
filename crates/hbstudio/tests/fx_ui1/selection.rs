//! The shared selection (`hbs_workspace::Navigator`): the visible document is the one it names
//! (FR-UXA-4), and the steps view keeps its line across an edit (FR-UXA-5, judgment 96 D-13).

use gpui::TestAppContext;
use hbs_view_steps::MoveDirection;
use hbs_workspace::{DocumentId, NavTarget};

use crate::scenario::{
    OUTLINE_PANEL, line_id, open, outline_frame, run_title, start_scenario, text,
};
use crate::support::{AppHarness, ScratchApp};

fn selected(h: &AppHarness) -> Option<DocumentId> {
    h.read(|a, cx| a.models().navigator().read(cx).selection())
        .map(|selection| selection.document)
}

fn command_document(h: &AppHarness) -> Option<DocumentId> {
    h.read(|a, cx| {
        let frame = a.command_view().unwrap().read(cx).frame(cx);
        match frame.target {
            hbs_view_command::CommandTarget::Pending { document, .. }
            | hbs_view_command::CommandTarget::Command { document, .. } => Some(document),
            hbs_view_command::CommandTarget::NotACommand => frame.key.map(|key| key.document),
            hbs_view_command::CommandTarget::NoSelection => None,
        }
    })
}

/// FR-UXA-4: catches panels that follow a document not on screen. A document opened at its
/// start, and each document a tab key brings back, is the shared selection's: the outline and
/// the command panel show it. Before FX-UI1 the first open left the outline on `열린 문서 없음`
/// and Ctrl+PageUp left both panels on the other document.
#[gpui::test]
fn the_visible_document_is_the_one_the_panels_follow(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1-visible-document");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, Some(OUTLINE_PANEL));
    let boot = open(&mut h, &scratch, "tests/boot.hbt", NavTarget::Start);
    assert_eq!(selected(&h), Some(boot));
    assert_eq!(outline_frame(&h).document, Some(boot));
    assert_eq!(command_document(&h), Some(boot));
    let complete = open(&mut h, &scratch, "tests/complete.hbt", NavTarget::Start);
    assert_eq!(selected(&h), Some(complete));
    assert_eq!(outline_frame(&h).document, Some(complete));
    let mut main = h.main_window();
    main.draw();
    main.key("ctrl-pageup");
    h.settle();
    assert_eq!(selected(&h), Some(boot));
    assert_eq!(outline_frame(&h).document, Some(boot));
    assert_eq!(command_document(&h), Some(boot));
    main.key("ctrl-pagedown");
    h.settle();
    assert_eq!(selected(&h), Some(complete));
    assert_eq!(command_document(&h), Some(complete));
    drop(main);
    drop(h);
    scratch.finish();
}

/// FR-UXA-5 (D-13): catches a steps view that drops its line when the text gets newer than the
/// selection. The card `Second` is chosen in the steps view; an edit elsewhere in the text (a
/// comment at its end) leaves `Second` highlighted, by its line id. The card `First` moved down
/// stays the chosen card at its new place, so a second move (up) has a card to move and brings
/// the text back. Before FX-UI1 the highlight was gone after either edit and the second move
/// did nothing.
#[gpui::test]
fn the_steps_view_keeps_its_line_across_edits_and_moves(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1-steps-line");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    let file = "tests/steps.hbt";
    let original = "test Steps\n  step First\n    wait 1 s\n  step Second\n    wait 2 s\n";
    scratch.write(&scratch.project_path(file), original.as_bytes());
    let id = open(&mut h, &scratch, file, NavTarget::Start);
    let first = line_id(&text(&h, id), 2);
    let second = line_id(&text(&h, id), 4);
    run_title(&mut h, "보기: 단계");
    h.settle();
    let steps = h.read(|a, _| {
        let tab = a.tab_of(id).unwrap();
        a.steps_view(&tab).unwrap()
    });
    let highlighted = |h: &AppHarness| h.cx.read(|cx| steps.read(cx).frame(cx).highlighted);
    let mut main = h.main_window();
    main.update(|window, cx| steps.update(cx, |s, cx| s.select_line(second, window, cx)))
        .unwrap();
    h.settle();
    assert_eq!(highlighted(&h), Some(second));
    // An edit after the selection's revision: the same line stays highlighted.
    let documents = h.read(|a, _| a.models().documents().clone());
    let revision = documents.read_with(&h.cx, |d, _| d.snapshot(id).unwrap().revision);
    documents
        .update(&mut h.cx, |d, cx| {
            d.edit(
                id,
                revision,
                &[hbs_text::Patch {
                    range: hbs_text::ByteRange {
                        start: original.len(),
                        end: original.len(),
                    },
                    text: "# end\n".into(),
                }],
                hbs_workspace::EditMerge::NewStep,
                cx,
            )
        })
        .unwrap();
    h.settle();
    main.draw();
    assert_eq!(highlighted(&h), Some(second));
    documents.update(&mut h.cx, |d, cx| d.undo(id, cx)).unwrap();
    h.settle();
    main.update(|window, cx| steps.update(cx, |s, cx| s.select_line(first, window, cx)))
        .unwrap();
    h.settle();
    main.update(|window, cx| {
        steps.update(cx, |s, cx| {
            s.move_card(first, MoveDirection::Down, window, cx)
        })
    })
    .unwrap();
    h.settle();
    main.draw();
    let moved = "test Steps\n  step Second\n    wait 2 s\n  step First\n    wait 1 s\n";
    assert_eq!(text(&h, id).as_str(), moved);
    let moved_first = line_id(&text(&h, id), 4);
    assert_eq!(highlighted(&h), Some(moved_first));
    main.update(|window, cx| {
        steps.update(cx, |s, cx| {
            s.move_card(moved_first, MoveDirection::Up, window, cx)
        })
    })
    .unwrap();
    h.settle();
    assert_eq!(text(&h, id).as_str(), original);
    assert_eq!(highlighted(&h), Some(line_id(&text(&h, id), 2)));
    drop(main);
    drop(h);
    scratch.finish();
}
