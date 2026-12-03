//! The window lanes of each card (contract 56 3.1, package FX-LANE). They are built with the card
//! rows, off the foreground, from the plan's values only: the anchor, the delay, the length and
//! the loops around the window. A value the plan does not know builds no lane.
use std::sync::Arc;

use gpui::SharedString;
use hbs_plan::{Length, ProjectedWindow, SourceMap, WindowAnchor};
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
    /// The slot of the card's step (ADR 0067, package SLOT-G): its nominal span across the step on
    /// the same axis. `None` for a card without `slot W`.
    pub slot: Option<SlotLane>,
}

/// The lane of a step's slot (ADR 0067, design 6.10 「카드」; package SLOT-G). The plan's values
/// only: the nominal span [S, S + W] from the slot's start S, named `명목` (`ux.md` 3), never a
/// measurement. What the run measured of it is in the results (the record's `slot` line).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotLane {
    /// The `slot` line.
    pub source: SourceMap,
    /// The `slot` line's source.
    pub label: SharedString,
    /// The slot follows the slot before it on the grid (its S is that slot's nominal end): the
    /// lane draws the mark that links it to the slot before.
    pub grid: bool,
    /// Where the slot starts, in `ux.md` 3's words: `첫 슬롯`, or `격자` with the start from the
    /// first slot of the chain (`격자 · 첫 슬롯 시작 뒤 10 ms`), the plan's `from`.
    pub anchor: SharedString,
    /// The nominal span with its length chip `명목 · 10 ms`, or `명목 · 모름(이유)` when the plan
    /// does not know W (no lane is built).
    pub drawn: LaneDrawn,
    /// The lines under the slot that read at its end, `expect … at end`: each a mark at the lane's
    /// end.
    pub end_reads: Arc<[SourceMap]>,
    /// The lines of ordered expectations under the slot with their places, `k번째 사건`.
    pub ordered: Arc<[(SourceMap, u32)]>,
}

/// A step's slot while the card is built.
pub(crate) struct PendingSlot {
    source: SourceMap,
    label: String,
    grid: bool,
    anchor: String,
    length: Length,
    end_reads: Vec<SourceMap>,
    ordered: Vec<(SourceMap, u32)>,
}

/// The words of a slot's nominal span in the plan (`ux.md` 3: `명목`, `슬롯 시작`), as the row's
/// detail and the diagram's bar say it: `명목 · 계획 · 상대 · 기준 슬롯 시작 · 길이 10 ms`.
pub(crate) fn slot_words(lang: hbs_ui::UiLanguage, length: Length) -> hbs_plan::words::Words {
    let language = crate::model_language(lang);
    hbs_plan::words::Words::new()
        .word(hbs_schema::language::StatusWord::Nominal.text(language))
        .and(hbs_plan::words::interval(
            hbs_schema::language::StatusWord::SlotStart,
            length,
            language,
        ))
}

/// Where a slot starts in the plan, in `ux.md` 3's words: `첫 슬롯`, or `격자` with the plan's
/// start from the chain's first slot.
pub(crate) fn slot_anchor(lang: hbs_ui::UiLanguage, slot: &hbs_plan::ProjectedSlot) -> String {
    use hbs_schema::language::StatusWord;
    let language = crate::model_language(lang);
    match slot.anchor {
        hbs_plan::step_slot::PlannedAnchor::Start => StatusWord::FirstSlot.text(language).into(),
        hbs_plan::step_slot::PlannedAnchor::Grid => {
            let from = hbs_plan::words::length(slot.from, language);
            hbs_ui::ui_format!(
                lang,
                "{} · {from} after the first slot's start",
                "{} · 첫 슬롯 시작 뒤 {from}",
                StatusWord::Grid.text(language)
            )
        }
    }
}

