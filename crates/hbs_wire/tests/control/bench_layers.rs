//! Package LB-N (contract change P2-C, ADR 0057; `hbs_wire.md` "P2-C"): the bench input with and
//! without the local layer, the evidence of a value the local layer wrote and of a device without
//! an address, and the refusal `bench_local_mismatch`, held against the hand bytes of
//! `fixtures/s11/bench_layers/control.lines`. No codec made these bytes.

use super::*;

const LINES: &str = include_str!("../../../../fixtures/s11/bench_layers/control.lines");

fn line(n: usize) -> &'static str {
    let lines: Vec<_> = LINES.lines().collect();
    assert_eq!(lines[0], "hbs-lines 1 control");
    assert_eq!(lines.len(), 7);
    lines[n]
}

/// The body of `text`, read and written back to the same bytes, with nothing unknown.
fn round<T: Body>(text: &str) -> T {
    let raw = raw(text);
    let received = T::decode(&raw).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    assert!(received.unknown_fields.is_empty(), "{text}");
    let written = received
        .value
        .encode()
        .unwrap_or_else(|e| panic!("{text}: {e:?}"));
    assert_eq!(written.get(), text);
    received.value
}

fn file(path: &str, digit: char) -> InputFile {
    InputFile {
        path: path.into(),
        sha256: digit.to_string().repeat(64),
    }
}

/// Catches a local layer dropped from the bench input or written in another place than right
/// after `bench`, a bench input without one that writes a member in its place, and the two
/// layers swapped.
#[test]
fn the_bench_input_carries_the_local_layer_right_after_the_bench() {
    let with: BenchFiles = round(line(1));
    assert_eq!(
        with,
        BenchFiles {
            bench: file("benches/desk3.bench.toml", '1'),
            bench_local: Some(file("benches/desk3.bench.local.toml", '2')),
            profile_chain: vec![file("duts/ecu_a.dut.toml", '3')],
            manual: None,
        }
    );
    let without: BenchFiles = round(line(2));
    assert_eq!(
        without,
        BenchFiles {
            bench_local: None,
            ..with
        }
    );
}

/// One evidence item of the hand lines, read and written back to its bytes inside a device row of
/// an observation (an evidence item is no body of its own).
fn evidence(text: &str) -> BenchEvidence {
    let observation = format!(
        r#"{{"session":1,"closed":false,"state":"disarmed","devices":[{{"device":"psu1","connection":"psu1","state":"disconnected","identity":"unverifiable","evidence":[{text}]}}],"channels":[],"evidence":[]}}"#
    );
    let mut read: BenchObservation = round(&observation);
    read.devices.remove(0).evidence.remove(0)
}

/// Catches the local layer's evidence named the bench file's, a device without an address given
/// a requested value or another reason, and a spelling of this version read as unknown.
#[test]
fn the_evidence_names_the_local_layer_and_a_device_without_an_address() {
    let address = evidence(line(3));
    assert_eq!(address.kind, Known::Known(EvidenceKind::Address));
    assert_eq!(address.source, Known::Known(EvidenceSource::BenchLocal));
    assert_eq!(
        address.requested,
        Some(EvidenceValue::Text("tcp:192.0.2.10:5555".into()))
    );
    assert_eq!(address.unavailable, None);

    let none = evidence(line(4));
    assert_eq!(none.kind, Known::Known(EvidenceKind::Address));
    assert_eq!(none.source, Known::Known(EvidenceSource::BenchFile));
    assert_eq!(
        none.unavailable,
        Some(Known::Known(EvidenceAbsence::NoAddress))
    );
    assert_eq!((none.requested, none.observed), (None, None));

    let identity = evidence(line(5));
    assert_eq!(identity.kind, Known::Known(EvidenceKind::IdentityField));
    assert_eq!(identity.source, Known::Known(EvidenceSource::BenchLocal));
    assert_eq!(identity.subject.name.as_deref(), Some("serial"));
    assert_eq!(
        identity.requested,
        Some(EvidenceValue::Text("EXAMPLE0101".into()))
    );
}

/// Catches the refusal written with another kind or code, a reason added to a contract
/// spelling, and the spelling read as unknown.
#[test]
fn a_local_layer_other_than_the_clients_is_refused_with_its_spelling() {
    let refused: ErrorObject = round(line(6));
    assert_eq!(refused.code, 106);
    assert_eq!(refused.message, "invalid_request");
    assert_eq!(
        refused.data,
        ErrorData {
            kind: Known::Known(ErrorKind::InvalidRequest),
            detail: Some(BENCH_LOCAL_MISMATCH.into()),
            reason: None,
        }
    );
}

/// The masked request names the local layer's path as it names the bench's (25.4). Catches a
/// path of this PC left in a shared transcript.
#[test]
fn the_local_layers_path_is_masked_as_the_benchs() {
    for method in ["bench.preflight", "bench.connect"] {
        let request = format!(
            r#"{{"id":1,"jsonrpc":"2.0","method":"{method}","params":{}}}"#,
            line(1)
        );
        let masked =
            hbs_wire::control::mask_transcript_line(&request).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(!masked.contains("desk3.bench.local.toml"), "{masked}");
        assert!(!masked.contains("desk3.bench.toml"), "{masked}");
        assert!(masked.contains(&"2".repeat(64)), "{masked}");
    }
}
