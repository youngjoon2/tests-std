//! Gallery page `고르기 목록` (S1-CG plan 1.4): a `Picker` over invented command titles
//! filtered with `match_label`.
//!
//! The entry interface is fixed by contract 46: `TITLE`, and `build`, which `main.rs`
//! calls once when the gallery is created. The page may use the hundred tab indices that
//! start at `tab_base`. The event tests of this page belong in a `#[cfg(test)]` module of
//! this file; `main.rs` draws every page at three font sizes in both themes.

use gpui::{AnyView, App, Entity, Window, prelude::*};
use hbs_ui::{UiAppearance, picker::Picker};

pub(crate) const TITLE: &str = "고르기 목록";

// Contract 46 skeleton: the page shows the picker, which draws the text of
// `PickerError::NotInThisStage` until package S1-G1b fills the picker and this page (the
// invented command titles, filtered with `match_label`). The stage-end check finds the
// marker in this comment while the skeleton is left.
pub(crate) fn build(
    appearance: Entity<UiAppearance>,
    tab_base: isize,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|cx| {
        Picker::new(
            appearance,
            "견본 명령 찾기",
            "일치하는 견본 명령 없음",
            tab_base,
            window,
            cx,
        )
    })
    .into()
}
