//! Gallery page `문서 편집기` (S1-CG plan 1.4): a `DocumentEditor` over the gallery's own
//! in-memory text (a few `.hbt`-like lines with Hangul, a tab, a long line, 2 000
//! generated lines); beside it the selection, the last request kind and the undo depth
//! as text; the find bar with a plain substring search written in this file.
//!
//! The entry interface is fixed by contract 46: `TITLE`, and `build`, which `main.rs`
//! calls once when the gallery is created. The page may use the hundred tab indices that
//! start at `tab_base`. The event tests of this page belong in a `#[cfg(test)]` module of
//! this file; `main.rs` draws every page at three font sizes in both themes.
//!
//! Contract state (plan G-1): the page holds the editor, which draws the text of
//! `EditorError::NotInThisStage`, and its status line draws the same text where the
//! selection, the last request kind and the undo depth will go. The gallery's host refuses
//! every change until package S1-G1a fills this page with an undo store and the search.

use gpui::{AnyView, App, Context, Entity, SharedString, Window, div, prelude::*, px};
use hbs_ui::{
    UiAppearance,
    editor::{
        DocumentEditor, EditRequest, EditorError, EditorHost, EditorOptions, EditorSource,
        HistoryReply, HistoryStep, LineBreak, SourceLine,
    },
};
use std::rc::Rc;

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
    editor: Result<Entity<DocumentEditor>, EditorError>,
}

impl EditorPage {
    fn new(
        appearance: Entity<UiAppearance>,
        tab_base: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let source = Rc::new(GalleryText::sample());
        let host = Rc::new(GalleryHost);
        let editor = EditorOptions::new(4, Some("#".into()), LineBreak::Lf).map(|options| {
            cx.new(|cx| {
                DocumentEditor::new(appearance, options, source, host, tab_base, window, cx)
            })
        });
        Self { editor }
    }
}

impl Render for EditorPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let page = div()
            .id("gallery-editor")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap(px(4.))
            .child(EditorError::NotInThisStage.to_string());
        match &self.editor {
            Ok(editor) => page.child(div().flex_1().min_h_0().child(editor.clone())),
            Err(error) => page.child(SharedString::from(error.to_string())),
        }
    }
}

/// The gallery's own text: lines with LF endings, no byte order mark. Invented content.
struct GalleryText {
    /// Content and offset of each line's first byte.
    lines: Vec<(String, usize)>,
    len: usize,
}

impl GalleryText {
    fn sample() -> Self {
        let mut contents = vec![
            "# 견본 글: 갤러리 전용이며 저장하지 않습니다".to_owned(),
            "시험 이름 \"전원 켜고 끄기\"".to_owned(),
            "\t탭으로 시작하는 줄".to_owned(),
            "    빈칸 넷으로 시작하는 줄".to_owned(),
            String::new(),
            format!("긴 줄: {}", "가나다라마바사 abcdefg 0123456789 ".repeat(40)),
        ];
        contents.extend((1..=GENERATED_LINES).map(|n| format!("생성한 줄 {n}")));
        let mut lines = Vec::with_capacity(contents.len());
        let mut len = 0;
        for content in contents {
            let start = len;
            len += content.len() + 1;
            lines.push((content, start));
        }
        Self { lines, len }
    }
}

impl EditorSource for GalleryText {
    fn len(&self) -> usize {
        self.len
    }
    fn line_count(&self) -> usize {
        self.lines.len()
    }
    fn line(&self, index: usize) -> Option<SourceLine<'_>> {
        let (text, start) = self.lines.get(index)?;
        Some(SourceLine {
            start: *start,
            text,
            ending: "\n",
        })
    }
    fn line_at(&self, offset: usize) -> Option<usize> {
        if offset > self.len {
            return None;
        }
        if offset == self.len {
            // Every line ends with LF, so the end of the text is the end row.
            return Some(self.lines.len());
        }
        Some(
            self.lines
                .partition_point(|(_, start)| *start <= offset)
                .saturating_sub(1),
        )
    }
}

/// The gallery's host. Until package S1-G1a fills the page it refuses every change and
/// every history step; the page shows the stage stub text meanwhile.
struct GalleryHost;

impl EditorHost for GalleryHost {
    fn edit(&self, _: &EditRequest, _: &mut Window, _: &mut App) -> Option<Rc<dyn EditorSource>> {
        None
    }
    fn history(&self, _: HistoryStep, _: &mut Window, _: &mut App) -> Option<HistoryReply> {
        None
    }
}
