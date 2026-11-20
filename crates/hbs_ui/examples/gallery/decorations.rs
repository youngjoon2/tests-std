//! Gallery page `장식` (S2-CG plan 5.2, contract 28): coloured text with marks of all four
//! styles, toggled stale.
//!
//! The entry interface is fixed by contract 46: `TITLE`, and `build`, which `main.rs`
//! calls once when the gallery is created. The page may use the hundred tab indices that
//! start at `tab_base`. The event tests of this page belong in a `#[cfg(test)]` module of
//! this file; `main.rs` draws every page at three font sizes in both themes.

use gpui::{AnyView, App, Context, Entity, Window, div, prelude::*};
use hbs_ui::UiAppearance;

pub(crate) const TITLE: &str = "장식";

pub(crate) fn build(
    _appearance: Entity<UiAppearance>,
    _tab_base: isize,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|_| Placeholder).into()
}

// Placeholder of row 0 of the contract package S2-CGa; package S2-G1 replaces it with the
// page described above. The stage-end check finds the stage-stub marker `NotInThisStage`
// in this comment while the placeholder is left.
struct Placeholder;

impl Render for Placeholder {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child("이 단계에 없음")
    }
}
