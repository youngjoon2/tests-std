// GPUI Element, measured-layout and shaped-line API usage adapted from
// https://github.com/zed-industries/zed, commit
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/elements/text.rs, crates/gpui/src/text_system/line.rs and
// crates/gpui/src/window.rs (Apache-2.0). See ../NOTICE.md.
// The prefix boundary policy and elision algorithm below are original.

use crate::{
    UiStyle,
    metrics::{CODE_FONT_FAMILY, FONT_FAMILY},
    theme::Token,
};
use gpui::{
    App, AvailableSpace, Bounds, ContentMask, Element, ElementId, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayoutId, Pixels, ShapedLine, SharedString, Style, TextAlign,
    TextRun, Window, font, px, size,
};

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum LabelRole {
    Body,
    Secondary,
    Heading,
    TableHeading {
        style: crate::table::TableHeaderStyle,
        right_aligned: bool,
    },
    Code,
}

impl LabelRole {
    pub(crate) fn size(self, style: UiStyle) -> Pixels {
        px(match self {
            Self::Body
            | Self::TableHeading {
                style: crate::table::TableHeaderStyle::Data,
                ..
            } => style.metrics.body_size(),
            Self::TableHeading {
                style: crate::table::TableHeaderStyle::Readings,
                ..
            } => style.metrics.secondary_size(),
            Self::Secondary | Self::Heading => style.metrics.secondary_size(),
            Self::Code => style.metrics.content_font_size(),
        })
    }
    pub(crate) fn family(self) -> &'static str {
        if self == Self::Code {
            CODE_FONT_FAMILY
        } else {
            FONT_FAMILY
        }
    }
}

/// A single measured text line. The parent supplies the tooltip with the original
/// text. A hard line break elides the rest, rather than passing it to shape_line.
pub(crate) fn elided_text(
    text: SharedString,
    style: UiStyle,
    role: LabelRole,
    color: Token,
) -> impl IntoElement {
    ElidedText {
        text,
        style,
        role,
        color,
    }
}

struct ElidedText {
    text: SharedString,
    style: UiStyle,
    role: LabelRole,
    color: Token,
}

struct TextLayout {
    full_line: ShapedLine,
    multiline: bool,
    font_size: Pixels,
    line_height: Pixels,
    color: Hsla,
}

impl IntoElement for ElidedText {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}

impl ElidedText {
    fn shape(
        &self,
        text: SharedString,
        font_size: Pixels,
        color: Hsla,
        window: &Window,
    ) -> ShapedLine {
        let mut face = font(self.role.family());
        face.weight = match self.role {
            LabelRole::Heading
            | LabelRole::TableHeading {
                style: crate::table::TableHeaderStyle::Data,
                ..
            } => gpui::FontWeight::SEMIBOLD,
            LabelRole::TableHeading { .. } => gpui::FontWeight::MEDIUM,
            _ => face.weight,
        };
        let run = TextRun {
            len: text.len(),
            font: face,
            color,
            ..TextRun::default()
        };
        let mut line = window
            .text_system()
            .shape_line(text, font_size, &[run], None);
        if self.role == LabelRole::Heading {
            track_heading(&mut line, font_size * 0.06);
        }
        line
    }
}

/// Move shaped clusters in visual order. Kerning, fallback fonts, ligatures and
/// marks inside a cluster keep the glyph positions supplied by the platform.
fn track_heading(line: &mut ShapedLine, spacing: Pixels) {
    let starts: Vec<_> = cluster_starts(&line.text).collect();
    if starts.len() < 2 {
        return;
    }
    let mut runs = line.runs.clone();
    let mut prior = None;
    let mut extra = px(0.);
    for glyph in runs.iter_mut().flat_map(|run| &mut run.glyphs) {
        let cluster = starts.partition_point(|index| *index <= glyph.index);
        if prior.is_some_and(|last| last != cluster) {
            extra += spacing;
        }
        glyph.position.x += extra;
        prior = Some(cluster);
    }
    **line = std::sync::Arc::new(gpui::LineLayout {
        font_size: line.font_size,
        width: line.width() + extra,
        ascent: line.ascent,
        descent: line.descent,
        len: line.len(),
        runs,
    });
}

