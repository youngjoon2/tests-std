//! Gallery page `고르기 목록` (S1-CG plan 1.4): a `Picker` over invented command titles
//! filtered with `match_label`.
//!
//! The entry interface is fixed by contract 46: `TITLE`, and `build`, which `main.rs`
//! calls once when the gallery is created. The page may use the hundred tab indices that
//! start at `tab_base`. The event tests of this page belong in a `#[cfg(test)]` module of
//! this file; `main.rs` draws every page at three font sizes in both themes.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/app/test_context.rs
// (Apache-2.0), as `main.rs` does. See ../../NOTICE.md.

use gpui::{AnyView, App, Context, Entity, SharedString, Window, div, prelude::*, px};
use hbs_ui::{
    UiAppearance,
    picker::{Picker, PickerEvent, PickerItem, match_label},
};

pub(crate) const TITLE: &str = "고르기 목록";

/// Invented command titles in the page's own order, with the reason of the ones that are
/// switched off and a hint for some.
const COMMANDS: [(&str, Option<&str>, Option<&str>); 10] = [
    ("견본: 문서 열기", None, Some("견본 키 1")),
    ("견본: 문서 저장", None, Some("견본 키 2")),
    ("견본: 모두 저장하기", None, None),
    ("견본 탭: 다음 탭", None, None),
    ("견본 탭: 이전 탭", None, None),
    ("견본 장비: 연결", Some("쓸 수 없음(견본 장비 없음)"), None),
    ("workspace: new file", None, None),
    ("workspace: open folder", None, None),
    ("견본 실행: 시뮬레이션 시작", None, None),
    ("견본 실행: 멈춤", Some("쓸 수 없음(실행 중이 아님)"), None),
];

/// The width of the picker on the page.
const PICKER_REM: f32 = 32.;

pub(crate) fn build(
    appearance: Entity<UiAppearance>,
    tab_base: isize,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|cx| PickerPage::new(appearance, tab_base, window, cx))
        .into()
}

/// The picker, the ids it shows in order, and the last thing it reported.
struct PickerPage {
    appearance: Entity<UiAppearance>,
    picker: Entity<Picker>,
    shown: Vec<SharedString>,
    status: SharedString,
}

impl PickerPage {
    fn new(
        appearance: Entity<UiAppearance>,
        tab_base: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let picker = cx.new(|cx| {
            Picker::new(
                appearance.clone(),
                "견본 명령 찾기",
                "일치하는 견본 명령 없음",
                tab_base,
                window,
                cx,
            )
        });
        cx.subscribe(&picker, |this, _, event: &PickerEvent, cx| {
            this.picker_event(event, cx)
        })
        .detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        let mut page = Self {
            appearance,
            picker,
            shown: Vec::new(),
            status: "아직 고르지 않음".into(),
        };
        page.answer("", cx);
        page
    }

    /// Gives the picker the commands that match `query`, in the order of the kit's rule.
    fn answer(&mut self, query: &str, cx: &mut Context<Self>) {
        let items = matching(query);
        self.shown = items.iter().map(|item| item.id.clone()).collect();
        let answer = self
            .picker
            .update(cx, |picker, cx| picker.set_items(query, items, cx));
        if let Err(error) = answer {
            self.status = format!("거절: {}", error.text_in(crate::PAGE_LANGUAGE)).into();
        }
        cx.notify();
    }

    fn picker_event(&mut self, event: &PickerEvent, cx: &mut Context<Self>) {
        match event {
            PickerEvent::QueryChanged(query) => self.answer(query, cx),
            PickerEvent::Confirmed { id, .. } => self.status = format!("고름: {id}").into(),
            PickerEvent::Dismissed => {
                self.status = "Escape: 닫기를 요청함(견본은 닫지 않음)".into()
            }
            PickerEvent::Rejected(error) => {
                self.status = format!("거절: {}", error.message_in(crate::PAGE_LANGUAGE)).into()
            }
            PickerEvent::RenderFailed(error) => {
                self.status = format!("그리기 오류: {error}").into()
            }
        }
        cx.notify();
    }
}

