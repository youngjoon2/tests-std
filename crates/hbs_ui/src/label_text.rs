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
use std::sync::Arc;

pub(crate) enum LabelInk {
    Plain,
    Syntax(Arc<[crate::editor::TokenSpan]>),
    MutedPrefix(usize),
}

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
    elided_text_with_ink(text, style, role, color, LabelInk::Plain, None)
}

pub(crate) fn elided_text_with_ink(
    text: SharedString,
    style: UiStyle,
    role: LabelRole,
    color: Token,
    ink: LabelInk,
    weight: Option<gpui::FontWeight>,
) -> impl IntoElement {
    ElidedText {
        text,
        style,
        role,
        color,
        ink,
        weight,
    }
}

struct ElidedText {
    text: SharedString,
    style: UiStyle,
    role: LabelRole,
    color: Token,
    ink: LabelInk,
    weight: Option<gpui::FontWeight>,
}

struct TextLayout {
    full_line: LabelLine,
    multiline: bool,
    font_size: Pixels,
    line_height: Pixels,
    color: Hsla,
}

#[derive(Clone)]
struct LabelLine {
    shaped: ShapedLine,
    #[cfg(test)]
    colors: Vec<(usize, Hsla)>,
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
        prefix: usize,
        font_size: Pixels,
        color: Hsla,
        window: &Window,
    ) -> LabelLine {
        let mut face = font(self.role.family());
        face.weight = self.weight.unwrap_or(match self.role {
            LabelRole::Heading
            | LabelRole::TableHeading {
                style: crate::table::TableHeaderStyle::Data,
                ..
            } => gpui::FontWeight::SEMIBOLD,
            LabelRole::TableHeading { .. } => gpui::FontWeight::MEDIUM,
            _ => face.weight,
        });
        let run = TextRun {
            len: text.len(),
            font: face,
            color,
            ..TextRun::default()
        };
        // Keep a plain label on the single-run path. Ranges are always in the
        // original text, even when the displayed line ends in a synthetic ellipsis.
        let mut colored = Vec::new();
        let mut consumed = 0;
        let mut add = |start: usize, end: usize, token: Token| {
            if start >= end || start < consumed {
                return;
            }
            if consumed < start {
                colored.push(TextRun {
                    len: start - consumed,
                    ..run.clone()
                });
            }
            colored.push(TextRun {
                len: end - start,
                color: self.style.theme.color(token),
                ..run.clone()
            });
            consumed = end;
        };
        match &self.ink {
            LabelInk::Plain => {}
            LabelInk::MutedPrefix(bytes) => {
                add(
                    0,
                    self.text.floor_char_boundary((*bytes).min(prefix)),
                    Token::TextMuted,
                );
            }
            LabelInk::Syntax(spans) => {
                for span in spans.iter().take_while(|span| span.range.start < prefix) {
                    if self.text.get(span.range.clone()).is_some() {
                        add(
                            span.range.start,
                            span.range.end.min(prefix),
                            span.kind.theme_token(),
                        );
                    }
                }
            }
        }
        if !colored.is_empty() && consumed < text.len() {
            colored.push(TextRun {
                len: text.len() - consumed,
                ..run.clone()
            });
        }
        let runs = if colored.is_empty() {
            std::slice::from_ref(&run)
        } else {
            &colored
        };
        let mut line = window.text_system().shape_line(text, font_size, runs, None);
        if self.role == LabelRole::Heading {
            track_heading(&mut line, font_size * 0.06);
        }
        LabelLine {
            shaped: line,
            #[cfg(test)]
            colors: runs.iter().map(|run| (run.len, run.color)).collect(),
        }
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
    type PrepaintState = LabelLine;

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
        let prefix = first_line.len();
        let full_line = self.shape(first_line, prefix, font_size, color, window);
        let natural_width = if line_break.is_some() {
            full_line.shaped.width()
                + self
                    .shape("…".into(), 0, font_size, color, window)
                    .shaped
                    .width()
        } else {
            full_line.shaped.width()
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
    ) -> LabelLine {
        let width = bounds.size.width.max(px(0.));
        let full = &layout.full_line.shaped;
        if !layout.multiline && full.width() <= width {
            return layout.full_line.clone();
        }
        let ellipsis = self.shape("…".into(), 0, layout.font_size, layout.color, window);
        if ellipsis.shaped.width() > width {
            // There is no room even for an intact ellipsis. The full tooltip
            // remains available on the surrounding label.
            return self.shape("".into(), 0, layout.font_size, layout.color, window);
        }
        let raw_index = full
            .index_for_x(width - ellipsis.shaped.width())
            .unwrap_or(full.text.len());
        let mut end = safe_prefix_index(&full.text, raw_index);
        loop {
            let text = format!("{}…", &full.text[..end]);
            let candidate = self.shape(text.into(), end, layout.font_size, layout.color, window);
            // Re-shaping the prefix may change kerning. Fit the final shaped
            // line, not a sum of individually measured character advances.
            if candidate.shaped.width() <= width || end == 0 {
                return candidate;
            }
            end = safe_prefix_index(&full.text, end - 1);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut TextLayout,
        line: &mut LabelLine,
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
            origin.x = bounds.right() - line.shaped.width();
        }
        #[cfg(test)]
        PAINTED_LABELS.with(|records| {
            records.borrow_mut().push(LabelPaintRecord {
                source: self.text.clone(),
                painted: line.shaped.text.clone(),
                bounds,
                text_right: origin.x + line.shaped.width(),
                font_size: layout.font_size,
                line_height: layout.line_height,
                color: layout.color,
                family: self.role.family(),
                font_id: line.shaped.runs.first().map(|run| run.font_id),
                runs: line.colors.clone(),
            })
        });
        let result = window.with_content_mask(Some(ContentMask { bounds }), |window| {
            line.shaped.paint(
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
    pub family: &'static str,
    pub font_id: Option<gpui::FontId>,
    pub runs: Vec<(usize, Hsla)>,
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
    fn truncated_body_labels_paint_the_requested_weight_at_full_and_elided_widths(
        cx: &mut gpui::TestAppContext,
    ) {
        use super::*;
        use crate::{TruncatedLabel, UiAppearance};
        use gpui::{Context, Entity, FontWeight, Render, div, prelude::*};

        struct Labels(Entity<UiAppearance>);
        impl Render for Labels {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().flex().flex_col().children([
                    TruncatedLabel::new("regular", "Marker in RAM", self.0.clone()),
                    TruncatedLabel::new("block", "Boot banner and current", self.0.clone())
                        .font_weight(FontWeight::SEMIBOLD),
                ])
            }
        }
        let native = gpui_platform::current_platform(false).text_system();
        let mut app =
            gpui::TestAppContext::build_with_text_system(cx.dispatcher.clone(), None, native);
        let (labels, window) = app.add_window_view(|w, cx| {
            crate::install_fonts(cx).unwrap();
            Labels(cx.new(|cx| UiAppearance::defaults(w, cx)))
        });
        let style = window.update(|_, cx| labels.read(cx).0.read(cx).snapshot());
        for (width, elided) in [(300., false), (48., true)] {
            window.simulate_resize(size(px(width), px(100.)));
            take_painted_labels();
            window.update(|w, cx| w.draw(cx).clear(cx));
            let records = take_painted_labels();
            for (name, weight) in [
                ("Marker in RAM", FontWeight::NORMAL),
                ("Boot banner and current", FontWeight::SEMIBOLD),
            ] {
                let label = records.iter().find(|r| r.source.as_ref() == name).unwrap();
                assert_eq!(label.font_size, px(style.metrics.body_size()));
                assert_eq!(label.painted.ends_with('…'), elided);
                window.update(|_, cx| {
                    let face = cx
                        .text_system()
                        .get_font_for_id(label.font_id.unwrap())
                        .unwrap();
                    assert_eq!(face.family.as_ref(), FONT_FAMILY);
                    assert_eq!(face.weight, weight);
                });
            }
        }
    }

    #[gpui::test]
    fn syntax_runs_survive_elision_and_a_muted_prefix_keeps_its_body_font(
        cx: &mut gpui::TestAppContext,
    ) {
        use super::*;
        use crate::{
            TruncatedLabel, UiAppearance,
            editor::{TokenKind, TokenSpan},
        };
        use gpui::{Context, Entity, Modifiers, Render, div, prelude::*};
        const CODE: &str = "검사 main.abcdefghijklmnopqrstuvwxyz";
        const NOTE: &str = "근거 probe.state";

        struct Labels {
            appearance: Entity<UiAppearance>,
            spans: Arc<[TokenSpan]>,
        }
        impl Render for Labels {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().w_full().flex().flex_col().children([
                    div().w_full().h(px(24.)).flex().child(
                        TruncatedLabel::new("syntax", CODE, self.appearance.clone())
                            .syntax(self.spans.clone()),
                    ),
                    div().w_full().h(px(24.)).flex().child(
                        TruncatedLabel::new("evidence", NOTE, self.appearance.clone())
                            .muted_prefix("근거".len()),
                    ),
                ])
            }
        }
        let (labels, window) = cx.add_window_view(|w, cx| Labels {
            appearance: cx.new(|cx| UiAppearance::defaults(w, cx)),
            spans: [
                (0..1, TokenKind::Literal), // inside the first Korean syllable
                (0..6, TokenKind::Keyword),
                (7..7, TokenKind::Text),
                (7..11, TokenKind::Name),
                (12..usize::MAX, TokenKind::Comment),
                (12..CODE.len(), TokenKind::Command),
            ]
            .map(|(range, kind)| TokenSpan { range, kind })
            .into(),
        });
        let style = window.update(|_, cx| labels.read(cx).appearance.read(cx).snapshot());
        let neutral = style.theme.color(Token::Text);
        for (width, elided) in [(440., false), (125., true)] {
            window.simulate_resize(size(px(width), px(150.)));
            take_painted_labels();
            window.update(|w, cx| w.draw(cx).clear(cx));
            let records = take_painted_labels();
            let code = records.iter().find(|r| r.source.as_ref() == CODE).unwrap();
            let note = records.iter().find(|r| r.source.as_ref() == NOTE).unwrap();
            assert_eq!(code.family, CODE_FONT_FAMILY);
            assert_eq!(code.font_size, px(style.metrics.content_font_size()));
            assert_eq!(note.family, FONT_FAMILY);
            assert_eq!(note.font_size, px(style.metrics.body_size()));
            assert_eq!(note.painted.as_ref(), NOTE);
            assert_eq!(
                note.runs,
                [
                    (6, style.theme.color(Token::TextMuted)),
                    (NOTE.len() - 6, neutral),
                ]
            );
            let prefix = code.painted.strip_suffix('…');
            assert_eq!(prefix.is_some(), elided);
            let visible = prefix.unwrap_or(&code.painted);
            assert!(visible.len() > 12 && CODE.starts_with(visible));
            let mut expected = vec![
                (6, style.theme.color(Token::SyntaxKeyword)),
                (1, neutral),
                (4, style.theme.color(Token::SyntaxVariable)),
                (1, neutral),
                (visible.len() - 12, style.theme.color(Token::SyntaxFunction)),
            ];
            if elided {
                expected.push(('…'.len_utf8(), neutral));
            } else {
                assert_eq!(visible, CODE);
            }
            assert_eq!(code.runs, expected);
            if elided {
                crate::tooltip::take_rendered_tooltips();
                window.simulate_mouse_move(code.bounds.center(), None, Modifiers::none());
                window.update(|w, cx| w.draw(cx).clear(cx));
                window
                    .executor()
                    .advance_clock(std::time::Duration::from_secs(1));
                window.update(|w, cx| w.draw(cx).clear(cx));
                assert!(
                    crate::tooltip::take_rendered_tooltips()
                        .iter()
                        .any(|t| t.as_ref() == CODE)
                );
            }
        }
    }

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
                ink: LabelInk::Plain,
                weight: None,
            };
            let bytes = text.len();
            let tracked = header.shape(text, bytes, size, color, window).shaped;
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
