//! FX-START (FR judgment 96 wave 3; FR-UXB-25, FR-GAP-10 (2), FR-GAP-14, FR-FNB-27;
//! `hbs_wire.md` 25.1.1): the start's new members, held against hand bytes
//! (`fixtures/s9/start/`). No codec made these bytes.

use super::*;
use hbs_wire::WireError;

const LINES: &str = include_str!("../../../../fixtures/s9/start/start.lines");
const TRANSCRIPT: &str = include_str!("../../../../fixtures/s9/start/start.transcript");

fn line(n: usize) -> &'static str {
    let lines: Vec<_> = LINES.lines().collect();
    assert_eq!(lines[0], "hbs-lines 1 control");
    assert_eq!(lines.len(), 6);
    lines[n]
}

/// The start of `text`, read and written back to the same bytes, with nothing unknown.
fn round(text: &str) -> Start {
    let received = Start::decode(&raw(text)).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    assert!(received.unknown_fields.is_empty(), "{text}");
    let written = received
        .value
        .encode()
        .unwrap_or_else(|e| panic!("{text}: {e:?}"));
    assert_eq!(written.get(), text);
    received.value
}

fn refused(text: &str) -> WireError {
    match Start::decode(&raw(text)) {
        Ok(read) => panic!("{text} read as {:?}", read.value),
        Err(error) => error,
    }
}

/// Catches the run digest of each test file lost or reordered, a start that carries both run
/// digests or neither, an image override lost, its name or path swapped, real speed taken on a
/// bench start, and an empty list written where the member is absent. Every line of the file
/// keeps its bytes.
#[test]
fn the_new_members_of_a_start_keep_their_hand_bytes() {
    let two = round(line(1));
    assert_eq!(two.input_sha256, None);
    assert_eq!(two.test_inputs, ["4".repeat(64), "5".repeat(64)]);
    assert_eq!(two.tests.len(), 2);
    assert_eq!(two.selection.tags, ["smoke"]);
    assert!(two.images.is_empty());
    assert_eq!(two.real_time, None);

    let images = round(line(2));
    assert_eq!(images.input_sha256, Some("6".repeat(64)));
    assert!(images.test_inputs.is_empty());
    assert_eq!(
        images.images,
        [
            ImageInput {
                name: "app".into(),
                path: "C:\\EXAMPLE\\빌드 폴더\\app.elf".into(),
            },
            ImageInput {
                name: "boot".into(),
                path: "images/boot.hex".into(),
            },
        ]
    );

    let real = round(line(3));
    assert_eq!((real.monitor, real.real_time), (Some(true), Some(true)));

    let bench = round(line(4));
    assert_eq!(bench.target, Known::Known(Target::Bench));
    assert_eq!(bench.bench_session, Some(7));
    assert_eq!(bench.test_inputs.len(), 2);
    assert_eq!(bench.images.len(), 1);

    // A client that knows the run input digest of the whole run gives it for two files too;
    // `false` is a value the start carries, as received.
    let whole = round(line(5));
    assert_eq!(whole.input_sha256, Some("7".repeat(64)));
    assert_eq!(whole.real_time, Some(false));

    // The bytes of before: without the new members a start reads and writes as it did.
    let before = round(&line(3).replace(",\"monitor\":true,\"real_time\":true", ""));
    assert_eq!((before.images.len(), before.real_time), (0, None));
}

