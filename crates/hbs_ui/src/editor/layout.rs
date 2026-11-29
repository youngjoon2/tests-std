// GPUI shaping and cursor API usage: https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/text_system/{line.rs,line_layout.rs} (Apache-2.0). See ../../NOTICE.md.
// The display text, its offset map and the tab stops are local (`hbs_ui.md` 46.12).
//! The display text of one row (`hbs_ui.md` 46.12, `ux.md` 4.6): a tab character is white space
//! up to the next tab stop, every other C0 control character and U+007F is drawn as its control
//! picture. Caret, selection, matches, candidate bounds and pointer hits all go through the map
//! between row offsets and x positions kept here.
use crate::metrics::CODE_FONT_FAMILY;
use gpui::{Hsla, Pixels, ShapedLine, SharedString, TextRun, Window, font, px};
use std::ops::Range;

/// The text of a row between two tab characters, shaped once.
#[derive(Clone)]
pub(super) struct Segment {
    /// Row offsets (bytes of the row text) this segment draws.
    pub start: usize,
    pub end: usize,
    /// Left edge from the start of the row's text area.
    pub x: Pixels,
    pub line: ShapedLine,
    /// Row offsets of the control characters in the segment; each is one byte in the row
    /// text and three bytes (its picture) in the shaped text.
    controls: Vec<usize>,
}

/// A tab character: white space from `x` to the next tab stop.
#[derive(Clone, Copy)]
struct Tab {
    at: usize,
    x: Pixels,
    end: Pixels,
}

/// One row as drawn.
#[derive(Clone)]
pub(super) struct RowLayout {
    /// Bytes of the row text the layout was made from.
    pub len: usize,
    pub segments: Vec<Segment>,
    tabs: Vec<Tab>,
    /// The right edge of the row's text.
    pub width: Pixels,
}

/// The drawn form of a control character: U+2400 plus its code, U+2421 for U+007F.
fn control_picture(c: char) -> Option<char> {
    match c {
        '\t' => None,
        '\u{0}'..='\u{1f}' => char::from_u32(0x2400 + c as u32),
        '\u{7f}' => Some('\u{2421}'),
        _ => None,
    }
}

#[cfg(all(test, feature = "fixtures"))]
mod tests {
    use crate::{
        UiAppearance,
        editor::{DocumentEditor, EditorOptions, LineBreak},
        fixtures::text::{PlainText, RecordingHost},
    };
    use gpui::{AppContext, TestAppContext, px};
    use std::rc::Rc;

    #[gpui::test]
    fn source_rows_paint_korean_and_english_in_d2coding(cx: &mut TestAppContext) {
        let mut app = TestAppContext::build_with_text_system(
            cx.dispatcher.clone(),
            None,
            gpui_platform::current_platform(false).text_system(),
        );
        let (editor, cx) = app.add_window_view(|window, cx| {
            crate::install_fonts(cx).unwrap();
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            let host = Rc::new(RecordingHost::new(PlainText::new(
                false,
                &[("한글_Abc", "")],
            )));
            let source = host.source();
            let options = EditorOptions::new(4, None, LineBreak::Lf).unwrap();
            DocumentEditor::new(appearance, options, source, host, 1, window, cx)
        });
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
            let rows = &editor.read(cx).view.rows;
            assert_eq!(rows.len(), 1);
            let segments = &rows[0].layout.segments;
            assert_eq!(segments.len(), 1);
            let text = &segments[0].line;
            assert_eq!(text.text.as_ref(), "한글_Abc");
            assert_eq!(text.font_size, px(15.));
            assert!(!text.runs.is_empty());
            for run in &text.runs {
                assert_eq!(
                    cx.text_system()
                        .get_font_for_id(run.font_id)
                        .unwrap()
                        .family
                        .as_ref(),
                    "D2Coding"
                );
            }
        });
    }
}

