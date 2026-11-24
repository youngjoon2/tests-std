//! Gallery page `완성 메뉴` (S2-CG plan 5.2, contract 28): the editor's menu over invented
//! items.
//!
//! The entry interface is fixed by contract 46: `TITLE`, and `build`, which `main.rs`
//! calls once when the gallery is created. The page may use the hundred tab indices that
//! start at `tab_base`. The event tests of this page are in the `tests` module below;
//! `main.rs` draws every page at three font sizes in both themes.
//!
//! The page answers every `CompletionRequested` with the same invented list, anchored at the
//! asked place: items with a detail, some with help beside the list, one with the note
//! `허용 안 됨`, and a count of items it left out. An accepted item is put in at the place the
//! list was asked for, with one `edit`. The page has no language: the list is not filtered,
//! and it is not a completion of anything. Nothing is saved.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/app/test_context.rs
// (Apache-2.0), as `main.rs` does. See ../../NOTICE.md.

use crate::decorations::PageHost;
use gpui::{AnyView, App, Context, Entity, SharedString, Window, div, prelude::*, px};
use hbs_ui::{
    UiAppearance,
    editor::{
        DocumentEditor, EditKind, EditorEvent, EditorHost, EditorMenu, EditorOptions, EditorSource,
        LineBreak, MenuItem, MenuPurpose, TextEdit,
    },
    theme::Token,
};
use std::{rc::Rc, sync::Arc};

pub(crate) const TITLE: &str = "완성 메뉴";

/// The items of the invented list.
const ITEMS: usize = 24;
/// How many items the page says it left out.
const LEFT_OUT: usize = 3;

pub(crate) fn build(
    appearance: Entity<UiAppearance>,
    tab_base: isize,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|cx| CompletionPage::new(appearance, tab_base, window, cx))
        .into()
}

/// The page's text: invented lines to type after.
fn sample_text() -> String {
    String::from(
        "# 견본 글: ctrl-space나 이름 글자, `.`, `=`, `$`를 치면 견본 목록이 뜹니다\n\
         test \"견본\"\n\
         \x20 psu.\n",
    )
}

/// The invented list: every item has a detail, every third one help, and item 2 a note.
fn invented_items() -> Arc<[MenuItem]> {
    (0..ITEMS)
        .map(|n| MenuItem {
            label: format!("견본_항목_{n:02}").into(),
            detail: Some(format!("세부 {n}").into()),
            help: (n % 3 == 0).then(|| {
                SharedString::from(format!("견본 항목 {n}의 도움말입니다. 지어낸 글입니다."))
            }),
            note: (n == 2).then(|| SharedString::from("허용 안 됨")),
        })
        .collect()
}

struct CompletionPage {
    appearance: Entity<UiAppearance>,
    editor: Option<Entity<DocumentEditor>>,
    items: Arc<[MenuItem]>,
    /// The place the shown list was asked for.
    anchor: usize,
    message: SharedString,
}

impl CompletionPage {
    fn new(
        appearance: Entity<UiAppearance>,
        tab_base: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let host = Rc::new(PageHost::new(&sample_text()));
        let source: Rc<dyn EditorSource> = host.text();
        let owner: Rc<dyn EditorHost> = host;
        let (editor, message) = match EditorOptions::new(2, Some("#".into()), LineBreak::Lf) {
            Ok(options) => {
                let editor = cx.new(|cx| {
                    DocumentEditor::new(
                        appearance.clone(),
                        options,
                        source,
                        owner,
                        tab_base,
                        window,
                        cx,
                    )
                });
                cx.subscribe_in(&editor, window, Self::on_editor_event)
                    .detach();
                (Some(editor), SharedString::default())
            }
            Err(error) => (None, error.message_in(crate::PAGE_LANGUAGE).into()),
        };
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        Self {
            appearance,
            editor,
            items: invented_items(),
            anchor: 0,
            message,
        }
    }

