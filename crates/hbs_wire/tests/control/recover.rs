//! FX-SAFE (FR judgment 96, FR-GAP-12; `hbs_wire.md` 29.1): the request and the answer of
//! `bench.recover`, held against hand bytes (`fixtures/s9/safe/`). No codec made these bytes.

use super::*;

const LINES: &str = include_str!("../../../../fixtures/s9/safe/recovery.lines");
const TRANSCRIPT: &str = include_str!("../../../../fixtures/s9/safe/recover.transcript");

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

fn words(english: &str, korean: &str) -> Option<Box<ErrorReason>> {
    Some(Box::new(ErrorReason {
        english: english.into(),
        korean: korean.into(),
    }))
}

/// Catches a recovery without its bench file, a lost member order, a reason in one language,
/// a missing outcome read as a confirmed one, a bus or a fault dropped, a cleared ledger entry
/// not said, and an outcome this version does not know turned into a known one.
#[test]
fn the_request_and_every_member_of_the_answer_keep_their_hand_bytes() {
    let request: BenchRecovery = round(line(1));
    assert_eq!(
        request.bench,
        "C:\\EXAMPLE\\project 한글\\benches\\desk3.bench.toml"
    );
    let nothing: RecoveryReport = round(line(2));
    assert_eq!(
        nothing,
        RecoveryReport {
            all_confirmed: true,
            channels: vec![],
            buses: vec![],
            faults: vec![],
        }
    );
    let refused: RecoveryReport = round(line(3));
    assert!(!refused.all_confirmed);
    assert_eq!(
        refused.channels,
        [RecoveredChannel {
            bench: "desk3".into(),
            device: "psu1".into(),
            endpoint: "output".into(),
            channel: "1".into(),
            role: "main".into(),
            outcome: None,
            settled: false,
            detail: None,
            reason: words(
                "psu1 [1]: Unavailable (Driver mismatch: example.different, rigol.dp800)",
                "psu1 [1]: 쓸 수 없음(드라이버가 다름: example.different, rigol.dp800)",
            ),
        }]
    );
    assert_eq!(
        refused.buses,
        [
            RecoveredBus {
                device: "relay1".into(),
                outcome: None,
                reason: words(
                    "no device matches the stored address and unit",
                    "저장한 주소와 unit에 해당하는 장비 없음",
                ),
            },
            RecoveredBus {
                device: "can1".into(),
                outcome: Some(Known::Known(ChannelOutcome::Confirmed)),
                reason: None,
            }
        ]
    );
    assert_eq!(
        refused.faults,
        [RecoveryFault {
            device: "psu1".into(),
            reason: words(
                "psu1 [1]: could not confirm termination (EXAMPLE)",
                "psu1 [1]: 종료 확인 실패(EXAMPLE)",
            )
            .unwrap(),
        }]
    );
    let commanded: RecoveryReport = round(line(4));
    assert_eq!(
        (
            &commanded.channels[0].outcome,
            commanded.channels[0].settled,
            commanded.channels[0].detail.as_deref()
        ),
        (
            &Some(Known::Known(ChannelOutcome::Commanded)),
            true,
            Some("not_confirmable · EXAMPLE")
        )
    );
    assert_eq!(
        commanded.channels[1].outcome,
        Some(Known::Unrecognized("future_outcome".into()))
    );
    assert!(!commanded.channels[1].settled);
}

/// Catches a fault without its reason, an empty bench path taken as a file, and a known
/// outcome written from its unrecognized form.
#[test]
fn a_fault_needs_its_reason_and_a_recovery_needs_a_path() {
    assert_eq!(
        RecoveryReport::decode(&raw(line(5))),
        Err(hbs_wire::WireError::Missing { field: "reason" })
    );
    assert_eq!(
        BenchRecovery::decode(&raw(line(6))),
        Err(hbs_wire::WireError::WrongType { field: "path" })
    );
    assert!(matches!(
        BenchRecovery {
            bench: String::new()
        }
        .encode(),
        Err(hbs_wire::WireError::Unencodable { .. })
    ));
    let mut report: RecoveryReport = round(line(4));
    report.channels[1].outcome = Some(Known::Unrecognized("confirmed".into()));
    assert!(matches!(
        report.encode(),
        Err(hbs_wire::WireError::Unencodable { .. })
    ));
}

/// Catches the recovery's bench path left unmasked in a transcript line, or a masked member
/// that is not that path.
#[test]
fn the_transcript_exchange_is_a_recovery_and_its_answer() {
    let lines: Vec<_> = TRANSCRIPT.lines().collect();
    assert_eq!(lines[0], "hbs-transcript 1 control heartbeat aside");
    assert_eq!(lines.len(), 8);
    let request = lines[4].strip_prefix("> ").unwrap();
    let message: std::collections::HashMap<String, Box<serde_json::value::RawValue>> =
        serde_json::from_str(request).unwrap();
    assert_eq!(
        message["method"].get(),
        format!("\"{}\"", Method::Recover.as_str())
    );
    let sent = request.replace("\"*\"", "\"C:\\\\EXAMPLE\\\\desk3.bench.toml\"");
    assert_ne!(sent, request);
    assert_eq!(mask_transcript_line(&sent).unwrap(), request);
    let answer = lines[5].strip_prefix("< ").unwrap();
    let answer: std::collections::HashMap<String, Box<serde_json::value::RawValue>> =
        serde_json::from_str(answer).unwrap();
    let report: RecoveryReport = round(answer["result"].get());
    assert_eq!(
        report
            .channels
            .iter()
            .map(|c| (c.channel.as_str(), c.outcome.clone(), c.settled))
            .collect::<Vec<_>>(),
        [
            ("1", Some(Known::Known(ChannelOutcome::Confirmed)), true),
            ("2", Some(Known::Known(ChannelOutcome::Failed)), false)
        ]
    );
    assert!(!report.all_confirmed);
}
