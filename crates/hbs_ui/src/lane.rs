//! Lanes: intervals placed on one shared horizontal axis (`hbs_ui.md` "레인", package FX-LANE).
//!
//! The owner turns its lengths into places with one [`Axis`] while it prepares its rows, off the
//! foreground, and keeps the [`LaneShape`]s in its snapshot. A render only places the parts of a
//! shape at those shares of the track ([`lane_track`]); it computes no place. The kit knows no
//! unit and no words: a length is a whole number in the owner's unit, and the owner writes the
//! words of a length (the chip, [`length_chip`]) and of the axis.

use crate::{UiStyle, painted_text, theme::Token};
use gpui::{
    Bounds, Div, Pixels, SharedString, Window, canvas, div, fill, pattern_slash, prelude::*, px,
    relative,
};

/// The width of a track in the units a place is given in: a place is a share of the track, 0 at
/// its left end and `TRACK` at its right end.
pub const TRACK: u16 = 10_000;

/// The share of the track the lead takes on an axis that has one ([`Axis::new`]): the part
/// before the origin whose length nobody knows, drawn hatched and never to scale.
pub const LEAD_SHARE: u16 = 1_500;

/// The greatest ratio of the axis's span to its shortest nonzero length for which the axis is
/// proportional. Past it the axis is logarithmic, so that the shortest length still takes a
/// readable share of the track (`hbs_ui.md` "레인", the axis rule).
pub const PROPORTIONAL_RATIO: u64 = 50;

/// How an axis maps a length to a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scale {
    /// The place is proportional to the length: `length / span`.
    Proportional,
    /// The place is `ln(1 + length / shortest) / ln(1 + span / shortest)`, where `shortest` is
    /// the shortest nonzero length on the axis: 0 stays at the origin, the order of the lengths
    /// is kept (so two intervals overlap on the track exactly when they overlap in time), and a
    /// length a thousand times shorter than the span still has a share of the track.
    Logarithmic,
}

impl Scale {
    /// The scale's words for the owner's axis line: `비례 축` / `Proportional axis`, `로그 축` /
    /// `Logarithmic axis`.
    pub fn label(self, lang: crate::UiLanguage) -> &'static str {
        match self {
            Self::Proportional => lang.label("Proportional axis", "비례 축"),
            Self::Logarithmic => lang.label("Logarithmic axis", "로그 축"),
        }
    }
}

/// One rule for every lane compared on a track: the lengths from the common origin, the span
/// (the longest of them) and the scale, and whether the track keeps a lead before the origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Axis {
    span: u64,
    shortest: u64,
    scale: Scale,
    lead: bool,
}

/// Where a lane starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LaneStart {
    /// Before the origin by a length nobody knows: the lane starts at the left end of the lead.
    Lead,
    /// At this length from the origin.
    At(u64),
}

/// Where the parts of one lane stand on its track, as shares of [`TRACK`].
///
/// - `origin`: where the lengths start counting (the axis's origin, after its lead).
/// - `start`: the start mark, where the counted interval begins.
/// - `end`: where the counted interval ends.
/// - `lead`: the lane starts in the lead (`start` is 0): the part from `start` to `origin` has no
///   known length. Otherwise the part from `origin` to `start`, when there is one, is before the
///   interval and is not counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LaneShape {
    pub origin: u16,
    pub start: u16,
    pub end: u16,
    pub lead: bool,
}

impl Axis {
    /// The axis for `lengths` (each from the common origin, in one unit) with a lead before the
    /// origin when `lead` is true. The span is the longest length; the scale is
    /// [`Scale::Proportional`] while the span is at most [`PROPORTIONAL_RATIO`] times the shortest
    /// nonzero length, [`Scale::Logarithmic`] past it. Without a nonzero length the span is 0 and
    /// every length stands at the origin.
    pub fn new(lengths: impl IntoIterator<Item = u64>, lead: bool) -> Self {
        let mut span = 0;
        let mut shortest = u64::MAX;
        for length in lengths {
            span = span.max(length);
            if length > 0 {
                shortest = shortest.min(length);
            }
        }
        if span == 0 {
            shortest = 0;
        }
        let proportional = span == 0
            || shortest
                .checked_mul(PROPORTIONAL_RATIO)
                .is_none_or(|top| span <= top);
        Self {
            span,
            shortest,
            scale: if proportional {
                Scale::Proportional
            } else {
                Scale::Logarithmic
            },
            lead,
        }
    }

    /// The longest length on the axis.
    pub fn span(&self) -> u64 {
        self.span
    }

    /// The shortest nonzero length on the axis; 0 when there is none.
    pub fn shortest(&self) -> u64 {
        self.shortest
    }

    pub fn scale(&self) -> Scale {
        self.scale
    }

    /// Whether the track keeps a lead before the origin.
    pub fn has_lead(&self) -> bool {
        self.lead
    }

    /// Where lengths start counting: [`LEAD_SHARE`] with a lead, 0 without.
    pub fn origin(&self) -> u16 {
        if self.lead { LEAD_SHARE } else { 0 }
    }