impl Element for ElidedText {
    type RequestLayoutState = TextLayout;
    type PrepaintState = ShapedLine;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, TextLayout) {
        let font_size = self.role.size(self.style);
        // A fixed one-em line box avoids inheriting GPUI's phi line-height.
        let line_height = font_size;
        let color = self.style.theme.color(self.color);
        let line_break = self.text.find(['\r', '\n']);
        let first_line = match line_break {
            Some(end) => SharedString::from(self.text[..end].to_owned()),
            None => self.text.clone(),
        };
        let full_line = self.shape(first_line, font_size, color, window);
        let natural_width = if line_break.is_some() {
            full_line.width() + self.shape("…".into(), font_size, color, window).width()
        } else {
            full_line.width()
        };
        let layout_id = window.request_measured_layout(
            Style {
                min_size: size(px(0.).into(), px(0.).into()),
                flex_grow: 1.,
                flex_shrink: 1.,
                ..Style::default()
            },
            move |known, available, _, _| {
                let width = known.width.unwrap_or(match available.width {
                    AvailableSpace::Definite(width) => width.min(natural_width),
                    AvailableSpace::MinContent => px(0.),
                    AvailableSpace::MaxContent => natural_width,
                });
                size(width.max(px(0.)), line_height)
            },
        );
        (
            layout_id,
            TextLayout {
                full_line,
                multiline: line_break.is_some(),
                font_size,
                line_height,
                color,
            },
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut TextLayout,
        window: &mut Window,
        _: &mut App,
    ) -> ShapedLine {
        let width = bounds.size.width.max(px(0.));
        if !layout.multiline && layout.full_line.width() <= width {
            return layout.full_line.clone();
        }
        let ellipsis = self.shape("…".into(), layout.font_size, layout.color, window);
        if ellipsis.width() > width {
            // There is no room even for an intact ellipsis. The full tooltip
            // remains available on the surrounding label.
            return self.shape("".into(), layout.font_size, layout.color, window);
        }
        let raw_index = layout
            .full_line
            .index_for_x(width - ellipsis.width())
            .unwrap_or(layout.full_line.text.len());
        let mut end = safe_prefix_index(&layout.full_line.text, raw_index);
        loop {
            let text = format!("{}…", &layout.full_line.text[..end]);
            let candidate = self.shape(text.into(), layout.font_size, layout.color, window);
            // Re-shaping the prefix may change kerning. Fit the final shaped
            // line, not a sum of individually measured character advances.
            if candidate.width() <= width || end == 0 {
                return candidate;
            }
            end = safe_prefix_index(&layout.full_line.text, end - 1);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut TextLayout,
        line: &mut ShapedLine,
        window: &mut Window,
        cx: &mut App,
    ) {
        // The measured element fills its cell. Align the shaped glyphs, whose width can be
        // much smaller than the layout box (notably the "#" above a column of numbers).
        let mut origin = bounds.origin;
        if matches!(
            self.role,
            LabelRole::TableHeading {
                right_aligned: true,
                ..
            }
        ) {
            origin.x = bounds.right() - line.width();
        }
        #[cfg(test)]
        PAINTED_LABELS.with(|records| {
            records.borrow_mut().push(LabelPaintRecord {
                source: self.text.clone(),
                painted: line.text.clone(),
                bounds,
                text_right: origin.x + line.width(),
                font_size: layout.font_size,
                line_height: layout.line_height,
                color: layout.color,
            })
        });
        let result = window.with_content_mask(Some(ContentMask { bounds }), |window| {
            line.paint(
                origin,
                layout.line_height,
                TextAlign::Left,
                None,
                window,
                cx,
            )
        });
        if let Err(error) = result {
            // Like GPUI's text element, preserve glyph backend failures. Do not
            // format or write diagnostics on the painting thread (PF-1/PF-3).
            cx.background_executor()
                .spawn(async move {
                    eprintln!("hbs_ui label paint failed: {error:#}");
                })
                .detach();
        }
    }
}

#[derive(Clone, Copy)]
enum Hangul {
    L,
    V,
    T,
    Lv,
    Lvt,
    Other,
}

fn hangul(character: char) -> Hangul {
    match character {
        '\u{1100}'..='\u{115f}' | '\u{a960}'..='\u{a97c}' => Hangul::L,
        '\u{1160}'..='\u{11a7}' | '\u{d7b0}'..='\u{d7c6}' => Hangul::V,
        '\u{11a8}'..='\u{11ff}' | '\u{d7cb}'..='\u{d7fb}' => Hangul::T,
        '\u{ac00}'..='\u{d7a3}' => {
            if (u32::from(character) - 44032).is_multiple_of(28) {
                Hangul::Lv
            } else {
                Hangul::Lvt
            }
        }
        _ => Hangul::Other,
    }
}

fn joins(previous: char, current: char) -> bool {
    let hangul_join = matches!(
        (hangul(previous), hangul(current)),
        (Hangul::L, Hangul::L | Hangul::V | Hangul::Lv | Hangul::Lvt)
            | (Hangul::Lv | Hangul::V, Hangul::V | Hangul::T)
            | (Hangul::Lvt | Hangul::T, Hangul::T)
    );
    // These explicit extra ranges cover common combining accents, variation
    // selectors and joiner sequences. This is not a full UAX #29 segmenter.
    hangul_join
        || previous == '\u{200d}'
        || current == '\u{200d}'
        || matches!(current,
            '\u{0300}'..='\u{036f}' | '\u{1ab0}'..='\u{1aff}'
            | '\u{1dc0}'..='\u{1dff}' | '\u{20d0}'..='\u{20ff}'
            | '\u{fe20}'..='\u{fe2f}' | '\u{fe00}'..='\u{fe0f}'
            | '\u{e0100}'..='\u{e01ef}' | '\u{1f3fb}'..='\u{1f3ff}')
}

fn cluster_starts(text: &str) -> impl Iterator<Item = usize> + '_ {
    let mut previous = None;
    text.char_indices().filter_map(move |(index, character)| {
        let boundary = previous.is_none_or(|last| !joins(last, character));
        previous = Some(character);
        boundary.then_some(index)
    })
}

