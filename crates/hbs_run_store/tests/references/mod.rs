//! The reference records of contract 19 (`fixtures/s1/runs/`) through the store
//! (`hbs_run_store.md` 10): the events of every scenario appended and read back are the same
//! events, the file is the reference byte for byte (the header after `mask_header`), it folds
//! to the scenario's result (EXE-3), and a record cut anywhere reads as its whole lines and the
//! bytes after them.

use crate::support::{
    RECORD, STARTED, Scenario, append_all, bytes, created, folder, header_of, out_in, remove,
    scenarios, scratch, write,
};
use hbs_record::{Event, EventBody, exit_code, fold};
use hbs_run_store::{RunRecord, StoreError, read_run};
use hbs_schema::Source;
use hbs_wire::record::{MASK, mask_header};
use std::path::Path;

/// The bytes of the record the store wrote for the events in a new run of `out`, and the
/// record read back.
fn written(out: &Path, run: &str, events: &[Event]) -> (Vec<u8>, RunRecord) {
    let mut store = created(out, run, Source::Simulated);
    append_all(&mut store, events);
    let file = bytes(&store.folder().join(RECORD));
    let record = match read_run(store.folder()) {
        Ok(record) => record,
        Err(error) => panic!("read_run {}: {error:?}", store.folder().display()),
    };
    (file, record)
}

/// The run ids `00000001`, `00000002`, ... (eight lowercase hex digits).
fn run_id(place: usize) -> String {
    format!("{:08x}", place + 1)
}

/// The slip it catches: a store that writes other bytes than the reference (members, order,
/// spacing, line ends, a byte order mark), loses or adds an event on the way back, or a record
/// read back that folds to another result or exit code than the scenario's.
#[test]
fn every_reference_record_written_and_read_back_is_its_events_and_its_bytes() {
    let scratch = scratch("ref-bytes");
    let out = out_in(&scratch);
    for (place, scenario) in scenarios().into_iter().enumerate() {
        let Scenario {
            id,
            text,
            events,
            result,
            exit,
        } = scenario;
        let (file, record) = written(&out, &run_id(place), &events);
        assert_eq!(file, text.as_bytes(), "{id}: the file is the reference");
        assert_eq!(record.events, events, "{id}: the events read back");
        let folded = fold(&record.events);
        assert_eq!(folded, Ok(result), "{id}: the fold of the record read back");
        assert_eq!(folded.map(|result| exit_code(&result)), Ok(exit), "{id}");
    }
    remove(&scratch);
}

/// The slip it catches: a header written with members changed, dropped or out of place where
/// a run differs from the reference (`tool.version`, `run`, the start time, the input paths
/// with Hangul and spaces), so that only the mask hides it; or any other line that differs.
/// The header holds the values of a real run; after `mask_header` the first line is the
/// reference's, and every other line is the reference's as it is.
#[test]
fn a_record_with_the_values_of_a_run_is_the_reference_after_the_header_mask() {
    let scratch = scratch("ref-mask");
    let out = out_in(&scratch);
    for (place, scenario) in scenarios().into_iter().enumerate() {
        let id = scenario.id;
        let run = run_id(place);
        let mut header = header_of(&scenario.events);
        header.tool.version = "0.1.0".to_owned();
        header.run.clone_from(&run);
        header.started_utc = STARTED.to_owned();
        for (k, input) in header.inputs.iter_mut().enumerate() {
            assert_eq!(input.path, MASK, "{id}: the fixture header is masked");
            input.path = format!("시험 폴더\\입력 {k}.toml");
        }
        let mut events = scenario.events.clone();
        events[0].body = EventBody::Header(header);
        let (file, record) = written(&out, &run, &events);
        assert_eq!(record.events, events, "{id}: the events read back");

        let text = match String::from_utf8(file) {
            Ok(text) => text,
            Err(error) => panic!("{id}: the record is not UTF-8: {error}"),
        };
        let lines: Vec<&str> = text.split_inclusive('\n').collect();
        let reference: Vec<&str> = scenario.text.split_inclusive('\n').collect();
        assert_eq!(lines.len(), reference.len(), "{id}: lines");
        let (first, rest) = match lines.split_first() {
            Some(split) => split,
            None => panic!("{id}: no line"),
        };
        let Some(first) = first.strip_suffix('\n') else {
            panic!("{id}: the header has no LF");
        };
        assert_ne!(
            format!("{first}\n"),
            reference[0],
            "{id}: the header holds the run's values"
        );
        assert_eq!(
            mask_header(first).map(|masked| format!("{masked}\n")),
            Ok(reference[0].to_owned()),
            "{id}: the masked header"
        );
        assert_eq!(rest, &reference[1..], "{id}: the lines after the header");
    }
    remove(&scratch);
}

/// The slip it catches: a reader that drops, repairs or reads a cut line, loses a whole line
/// before the cut, or gives an empty `trailing` where a cut falls on a line end. Every
/// reference record is cut at the start, after the first byte, in the middle and before the
/// LF of every line; each cut file is the test's own, in a folder of its own.
#[test]
fn a_reference_record_cut_anywhere_reads_its_whole_lines_and_keeps_the_rest() {
    let scratch = scratch("ref-cut");
    let mut cuts = 0usize;
    for scenario in scenarios() {
        let id = scenario.id;
        let text = scenario.text.as_bytes();
        let run = scratch.join(format!("{id} 잘린 기록"));
        folder(&run);
        let mut start = 0usize;
        for (whole, line) in scenario.text.split_inclusive('\n').enumerate() {
            let length = line.len() - 1;
            for offset in [0, 1, length / 2, length] {
                let cut = start + offset;
                write(&run.join(RECORD), &text[..cut]);
                let expected = if offset == 0 {
                    Ok(RunRecord {
                        events: scenario.events[..whole].to_vec(),
                    })
                } else {
                    Err(StoreError::MissingLf {
                        number: whole as u64 + 1,
                        raw: text[start..cut].to_vec(),
                    })
                };
                assert_eq!(read_run(&run), expected, "{id} cut at byte {cut}");
                cuts += 1;
            }
            start += line.len();
        }
        assert_eq!(start, text.len(), "{id}");
    }
    assert_eq!(cuts, 4 * 192);
    remove(&scratch);
}