    /// The place of `length` on the track: from the origin to [`TRACK`]. A length past the span
    /// stands at the end.
    pub fn place(&self, length: u64) -> u16 {
        let origin = self.origin();
        if self.span == 0 {
            return origin;
        }
        let length = length.min(self.span);
        // Exact in f64 for every length below 2^53 units; the place is rounded to the track.
        let share = match self.scale {
            Scale::Proportional => length as f64 / self.span as f64,
            Scale::Logarithmic => {
                let shortest = self.shortest as f64;
                (length as f64 / shortest).ln_1p() / (self.span as f64 / shortest).ln_1p()
            }
        };
        let room = f64::from(TRACK - origin);
        origin.saturating_add((room * share).round().clamp(0., room) as u16)
    }

    /// The shape of a lane that starts at `start` and ends `end` after the origin. An end before
    /// the start stands at the start.
    pub fn shape(&self, start: LaneStart, end: u64) -> LaneShape {
        let origin = self.origin();
        let end = self.place(end);
        match start {
            LaneStart::Lead => LaneShape {
                origin,
                start: 0,
                end,
                lead: true,
            },
            LaneStart::At(length) => {
                let start = self.place(length);
                LaneShape {
                    origin,
                    start,
                    end: end.max(start),
                    lead: false,
                }
            }
        }
    }
}

/// The share of the track at `place`, for a length of the layout.
fn share(place: u16) -> gpui::DefiniteLength {
    relative(f32::from(place.min(TRACK)) / f32::from(TRACK))
}

/// A span before the known origin in a timeline ruler or a particular window.
/// The caller supplies the rectangle at its existing axis positions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeadHatch {
    /// Extends over the full height of the ruler.
    Axis,
    /// Centred on the window mark, before the response.
    Window,
}

impl LeadHatch {
    /// Paint a 45-degree repeating stripe only inside `bounds`. At the baseline UI
    /// size the stroke is 2 DIP with 4 DIP between strokes on the ruler and 3 on a window.
    pub fn paint(self, bounds: Bounds<Pixels>, style: UiStyle, window: &mut Window) {
        let (gap, opacity) = match self {
            Self::Axis => (4., 0.28),
            Self::Window => (3., 0.75),
        };
        // GPUI expresses slash width and gap along the horizontal device-pixel axis.
        // Convert the perpendicular CSS lengths to that axis at the window's scale.
        let unit = f32::from(style.metrics.scaled_px(1.))
            * window.scale_factor()
            * std::f32::consts::SQRT_2;
        let ink = style.theme.color(Token::TextMuted).opacity(opacity);
        window.paint_quad(fill(bounds, pattern_slash(ink, 2. * unit, gap * unit)));
    }
}

/// The parts of `shape` on a track that fills its parent: the axis line, the lead (hatched: a
/// length nobody knows), the part before the start that is not counted (dashed), the start mark
/// and the interval's bar. The parent gives the height (a row of the kit). Each part carries the
/// debug selector `lane-<part>:<key>` (`lead`, `before`, `start`, `bar`), so a windowless test
/// reads where it was painted. The render places the parts at the shares of the snapshot; it
/// computes no place.
pub fn lane_track(key: SharedString, shape: LaneShape, style: UiStyle) -> Div {
    let metrics = style.metrics;
    let theme = style.theme;
    let row = metrics.row_height();
    let line = metrics.line();
    let bar = metrics.space();
    let bar_top = (row - bar) / 2.;
    let part = |name: &'static str| {
        let key = key.clone();
        div()
            .debug_selector(move || format!("lane-{name}:{key}"))
            .absolute()
    };
    let mut track = div().relative().size_full().min_w_0().child(
        div()
            .absolute()
            .left_0()
            .w_full()
            .top(px(row / 2.))
            .h(px(line))
            .bg(theme.color(Token::BorderVariant)),
    );
    // The counted interval's bar starts at the origin when the lane starts in the lead.
    let bar_start = if shape.lead {
        shape.origin
    } else {
        shape.start
    };
    if shape.lead && shape.origin > shape.start {
        let height = metrics.scaled_px(11.);
        track = track.child(
            part("lead")
                .left(share(shape.start))
                .w(share(shape.origin - shape.start))
                .top((px(row) - height) / 2.)
                .h(height)
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| LeadHatch::Window.paint(bounds, style, window),
                    )
                    .size_full(),
                ),
        );
    }
    if !shape.lead && shape.start > shape.origin {
        track = track.child(
            part("before")
                .left(share(shape.origin))
                .w(share(shape.start - shape.origin))
                .top(px(row / 2. - line))
                .h(px(line))
                .border_t(px(line))
                .border_dashed()
                .border_color(theme.color(Token::TextMuted)),
        );
    }
    if shape.end > bar_start {
        track = track.child(
            part("bar")
                .left(share(bar_start))
                .w(share(shape.end - bar_start))
                .top(px(bar_top))
                .h(px(bar))
                .bg(theme.color(Token::TextAccent)),
        );
    }
    track.child(
        part("start")
            .left(share(shape.start))
            .w(px(2. * line))
            .top(px(bar))
            .h(px(row - 2. * bar))
            .bg(theme.color(Token::Text)),
    )
}

/// A length chip: the owner's words for a length in a small bordered box, with the debug
/// selector of its words (`text:<words>`, [`crate::text_selector`]).
pub fn length_chip(words: SharedString, style: UiStyle) -> Div {
    let metrics = style.metrics;
    let theme = style.theme;
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .px(px(metrics.space()))
        .border(px(metrics.line()))
        .border_color(theme.color(Token::Border))
        .bg(theme.color(Token::ElementBackground))
        .text_color(theme.color(Token::Text))
        .child(painted_text(words))
}

#[cfg(test)]
mod tests;
