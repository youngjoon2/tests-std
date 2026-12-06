use crate::{MarkKind, MarkRecord, PlanInterval, SlotMark, TIMELINE};
use gpui::{AnyElement, Bounds, canvas, div, fill, point, prelude::*, px, size};
use hbs_plan::Lane;
use hbs_plan::words::{self, Words};
use hbs_ui::{UiStyle, lane::TRACK, theme::Token};

/// The words of a mark's plan interval (`hbs_plan::words`): a window's bar and its delay in
/// the words of the window from its line (the steps view's Details has the same), any other
/// mark from its anchor.
pub(crate) fn interval_words(lang: hbs_ui::UiLanguage, span: PlanInterval) -> Words {
    let language = crate::model_language(lang);
    match span.anchor {
        crate::PlanAnchor::Window(anchor) => {
            words::window(anchor, span.delay, span.length, span.full, language)
        }
        anchor => words::interval(anchor.word(), span.length, language),
    }
}
/// A mark's words in the chunks a line breaks between: its target, its plan interval, the
/// limit of a wait and a resource lane's ends.
pub(crate) fn mark_label(
    lang: hbs_ui::UiLanguage,
    mark: &MarkRecord,
    stop_line: Option<u32>,
) -> Words {
    let kind = mark.kind;
    if kind == MarkKind::InsideWindow {
        let inside = Words::new().phrase(lang.label("Inside window", "창 안"));
        // A line of a slot (ADR 0067, package SLOT-G; ux 3): an ordered expectation's line by
        // its place, `창 안 · 2번째 사건`; an end read, `끝 읽기`, its one read at the slot's end.
        return match mark.slot {
            Some(SlotMark::Ordered(k)) => inside.and(Words::new().word(ordinal(lang, k))),
            Some(SlotMark::EndRead) => Words::new()
                .word(hbs_schema::language::StatusWord::EndRead.label_with(lang.labels())),
            _ => inside,
        };
    }
    // The legend names every kind, including observations inside a known window.
    let word = TIMELINE
        .iter()
        .find_map(|&(k, english, korean)| (k == kind).then(|| lang.label(english, korean)))
        .unwrap_or_else(|| {
            hbs_schema::language::StatusWord::ValueUnknownToThisVersion.label_with(lang.labels())
        });
    let mut label = Words::new().phrase(match kind {
        MarkKind::Delay => lang.label("Window start delay", "창 시작 지연"),
        _ => word,
    });
    // A slot's bar is its nominal span, computed, not measured (`명목`, ux 3; package SLOT-G).
    let slot = match mark.slot {
        Some(SlotMark::Nominal { grid }) => {
            label = label.and(
                Words::new()
                    .word(hbs_schema::language::StatusWord::Nominal.label_with(lang.labels())),
            );
            Some(grid)
        }
        _ => None,
    };
    if let Some(i) = mark.interval {
        label = label.and(interval_words(lang, i));
    }
    if slot == Some(true) {
        label = label.and(
            Words::new().word(hbs_schema::language::StatusWord::Grid.label_with(lang.labels())),
        );
    }
    if let Some(timeout) = mark.timeout_length {
        let limit = words::length(
            hbs_plan::Length::Known(timeout),
            crate::model_language(lang),
        );
        // The limit with its words is one chunk (`최대 5 s 대기`).
        label = label.and(Words::new().word(hbs_ui::ui_format!(
            lang,
            "Wait up to {limit}",
            "최대 {limit} 대기"
        )));
    }
    if let Some((slot, end)) = &mark.lane {
        // `계획 · 상대 · 기준 동작 지령 (start) · 슬롯 n` and then where the lane ends.
        let head = words::anchored(
            crate::PlanAnchor::ActionStart.word(),
            crate::model_language(lang),
        )
        .word("(start)")
        .then()
        .word(hbs_ui::ui_format!(lang, "Slot {}", "슬롯 {}", slot.0));
        let end = match end {
            Lane::Held => Words::new()
                .word(hbs_schema::language::StatusWord::ReleasedByEngine.label_with(lang.labels())),
            Lane::Stopped(at) => {
                let stop = Words::new()
                    .word("stop")
                    .then()
                    .word(hbs_ui::ui_format!(lang, "File {}", "파일 {}", at.file))
                    .then();
                match stop_line {
                    Some(line) => stop.word(hbs_ui::ui_format!(lang, "line {line}", "줄 {line}")),
                    None => stop.word(hbs_ui::ui_format!(
                        lang,
                        "Bytes {}..{}",
                        "바이트 {}..{}",
                        at.range.start,
                        at.range.end
                    )),
                }
            }
        };
        label = label.and(head).and(end);
    }
    label
}

