// GPUI shaping/cursor API usage: https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/text_system/{line.rs,line_layout.rs} (Apache-2.0).
// See ../NOTICE.md. The cache, scalar wrapping and document ranges are local.
use crate::metrics::FONT_FAMILY;
use gpui::{Hsla, Pixels, ShapedLine, TextRun, Window, font, px};
use std::{collections::HashMap, ops::Range, rc::Rc};

#[derive(Clone)]
pub(crate) struct VisualRow {
    /// UTF-8 bytes in the entire displayed value, excluding the logical LF.
    pub range: Range<usize>,
    pub line: Rc<ShapedLine>,
}

struct LogicalLine {
    line: Rc<ShapedLine>,
    /// Relative to this logical line, allowing reuse after earlier edits.
    rows: Vec<VisualRow>,
}

#[derive(Default)]
pub(crate) struct Layout {
    pub rows: Vec<VisualRow>,
    /// The latest requested width. A non-positive width has not been measured.
    pub width: Pixels,
    pub shapes: usize,
    text: String,
    cached_width: Option<Pixels>,
    font_size: Option<Pixels>,
    color: Option<Hsla>,
    // Identical logical lines share their shaped data, especially empty lines.
    // Only current logical lines survive an update, so removed drafts do not
    // accumulate in an unbounded history cache.
    lines: HashMap<String, LogicalLine>,
}

impl Layout {
    pub fn update(
        &mut self,
        text: &str,
        font_size: Pixels,
        color: Hsla,
        width: Pixels,
        window: &Window,
    ) -> bool {
        let same_style = self.font_size == Some(font_size) && self.color == Some(color);
        let same_width = self.cached_width == Some(width);
        if same_style && same_width && self.text == text {
            return false;
        }

        let mut previous = std::mem::take(&mut self.lines);
        self.rows.clear();
        let mut offset = 0;
        for logical_text in text.split('\n') {
            if !self.lines.contains_key(logical_text) {
                let (key, mut cached) = match previous.remove_entry(logical_text) {
                    Some((key, cached)) if same_style => (key, cached),
                    _ => {
                        let line = Rc::new(window.text_system().shape_line(
                            logical_text.to_owned().into(),
                            font_size,
                            &[TextRun {
                                len: logical_text.len(),
                                font: font(FONT_FAMILY),
                                color,
                                ..Default::default()
                            }],
                            None,
                        ));
                        self.shapes += 1;
                        (
                            logical_text.to_owned(),
                            LogicalLine {
                                rows: Vec::new(),
                                line,
                            },
                        )
                    }
                };
                if cached.rows.is_empty() || !same_width {
                    cached.rows = wrap_line(&cached.line, width);
                }
                self.lines.insert(key, cached);
            }
            if let Some(cached) = self.lines.get(logical_text) {
                self.rows.extend(cached.rows.iter().map(|row| VisualRow {
                    range: offset + row.range.start..offset + row.range.end,
                    line: row.line.clone(),
                }));
            }
            offset += logical_text.len() + 1;
        }
        self.text.clear();
        self.text.push_str(text);
        self.width = width;
        self.cached_width = Some(width);
        self.font_size = Some(font_size);
        self.color = Some(color);
        true
    }
}

/// Greedy scalar wrapping, including words without spaces. Boundary x positions
/// are streamed through glyphs once: calling x_for_index for every scalar would
/// repeatedly scan the whole line. The GPUI cursor likewise copies each ordered
/// glyph only once across the resulting rows. A scalar wider than the viewport
/// occupies its own row and is clipped by the owner instead of being deleted.
fn wrap_line(line: &Rc<ShapedLine>, width: Pixels) -> Vec<VisualRow> {
    if width <= px(0.) || line.width() <= width || line.text.is_empty() {
        return vec![VisualRow {
            range: 0..line.len(),
            line: line.clone(),
        }];
    }
    let mut rows = Vec::new();
    let mut glyphs = line.runs.iter().flat_map(|run| &run.glyphs).peekable();
    let mut cursor = line.cursor();
    let mut start = 0;
    let mut start_x = px(0.);
    let mut previous = 0;
    let mut previous_x = px(0.);
    for end in line
        .text
        .char_indices()
        .skip(1)
        .map(|(byte, _)| byte)
        .chain(std::iter::once(line.len()))
    {
        while glyphs.peek().is_some_and(|glyph| glyph.index < end) {
            glyphs.next();
        }
        let x = glyphs.peek().map_or(line.width(), |glyph| glyph.position.x);
        if x - start_x > width && previous > start {
            rows.push(VisualRow {
                range: start..previous,
                line: Rc::new(cursor.take_until(previous)),
            });
            start = previous;
            start_x = previous_x;
        }
        previous = end;
        previous_x = x;
    }
    rows.push(VisualRow {
        range: start..line.len(),
        line: Rc::new(cursor.take_until(line.len())),
    });
    rows
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "test assertions unwrap on purpose: a value that is not there fails the test"
)]
mod tests {
    use super::*;
    use crate::theme::{Theme, Token};
    use gpui::{App, Context, IntoElement, Render, TestAppContext, div};

