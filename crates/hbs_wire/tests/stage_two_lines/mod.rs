//! The record codec against the stage-2 reference records and their typed forms (annex C
//! 3.3.6, the wire part; `hbs_record.md` 16.5; `hbs_wire.md` 22): every line of every stage-2
//! reference record, of its attachment and of record part B's `variants.lines` is read into the
//! fixture event of its place with no unknown member, and both the event read and the fixture
//! event are written back to the line's bytes. A record is read the way `hbs_run_store` reads
//! it: its header line with the product table, every line after it with the table of that
//! header (`hbs_wire.md` 8.1, 16 row 30), never with a registry.

use hbs_record::fixtures::{
    TEXT_RAW_ITEMS_STREAM_FAULTS, TEXT_RUN_DEMO_FAN, TEXT_RUN_DEMO_FAN_LIMIT, TEXT_RUN_PAIR,
    TEXT_RUN_S1_BOOT, TEXT_RUN_S2_FLASH, TEXT_RUN_S3_CYCLE, TEXT_RUN_STREAM_FAULTS, TEXT_RUN_SUITE,
    TEXT_TRACE_S3_CYCLE, TEXT_VARIANTS_B, events_demo_fan, events_demo_fan_limit, events_pair,
    events_s1_boot, events_s2_flash, events_s3_cycle, events_stream_faults, events_suite,
    line_variants_b, trace_s3_cycle,
};
use hbs_record::{
    Event, EventBody, LimitRefusal, LineLimitNote, LineQuantity, LineValue, StreamItemLine,
    UnknownUnit,
};
use hbs_schema::{Decimal, Dimension, UnitTable, Value};
use hbs_wire::record::{decode_line, encode_line, unit_table};