    fn on_editor_event(
        &mut self,
        editor: &Entity<DocumentEditor>,
        event: &EditorEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            EditorEvent::ToggleBreakpoint { row, .. } => {
                self.message = format!("{}행 중단점 요청", row + 1).into();
            }
            EditorEvent::CompletionRequested {
                generation, offset, ..
            } => {
                // A real owner asks the completion function in the background and answers for
                // the generation it was asked for; the page answers at once.
                let menu = EditorMenu {
                    purpose: MenuPurpose::Completion,
                    anchor: *offset,
                    items: self.items.clone(),
                    left_out: LEFT_OUT,
                };
                let generation = *generation;
                match editor.update(cx, |editor, cx| {
                    editor.set_menu(generation, Some(menu), window, cx)
                }) {
                    Ok(_) => self.anchor = *offset,
                    Err(error) => self.message = error.message_in(crate::PAGE_LANGUAGE).into(),
                }
            }
            EditorEvent::MenuAccepted {
                generation, index, ..
            } => {
                let Some(item) = self.items.get(*index) else {
                    return;
                };
                let edit = TextEdit {
                    range: self.anchor..self.anchor,
                    text: item.label.clone(),
                };
                let generation = *generation;
                let answer = editor.update(cx, |editor, cx| {
                    editor.edit(generation, vec![edit], EditKind::Program, None, window, cx)
                });
                self.message = match answer {
                    Ok(_) => format!("넣은 항목: {}", item.label).into(),
                    // The list was made for an older text: nothing is put in.
                    Err(error) => error.message_in(crate::PAGE_LANGUAGE).into(),
                };
            }
            EditorEvent::MenuDismissed => self.message = "목록을 닫음".into(),
            EditorEvent::Rejected(error) => {
                self.message = error.message_in(crate::PAGE_LANGUAGE).into()
            }
            EditorEvent::RenderFailed(message) => self.message = message.clone(),
            // The page has no marks and searches nothing.
            EditorEvent::SelectionChanged(_)
            | EditorEvent::FindRequested(_)
            | EditorEvent::FindClosed
            | EditorEvent::ReplaceRequested(_)
            | EditorEvent::QuickFixRequested { .. } => {}
        }
        cx.notify();
    }
}

impl Render for CompletionPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let content = div()
            .id("gallery-completion")
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .gap(px(metrics.space()))
            .child(
                div()
                    .id("gallery-completion-message")
                    .text_color(style.theme.color(Token::TextMuted))
                    .child(self.message.clone()),
            );
        match &self.editor {
            Some(editor) => content.child(div().flex_1().min_h_0().child(editor.clone())),
            None => content,
        }
    }
}

#[cfg(test)]
// The event tests of this page: in-memory frames only, no native window is opened.
#[allow(
    clippy::unwrap_used,
    reason = "test setup and assertions unwrap on purpose: a value that is not there fails the test"
)]
mod tests {
    use super::*;
    use gpui::{EntityInputHandler, Focusable, TestAppContext, VisualTestContext};
    use hbs_ui::{editor::Selection, install_text_input_keymap};

    fn open(cx: &mut TestAppContext) -> (Entity<CompletionPage>, VisualTestContext) {
        cx.update(|cx| install_text_input_keymap(cx).unwrap());
        let window = cx.open_window(gpui::size(px(900.), px(600.)), |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            CompletionPage::new(appearance, 100, window, cx)
        });
        let page = window.root(cx).unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.update(|window, _| window.activate_window());
        draw(&mut cx);
        (page, cx)
    }

    fn draw(cx: &mut VisualTestContext) {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }

    #[test]
    fn the_invented_list_has_details_help_a_note_and_fits_the_kit_bound() {
        let items = invented_items();
        assert!(items.len() <= hbs_ui::editor::MENU_ITEMS_MAX);
        assert!(items.iter().all(|item| item.detail.is_some()));
        assert!(items.iter().any(|item| item.help.is_some()));
        assert_eq!(items.iter().filter(|item| item.note.is_some()).count(), 1);
    }

    #[gpui::test]
    fn a_typed_dot_shows_the_list_and_enter_puts_the_item_in(cx: &mut TestAppContext) {
        let (page, mut cx) = open(cx);
        let editor = cx.update(|_, cx| page.read(cx).editor.clone().unwrap());
        let end = sample_text().len() - 1;
        cx.update(|window, cx| {
            let focus = editor.read(cx).focus_handle(cx);
            window.focus(&focus, cx);
            editor.update(cx, |editor, cx| {
                editor
                    .set_selection(Selection::caret(end), window, cx)
                    .unwrap();
                editor.replace_text_in_range(None, ".", window, cx);
            });
        });
        draw(&mut cx);
        draw(&mut cx);
        let menu = cx
            .update(|_, cx| editor.read(cx).frame().menu.clone())
            .unwrap();
        assert_eq!(menu.left_out, LEFT_OUT);
        assert!(menu.help.is_some(), "item 0 has help");
        cx.simulate_keystrokes("down enter");
        draw(&mut cx);
        let text = cx.update(|_, cx| editor.read(cx).source().len());
        assert_eq!(text, sample_text().len() + 1 + "견본_항목_01".len());
        assert!(cx.update(|_, cx| editor.read(cx).menu().is_none()));
    }
}
