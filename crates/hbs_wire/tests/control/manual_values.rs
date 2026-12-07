//! Package UXR-W3L (contract change UXR-C4, `hbs_wire.md` "UXR-C4"): the values of a manual read,
//! from the hand transcript `fixtures/s16/control/manual-values.transcript`. The bodies before the
//! package keep their bytes (`monitor.rs`).
#![cfg(test)]
use super::*;
use hbs_schema::{ClockName, Nanos, Origin, Source, TimeInterval};
const HAND: &str = include_str!("../../../../fixtures/s16/control/manual-values.transcript");

/// The body of a transcript line: its `params`, `result` or `error` member.
fn body(line: &str) -> &str {
    let (_, body) = line
        .split_once("\"params\":")
        .or_else(|| line.split_once("\"result\":"))
        .or_else(|| line.split_once("\"error\":"))
        .unwrap_or_else(|| panic!("no body: {line}"));
    body.strip_suffix('}')
        .unwrap_or_else(|| panic!("no end: {line}"))
}

fn bodies() -> Vec<&'static str> {
    let mut lines = HAND.lines();
    assert!(
        lines
            .next()
            .unwrap()
            .starts_with("hbs-transcript 1 control")
    );
    let rows: Vec<_> = lines.map(body).collect();
    assert_eq!(rows.len(), 6);
    rows
}

fn read(values: Option<bool>) -> ManualRequest {
    ManualRequest {
        session: 7,
        revision: 4,
        at: ManualAt::Idle {
            output_parent: "example/runs".into(),
        },
        target: ManualTarget::Role("main".into()),
        kind: Known::Known(ManualKind::Read),
        member: "output".into(),
        args: vec![],
        values,
    }
}

fn answer(folder: &str, readings: Option<Vec<MonitorReading>>) -> ManualResult {
    ManualResult {
        session: 7,
        directory: format!("example/runs/{folder}"),
        number: 4,
        outcome: Known::Known(ManualCompletion::Done),
        detail: None,
        readings,
    }
}

fn reading(field: &str, value: EvidenceValue, origin: Origin) -> MonitorReading {
    MonitorReading {
        role: "main".into(),
        reading: "output".into(),
        field: field.into(),
        value: Some(value),
        origin: Known::Known(origin),
        source: Known::Known(Source::Bench),
        clock: Known::Known(ClockName::Engine),
        interval: Some(TimeInterval {
            earliest: Some(Nanos(11)),
            latest: Nanos(13),
        }),
    }
}

/// Each line reads to the values written here by hand and writes back to its bytes: the read that
/// asks (`values` last), its answer with the two fields read (a measured quantity, a word read
/// back), the read that does not ask and its answer, both without a member of the package, and the
/// refusal of the verb that asks. The slips: a member renamed or reordered, `"values":false` or
/// `"readings":[]` written where nothing was asked, a field's value, origin, source, clock or
/// interval lost.
#[test]
fn a_manual_read_asks_for_its_values_and_its_answer_holds_them() {
    let rows = bodies();
    check(read(Some(true)), rows[0]);
    let voltage = EvidenceValue::Quantity {
        value: hbs_schema::Decimal::from_parts(12, 0).unwrap(),
        unit: "V".into(),
    };
    check(
        answer(
            "20260101T000000Z-00000001",
            Some(vec![
                reading("voltage", voltage, Origin::Measured),
                reading(
                    "mode",
                    EvidenceValue::Text("CV".into()),
                    Origin::SetpointReadback,
                ),
            ]),
        ),
        rows[1],
    );
    check(read(None), rows[2]);
    check(answer("20260101T000000Z-00000002", None), rows[3]);
    check(
        ErrorObject {
            code: ErrorKind::InvalidRequest.code(),
            message: "invalid_request".into(),
            data: ErrorData {
                kind: Known::Known(ErrorKind::InvalidRequest),
                detail: Some("invalid_body".into()),
                reason: None,
            },
        },
        rows[5],
    );
    // A completed read of a reading without fields: an empty list, which is not no list.
    let none = rows[3].replace("\"done\"}", "\"done\",\"readings\":[]}");
    check(answer("20260101T000000Z-00000002", Some(Vec::new())), &none);
}

/// Both directions refuse `values` on a verb, whatever it says, and `readings` on an answer whose
/// outcome is not `done` (one this version does not know too). The slips: a verb sent or taken
/// that asks, a refused or lost read taken with values.
#[test]
fn a_verb_asks_for_no_values_and_only_a_done_answer_holds_them() {
    use hbs_wire::WireError;
    let rows = bodies();
    for asks in ["true", "false"] {
        let verb = rows[4].replace("\"values\":true", &format!("\"values\":{asks}"));
        assert!(
            matches!(
                ManualRequest::decode(&raw(&verb)),
                Err(WireError::WrongType { field: "values" })
            ),
            "{asks}"
        );
        let mut verb = read(Some(asks == "true"));
        verb.kind = Known::Known(ManualKind::Invoke);
        assert!(
            matches!(verb.encode(), Err(WireError::WrongType { field: "values" })),
            "{asks}"
        );
    }
    for other in ManualCompletion::ALL
        .map(|outcome| outcome.as_str())
        .into_iter()
        .chain(["future_outcome"])
        .filter(|word| *word != "done")
    {
        let line = rows[1].replace("\"done\"", &format!("\"{other}\""));
        assert!(ManualResult::decode(&raw(&line)).is_err(), "{other}");
        let mut answer = ManualResult::decode(&raw(rows[1])).unwrap().value;
        answer.outcome = ManualCompletion::parse(other)
            .map_or_else(|| Known::Unrecognized(other.into()), Known::Known);
        assert!(answer.encode().is_err(), "{other}");
    }
}