/// Greatest supported cluster boundary not after a requested UTF-8 byte index.
fn safe_prefix_index(text: &str, maximum: usize) -> usize {
    if maximum >= text.len() {
        return text.len();
    }
    cluster_starts(text)
        .take_while(|index| *index <= maximum)
        .last()
        .unwrap_or(0)
}

#[cfg(test)]
#[derive(Clone, Debug)]
pub(crate) struct LabelPaintRecord {
    pub source: SharedString,
    pub painted: SharedString,
    pub bounds: Bounds<Pixels>,
    pub text_right: Pixels,
    pub font_size: Pixels,
    pub line_height: Pixels,
    pub color: Hsla,
}

#[cfg(test)]
thread_local! {
    static PAINTED_LABELS: std::cell::RefCell<Vec<LabelPaintRecord>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(test)]
pub(crate) fn take_painted_labels() -> Vec<LabelPaintRecord> {
    PAINTED_LABELS.with(|records| std::mem::take(&mut *records.borrow_mut()))
}

#[cfg(test)]
mod tests {
    use super::safe_prefix_index;

    #[gpui::test]
    fn heading_tracking_preserves_the_shaped_glyphs_inside_korean_and_combining_clusters(
        cx: &mut gpui::TestAppContext,
    ) {
        use super::*;
        use gpui::AppContext as _;
        let window = cx.add_empty_window();
        window.update(|window, cx| {
            let style = cx
                .new(|cx| crate::UiAppearance::defaults(window, cx))
                .read(cx)
                .snapshot();
            let text: SharedString = "각e\u{301}가A".into();
            let size = px(18.);
            let color = style.theme.color(Token::TextMuted);
            let mut face = font(FONT_FAMILY);
            face.weight = gpui::FontWeight::SEMIBOLD;
            let native = window.text_system().shape_line(
                text.clone(),
                size,
                &[TextRun {
                    len: text.len(),
                    font: face,
                    color,
                    ..TextRun::default()
                }],
                None,
            );
            let header = ElidedText {
                text: text.clone(),
                style,
                role: LabelRole::Heading,
                color: Token::TextMuted,
            };
            let tracked = header.shape(text, size, color, window);
            assert_eq!(tracked.text, native.text);
            assert_eq!(tracked.runs.len(), native.runs.len());
            assert!((tracked.width() - native.width() - size * 0.18).abs() < px(0.001));
            for (run, reference) in tracked.runs.iter().zip(&native.runs) {
                assert_eq!(run.font_id, reference.font_id);
                assert_eq!(run.glyphs.len(), reference.glyphs.len());
                for (glyph, old) in run.glyphs.iter().zip(&reference.glyphs) {
                    // Independently counted UTF-8 boundaries: 3 jamo, e + accent, 가, A.
                    let inserted = [9, 12, 15]
                        .into_iter()
                        .filter(|start| old.index >= *start)
                        .count();
                    assert_eq!(
                        (glyph.id, glyph.index, glyph.position.y),
                        (old.id, old.index, old.position.y)
                    );
                    assert!(
                        (glyph.position.x - old.position.x - size * (0.06 * inserted as f32)).abs()
                            < px(0.001)
                    );
                }
            }
        });
    }

    #[test]
    fn every_byte_cut_preserves_nfc_nfd_and_common_combining_sequences() {
        let cases = [
            (
                "가나다 English",
                vec![0, 3, 6, 9, 10, 11, 12, 13, 14, 15, 16, 17],
            ),
            (
                "각나 English",
                vec![0, 9, 15, 16, 17, 18, 19, 20, 21, 22, 23],
            ),
            ("각A", vec![0, 6, 7]),
            ("e\u{301}A", vec![0, 3, 4]),
            ("👩\u{200d}💻A", vec![0, 11, 12]),
        ];
        for (text, boundaries) in cases {
            assert_eq!(boundaries.last(), Some(&text.len()));
            for byte in 0..=text.len() {
                let boundary = safe_prefix_index(text, byte);
                assert!(
                    boundaries.contains(&boundary),
                    "{text:?}, {byte} -> {boundary}"
                );
                assert!(boundary <= byte);
                assert!(text.is_char_boundary(boundary));
                assert_eq!(
                    boundary,
                    *boundaries
                        .iter()
                        .filter(|&&candidate| candidate <= byte)
                        .max()
                        .unwrap_or(&0)
                );
            }
        }
    }
}
