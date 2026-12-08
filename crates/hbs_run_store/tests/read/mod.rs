//! `read_run` (`hbs_run_store.md` 6): complete lines are events, the bytes after the last LF
//! are kept as they are, the first line that is not a record line stops the reading, and
//! nothing about order, `n` or source is judged.

use crate::support::{
    RECORD, RUN, bytes, created, folder, line_of, out_in, remove, scratch, write,
};
use hbs_record::fixtures::{TEXT_RUN_PASS, event, events_pass, events_truncated};
use hbs_record::{Event, EventBody, FoldError, fold};
use hbs_run_store::{RunRecord, StoreError, read_run};
use hbs_schema::{Source, UnitTable};
use hbs_wire::WireError;
use hbs_wire::record::decode_line;
use std::path::Path;

/// The last line of the `pass` reference record, without its LF: the tail.
fn tail_line() -> &'static str {
    match TEXT_RUN_PASS
        .strip_suffix('\n')
        .and_then(|text| text.rsplit('\n').next())
    {
        Some(line) => line,
        None => panic!("the pass record has no last line"),
    }
}

/// Reads the record of `folder`, or panics with the error.
fn read(folder: &Path) -> RunRecord {
    match read_run(folder) {
        Ok(record) => record,
        Err(error) => panic!("read_run {}: {error:?}", folder.display()),
    }
}

/// A run folder of the test's own, holding `bytes` as its record.
fn planted(scratch: &Path, name: &str, record: &[u8]) -> std::path::PathBuf {
    let run = scratch.join(name);
    folder(&run);
    write(&run.join(RECORD), record);
    run
}

/// The lines of `events` as the store writes them.
fn lines(events: &[Event]) -> Vec<u8> {
    events.iter().flat_map(line_of).collect()
}

/// The slip it catches: an empty record read as an error or as a torn line, or a record that
/// ends with LF given an empty `trailing` instead of none.
#[test]
fn a_record_that_ends_with_lf_or_is_empty_has_no_trailing_bytes() {
    let scratch = scratch("read-empty");
    let out = out_in(&scratch);
    let store = created(&out, RUN, Source::Simulated);
    assert_eq!(
        read_run(store.folder()),
        Ok(RunRecord { events: Vec::new() })
    );
    drop(store);
    let whole = planted(&scratch, "whole", TEXT_RUN_PASS.as_bytes());
    assert_eq!(
        read_run(&whole),
        Ok(RunRecord {
            events: events_pass(),
        })
    );
    remove(&scratch);
}

/// The slip it catches: a missing record (or run folder) read as an empty record, or
/// reported without the record's path.
#[test]
fn a_record_that_is_not_there_is_read_with_its_path() {
    let scratch = scratch("read-missing");
    let no_record = scratch.join("폴더만 있다");
    folder(&no_record);
    let no_folder = scratch.join("폴더도 없다");
    for run in [no_record, no_folder] {
        match read_run(&run) {
            Err(StoreError::Read { path, detail }) => {
                assert_eq!(path, run.join(RECORD));
                assert!(!detail.is_empty());
            }
            other => panic!("{other:?}"),
        }
    }
    remove(&scratch);
}

/// The slip it catches: a torn last line dropped, read as a line, repaired (an LF added) or
/// changed (decoded and re-encoded, bytes that are not UTF-8 replaced), and a torn record
/// that does not fold to an incomplete result with exit code 4 (`hbs_run_store.md` 8.6). The
/// record is `pass` cut before its tail, written by the store; the test adds the torn bytes.
#[test]
fn a_torn_last_line_is_kept_byte_for_byte() {
    let scratch = scratch("read-torn");
    let out = out_in(&scratch);
    let mut store = created(&out, RUN, Source::Simulated);
    for event in events_truncated() {
        assert_eq!(store.append(&event.body), Ok(event.n));
    }
    let written = bytes(&store.folder().join(RECORD));
    drop(store);
    let tail = tail_line().as_bytes();
    let torn: [&[u8]; 6] = [
        &tail[..1],
        &tail[..tail.len() / 2],
        // The whole tail line without its LF is still a torn line, not an event.
        tail,
        // A Hangul syllable cut after its second byte, and bytes that are not UTF-8.
        b"{\"\xed\x95",
        b"\xff\xfe\x00",
        b"\r",
    ];
    for (place, piece) in torn.into_iter().enumerate() {
        let run = planted(
            &scratch,
            &format!("torn-{place}"),
            &[&written[..], piece].concat(),
        );
        assert_eq!(
            read_run(&run),
            Err(StoreError::MissingLf {
                number: events_truncated().len() as u64 + 1,
                raw: piece.to_vec()
            }),
            "torn piece {place}"
        );
    }
    remove(&scratch);
}