/// The place of a line of an ordered expectation in ux 3's words: `2번째 사건` / `Event 2`.
pub(crate) fn ordinal(lang: hbs_ui::UiLanguage, k: u32) -> String {
    hbs_schema::language::StatusWord::EventOrdinal
        .label_with(lang.labels())
        .replace("{k}", &k.to_string())
}

/// The words of the timeline's axis without its position, which the head shows as a badge: the
/// clock `상대`, the scale and the span from the anchor; and the words of the hatched lead when
/// the axis has one (FX-LANE). The chunks are the plan's (package FU3-PLAN).
pub(crate) fn axis_words(
    lang: hbs_ui::UiLanguage,
    axis: &hbs_ui::lane::Axis,
) -> (Words, Option<Words>) {
    let language = crate::model_language(lang);
    let main = Words::new()
        .word(lang.label(words::RELATIVE.english, words::RELATIVE.korean))
        .then()
        .phrase(axis.scale().label(lang))
        .then()
        .word(hbs_ui::ui_format!(lang, "Anchor ━", "기준 ━"))
        .word(words::length(
            hbs_plan::Length::Known(hbs_schema::Nanos(axis.span())),
            language,
        ));
    (main, axis.has_lead().then(|| words::hatched(language)))
}

/// The words of the timeline's axis: the position `계획`, the clock `상대`, the scale and the span
/// from the anchor, and the hatched lead when the axis has one (FX-LANE).
pub(crate) fn axis_caption(lang: hbs_ui::UiLanguage, axis: &hbs_ui::lane::Axis) -> String {
    let (main, lead) = axis_words(lang, axis);
    let words = Words::new()
        .word(words::POSITION.label_with(lang.labels()))
        .and(main);
    match lead {
        Some(lead) => words.and(lead).text(),
        None => words.text(),
    }
}

fn whole_second_ticks(axis: &hbs_ui::lane::Axis) -> impl Iterator<Item = (u64, u16)> + '_ {
    const SECOND: u64 = 1_000_000_000;
    let seconds = axis.span() / SECOND;
    let stride = seconds.div_ceil(64).max(1);
    (1..=seconds / stride).map(move |i| {
        let seconds = i * stride;
        (seconds, axis.place(seconds * SECOND))
    })
}

pub(crate) fn grid_ticks(axis: &hbs_ui::lane::Axis) -> std::sync::Arc<[u16]> {
    whole_second_ticks(axis).map(|(_, place)| place).collect()
}

fn interior_labels(axis: &hbs_ui::lane::Axis) -> impl Iterator<Item = (u64, u16)> + '_ {
    let mut previous = axis.origin();
    whole_second_ticks(axis).filter(move |&(_, place)| {
        if place.saturating_sub(previous) < TRACK / 8 || TRACK - place < TRACK / 8 {
            return false;
        }
        previous = place;
        true
    })
}

