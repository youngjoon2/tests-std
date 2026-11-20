//! Gallery page `트리` (S1-CG plan 1.4): a `Tree` of invented folders and files with
//! expand and collapse.
//!
//! The entry interface is fixed by contract 46: `TITLE`, and `build`, which `main.rs`
//! calls once when the gallery is created. The page may use the hundred tab indices that
//! start at `tab_base`. The event tests of this page belong in a `#[cfg(test)]` module of
//! this file; `main.rs` draws every page at three font sizes in both themes.

use gpui::{AnyView, App, Entity, Window, prelude::*};
use hbs_ui::{UiAppearance, tree::Tree};

pub(crate) const TITLE: &str = "트리";

// Contract 46 skeleton: the page shows the tree, which draws the text of
// `TreeError::NotInThisStage` until package S1-G1b fills the tree and this page (the
// invented folders and files). The stage-end check finds the marker in this comment while
// the skeleton is left.
pub(crate) fn build(
    appearance: Entity<UiAppearance>,
    tab_base: isize,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|cx| Tree::new("폴더 없음", appearance, tab_base, cx))
        .into()
}
