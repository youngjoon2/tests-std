// Element, canvas, hitbox, content-mask and input-handler API patterns adapted from
// https://github.com/zed-industries/zed, e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/{element.rs,elements/div.rs,elements/canvas.rs,window.rs} and
// crates/gpui/examples/input.rs (Apache-2.0), as in ../text_area.rs. See ../../NOTICE.md.
//! Drawing the document editor (`hbs_ui.md` 46.11, 46.12): the find bar, the gutter and the
//! rows of the viewport. Only the rows of the viewport are shaped and painted; shaping happens
//! in prepaint when the source, the composition, the appearance, the viewport or the token
//! colours of a row changed, never in `render`. The frame record is written in prepaint from
//! what is painted. Contract 28 (`hbs_ui.md` 28.3, 28.4): the token spans and mark segments of
//! the painted rows colour the text and underline it; the menu and the mark strip, drawn after
//! this element, add their part of the record; a frame whose text viewport has no width or
//! height records that nothing was painted.
use super::{
    DecorationsFrame, DocumentEditor, EDITOR_GUTTER_MIN_DIGITS, EDITOR_HSCROLL_MARGIN_COLUMNS,
    EDITOR_SCROLL_MARGIN_ROWS, EditorAction, EditorFrame, EditorGuideFrame, EditorMarkFrame,
    EditorMatchFrame, EditorRowFrame, FIND_CASE_TOOLTIP, FIND_CLOSE_TOOLTIP, FIND_NEXT_TOOLTIP,
    FIND_NO_MATCH, FIND_PREVIOUS_TOOLTIP, FIND_SEARCHING, FIND_UNAVAILABLE_NO_MATCH,
    FIND_UNAVAILABLE_NO_QUERY, FIND_UNAVAILABLE_SEARCHING, FindStatus, REPLACE_ALL_BUTTON,
    REPLACE_BUTTON, Reveal, find_count_text, layout::RowLayout, menu_view, strip, text,
};
use crate::debug_display::GutterMark;
use crate::{
    Tooltip, UiPhrase, UiStyle, icons::Icon, input_focus, metrics::CODE_FONT_FAMILY, painted_text,
    theme::Theme, theme::Token,
};
use gpui::{
    App, Bounds, ContentMask, Context, CursorStyle, DispatchPhase, Element, ElementId,
    ElementInputHandler, Entity, GlobalElementId, Hsla, InspectorElementId, IntoElement, LayoutId,
    MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, Point, ShapedLine, SharedString, Size,
    Style, TextAlign, TextRun, Window, canvas, div, fill, font, point, prelude::*, px, relative,
    size,
};
use std::ops::Range;

/// The content font's measures, made again after a change of appearance.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Metrics {
    pub font_size: Pixels,
    pub ui: crate::metrics::UiMetrics,
    pub theme: Theme,
    pub row_height: Pixels,
    pub space: Pixels,
    pub digit: Pixels,
    pub tab: Pixels,
    pub padding: Pixels,
    pub foreground: Hsla,
    pub muted: Hsla,
}

/// A row of the last paint, with its layout and its shaped number.
pub(super) struct CachedRow {
    pub row: usize,
    /// The composing buffer text the row was made from, `None` for the source row.
    pub composing: Option<String>,
    /// Contract 28: the token colours the row was shaped with, in offsets of its drawn text.
    colors: Vec<(Range<usize>, Hsla)>,
    pub layout: RowLayout,
    number: Option<(Token, ShapedLine)>,
}

/// What the widget keeps from its last paint.
#[derive(Default)]
pub(super) struct View {
    pub metrics: Option<Metrics>,
    /// The rows of the viewport, ascending.
    pub rows: Vec<CachedRow>,
    /// The generation the rows were made for.
    generation: Option<u64>,
    /// The widest right edge shaped since the last `Reset` or change of appearance (46.12).
    pub content_right: Pixels,
    /// Whether the last paint recorded geometry: `false` before the first paint and after a
    /// frame whose text viewport had no width or height (contract 28, 28.4).
    pub painted: bool,
    /// Contract 28: the caret bounds `render` attached the menu at, from the paint before.
    pub menu_attach: Option<Bounds<Pixels>>,
    pub viewport: Option<Bounds<Pixels>>,
    pub text: Option<Bounds<Pixels>>,
    /// Window position of x 0 in row 0.
    pub origin: Point<Pixels>,
    root: Option<Bounds<Pixels>>,
    bar: Option<Bounds<Pixels>>,
    /// The caret and origin the input method was last told about.
    ime_geometry: Option<(Option<Bounds<Pixels>>, Point<Pixels>)>,
    /// The size the content element was laid out with in the frame being drawn.
    laid_out: Size<Pixels>,
}

impl View {
    pub fn cached(&self, row: usize) -> Option<&CachedRow> {
        self.rows
            .binary_search_by_key(&row, |cached| cached.row)
            .ok()
            .map(|index| &self.rows[index])
    }

    /// The number of whole rows in the viewport, at least one (A1.5).
    pub fn page_rows(&self) -> usize {
        match (self.text, self.metrics) {
            (Some(text), Some(metrics)) => {
                ((text.size.height / metrics.row_height).floor() as usize).max(1)
            }
            _ => 1,
        }
    }
}

/// The run marker of a `test` line (package UXR-TEST, `ux.md` 4.8 「실행 표지」): an outlined
/// triangle, apart from the filled `▶` of the position.
const RUN_MARKER_GLYPH: &str = "\u{25B7}";

/// The digits the gutter reserves (46.12).
fn gutter_digits(rows: usize) -> usize {
    (rows.max(1).ilog10() as usize + 1).max(EDITOR_GUTTER_MIN_DIGITS)
}

/// What the paint step draws, prepared in prepaint.
pub(super) struct Painting {
    viewport: Bounds<Pixels>,
    gutter: Bounds<Pixels>,
    text: Bounds<Pixels>,
    rows: Vec<PaintRow>,
    matches: Vec<(Bounds<Pixels>, bool)>,
    /// The indent guides, each active or not (package UXR-NAV).
    guides: Vec<(Bounds<Pixels>, bool)>,
    /// Contract 28: the underlines of the mark segments, with their colour.
    marks: Vec<(Bounds<Pixels>, Hsla)>,
    selection: Vec<Bounds<Pixels>>,
    composition: Vec<Bounds<Pixels>>,
    caret: Option<Bounds<Pixels>>,
    row_height: Pixels,
    number_gap: Pixels,
    hovered: Option<usize>,
    total_rows: usize,
    origin: Point<Pixels>,
}

struct PaintRow {
    top: Pixels,
    active: bool,
    number: ShapedLine,
    marks: [Option<(Pixels, ShapedLine)>; 2],
    /// The run marker of a `test` line (package UXR-TEST), in the gutter's first column.
    run: Option<(Pixels, ShapedLine)>,
    segments: Vec<(Pixels, ShapedLine)>,
}

