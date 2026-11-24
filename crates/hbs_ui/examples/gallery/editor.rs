//! Gallery page `문서 편집기` (S1-CG plan 1.4): a `DocumentEditor` over the gallery's own
//! in-memory text (a few `.hbt`-like lines with Hangul, a tab, a long line, 2 000
//! generated lines); beside it the selection, the last request kind and the undo depth
//! as text; the find bar with a plain substring search written in this file.
//!
//! The entry interface is fixed by contract 46: `TITLE`, and `build`, which `main.rs`
//! calls once when the gallery is created. The page may use the hundred tab indices that
//! start at `tab_base`. The event tests of this page are in the `tests` module below;
//! `main.rs` draws every page at three font sizes in both themes.
//!
//! The text, the undo store and the search are the gallery's own, written for this page:
//! the gallery does not call the kit's fixtures. Nothing is saved.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/app/test_context.rs
// (Apache-2.0), as `main.rs` does. See ../../NOTICE.md.

use gpui::{AnyView, App, Context, Entity, SharedString, Window, div, prelude::*, px};
use hbs_ui::{
    UiAppearance,
    editor::{
        DocumentEditor, EditKind, EditRequest, EditorEvent, EditorHost, EditorOptions,
        EditorSource, FIND_MATCHES_MAX, FindMatches, FindRequest, HistoryReply, HistoryStep,
        LineBreak, ReplaceRequest, ReplaceScope, SourceLine, TextEdit,
    },
    theme::Token,
};
use std::{cell::RefCell, ops::Range, rc::Rc};

pub(crate) const TITLE: &str = "문서 편집기";

/// Lines of the generated part of the text.
const GENERATED_LINES: usize = 2_000;

pub(crate) fn build(
    appearance: Entity<UiAppearance>,
    tab_base: isize,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|cx| EditorPage::new(appearance, tab_base, window, cx))
        .into()
}

struct EditorPage {
    appearance: Entity<UiAppearance>,
    store: Rc<GalleryStore>,
    editor: Option<Entity<DocumentEditor>>,
    /// What the page shows beside the editor.
    selection: SharedString,
    last_request: SharedString,
    message: SharedString,
}