pub(crate) fn grid(ticks: std::sync::Arc<[u16]>, style: UiStyle) -> impl gpui::IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            for &tick in ticks.iter() {
                let x = bounds.left() + bounds.size.width * (f32::from(tick) / f32::from(TRACK));
                window.paint_quad(fill(
                    Bounds::new(
                        point(x, bounds.top()),
                        size(px(style.metrics.line()), bounds.size.height),
                    ),
                    style.theme.color(Token::BorderVariant),
                ));
            }
        },
    )
    .absolute()
    .size_full()
}
pub(crate) fn axis_ruler(axis: &hbs_ui::lane::Axis, style: UiStyle) -> AnyElement {
    let origin = axis.origin();
    let length = words::length(
        hbs_plan::Length::Known(hbs_schema::Nanos(axis.span())),
        crate::model_language(style.language),
    );
    let ticks = grid_ticks(axis);
    // Label well-spaced whole seconds at the positions of the shared plan axis. Retain
    // the exact final length (including subsecond lengths) at the right edge.
    let mut labels = div()
        .relative()
        .w_full()
        .h(px(style.metrics.row_height() * 0.7))
        .text_size(px(style.metrics.secondary_size()))
        .text_color(style.theme.color(Token::TextMuted));
    for (seconds, place) in interior_labels(axis) {
        labels = labels.child(
            div()
                .absolute()
                .left(gpui::relative(f32::from(place) / f32::from(TRACK)))
                .child(hbs_ui::painted_text(format!("{seconds} s"))),
        );
    }
    let ruler = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let color = style.theme.color(Token::TextMuted);
            let end = bounds.left() + bounds.size.width * (f32::from(origin) / f32::from(TRACK));
            for tick in ticks.iter() {
                let x = bounds.left() + bounds.size.width * (f32::from(*tick) / f32::from(TRACK));
                window.paint_quad(fill(
                    Bounds::new(
                        point(x, bounds.top()),
                        size(px(style.metrics.line()), bounds.size.height),
                    ),
                    color,
                ));
            }
            window.paint_quad(fill(
                Bounds::new(
                    point(end, bounds.bottom() - px(style.metrics.line())),
                    size(bounds.right() - end, px(style.metrics.line())),
                ),
                color,
            ));
        },
    )
    .w_full()
    .h(px(style.metrics.space() + 1.));
    div()
        .flex()
        .flex_col()
        .relative()
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let width = bounds.size.width * (f32::from(origin) / f32::from(TRACK));
                    hbs_ui::lane::LeadHatch::Axis.paint(
                        Bounds::new(bounds.origin, size(width, bounds.size.height)),
                        style,
                        window,
                    );
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
        .child(ruler)
        .child(
            labels
                .child(
                    div()
                        .absolute()
                        .left(gpui::relative(f32::from(origin) / f32::from(TRACK)))
                        .child(hbs_ui::painted_text("0 s")),
                )
                .child(
                    div()
                        .absolute()
                        .right_0()
                        .child(hbs_ui::painted_text(length)),
                ),
        )
        .into_any_element()
}

pub(crate) fn mark_element(
    mark: &MarkRecord,
    nodes: usize,
    origin: u16,
    style: UiStyle,
) -> AnyElement {
    if let Some(end) = mark.timeout_end {
        return timeout_limit(origin, end, style);
    }
    glyph(
        mark.kind,
        mark.shape,
        mark.lane_span,
        nodes,
        mark.slot,
        style,
    )
}

fn timeout_limit(origin: u16, end: u16, style: UiStyle) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let start = bounds.left() + bounds.size.width * (f32::from(origin) / f32::from(TRACK));
            let stop = bounds.left() + bounds.size.width * (f32::from(end) / f32::from(TRACK))
                - px(style.metrics.line());
            let middle = bounds.top() + bounds.size.height * 0.5;
            let color = style.theme.color(Token::SyntaxNumber);
            let mut x = start;
            while x + style.metrics.scaled_px(DASH) <= stop {
                window.paint_quad(fill(
                    Bounds::new(
                        point(x, middle),
                        size(style.metrics.scaled_px(DASH), px(style.metrics.line())),
                    ),
                    color,
                ));
                x += style.metrics.scaled_px(DASH_PITCH);
            }
            window.paint_quad(fill(
                Bounds::new(
                    point(stop, middle - style.metrics.scaled_px(END_TICK) * 0.5),
                    size(px(style.metrics.line()), style.metrics.scaled_px(END_TICK)),
                ),
                color,
            ));
        },
    )
    .size_full()
    .into_any_element()
}