impl DocumentEditor {
    // Keep a full UI rem between the last digit and the source, including at other zoom levels.
    fn gutter_width(&self, measures: &Metrics, rows: usize) -> Pixels {
        let number_gap = measures.ui.scaled_px(14.);
        let minimum = measures.ui.scaled_px(56.);
        let numbers = measures.digit * gutter_digits(rows) as f32 + number_gap;
        let marks = if self.debug_position.is_some() {
            2
        } else if self.breakpoints.is_empty() {
            0
        } else {
            1
        } + usize::from(!self.run_marks.is_empty());
        let numbered_marks = measures.padding
            + measures.ui.scaled_px(9.) * marks as f32
            + measures.digit * (rows.max(1).ilog10() + 1) as f32
            + number_gap;
        if marks == 0 {
            minimum.max(numbers)
        } else {
            minimum.max(numbers).max(numbered_marks)
        }
    }
}

/// The gutter and the text viewport of a viewport.
fn areas(viewport: Bounds<Pixels>, gutter_width: Pixels) -> (Bounds<Pixels>, Bounds<Pixels>) {
    let gutter = Bounds::new(
        viewport.origin,
        size(gutter_width.min(viewport.size.width), viewport.size.height),
    );
    let text = Bounds::from_corners(
        point(gutter.right(), viewport.top()),
        point(viewport.right().max(gutter.right()), viewport.bottom()),
    );
    (gutter, text)
}

