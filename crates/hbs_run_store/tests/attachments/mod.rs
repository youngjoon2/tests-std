//! The attachment files of contract 29c (`hbs_run_store.md` 14.2 and 14.3, the body of
//! S2-N13): the lines of a capture appended beside the record and read back, the run folder of
//! `s3_cycle` with its attachment held against the references after the header mask, a name
//! used again after its `stop`, the unit table of the record, and the errors of the two
//! functions.

use crate::support::{
    FOLDER, RECORD, RUN, STARTED, bytes, created, folder, header_of, line_of, names, out_in,
    remove, scratch, write,
};
use hbs_record::fixtures::{
    TEXT_RUN_S3_CYCLE, TEXT_TRACE_S3_CYCLE, event, events_demo_fan, events_pass, events_s3_cycle,
    fault_event, result_s3_cycle, trace_s3_cycle,
};
use hbs_record::{
    ActionEvent, Event, EventBody, FaultEvent, FaultKind, LineValue, ResourceOp, UnknownUnit, fold,
};
use hbs_run_store::{RunStore, StoreError, read_attachment, read_run};
use hbs_schema::{Name, Nanos, Quantity, Source, UnitTable, Value};
use hbs_wire::WireError;
use hbs_wire::record::{MASK, decode_line, encode_line, mask_header, unit_table};
use std::fs::File;
use std::path::{Path, PathBuf};

/// The folder of the attachment files in a run folder, as the contract names it.
const ATTACHMENTS: &str = "attachments";

/// The handle `text`.
fn handle(text: &str) -> Name {
    match Name::new(text) {
        Some(name) => name,
        None => panic!("{text:?} is not a name"),
    }
}

/// `<run folder>\attachments\<file>`.
fn attachment(run_folder: &Path, file: &str) -> PathBuf {
    run_folder.join(ATTACHMENTS).join(file)
}

/// The lines of `events` as the store writes them, with the product table.
fn lines(events: &[Event]) -> Vec<u8> {
    events.iter().flat_map(line_of).collect()
}

/// The bodies of `events`.
fn bodies(events: &[Event]) -> Vec<EventBody> {
    events.iter().map(|event| event.body.clone()).collect()
}

/// A line the codec refuses: a time member without its clock.
fn unwritable() -> EventBody {
    EventBody::Fault(FaultEvent {
        at: Some(Nanos(5)),
        ..fault_event(FaultKind::PortLost)
    })
}

/// The header of `s3_cycle` with its `target` set to `source`.
fn s3_cycle_header_for(source: Source) -> EventBody {
    let mut header = header_of(&events_s3_cycle());
    header.target = source;
    EventBody::Header(header)
}

/// The first argument of `action` that is a quantity in `symbol`, as a place to change.
fn quantity_in<'a>(action: &'a mut ActionEvent, symbol: &str) -> &'a mut LineValue {
    let found = action.args.iter_mut().find(|(_, value)| {
        matches!(value.known(), Some(Value::Quantity(quantity)) if quantity.unit.symbol == symbol)
    });
    match found {
        Some((_, value)) => value,
        None => panic!("the action has no quantity in {symbol}"),
    }
}

/// The header of `demo_fan`, which declares the pack unit `rpm`, and its first action with a
/// quantity in `rpm`; with `symbol` in place of `rpm` in both, the quantity's unit taken from
/// that header's table.
fn demo_fan_declaring(symbol: &str) -> (EventBody, EventBody) {
    let events = events_demo_fan();
    let mut header = header_of(&events);
    for declared in &mut header.units {
        if declared.unit.symbol == "rpm" {
            symbol.clone_into(&mut declared.unit.symbol);
        }
    }
    let Some(unit) = unit_table(&header).0.lookup(symbol).cloned() else {
        panic!("the header's table has no {symbol}");
    };
    let in_rpm = |action: &ActionEvent| {
        action.args.iter().any(|(_, value)| {
            matches!(value.known(), Some(Value::Quantity(quantity)) if quantity.unit.symbol == "rpm")
        })
    };
    let action = events.into_iter().find_map(|event| match event.body {
        EventBody::Action(action) if in_rpm(&action) => Some(action),
        _ => None,
    });
    let Some(mut action) = action else {
        panic!("demo_fan has no action with a quantity in rpm");
    };
    let value = quantity_in(&mut action, "rpm");
    let Some(Value::Quantity(quantity)) = value.known() else {
        panic!("not a quantity: {value:?}");
    };
    let number = quantity.value;
    *value = LineValue::Known(Value::Quantity(Quantity {
        value: number,
        unit,
    }));
    (EventBody::Header(header), EventBody::Action(action))
}

