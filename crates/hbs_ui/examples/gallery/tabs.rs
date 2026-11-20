//! Gallery page `탭` (S1-CG plan 1.4): a `TabBar` with dirty and closable items; the
//! close mark and a key bound by this entry both remove the item.
//!
//! The entry interface is fixed by contract 46: `TITLE`, and `build`, which `main.rs`
//! calls once when the gallery is created. The page may use the hundred tab indices that
//! start at `tab_base`. The event tests of this page belong in a `#[cfg(test)]` module of
//! this file; `main.rs` draws every page at three font sizes in both themes.

use gpui::{AnyView, App, Context, Entity, SharedString, Window, div, prelude::*};
use hbs_ui::{
    UiAppearance,
    tabs::{TabBar, TabItem},
};

pub(crate) const TITLE: &str = "탭";

// Contract 46 skeleton: the page shows a strip of plain tabs and the answer of
// `set_items`, the text of `TabItemError::NotInThisStage`, until package S1-G1b fills the
// strip and this page (the marks, the close key of the page). The stage-end check finds
// the marker in this comment while the skeleton is left.
pub(crate) fn build(
    appearance: Entity<UiAppearance>,
    tab_base: isize,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    let items = vec![
        TabItem {
            closable: true,
            ..TabItem::new("전원 견본.hbt")
        },
        TabItem {
            dirty: true,
            closable: true,
            ..TabItem::new("통신 견본.hbt")
        },
        TabItem {
            tooltip: Some("견본 폴더/표시 견본.hbt".into()),
            closable: true,
            ..TabItem::new("표시 견본.hbt")
        },
        TabItem::new("설정"),
    ];
    let labels = items.iter().map(|item| item.label.clone()).collect();
    let bar = cx.new(|cx| TabBar::new(labels, appearance, tab_base, cx));
    let refused = bar
        .update(cx, |bar, cx| bar.set_items(items, window, cx))
        .err()
        .map(|error| SharedString::from(error.to_string()));
    cx.new(|_| TabsPage { bar, refused }).into()
}

/// The strip, and the reason when its items were refused.
struct TabsPage {
    bar: Entity<TabBar>,
    refused: Option<SharedString>,
}

impl Render for TabsPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .w_full()
            .child(self.bar.clone())
            .children(self.refused.clone())
    }
}
