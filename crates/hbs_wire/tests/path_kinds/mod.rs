//! The member of a header input that says what its path is (record version 3, FX-CLI5, FR
//! judgment 96 on the FX-GEN2 request 1; `hbs_wire.md` 8, `hbs_record.md` "기록 판 3"):
//! `path_kind`, `from_root` or `as_received`, on an input object after its digest; an input
//! without it is a path as received, as in every record of before. The hand reference record
//! `fixtures/s7/paths/paths.run.jsonl` holds both kinds.

use hbs_record::{Event, EventBody, FoldError, Header, PathKind, fold};
use hbs_schema::UnitTable;
use hbs_wire::WireError;
use hbs_wire::record::{decode_line, encode_line, mask_header};

const PATHS: &str = include_str!("../../../../fixtures/s7/paths/paths.run.jsonl");

/// The events of the hand record, each line read with the product table (its header declares no
/// unit).
fn events(record: &str) -> Vec<Event> {
    record
        .lines()
        .map(|line| match decode_line(line, &UnitTable::product()) {
            Ok(read) => {
                assert!(read.unknown_fields.is_empty(), "{line}");
                read.value
            }
            Err(error) => panic!("{error:?}: {line}"),
        })
        .collect()
}

fn header_of(events: &[Event]) -> &Header {
    match &events[0].body {
        EventBody::Header(header) => header,
        other => panic!("no header: {other:?}"),
    }
}

/// The hand record reads with the kind of each input in its place, writes back to its bytes
/// line by line, and folds; the same record as version 2 (the member has no place there) or 1
/// does not, and as version 2 without the member it folds as before. Catches: a codec that drops
/// the member or puts it on another input, a reader that takes the kind of one input for all, a
/// fold that takes the member in a record of before.
#[test]
fn the_reference_record_says_the_kind_of_each_path_and_only_version_3_holds_it() {
    let events = events(PATHS);
    let header = header_of(&events);
    assert_eq!(header.record, hbs_record::RECORD_VERSION);
    let kinds: Vec<(&str, Option<PathKind>)> = header
        .inputs
        .iter()
        .enumerate()
        .map(|(index, input)| (input.path.as_str(), header.path_kind(index)))
        .collect();
    assert_eq!(
        kinds,
        [
            ("tests/nothing.hbt", Some(PathKind::FromRoot)),
            ("duts/board_a.dut.toml", Some(PathKind::FromRoot)),
            ("duts/board_a.sim.toml", Some(PathKind::FromRoot)),
            (
                r"C:\EXAMPLE\packs\std\types\supply.type.toml",
                Some(PathKind::AsReceived)
            ),
        ]
    );
    for (event, line) in events.iter().zip(PATHS.lines()) {
        assert_eq!(
            encode_line(event, &UnitTable::product()).unwrap(),
            line,
            "{line}"
        );
    }
    assert!(fold(&events).is_ok());

    let earlier = |version: u32, kinds: bool| {
        let mut earlier = events.clone();
        if let EventBody::Header(header) = &mut earlier[0].body {
            header.record = version;
            if !kinds {
                header.path_kinds.clear();
            }
        }
        earlier
    };
    for version in [1, 2] {
        assert_eq!(
            fold(&earlier(version, true)).unwrap_err(),
            FoldError::Misplaced { n: 0 },
            "version {version}"
        );
        assert!(
            fold(&earlier(version, false)).is_ok(),
            "version {version} without the member"
        );
    }
}

/// An input may hold the member or not; one that does not keeps the meaning of before (`None`),
/// and a header no input of which holds it reads with no entry at all (`Header::path_kinds`
/// empty, as every header of version 1 and 2). Both write back to their bytes. Catches: a member
/// made up for an input without one, a reader that fills `as_received` in, an empty list read as
/// one `None` per input.
#[test]
fn an_input_without_the_member_is_as_received_and_written_without_it() {
    let first = PATHS.lines().next().unwrap();
    let mixed = first.replacen(r#","path_kind":"from_root"}"#, "}", 1);
    let read = events(&mixed);
    let header = header_of(&read);
    assert_eq!(
        header.path_kinds,
        [
            None,
            Some(PathKind::FromRoot),
            Some(PathKind::FromRoot),
            Some(PathKind::AsReceived)
        ]
    );
    assert_eq!(header.path_kind(0), None);
    assert_eq!(header.path_kind(9), None);
    assert_eq!(encode_line(&read[0], &UnitTable::product()).unwrap(), mixed);

    let none = first
        .replace(r#","path_kind":"from_root"}"#, "}")
        .replace(r#","path_kind":"as_received"}"#, "}");
    let read = events(&none);
    assert!(header_of(&read).path_kinds.is_empty());
    assert_eq!(encode_line(&read[0], &UnitTable::product()).unwrap(), none);
}

/// A spelling the table does not hold is no kind, and a list of kinds that does not hold one
/// entry per input is not written. Catches: an unknown spelling read as one of the two, a kind
/// written on the wrong input.
#[test]
fn a_kind_out_of_the_table_or_out_of_step_with_the_inputs_is_refused() {
    let first = PATHS.lines().next().unwrap();
    for spelling in ["root", "From_root", ""] {
        let line = first.replacen(
            r#""path_kind":"from_root""#,
            &format!(r#""path_kind":"{spelling}""#),
            1,
        );
        assert_eq!(
            decode_line(&line, &UnitTable::product()).unwrap_err(),
            WireError::WrongType { field: "path_kind" },
            "{spelling:?}"
        );
    }
    let mut events = events(PATHS);
    let EventBody::Header(header) = &mut events[0].body else {
        panic!("no header");
    };
    header.path_kinds.pop();
    assert!(matches!(
        encode_line(&events[0], &UnitTable::product()),
        Err(WireError::Unencodable { .. })
    ));
}

/// The mask writes `*` for the kind of every input, as for its path (`MASKED_HEADER_FIELDS`):
/// both are what the place a run was started from makes of the file. Every other byte stays.
/// Catches: the kind left as written (a reference that differs by where the run was started),
/// one input's kind masked only.
#[test]
fn the_mask_hides_the_kind_of_every_input_with_its_path() {
    let first = PATHS.lines().next().unwrap();
    let masked = mask_header(first).unwrap();
    assert_eq!(masked.matches(r#""path_kind":"*""#).count(), 4, "{masked}");
    assert!(!masked.contains("from_root") && !masked.contains("as_received"));
    let restored = masked
        .replace(r#""run":"*""#, r#""run":"00000001""#)
        .replace(
            r#""started_utc":"*""#,
            r#""started_utc":"20260101T000000Z""#,
        );
    // Only paths and kinds differ now, one pair per input.
    let differing = restored
        .split(',')
        .zip(first.split(','))
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(differing, 8, "{restored}");
}