/// Shape key for the diagram footer. Its samples never contribute to plan data or the time axis.
pub(crate) fn legend(style: UiStyle) -> impl IntoElement {
    let lang = style.language;
    // The hatching's words are the windows' (package FU3-PLAN): `지령부터 응답까지, 모름(장비 동작)`.
    let lead_words: gpui::SharedString = words::command_to_response(crate::model_language(lang))
        .text()
        .into();
    let sample = hbs_ui::lane::LaneShape {
        origin: 0,
        start: TRACK / 4,
        end: 3 * TRACK / 4,
        lead: false,
    };
    let mark = |kind| glyph(kind, Some(sample), None, 0, None, style);
    let dashed = |name: &'static str, color| {
        div()
            .debug_selector(move || name.into())
            .size_full()
            .border_1()
            .border_dashed()
            .border_color(style.theme.color(color))
            .into_any_element()
    };
    let lead = glyph(
        MarkKind::WindowBar,
        Some(hbs_ui::lane::LaneShape {
            origin: TRACK,
            start: 0,
            end: TRACK,
            lead: true,
        }),
        None,
        0,
        None,
        style,
    );
    div()
        .id("diagram-legend")
        .debug_selector(|| "diagram-legend".into())
        .min_w_0()
        .flex_grow(1.)
        .flex_basis(style.metrics.scaled_px(LEGEND_BASIS))
        .max_w_full()
        .overflow_y_scroll()
        .flex()
        .flex_wrap()
        .justify_end()
        .gap_x(style.metrics.gap(hbs_ui::metrics::Space::Inset))
        .gap_y(style.metrics.gap(hbs_ui::metrics::Space::Tight))
        .text_size(px(style.metrics.secondary_size()))
        .text_color(style.theme.color(Token::TextMuted))
        .children(
            [
                (
                    mark(MarkKind::ActionTick),
                    lang.label("Action", "동작").into(),
                ),
                (mark(MarkKind::WindowBar), lang.label("Window", "창").into()),
                (lead, lead_words),
                (
                    mark(MarkKind::InsideWindow),
                    lang.label("Inside window", "창 안").into(),
                ),
                // A slot's nominal bar (package SLOT-G): `슬롯(명목)`.
                (
                    mark(MarkKind::SlotBar),
                    format!(
                        "{} ({})",
                        lang.label("Slot", "슬롯"),
                        hbs_schema::language::StatusWord::Nominal.label_with(lang.labels())
                    )
                    .into(),
                ),
                (
                    mark(MarkKind::HoldMark),
                    lang.label("for (hold)", "for (유지)").into(),
                ),
                (
                    dashed("diagram-legend-wait", Token::Warning),
                    lang.label("Wait until (up to)", "조건 대기(상한)").into(),
                ),
                (
                    dashed("diagram-legend-unknown", Token::TextMuted),
                    lang.label("Unknown length", "모르는 길이").into(),
                ),
            ]
            .map(|(sample, words): (AnyElement, gpui::SharedString)| {
                div()
                    .flex()
                    .items_center()
                    .gap(style.metrics.gap(hbs_ui::metrics::Space::Gap))
                    .child(
                        div()
                            .flex_none()
                            .relative()
                            .w(style.metrics.scaled_px(SAMPLE_WIDTH))
                            .h(style.metrics.scaled_px(SAMPLE_HEIGHT))
                            .child(sample),
                    )
                    .child(hbs_ui::painted_text(words))
            }),
        )
}