/// The slip it catches: a line that is not UTF-8 decoded lossily, skipped, or reported with
/// another number or error. The bad byte stands in the title of the `enter` line, where the
/// replacement character of a lossy decoding would make a line the codec reads.
#[test]
fn a_line_that_is_not_utf8_is_line_not_object() {
    let scratch = scratch("read-utf8");
    let events = events_pass();
    let title = match &events[2].body {
        EventBody::Enter(enter) => match &enter.title {
            Some(title) => title.clone(),
            None => panic!("the enter line of pass has no title"),
        },
        other => panic!("line 3 of pass is not an enter line: {other:?}"),
    };
    let mut bad = line_of(&events[2]);
    let at = match bad
        .windows(title.len())
        .position(|window| window == title.as_bytes())
    {
        Some(at) => at,
        None => panic!("the enter line does not hold its title {title:?}"),
    };
    bad[at] = 0xff;
    let lossy = String::from_utf8_lossy(&bad[..bad.len() - 1]).into_owned();
    assert!(
        decode_line(&lossy, &UnitTable::product()).is_ok(),
        "{lossy}"
    );
    let record = [lines(&events[..2]), bad, lines(&events[3..5])].concat();
    let run = planted(&scratch, "not-utf8", &record);
    assert_eq!(
        read_run(&run),
        Err(StoreError::Line {
            number: 3,
            error: WireError::NotObject,
        })
    );
    remove(&scratch);
}

/// The slip it catches: a line the codec refuses skipped, replaced by a default, or reported
/// with another number or another error than the codec's. The line has its members twice.
#[test]
fn a_line_the_codec_refuses_is_line_with_the_codec_error() {
    let scratch = scratch("read-codec");
    let tail = tail_line();
    let members = match tail
        .strip_prefix('{')
        .and_then(|rest| rest.strip_suffix('}'))
    {
        Some(members) => members,
        None => panic!("the tail line is not an object: {tail}"),
    };
    let twice = format!("{{{members},{members}}}");
    let error = match decode_line(&twice, &UnitTable::product()) {
        Err(error) => error,
        Ok(received) => panic!("read as {:?}: {twice}", received.value),
    };
    assert!(matches!(error, WireError::DuplicateKey { .. }), "{error:?}");
    let events = events_pass();
    let record = [lines(&events[..1]), format!("{twice}\n").into_bytes()].concat();
    let run = planted(&scratch, "codec", &record);
    assert_eq!(read_run(&run), Err(StoreError::Line { number: 2, error }));

    // A line that is not JSON at all, and an empty line.
    for (name, bad) in [("cut", &tail[..tail.len() - 1]), ("empty", "")] {
        let record = [lines(&events[..3]), format!("{bad}\n").into_bytes()].concat();
        let run = planted(&scratch, name, &record);
        assert_eq!(
            read_run(&run),
            Err(StoreError::Line {
                number: 4,
                error: WireError::NotObject,
            }),
            "{name}"
        );
    }
    remove(&scratch);
}

/// The slip it catches: a line with members this version does not know accepted with them
/// dropped (FB-2), or reported with another number or without the members' names.
#[test]
fn a_line_with_members_this_version_does_not_know_is_unknown_fields() {
    let scratch = scratch("read-unknown");
    let tail = tail_line();
    let members = match tail.strip_prefix('{') {
        Some(members) => members,
        None => panic!("the tail line is not an object: {tail}"),
    };
    let widened = format!("{{\"zz_later\":[1],\"zz_other\":{{}},{members}");
    let received = match decode_line(&widened, &UnitTable::product()) {
        Ok(received) => received,
        Err(error) => panic!("{error:?}: {widened}"),
    };
    assert_eq!(received.unknown_fields, ["zz_later", "zz_other"]);
    let events = events_pass();
    let record = [lines(&events[..1]), format!("{widened}\n").into_bytes()].concat();
    let run = planted(&scratch, "unknown", &record);
    assert_eq!(
        read_run(&run),
        Err(StoreError::UnknownFields {
            number: 2,
            fields: vec!["zz_later".to_owned(), "zz_other".to_owned()],
        })
    );
    remove(&scratch);
}