impl EditorPage {
    fn new(
        appearance: Entity<UiAppearance>,
        tab_base: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let store = Rc::new(GalleryStore::new(GalleryText::from_text(&sample_text())));
        let source: Rc<dyn EditorSource> = store.text();
        let host: Rc<dyn EditorHost> = store.clone();
        let (editor, message) = match EditorOptions::new(4, Some("#".into()), LineBreak::Lf) {
            Ok(options) => {
                let editor = cx.new(|cx| {
                    DocumentEditor::new(
                        appearance.clone(),
                        options,
                        source,
                        host,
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
            store,
            editor,
            selection: "선택 0".into(),
            last_request: "요청 없음".into(),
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
            EditorEvent::SelectionChanged(selection) => {
                self.selection = if selection.is_empty() {
                    format!("선택 {}", selection.head)
                } else {
                    format!("선택 {}..{}", selection.anchor, selection.head)
                }
                .into();
            }
            EditorEvent::FindRequested(request) => {
                // The gallery searches at once; a real owner searches in the background.
                let matches = self.store.search(request);
                let answer = editor.update(cx, |editor, cx| {
                    editor.set_find_matches(request, matches, cx)
                });
                if let Err(error) = answer {
                    self.message = error.message_in(crate::PAGE_LANGUAGE).into();
                }
            }
            EditorEvent::ReplaceRequested(request) => self.replace(editor, request, window, cx),
            EditorEvent::Rejected(error) => {
                self.message = error.message_in(crate::PAGE_LANGUAGE).into()
            }
            EditorEvent::RenderFailed(message) => self.message = message.clone(),
            EditorEvent::FindClosed => {}
            // Contract 28: this page owns no completions, marks or menu; the pages
            // `decorations` and `completion` show them.
            EditorEvent::CompletionRequested { .. }
            | EditorEvent::QuickFixRequested { .. }
            | EditorEvent::MenuAccepted { .. }
            | EditorEvent::MenuDismissed => {}
        }
        if let Some(kind) = self.store.last_kind() {
            self.last_request = format!("마지막 요청 {kind:?}").into();
        }
        cx.notify();
    }

    /// The owner's part of a replace: the edits, through the editor's `edit`.
    fn replace(
        &mut self,
        editor: &Entity<DocumentEditor>,
        request: &ReplaceRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (ranges, kind) = match &request.scope {
            ReplaceScope::Active(range) => (vec![range.clone()], EditKind::Replace),
            ReplaceScope::All => (
                self.store.search(&request.find).ranges,
                EditKind::ReplaceAll,
            ),
        };
        let edits = ranges
            .into_iter()
            .map(|range| TextEdit {
                range,
                text: request.replacement.clone(),
            })
            .collect();
        let generation = request.find.generation;
        let result = editor.update(cx, |editor, cx| {
            editor.edit(generation, edits, kind, None, window, cx)
        });
        if let Err(error) = result {
            self.message = error.message_in(crate::PAGE_LANGUAGE).into();
        }
    }
}

impl Render for EditorPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let status = format!(
            "{} · {} · 되돌리기 {}",
            self.selection,
            self.last_request,
            self.store.undo_depth()
        );
        let page = div()
            .id("gallery-editor")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .size_full()
            .gap(px(style.metrics.space()))
            .child(
                div()
                    .id("gallery-editor-status")
                    .debug_selector(|| "gallery-editor-status".to_owned())
                    .flex()
                    .gap(px(style.metrics.padding()))
                    .text_color(style.theme.color(Token::TextMuted))
                    .child(SharedString::from(status))
                    .child(self.message.clone()),
            );
        match &self.editor {
            Some(editor) => page.child(div().flex_1().min_h_0().child(editor.clone())),
            None => page,
        }
    }
}

/// The page's text: invented `.hbt`-like lines, Hangul, a tab, a long line and generated
/// lines. No real names, paths or values.
fn sample_text() -> String {
    let mut text = String::from(
        "# 견본 글: 갤러리 전용이며 저장하지 않습니다\n\
         시험 이름 \"전원 켜고 끄기\"\n\
         \t탭으로 시작하는 줄\n\
         \x20   빈칸 넷으로 시작하는 줄\n\
         \n",
    );
    text.push_str(&format!(
        "긴 줄: {}\n",
        "가나다라마바사 abcdefg 0123456789 ".repeat(40)
    ));
    for n in 1..=GENERATED_LINES {
        text.push_str(&format!("생성한 줄 {n}\n"));
    }
    text
}

/// A text split into lines as `hbs_text` does: LF and CRLF end a line, a lone CR is content.
/// The gallery's own splitter (no byte order mark in this text).
struct GalleryText {
    text: String,
    /// Offset of each line's first byte and the length of its ending.
    lines: Vec<(usize, usize)>,
}

impl GalleryText {
    fn from_text(text: &str) -> Self {
        let mut lines = Vec::new();
        let mut start = 0;
        while start < text.len() {
            match text[start..].find('\n') {
                Some(at) => {
                    let end = start + at;
                    let crlf = end > start && text.as_bytes()[end - 1] == b'\r';
                    lines.push((start, if crlf { 2 } else { 1 }));
                    start = end + 1;
                }
                None => {
                    lines.push((start, 0));
                    start = text.len();
                }
            }
        }
        Self {
            text: text.to_owned(),
            lines,
        }
    }

    fn line_end(&self, index: usize) -> usize {
        self.lines
            .get(index + 1)
            .map_or(self.text.len(), |(start, _)| *start)
    }
}

impl EditorSource for GalleryText {
    fn len(&self) -> usize {
        self.text.len()
    }
    fn line_count(&self) -> usize {
        self.lines.len()
    }
    fn line(&self, index: usize) -> Option<SourceLine<'_>> {
        let (start, ending) = *self.lines.get(index)?;
        let end = self.line_end(index);
        Some(SourceLine {
            start,
            text: &self.text[start..end - ending],
            ending: &self.text[end - ending..end],
        })
    }
    fn line_at(&self, offset: usize) -> Option<usize> {
        if offset > self.text.len() {
            return None;
        }
        let last_ending = self.lines.last().map_or(1, |(_, ending)| *ending);
        if offset == self.text.len() && last_ending > 0 {
            return Some(self.lines.len());
        }
        Some(
            self.lines
                .partition_point(|(start, _)| *start <= offset)
                .saturating_sub(1),
        )
    }
}

/// The page's owner of the text: applies requests, keeps undo and redo, searches.
struct GalleryStore {
    state: RefCell<StoreState>,
}

/// One undo step: the text before and after it.
type Step = (Rc<GalleryText>, Rc<GalleryText>);

struct StoreState {
    text: Rc<GalleryText>,
    undo: Vec<Step>,
    redo: Vec<Step>,
    joinable: bool,
    last_kind: Option<EditKind>,
}

impl GalleryStore {
    fn new(text: GalleryText) -> Self {
        Self {
            state: RefCell::new(StoreState {
                text: Rc::new(text),
                undo: Vec::new(),
                redo: Vec::new(),
                joinable: false,
                last_kind: None,
            }),
        }
    }

