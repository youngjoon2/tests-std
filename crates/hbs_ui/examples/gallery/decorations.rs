//! Gallery page `장식` (S2-CG plan 5.2, contract 28): coloured text with marks of all five
//! styles, toggled stale.
//!
//! The entry interface is fixed by contract 46: `TITLE`, and `build`, which `main.rs`
//! calls once when the gallery is created. The page may use the hundred tab indices that
//! start at `tab_base`. The event tests of this page are in the `tests` module below;
//! `main.rs` draws every page at three font sizes in both themes.
//!
//! The text, its token spans and its marks are the gallery's own, invented for this page. The
//! scanner below is not the `.hbt` language: it only gives every token kind and every mark
//! style a place to be seen, and the pairing of a word with a style is the page's, not the
//! source view's table. Edits are drawn as the widget shifts the decorations (stale marks);
//! the button decorates the current text again, stale or not. Nothing is saved.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/app/test_context.rs
// (Apache-2.0), as `main.rs` does. See ../../NOTICE.md.

use gpui::{
    AnyView, App, Context, Entity, FocusHandle, SharedString, WeakEntity, Window, div, prelude::*,
    px,
};
use hbs_ui::{
    Button, UiAppearance,
    editor::{
        Decorations, DocumentEditor, EditRequest, EditorError, EditorEvent, EditorHost,
        EditorOptions, EditorSource, HistoryReply, HistoryStep, LineBreak, Mark, MarkStyle,
        SourceLine, TokenKind, TokenSpan,
    },
    focus_handle,
    theme::Token,
};
use std::{cell::RefCell, rc::Rc};

pub(crate) const TITLE: &str = "장식";

/// The button that decorates the current text again with the other staleness.
const TOGGLE_LABEL: &str = "낡음 켜고 끄기";

pub(crate) fn build(
    appearance: Entity<UiAppearance>,
    tab_base: isize,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|cx| DecorationsPage::new(appearance, tab_base, window, cx))
        .into()
}

/// The page's text: invented `.hbt`-like lines. No real names, ports or values.
fn sample_text() -> String {
    String::from(
        "# 견본 글: 갤러리 전용이며 저장하지 않습니다\n\
         test \"전원 켜고 끄기\"\n\
         \x20 uses psu\n\
         \x20 psu.set_voltage 12.0\n\
         \x20 wait 100\n\
         \x20 check psu.read_current 0.5\n\
         \x20 없는명령 1\n",
    )
}

/// The first words that the page's scanner paints as keywords.
const KEYWORDS: [&str; 4] = ["test", "uses", "wait", "check"];

/// The invented token spans of `text`: `#` to the end of a row is a comment, a quoted run is
/// text, a run of digits and dots is a literal, the first word of a row is a keyword when it
/// is one of [`KEYWORDS`], a word right after `.` is a command, every other word a name.
fn scan(text: &str) -> Vec<TokenSpan> {
    let mut spans = Vec::new();
    let mut row_start = 0;
    for row in text.split_inclusive('\n') {
        let content = row.trim_end_matches(['\n', '\r']);
        let mut chars = content.char_indices().peekable();
        let mut first_word = true;
        let mut after_dot = false;
        while let Some((at, c)) = chars.next() {
            let start = row_start + at;
            if c == '#' {
                spans.push(TokenSpan {
                    range: start..row_start + content.len(),
                    kind: TokenKind::Comment,
                });
                break;
            }
            if c == '"' {
                let mut end = content.len();
                for (next, d) in chars.by_ref() {
                    if d == '"' {
                        end = next + 1;
                        break;
                    }
                }
                spans.push(TokenSpan {
                    range: start..row_start + end,
                    kind: TokenKind::Text,
                });
                first_word = false;
                continue;
            }
            if c.is_alphanumeric() || c == '_' {
                let digits = c.is_ascii_digit();
                let mut end = at + c.len_utf8();
                while let Some(&(next, d)) = chars.peek() {
                    let part = if digits {
                        d.is_ascii_digit() || d == '.'
                    } else {
                        d.is_alphanumeric() || d == '_'
                    };
                    if !part {
                        break;
                    }
                    end = next + d.len_utf8();
                    chars.next();
                }
                let word = &content[at..end];
                let kind = if digits {
                    TokenKind::Literal
                } else if first_word && KEYWORDS.contains(&word) {
                    TokenKind::Keyword
                } else if after_dot {
                    TokenKind::Command
                } else {
                    TokenKind::Name
                };
                spans.push(TokenSpan {
                    range: start..row_start + end,
                    kind,
                });
                first_word = false;
                after_dot = false;
                continue;
            }
            after_dot = c == '.';
        }
        row_start += row.len();
    }
    spans
}

