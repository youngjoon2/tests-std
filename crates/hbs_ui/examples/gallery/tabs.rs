//! Gallery page `탭` (S1-CG plan 1.4): a `TabBar` with dirty and closable items; the
//! close mark and a key bound by this entry both remove the item.
//!
//! The entry interface is fixed by contract 46: `TITLE`, and `build`, which `main.rs`
//! calls once when the gallery is created. The page may use the hundred tab indices that
//! start at `tab_base`. The event tests of this page belong in a `#[cfg(test)]` module of
//! this file; `main.rs` draws every page at three font sizes in both themes.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/app/test_context.rs
// (Apache-2.0), as `main.rs` does. See ../../NOTICE.md.

use gpui::{
    AnyView, App, Context, Entity, KeyDownEvent, SharedString, Window, div, prelude::*, px,
};
use hbs_ui::{
    UiAppearance,
    tabs::{TabBar, TabCloseRequested, TabItem},
};

pub(crate) const TITLE: &str = "탭";

/// The key of this page that closes the selected tab when it can be closed. The kit has no
/// close key; giving one is the host's duty (`hbs_ui.md` 46.20). It is a key listener of
/// this page, not an application binding, so the gallery binds nothing after the kit's key
/// protection was installed. The key is the gallery's own and in no key table.
const CLOSE_KEY: &str = "w";

pub(crate) fn build(
    appearance: Entity<UiAppearance>,
    tab_base: isize,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|cx| TabsPage::new(appearance, tab_base, window, cx))
        .into()
}

/// Invented tabs: dirty and closable ones spread over several pages of a narrow window,
/// one with a tooltip of its own, one that cannot be closed, one with a long label.
fn items() -> Vec<TabItem> {
    let closable = |label: &str| TabItem {
        closable: true,
        ..TabItem::new(label.to_owned())
    };
    let dirty = |label: &str| TabItem {
        dirty: true,
        ..closable(label)
    };
    vec![
        closable("전원 견본.hbt"),
        dirty("통신 견본.hbt"),
        TabItem {
            tooltip: Some("견본 폴더/표시 견본.hbt".into()),
            ..closable("표시 견본.hbt")
        },
        TabItem::new("설정"),
        closable("전압 견본.hbt"),
        dirty("전류 견본.hbt"),
        closable("아주 긴 이름을 가진 견본 시험 문서의 제목.hbt"),
        dirty("마지막 견본.hbt"),
    ]
}

/// The strip, the items it shows, and what the page did last.
struct TabsPage {
    appearance: Entity<UiAppearance>,
    bar: Entity<TabBar>,
    items: Vec<TabItem>,
    status: SharedString,
}

impl TabsPage {
    fn new(
        appearance: Entity<UiAppearance>,
        tab_base: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let bar = cx.new(|cx| TabBar::new(Vec::new(), appearance.clone(), tab_base, cx));
        cx.subscribe_in(
            &bar,
            window,
            |this, _, event: &TabCloseRequested, window, cx| this.close(event.index, window, cx),
        )
        .detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        let mut page = Self {
            appearance,
            bar,
            items: items(),
            status: "닫기: 닫기 표시를 누르거나 Ctrl+W".into(),
        };
        page.show(window, cx);
        page
    }

    fn show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let items = self.items.clone();
        if let Err(error) = self
            .bar
            .update(cx, |bar, cx| bar.set_items(items, window, cx))
        {
            self.status = format!("거절: {}", error.message_in(crate::PAGE_LANGUAGE)).into();
        }
        cx.notify();
    }

    /// Removes the item `index` when it can be closed.
    fn close(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self.items.get(index).filter(|item| item.closable) else {
            self.status = "닫을 수 없는 탭".into();
            cx.notify();
            return;
        };
        self.status = format!("닫음: {}", item.label).into();
        self.items.remove(index);
        self.show(window, cx);
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let m = event.keystroke.modifiers;
        if m.control
            && !m.alt
            && !m.shift
            && !m.platform
            && !m.function
            && event.keystroke.key == CLOSE_KEY
        {
            if let Some(index) = self.bar.read(cx).selected() {
                self.close(index, window, cx);
            }
            cx.stop_propagation();
        }
    }
}