/// One case of reading an attachment: its name, the bytes of the file the test prepares, and
/// what `read_attachment` gives.
type ReadCase = (&'static str, Vec<u8>, Result<Vec<EventBody>, StoreError>);

/// The store refused line `number` of its file because the table it is written with does not
/// hold the unit `symbol`.
fn assert_unit_refused(appended: Result<u64, StoreError>, number: u64, symbol: &str) {
    match appended {
        Err(StoreError::Line {
            number: refused,
            error: WireError::Unencodable { detail },
        }) if refused == number => assert!(detail.contains(symbol), "{detail}"),
        other => panic!("line {number}: {other:?}"),
    }
}

/// The slip it catches: a changed signature of an attachment function, which the engine host
/// of contract 29f (S2-C3 row i3) is written against. The record functions keep theirs
/// (`tests/surface/`).
#[test]
fn the_attachment_functions_keep_their_contract_signatures() {
    let _: fn(&mut RunStore, &Name, &EventBody) -> Result<u64, StoreError> =
        RunStore::append_attachment;
    let _: fn(&Path, &Name) -> Result<Vec<EventBody>, StoreError> = read_attachment;
}

/// Annex C 3.3.6, store part: the run folder of `s3_cycle`, written as a run writes it (the
/// lines of the capture `trace` appended to its attachment while the capture is live, between
/// the record lines), holds the record and the attachment and nothing else; after
/// `mask_header` its record is the reference, the attachment is the reference byte for byte,
/// the `attach` line and the fold name that file, and both read back as their typed forms.
/// The header holds the values of a real run (`hbs_record.md` 4.4).
///
/// The slips it catches: an attachment line written into the record or with the record's
/// `n`, an attachment numbered from 1 or by the record, other bytes than the reference
/// (members, spacing, line ends), the file in another place or under another name than
/// `attachments\<handle>.jsonl` (the `attach` line's `path`), an extra file or folder in the
/// run folder, and an attachment read back that loses, adds or changes a line.
#[test]
fn the_run_folder_of_s3_cycle_with_its_attachment_is_the_reference_after_the_header_mask() {
    let scratch = scratch("attach-ref");
    let out = out_in(&scratch);
    let mut events = events_s3_cycle();
    let mut header = header_of(&events);
    header.tool.version = "0.1.0".to_owned();
    RUN.clone_into(&mut header.run);
    STARTED.clone_into(&mut header.started_utc);
    for (k, input) in header.inputs.iter_mut().enumerate() {
        assert_eq!(input.path, MASK, "the fixture header is masked");
        input.path = format!("시험 폴더\\입력 {k}.toml");
    }
    events[0].body = EventBody::Header(header);

    let trace = handle("trace");
    let captured = trace_s3_cycle();
    let Some(EventBody::Stream(first)) = captured.first().map(|line| &line.body) else {
        panic!("the attachment of s3_cycle does not start with an event line");
    };
    let stream = first.stream;
    let mut store = created(&out, RUN, Source::Simulated);
    let mut capture = captured.iter();
    let mut live = false;
    for line in &events {
        assert_eq!(
            store.append(&line.body),
            Ok(line.n),
            "record line {}",
            line.n + 1
        );
        match &line.body {
            EventBody::Resource(resource) if resource.handle == trace => match resource.op {
                ResourceOp::Start => live = true,
                ResourceOp::Stop => live = false,
                ResourceOp::Attach | ResourceOp::Update | ResourceOp::Ended => {}
            },
            EventBody::Stream(item) if live && item.stream == stream => {
                let Some(next) = capture.next() else {
                    panic!("the record has more lines of the capture than its attachment");
                };
                assert_eq!(store.append_attachment(&trace, &next.body), Ok(next.n));
            }
            _ => {}
        }
    }
    assert_eq!(
        capture.next(),
        None,
        "every line of the attachment was appended"
    );
    let run_folder = store.folder().to_owned();
    drop(store);

    assert_eq!(run_folder, out.join(FOLDER));
    assert_eq!(names(&run_folder), [ATTACHMENTS, RECORD]);
    assert_eq!(names(&run_folder.join(ATTACHMENTS)), ["trace.jsonl"]);
    assert_eq!(
        bytes(&attachment(&run_folder, "trace.jsonl")),
        TEXT_TRACE_S3_CYCLE.as_bytes()
    );

    let file = match String::from_utf8(bytes(&run_folder.join(RECORD))) {
        Ok(text) => text,
        Err(error) => panic!("the record is not UTF-8: {error}"),
    };
    let written: Vec<&str> = file.split_inclusive('\n').collect();
    let reference: Vec<&str> = TEXT_RUN_S3_CYCLE.split_inclusive('\n').collect();
    assert_eq!(written.len(), reference.len(), "lines");
    let (Some(first), Some(expected)) = (written.first(), reference.first()) else {
        panic!("no line");
    };
    assert_ne!(first, expected, "the header holds the run's values");
    let Some(first) = first.strip_suffix('\n') else {
        panic!("the header has no LF");
    };
    assert_eq!(
        mask_header(first).map(|masked| format!("{masked}\n")),
        Ok((*expected).to_owned()),
        "the masked header"
    );
    assert_eq!(written[1..], reference[1..], "the lines after the header");

    let record = match read_run(&run_folder) {
        Ok(record) => record,
        Err(error) => panic!("read_run: {error:?}"),
    };
    assert_eq!(record.events, events);

    let attach_paths: Vec<String> = events
        .iter()
        .filter_map(|line| match &line.body {
            EventBody::Resource(resource)
                if resource.op == ResourceOp::Attach && resource.handle == trace =>
            {
                resource.path.clone()
            }
            _ => None,
        })
        .collect();
    let result = match fold(&record.events) {
        Ok(result) => result,
        Err(error) => panic!("fold: {error:?}"),
    };
    assert_eq!(result, result_s3_cycle());
    assert_eq!(result.attachments, attach_paths);
    for path in &result.attachments {
        assert_eq!(
            bytes(&run_folder.join(path)),
            TEXT_TRACE_S3_CYCLE.as_bytes(),
            "{path}"
        );
    }
    assert_eq!(read_attachment(&run_folder, &trace), Ok(bodies(&captured)));
    remove(&scratch);
}

/// `hbs_run_store.md` 14.2: each attachment counts its own lines from 0, a name used again
/// after its `stop` appends to the same file and goes on counting, and the record keeps its
/// own numbers.
///
/// The slips it catches: a name used again that starts a new file, empties it, is refused
/// because its file is there, or counts from 0 again; one count shared by the handles or with
/// the record; an attachment line that moves the record's `n`.
#[test]
fn a_name_used_again_goes_on_in_its_file_and_each_file_counts_its_own_lines() {
    let scratch = scratch("attach-again");
    let out = out_in(&scratch);
    let mut store = created(&out, RUN, Source::Simulated);
    let run_folder = store.folder().to_owned();
    let events = events_s3_cycle();
    let Some(stop) = events.iter().find_map(|line| match &line.body {
        EventBody::Resource(resource) if resource.op == ResourceOp::Stop => Some(line.body.clone()),
        _ => None,
    }) else {
        panic!("s3_cycle has no stop line");
    };
    let captured = trace_s3_cycle();
    let (trace, other) = (handle("trace"), handle("other"));

    assert_eq!(store.append(&events[0].body), Ok(0));
    for line in &captured[..3] {
        assert_eq!(store.append_attachment(&trace, &line.body), Ok(line.n));
    }
    assert_eq!(store.append_attachment(&other, &captured[5].body), Ok(0));
    // The capture stops and its name is used again: the same file goes on.
    assert_eq!(store.append(&stop), Ok(1));
    for line in &captured[3..] {
        assert_eq!(store.append_attachment(&trace, &line.body), Ok(line.n));
    }
    assert_eq!(store.append_attachment(&other, &captured[4].body), Ok(1));
    assert_eq!(store.append(&EventBody::Tail), Ok(2));
    drop(store);

    assert_eq!(
        names(&run_folder.join(ATTACHMENTS)),
        ["other.jsonl", "trace.jsonl"]
    );
    assert_eq!(
        bytes(&attachment(&run_folder, "trace.jsonl")),
        TEXT_TRACE_S3_CYCLE.as_bytes()
    );
    let in_other = [
        event(0, Source::Simulated, captured[5].body.clone()),
        event(1, Source::Simulated, captured[4].body.clone()),
    ];
    assert_eq!(
        bytes(&attachment(&run_folder, "other.jsonl")),
        lines(&in_other)
    );
    let in_record = [
        events[0].clone(),
        event(1, Source::Simulated, stop),
        event(2, Source::Simulated, EventBody::Tail),
    ];
    assert_eq!(bytes(&run_folder.join(RECORD)), lines(&in_record));
    assert_eq!(read_attachment(&run_folder, &trace), Ok(bodies(&captured)));
    assert_eq!(read_attachment(&run_folder, &other), Ok(bodies(&in_other)));
    remove(&scratch);
}

/// `hbs_run_store.md` 14.2: an attachment is written with the record's unit table and read
/// back with it, without a registry: before the record's first header the product table,
/// after it that header's table; a header in an attachment, and a second header of the
/// record, give no table. Reading takes the table of the record's first header.
///
/// The slips it catches: an attachment written or read with the product table after the
/// record's header (the quantity in `rpm` refused, or read back as a value that keeps its
/// text), a header in an attachment that gives the record or the attachment a table, the
/// table of the record's second header, a refused first line that creates the folder or the
/// file, and a reader that takes the table of a later header of the record.
#[test]
fn an_attachment_is_written_and_read_with_the_unit_table_of_its_record() {
    let scratch = scratch("attach-units");
    let out = out_in(&scratch);
    let mut store = created(&out, RUN, Source::Simulated);
    let run_folder = store.folder().to_owned();
    let speed = handle("speed");
    let (header, in_rpm) = demo_fan_declaring("rpm");

    // Before the record's header the product table holds no rpm; nothing is created.
    assert_unit_refused(store.append_attachment(&speed, &in_rpm), 1, "rpm");
    assert_eq!(names(&run_folder), [RECORD]);
    // A header in an attachment gives no table, to the record or to the attachment.
    assert_eq!(store.append_attachment(&speed, &header), Ok(0));
    assert_unit_refused(store.append(&in_rpm), 1, "rpm");
    assert_unit_refused(store.append_attachment(&speed, &in_rpm), 2, "rpm");
    // The record's first header gives its table to the attachment lines after it.
    assert_eq!(store.append(&header), Ok(0));
    assert_eq!(store.append_attachment(&speed, &in_rpm), Ok(1));
    // A second header of the record changes nothing.
    let (second, in_krpm) = demo_fan_declaring("krpm");
    assert_eq!(store.append(&second), Ok(1));
    assert_unit_refused(store.append_attachment(&speed, &in_krpm), 3, "krpm");
    drop(store);
    assert_eq!(
        read_attachment(&run_folder, &speed),
        Ok(vec![header, in_rpm])
    );

    // A line in the unit of the record's second header, written by hand with that header's
    // table, keeps its text: the reader has the table of the first header.
    let EventBody::Header(second_header) = &second else {
        panic!("not a header");
    };
    let line = match encode_line(
        &event(0, Source::Simulated, in_krpm.clone()),
        &unit_table(second_header).0,
    ) {
        Ok(line) => format!("{line}\n"),
        Err(error) => panic!("{error:?}"),
    };
    write(&attachment(&run_folder, "planted.jsonl"), line.as_bytes());
    let EventBody::Action(mut kept) = in_krpm else {
        panic!("not an action");
    };
    let value = quantity_in(&mut kept, "krpm");
    let Some(Value::Quantity(quantity)) = value.known() else {
        panic!("not a quantity: {value:?}");
    };
    let number = quantity.value;
    *value = LineValue::UnknownUnit(UnknownUnit {
        value: number,
        symbol: "krpm".to_owned(),
    });
    assert_eq!(
        read_attachment(&run_folder, &handle("planted")),
        Ok(vec![EventBody::Action(kept)])
    );
    remove(&scratch);
}

/// `hbs_run_store.md` 5 items 2 and 4, for an attachment: a header of another source and a
/// line the codec refuses write nothing, the refused line is number `n + 1` of its file, and
/// the next line keeps that `n`.
///
/// The slips it catches: a refused first line that creates `attachments\` or the file, part
/// of a refused line written, a refused line numbered in the record or by its `n`, its `n`
/// used up, a header of another source written, and a refusal that moves the record's `n`.
#[test]
fn a_line_the_store_refuses_writes_nothing_and_keeps_its_n() {
    let scratch = scratch("attach-refuse");
    let out = out_in(&scratch);
    let mut store = created(&out, RUN, Source::Simulated);
    let run_folder = store.folder().to_owned();
    let trace = handle("trace");
    let captured = trace_s3_cycle();
    assert_eq!(store.append(&s3_cycle_header_for(Source::Simulated)), Ok(0));

    match store.append_attachment(&trace, &unwritable()) {
        Err(StoreError::Line {
            number: 1,
            error: WireError::Unencodable { .. },
        }) => {}
        other => panic!("{other:?}"),
    }
    assert_eq!(
        store.append_attachment(&trace, &s3_cycle_header_for(Source::Bench)),
        Err(StoreError::SourceMismatch)
    );
    assert_eq!(names(&run_folder), [RECORD]);

    assert_eq!(store.append_attachment(&trace, &captured[0].body), Ok(0));
    match store.append_attachment(&trace, &unwritable()) {
        Err(StoreError::Line {
            number: 2,
            error: WireError::Unencodable { .. },
        }) => {}
        other => panic!("{other:?}"),
    }
    assert_eq!(
        store.append_attachment(&trace, &s3_cycle_header_for(Source::Bench)),
        Err(StoreError::SourceMismatch)
    );
    assert_eq!(store.append_attachment(&trace, &captured[1].body), Ok(1));
    assert_eq!(store.append(&EventBody::Tail), Ok(1));
    drop(store);
    assert_eq!(
        bytes(&attachment(&run_folder, "trace.jsonl")),
        lines(&captured[..2])
    );
    remove(&scratch);
}

/// `hbs_run_store.md` 5 item 1, for an attachment: after a failed write the attachment takes
/// no more lines, and the record and the other attachments go on. The test locks the
/// attachment from a second handle, so that the store's write fails, and then releases it.
///
/// The slips it catches: a failed write not reported or reported without the attachment's
/// path, a line after a torn one once writing works again, and a failure of one file that
/// stops the record or another attachment.
#[test]
fn after_a_failed_write_the_attachment_takes_no_more_lines_and_the_rest_goes_on() {
    let scratch = scratch("attach-write");
    let out = out_in(&scratch);
    let mut store = created(&out, RUN, Source::Simulated);
    let run_folder = store.folder().to_owned();
    let path = attachment(&run_folder, "trace.jsonl");
    let (trace, other) = (handle("trace"), handle("other"));
    let captured = trace_s3_cycle();
    assert_eq!(store.append(&s3_cycle_header_for(Source::Simulated)), Ok(0));
    assert_eq!(store.append_attachment(&trace, &captured[0].body), Ok(0));

    let locked = match File::open(&path) {
        Ok(file) => file,
        Err(error) => panic!("{error}"),
    };
    if let Err(error) = locked.lock() {
        panic!("locking {} failed: {error}", path.display());
    }
    let detail = match store.append_attachment(&trace, &captured[1].body) {
        Err(StoreError::Write {
            path: failed,
            detail,
        }) => {
            assert_eq!(failed, path);
            assert!(!detail.is_empty());
            detail
        }
        other => panic!("{other:?}"),
    };
    drop(locked);
    for line in &captured[1..4] {
        assert_eq!(
            store.append_attachment(&trace, &line.body),
            Err(StoreError::Write {
                path: path.clone(),
                detail: detail.clone(),
            })
        );
    }
    assert_eq!(store.append(&EventBody::Tail), Ok(1));
    assert_eq!(store.append_attachment(&other, &captured[1].body), Ok(0));
    drop(store);
    assert_eq!(bytes(&path), lines(&captured[..1]));
    remove(&scratch);
}

/// A handle Windows keeps for a device (`nul` in three cases here; the whole list is the unit
/// test of `src/lib.rs`, which opens nothing) is `InvalidName` on both sides and nothing is
/// opened, created or read; a name that only looks like one is a file (`hbs_run_store.md` 13
/// row 19).
///
/// The slips it catches: a device opened as an attachment (the lines of `nul` lost), the
/// check made on one side only, made after the record is read, made in one case only, and a
/// check that refuses names that are no device.
#[test]
fn a_handle_windows_keeps_for_a_device_is_invalid_name_and_nothing_is_opened() {
    let scratch = scratch("attach-device");
    let out = out_in(&scratch);
    let mut store = created(&out, RUN, Source::Simulated);
    let run_folder = store.folder().to_owned();
    let captured = trace_s3_cycle();
    for text in ["nul", "NUL", "Nul"] {
        let refused = StoreError::InvalidName {
            name: text.to_owned(),
        };
        assert_eq!(
            store.append_attachment(&handle(text), &captured[0].body),
            Err(refused.clone()),
            "{text}"
        );
        assert_eq!(
            read_attachment(&run_folder, &handle(text)),
            Err(refused.clone()),
            "{text}"
        );
        // The name is looked at before the record: a folder without one gives the same.
        assert_eq!(
            read_attachment(&scratch, &handle(text)),
            Err(refused),
            "{text}"
        );
    }
    assert_eq!(names(&run_folder), [RECORD]);
    for text in ["null", "nul_", "com", "com10", "lpt_1", "console"] {
        assert_eq!(
            store.append_attachment(&handle(text), &captured[0].body),
            Ok(0),
            "{text}"
        );
    }
    drop(store);
    assert_eq!(
        names(&run_folder.join(ATTACHMENTS)),
        [
            "com.jsonl",
            "com10.jsonl",
            "console.jsonl",
            "lpt_1.jsonl",
            "nul_.jsonl",
            "null.jsonl"
        ]
    );
    remove(&scratch);
}

/// `hbs_run_store.md` 14.2 and 8 item 2: an attachment file the store did not create is
/// `Exists` and stays as it is; on a file system that does not tell case apart (the scratch
/// folder on NTFS) a handle that differs from an earlier one only in case meets that file.
///
/// The slips it catches: an existing file opened and appended to, emptied or replaced, and two
/// handles that share one file because the file system folds their case.
#[test]
fn an_attachment_file_the_store_did_not_create_is_exists_and_stays_as_it_was() {
    let scratch = scratch("attach-exists");
    let out = out_in(&scratch);
    let mut store = created(&out, RUN, Source::Simulated);
    let run_folder = store.folder().to_owned();
    let captured = trace_s3_cycle();
    folder(&run_folder.join(ATTACHMENTS));
    let planted = attachment(&run_folder, "trace.jsonl");
    write(&planted, b"another capture's line\n");
    assert_eq!(
        store.append_attachment(&handle("trace"), &captured[0].body),
        Err(StoreError::Exists {
            path: planted.clone()
        })
    );
    assert_eq!(bytes(&planted), b"another capture's line\n");

    assert_eq!(
        store.append_attachment(&handle("bus"), &captured[0].body),
        Ok(0)
    );
    assert_eq!(
        store.append_attachment(&handle("BUS"), &captured[1].body),
        Err(StoreError::Exists {
            path: attachment(&run_folder, "BUS.jsonl")
        })
    );
    assert_eq!(
        store.append_attachment(&handle("bus"), &captured[1].body),
        Ok(1)
    );
    drop(store);
    assert_eq!(
        bytes(&attachment(&run_folder, "bus.jsonl")),
        lines(&captured[..2])
    );
    remove(&scratch);
}

/// `hbs_run_store.md` 7, `Create`: the folder `attachments\` or the file that cannot be
/// created is named, nothing is written, and the record goes on.
///
/// The slips it catches: a file standing where `attachments\` belongs taken for the folder,
/// emptied or replaced, a failure reported with another path or as another error, and a
/// failure that uses up a number of the record.
#[test]
fn a_folder_or_file_that_cannot_be_created_is_create_with_its_path() {
    let scratch = scratch("attach-create");
    let out = out_in(&scratch);
    let mut store = created(&out, RUN, Source::Simulated);
    let run_folder = store.folder().to_owned();
    let captured = trace_s3_cycle();
    let blocking = run_folder.join(ATTACHMENTS);
    write(&blocking, b"a file where the folder belongs");
    match store.append_attachment(&handle("trace"), &captured[0].body) {
        Err(StoreError::Create { path, detail }) => {
            assert_eq!(path, blocking);
            assert!(!detail.is_empty());
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(bytes(&blocking), b"a file where the folder belongs");
    assert_eq!(store.append(&s3_cycle_header_for(Source::Simulated)), Ok(0));
    drop(store);
    assert_eq!(names(&run_folder), [ATTACHMENTS, RECORD]);

    // A file name longer than the file system takes (an identifier has no length bound).
    let mut other = created(&out, "0000abce", Source::Simulated);
    let long = "a".repeat(300);
    let expected = attachment(other.folder(), &format!("{long}.jsonl"));
    match other.append_attachment(&handle(&long), &captured[0].body) {
        Err(StoreError::Create { path, detail }) => {
            assert_eq!(path, expected);
            assert!(!detail.is_empty());
        }
        result => panic!("{result:?}"),
    }
    assert_eq!(
        names(&other.folder().join(ATTACHMENTS)),
        Vec::<String>::new()
    );
    drop(other);
    remove(&scratch);
}

/// `hbs_run_store.md` 14.2: what is not there is `Read` with its path, never an empty
/// attachment: the record first, then the attachment.
///
/// The slips it catches: a missing attachment read as no lines, a missing record read as the
/// product table, and a path that names neither file.
#[test]
fn an_attachment_or_record_that_is_not_there_is_read_with_its_path() {
    let scratch = scratch("attach-missing");
    let trace = handle("trace");
    let no_record = scratch.join("기록 없는 폴더");
    folder(&no_record.join(ATTACHMENTS));
    write(
        &attachment(&no_record, "trace.jsonl"),
        &line_of(&trace_s3_cycle()[0]),
    );
    match read_attachment(&no_record, &trace) {
        Err(StoreError::Read { path, detail }) => {
            assert_eq!(path, no_record.join(RECORD));
            assert!(!detail.is_empty());
        }
        other => panic!("{other:?}"),
    }

    let no_attachment = scratch.join("첨부 없는 폴더");
    folder(&no_attachment);
    write(&no_attachment.join(RECORD), &line_of(&events_pass()[0]));
    for with_folder in [false, true] {
        if with_folder {
            folder(&no_attachment.join(ATTACHMENTS));
        }
        match read_attachment(&no_attachment, &trace) {
            Err(StoreError::Read { path, detail }) => {
                assert_eq!(path, attachment(&no_attachment, "trace.jsonl"));
                assert!(!detail.is_empty());
            }
            other => panic!("attachments folder {with_folder}: {other:?}"),
        }
    }
    remove(&scratch);
}

/// `hbs_run_store.md` 14.2: every whole line of an attachment is one body, in file order; the
/// first line that is not a record line stops the reading with its number in the attachment,
/// and the bytes after the last LF are a torn line, never dropped. The `n` and the source of
/// the lines are not looked at. Every file is the test's own, beside a record holding the
/// header of `pass`.
///
/// The slips it catches: a torn last line dropped or read as a body, a bad line skipped, read
/// lossily or numbered otherwise, members this version does not know dropped (FB-2), an empty
/// attachment read as an error, and bodies sorted, renumbered or refused for their `n` or
/// source.
#[test]
fn every_whole_line_of_an_attachment_is_a_body_and_the_first_bad_one_stops_the_reading() {
    let scratch = scratch("attach-read");
    let run = scratch.join("손으로 쓴 실행");
    folder(&run.join(ATTACHMENTS));
    write(&run.join(RECORD), &line_of(&events_pass()[0]));
    let captured = trace_s3_cycle();
    let whole = lines(&captured[..2]);
    let third = match String::from_utf8(line_of(&captured[2])) {
        Ok(line) => line,
        Err(error) => panic!("{error}"),
    };
    let Some(members) = third
        .strip_suffix('\n')
        .and_then(|line| line.strip_prefix('{'))
        .and_then(|line| line.strip_suffix('}'))
    else {
        panic!("not an object: {third}");
    };
    let twice = format!("{{{members},{members}}}");
    let duplicate = match decode_line(&twice, &UnitTable::product()) {
        Err(error) => error,
        Ok(received) => panic!("read as {:?}: {twice}", received.value),
    };
    assert!(
        matches!(duplicate, WireError::DuplicateKey { .. }),
        "{duplicate:?}"
    );
    let widened = format!("{{\"zz_later\":0,{members}}}\n");
    let shuffled = [
        event(7, Source::Bench, captured[3].body.clone()),
        event(2, Source::Simulated, captured[1].body.clone()),
    ];
    let cases: [ReadCase; 7] = [
        ("empty", Vec::new(), Ok(Vec::new())),
        ("whole", whole.clone(), Ok(bodies(&captured[..2]))),
        ("as_they_are", lines(&shuffled), Ok(bodies(&shuffled))),
        (
            "torn",
            [whole.clone(), third.trim_end().as_bytes().to_vec()].concat(),
            Err(StoreError::MissingLf {
                number: 3,
                raw: third.trim_end().as_bytes().to_vec(),
            }),
        ),
        (
            "not_utf8",
            [
                whole.clone(),
                b"\xff\n".to_vec(),
                third.clone().into_bytes(),
            ]
            .concat(),
            Err(StoreError::Line {
                number: 3,
                error: WireError::NotObject,
            }),
        ),
        (
            "codec",
            [
                whole.clone(),
                format!("{twice}\n").into_bytes(),
                b"{".to_vec(),
            ]
            .concat(),
            Err(StoreError::Line {
                number: 3,
                error: duplicate,
            }),
        ),
        (
            "unknown",
            [widened.into_bytes(), whole].concat(),
            Err(StoreError::UnknownFields {
                number: 1,
                fields: vec!["zz_later".to_owned()],
            }),
        ),
    ];
    for (name, file, expected) in cases {
        write(&attachment(&run, &format!("{name}.jsonl")), &file);
        assert_eq!(read_attachment(&run, &handle(name)), expected, "{name}");
    }
    remove(&scratch);
}

/// `hbs_run_store.md` 14.2: the table is the record's, read as `read_run` reads the record up
/// to and with its first header; a bad record line on the way is that line's error, numbered
/// in the record, and the lines after the header are not read for the table. A record whose
/// whole lines hold no header (empty, or a tail and a torn header) gives the product table.
///
/// The slips it catches: a record line before the header skipped or read lossily, a reader
/// that reads the whole record for the table (a bad line after the header would stop it), and
/// a record without a header refused or its torn line read.
#[test]
fn the_record_is_read_up_to_its_first_header_for_the_table() {
    let scratch = scratch("attach-record");
    let trace = handle("trace");
    let attached = trace_s3_cycle();
    let header = line_of(&events_pass()[0]);
    let cases: [ReadCase; 4] = [
        (
            "bad first",
            [b"\xff\n".to_vec(), header.clone()].concat(),
            Err(StoreError::Line {
                number: 1,
                error: WireError::NotObject,
            }),
        ),
        (
            "bad after",
            [header.clone(), b"\xff\n{".to_vec()].concat(),
            Ok(bodies(&attached[..1])),
        ),
        ("empty", Vec::new(), Ok(bodies(&attached[..1]))),
        (
            "no header",
            [
                line_of(&event(0, Source::Simulated, EventBody::Tail)),
                header[..10].to_vec(),
            ]
            .concat(),
            Err(StoreError::MissingLf {
                number: 2,
                raw: header[..10].to_vec(),
            }),
        ),
    ];
    for (name, record, expected) in cases {
        let run = scratch.join(name);
        folder(&run.join(ATTACHMENTS));
        write(&run.join(RECORD), &record);
        write(&attachment(&run, "trace.jsonl"), &line_of(&attached[0]));
        assert_eq!(read_attachment(&run, &trace), expected, "{name}");
    }
    remove(&scratch);
}

/// Regression for decision 53.2: decoded bodies lose the source, number, bytes, and the torn row.
#[test]
fn attachment_lines_keep_event_identity_and_even_undecodable_raw_bytes() {
    let root = scratch("attachment-raw");
    let folder = root.join("example");
    std::fs::create_dir_all(folder.join("attachments"))
        .unwrap_or_else(|error| panic!("attachment case: {error:?}"));
    std::fs::write(folder.join("run.jsonl"), b"")
        .unwrap_or_else(|error| panic!("attachment case: {error:?}"));
    let row = include_bytes!("../../../../fixtures/s1/runs/pass.run.jsonl")
        .split_inclusive(|&byte| byte == b'\n')
        .next_back()
        .unwrap_or_else(|| panic!("hand record has no tail"));
    let raw = [row, b"\xff\r\n".as_slice(), b"partial"].concat();
    std::fs::write(folder.join("attachments/trace.jsonl"), &raw)
        .unwrap_or_else(|error| panic!("attachment case: {error:?}"));
    let seen = hbs_run_store::read_attachment_lines(&folder, &handle("trace"))
        .unwrap_or_else(|error| panic!("attachment case: {error:?}"));
    assert_eq!(seen.len(), 3);
    assert_eq!(seen[0].raw, row);
    let first = seen[0]
        .event
        .as_ref()
        .unwrap_or_else(|error| panic!("attachment case: {error:?}"));
    assert_eq!((first.n, first.source), (31, Source::Simulated));
    assert!(seen[1].event.is_err() && seen[2].event.is_err());
    assert_eq!(
        seen.iter()
            .flat_map(|l| l.raw.iter().copied())
            .collect::<Vec<_>>(),
        raw
    );
    remove(&root);
}