fn glyph(
    kind: MarkKind,
    shape: Option<hbs_ui::lane::LaneShape>,
    lane: Option<(usize, usize)>,
    nodes: usize,
    slot: Option<SlotMark>,
    style: UiStyle,
) -> AnyElement {
    let glyph = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let x = bounds.left();
            let y = bounds.top();
            let color = match kind {
                MarkKind::ActionTick | MarkKind::ResourceLane => {
                    style.theme.color(Token::SyntaxFunction)
                }
                MarkKind::WaitGap => style.theme.color(Token::Warning),
                MarkKind::HoldMark => style.theme.color(Token::SyntaxString),
                MarkKind::WindowBar | MarkKind::SlotBar => style.theme.color(Token::TextAccent),
                // The inside of a window is the window's color, lighter than its bar (견본 6판
                // `.mk.inwin`).
                MarkKind::InsideWindow => style.theme.color(Token::TextAccent).opacity(0.55),
                MarkKind::Delay => style.theme.color(Token::SyntaxKeyword),
                MarkKind::AlwaysBand | MarkKind::NeverHatch => {
                    style.theme.color(Token::SyntaxString)
                }
            };
            if let (MarkKind::WindowBar, Some(s)) = (kind, shape)
                && s.lead
            {
                let place = |n| bounds.size.width * (f32::from(n) / f32::from(TRACK));
                let h = style.metrics.scaled_px(WINDOW_BAR);
                hbs_ui::lane::LeadHatch::Window.paint(
                    Bounds::new(
                        point(x + place(s.start), bounds.center().y - h * 0.5),
                        size(place(s.origin) - place(s.start), h),
                    ),
                    style,
                    window,
                );
            }
            let mut rect = |left: f32, top: f32, w: f32, h: f32| {
                if w > 0. && h > 0. {
                    window.paint_quad(fill(
                        Bounds::new(point(x + px(left), y + px(top)), size(px(w), px(h))),
                        color,
                    ));
                }
            };
            let unit = style.metrics.space().max(1.);
            let middle = height / 2.;
            // The pixel of a place of the snapshot's shape: a share of the track, no length is
            // computed here.
            let at = |place: u16| (width * f32::from(place) / f32::from(TRACK)).min(width - 1.);
            let mut dashes = |from: f32, to: f32, top: f32| {
                let mut x = from;
                while x + unit <= to {
                    rect(x, top, unit, 1.);
                    x += 2. * unit;
                }
            };
            match (kind, shape) {
                (MarkKind::ActionTick, _) => rect(
                    unit,
                    height * 0.19,
                    style.metrics.line() * 3.,
                    height * 0.62,
                ),
                (MarkKind::WaitGap, Some(s)) => {
                    rect(at(s.start), middle - unit / 2., 1., unit);
                    rect(at(s.end), middle - unit / 2., 1., unit);
                }
                (MarkKind::WindowBar, Some(s)) => {
                    if !s.lead {
                        dashes(at(s.origin), at(s.start), middle);
                    }
                    let from = at(if s.lead { s.origin } else { s.start });
                    rect(
                        from,
                        middle - unit * 1.5,
                        (at(s.end) - from).max(1.),
                        unit * 3.,
                    );
                    rect(at(s.start), middle - unit, 1., 2. * unit);
                }
                (MarkKind::Delay, Some(s)) => {
                    let mut dots = dashes;
                    dots(at(s.origin), at(s.start), middle);
                    rect(at(s.start), middle - unit, 1., 2. * unit);
                }
                // A slot's nominal bar (package SLOT-G): an outline from S to E, the plan's span
                // and not a measurement, with the grid's link at S when the slot follows the slot
                // before it.
                (MarkKind::SlotBar, Some(s)) => {
                    let (from, to) = (at(s.start), at(s.end));
                    let (top, h) = (middle - unit * 1.5, unit * 3.);
                    let w = (to - from).max(1.);
                    rect(from, top, w, 1.);
                    rect(from, top + h - 1., w, 1.);
                    rect(from, top, 1., h);
                    rect(to, top, 1., h);
                    if matches!(slot, Some(SlotMark::Nominal { grid: true })) {
                        rect(from, middle - unit * 2.5, 2., unit * 5.);
                    }
                }
                // An end read: its one read at the slot's end.
                (MarkKind::InsideWindow, Some(s)) if slot == Some(SlotMark::EndRead) => {
                    rect(at(s.end) - 1., middle - unit * 1.5, 3., unit * 3.);
                }
                (MarkKind::InsideWindow | MarkKind::AlwaysBand, Some(s)) => {
                    let from = at(if s.lead { s.origin } else { s.start });
                    rect(from, middle - unit, (at(s.end) - from).max(1.), 2. * unit);
                }
                // A `watch` of a test's head: it stands through the whole test.
                (MarkKind::AlwaysBand, None) => {
                    rect(unit, middle - unit, width - 2. * unit, 2. * unit)
                }
                (MarkKind::NeverHatch, shape) => {
                    let (from, to) = shape.map_or((unit, width - unit), |s| {
                        (at(if s.lead { s.origin } else { s.start }), at(s.end))
                    });
                    let mut at = from;
                    while at + unit < to {
                        for d in 0..(unit as usize) {
                            rect(at + d as f32, middle + unit / 2. - d as f32, 1., 1.);
                        }
                        at += 2. * unit;
                    }
                }
                (MarkKind::HoldMark, Some(s)) => {
                    let (from, to) = (at(s.start), at(s.end));
                    rect(from, middle - unit / 2., (to - from).max(1.), unit);
                    rect(from, middle - unit, 1., unit);
                    rect(to, middle - unit, 1., unit);
                }
                (MarkKind::ResourceLane, _) => {
                    let Some(lane) = lane else {
                        return;
                    };
                    let denom = nodes.max(1) as f32;
                    let left = width * lane.0 as f32 / denom;
                    let end = width * lane.1 as f32 / denom;
                    rect(left, middle, (end - left).max(1.), 2.);
                }
                // A length the plan does not know: no length is drawn; the label says `모름`.
                (MarkKind::WaitGap | MarkKind::WindowBar | MarkKind::Delay, None)
                | (MarkKind::InsideWindow | MarkKind::HoldMark | MarkKind::SlotBar, None) => {}
            }
        },
    )
    .w_full()
    .h_full()
    .flex_shrink_0();
    div()
        .size_full()
        .flex()
        .items_center()
        .gap(px(style.metrics.space()))
        .child(glyph)
        .into_any_element()
}

