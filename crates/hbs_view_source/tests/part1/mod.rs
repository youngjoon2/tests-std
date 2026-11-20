//! Part 1 of the source view (package S2-G2; `hbs_view_source.md` 3 and the case list of 8).
//! Every test opens a file through the real `Documents` at the harness's path (a Hangul folder,
//! a file name with a space), drives the view with keys and calls, and compares what the
//! service holds or what was saved with hand-written bytes (S2-CG plan G-15).
//!
//! - `bytes`: the key scripts of the case list over LF, CRLF, mixed endings, a byte order
//!   mark, no final line break and Hangul, and over the documents of `hbs_workspace`.
//! - `editing`: the edit path: perform, one undo for a typed run, a refusal of the service,
//!   nothing to undo.
//! - `outside`: changes made elsewhere, typed text before any background result, a closed
//!   document.
//! - `find`: the matching rule, the bar before and after an answer, late answers, replacing.
//! - `notices`: the widget's refusals as notices, `perform` errors, an unknown document.
//! - `reveal`: the targets and the ones that are gone.
//!
//! What part 2 changes is not asserted here (S2-CG plan G-16): that there are no decorations,
//! the stage stubs, line ids after a move, indent widths of files that are not two-space.

mod bytes;
mod editing;
mod find;
mod notices;
mod outside;
mod reveal;

use gpui::TestAppContext;
use hbs_view_source::{SourceNotice, SourceView, SourceViewEvent};

use crate::support::{Recorder, SourceHarness};

/// Opens `bytes` as [`SourceHarness::open`] does and moves focus to the view's text.
pub fn open_focused(cx: &mut TestAppContext, prefix: &str, bytes: &[u8]) -> SourceHarness {
    let mut harness = SourceHarness::open(cx, prefix, bytes);
    harness.ui.focus_part();
    harness
}

/// Sends the keystrokes of `script`, separated by spaces, one at a time; after each one the
/// pending work runs and a frame is drawn, as between two keys a user presses.
pub fn keys(harness: &mut SourceHarness, script: &str) {
    for key in script.split(' ').filter(|key| !key.is_empty()) {
        harness.ui.keys(key);
    }
}

/// Paints one frame and runs nothing else, background work included: the frame record then
/// shows the window before any background result arrives.
pub fn paint_now(harness: &mut SourceHarness) {
    harness.ui.cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// Records the view's events from now on.
pub fn record_view(harness: &mut SourceHarness) -> Recorder<SourceViewEvent> {
    let view = harness.ui.part.clone();
    harness.ui.record::<SourceView, SourceViewEvent>(&view)
}

/// The notices recorded since the last call, oldest first.
pub fn notices(recorder: &Recorder<SourceViewEvent>) -> Vec<SourceNotice> {
    recorder
        .take()
        .into_iter()
        .map(|SourceViewEvent::Notice(notice)| notice)
        .collect()
}

/// The bytes of the text the view's frame holds; `None` when it holds none.
pub fn shown(harness: &mut SourceHarness) -> Option<Vec<u8>> {
    harness.frame().text().map(|text| text.as_bytes().to_vec())
}

/// The bytes the documents service holds for the document now.
pub fn held_by_service(harness: &mut SourceHarness) -> Vec<u8> {
    harness.snapshot().text.as_bytes().to_vec()
}