impl DocumentEditor {
    /// Shapes the rows of the viewport, applies a requested reveal and records the frame.
    fn prepare(
        &mut self,
        viewport: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Painting {
        let metrics = self.metrics(window, cx);
        let source = self.source.clone();
        let source = source.as_ref();
        let rows = text::total_rows(source);
        let rh = metrics.row_height;
        let gutter_width = self.gutter_width(&metrics, rows);
        let (gutter, text_bounds) = areas(viewport, gutter_width);
        if self.view.generation != Some(self.generation) {
            self.view.rows.clear();
            self.view.generation = Some(self.generation);
        }
        let offset = self.scroll.offset();
        let mut scroll = point(-offset.x, -offset.y);
        let max_y = rh * rows.saturating_sub(1) as f32;
        let margin = |extra: usize| metrics.space * extra as f32;
        if let Some(Reveal::Top(row)) = self.reveal {
            self.reveal = None;
            scroll.y = rh * row as f32;
        } else if let Some(reveal) = self.reveal.take() {
            let margins = reveal != Reveal::Pointer;
            let points: Vec<(usize, usize)> = match &reveal {
                Reveal::Top(_) => Vec::new(),
                Reveal::Caret | Reveal::Pointer => vec![self.caret_point()],
                Reveal::Range(range) => [range.end, range.start]
                    .into_iter()
                    .filter_map(|offset| {
                        let row = text::row_of(source, offset);
                        Some((row, self.display_offset(row, offset)?))
                    })
                    .collect(),
            };
            let visible = ((text_bounds.size.height / rh).floor() as usize).max(1);
            let rows_margin = if margins {
                EDITOR_SCROLL_MARGIN_ROWS.min(visible.saturating_sub(1) / 2)
            } else {
                0
            };
            for &(row, _) in &points {
                let top = rh * row.saturating_sub(rows_margin) as f32;
                let bottom = rh * (row + rows_margin + 1) as f32 - text_bounds.size.height;
                scroll.y = scroll.y.max(bottom).min(top);
            }
            let columns = if margins {
                margin(EDITOR_HSCROLL_MARGIN_COLUMNS)
                    .min(px(0.).max((text_bounds.size.width - px(1.)) / 2.))
            } else {
                px(0.)
            };
            for &(row, local) in &points {
                let cached = self.cached_row(row, &metrics, window);
                let x = cached.layout.x_for(local);
                let width = cached.layout.width;
                self.view.content_right = self.view.content_right.max(width);
                scroll.x = scroll
                    .x
                    .max(x + columns - text_bounds.size.width)
                    .min(x - columns);
            }
        }
        let content_width = self.view.content_right + margin(EDITOR_HSCROLL_MARGIN_COLUMNS);
        let max_x = px(0.).max(gutter_width + content_width - viewport.size.width);
        scroll.y = scroll.y.clamp(px(0.), max_y);
        scroll.x = scroll.x.clamp(px(0.), max_x);
        let first = ((scroll.y / rh).floor().max(0.) as usize).min(rows.saturating_sub(1));
        let end = (((scroll.y + text_bounds.size.height) / rh).ceil().max(0.) as usize)
            .clamp(first + 1, rows.max(1));
        // Contract 28: the token spans and mark segments of the painted rows, mapped through
        // the edits since the owner set them (28.3, 28.5).
        let last = end.min(rows).saturating_sub(1);
        let painted = text::row_start(source, first)
            ..text::row_end(source, last) + text::row_ending(source, last).len();
        let found = self
            .held
            .as_ref()
            .map(|held| held.find(painted.clone()))
            .unwrap_or_default();
        let tokens: Vec<(Range<usize>, Token)> = found
            .tokens
            .iter()
            .flat_map(|span| {
                let token = span.value.theme_token();
                span.pieces.iter().map(move |piece| (piece.clone(), token))
            })
            .filter(|(piece, _)| piece.start < painted.end && piece.end > painted.start)
            .collect();
        let colored: Vec<(Range<usize>, Hsla)> = tokens
            .iter()
            .map(|(piece, token)| (piece.clone(), metrics.theme.color(*token)))
            .collect();
        // Keep only the rows of the viewport; shape the ones that are missing.
        let mut kept: Vec<CachedRow> = std::mem::take(&mut self.view.rows)
            .into_iter()
            .filter(|cached| cached.row >= first && cached.row < end)
            .collect();
        let mut ordered = Vec::with_capacity(end - first);
        for row in first..end.min(rows) {
            let colors = self.row_colors(row, &colored);
            let reusable = kept.iter().position(|cached| {
                cached.row == row
                    && cached.composing.as_deref() == self.composing_text(row)
                    && cached.colors == colors
            });
            let cached = match reusable {
                Some(index) => kept.swap_remove(index),
                None => self.build_row(row, &metrics, colors, window),
            };
            self.view.content_right = self.view.content_right.max(cached.layout.width);
            ordered.push(cached);
        }
        self.view.rows = ordered;
        let content_width = self.view.content_right + margin(EDITOR_HSCROLL_MARGIN_COLUMNS);
        self.scroll.set_offset(point(-scroll.x, -scroll.y));
        let origin = point(text_bounds.left() - scroll.x, text_bounds.top() - scroll.y);
        self.view.origin = origin;
        self.view.viewport = Some(viewport);
        self.view.text = Some(text_bounds);
        // A wider row than the layout knew: lay out again on the next frame.
        if size(gutter_width + content_width, max_y) != self.view.laid_out {
            self.redraw_later(cx);
        }
        // Hover and the active row.
        let mouse = window.mouse_position();
        let hovered = viewport
            .contains(&mouse)
            .then(|| ((mouse.y - origin.y) / rh).floor())
            .filter(|row| *row >= 0.)
            .map(|row| row as usize)
            .filter(|row| *row < rows);
        let active_row = self.caret_point().0;
        let theme = metrics.theme;
        let mut paint_rows = Vec::with_capacity(self.view.rows.len());
        let mut frame_rows = Vec::with_capacity(self.view.rows.len());
        let mut glyphs: [Option<ShapedLine>; GutterMark::Position as usize + 1] =
            Default::default();
        // The run markers take the gutter's first column; the debug columns follow it.
        let run_columns = usize::from(!self.run_marks.is_empty());
        let mark_width = metrics.ui.scaled_px(9.);
        self.run_column = (run_columns == 1)
            .then(|| (gutter.left(), gutter.left() + metrics.padding + mark_width));
        let mut run_glyph: Option<ShapedLine> = None;
        for cached in &mut self.view.rows {
            let row = cached.row;
            let debug_marks = [
                self.breakpoints.get(&row).copied(),
                (self.debug_position == Some(row)).then_some(GutterMark::Position),
            ];
            let marks = std::array::from_fn(|column| {
                debug_marks[column].map(|mark| {
                    let glyph = glyphs[mark as usize].get_or_insert_with(|| {
                        let label = mark.glyph();
                        window.text_system().shape_line(
                            label.into(),
                            metrics.ui.scaled_px(9.),
                            &[TextRun {
                                len: label.len(),
                                font: font(CODE_FONT_FAMILY),
                                color: theme.color(mark.token()),
                                ..Default::default()
                            }],
                            None,
                        )
                    });
                    (
                        gutter.left()
                            + metrics.padding
                            + mark_width * (column + run_columns) as f32,
                        glyph.clone(),
                    )
                })
            });
            let run = self.run_marks.contains(&row).then(|| {
                let glyph = run_glyph.get_or_insert_with(|| {
                    window.text_system().shape_line(
                        RUN_MARKER_GLYPH.into(),
                        mark_width,
                        &[TextRun {
                            len: RUN_MARKER_GLYPH.len(),
                            font: font(CODE_FONT_FAMILY),
                            color: theme.color(Token::Success),
                            ..Default::default()
                        }],
                        None,
                    )
                });
                (gutter.left() + metrics.padding, glyph.clone())
            });
            let active = row == active_row;
            let token = if active {
                Token::EditorActiveLineNumber
            } else if hovered == Some(row) {
                Token::EditorHoverLineNumber
            } else {
                Token::EditorLineNumber
            };
            let number = match &cached.number {
                Some((shaped_token, line)) if *shaped_token == token => line.clone(),
                _ => {
                    let label = (row + 1).to_string();
                    let line = window.text_system().shape_line(
                        label.clone().into(),
                        metrics.font_size,
                        &[TextRun {
                            len: label.len(),
                            font: font(CODE_FONT_FAMILY),
                            color: theme.color(token),
                            ..Default::default()
                        }],
                        None,
                    );
                    cached.number = Some((token, line.clone()));
                    line
                }
            };
            let top = origin.y + rh * row as f32;
            frame_rows.push(EditorRowFrame {
                row,
                bounds: Bounds::new(point(viewport.left(), top), size(viewport.size.width, rh)),
                number: row + 1,
                number_token: token,
                debug_marks,
                active,
            });
            paint_rows.push(PaintRow {
                top,
                active,
                number,
                marks,
                run,
                segments: cached
                    .layout
                    .segments
                    .iter()
                    .map(|segment| (segment.x, segment.line.clone()))
                    .collect(),
            });
        }
        let clip = |bounds: Bounds<Pixels>| -> Option<Bounds<Pixels>> {
            let clipped = bounds.intersect(&text_bounds);
            (clipped.size.width > px(0.) && clipped.size.height > px(0.)).then_some(clipped)
        };
        // The indent guides of the painted rows (package UXR-NAV, `ux.md` 4.6): 1 DIP wide at
        // each multiple of the indent width below the row's indent, the caret's block active.
        let mut guides = Vec::new();
        let mut guide_frames = Vec::new();
        if let (Some(top_row), Some(bottom_row)) = (self.view.rows.first(), self.view.rows.last()) {
            let width = usize::from(self.options.indent_width());
            let row_text = |row: usize| text::row_text(source, row);
            let indents =
                super::guides::row_indents(top_row.row..bottom_row.row + 1, rows, row_text);
            let active = super::guides::active_block(active_row, rows, width, row_text);
            for (index, indent) in indents.iter().enumerate() {
                let row = top_row.row + index;
                let top = origin.y + rh * row as f32;
                for column in super::guides::guide_columns(*indent, width) {
                    let left = origin.x + metrics.space * column as f32;
                    let Some(bounds) = clip(Bounds::new(point(left, top), size(px(1.), rh))) else {
                        continue;
                    };
                    let on = active
                        .as_ref()
                        .is_some_and(|(at, block)| *at == column && block.contains(&row));
                    guides.push((bounds, on));
                    guide_frames.push(EditorGuideFrame {
                        row,
                        column,
                        bounds,
                        active: on,
                    });
                }
            }
        }
        // Selection, composition and matches over the rows of the viewport.
        let (selection, composition, caret) = match &self.composition {
            Some(composing) => {
                let row = text::row_of(source, composing.row_start);
                let buffer = &composing.buffer;
                let selected = buffer.selection();
                let selection = if selected.is_empty() {
                    Vec::new()
                } else {
                    self.local_rects(row, selected, false, &metrics)
                };
                let composition = self.local_rects(row, composing.mark.clone(), false, &metrics);
                let caret = self.caret_rect(row, buffer.caret(), &metrics, text_bounds);
                (selection, composition, caret)
            }
            None => {
                let range = self.selection.range();
                let selection = if range.is_empty() {
                    Vec::new()
                } else {
                    self.source_rects(range, &metrics)
                };
                let head = self.selection.head;
                let row = text::row_of(source, head);
                let caret = self.caret_rect(
                    row,
                    head - text::row_start(source, row),
                    &metrics,
                    text_bounds,
                );
                (selection, Vec::new(), caret)
            }
        };
        let selection: Vec<Bounds<Pixels>> = selection.into_iter().filter_map(clip).collect();
        let composition: Vec<Bounds<Pixels>> = composition.into_iter().filter_map(clip).collect();
        let mut matches = Vec::new();
        let mut match_frames = Vec::new();
        if let (Some(top_row), Some(bottom_row)) = (self.view.rows.first(), self.view.rows.last()) {
            let from = text::row_start(source, top_row.row);
            let to = text::row_end(source, bottom_row.row)
                + text::row_ending(source, bottom_row.row).len();
            let matches_all = &self.find.matches;
            let begin = matches_all.partition_point(|range| range.end <= from);
            for (index, range) in matches_all.iter().enumerate().skip(begin) {
                if range.start >= to.max(from + 1) {
                    break;
                }
                let active = index == self.find.active;
                for bounds in self
                    .source_rects(range.clone(), &metrics)
                    .into_iter()
                    .filter_map(clip)
                {
                    matches.push((bounds, active));
                    match_frames.push(EditorMatchFrame {
                        range: range.clone(),
                        bounds,
                        active,
                    });
                }
            }
        }
        // Contract 28: an underline per mark segment in a painted row (28.4).
        let (stale, present) = match &self.held {
            Some(held) => (held.stale(), true),
            None => (false, false),
        };
        let mut marks = Vec::new();
        let mut mark_frames = Vec::new();
        if let Some(held) = &self.held {
            let all = held.decorations.marks();
            for segment in &found.segments {
                let Some(mark) = all.get(segment.value) else {
                    continue;
                };
                let token = if stale {
                    Token::TextMuted
                } else {
                    mark.style.icon_and_color().1
                };
                for piece in &segment.pieces {
                    let Some(bounds) = self.underline(piece.clone(), &metrics).and_then(clip)
                    else {
                        continue;
                    };
                    marks.push((bounds, theme.color(token)));
                    mark_frames.push(EditorMarkFrame {
                        mark: segment.value,
                        range: piece.clone(),
                        bounds,
                        style: mark.style,
                        stale,
                    });
                }
            }
        }
        self.painted_gutter = Some(self.generation);
        self.frame = EditorFrame {
            bounds: self.view.root,
            gutter: Some(gutter),
            text: Some(text_bounds),
            find_bar: self.view.bar,
            find_status: self.find.status(),
            total_rows: rows,
            // The rows made for this frame: shaped now or kept from the last one.
            constructed: frame_rows.len(),
            rows: frame_rows,
            scroll,
            content_width,
            row_height: rh,
            font_size: metrics.font_size,
            caret,
            selection: selection.clone(),
            composition: composition.clone(),
            matches: match_frames,
            guides: guide_frames,
            focused: false,
            tokens,
            marks: mark_frames,
            decorations: DecorationsFrame {
                present,
                stale,
                visited: found.visited,
            },
            // Written by the menu and the strip when they are drawn after this element.
            menu: None,
            mark_message: None,
        };
        self.view.painted = true;
        // The menu was attached at the caret bounds of the paint before; when this paint
        // moved them, draw once more so that the menu follows (28.6).
        let attach = self
            .menu
            .as_ref()
            .and_then(|shown| self.caret_bounds(shown.anchor));
        if attach != self.view.menu_attach {
            self.redraw_later(cx);
        }
        Painting {
            number_gap: metrics.ui.scaled_px(14.),
            viewport,
            gutter,
            text: text_bounds,
            rows: paint_rows,
            matches,
            guides,
            marks,
            selection,
            composition,
            caret,
            row_height: rh,
            hovered,
            total_rows: rows,
            origin,
        }
    }

    /// The caret as a row and an offset of its drawn text: the head, or the caret inside the
    /// composing string.
    fn caret_point(&self) -> (usize, usize) {
        let source = self.source.as_ref();
        match &self.composition {
            Some(composing) => (
                text::row_of(source, composing.row_start),
                composing.buffer.caret(),
            ),
            None => {
                let row = text::row_of(source, self.selection.head);
                (row, self.selection.head - text::row_start(source, row))
            }
        }
    }

    /// The composing buffer text when `row` is the composing row.
    fn composing_text(&self, row: usize) -> Option<&str> {
        self.composition
            .as_ref()
            .filter(|composing| text::row_start(self.source.as_ref(), row) == composing.row_start)
            .map(|composing| composing.buffer.text())
    }

    /// Asks for another frame after this one (gpui takes no notification while it draws).
    fn redraw_later(&self, cx: &mut Context<Self>) {
        let entity = cx.entity();
        cx.defer(move |cx| entity.update(cx, |_, cx| cx.notify()));
    }

    fn build_row(
        &self,
        row: usize,
        metrics: &Metrics,
        colors: Vec<(Range<usize>, Hsla)>,
        window: &Window,
    ) -> CachedRow {
        let composing = self.composing_text(row);
        let content = composing.unwrap_or_else(|| text::row_text(self.source.as_ref(), row));
        CachedRow {
            row,
            composing: composing.map(str::to_owned),
            layout: RowLayout::new(
                content,
                metrics.font_size,
                metrics.tab,
                metrics.foreground,
                metrics.muted,
                &colors,
                window,
            ),
            colors,
            number: None,
        }
    }

    /// Contract 28: the token colours of a painted row in offsets of its drawn text, from the
    /// token pieces of the frame (ascending, in the held source). On the composing row the
    /// composing string is not coloured and the bytes after it move with it.
    fn row_colors(&self, row: usize, tokens: &[(Range<usize>, Hsla)]) -> Vec<(Range<usize>, Hsla)> {
        let source = self.source.as_ref();
        let start = text::row_start(source, row);
        let end = text::row_end(source, row);
        let place = self
            .composition
            .as_ref()
            .filter(|composing| composing.row_start == start)
            .map(|composing| composing.source_range());
        let mut colors = Vec::new();
        let first = tokens.partition_point(|(range, _)| range.end <= start);
        for (range, color) in &tokens[first..] {
            if range.start >= end {
                break;
            }
            let from = range.start.max(start);
            let to = range.end.min(end);
            let parts = match &place {
                Some(place) => [from..to.min(place.start), from.max(place.end)..to],
                None => [from..to, to..to],
            };
            for part in parts {
                if part.start >= part.end {
                    continue;
                }
                if let (Some(a), Some(b)) = (
                    self.display_offset(row, part.start),
                    self.display_offset(row, part.end),
                ) && a < b
                {
                    colors.push((a..b, *color));
                }
            }
        }
        colors
    }

    /// Contract 28: the underline of one piece of a mark segment, which lies in one row (28.4):
    /// along its bytes, with a cell of one space advance for the row's ending when the piece
    /// goes on over it, and one space advance wide for a place [출발점]. `None` when the row
    /// was not painted.
    fn underline(&self, piece: Range<usize>, metrics: &Metrics) -> Option<Bounds<Pixels>> {
        let source = self.source.as_ref();
        let row = text::row_of(source, piece.start);
        let cached = self.view.cached(row)?;
        let start = text::row_start(source, row);
        let end = text::row_end(source, row);
        let from = piece.start.clamp(start, end);
        let to = piece.end.clamp(from, end);
        let left = self.view.origin.x + cached.layout.x_for(self.display_offset(row, from)?);
        let mut right = self.view.origin.x + cached.layout.x_for(self.display_offset(row, to)?);
        if piece.end > end || piece.is_empty() {
            right += metrics.space;
        }
        let bottom = self.view.origin.y + metrics.row_height * (row + 1) as f32;
        (right > left).then(|| {
            Bounds::from_corners(
                point(left, bottom - metrics.ui.scaled_px(2.)),
                point(right, bottom),
            )
        })
    }

    /// The record of a frame whose text viewport has no width or height (contract 28, 28.4):
    /// nothing was painted, so no row, caret, selection, composition, match, token, mark,
    /// menu or strip; the bounds, the find status and the decorations are this frame's.
    fn record_unpainted(
        &mut self,
        viewport: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let metrics = self.metrics(window, cx);
        let rows = text::total_rows(self.source.as_ref());
        let (gutter, text_bounds) = areas(viewport, self.gutter_width(&metrics, rows));
        let offset = self.scroll.offset();
        let (stale, present) = match &self.held {
            Some(held) => (held.stale(), true),
            None => (false, false),
        };
        self.painted_gutter = Some(self.generation);
        self.frame = EditorFrame {
            bounds: self.view.root,
            gutter: Some(gutter),
            text: Some(text_bounds),
            find_bar: self.view.bar,
            find_status: self.find.status(),
            total_rows: rows,
            constructed: 0,
            rows: Vec::new(),
            scroll: point(-offset.x, -offset.y),
            content_width: self.view.content_right
                + metrics.space * EDITOR_HSCROLL_MARGIN_COLUMNS as f32,
            row_height: metrics.row_height,
            font_size: metrics.font_size,
            caret: None,
            selection: Vec::new(),
            composition: Vec::new(),
            matches: Vec::new(),
            guides: Vec::new(),
            focused: false,
            tokens: Vec::new(),
            marks: Vec::new(),
            decorations: DecorationsFrame {
                present,
                stale,
                visited: 0,
            },
            menu: None,
            mark_message: None,
        };
        self.view.painted = false;
        self.view.viewport = Some(viewport);
        self.view.text = Some(text_bounds);
        // A menu drawn from the paint before goes on the next frame.
        if self.view.menu_attach.is_some() {
            self.redraw_later(cx);
        }
    }

    /// A row's layout for a reveal, from the cache or made and kept there.
    fn cached_row(&mut self, row: usize, metrics: &Metrics, window: &Window) -> &CachedRow {
        let composing = self.composing_text(row).map(str::to_owned);
        let index = match self
            .view
            .rows
            .binary_search_by_key(&row, |cached| cached.row)
        {
            Ok(index) if self.view.rows[index].composing == composing => index,
            // The layout places the caret; the colours of the frame come with the rows.
            Ok(index) => {
                self.view.rows[index] = self.build_row(row, metrics, Vec::new(), window);
                index
            }
            Err(index) => {
                let cached = self.build_row(row, metrics, Vec::new(), window);
                self.view.rows.insert(index, cached);
                index
            }
        };
        &self.view.rows[index]
    }

    /// The rectangle of the caret at a row offset of the drawn text; `None` when the row is
    /// not in the viewport. Kept inside the text viewport.
    fn caret_rect(
        &self,
        row: usize,
        local: usize,
        metrics: &Metrics,
        text_bounds: Bounds<Pixels>,
    ) -> Option<Bounds<Pixels>> {
        let cached = self.view.cached(row)?;
        let top = self.view.origin.y + metrics.row_height * row as f32;
        if top + metrics.row_height <= text_bounds.top() || top >= text_bounds.bottom() {
            return None;
        }
        let x = (self.view.origin.x + cached.layout.x_for(local)).clamp(
            text_bounds.left(),
            (text_bounds.right() - px(1.)).max(text_bounds.left()),
        );
        let caret = Bounds::new(point(x, top), size(px(1.), metrics.row_height));
        let clipped = caret.intersect(&text_bounds);
        (clipped.size.height > px(0.)).then_some(clipped)
    }

    /// Rectangles of a range of drawn row offsets in one row. `ending`: the range goes on over
    /// the row's ending, which gets a cell of one space advance.
    fn local_rects(
        &self,
        row: usize,
        range: Range<usize>,
        ending: bool,
        metrics: &Metrics,
    ) -> Vec<Bounds<Pixels>> {
        let Some(cached) = self.view.cached(row) else {
            return Vec::new();
        };
        let top = self.view.origin.y + metrics.row_height * row as f32;
        let left = self.view.origin.x + cached.layout.x_for(range.start);
        let mut right = self.view.origin.x + cached.layout.x_for(range.end);
        if ending {
            right += metrics.space;
        }
        if right <= left {
            return Vec::new();
        }
        vec![Bounds::from_corners(
            point(left, top),
            point(right, top + metrics.row_height),
        )]
    }

    /// Rectangles of a source range over the rows of the viewport.
    fn source_rects(&self, range: Range<usize>, metrics: &Metrics) -> Vec<Bounds<Pixels>> {
        let source = self.source.as_ref();
        let mut rects = Vec::new();
        for cached in &self.view.rows {
            let row = cached.row;
            let start = text::row_start(source, row);
            let end = text::row_end(source, row);
            let line_end = end + text::row_ending(source, row).len();
            if range.start >= line_end.max(start + 1) || range.end <= start {
                continue;
            }
            let from = range.start.clamp(start, end);
            let to = range.end.clamp(from, end);
            let (Some(from), Some(to)) =
                (self.display_offset(row, from), self.display_offset(row, to))
            else {
                continue;
            };
            rects.extend(self.local_rects(row, from..to, range.end > end, metrics));
        }
        rects
    }
}

/// The element that paints the gutter and the rows; laid out at the size of the content so
/// that its scroll parent and the kit scroll bars know the extent.
struct EditorElement {
    editor: Entity<DocumentEditor>,
    style: UiStyle,
    size: Size<Pixels>,
}

impl IntoElement for EditorElement {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}

impl Element for EditorElement {
    type RequestLayoutState = ();
    type PrepaintState = Option<Painting>;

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
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let style = Style {
            size: size(self.size.width.into(), self.size.height.into()),
            flex_shrink: 0.,
            ..Style::default()
        };
        (window.request_layout(style, [], cx), ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Painting> {
        let size = self.size;
        self.editor.update(cx, |editor, cx| {
            let viewport = editor.scroll.bounds();
            editor.view.laid_out = size;
            if viewport.size.width <= px(0.) || viewport.size.height <= px(0.) {
                // Nothing to paint. The scroll parent set these bounds in this frame's
                // prepaint, before this element's, so a next frame would find the same zero
                // until the layout, the text or the state changes, and each of those brings
                // its own frame. Asking for one here would redraw on every frame (PF-4). The
                // record says that nothing was painted (contract 28, 28.4).
                editor.record_unpainted(viewport, window, cx);
                return None;
            }
            Some(editor.prepare(viewport, window, cx))
        })
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        painting: &mut Option<Painting>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(painting) = painting.take() else {
            let focused = self.editor.read(cx).focus.is_focused(window);
            self.editor
                .update(cx, |editor, _| editor.frame.focused = focused);
            return;
        };
        let theme = self.style.theme;
        let focus = self.editor.read(cx).focus.clone();
        let focused = focus.is_focused(window);
        if focused {
            input_focus::register_input(window, self.editor.downgrade(), cx);
        }
        window.handle_input(
            &focus,
            ElementInputHandler::new(painting.text, self.editor.clone()),
            cx,
        );
        let rh = painting.row_height;
        window.paint_quad(fill(
            painting.gutter,
            theme.color(Token::EditorGutterBackground),
        ));
        let mut failure: Option<String> = None;
        window.with_content_mask(
            Some(ContentMask {
                bounds: painting.viewport,
            }),
            |window| {
                for row in painting
                    .rows
                    .iter()
                    .filter(|row| row.active || row.marks[1].is_some())
                {
                    window.paint_quad(fill(
                        Bounds::new(
                            point(painting.viewport.left(), row.top),
                            size(painting.viewport.size.width, rh),
                        ),
                        theme.color(Token::EditorActiveLineBackground),
                    ));
                }
            },
        );
        window.with_content_mask(
            Some(ContentMask {
                bounds: painting.gutter,
            }),
            |window| {
                for row in &painting.rows {
                    for (x, mark) in row.marks.iter().chain(std::iter::once(&row.run)).flatten() {
                        if let Err(error) =
                            mark.paint(point(*x, row.top), rh, TextAlign::Left, None, window, cx)
                        {
                            failure.get_or_insert(error.to_string());
                        }
                    }
                    let x = painting.gutter.right() - painting.number_gap - row.number.width();
                    if let Err(error) =
                        row.number
                            .paint(point(x, row.top), rh, TextAlign::Left, None, window, cx)
                    {
                        failure.get_or_insert(error.to_string());
                    }
                }
            },
        );
        window.with_content_mask(
            Some(ContentMask {
                bounds: painting.text,
            }),
            |window| {
                // Under the text, the matches and the selection: a guide touches no glyph.
                for (bounds, active) in &painting.guides {
                    window.paint_quad(fill(
                        *bounds,
                        theme.color(if *active {
                            Token::EditorIndentGuideActive
                        } else {
                            Token::EditorIndentGuide
                        }),
                    ));
                }
                for (bounds, active) in &painting.matches {
                    window.paint_quad(fill(
                        *bounds,
                        theme.color(if *active {
                            Token::SearchActiveMatchBackground
                        } else {
                            Token::SearchMatchBackground
                        }),
                    ));
                }
                if focused {
                    for bounds in &painting.selection {
                        window.paint_quad(fill(*bounds, theme.color(Token::PlayerSelection)));
                    }
                }
                for row in &painting.rows {
                    for (x, line) in &row.segments {
                        if let Err(error) = line.paint(
                            point(painting.origin.x + *x, row.top),
                            rh,
                            TextAlign::Left,
                            None,
                            window,
                            cx,
                        ) {
                            failure.get_or_insert(error.to_string());
                        }
                    }
                }
                for (bounds, color) in &painting.marks {
                    window.paint_quad(fill(*bounds, *color));
                }
                for bounds in &painting.composition {
                    window.paint_quad(fill(
                        Bounds::new(
                            point(bounds.left(), bounds.bottom() - px(1.)),
                            size(bounds.size.width, px(1.)),
                        ),
                        theme.color(Token::TextAccent),
                    ));
                }
                if focused && let Some(caret) = painting.caret {
                    window.paint_quad(fill(caret, theme.color(Token::PlayerCursor)));
                }
            },
        );
        // A move of the pointer onto another row repaints for the hover number.
        let (hovered, origin, total, viewport) = (
            painting.hovered,
            painting.origin,
            painting.total_rows,
            painting.viewport,
        );
        let dragged = self.editor.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble {
                return;
            }
            // A drag goes on outside the editor's bounds; it scrolls on these events only.
            dragged.update(cx, |editor, cx| editor.mouse_move(event, window, cx));
            let now = viewport
                .contains(&event.position)
                .then(|| ((event.position.y - origin.y) / rh).floor())
                .filter(|row| *row >= 0. && (*row as usize) < total)
                .map(|row| row as usize);
            if now != hovered {
                window.refresh();
            }
        });
        let released = self.editor.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
            if phase == DispatchPhase::Bubble && event.button == MouseButton::Left {
                released.update(cx, |editor, _| editor.dragging = false);
            }
        });
        let (schedule, moved) = self.editor.update(cx, |editor, cx| {
            editor.frame.focused = focused;
            // Coordinates for the input method change only with what is drawn.
            let geometry = (painting.caret, painting.origin);
            let moved = editor.view.ime_geometry != Some(geometry);
            editor.view.ime_geometry = Some(geometry);
            match failure {
                Some(error) => {
                    let message: SharedString = crate::ui_format!(
                        self.style.language,
                        "Editor text could not be drawn: {error}",
                        "편집기 글자 그리기 실패: {error}"
                    )
                    .into();
                    if editor.paint_error.as_ref() != Some(&message) {
                        cx.emit(super::EditorEvent::RenderFailed(message.clone()));
                        editor.paint_error = Some(message);
                    }
                }
                None => editor.paint_error = None,
            }
            let schedule = focused && editor.pending.is_some() && !editor.handoff_scheduled;
            if schedule {
                editor.handoff_scheduled = true;
            }
            (schedule, moved)
        });
        if schedule {
            let editor = self.editor.clone();
            window.on_next_frame(move |window, cx| {
                let action = editor.update(cx, |editor, cx| editor.finish_handoff(window, cx));
                if let Some(action) = action {
                    action(window, cx);
                }
            });
        }
        if focused && moved {
            window.invalidate_character_coordinates();
        }
    }
}

