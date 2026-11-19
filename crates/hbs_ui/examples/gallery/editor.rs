//! Gallery page `문서 편집기` (S1-CG plan 1.4): a `DocumentEditor` over the gallery's own
//! in-memory text (a few `.hbt`-like lines with Hangul, a tab, a long line, 2 000
//! generated lines); beside it the selection, the last request kind and the undo depth
//! as text; the find bar with a plain substring search written in this file.
//!
//! The entry interface is fixed by contract 46: `TITLE`, and `build`, which `main.rs`
//! calls once when the gallery is created. The page may use the hundred tab indices that
//! start at `tab_base`. The event tests of this page belong in a `#[cfg(test)]` module of
//! this file; `main.rs` draws every page at three font sizes in both themes.

use gpui::{AnyView, App, Context, Entity, Window, div, prelude::*};
use hbs_ui::UiAppearance;

pub(crate) const TITLE: &str = "문서 편집기";

pub(crate) fn build(
    _appearance: Entity<UiAppearance>,
    _tab_base: isize,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|_| Placeholder).into()
}

// Placeholder of row 0 of the contract package. Row 1a replaces it with the editor,
// which draws the text of `EditorError::NotInThisStage` until package S1-G1a fills it.
// The stage-end check finds the marker in this comment while the placeholder is left.
struct Placeholder;

impl Render for Placeholder {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child("이 단계에 없음")
    }
}
