//! Contract change P3-C1 (ADR 0061 and ADR 0062; `hbs_plan.md`, "P3-C1"): the session types of
//! a plan and the skeleton of the capture estimate, and the hand table of the binding findings
//! checked against the file it was written from (fixtures rule 8: two hand forms of one thing
//! are compared early).

use hbs_plan::session::{SessionPlanError, capture_items};
use hbs_schema::Nanos;
use hbs_schema::Quantity;
use hbs_schema::fixtures::{decimal, unit};

const PLAN_REFUSED_HBT: &str =
    include_str!("../../../../fixtures/s15/session/syntax/plan-refused.hbt");
const PLAN_REFUSED_DIAG: &str =
    include_str!("../../../../fixtures/s15/session/syntax/plan-refused.diag");

/// The capture estimate is the stage skeleton: it answers `NotInThisStage` and no count.
/// Catches a skeleton that makes up a count (a count the binder never checked would warn or be
/// silent at random); package P3-N1 replaces this test with the cases of
/// `capture-lines-exceeded`.
#[test]
fn the_capture_estimate_is_a_skeleton() {
    let rate = Quantity {
        value: decimal(1, 0),
        unit: unit("kHz"),
    };
    assert_eq!(
        capture_items(&rate, Nanos(1_200_000_000_000)),
        Err(SessionPlanError::NotInThisStage)
    );
}

/// The hand table names each place as line and column and as a byte range: the two agree, the
/// range stands in one line, the lines are in the order of their ranges, and each kind is one
/// of the binding kinds the contract names, with its severity. Catches a hand table counted on
/// another text, and a kind or severity written otherwise than `hbs_plan.md` "P3-C1".
#[test]
fn the_hand_table_of_the_binding_findings_is_placed_on_its_file() {
    let mut lines = PLAN_REFUSED_DIAG.lines();
    assert_eq!(lines.next(), Some("hbs-diag 1"));
    let mut last = 0;
    let mut kinds = Vec::new();
    for line in lines {
        let cells: Vec<&str> = line.split(' ').collect();
        let [place, severity, layer, kind, range] = cells.as_slice() else {
            panic!("five cells: {line}");
        };
        assert_eq!(*layer, "binding", "{line}");
        let expected = match *kind {
            "attach-no-artifact" | "capture-lines-exceeded" => "warning",
            "handle-is-role"
            | "handle-not-session"
            | "update-not-allowed"
            | "stop-without-start"
            | "session-never-finishes"
            | "session-max-live"
            | "secret-literal"
            | "secret-flow"
            | "then-needs-event" => "error",
            other => panic!("no binding kind of P3-C1: {other}"),
        };
        assert_eq!(*severity, expected, "{line}");
        let number = |text: &str| -> usize {
            text.parse()
                .unwrap_or_else(|error| panic!("{text} in {line}: {error}"))
        };
        let Some((row, column)) = place.split_once(':') else {
            panic!("a place: {line}");
        };
        let Some((start, end)) = range.split_once("..") else {
            panic!("a range: {line}");
        };
        let (row, column, start, end) = (number(row), number(column), number(start), number(end));
        let line_start: usize = PLAN_REFUSED_HBT
            .split_inclusive('\n')
            .take(row - 1)
            .map(str::len)
            .sum();
        assert_eq!(start, line_start + column - 1, "{line}");
        assert!(
            start < end && !PLAN_REFUSED_HBT[start..end].contains('\n'),
            "{line}"
        );
        assert!(start >= last, "{line}");
        last = start;
        kinds.push(*kind);
    }
    kinds.sort_unstable();
    kinds.dedup();
    assert_eq!(kinds.len(), 11);
}
