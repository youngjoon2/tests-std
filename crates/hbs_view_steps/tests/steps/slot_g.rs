//! Package SLOT-G (ADR 0067; design 6.10 「카드」, `hbs_view_steps.md` 「SLOT-G」): a step with
//! `slot W` has its slot length chip on its card and in the chosen card's head, its slot's lane
//! across the step on the card's axis (the nominal span, `명목`), the grid's mark that links it to
//! the slot before, an end read's mark at the lane's end, the `slot` line as the step's first row
//! with the words of its span and anchor, and the lines of an ordered expectation numbered by
//! their place (`k번째 사건`). The projection is by hand; nothing here is a measurement.

use super::{open, publish, wait};
use gpui::TestAppContext;
use hbs_plan::step_slot::PlannedAnchor;
use hbs_plan::{
    Length, LengthUnknown, MarkMode, Projected, ProjectedAction, ProjectedKind, ProjectedMark,
    ProjectedSlot, SourceMap,
};
use hbs_schema::Nanos;
use hbs_text::Line;
use hbs_view_steps::LaneDrawn;

const MS: u64 = 1_000_000;

/// Two slot steps: `One` of 10 ms (the first of its chain) with an ordered expectation of two
/// lines and an end read under its `slot` line and an action after it; `Two` of 20 ms on the
/// grid after it, which only holds.
const SLOTS: &str = "uses can BUS_A\nuses can BUS_B\nuses supply main\ntest Slots\n  on fail continue\n  step One\n    slot 10 ms\n      expect BUS_B.frame id=0x100 == hex\"01\"\n        then BUS_B.frame id=0x100 == hex\"02\"\n      expect main.output == on at end\n    BUS_A.send id=0x100 data=hex\"01\"\n  step Two\n    slot 20 ms\n    main.off\n";

fn source(line: &Line) -> SourceMap {
    SourceMap {
        file: 0,
        line: line.id,
        range: line.content,
    }
}

fn mark(line: &Line, mode: MarkMode) -> ProjectedMark {
    ProjectedMark {
        step: wait(line, 0).step,
        source: source(line),
        mode,
    }
}

fn action(line: &Line, role: &str, verb: &str) -> Projected {
    let mut part = wait(line, 0);
    part.kind = ProjectedKind::Action(ProjectedAction {
        role: hbs_schema::fixtures::name(role),
        vendor: None,
        verb: hbs_schema::fixtures::name(verb),
        length: Length::Unknown(LengthUnknown::Action),
        windows: vec![],
    });
    part
}

fn step(line: &Line, title: &str, slot: ProjectedSlot, parts: Vec<Projected>) -> Projected {
    let mut part = wait(line, 0);
    part.kind = ProjectedKind::Step {
        title: Some(title.into()),
        slot: Some(slot),
        parts,
    };
    part
}

/// The hand projection of [`SLOTS`] (lines by their 0-based index).
fn projection(lines: &[Line]) -> hbs_plan::Projection {
    let one = step(
        &lines[5],
        "One",
        ProjectedSlot {
            source: source(&lines[6]),
            length: Length::Known(Nanos(10 * MS)),
            anchor: PlannedAnchor::Start,
            from: Length::Known(Nanos(0)),
            marks: vec![
                mark(&lines[7], MarkMode::Ordered { ordinal: 1 }),
                mark(&lines[8], MarkMode::Ordered { ordinal: 2 }),
                mark(&lines[9], MarkMode::EndRead),
            ],
        },
        vec![action(&lines[10], "BUS_A", "send")],
    );
    let two = step(
        &lines[11],
        "Two",
        ProjectedSlot {
            source: source(&lines[12]),
            length: Length::Known(Nanos(20 * MS)),
            anchor: PlannedAnchor::Grid,
            from: Length::Known(Nanos(10 * MS)),
            marks: vec![],
        },
        vec![action(&lines[13], "main", "off")],
    );
    super::only(vec![one, two])
}

fn painted(h: &mut crate::support::Harness<hbs_view_steps::StepsView>, selector: &str) -> bool {
    let selector: &'static str = Box::leak(selector.to_owned().into_boxed_str());
    h.cx.debug_bounds(selector).is_some()
}