/// The lines of a record text (one event per line, LF after each).
fn record_lines(name: &str, text: &'static str) -> Vec<&'static str> {
    let Some(body) = text.strip_suffix('\n') else {
        panic!("{name}: the last line has no LF");
    };
    body.split('\n').collect()
}

fn read(context: &str, line: &str, units: &UnitTable) -> Event {
    let received = match decode_line(line, units) {
        Ok(received) => received,
        Err(error) => panic!("{context}: {error:?}: {line}"),
    };
    assert_eq!(
        received.unknown_fields,
        Vec::<String>::new(),
        "{context}: {line}"
    );
    received.value
}

fn written(context: &str, event: &Event, units: &UnitTable) -> String {
    match encode_line(event, units) {
        Ok(line) => line,
        Err(error) => panic!("{context}: {error:?}: {event:?}"),
    }
}

/// The table each line of a record is read and written with: the product table up to and with
/// the first header line, that header's table after it.
fn tables(name: &str, lines: &[&str]) -> Vec<UnitTable> {
    let mut table = UnitTable::product();
    let mut tables = Vec::new();
    let mut header_seen = false;
    for (index, line) in lines.iter().enumerate() {
        tables.push(table.clone());
        if !header_seen {
            let event = read(&format!("{name} line {}", index + 1), line, &table);
            if let EventBody::Header(header) = &event.body {
                header_seen = true;
                table = unit_table(header).0;
            }
        }
    }
    tables
}

/// The record's lines against its typed fixture, line for line both ways, each with the table
/// of its place.
fn same(name: &str, text: &'static str, events: Vec<Event>) {
    let lines = record_lines(name, text);
    assert_eq!(lines.len(), events.len(), "{name}: lines and events");
    let tables = tables(name, &lines);
    for (index, ((line, fixture), units)) in lines.iter().zip(&events).zip(&tables).enumerate() {
        let context = format!("{name} line {}", index + 1);
        let event = read(&context, line, units);
        assert_eq!(&event, fixture, "{context}: the fixture event of this line");
        assert_eq!(
            written(&context, &event, units),
            *line,
            "{context}: written back"
        );
        assert_eq!(
            written(&context, fixture, units),
            *line,
            "{context}: the fixture written"
        );
    }
}

/// Catches: a member of a record part B line read into the wrong field or not read (the
/// fixture event differs or `unknown_fields` is not empty), one written in another order or
/// spelling (the bytes differ), and a line read with a table other than its header's.
#[test]
fn every_stage_two_reference_record_is_its_typed_fixture_line_for_line() {
    same("s1_boot", TEXT_RUN_S1_BOOT, events_s1_boot());
    same("s2_flash", TEXT_RUN_S2_FLASH, events_s2_flash());
    same("s3_cycle", TEXT_RUN_S3_CYCLE, events_s3_cycle());
    same("suite", TEXT_RUN_SUITE, events_suite());
    same(
        "stream_faults",
        TEXT_RUN_STREAM_FAULTS,
        events_stream_faults(),
    );
    same("pair", TEXT_RUN_PAIR, events_pair());
    same("demo_fan", TEXT_RUN_DEMO_FAN, events_demo_fan());
    same(
        "demo_fan_limit",
        TEXT_RUN_DEMO_FAN_LIMIT,
        events_demo_fan_limit(),
    );
}

/// The attachment of `s3_cycle` holds record lines of the record's own table (its header
/// declares no unit: the product table).
/// Catches: an attachment line that does not read as the typed attachment or is written back
/// as other bytes.
#[test]
fn the_attachment_of_s3_cycle_is_its_typed_fixture_line_for_line() {
    let lines = record_lines("s3_cycle", TEXT_RUN_S3_CYCLE);
    let header = read("s3_cycle line 1", lines[0], &UnitTable::product());
    let EventBody::Header(header) = header.body else {
        panic!("s3_cycle starts with its header");
    };
    let units = unit_table(&header).0;
    assert_eq!(units, UnitTable::product());
    let lines = record_lines("s3_cycle.trace", TEXT_TRACE_S3_CYCLE);
    let events = trace_s3_cycle();
    assert_eq!(lines.len(), events.len());
    for (index, (line, fixture)) in lines.iter().zip(&events).enumerate() {
        let context = format!("s3_cycle.trace line {}", index + 1);
        assert_eq!(&read(&context, line, &units), fixture, "{context}");
        assert_eq!(written(&context, fixture, &units), *line, "{context}");
    }
}

/// The items `stream_faults` did not understand are their received JSON texts, as the data file
/// holds them, and are written back as the same bytes.
/// Catches: a raw item read as something other than its text (unescaped twice, trimmed) or
/// written with other escapes.
#[test]
fn the_raw_items_of_stream_faults_are_the_texts_of_its_data_file() {
    let Some(texts) = TEXT_RAW_ITEMS_STREAM_FAULTS.strip_prefix("hbs-lines 1 raw item\n") else {
        panic!("stream_faults_raw.lines: format line");
    };
    let texts: Vec<&str> = record_lines("stream_faults_raw", texts);
    let lines = record_lines("stream_faults", TEXT_RUN_STREAM_FAULTS);
    let tables = tables("stream_faults", &lines);
    let mut raw = Vec::new();
    for (index, (line, units)) in lines.iter().zip(&tables).enumerate() {
        let event = read(&format!("stream_faults line {}", index + 1), line, units);
        if let EventBody::Stream(stream) = &event.body {
            for item in &stream.items {
                if let StreamItemLine::Raw(text) = item {
                    raw.push(text.clone());
                }
            }
        }
    }
    assert_eq!(raw, texts);
}

/// Record part B's `variants.lines`: each line stands alone and is read with the product table,
/// so a quantity in the pack unit `rpm` is kept as written (`hbs_record.md` 16.5).
/// Catches: a variant line read as another event, a pack unit read as a unit of the product
/// table or refused, and a line written back as other bytes.
#[test]
fn every_record_part_b_variant_is_its_typed_fixture_line_for_line() {
    let Some(text) = TEXT_VARIANTS_B.strip_prefix("hbs-lines 1 record\n") else {
        panic!("variants.lines: format line");
    };
    let lines = record_lines("variants_b", text);
    let events = line_variants_b();
    assert_eq!(lines.len(), 57);
    assert_eq!(events.len(), lines.len());
    let units = UnitTable::product();
    let mut kept = 0;
    for (index, (line, fixture)) in lines.iter().zip(&events).enumerate() {
        let context = format!("variants_b line {}", index + 2);
        let event = read(&context, line, &units);
        assert_eq!(&event, fixture, "{context}");
        assert_eq!(written(&context, &event, &units), *line, "{context}");
        assert_eq!(written(&context, fixture, &units), *line, "{context}");
        kept += line.matches("\"unit\":\"rpm\"").count();
    }
    // The pack-unit argument (`n` 23), and the argument and the two quantities of the limit
    // refusal (`n` 24).
    assert_eq!(kept, 4);
}

fn rpm(value: i128) -> UnknownUnit {
    let Some(value) = Decimal::from_parts(value, 0) else {
        panic!("{value} is a decimal");
    };
    UnknownUnit {
        value,
        symbol: "rpm".to_owned(),
    }
}

/// The note `exceeded` of the one diagnostic of `demo_fan_limit`'s refused line.
fn exceeded(event: &Event) -> &LineLimitNote {
    let EventBody::Refused(refused) = &event.body else {
        panic!("line 2 of demo_fan_limit is its refused line");
    };
    match refused
        .diagnostics
        .first()
        .and_then(|d| d.exceeded.as_ref())
    {
        Some(note) => note,
        None => panic!("the diagnostic of demo_fan_limit has a limit note"),
    }
}

/// A record with a unit its header declares is read without a registry: `demo_fan_limit`'s
/// refused line holds two quantities in the pack unit `rpm`, which the table of its own header
/// holds (dimension `demo.rotation`, factor 1). Read with the product table, the same line
/// keeps both as written, and both readings are written back as the same bytes (S2-C3 row j1
/// request 7).
/// Catches: a reader that takes the unit from anywhere but the header (a known `rpm` from the
/// product table, or a refusal), a value kept as written that is written back as other bytes,
/// and a pack unit read as a guess.
#[test]
fn a_unit_the_header_declares_is_read_without_a_registry_and_an_undeclared_one_keeps_its_text() {
    let lines = record_lines("demo_fan_limit", TEXT_RUN_DEMO_FAN_LIMIT);
    let EventBody::Header(header) = read("header", lines[0], &UnitTable::product()).body else {
        panic!("demo_fan_limit starts with its header");
    };
    let (units, problems) = unit_table(&header);
    assert_eq!(problems, Vec::new());
    let declared = read("declared", lines[1], &units);
    let note = exceeded(&declared);
    for quantity in [&note.bound, &note.got] {
        let LineQuantity::Known(quantity) = quantity else {
            panic!("the header declares rpm: {quantity:?}");
        };
        assert_eq!(quantity.unit.symbol, "rpm");
        assert!(
            matches!(&quantity.unit.dimension, Dimension::Pack(name) if name.as_str() == "demo.rotation")
        );
    }
    assert_eq!(written("declared", &declared, &units), lines[1]);

    let alone = read("alone", lines[1], &UnitTable::product());
    let note = exceeded(&alone);
    assert_eq!(note.bound, LineQuantity::UnknownUnit(rpm(3000)));
    assert_eq!(note.got, LineQuantity::UnknownUnit(rpm(3500)));
    assert_eq!(
        written("alone", &alone, &UnitTable::product()),
        lines[1],
        "kept as written"
    );
    // Written with the header's table, a value kept as written in a unit that table holds is
    // refused: read back, it would be a known quantity.
    assert!(encode_line(&alone, &units).is_err());
}

/// The variant line `n` of record part B's `variants.lines`, read by the codec with the
/// product table (each variant line stands alone).
fn variant(n: u64) -> Event {
    let Some(text) = TEXT_VARIANTS_B.strip_prefix("hbs-lines 1 record\n") else {
        panic!("variants.lines: format line");
    };
    let lines = record_lines("variants_b", text);
    let Some(line) = usize::try_from(n).ok().and_then(|index| lines.get(index)) else {
        panic!("variants.lines has no line n {n}");
    };
    let event = read(&format!("variants_b n {n}"), line, &UnitTable::product());
    assert_eq!(event.n, n, "{line}");
    event
}

/// In `variants.lines`, read by the codec with the product table, the arguments and the refusal
/// in `rpm` are values kept as written, in every place a quantity of those lines stands; the
/// values with `as` of the same file are known values. The expected values are written by hand
/// here, not taken from the typed fixture.
/// Catches: a reader that reads a kept value in one of those places (an argument, a refusal's
/// bound or got) as a word, as a quantity of another unit or with another number, or refuses it,
/// and one that keeps a value with `as` as written.
#[test]
fn the_pack_unit_quantities_of_the_variants_are_kept_as_written() {
    let argument = variant(23);
    let EventBody::Action(argument) = &argument.body else {
        panic!("variant n 23 is an action");
    };
    assert_eq!(argument.args[0].1, LineValue::UnknownUnit(rpm(1200)));
    let refused = variant(24);
    let EventBody::Action(refused) = &refused.body else {
        panic!("variant n 24 is an action");
    };
    let hbs_record::ActionOutcome::Refused(hbs_record::RefusalError::LimitRefused(entries)) =
        &refused.outcome
    else {
        panic!("variant n 24 is a limit refusal");
    };
    let [LimitRefusal::AboveMax(note)] = entries.as_slice() else {
        panic!("one above_max entry");
    };
    assert_eq!(note.bound, LineQuantity::UnknownUnit(rpm(3000)));
    assert_eq!(note.got, LineQuantity::UnknownUnit(rpm(3500)));
    assert_eq!(refused.args[0].1, LineValue::UnknownUnit(rpm(3500)));
    // The values with `as` of the same file are known values.
    let text = variant(19);
    let EventBody::Action(text) = &text.body else {
        panic!("variant n 19 is an action");
    };
    assert_eq!(text.args[0].1, Value::Text("status".to_owned()).into());
}