impl RowLayout {
    /// Shapes `text` (one row, no ending) with the content font. `tab` is the distance between
    /// tab stops, `color` and `muted` the colours of text and control pictures. `colors`: row
    /// offsets painted in another colour than `color` (token spans, contract 28), ascending and
    /// not overlapping; control pictures stay `muted`.
    pub fn new(
        text: &str,
        font_size: Pixels,
        tab: Pixels,
        color: Hsla,
        muted: Hsla,
        colors: &[(Range<usize>, Hsla)],
        window: &Window,
    ) -> Self {
        let mut segments = Vec::new();
        let mut tabs = Vec::new();
        let mut x = px(0.);
        let mut start = 0;
        let paint = Paint {
            color,
            muted,
            colors,
        };
        for (at, c) in text
            .char_indices()
            .filter(|(_, c)| *c == '\t')
            .chain(std::iter::once((text.len(), '\0')))
        {
            if at > start {
                let segment = Segment::new(text, start..at, x, font_size, &paint, window);
                x += segment.line.width();
                segments.push(segment);
            }
            if at < text.len() && c == '\t' {
                let stop = if tab > px(0.) {
                    tab * ((x / tab).floor() + 1.)
                } else {
                    x
                };
                tabs.push(Tab { at, x, end: stop });
                x = stop;
            }
            start = at + 1;
        }
        Self {
            len: text.len(),
            segments,
            tabs,
            width: x,
        }
    }

    /// The x of a row offset (a scalar boundary of the row text, at most its length).
    pub fn x_for(&self, offset: usize) -> Pixels {
        if let Some(tab) = self.tabs.iter().find(|tab| tab.at == offset) {
            return tab.x;
        }
        for segment in &self.segments {
            if (segment.start..=segment.end).contains(&offset) {
                return segment.x + segment.line.x_for_index(segment.shaped_index(offset));
            }
        }
        if offset == 0 { px(0.) } else { self.width }
    }

    /// The row offset closest to `x`.
    pub fn offset_for(&self, x: Pixels) -> usize {
        if x <= px(0.) {
            return 0;
        }
        for tab in &self.tabs {
            if x >= tab.x && x <= tab.end {
                return if x - tab.x < tab.end - x {
                    tab.at
                } else {
                    tab.at + 1
                };
            }
        }
        for segment in &self.segments {
            let right = segment.x + segment.line.width();
            if x >= segment.x && x <= right {
                return segment.row_offset(segment.line.closest_index_for_x(x - segment.x));
            }
        }
        self.len
    }
}

/// The colours of one row.
struct Paint<'a> {
    color: Hsla,
    muted: Hsla,
    colors: &'a [(Range<usize>, Hsla)],
}

impl Paint<'_> {
    /// The colour of the scalar at row offset `at` that is not a control character.
    fn at(&self, at: usize) -> Hsla {
        let index = self.colors.partition_point(|(range, _)| range.end <= at);
        match self.colors.get(index) {
            Some((range, color)) if range.start <= at => *color,
            _ => self.color,
        }
    }
}

impl Segment {
    fn new(
        text: &str,
        range: Range<usize>,
        x: Pixels,
        font_size: Pixels,
        paint: &Paint<'_>,
        window: &Window,
    ) -> Self {
        let mut shown = String::with_capacity(range.len());
        let mut runs: Vec<TextRun> = Vec::new();
        let mut controls = Vec::new();
        let run = TextRun {
            len: 0,
            font: font(CODE_FONT_FAMILY),
            color: paint.color,
            ..Default::default()
        };
        for (at, c) in text[range.clone()].char_indices() {
            let before = shown.len();
            let picture = control_picture(c);
            match picture {
                Some(picture) => {
                    controls.push(range.start + at);
                    shown.push(picture);
                }
                None => shown.push(c),
            }
            let wanted = if picture.is_some() {
                paint.muted
            } else {
                paint.at(range.start + at)
            };
            match runs.last_mut() {
                Some(last) if last.color == wanted => last.len += shown.len() - before,
                _ => runs.push(TextRun {
                    len: shown.len() - before,
                    color: wanted,
                    ..run.clone()
                }),
            }
        }
        let shown: SharedString = shown.into();
        let line = window
            .text_system()
            .shape_line(shown, font_size, &runs, None);
        Self {
            start: range.start,
            end: range.end,
            x,
            line,
            controls,
        }
    }

    /// The byte index in the shaped text of a row offset inside this segment.
    fn shaped_index(&self, offset: usize) -> usize {
        let before = self.controls.partition_point(|&at| at < offset);
        offset - self.start + 2 * before
    }

    /// The row offset of a byte index of the shaped text.
    fn row_offset(&self, index: usize) -> usize {
        let before = self
            .controls
            .iter()
            .enumerate()
            .take_while(|(count, at)| **at - self.start + 2 * count < index)
            .count();
        self.start + index - 2 * before
    }
}