/// Criterion 2 (design 6.10 「카드」): the chosen card `One` has its slot's lane, the nominal span
/// [0, 10 ms] that is the card's whole axis, with its chip `명목 · 10 ms`, the anchor `첫 슬롯` and
/// an end read's mark at its end; the cards have their slot chips (`격자 · 명목 · 20 ms` for the
/// grid's slot); `Two` draws the grid's mark; the rows say the slot's span and the places of the
/// ordered lines, in both languages. Catches a slot step drawn as a plain card (no lane, no chip,
/// the `slot` line and its lines missing from the rows, as before SLOT-G), the span drawn from a
/// window's anchor or as a measurement, the grid's link missing, an end read drawn as a window
/// line, and the ordered lines without their places.
#[gpui::test]
fn a_slot_step_draws_its_nominal_span_its_chip_and_its_lines(cx: &mut TestAppContext) {
    let mut h = open(cx, SLOTS.as_bytes());
    let snapshot = h.snapshot();
    let lines = snapshot.text.lines();
    publish(&mut h, projection(lines));
    assert!(painted(&mut h, "slot-chip:0:명목 · 10 ms"));
    assert!(painted(&mut h, "slot-chip:1:격자 · 명목 · 20 ms"));
    let send = lines[10].id;
    assert!(
        h.update(|view, window, cx| view.select_line(send, window, cx))
            .is_ok()
    );
    h.draw();
    let frame = h.frame(|view, cx| view.frame(cx));
    assert_eq!(frame.card, Some(lines[5].id));
    let lanes = frame
        .lanes
        .unwrap_or_else(|| panic!("the slot card has no lanes"));
    assert_eq!(lanes.axis.span(), 10 * MS);
    assert!(lanes.lanes.is_empty());
    let slot = lanes.slot.clone().unwrap_or_else(|| panic!("no slot lane"));
    assert_eq!(slot.source.line, lines[6].id);
    assert_eq!(slot.label.as_ref(), "slot 10 ms");
    assert!(!slot.grid);
    assert_eq!(slot.anchor.as_ref(), "첫 슬롯");
    let LaneDrawn::Known { shape, chip } = &slot.drawn else {
        panic!("the slot's span is known: {:?}", slot.drawn)
    };
    assert_eq!((shape.start, shape.end), (0, hbs_ui::lane::TRACK));
    assert_eq!(chip.as_ref(), "명목 · 10 ms");
    assert_eq!(
        slot.end_reads.iter().map(|s| s.line).collect::<Vec<_>>(),
        [lines[9].id]
    );
    assert_eq!(
        slot.ordered
            .iter()
            .map(|(s, k)| (s.line, *k))
            .collect::<Vec<_>>(),
        [(lines[7].id, 1), (lines[8].id, 2)]
    );
    for selector in [
        "steps-slot-lane",
        "slot-lane-nominal",
        "slot-lane-end-read:0",
        "slot-lane-chip:명목 · 10 ms",
        "steps-chosen-slot-chip",
        "text:slot 10 ms",
    ] {
        assert!(painted(&mut h, selector), "{selector}");
    }
    assert!(!painted(&mut h, "slot-lane-grid"));
    // The nominal span ends where the axis ends: at the chip's right edge.
    let nominal = h.cx.debug_bounds("slot-lane-nominal").unwrap();
    let chip = h.cx.debug_bounds("slot-lane-chip:명목 · 10 ms").unwrap();
    assert!((nominal.right() - chip.right()).abs() <= gpui::px(1.));
    // The `slot` line is a row of the card with the words of its span; the ordered lines and
    // the end read say their places.
    for (line, korean, english) in [
        (
            6,
            "명목 · 계획 · 상대 · 기준 슬롯 시작 · 길이 10 ms · 첫 슬롯",
            "Nominal · Plan · Relative · Anchor Slot start · Length 10 ms · First slot",
        ),
        (7, "expect · 1번째 사건", "expect · Event 1"),
        (8, "then · 2번째 사건", "then · Event 2"),
        (9, "expect at end · 끝 읽기", "expect at end · End read"),
    ] {
        let id = lines[line].id;
        assert!(
            h.update(|view, window, cx| view.select_line(id, window, cx))
                .is_ok()
        );
        for (lang, words) in [
            (hbs_ui::UiLanguage::Korean, korean),
            (hbs_ui::UiLanguage::English, english),
        ] {
            h.appearance
                .update(&mut h.cx, |a, cx| a.set_language(lang, cx));
            h.draw();
            assert!(painted(&mut h, &format!("text:{words}")), "{words}");
        }
        h.appearance.update(&mut h.cx, |a, cx| {
            a.set_language(hbs_ui::UiLanguage::Korean, cx)
        });
        h.draw();
    }
    // The grid's slot: its mark, its anchor from the chain's first slot.
    let off = lines[13].id;
    assert!(
        h.update(|view, window, cx| view.select_line(off, window, cx))
            .is_ok()
    );
    h.draw();
    let frame = h.frame(|view, cx| view.frame(cx));
    assert_eq!(frame.card, Some(lines[11].id));
    let slot = frame
        .lanes
        .and_then(|lanes| lanes.slot.clone())
        .unwrap_or_else(|| panic!("no slot lane"));
    assert!(slot.grid);
    assert_eq!(slot.anchor.as_ref(), "격자 · 첫 슬롯 시작 뒤 10 ms");
    assert!(slot.end_reads.is_empty());
    assert!(painted(&mut h, "slot-lane-grid"));
    assert!(!painted(&mut h, "slot-lane-end-read:0"));
    h.finish();
}
