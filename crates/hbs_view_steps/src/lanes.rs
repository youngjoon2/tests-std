//! The window lanes of each card (contract 56 3.1, package FX-LANE). They are built with the card
//! rows, off the foreground, from the plan's values only: the anchor, the delay, the length and
//! the loops around the window. A value the plan does not know builds no lane.
use std::sync::Arc;

use gpui::SharedString;
use hbs_plan::{Length, LengthUnknown, ProjectedWindow, SourceMap, WindowAnchor};
use hbs_text::LineId;
use hbs_ui::lane::{Axis, LaneShape, LaneStart};

/// The lanes of one card on its one axis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardLanes {
    /// The card's line.
    pub card: SourceMap,
    /// The one axis of the card's lanes. Its lengths are nanoseconds from each lane's anchor;
    /// two lanes under the same line share the anchor itself.
    pub axis: Axis,
    /// The axis in words: the position `계획`, the clock `상대`, the scale and the span, and the
    /// hatched lead when a lane starts at the sending of its action.
    pub caption: SharedString,
    /// The lanes in the order of the card's lines.
    pub lanes: Arc<[WindowLane]>,
}

/// The lane of one window of a card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowLane {
    /// The `within` line.
    pub source: SourceMap,
    /// The line the window is under (an action, a `start`, a `call`); `None` for a window at a
    /// block place.
    pub owner: Option<SourceMap>,
    /// The words of the row: the owner's source, then the window's.
    pub label: SharedString,
    /// The loops around the window, outermost first, as the plan writes them: the lane is the
    /// same in each of their rounds. A running round (`37/1000`) is the run's, not the plan's.
    pub rounds: Option<SharedString>,
    pub drawn: LaneDrawn,
    /// Required condition durations and their own source lines.
    pub holds: Arc<[(SourceMap, Length)]>,
}

/// What a lane shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaneDrawn {
    /// The plan knows both ends: the shape on the card's axis and the chip's words.
    Known {
        shape: LaneShape,
        chip: SharedString,
    },
    /// The plan does not know an end (a value a name gives at run time): no lane is built. The
    /// words are the window's span with the unknown value as `모름(이유)`; the row keeps the
    /// window's source.
    Unknown { words: SharedString },
}

/// A lane while the card is built: its ends when the plan knows them.
pub(crate) struct Pending {
    source: SourceMap,
    owner: Option<SourceMap>,
    label: String,
    rounds: Option<String>,
    ends: Option<(LaneStart, u64)>,
    holds: Arc<[(SourceMap, Length)]>,
    span: String,
}

/// The words of a window's span: its start (the delay, or `기준` without one), its end and
/// `full` (`200 ms ━ 1 s · full`). An unknown value is `모름(이유)`.
pub(crate) fn window_span(lang: hbs_ui::UiLanguage, window: &ProjectedWindow) -> String {
    let length = |value| hbs_workspace::plan_length_text_in(value, crate::model_language(lang));
    let start = window
        .delay
        .map_or_else(|| lang.label("Anchor", "기준").to_owned(), length);
    format!(
        "{start} ━ {}{}",
        length(window.length),
        if window.full { " · full" } else { "" }
    )
}

/// The lane of `window` under `owner`, inside the loops `rounds`.
pub(crate) fn pending(
    lang: hbs_ui::UiLanguage,
    window: &ProjectedWindow,
    owner: Option<SourceMap>,
    label: String,
    rounds: &[String],
) -> Pending {
    // Under an action or a `start` a window without a delay starts when the action is sent,
    // before its reply by a time the plan does not know (design 6.5).
    let start = match window.delay {
        None if window.anchor == WindowAnchor::Action => Some(LaneStart::Lead),
        None => Some(LaneStart::At(0)),
        Some(Length::Known(delay)) => Some(LaneStart::At(delay.0)),
        Some(Length::Unknown(_)) => None,
    };
    let end = match window.length {
        Length::Known(end) => Some(end.0),
        Length::Unknown(_) => None,
    };
    Pending {
        source: window.source,
        owner,
        label,
        rounds: (!rounds.is_empty()).then(|| {
            hbs_ui::ui_format!(lang, "{} · each round", "{} · 각 회차", rounds.join(" › "))
        }),
        ends: start.zip(end),
        holds: window
            .marks
            .iter()
            .filter_map(|m| match m.mode {
                hbs_plan::MarkMode::Expect { hold: Some(length) } => Some((m.source, length)),
                _ => None,
            })
            .collect(),
        span: window_span(lang, window),
    }
}