/// The slip it catches: a reading that goes on past a bad line and reports a later one (or
/// the last one), or that judges a torn last line before the bad line.
#[test]
fn reading_stops_at_the_first_line_that_is_not_a_record_line() {
    let scratch = scratch("read-first");
    let tail = tail_line();
    let widened = match tail.strip_prefix('{') {
        Some(members) => format!("{{\"zz_later\":0,{members}\n"),
        None => panic!("the tail line is not an object: {tail}"),
    };
    let events = events_pass();
    let not_utf8 = b"\xff\n".to_vec();
    let cases = [
        (
            "utf8-first",
            [
                lines(&events[..1]),
                not_utf8.clone(),
                widened.clone().into_bytes(),
                b"{".to_vec(),
            ]
            .concat(),
            StoreError::Line {
                number: 2,
                error: WireError::NotObject,
            },
        ),
        (
            "unknown-first",
            [
                lines(&events[..2]),
                widened.into_bytes(),
                not_utf8,
                b"{".to_vec(),
            ]
            .concat(),
            StoreError::UnknownFields {
                number: 3,
                fields: vec!["zz_later".to_owned()],
            },
        ),
    ];
    for (name, record, expected) in cases {
        let run = planted(&scratch, name, &record);
        assert_eq!(read_run(&run), Err(expected), "{name}");
    }
    remove(&scratch);
}

/// The slip it catches: a reader that renumbers lines, restamps their source, sorts them or
/// refuses them for their order: that is the fold's (`OutOfOrder`, `MixedSource`), and the
/// reader gives back what the file holds.
#[test]
fn lines_out_of_order_or_of_another_source_come_back_as_they_are() {
    let scratch = scratch("read-asis");
    let events = events_pass();
    let mut shuffled = vec![events[0].clone(), events[3].clone(), events[1].clone()];
    shuffled.push(event(3, Source::Bench, EventBody::Tail));
    let run = planted(&scratch, "shuffled", &lines(&shuffled));
    let record = read(&run);
    assert_eq!(record.events, shuffled);
    assert_eq!(fold(&record.events), Err(FoldError::OutOfOrder { n: 3 }));

    let mut mixed = events[..3].to_vec();
    mixed[2].source = Source::Bench;
    let run = planted(&scratch, "mixed", &lines(&mixed));
    let record = read(&run);
    assert_eq!(record.events, mixed);
    assert_eq!(fold(&record.events), Err(FoldError::MixedSource { n: 2 }));
    remove(&scratch);
}

#[test]
fn lf_counts_toward_the_four_mib_line_bound_and_oversized_lines_stop_before_decode() {
    use hbs_record::MAX_RECORD_LINE_BYTES;
    let root = scratch("record-byte-limit");
    let tail = tail_line().as_bytes();
    let mut line = tail.to_vec();
    line.resize(MAX_RECORD_LINE_BYTES - 1, b' ');
    line.push(b'\n');
    let folder = planted(&root, "whole", &line);
    assert_eq!(read_run(&folder).unwrap().events.len(), 1);
    line.insert(0, b' ');
    write(&folder.join(RECORD), &line);
    assert_eq!(
        read_run(&folder),
        Err(StoreError::LineTooLong {
            number: 1,
            limit: 4 * 1024 * 1024
        })
    );
    line.pop();
    write(&folder.join(RECORD), &line);
    assert_eq!(
        read_run(&folder),
        Err(StoreError::MissingLf {
            number: 1,
            raw: line
        })
    );
    remove(&root);
}

#[test]
fn writer_rejects_an_oversize_encoded_record_before_publishing_any_bytes() {
    use hbs_record::{FaultEvent, FaultKind, MAX_RECORD_LINE_BYTES};
    use hbs_schema::Detail;
    let root = scratch("record-write-byte-limit");
    let mut store = created(&root, RUN, Source::Simulated);
    let fault = |text| {
        EventBody::Fault(FaultEvent {
            kind: FaultKind::PortLost,
            detail: Some(Detail {
                kind: "example".into(),
                text: Some(text),
            }),
            at: None,
            clock: None,
        })
    };
    let base = fault("a".to_owned());
    let encoded = hbs_wire::record::encode_line(
        &Event {
            n: 0,
            source: Source::Simulated,
            body: base,
            redacted: None,
        },
        &UnitTable::product(),
    )
    .unwrap();
    // One payload byte is already in the reference, and the final LF uses one byte.
    let fill = MAX_RECORD_LINE_BYTES - encoded.len();
    let path = store.folder().join(RECORD);
    assert_eq!(
        store.append(&fault("a".repeat(fill + 1))),
        Err(StoreError::LineTooLong {
            number: 1,
            limit: 4 * 1024 * 1024
        })
    );
    assert_eq!(std::fs::metadata(&path).unwrap().len(), 0);
    assert_eq!(store.append(&fault("a".repeat(fill))), Ok(0));
    assert_eq!(std::fs::metadata(&path).unwrap().len(), 4 * 1024 * 1024);
    drop(store);
    remove(&root);
}