    fn text(&self) -> Rc<GalleryText> {
        self.state.borrow().text.clone()
    }

    fn undo_depth(&self) -> usize {
        self.state.borrow().undo.len()
    }

    fn last_kind(&self) -> Option<EditKind> {
        self.state.borrow().last_kind
    }

    /// A literal search; case is ignored unless the request asks for it (first scalar of
    /// `to_lowercase`, as the kit's label matcher compares).
    fn search(&self, request: &FindRequest) -> FindMatches {
        let text = self.text();
        let haystack = text.text.as_str();
        let fold = |c: char| {
            if request.case_sensitive {
                c
            } else {
                c.to_lowercase().next().unwrap_or(c)
            }
        };
        let query: Vec<char> = request.query.chars().map(fold).collect();
        let mut ranges = Vec::new();
        let mut complete = true;
        let mut from = 0;
        while !query.is_empty() && from < haystack.len() {
            let mut end = from;
            let mut chars = haystack[from..].chars();
            let matched = query.iter().all(|wanted| match chars.next() {
                Some(c) if fold(c) == *wanted => {
                    end += c.len_utf8();
                    true
                }
                _ => false,
            });
            if matched {
                if ranges.len() == FIND_MATCHES_MAX {
                    complete = false;
                    break;
                }
                ranges.push(from..end);
                from = end;
            } else {
                from += haystack[from..].chars().next().map_or(1, char::len_utf8);
            }
        }
        FindMatches { ranges, complete }
    }
}

/// The smallest replacement that turns `from` into `to`, on scalar boundaries.
fn changed(from: &str, to: &str) -> Range<usize> {
    let prefix: usize = from
        .chars()
        .zip(to.chars())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum();
    let room = from.len().min(to.len()) - prefix;
    let mut suffix = 0;
    for (a, b) in from.chars().rev().zip(to.chars().rev()) {
        if a != b || suffix + a.len_utf8() > room {
            break;
        }
        suffix += a.len_utf8();
    }
    prefix..to.len() - suffix
}

impl EditorHost for GalleryStore {
    fn edit(
        &self,
        request: &EditRequest,
        _: &mut Window,
        _: &mut App,
    ) -> Option<Rc<dyn EditorSource>> {
        let mut state = self.state.borrow_mut();
        let mut text = state.text.text.clone();
        for edit in request.edits.iter().rev() {
            let range = edit.range.clone();
            if range.start > range.end
                || range.end > text.len()
                || !text.is_char_boundary(range.start)
                || !text.is_char_boundary(range.end)
            {
                return None;
            }
            text.replace_range(range, &edit.text);
        }
        let before = state.text.clone();
        let after = Rc::new(GalleryText::from_text(&text));
        let join = request.continues && state.joinable;
        match state.undo.last_mut() {
            Some(step) if join => step.1 = after.clone(),
            _ => state.undo.push((before, after.clone())),
        }
        state.redo.clear();
        state.joinable = true;
        state.last_kind = Some(request.kind);
        state.text = after.clone();
        Some(after)
    }