/// A pointer-only button of the find bar: no tab stop, a tooltip, the kit's ghost colours. The
/// tooltip is given in both languages, so an open tooltip follows a change of language.
struct BarButton {
    id: &'static str,
    content: gpui::AnyElement,
    tooltip: UiPhrase,
    enabled: bool,
    selected: bool,
    action: EditorAction,
}

fn bar_button(
    button: BarButton,
    style: UiStyle,
    editor: &DocumentEditor,
    cx: &mut Context<DocumentEditor>,
) -> impl IntoElement {
    let BarButton {
        id,
        content,
        tooltip,
        enabled,
        selected,
        action,
    } = button;
    let theme = style.theme;
    let metrics = style.metrics;
    let appearance = editor.appearance.clone();
    let mut button = div()
        .id(id)
        .debug_selector(move || id.to_owned())
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .h(px(metrics.button_height()))
        .min_w(px(metrics.button_height()))
        .px(px(metrics.space()))
        .bg(theme.color(if !enabled {
            Token::GhostDisabled
        } else if selected {
            Token::GhostSelected
        } else {
            Token::GhostBackground
        }))
        .text_color(theme.color(if !enabled {
            Token::TextDisabled
        } else if selected {
            Token::TextAccent
        } else {
            Token::Text
        }))
        .tooltip(move |_, cx| {
            cx.new(|cx| Tooltip::localized(tooltip.english, tooltip.korean, appearance.clone(), cx))
                .into()
        })
        // A press keeps focus where it is: the buttons are no focus stops (46.6).
        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
        .child(content);
    if enabled {
        button = button
            .cursor_pointer()
            .hover(move |s| s.bg(theme.color(Token::GhostHover)))
            .on_click(cx.listener(move |editor, _, window, cx| {
                if let Err(error) = editor.act(action, true, window, cx) {
                    cx.emit(super::EditorEvent::Rejected(error));
                }
                cx.stop_propagation();
            }));
    }
    button
}