impl Render for TabsPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let metrics = self.appearance.read(cx).snapshot().metrics;
        div()
            .flex()
            .flex_col()
            .gap(px(metrics.space()))
            .p(px(metrics.padding()))
            .w_full()
            .on_key_down(cx.listener(Self::key_down))
            .child(self.bar.clone())
            .child(self.status.clone())
    }
}

#[cfg(test)]
// In-memory events and frames only; no native window is opened.
#[allow(
    clippy::unwrap_used,
    reason = "test setup and assertions unwrap on purpose: a value that is not there fails the test"
)]
mod tests {
    use super::*;
    use gpui::{Modifiers, TestAppContext, VisualTestContext, size};

    fn open(cx: &mut TestAppContext) -> (Entity<TabsPage>, VisualTestContext) {
        cx.update(|cx| hbs_ui::install_text_input_keymap(cx).unwrap());
        let window = cx.open_window(size(px(800.), px(600.)), |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            TabsPage::new(appearance, 100, window, cx)
        });
        let page = window.root(cx).unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.update(|window, cx| {
            window.activate_window();
            let focus = page.read(cx).bar.read(cx).focus_handle();
            window.focus(&focus, cx);
        });
        draw(&mut cx);
        draw(&mut cx);
        (page, cx)
    }

    fn draw(cx: &mut VisualTestContext) {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }

    fn labels(page: &Entity<TabsPage>, cx: &mut VisualTestContext) -> Vec<String> {
        cx.update(|_, cx| {
            page.read(cx)
                .bar
                .read(cx)
                .items()
                .iter()
                .map(|item| item.label.to_string())
                .collect()
        })
    }

    #[gpui::test]
    fn the_close_mark_removes_its_tab(cx: &mut TestAppContext) {
        let (page, mut cx) = open(cx);
        let tab = cx.update(|_, cx| page.read(cx).bar.read(cx).frame().tabs[1].bounds);
        cx.simulate_mouse_move(tab.center(), None, Modifiers::none());
        draw(&mut cx);
        let close = cx.update(|_, cx| page.read(cx).bar.read(cx).frame().tabs[1].close_mark);
        cx.simulate_click(close.unwrap().center(), Modifiers::none());
        draw(&mut cx);
        let labels = labels(&page, &mut cx);
        assert_eq!(labels.len(), items().len() - 1);
        assert!(!labels.contains(&"통신 견본.hbt".to_owned()));
        let status = cx.update(|_, cx| page.read(cx).status.to_string());
        assert_eq!(status, "닫음: 통신 견본.hbt");
    }

    #[gpui::test]
    fn the_page_key_removes_the_selected_tab_when_it_can_be_closed(cx: &mut TestAppContext) {
        let (page, mut cx) = open(cx);
        cx.simulate_keystrokes("ctrl-w");
        draw(&mut cx);
        assert_eq!(labels(&page, &mut cx)[0], "통신 견본.hbt");
        // The tab `설정` cannot be closed.
        cx.simulate_keystrokes("right right");
        draw(&mut cx);
        let selected = cx.update(|_, cx| page.read(cx).bar.read(cx).selected());
        assert_eq!(selected, Some(2));
        assert_eq!(labels(&page, &mut cx)[2], "설정");
        cx.simulate_keystrokes("ctrl-w");
        draw(&mut cx);
        assert_eq!(labels(&page, &mut cx).len(), items().len() - 1);
        let status = cx.update(|_, cx| page.read(cx).status.to_string());
        assert_eq!(status, "닫을 수 없는 탭");
    }
}