    fn history(&self, step: HistoryStep, _: &mut Window, _: &mut App) -> Option<HistoryReply> {
        let mut state = self.state.borrow_mut();
        let (before, after) = match step {
            HistoryStep::Undo => state.undo.pop()?,
            HistoryStep::Redo => state.redo.pop()?,
        };
        let (from, to) = match step {
            HistoryStep::Undo => (after.clone(), before.clone()),
            HistoryStep::Redo => (before.clone(), after.clone()),
        };
        match step {
            HistoryStep::Undo => state.redo.push((before, after)),
            HistoryStep::Redo => state.undo.push((before, after)),
        }
        state.joinable = false;
        state.text = to.clone();
        let range = changed(&from.text, &to.text);
        Some(HistoryReply {
            source: to,
            changed: range,
        })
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
    use hbs_ui::{
        editor::{EditorAction, FindStatus, Selection},
        install_text_input_keymap,
    };

    fn open(cx: &mut TestAppContext) -> (Entity<EditorPage>, VisualTestContext) {
        cx.update(|cx| install_text_input_keymap(cx).unwrap());
        let window = cx.open_window(gpui::size(px(900.), px(600.)), |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            EditorPage::new(appearance, 100, window, cx)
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

    fn editor(page: &Entity<EditorPage>, cx: &mut VisualTestContext) -> Entity<DocumentEditor> {
        cx.update(|_, cx| page.read(cx).editor.clone().unwrap())
    }

    #[test]
    fn the_sample_text_has_the_rows_the_page_promises() {
        let text = GalleryText::from_text(&sample_text());
        assert_eq!(text.line_count(), 6 + GENERATED_LINES);
        assert_eq!(text.line(2).unwrap().text, "\t탭으로 시작하는 줄");
        assert_eq!(text.line(3).unwrap().text, "    빈칸 넷으로 시작하는 줄");
        assert_eq!(text.line(4).unwrap().text, "");
        assert!(text.line(5).unwrap().text.len() > 1000);
        assert_eq!(text.line_at(text.len()), Some(text.line_count()));
        let crlf = GalleryText::from_text("a\r\nb\rc");
        assert_eq!(crlf.line(0).unwrap().ending, "\r\n");
        assert_eq!(crlf.line(1).unwrap().text, "b\rc");
        assert_eq!(crlf.line_at(crlf.len()), Some(1));
    }

    #[test]
    fn the_search_finds_literal_text_ignoring_case_unless_asked() {
        let store = GalleryStore::new(GalleryText::from_text("Ab ab aB\n한글 한글"));
        let request = |query: &str, case_sensitive| FindRequest {
            generation: 0,
            query: query.to_owned().into(),
            case_sensitive,
        };
        assert_eq!(
            store.search(&request("ab", false)).ranges,
            [0..2, 3..5, 6..8]
        );
        assert_eq!(store.search(&request("ab", true)).ranges, vec![3..5]);
        assert_eq!(
            store.search(&request("한글", false)).ranges,
            [9..15, 16..22]
        );
        assert!(store.search(&request("없음", false)).complete);
        assert!(store.search(&request("aa", false)).ranges.is_empty());
    }

    #[gpui::test]
    fn typing_shows_the_request_kind_and_the_undo_depth_and_undo_restores_the_text(
        cx: &mut TestAppContext,
    ) {
        let (page, mut cx) = open(cx);
        let editor = editor(&page, &mut cx);
        cx.update(|window, cx| {
            let focus = editor.read(cx).focus_handle(cx);
            window.focus(&focus, cx);
        });
        draw(&mut cx);
        cx.update(|window, cx| {
            editor.update(cx, |editor, cx| {
                editor.replace_text_in_range(None, "가", window, cx);
                editor.replace_text_in_range(None, "나", window, cx);
            })
        });
        draw(&mut cx);
        let (text, depth, last, selection) = cx.update(|_, cx| {
            let page = page.read(cx);
            (
                page.store.text().text.clone(),
                page.store.undo_depth(),
                page.last_request.clone(),
                page.selection.clone(),
            )
        });
        assert!(text.starts_with("가나# 견본 글"));
        assert_eq!(depth, 1, "a typing run is one undo step");
        assert_eq!(last.as_ref(), "마지막 요청 Typing");
        assert_eq!(selection.as_ref(), "선택 6");
        cx.update(|window, cx| {
            editor.update(cx, |editor, cx| {
                editor.perform(EditorAction::Undo, window, cx)
            })
        })
        .unwrap();
        draw(&mut cx);
        let text = cx.update(|_, cx| page.read(cx).store.text().text.clone());
        assert!(text.starts_with("# 견본 글"));
        assert_eq!(
            cx.update(|_, cx| editor.read(cx).selection()),
            Selection::caret(0)
        );
    }

    #[gpui::test]
    fn the_find_bar_is_answered_by_the_page_and_replace_all_is_one_step(cx: &mut TestAppContext) {
        let (page, mut cx) = open(cx);
        let editor = editor(&page, &mut cx);
        cx.update(|window, cx| {
            editor.update(cx, |editor, cx| {
                editor
                    .set_selection(Selection { anchor: 0, head: 1 }, window, cx)
                    .unwrap();
                editor
                    .perform(EditorAction::OpenReplace, window, cx)
                    .unwrap();
            })
        });
        draw(&mut cx);
        let status = cx.update(|_, cx| editor.read(cx).frame().find_status);
        assert_eq!(
            status,
            FindStatus::Matches {
                active: 0,
                total: 1,
                complete: true
            },
            "the page answers the search for the one '#' of the text"
        );
        cx.update(|window, cx| {
            editor.update(cx, |editor, cx| {
                editor.perform(EditorAction::ReplaceAll, window, cx)
            })
        })
        .unwrap();
        draw(&mut cx);
        let (text, depth, last) = cx.update(|_, cx| {
            let page = page.read(cx);
            (
                page.store.text().text.clone(),
                page.store.undo_depth(),
                page.last_request.clone(),
            )
        });
        assert!(text.starts_with(" 견본 글"));
        assert_eq!(depth, 1);
        assert_eq!(last.as_ref(), "마지막 요청 ReplaceAll");
        let status = cx.update(|_, cx| editor.read(cx).frame().find_status);
        assert_eq!(
            status,
            FindStatus::NoMatch,
            "the new text was searched again"
        );
    }
}