/// The reason a replace button cannot act, in the form `쓸 수 없음(이유)` (FB-3).
fn replace_reason(status: FindStatus) -> Option<UiPhrase> {
    match status {
        FindStatus::EmptyQuery => Some(FIND_UNAVAILABLE_NO_QUERY),
        FindStatus::Searching => Some(FIND_UNAVAILABLE_SEARCHING),
        FindStatus::NoMatch => Some(FIND_UNAVAILABLE_NO_MATCH),
        FindStatus::Hidden | FindStatus::Matches { .. } => None,
    }
}

/// `render`: elements only, no shaping and no work in proportion to the text (PF-1).
pub(super) fn render(
    editor: &mut DocumentEditor,
    window: &mut Window,
    cx: &mut Context<DocumentEditor>,
) -> impl IntoElement + use<> {
    let style = editor.appearance.read(cx).snapshot();
    let theme = style.theme;
    let metrics = style.metrics;
    let entity = cx.entity();
    let entity_for_tip = entity.clone();
    let rows = text::total_rows(editor.source.as_ref());
    let (content_width, row_height, gutter_width) = match editor.view.metrics {
        Some(measures) => (
            editor.view.content_right + measures.space * EDITOR_HSCROLL_MARGIN_COLUMNS as f32,
            measures.row_height,
            editor.gutter_width(&measures, rows),
        ),
        None => (px(0.), px(metrics.content_font_size() * 1.5), px(0.)),
    };
    let content = size(
        gutter_width + content_width,
        row_height * rows.saturating_sub(1) as f32,
    );
    let root_entity = entity.clone();
    let mut root = div()
        .id("document-editor")
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .bg(theme.color(Token::EditorBackground))
        .text_color(theme.color(Token::EditorForeground))
        .font_family(CODE_FONT_FAMILY)
        .text_size(px(metrics.ui_font_size()))
        .child(
            canvas(
                move |bounds, _, cx| {
                    root_entity.update(cx, |editor, _| {
                        editor.view.root = Some(bounds);
                        editor.view.bar = None;
                    });
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        );
    if editor.find.shown {
        root = root.child(find_bar(editor, style, cx));
    }
    let composing = editor.composition.is_some() || editor.pending.is_some();
    // Contract 28: the strip of the mark under the caret below the text, and the menu drawn
    // above everything at its anchor (28.4, 28.6).
    let strip = strip::strip(editor, style, cx);
    let menu = menu_view::menu(editor, style, window, cx);
    root.child(
        div()
            .id("editor-text")
            .track_focus(&editor.focus)
            // `menu` while a menu is shown: the context `EditorMenu` (`hbs_keymap.md` 4).
            .key_context(match (composing, editor.menu.is_some()) {
                (false, false) => "HbsTextInput HbsEditor",
                (false, true) => "HbsTextInput HbsEditor menu",
                (true, false) => "HbsTextInput HbsEditor composing",
                (true, true) => "HbsTextInput HbsEditor menu composing",
            })
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_hidden()
            .cursor(CursorStyle::IBeam)
            .on_key_down(cx.listener(DocumentEditor::text_key_down))
            .on_action(cx.listener(DocumentEditor::text_action))
            .on_mouse_down(MouseButton::Left, cx.listener(DocumentEditor::mouse_down))
            .on_mouse_down(MouseButton::Right, cx.listener(DocumentEditor::line_menu))
            .child(
                div()
                    .id("editor-scroll")
                    .size_full()
                    .flex()
                    .flex_col()
                    .overflow_scroll()
                    .track_scroll(&editor.scroll)
                    .child(EditorElement {
                        editor: entity,
                        style,
                        size: content,
                    })
                    // The last row can be scrolled to the top: one viewport more (46.12).
                    .child(div().flex_shrink_0().w(px(0.)).h(relative(1.))),
            )
            .child(editor.scrollbars[0].element(style))
            .child(editor.scrollbars[1].element(style)),
    )
    .children(strip)
    .children(menu)
    .children(run_mark_tip(editor, entity_for_tip.clone()))
    .children(mark_tip(editor, entity_for_tip))
}

/// The place of the breakpoint mark the pointer is over, with its words as its tooltip (package
/// UXR-T1, `ux.md` 7.2): a box over the row's gutter after the run marker's column, laid out from
/// the last paint. It takes no press.
fn mark_tip(
    editor: &DocumentEditor,
    entity: gpui::Entity<DocumentEditor>,
) -> Option<gpui::AnyElement> {
    let (row, words) = editor.hovered_mark_words()?;
    let root = editor.view.root?;
    let gutter = editor.frame.gutter?;
    let left = editor.run_column.map_or(gutter.left(), |(_, right)| right);
    let bounds = editor.frame.rows.iter().find(|r| r.row == row)?.bounds;
    let appearance = editor.appearance.clone();
    Some(
        div()
            .id("editor-mark-tip")
            .debug_selector(|| "editor-mark-tip".to_owned())
            .absolute()
            .left(left - root.left())
            .top(bounds.top() - root.top())
            .w(gutter.right() - left)
            .h(bounds.size.height)
            .tooltip(move |_, cx| {
                let (entity, words) = (entity.clone(), words.clone());
                let appearance = appearance.clone();
                cx.new(|cx| {
                    GutterTip::new(
                        entity,
                        words,
                        DocumentEditor::hovered_mark_words,
                        appearance,
                        cx,
                    )
                })
                .into()
            })
            .into_any_element(),
    )
}

/// The place of the run marker the pointer is over, with the owner's words as its tooltip
/// (package UXR-RUN2, `ux.md` 4.8 「실행 표지」): a box over the marker in the gutter, laid out
/// from the last paint. Its words were asked when the pointer came onto the marker, and again
/// when the owner refreshed them ([`DocumentEditor::refresh_run_mark_tooltip`]); nothing is asked
/// here. The open tooltip follows the editor's words ([`GutterTip`], package UXR-FIN). It takes
/// no press: the marker's own press is the widget's.
fn run_mark_tip(
    editor: &DocumentEditor,
    entity: gpui::Entity<DocumentEditor>,
) -> Option<gpui::AnyElement> {
    let (row, words) = editor.hovered_run_mark()?;
    if !editor.run_marks.contains(&row) {
        return None;
    }
    let root = editor.view.root?;
    let (left, right) = editor.run_column?;
    let bounds = editor.frame.rows.iter().find(|r| r.row == row)?.bounds;
    let appearance = editor.appearance.clone();
    Some(
        div()
            .id("editor-run-marker-tip")
            .debug_selector(|| "editor-run-marker-tip".to_owned())
            .absolute()
            .left(left - root.left())
            .top(bounds.top() - root.top())
            .w(right - left)
            .h(bounds.size.height)
            .tooltip(move |_, cx| {
                let entity = entity.clone();
                let appearance = appearance.clone();
                let words = words.clone();
                cx.new(|cx| {
                    GutterTip::new(
                        entity,
                        words,
                        DocumentEditor::hovered_run_mark,
                        appearance,
                        cx,
                    )
                })
                .into()
            })
            .into_any_element(),
    )
}

/// The open tooltip of a run marker (review UXR-RUN2 F2, package UXR-FIN) or a breakpoint's mark
/// (package UXR-T1): the editor's words for the hovered one (`hovered`), followed while it is
/// open. When the owner's refreshed words differ, the tooltip shows the new ones; it never keeps
/// words the editor no longer holds.
struct GutterTip {
    shown: SharedString,
    tip: gpui::Entity<Tooltip>,
    _editor: gpui::Subscription,
}

impl GutterTip {
    fn new(
        editor: gpui::Entity<DocumentEditor>,
        words: SharedString,
        hovered: fn(&DocumentEditor) -> Option<(usize, SharedString)>,
        appearance: gpui::Entity<crate::UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        let tip = {
            let appearance = appearance.clone();
            let words = words.clone();
            cx.new(|cx| Tooltip::new(words, appearance, cx))
        };
        let observed = cx.observe(&editor, move |this, editor, cx| {
            let Some((_, words)) = hovered(editor.read(cx)) else {
                return;
            };
            if words != this.shown {
                this.shown = words.clone();
                let appearance = appearance.clone();
                this.tip = cx.new(|cx| Tooltip::new(words, appearance, cx));
                cx.notify();
            }
        });
        Self {
            shown: words,
            tip,
            _editor: observed,
        }
    }
}

impl gpui::Render for GutterTip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.tip.clone()
    }
}