/// The slot of a step while its card is built: its line, its anchor, its length and the marks
/// under it that the lane draws.
pub(crate) fn pending_slot(
    lang: hbs_ui::UiLanguage,
    slot: &hbs_plan::ProjectedSlot,
    label: String,
) -> PendingSlot {
    let mut end_reads = Vec::new();
    let mut ordered = Vec::new();
    for mark in &slot.marks {
        match mark.mode {
            hbs_plan::MarkMode::EndRead => end_reads.push(mark.source),
            hbs_plan::MarkMode::Ordered { ordinal } => ordered.push((mark.source, ordinal)),
            _ => {}
        }
    }
    PendingSlot {
        source: slot.source,
        label,
        grid: slot.anchor == hbs_plan::step_slot::PlannedAnchor::Grid,
        anchor: slot_anchor(lang, slot),
        length: slot.length,
        end_reads,
        ordered,
    }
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
    let length = |value| hbs_plan::words::length(value, crate::model_language(lang));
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

/// The lanes of the card `card` on one axis: the lengths of its known lanes and of its slot's
/// nominal span, with a lead when one starts at the sending of its action.
pub(crate) fn card_lanes(
    lang: hbs_ui::UiLanguage,
    card: SourceMap,
    pending: Vec<Pending>,
    slot: Option<PendingSlot>,
) -> CardLanes {
    let slot_end = slot.as_ref().and_then(|slot| match slot.length {
        Length::Known(length) => Some(length.0),
        Length::Unknown(_) => None,
    });
    let known = || {
        pending
            .iter()
            .filter_map(|lane| lane.ends)
            .chain(slot_end.map(|end| (LaneStart::At(0), end)))
    };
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
        let language = crate::model_language(lang);
        let scale = axis.scale().label(lang);
        caption.push_str(&hbs_ui::ui_format!(
            lang,
            " · {scale} · Anchor ━ {}",
            " · {scale} · 기준 ━ {}",
            hbs_plan::words::length(Length::Known(hbs_schema::Nanos(axis.span())), language)
        ));
        if lead {
            // The hatching's words, the same as the diagram's (package FU3-PLAN).
            caption.push_str(" · ");
            caption.push_str(&hbs_plan::words::hatched(language).text());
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
    let slot = slot.map(|slot| {
        let language = crate::model_language(lang);
        let nominal = hbs_schema::language::StatusWord::Nominal.text(language);
        let words = format!(
            "{nominal} · {}",
            hbs_plan::words::length(slot.length, language)
        );
        SlotLane {
            source: slot.source,
            label: slot.label.into(),
            grid: slot.grid,
            anchor: slot.anchor.into(),
            drawn: match slot_end {
                Some(end) => LaneDrawn::Known {
                    shape: axis.shape(LaneStart::At(0), end),
                    chip: words.into(),
                },
                None => LaneDrawn::Unknown {
                    words: words.into(),
                },
            },
            end_reads: slot.end_reads.into(),
            ordered: slot.ordered.into(),
        }
    });
    CardLanes {
        card,
        axis,
        caption: caption.into(),
        lanes,
        slot,
    }
}

/// The card lanes of a document, by the card's line.
pub(crate) type LanesByCard = std::collections::HashMap<LineId, Arc<CardLanes>>;

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_plan::LengthUnknown;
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
                "Window lanes · Plan · Relative · Proportional axis · Anchor ━ 3 s · Hatched: Command to response, Unknown (device action)",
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
                None,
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
            None,
        );
        assert_eq!(lanes.caption.as_ref(), "창 레인 · 계획 · 상대");
        assert_eq!(lanes.axis.span(), 0);
        assert_eq!(lanes.slot, None);
    }

    /// A slot of 10 ms on the grid with a window of 3 ms under its action, in both languages
    /// (package SLOT-G): the slot's lane is the nominal span [0, 10 ms] on the card's one axis,
    /// which the window shares, with its chip `명목 · 10 ms`; its anchor says the grid and its
    /// start from the chain's first slot; its end reads and ordered lines keep their lines and
    /// places. A slot whose length a name gives builds no lane and says `모름`. Catches the slot
    /// left off the axis (the window alone would be the axis's span), its span drawn from the
    /// window's anchor, a grid slot said to be a first slot, and an unknown length drawn as zero.
    #[test]
    fn a_slot_is_its_nominal_span_on_the_cards_axis() {
        use hbs_plan::step_slot::PlannedAnchor;
        let ms = |n: u64| Length::Known(Nanos(n * 1_000_000));
        let window = window(None, ms(3));
        let line = |at: u32| SourceMap {
            file: 0,
            line: window.source.line,
            range: hbs_text::ByteRange {
                start: at as usize,
                end: at as usize + 1,
            },
        };
        let mark = |at, mode| hbs_plan::ProjectedMark {
            step: window.step.clone(),
            source: line(at),
            mode,
        };
        let slot = |length, anchor| hbs_plan::ProjectedSlot {
            source: line(0),
            length,
            anchor,
            from: ms(10),
            marks: vec![
                mark(1, hbs_plan::MarkMode::Ordered { ordinal: 1 }),
                mark(2, hbs_plan::MarkMode::Ordered { ordinal: 2 }),
                mark(3, hbs_plan::MarkMode::EndRead),
                mark(4, hbs_plan::MarkMode::Expect { hold: None }),
            ],
        };
        for (lang, chip, anchor) in [
            (
                UiLanguage::Korean,
                "명목 · 10 ms",
                "격자 · 첫 슬롯 시작 뒤 10 ms",
            ),
            (
                UiLanguage::English,
                "Nominal · 10 ms",
                "Grid · 10 ms after the first slot's start",
            ),
        ] {
            let lanes = card_lanes(
                lang,
                window.source,
                vec![pending(lang, &window, None, "within 3 ms".into(), &[])],
                Some(pending_slot(
                    lang,
                    &slot(ms(10), PlannedAnchor::Grid),
                    "slot 10 ms".into(),
                )),
            );
            assert_eq!(lanes.axis.span(), 10_000_000);
            let slot = lanes.slot.unwrap_or_else(|| panic!("no slot lane"));
            assert_eq!(slot.label.as_ref(), "slot 10 ms");
            assert!(slot.grid);
            assert_eq!(slot.anchor.as_ref(), anchor);
            assert_eq!(
                slot.drawn,
                LaneDrawn::Known {
                    shape: lanes.axis.shape(LaneStart::At(0), 10_000_000),
                    chip: chip.into()
                }
            );
            assert_eq!(&*slot.end_reads, [line(3)]);
            assert_eq!(&*slot.ordered, [(line(1), 1), (line(2), 2)]);
        }
        let first = pending_slot(
            UiLanguage::Korean,
            &slot(
                Length::Unknown(hbs_plan::LengthUnknown::Slot(hbs_plan::SlotId(1))),
                PlannedAnchor::Start,
            ),
            "slot $w".into(),
        );
        let lanes = card_lanes(UiLanguage::Korean, window.source, vec![], Some(first));
        let slot = lanes.slot.unwrap_or_else(|| panic!("no slot lane"));
        assert!(!slot.grid);
        assert_eq!(slot.anchor.as_ref(), "첫 슬롯");
        assert_eq!(
            slot.drawn,
            LaneDrawn::Unknown {
                words: "명목 · 모름(슬롯 1)".into()
            }
        );
        assert_eq!(lanes.axis.span(), 0);
        assert_eq!(
            slot_words(UiLanguage::Korean, Length::Known(Nanos(10_000_000))).text(),
            "명목 · 계획 · 상대 · 기준 슬롯 시작 · 길이 10 ms"
        );
        assert_eq!(
            slot_words(UiLanguage::English, Length::Known(Nanos(10_000_000))).text(),
            "Nominal · Plan · Relative · Anchor Slot start · Length 10 ms"
        );
    }
}