/// Marks of the diagram at the default UI size: the dash and its pitch of an unknown length, the
/// tick at its end, a legend sample's box and a window bar's height. Mark geometry, not spacing
/// steps.
const DASH: f32 = 2.;
const DASH_PITCH: f32 = 5.;
const END_TICK: f32 = 8.;
const SAMPLE_WIDTH: f32 = 18.;
const SAMPLE_HEIGHT: f32 = 9.;
const WINDOW_BAR: f32 = 11.;
/// The legend's flex basis, the width at which it wraps under the chain.
const LEGEND_BASIS: f32 = 385.;

#[cfg(test)]
mod tests {
    use super::{axis_caption, interior_labels};
    use hbs_ui::{UiLanguage, lane::Axis};

    /// The words of a slot's marks in both languages (package SLOT-G; ux 3 `명목`, `격자`,
    /// `{k}번째 사건`, `끝 읽기`, `슬롯 시작`). Catches a word written in one language only, the
    /// nominal word left off the bar (a plan span read as a measurement), and a grid slot that
    /// does not say so.
    #[test]
    fn the_slot_marks_words_are_ux_3_s_in_both_languages() {
        use crate::{MarkKind, MarkRecord, PlanAnchor, PlanInterval, SlotMark};
        let source = hbs_plan::SourceMap {
            file: 0,
            line: hbs_text::TextDocument::parse(b"slot 10 ms\n")
                .unwrap()
                .lines()[0]
                .id,
            range: hbs_text::ByteRange { start: 0, end: 10 },
        };
        let mark = |kind, interval, slot| MarkRecord {
            source,
            kind,
            label: std::sync::Arc::from(""),
            lane_span: None,
            interval,
            lane: None,
            shape: None,
            timeout_end: None,
            timeout_length: None,
            slot: Some(slot),
        };
        let bar = mark(
            MarkKind::SlotBar,
            Some(PlanInterval {
                anchor: PlanAnchor::SlotStart,
                length: hbs_plan::Length::Known(hbs_schema::Nanos(10_000_000)),
                delay: None,
                full: false,
            }),
            SlotMark::Nominal { grid: true },
        );
        let ordered = mark(MarkKind::InsideWindow, None, SlotMark::Ordered(3));
        let end = mark(MarkKind::InsideWindow, None, SlotMark::EndRead);
        for (lang, words) in [
            (
                UiLanguage::Korean,
                [
                    "슬롯 · 명목 · 계획 · 상대 · 기준 슬롯 시작 · 길이 10 ms · 격자",
                    "창 안 · 3번째 사건",
                    "끝 읽기",
                ],
            ),
            (
                UiLanguage::English,
                [
                    "Slot · Nominal · Plan · Relative · Anchor Slot start · Length 10 ms · Grid",
                    "Inside window · Event 3",
                    "End read",
                ],
            ),
        ] {
            for (mark, expected) in [&bar, &ordered, &end].into_iter().zip(words) {
                assert_eq!(super::mark_label(lang, mark, None).text(), expected);
            }
        }
    }