/// Catches a start accepted with run digests that do not name its tests: both forms, neither,
/// one per test for a single test, a count that is not the tests', a digest that is not 64
/// lowercase hex digits; and real speed or an empty list accepted.
#[test]
fn a_start_whose_run_digests_or_new_members_do_not_fit_is_refused() {
    let two = line(1);
    let whole = format!("\"input_sha256\":\"{}\",", "8".repeat(64));
    let both = two.replace("\"test_inputs\"", &format!("{whole}\"test_inputs\""));
    assert_eq!(
        refused(&both),
        WireError::WrongType {
            field: "test_inputs"
        }
    );
    let neither = two.replace(
        &format!(
            "\"test_inputs\":[\"{}\",\"{}\"],",
            "4".repeat(64),
            "5".repeat(64)
        ),
        "",
    );
    assert_eq!(
        refused(&neither),
        WireError::Missing {
            field: "input_sha256"
        }
    );
    let short = two.replace(&format!(",\"{}\"]", "5".repeat(64)), "]");
    assert_eq!(
        refused(&short),
        WireError::WrongType {
            field: "test_inputs"
        }
    );
    let one = line(3).replace(
        &format!("\"input_sha256\":\"{}\"", "6".repeat(64)),
        &format!("\"test_inputs\":[\"{}\"]", "6".repeat(64)),
    );
    assert_eq!(
        refused(&one),
        WireError::WrongType {
            field: "test_inputs"
        }
    );
    let upper = two.replace(&"5".repeat(64), &"A".repeat(64));
    assert_eq!(
        refused(&upper),
        WireError::WrongType {
            field: "test_inputs"
        }
    );
    let empty = two.replace(
        &format!(
            "\"test_inputs\":[\"{}\",\"{}\"]",
            "4".repeat(64),
            "5".repeat(64)
        ),
        "\"test_inputs\":[]",
    );
    assert_eq!(
        refused(&empty),
        WireError::WrongType {
            field: "test_inputs"
        }
    );
    let no_images = line(4).replace(
        ",\"images\":[{\"name\":\"app\",\"path\":\"images/app.elf\"}]",
        ",\"images\":[]",
    );
    assert_eq!(
        refused(&no_images),
        WireError::WrongType { field: "images" }
    );
    let bench_real_time = format!("{},\"real_time\":true}}", line(4).trim_end_matches('}'));
    assert_eq!(
        refused(&bench_real_time),
        WireError::WrongType { field: "real_time" }
    );
    let nameless = line(2).replace("{\"name\":\"boot\",", "{");
    assert_eq!(refused(&nameless), WireError::Missing { field: "name" });

    // The writer refuses what the reader refuses.
    let mut start = round(line(1));
    start.input_sha256 = Some("8".repeat(64));
    assert!(start.encode().is_err());
    start.test_inputs.clear();
    start.input_sha256 = None;
    assert!(start.encode().is_err());
    let mut bench = round(line(4));
    bench.real_time = Some(true);
    assert!(bench.encode().is_err());
}

/// Catches a line of the hand transcript that is not the body of its method: the start with
/// every new member, its answer and the run's end (`fixtures/s9/start/start.transcript`).
#[test]
fn the_hand_transcript_reads_as_typed_bodies() {
    let mut lines = TRANSCRIPT.lines();
    assert!(
        lines
            .next()
            .unwrap()
            .starts_with("hbs-transcript 1 control")
    );
    let mut start = None;
    for line in lines {
        let (_, json) = line.split_at(2);
        let message = hbs_rpc_free_parse(json);
        if message.get("method").and_then(|m| m.as_str()) == Some("run.start") {
            let params = serde_json_params(json);
            start = Some(round(&params));
        }
    }
    let start = start.expect("the transcript starts a run");
    assert_eq!(start.tests.len(), 2);
    assert_eq!(start.test_inputs.len(), 2);
    assert_eq!(start.images[0].name, "app");
    assert_eq!(start.real_time, Some(true));
    // Masking leaves every line of the transcript as it is: its variable values are masked.
    for line in TRANSCRIPT.lines().skip(1) {
        let json = &line[2..];
        assert_eq!(mask_transcript_line(json).unwrap(), json, "{line}");
    }
}

/// The members of a JSON-RPC line as a JSON value (only to find its method).
fn hbs_rpc_free_parse(json: &str) -> serde_json::Value {
    serde_json::from_str(json).unwrap_or_else(|e| panic!("{json}: {e}"))
}

/// The bytes of the `params` member of a JSON-RPC line, as written.
fn serde_json_params(json: &str) -> String {
    let at = json
        .find("\"params\":")
        .unwrap_or_else(|| panic!("no params: {json}"))
        + "\"params\":".len();
    // The params object is the last member of a request line: up to the closing brace.
    json[at..json.len() - 1].to_owned()
}