/// The lanes of the card `card` on one axis: the lengths of its known lanes, with a lead when
/// one starts at the sending of its action.
pub(crate) fn card_lanes(
    lang: hbs_ui::UiLanguage,
    card: SourceMap,
    pending: Vec<Pending>,
) -> CardLanes {
    let known = || pending.iter().filter_map(|lane| lane.ends);
    let lead = known().any(|(start, _)| start == LaneStart::Lead);
    let axis = Axis::new(
        known().flat_map(|(start, end)| {
            let start = match start {
                LaneStart::At(start) => start,
                LaneStart::Lead => 0,
            };
            [start, end]
        }),
        lead,
    );
    let mut caption = lang
        .label("Window lanes · Plan · Relative", "창 레인 · 계획 · 상대")
        .to_owned();
    if known().next().is_some() {
        let length = |value| hbs_workspace::plan_length_text_in(value, crate::model_language(lang));
        let scale = axis.scale().label(lang);
        caption.push_str(&hbs_ui::ui_format!(
            lang,
            " · {scale} · Anchor ━ {}",
            " · {scale} · 기준 ━ {}",
            length(Length::Known(hbs_schema::Nanos(axis.span())))
        ));
        if lead {
            caption.push_str(&hbs_ui::ui_format!(
                lang,
                " · Hatched: command to response, {}",
                " · 빗금: 지령부터 응답까지, {}",
                length(Length::Unknown(LengthUnknown::Action))
            ));
        }
    }
    let lanes = pending
        .into_iter()
        .map(|lane| WindowLane {
            source: lane.source,
            owner: lane.owner,
            label: lane.label.into(),
            rounds: lane.rounds.map(SharedString::from),
            holds: lane.holds,
            drawn: match lane.ends {
                Some((start, end)) => LaneDrawn::Known {
                    shape: axis.shape(start, end),
                    chip: lane.span.into(),
                },
                None => LaneDrawn::Unknown {
                    words: lane.span.into(),
                },
            },
        })
        .collect();
    CardLanes {
        card,
        axis,
        caption: caption.into(),
        lanes,
    }
}

/// The card lanes of a document, by the card's line.
pub(crate) type LanesByCard = std::collections::HashMap<LineId, Arc<CardLanes>>;

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_schema::Nanos;
    use hbs_text::TextDocument;
    use hbs_ui::UiLanguage;

    fn window(delay: Option<Length>, length: Length) -> ProjectedWindow {
        let document = TextDocument::parse(b"within 1 s\n").unwrap();
        let line = &document.lines()[0];
        ProjectedWindow {
            step: hbs_schema::StepRef {
                input: hbs_schema::Digest::new(
                    "sha256:0000000000000000000000000000000000000000000000000000000000000000",
                )
                .unwrap(),
                line: 1,
                path: vec![],
            },
            source: SourceMap {
                file: 0,
                line: line.id,
                range: line.content,
            },
            anchor: WindowAnchor::Action,
            delay,
            length,
            full: false,
            marks: vec![],
        }
    }

    /// The words of the lane pane in both languages: the axis line, the loops of a lane, a
    /// chip and the unknown value's words. Catches a word written in one language only.
    #[test]
    fn the_lane_words_are_in_both_languages() {
        let sent = window(None, Length::Known(Nanos(3_000_000_000)));
        let named = window(
            None,
            Length::Unknown(LengthUnknown::Slot(hbs_plan::SlotId(2))),
        );
        for (lang, loops, caption, rounds, unknown) in [
            (
                UiLanguage::Korean,
                "반복 3",
                "창 레인 · 계획 · 상대 · 비례 축 · 기준 ━ 3 s · 빗금: 지령부터 응답까지, 모름(장비 동작)",
                "반복 3 · 각 회차",
                "기준 ━ 모름(슬롯 2)",
            ),
            (
                UiLanguage::English,
                "Repeat 3",
                "Window lanes · Plan · Relative · Proportional axis · Anchor ━ 3 s · Hatched: command to response, Unknown (device action)",
                "Repeat 3 · each round",
                "Anchor ━ Unknown (slot 2)",
            ),
        ] {
            let lanes = card_lanes(
                lang,
                sent.source,
                vec![
                    pending(lang, &sent, None, "within 3 s".into(), &[loops.to_owned()]),
                    pending(lang, &named, None, "within $t".into(), &[]),
                ],
            );
            assert_eq!(lanes.caption.as_ref(), caption);
            assert_eq!(lanes.lanes[0].rounds.as_deref(), Some(rounds));
            assert_eq!(lanes.lanes[1].rounds, None);
            assert_eq!(
                lanes.lanes[1].drawn,
                LaneDrawn::Unknown {
                    words: unknown.into()
                }
            );
            let LaneDrawn::Known { chip, .. } = &lanes.lanes[0].drawn else {
                panic!("the known lane has no shape")
            };
            assert_eq!(
                chip.as_ref(),
                match lang {
                    UiLanguage::Korean => "기준 ━ 3 s",
                    UiLanguage::English => "Anchor ━ 3 s",
                }
            );
        }
        // Only unknown lanes: no axis words beyond the position and the clock.
        let lanes = card_lanes(
            UiLanguage::Korean,
            named.source,
            vec![pending(
                UiLanguage::Korean,
                &named,
                None,
                "within $t".into(),
                &[],
            )],
        );
        assert_eq!(lanes.caption.as_ref(), "창 레인 · 계획 · 상대");
        assert_eq!(lanes.axis.span(), 0);
    }
}