    #[test]
    fn five_second_plan_labels_every_interior_second_on_its_actual_axis() {
        let axis = Axis::new([200_000_000, 5_000_000_000], true);
        let expected: Vec<_> = (1..5).map(|s| (s, axis.place(s * 1_000_000_000))).collect();
        assert_eq!(interior_labels(&axis).collect::<Vec<_>>(), expected);
        assert_eq!(interior_labels(&Axis::new([200_000_000], false)).count(), 0);
    }

    /// The axis words in both languages: a proportional axis without a lead, and a logarithmic
    /// one with the hatched lead of an action's own time. Catches a caption in one language,
    /// a scale word that does not follow the axis, and a lead left unnamed.
    #[test]
    fn the_axis_words_name_the_scale_the_span_and_the_lead_in_both_languages() {
        let plain = Axis::new([200_000_000, 1_000_000_000], false);
        let wide = Axis::new([1_000_000, 10_000_000_000], true);
        assert_eq!(
            axis_caption(UiLanguage::Korean, &plain),
            "계획 · 상대 · 비례 축 · 기준 ━ 1 s"
        );
        assert_eq!(
            axis_caption(UiLanguage::English, &plain),
            "Plan · Relative · Proportional axis · Anchor ━ 1 s"
        );
        assert_eq!(
            axis_caption(UiLanguage::Korean, &wide),
            "계획 · 상대 · 로그 축 · 기준 ━ 10 s · 빗금: 지령부터 응답까지, 모름(장비 동작)"
        );
        assert_eq!(
            axis_caption(UiLanguage::English, &wide),
            "Plan · Relative · Logarithmic axis · Anchor ━ 10 s · Hatched: Command to response, Unknown (device action)"
        );
        // The head's chunks (package FU3-PLAN): the span with its unit and the reason with its
        // state are one chunk each, and the hatching's words are apart from the axis's.
        let (main, lead) = super::axis_words(UiLanguage::Korean, &wide);
        assert_eq!(main.chunks(), ["상대 ·", "로그", "축 ·", "기준 ━", "10 s"]);
        assert_eq!(
            lead.map(|lead| lead.text()).as_deref(),
            Some("빗금: 지령부터 응답까지, 모름(장비 동작)")
        );
        assert_eq!(super::axis_words(UiLanguage::Korean, &plain).1, None);
    }
}
