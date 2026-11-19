//! Gallery page `고르기 목록` (S1-CG plan 1.4): a `Picker` over invented command titles
//! filtered with `match_label`.
//!
//! The entry interface is fixed by contract 46: `TITLE`, and `build`, which `main.rs`
//! calls once when the gallery is created. The page may use the hundred tab indices that
//! start at `tab_base`. The event tests of this page belong in a `#[cfg(test)]` module of
//! this file; `main.rs` draws every page at three font sizes in both themes.

use gpui::{AnyView, App, Context, Entity, Window, div, prelude::*};
use hbs_ui::UiAppearance;

pub(crate) const TITLE: &str = "고르기 목록";

pub(crate) fn build(
    _appearance: Entity<UiAppearance>,
    _tab_base: isize,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|_| Placeholder).into()
}

// Placeholder of row 0 of the contract package. Row 1b replaces it with the picker,
// which draws the text of `PickerError::NotInThisStage` until package S1-G1b fills it.
// The stage-end check finds the marker in this comment while the placeholder is left.
struct Placeholder;

impl Render for Placeholder {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child("이 단계에 없음")
    }
}
