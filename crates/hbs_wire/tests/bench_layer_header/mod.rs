//! Record version 5, package LB-N's share (contract change P2-C, ADR 0057; `hbs_record.md`
//! "기록 판 5", `hbs_wire.md` "P2-C"): the header of a bench run that names both bench layers
//! among its inputs and the layer of each device value, held against the first line of the hand
//! file `fixtures/s11/record5/v5.lines` (the other lines are the shares of packages SUITE-N1
//! and CALC-N1). No codec made these bytes.

use hbs_record::version5::DeviceLayers;
use hbs_record::{Event, EventBody, FoldError, Header, InputKind, RecordFold};
use hbs_schema::{BenchLayer, UnitTable};
use hbs_wire::WireError;
use hbs_wire::record::{decode_line, encode_line, mask_header};

const LINES: &str = include_str!("../../../../fixtures/s11/record5/v5.lines");

/// The masked members a run writes as values, written by hand (`run`, `started_utc`): the rest of
/// the masked members (`tool.version`, `inputs[].path`) read as the text `*`.
fn readable(line: &str) -> String {
    line.replacen(r#""run":"*""#, r#""run":"00000001""#, 1)
        .replacen(
            r#""started_utc":"*""#,
            r#""started_utc":"20260101T000000Z""#,
            1,
        )
}

fn header_line() -> &'static str {
    let mut lines = LINES.lines();
    assert_eq!(lines.next(), Some("hbs-lines 1 record"));
    lines.next().unwrap_or_else(|| panic!("the header line"))
}

fn decoded(line: &str) -> Result<Event, WireError> {
    decode_line(line, &UnitTable::product()).map(|read| {
        assert!(read.unknown_fields.is_empty(), "{line}");
        read.value
    })
}

fn header_of(event: &Event) -> &Header {
    match &event.body {
        EventBody::Header(header) => header,
        other => panic!("no header: {other:?}"),
    }
}

/// The hand header reads with its two bench inputs after the profile chain and the layer of each
/// value of its two devices, writes back to its bytes, masks back to the hand line, and starts a
/// fold. Catches an input kind of version 5 read as another, a layer dropped, read into another
/// key or written in another place than after `reported`, and a header of version 5 the fold
/// refuses.
#[test]
fn the_hand_header_of_version_5_names_both_layers_and_each_values_layer() {
    let line = readable(header_line());
    let event = decoded(&line).unwrap_or_else(|e| panic!("{e:?}"));
    let header = header_of(&event);
    assert_eq!(header.record, 5);
    let kinds: Vec<InputKind> = header.inputs.iter().map(|input| input.kind).collect();
    assert_eq!(
        kinds,
        [
            InputKind::Test,
            InputKind::Dut,
            InputKind::Bench,
            InputKind::BenchLocal
        ]
    );
    let Some(bench) = &header.bench else {
        panic!("a bench run's header names its devices");
    };
    let layers: Vec<(&str, Option<DeviceLayers>)> = bench
        .devices
        .iter()
        .map(|device| (device.device.as_str(), device.layer))
        .collect();
    let local = Some(BenchLayer::Local);
    assert_eq!(
        layers,
        [
            (
                "psu1",
                Some(DeviceLayers {
                    address: local,
                    expect: local,
                    ..DeviceLayers::default()
                })
            ),
            (
                "relay1",
                Some(DeviceLayers {
                    address: local,
                    settings: local,
                    ..DeviceLayers::default()
                })
            ),
        ]
    );
    assert_eq!(
        encode_line(&event, &UnitTable::product()).unwrap_or_else(|e| panic!("{e:?}")),
        line
    );
    assert_eq!(
        mask_header(&line).unwrap_or_else(|e| panic!("{e:?}")),
        header_line()
    );
    assert!(RecordFold::new(&event).is_ok());
}

/// The same header with `record` 4 has no place for the bench inputs or the layers: the fold
/// refuses it at the header (`Misplaced { n: 0 }`), as it refuses each alone. Catches a reader of
/// version 4 given the members of version 5.
#[test]
fn a_header_of_version_4_has_no_place_for_them() {
    let line = readable(header_line()).replacen(r#""record":5"#, r#""record":4"#, 1);
    let event = decoded(&line).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(
        RecordFold::new(&event).err(),
        Some(FoldError::Misplaced { n: 0 })
    );
}

/// A layer this version does not spell, an empty layer object, and a layer that is not an object
/// are refused; a layer object without a key is not written in place of none. Catches an unknown
/// spelling read as a known layer, and `{}` standing for "no layer".
#[test]
fn a_layer_is_one_of_the_two_spellings_of_a_key_with_a_value() {
    let line = readable(header_line());
    let first = r#""layer":{"address":"local","expect":"local"}"#;
    assert_eq!(line.matches(first).count(), 1);
    for (written, field) in [
        (
            r#""layer":{"address":"remote","expect":"local"}"#,
            "address",
        ),
        (r#""layer":{}"#, "layer"),
        (r#""layer":"local""#, "layer"),
    ] {
        let changed = line.replacen(first, written, 1);
        match decoded(&changed) {
            Err(WireError::WrongType { field: got }) => assert_eq!(got, field, "{written}"),
            other => panic!("{written}: {other:?}"),
        }
    }
    let mut event = decoded(&line).unwrap_or_else(|e| panic!("{e:?}"));
    let EventBody::Header(header) = &mut event.body else {
        panic!("a header");
    };
    if let Some(bench) = &mut header.bench {
        bench.devices[0].layer = Some(DeviceLayers::default());
    }
    assert!(encode_line(&event, &UnitTable::product()).is_err());
}