/// The invented marks of `text`: one of each style at the first place of a word the page
/// looks for, ascending by start.
fn marks(text: &str) -> Vec<Mark> {
    let found = [
        (
            "psu\n",
            3,
            MarkStyle::Hint,
            "힌트",
            "견본 힌트: 이 이름은 갤러리가 지어낸 것입니다",
            true,
        ),
        (
            "12.0",
            4,
            MarkStyle::Warning,
            "경고",
            "견본 경고의 첫 줄\n둘째 줄\n셋째 줄\n넷째 줄\n다섯째 줄\n여섯째 줄",
            false,
        ),
        (
            "0.5",
            3,
            MarkStyle::Error,
            "문제",
            "견본 문제: 갤러리가 지어낸 진단입니다",
            false,
        ),
        (
            "100",
            3,
            MarkStyle::Info,
            "정보",
            "견본 대기 시간입니다",
            false,
        ),
        (
            "없는명령",
            "없는명령".len(),
            MarkStyle::Unresolved,
            "풀리지 않음",
            "견본: 이 줄의 명령은 갤러리의 어디에도 없습니다",
            false,
        ),
    ];
    let mut marks: Vec<Mark> = found
        .into_iter()
        .filter_map(|(needle, len, style, label, message, has_fix)| {
            let start = text.find(needle)?;
            Some(Mark {
                range: start..start + len,
                style,
                label: label.into(),
                message: message.into(),
                has_fix,
            })
        })
        .collect();
    marks.sort_by_key(|mark| mark.range.start);
    marks
}

/// The page's decorations of `text`.
fn decorate(text: &str, stale: bool) -> Result<Decorations, EditorError> {
    Decorations::new(text, scan(text), marks(text), stale)
}

/// A text split into lines as `hbs_text` does: LF and CRLF end a line, a lone CR is content.
/// The gallery's own splitter (no byte order mark), shared by the two pages of contract 28.
pub(crate) struct PageText {
    text: String,
    /// Offset of each line's first byte and the length of its ending.
    lines: Vec<(usize, usize)>,
}

impl PageText {
    pub(crate) fn new(text: &str) -> Self {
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

    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    fn line_end(&self, index: usize) -> usize {
        self.lines
            .get(index + 1)
            .map_or(self.text.len(), |(start, _)| *start)
    }
}

impl EditorSource for PageText {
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

/// The owner of a page's text: applies requests and keeps no history.
pub(crate) struct PageHost {
    text: RefCell<Rc<PageText>>,
}

impl PageHost {
    pub(crate) fn new(text: &str) -> Self {
        Self {
            text: RefCell::new(Rc::new(PageText::new(text))),
        }
    }

    pub(crate) fn text(&self) -> Rc<PageText> {
        self.text.borrow().clone()
    }
}

impl EditorHost for PageHost {
    fn edit(
        &self,
        request: &EditRequest,
        _: &mut Window,
        _: &mut App,
    ) -> Option<Rc<dyn EditorSource>> {
        let mut text = self.text().text.clone();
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
        let next = Rc::new(PageText::new(&text));
        *self.text.borrow_mut() = next.clone();
        Some(next)
    }

