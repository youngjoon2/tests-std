//! `append` (`hbs_run_store.md` 5): the store numbers and stamps each line, writes it whole,
//! refuses what it must not write without writing anything, and takes no line after a failed
//! write.

use crate::support::{RECORD, RUN, bytes, created, header_of, line_of, out_in, remove, scratch};
use hbs_record::fixtures::events_pass;
use hbs_record::{Event, EventBody, FaultEvent, FaultKind, FoldError, fold};
use hbs_run_store::{StoreError, read_run};
use hbs_schema::{Nanos, Source};
use hbs_wire::WireError;
use std::fs::File;

/// A header of `pass` whose `target` is `source`.
fn header_for(source: Source) -> EventBody {
    let mut header = header_of(&events_pass());
    header.target = source;
    EventBody::Header(header)
}

/// A line the codec refuses: a time member without its clock.
fn unwritable() -> EventBody {
    EventBody::Fault(FaultEvent {
        kind: FaultKind::PortLost,
        detail: None,
        at: Some(Nanos(5)),
        clock: None,
    })
}

/// The slip it catches: an `n` taken from the body's event instead of counted by the store,
/// counted from 1, or a source taken from anywhere but `create_run` (I13). The bodies come
/// from places 5 and later of `pass`, whose fixture `n` differs from the store's.
#[test]
fn lines_get_n_from_0_and_the_source_of_the_store() {
    let scratch = scratch("append-stamp");
    let out = out_in(&scratch);
    for (run, source) in [(RUN, Source::Bench), ("0000abce", Source::Simulated)] {
        let mut store = created(&out, run, source);
        let mut bodies = vec![header_for(source)];
        bodies.extend(events_pass().into_iter().skip(5).map(|event| event.body));
        for (n, body) in (0u64..).zip(&bodies) {
            assert_eq!(store.append(body), Ok(n));
        }
        let expected: Vec<Event> = (0u64..)
            .zip(bodies)
            .map(|(n, body)| Event { n, source, body })
            .collect();
        assert_eq!(
            read_run(store.folder()).map(|record| record.events),
            Ok(expected)
        );
    }
    remove(&scratch);
}

/// The slip it catches: a line kept in a buffer after `append` returned (not on disk for
/// another reader), written without its LF, or with anything else around it.
#[test]
fn a_line_is_whole_in_the_file_when_append_returns() {
    let scratch = scratch("append-whole");
    let out = out_in(&scratch);
    let mut store = created(&out, RUN, Source::Simulated);
    let record = store.folder().join(RECORD);
    let mut expected = Vec::new();
    for event in events_pass().into_iter().take(6) {
        assert_eq!(store.append(&event.body), Ok(event.n));
        expected.extend(line_of(&event));
        assert_eq!(bytes(&record), expected, "after line {}", event.n + 1);
    }
    drop(store);
    remove(&scratch);
}

/// The slip it catches: a header for another source written (a simulated run that says it is
/// a bench run, or the reverse), or refused only after its `n` was used.
#[test]
fn a_header_of_another_source_is_source_mismatch_and_writes_nothing() {
    let scratch = scratch("append-source");
    let out = out_in(&scratch);
    for (run, source, other) in [
        (RUN, Source::Simulated, Source::Bench),
        ("0000abce", Source::Bench, Source::Simulated),
    ] {
        let mut store = created(&out, run, source);
        let record = store.folder().join(RECORD);
        assert_eq!(
            store.append(&header_for(other)),
            Err(StoreError::SourceMismatch)
        );
        assert_eq!(bytes(&record), b"");
        assert_eq!(store.append(&header_for(source)), Ok(0));
        assert_eq!(
            store.append(&header_for(other)),
            Err(StoreError::SourceMismatch)
        );
        assert_eq!(store.append(&EventBody::Tail), Ok(1));
        let lines = [
            line_of(&Event {
                n: 0,
                source,
                body: header_for(source),
            }),
            line_of(&Event {
                n: 1,
                source,
                body: EventBody::Tail,
            }),
        ]
        .concat();
        assert_eq!(bytes(&record), lines);
    }
    remove(&scratch);
}

/// The slip it catches: a refused line numbered by its `n` instead of `n + 1` (the line it
/// would have been), part of it written, or its `n` used up so that the next line skips one.
#[test]
fn an_event_the_codec_refuses_is_line_n_plus_1_and_writes_nothing() {
    let scratch = scratch("append-line");
    let out = out_in(&scratch);
    let mut store = created(&out, RUN, Source::Simulated);
    let record = store.folder().join(RECORD);
    let events = events_pass();
    let mut written = Vec::new();
    for event in events.iter().take(2) {
        assert_eq!(store.append(&event.body), Ok(event.n));
        written.extend(line_of(event));
    }
    match store.append(&unwritable()) {
        Err(StoreError::Line {
            number: 3,
            error: WireError::Unencodable { .. },
        }) => {}
        other => panic!("{other:?}"),
    }
    assert_eq!(bytes(&record), written);
    assert_eq!(store.append(&events[2].body), Ok(2));
    written.extend(line_of(&events[2]));
    assert_eq!(bytes(&record), written);
    drop(store);
    remove(&scratch);
}

/// The slip it catches: a failed write that is not reported, reported without the record's
/// path, or followed by more lines once writing works again (a line after a torn one). The
/// test locks the record from a second handle, so that the store's write fails, and then
/// releases it.
#[test]
fn after_a_failed_write_the_record_takes_no_more_lines() {
    let scratch = scratch("append-write");
    let out = out_in(&scratch);
    let mut store = created(&out, RUN, Source::Simulated);
    let record = store.folder().join(RECORD);
    let events = events_pass();
    assert_eq!(store.append(&events[0].body), Ok(0));
    let locked = match File::open(&record) {
        Ok(file) => file,
        Err(error) => panic!("{error}"),
    };
    if let Err(error) = locked.lock() {
        panic!("locking {} failed: {error}", record.display());
    }
    let detail = match store.append(&events[1].body) {
        Err(StoreError::Write { path, detail }) => {
            assert_eq!(path, record);
            assert!(!detail.is_empty());
            detail
        }
        other => panic!("{other:?}"),
    };
    drop(locked);
    for event in &events[1..4] {
        assert_eq!(
            store.append(&event.body),
            Err(StoreError::Write {
                path: record.clone(),
                detail: detail.clone(),
            })
        );
    }
    assert_eq!(bytes(&record), line_of(&events[0]));
    drop(store);
    remove(&scratch);
}

/// The slip it catches: a store that judges the order of the kinds (a tail first, two
/// headers, lines after the tail) instead of writing them; the fold judges them.
#[test]
fn the_store_writes_lines_in_any_order_and_the_fold_judges_them() {
    let scratch = scratch("append-order");
    let out = out_in(&scratch);
    let mut store = created(&out, RUN, Source::Simulated);
    let header = header_for(Source::Simulated);
    let bodies = [
        EventBody::Tail,
        header.clone(),
        header,
        EventBody::Tail,
        EventBody::Tail,
    ];
    for (n, body) in (0u64..).zip(&bodies) {
        assert_eq!(store.append(body), Ok(n));
    }
    let read = match read_run(store.folder()) {
        Ok(record) => record,
        Err(error) => panic!("{error:?}"),
    };
    assert_eq!(read.events.len(), bodies.len());
    assert_eq!(fold(&read.events), Err(FoldError::NoHeader));
    drop(store);
    remove(&scratch);
}
