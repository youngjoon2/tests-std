//! Decorations of the document editor (contract 28, kit share; S2-CG plan 1.2 "decorations
//! and menu frames"; package S2-G1): token colours and mark styles in the frame record, the
//! visited-span bound over 50 000 spans, stale decorations, the shift after an edit and after
//! `Replaced`, the drop after `Reset` and above the edit bound, the mark message strip,
//! `set_options`, and the line-move rows of a request. The cases are the list of `hbs_ui.md`,
//! section 28.
//!
//! Until S2-G1 writes this module, it holds the tests of the stage stubs of S2-CGa row 1
//! (plan G-1): `set_decorations` refuses with `NotInThisStage`, `set_options` reports it with
//! `Rejected`, and a frame records no decorations. S2-G1 replaces them with the tests above.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use crate::editor::{Editor, lines};
use gpui::TestAppContext;
use hbs_ui::editor::{
    Decorations, DecorationsFrame, EditorError, EditorEvent, EditorOptions, LineBreak, Mark,
    MarkStyle, TokenKind, TokenSpan,
};

#[gpui::test]
fn set_decorations_is_the_stage_stub(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["ab", "cd"]), &[]);
    let decorations = Decorations::new(
        "ab\ncd",
        vec![TokenSpan {
            range: 0..2,
            kind: TokenKind::Keyword,
        }],
        vec![Mark {
            range: 3..5,
            style: MarkStyle::Error,
            label: "문제".into(),
            message: "견본".into(),
            has_fix: true,
        }],
        false,
    )
    .unwrap();
    let generation = editor.harness.read(|widget, _| widget.generation());
    let result = editor
        .harness
        .update(|widget, _, cx| widget.set_decorations(generation, decorations, cx));
    assert_eq!(result, Err(EditorError::NotInThisStage));
    editor.settle();
    let frame = editor.harness.read(|widget, _| widget.frame().clone());
    assert_eq!(frame.decorations, DecorationsFrame::default());
    assert!(frame.tokens.is_empty() && frame.marks.is_empty());
    assert_eq!(frame.mark_message, None);
}

#[gpui::test]
fn set_options_is_the_stage_stub_and_says_so(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["ab"]), &[]);
    let events = editor.events();
    let options = EditorOptions::new(2, None, LineBreak::CrLf).unwrap();
    editor
        .harness
        .update(|widget, _, cx| widget.set_options(options, cx));
    assert_eq!(
        events.take(),
        [EditorEvent::Rejected(EditorError::NotInThisStage)]
    );
}
