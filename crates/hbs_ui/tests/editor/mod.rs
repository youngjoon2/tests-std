//! The document editor: frame records, `editor_cases()`, the one input core, the key tables
//! (S1-CG plan 1.3; package S1-G1a).
//!
//! - `cases`: every entry of `fixtures::cases::editor_cases()` replayed as its module
//!   documentation says.
//! - `frame`: the frame record over a 50 000-line source, the drawing rules of 46.12, fonts
//!   and themes, the scroll bars on both axes, no frame asked for at a zero-height viewport.
//! - `keys`: the two key tables row by row, keys outside them, the key protection.
//! - `ime`: the one input core table, the composition cases of decision A2.
//! - `find`: the answers the case table leaves to this package (`TooManyMatches`, late ones).
//! - `rebind`: the keys of the editor, the find bar and the menu are the registered bindings of
//!   their actions (package KEY-G3).
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

mod cases;
mod find;
mod frame;
mod ime;
mod keys;
mod rebind;

use crate::support::Harness;
use gpui::{Focusable, Pixels, Point, TestAppContext, point, prelude::*};
use hbs_ui::{
    editor::{DocumentEditor, EditorEvent, EditorOptions, EditorSource, LineBreak, Selection},
    fixtures::text::{PlainText, RecordingHost},
};
use std::rc::Rc;

/// One editor in a harness window, over a recording host.
pub struct Editor {
    pub harness: Harness<DocumentEditor>,
    pub host: Rc<RecordingHost>,
}

impl Editor {
    /// An editor over `text` with indent width 4, comment prefix `#` and LF, focused, with
    /// `outer_keys` bound in the harness's outer context.
    pub fn new(cx: &mut TestAppContext, text: PlainText, outer_keys: &[&'static str]) -> Self {
        let options = EditorOptions::new(4, Some("#".into()), LineBreak::Lf).unwrap();
        Self::with_options(cx, text, options, outer_keys)
    }

    pub fn with_options(
        cx: &mut TestAppContext,
        text: PlainText,
        options: EditorOptions,
        outer_keys: &[&'static str],
    ) -> Self {
        let host = Rc::new(RecordingHost::new(text));
        let shown = host.clone();
        let mut harness = Harness::new(cx, outer_keys, move |appearance, window, cx| {
            let source = shown.source();
            cx.new(|cx| DocumentEditor::new(appearance, options, source, shown, 1, window, cx))
        });
        let focus = harness.read(|editor, cx| editor.focus_handle(cx));
        harness.focus(&focus);
        Self { harness, host }
    }

    pub fn select(&mut self, selection: Selection) {
        self.harness
            .update(|editor, window, cx| editor.set_selection(selection, window, cx))
            .unwrap();
        self.harness.draw();
    }

    /// Draws a frame, runs the callbacks it scheduled for the next frame, and draws again.
    pub fn settle(&mut self) {
        self.harness.draw();
        self.harness
            .cx
            .update(|window, cx| window.simulate_next_frame(cx));
        self.harness.draw();
    }

    pub fn selection(&mut self) -> Selection {
        self.harness.read(|editor, _| editor.selection())
    }

    pub fn bytes(&mut self) -> String {
        self.harness
            .read(|editor, _| source_bytes(editor.source().as_ref()))
    }

    pub fn text_focus(&mut self) -> gpui::FocusHandle {
        self.harness.read(|editor, cx| editor.focus_handle(cx))
    }

    /// The point a click on `offset` uses: the middle of the left edge of its caret rectangle
    /// in the last frame.
    pub fn point_of(&mut self, offset: usize) -> Point<Pixels> {
        let bounds = self
            .harness
            .read(|editor, _| editor.caret_bounds(offset))
            .unwrap_or_else(|| panic!("offset {offset} was not painted"));
        point(bounds.left(), bounds.top() + bounds.size.height / 2.)
    }

    pub fn events(&mut self) -> crate::support::Recorder<EditorEvent> {
        let editor = self.harness.part.clone();
        self.harness.record::<DocumentEditor, EditorEvent>(&editor)
    }
}

/// The bytes of a source: the byte order mark when the first line starts after one, then
/// every line's content and ending.
pub fn source_bytes(source: &dyn EditorSource) -> String {
    let mut text = String::new();
    if source.line(0).is_some_and(|line| line.start > 0) {
        text.push('\u{feff}');
    }
    for index in 0..source.line_count() {
        let line = source.line(index).unwrap();
        text.push_str(line.text);
        text.push_str(line.ending);
    }
    text
}

/// `PlainText` of LF lines, the last without ending.
pub fn lines(contents: &[&str]) -> PlainText {
    let pairs: Vec<(&str, &str)> = contents
        .iter()
        .enumerate()
        .map(|(index, content)| {
            (
                *content,
                if index + 1 == contents.len() {
                    ""
                } else {
                    "\n"
                },
            )
        })
        .collect();
    PlainText::new(false, &pairs)
}