    /// The pages of contract 28 keep no history: there is no step to take.
    fn history(&self, _: HistoryStep, _: &mut Window, _: &mut App) -> Option<HistoryReply> {
        None
    }
}

struct DecorationsPage {
    appearance: Entity<UiAppearance>,
    host: Rc<PageHost>,
    editor: Option<Entity<DocumentEditor>>,
    toggle_focus: FocusHandle,
    /// The staleness of the last decorations the page set.
    stale: bool,
    message: SharedString,
}

impl DecorationsPage {
    fn new(
        appearance: Entity<UiAppearance>,
        tab_base: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let host = Rc::new(PageHost::new(&sample_text()));
        let source: Rc<dyn EditorSource> = host.text();
        let owner: Rc<dyn EditorHost> = host.clone();
        let (editor, message) = match EditorOptions::new(2, Some("#".into()), LineBreak::Lf) {
            Ok(options) => {
                let editor = cx.new(|cx| {
                    DocumentEditor::new(
                        appearance.clone(),
                        options,
                        source,
                        owner,
                        tab_base + 1,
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
        let mut page = Self {
            appearance,
            host,
            editor,
            toggle_focus: focus_handle(tab_base, cx),
            stale: true,
            message,
        };
        page.toggle(cx);
        page
    }

    /// Decorates the current text again, with the other staleness, for the editor's current
    /// generation. A real owner builds decorations on the background executor.
    fn toggle(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.clone() else {
            return;
        };
        let stale = !self.stale;
        let text = self.host.text();
        let answer = decorate(text.text(), stale).and_then(|decorations| {
            editor.update(cx, |editor, cx| {
                let generation = editor.generation();
                editor.set_decorations(generation, decorations, cx)
            })
        });
        match answer {
            Ok(_) => {
                self.stale = stale;
                self.message = SharedString::default();
            }
            Err(error) => self.message = error.message_in(crate::PAGE_LANGUAGE).into(),
        }
        cx.notify();
    }

    fn on_editor_event(
        &mut self,
        _: &Entity<DocumentEditor>,
        event: &EditorEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            EditorEvent::ToggleBreakpoint { row, .. } => {
                self.message = format!("{}행 중단점 요청", row + 1).into();
            }
            EditorEvent::Rejected(error) => {
                self.message = error.message_in(crate::PAGE_LANGUAGE).into()
            }
            EditorEvent::RenderFailed(message) => self.message = message.clone(),
            EditorEvent::QuickFixRequested { mark, .. } => {
                self.message =
                    format!("빠른 수정 요청: 표시 {mark} (견본에는 수정이 없습니다)").into();
            }
            // The page searches nothing and shows no menu.
            EditorEvent::SelectionChanged(_)
            | EditorEvent::FindRequested(_)
            | EditorEvent::FindClosed
            | EditorEvent::ReplaceRequested(_)
            | EditorEvent::CompletionRequested { .. }
            | EditorEvent::MenuAccepted { .. }
            | EditorEvent::MenuDismissed => {}
        }
        cx.notify();
    }
}

impl Render for DecorationsPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let page: WeakEntity<Self> = cx.weak_entity();
        let bar = div()
            .id("gallery-decorations-bar")
            .flex()
            .items_center()
            .gap(px(metrics.padding()))
            .child(
                Button::new(
                    "gallery-decorations-toggle",
                    TOGGLE_LABEL,
                    &self.toggle_focus,
                    self.appearance.clone(),
                )
                .on_activate(move |_, cx| {
                    // The page outlives its button; a dropped page has nothing to toggle.
                    let _ = page.update(cx, |page, cx| page.toggle(cx));
                }),
            )
            .child(
                div()
                    .text_color(style.theme.color(Token::TextMuted))
                    .child(self.message.clone()),
            );
        let content = div()
            .id("gallery-decorations")
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .gap(px(metrics.space()))
            .child(bar);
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
    use gpui::{TestAppContext, VisualTestContext};
    use hbs_ui::install_text_input_keymap;
    use std::collections::HashSet;

    fn open(cx: &mut TestAppContext) -> (Entity<DecorationsPage>, VisualTestContext) {
        cx.update(|cx| install_text_input_keymap(cx).unwrap());
        let window = cx.open_window(gpui::size(px(900.), px(600.)), |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            DecorationsPage::new(appearance, 100, window, cx)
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
    fn the_sample_gives_every_token_kind_and_every_mark_style() {
        let text = sample_text();
        let kinds: HashSet<TokenKind> = scan(&text).iter().map(|span| span.kind).collect();
        assert_eq!(kinds.len(), TokenKind::ALL.len());
        let styles: HashSet<MarkStyle> = marks(&text).iter().map(|mark| mark.style).collect();
        assert_eq!(styles, MarkStyle::ALL.into_iter().collect());
        assert!(decorate(&text, false).is_ok());
        let source = PageText::new(&text);
        assert_eq!(source.line_count(), 7);
        assert_eq!(source.line_at(text.len()), Some(7));
    }

    #[gpui::test]
    fn the_page_draws_coloured_text_with_marks_and_the_button_toggles_stale(
        cx: &mut TestAppContext,
    ) {
        let (page, mut cx) = open(cx);
        let editor = cx.update(|_, cx| page.read(cx).editor.clone().unwrap());
        draw(&mut cx);
        let frame = cx.update(|_, cx| editor.read(cx).frame().clone());
        assert!(frame.decorations.present && !frame.decorations.stale);
        assert!(frame.tokens.len() > 10, "{:?}", frame.tokens);
        let styles: HashSet<MarkStyle> = frame.marks.iter().map(|mark| mark.style).collect();
        assert_eq!(styles, MarkStyle::ALL.into_iter().collect());
        let toggle = cx.debug_bounds("gallery-decorations-toggle-label").unwrap();
        cx.simulate_click(toggle.center(), gpui::Modifiers::none());
        draw(&mut cx);
        let frame = cx.update(|_, cx| editor.read(cx).frame().clone());
        assert!(frame.decorations.stale);
        assert!(frame.marks.iter().all(|mark| mark.stale));
        cx.update(|_, cx| page.update(cx, |page, cx| page.toggle(cx)));
        draw(&mut cx);
        let frame = cx.update(|_, cx| editor.read(cx).frame().clone());
        assert!(!frame.decorations.stale);
    }
}