/// The find bar: two rows when replacing (46.11; the layout is ours).
fn find_bar(
    editor: &DocumentEditor,
    style: UiStyle,
    cx: &mut Context<DocumentEditor>,
) -> impl IntoElement {
    let theme = style.theme;
    let metrics = style.metrics;
    let language = style.language;
    let status = editor.find.status();
    let status_text: Option<SharedString> = match status {
        FindStatus::Searching => Some(FIND_SEARCHING.text(language).into()),
        FindStatus::NoMatch => Some(FIND_NO_MATCH.text(language).into()),
        FindStatus::Matches {
            active,
            total,
            complete,
        } => Some(find_count_text(language, active, total, complete).into()),
        FindStatus::Hidden | FindStatus::EmptyQuery => None,
    };
    let icon = |icon: Icon| icon.draw(theme, Token::Icon, metrics).into_any_element();
    let bar_entity = cx.entity();
    let mut first = div().flex().items_center().gap(px(metrics.space())).child(
        div()
            .flex_1()
            .min_w_0()
            .child(editor.find_inputs[0].clone()),
    );
    if let Some(text) = status_text {
        first = first.child(
            div()
                .id("editor-find-status")
                .debug_selector(|| "editor-find-status".to_owned())
                .flex_shrink_0()
                .text_color(theme.color(Token::TextMuted))
                .child(painted_text(text)),
        );
    }
    first = first
        .child(bar_button(
            BarButton {
                id: "editor-find-previous",
                content: icon(Icon::Prev),
                tooltip: FIND_PREVIOUS_TOOLTIP,
                enabled: true,
                selected: false,
                action: EditorAction::FindPrevious,
            },
            style,
            editor,
            cx,
        ))
        .child(bar_button(
            BarButton {
                id: "editor-find-next",
                content: icon(Icon::Next),
                tooltip: FIND_NEXT_TOOLTIP,
                enabled: true,
                selected: false,
                action: EditorAction::FindNext,
            },
            style,
            editor,
            cx,
        ))
        .child(bar_button(
            BarButton {
                id: "editor-find-case",
                content: painted_text(FIND_CASE_TOOLTIP.text(language)).into_any_element(),
                tooltip: FIND_CASE_TOOLTIP,
                enabled: true,
                selected: editor.find.case_sensitive,
                action: EditorAction::ToggleFindCase,
            },
            style,
            editor,
            cx,
        ))
        .child(bar_button(
            BarButton {
                id: "editor-find-close",
                content: icon(Icon::Close),
                tooltip: FIND_CLOSE_TOOLTIP,
                enabled: true,
                selected: false,
                action: EditorAction::CloseFind,
            },
            style,
            editor,
            cx,
        ));
    let mut bar = div()
        .id("editor-find-bar")
        .debug_selector(|| "editor-find-bar".to_owned())
        .relative()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w_full()
        .gap(px(metrics.space()))
        .p(px(metrics.padding()))
        .bg(theme.color(Token::ToolbarBackground))
        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
        .on_action(cx.listener(DocumentEditor::bar_action))
        .child(
            canvas(
                move |bounds, _, cx| {
                    bar_entity.update(cx, |editor, _| editor.view.bar = Some(bounds));
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
        .child(first);
    if editor.find.replace {
        let reason = replace_reason(status);
        let enabled = reason.is_none();
        let tooltip = |label: UiPhrase| reason.unwrap_or(label);
        let mut second = div()
            .flex()
            .items_center()
            .gap(px(metrics.space()))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(editor.find_inputs[1].clone()),
            )
            .child(bar_button(
                BarButton {
                    id: "editor-replace",
                    content: painted_text(REPLACE_BUTTON.text(language)).into_any_element(),
                    tooltip: tooltip(REPLACE_BUTTON),
                    enabled,
                    selected: false,
                    action: EditorAction::ReplaceActive,
                },
                style,
                editor,
                cx,
            ))
            .child(bar_button(
                BarButton {
                    id: "editor-replace-all",
                    content: painted_text(REPLACE_ALL_BUTTON.text(language)).into_any_element(),
                    tooltip: tooltip(REPLACE_ALL_BUTTON),
                    enabled,
                    selected: false,
                    action: EditorAction::ReplaceAll,
                },
                style,
                editor,
                cx,
            ));
        if let Some(reason) = reason {
            second = second.child(
                div()
                    .id("editor-replace-reason")
                    .debug_selector(|| "editor-replace-reason".to_owned())
                    .flex_shrink_0()
                    .text_color(theme.color(Token::TextMuted))
                    .child(painted_text(reason.text(language))),
            );
        }
        bar = bar.child(second);
    }
    bar
}