/// The commands that match `query`. An empty query keeps the page's order and calls no
/// matcher. Otherwise: rank, where the first range starts in scalars, the title length in
/// scalars, the page's order (`hbs_ui.md` 46.16, the order rule).
fn matching(query: &str) -> Vec<PickerItem> {
    let item = |title: &str, reason: Option<&str>, hint: Option<&str>| {
        let mut item = PickerItem::new(title.to_owned(), title.to_owned());
        item.disabled_reason = reason.map(|reason| reason.to_owned().into());
        item.hint = hint.map(|hint| hint.to_owned().into());
        item
    };
    if query.is_empty() {
        return COMMANDS
            .iter()
            .map(|&(title, reason, hint)| item(title, reason, hint))
            .collect();
    }
    let mut found: Vec<_> = COMMANDS
        .iter()
        .enumerate()
        .filter_map(|(own, &(title, reason, hint))| {
            let matched = match_label(query, title)?;
            let start = matched
                .ranges
                .first()
                .map_or(0, |range| title[..range.start].chars().count());
            let key = (matched.rank, start, title.chars().count(), own);
            let mut item = item(title, reason, hint);
            item.matches = matched.ranges;
            Some((key, item))
        })
        .collect();
    found.sort_by_key(|(key, _)| *key);
    found.into_iter().map(|(_, item)| item).collect()
}

impl Render for PickerPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let metrics = self.appearance.read(cx).snapshot().metrics;
        div()
            .flex()
            .flex_col()
            .gap(px(metrics.space()))
            .p(px(metrics.padding()))
            .w_full()
            .child(
                div()
                    .w(px(metrics.rem_pixels(PICKER_REM)))
                    .max_w_full()
                    .child(self.picker.clone()),
            )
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
    use gpui::{Focusable, TestAppContext, VisualTestContext, size};
    use hbs_ui::picker::PickerContent;

    fn open(cx: &mut TestAppContext) -> (Entity<PickerPage>, VisualTestContext) {
        cx.update(|cx| hbs_ui::install_text_input_keymap(cx).unwrap());
        let window = cx.open_window(size(px(800.), px(600.)), |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            PickerPage::new(appearance, 100, window, cx)
        });
        let page = window.root(cx).unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.update(|window, cx| {
            window.activate_window();
            let field = page.read(cx).picker.read(cx).focus_handle(cx);
            window.focus(&field, cx);
        });
        draw(&mut cx);
        (page, cx)
    }

    fn draw(cx: &mut VisualTestContext) {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }

    fn query(page: &Entity<PickerPage>, text: &str, cx: &mut VisualTestContext) {
        cx.update(|window, cx| {
            let input = page.read(cx).picker.read(cx).input();
            input
                .update(cx, |input, cx| input.set_value(text, window, cx))
                .unwrap();
        });
        draw(cx);
    }

    fn shown(page: &Entity<PickerPage>, cx: &mut VisualTestContext) -> Vec<String> {
        cx.update(|_, cx| {
            page.read(cx)
                .shown
                .iter()
                .map(ToString::to_string)
                .collect()
        })
    }

    #[gpui::test]
    fn the_page_answers_every_query_with_the_matching_titles_in_order(cx: &mut TestAppContext) {
        let (page, mut cx) = open(cx);
        assert_eq!(shown(&page, &mut cx).len(), COMMANDS.len());
        query(&page, "저장", &mut cx);
        // Two word starts, both at scalar 7: the shorter title first.
        assert_eq!(
            shown(&page, &mut cx),
            ["견본: 문서 저장", "견본: 모두 저장하기"]
        );
        let frame = cx.update(|_, cx| page.read(cx).picker.read(cx).frame());
        assert_eq!(frame.content, PickerContent::Items);
        assert_eq!(frame.rows.len(), 2);
        query(&page, "new", &mut cx);
        assert_eq!(shown(&page, &mut cx), ["workspace: new file"]);
        query(&page, "없는 명령", &mut cx);
        assert!(shown(&page, &mut cx).is_empty());
        let frame = cx.update(|_, cx| page.read(cx).picker.read(cx).frame());
        assert_eq!(frame.content, PickerContent::Empty);
    }

    #[gpui::test]
    fn enter_and_escape_are_recorded_on_the_page(cx: &mut TestAppContext) {
        let (page, mut cx) = open(cx);
        query(&page, "장비", &mut cx);
        // The only match is switched off: nothing is active and enter chooses nothing.
        cx.simulate_keystrokes("enter");
        draw(&mut cx);
        let status = cx.update(|_, cx| page.read(cx).status.clone());
        assert_eq!(status.as_ref(), "아직 고르지 않음");
        query(&page, "탭", &mut cx);
        cx.simulate_keystrokes("down enter");
        draw(&mut cx);
        let status = cx.update(|_, cx| page.read(cx).status.clone());
        assert_eq!(status.as_ref(), "고름: 견본 탭: 이전 탭");
        cx.simulate_keystrokes("escape");
        draw(&mut cx);
        let status = cx.update(|_, cx| page.read(cx).status.clone());
        assert_eq!(status.as_ref(), "Escape: 닫기를 요청함(견본은 닫지 않음)");
    }
}