    struct Empty;
    impl Render for Empty {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }

    fn in_window(cx: &mut TestAppContext, action: impl FnOnce(&Window, &mut App)) {
        let window = cx.add_window(|_, _| Empty);
        window
            .update(cx, |_, window, cx| action(window, cx))
            .unwrap();
    }

    #[gpui::test]
    fn wrapping_keeps_scalar_boundaries_empty_lines_and_complete_text(cx: &mut TestAppContext) {
        in_window(cx, |window, _| {
            let mut layout = Layout::default();
            let text = format!("{}\n\n글\n", "A😀한Z".repeat(40));
            let color = Theme::Dark.color(Token::Text);
            layout.update(&text, px(16.), color, px(31.), window);
            assert!(layout.rows.len() > 4);
            let mut last_end = 0;
            for row in &layout.rows {
                assert!(text.is_char_boundary(row.range.start));
                assert!(text.is_char_boundary(row.range.end));
                assert_eq!(&text[row.range.clone()], row.line.text.as_ref());
                assert!(text[last_end..row.range.start].chars().all(|ch| ch == '\n'));
                assert!(row.line.width() <= px(31.) || row.line.text.chars().count() == 1);
                last_end = row.range.end;
            }
            assert_eq!(last_end, text.len());
            assert_eq!(layout.rows.last().unwrap().range, text.len()..text.len());
            assert_eq!(
                layout
                    .rows
                    .iter()
                    .filter(|row| row.range.is_empty())
                    .count(),
                2
            );
        });
    }

    #[gpui::test]
    fn cache_reuses_unchanged_shifted_and_duplicate_lines(cx: &mut TestAppContext) {
        in_window(cx, |window, _| {
            let mut layout = Layout::default();
            let color = Theme::Dark.color(Token::Text);
            assert!(layout.update("abc\n한글\nabc", px(16.), color, px(80.), window));
            assert_eq!(layout.shapes, 2);
            assert!(Rc::ptr_eq(&layout.rows[0].line, &layout.rows[2].line));
            assert!(!layout.update("abc\n한글\nabc", px(16.), color, px(80.), window));
            assert_eq!(layout.shapes, 2);
            let previous = layout.rows[1].line.clone();
            layout.update("z\nabc\n한글\nabc", px(16.), color, px(80.), window);
            assert_eq!(layout.shapes, 3);
            assert!(Rc::ptr_eq(&previous, &layout.rows[2].line));
            layout.width = px(12.); // The owner's measurement may update this first.
            layout.update("z\nabc\n한글\nabc", px(16.), color, px(12.), window);
            assert_eq!(layout.shapes, 3);
            assert!(layout.rows.len() > 4);
            layout.update("z\nabc\n한글\nabc", px(24.), color, px(12.), window);
            assert_eq!(layout.shapes, 6);
        });
    }

    #[gpui::test]
    fn empty_lines_share_one_shape_and_zero_width_defers_wrapping(cx: &mut TestAppContext) {
        in_window(cx, |window, _| {
            let mut layout = Layout::default();
            let color = Theme::Dark.color(Token::Text);
            layout.update(&"\n".repeat(1024), px(16.), color, px(80.), window);
            assert_eq!(layout.shapes, 1);
            assert_eq!(layout.lines.len(), 1);
            assert_eq!(layout.rows.len(), 1025);
            assert!(Rc::ptr_eq(&layout.rows[0].line, &layout.rows[1024].line));
            let text = "한글".repeat(1024);
            layout.update(&text, px(16.), color, px(0.), window);
            assert_eq!(layout.rows.len(), 1);
            let shapes = layout.shapes;
            layout.update(&text, px(16.), color, px(80.), window);
            assert_eq!(layout.shapes, shapes);
            assert!(layout.rows.len() > 1);
        });
    }
}
