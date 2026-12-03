//! Record version 6 (contract change SLOT-C, package SLOT-N2, ADR 0067; `hbs_record.md` "기록
//! 판 6", `hbs_wire.md` "SLOT-C"): every hand line of `fixtures/s13/slot/record6/v6.lines` reads
//! without an unknown member and writes back to its hand bytes; the `slot` line's members read
//! as their values, and the shapes the contract excludes are refused with their member. No codec
//! made these bytes.

use hbs_record::version6::{OverrunCause, SlotAnchor};
use hbs_record::{EventBody, Mode, VerdictNote};
use hbs_schema::{Nanos, UnitTable};
use hbs_wire::WireError;
use hbs_wire::record::{decode_line, encode_line};

const V6: &str = include_str!("../../../../fixtures/s13/slot/record6/v6.lines");

fn lines() -> Vec<&'static str> {
    let mut lines = V6.lines();
    assert_eq!(lines.next(), Some("hbs-lines 1 record"));
    lines.collect()
}

/// Every line, the header of version 6 first, reads with nothing unknown and writes back to its
/// bytes: the ten `slot` lines (five anchors, the four causes of an overrun, a cut slot), the
/// ordered lines with their `ordinal`, the two end reads with `read_late` and the overrun notes
/// after `stimulus_unconfirmed`. Catches a member written in another place (`ordinal` after
/// `window`, `read_late` after `through`), a member dropped on reading, a note order turned, and
/// a `slot` line read as another kind.
#[test]
fn every_line_of_version_6_reads_and_writes_as_its_hand_bytes() {
    let lines = lines();
    assert_eq!(lines.len(), 19);
    assert!(lines[0].contains("\"record\":6"));
    let mut counted = (0, 0, 0, 0);
    for line in &lines {
        let read = decode_line(line, &UnitTable::product())
            .unwrap_or_else(|error| panic!("{error:?}: {line}"));
        assert!(read.unknown_fields.is_empty(), "{line}");
        let written = encode_line(&read.value, &UnitTable::product())
            .unwrap_or_else(|error| panic!("{error:?}: {line}"));
        assert_eq!(written, *line);
        match &read.value.body {
            EventBody::Slot(_) => counted.0 += 1,
            EventBody::Verdict(verdict) => {
                if verdict.ordinal.is_some() {
                    counted.1 += 1;
                }
                if verdict.mode == Mode::ExpectAtEnd {
                    assert!(verdict.read_late.is_some(), "{line}");
                    counted.2 += 1;
                }
                if verdict.notes.contains(&VerdictNote::SlotOverrun) {
                    counted.3 += 1;
                }
            }
            _ => {}
        }
    }
    assert_eq!(counted, (10, 4, 2, 3));
}

/// The `slot` lines read as their values: the anchors in the file's order, the nominal interval
/// and the hold, each cause of an overrun with the line it names only for `lines` and
/// `prepare`, and the cut slot with neither. Catches a spelling read as another, `held_to` and
/// `overrun` swapped, and an overrun's line lost.
#[test]
fn the_slot_lines_read_as_their_values() {
    let slots: Vec<_> = lines()
        .iter()
        .filter_map(|line| match decode_line(line, &UnitTable::product()) {
            Ok(read) => match read.value.body {
                EventBody::Slot(slot) => Some(slot),
                _ => None,
            },
            Err(error) => panic!("{error:?}"),
        })
        .collect();
    let anchors: Vec<SlotAnchor> = slots.iter().map(|slot| slot.anchor).collect();
    assert_eq!(
        anchors,
        [
            SlotAnchor::Start,
            SlotAnchor::Grid,
            SlotAnchor::Start,
            SlotAnchor::AfterOverrun,
            SlotAnchor::Start,
            SlotAnchor::Grid,
            SlotAnchor::Start,
            SlotAnchor::AfterPause,
            SlotAnchor::AfterEndRead,
            SlotAnchor::Start,
        ]
    );
    assert_eq!(slots[0].length, 10_000_000);
    assert_eq!(slots[0].nominal.end, Nanos(10_000_000));
    assert_eq!(slots[0].held_to, Some(Nanos(10_001_000)));
    let overruns: Vec<(u64, OverrunCause, Option<u32>)> = slots
        .iter()
        .filter_map(|slot| slot.overrun.as_ref())
        .map(|overrun| {
            (
                overrun.by,
                overrun.cause,
                overrun.step.as_ref().map(|step| step.line),
            )
        })
        .collect();
    assert_eq!(
        overruns,
        [
            (2_000_000, OverrunCause::Lines, Some(10)),
            (1_000_000, OverrunCause::Prepare, Some(12)),
            (1_000_000, OverrunCause::Arrival, None),
            (5_000_000, OverrunCause::Paused, None),
        ]
    );
    let cut = &slots[9];
    assert_eq!((cut.held_to, cut.overrun.is_none()), (None, true));
}

/// The shapes `hbs_wire.md` "SLOT-C" excludes are refused with their member: `held_to` with
/// `overrun`, an overrun of `lines` without its line and one of `arrival` with one, an
/// `ordinal` of 0, an anchor of no spelling. Catches a slot line both kept and overran, an
/// overrun naming no line where one ran, and an ordinal counted from 0.
#[test]
fn the_shapes_version_6_excludes_are_refused() {
    let lines = lines();
    let held = lines
        .iter()
        .find(|line| line.contains("\"held_to\":10001000"))
        .unwrap_or_else(|| panic!("the first slot line"));
    let units = UnitTable::product();
    let refused = |line: &str| decode_line(line, &units).err();
    let both = held.replace(
        "\"held_to\":10001000,",
        "\"held_to\":10001000,\"overrun\":{\"by\":1,\"cause\":\"arrival\"},",
    );
    assert_eq!(
        refused(&both),
        Some(WireError::WrongType { field: "held_to" })
    );
    let unnamed = held.replace(
        "\"held_to\":10001000,",
        "\"overrun\":{\"by\":1,\"cause\":\"lines\"},",
    );
    assert_eq!(
        refused(&unnamed),
        Some(WireError::WrongType { field: "overrun" })
    );
    let named = lines
        .iter()
        .find(|line| line.contains("\"cause\":\"arrival\""))
        .unwrap_or_else(|| panic!("the arrival line"))
        .replace(
            "\"cause\":\"arrival\"}",
            "\"cause\":\"arrival\",\"step\":{\"in\":\"sha256:1111111111111111111111111111111111111111111111111111111111111111\",\"line\":12,\"path\":[\"file\",\"test:1\",\"step:2\"]}}",
        );
    assert_eq!(
        refused(&named),
        Some(WireError::WrongType { field: "overrun" })
    );
    let anchor = held.replace("\"anchor\":\"start\"", "\"anchor\":\"first\"");
    assert_eq!(
        refused(&anchor),
        Some(WireError::WrongType { field: "anchor" })
    );
    let ordinal = lines
        .iter()
        .find(|line| line.contains("\"ordinal\":1"))
        .unwrap_or_else(|| panic!("an ordered line"))
        .replace("\"ordinal\":1", "\"ordinal\":0");
    assert_eq!(
        refused(&ordinal),
        Some(WireError::WrongType { field: "ordinal" })
    );
}
