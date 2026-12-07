//! Package UXR-W3O (contract change UXR-C4, `hbs_wire.md` "UXR-C4"): the files of a pack changed
//! since it was allowed and the conformance test, against the hand bytes of
//! `fixtures/s16/control/pack-flow.transcript` and `pack-flow.lines`. The reports before the
//! package keep their bytes (`template.rs`, `monitor.rs`).
#![cfg(test)]
use super::*;

const HAND: &str = include_str!("../../../../fixtures/s16/control/pack-flow.transcript");
const LINES: &str = include_str!("../../../../fixtures/s16/control/pack-flow.lines");
const PACK: &str = "example.scpi_supply";

/// The body of the transcript's line of the request `id`: its `params` (asked) or `result`.
fn body(id: u32, member: &str) -> &'static str {
    HAND.lines()
        .filter(|line| line.contains(&format!("\"id\":{id},")))
        .find_map(|line| line.split_once(&format!("\"{member}\":")))
        .and_then(|(_, body)| body.strip_suffix('}'))
        .unwrap_or_else(|| panic!("no {member} of {id}"))
}
fn report(id: u32) -> PackReport {
    PackReport::decode(&raw(body(id, "result"))).unwrap().value
}
fn digest(letter: char) -> String {
    format!("sha256:{}", letter.to_string().repeat(64))
}
fn pin(letter: char) -> PackPin {
    PackPin {
        id: PACK.into(),
        version: "0.2.0".into(),
        digest: digest(letter),
    }
}

/// The files changed since the grant read to their values in the answer's order, and the same
/// state of a grant without file digests reads as not known (no list), not as an empty list.
/// Catches a member renamed, dropped or out of its place, the two digests swapped, and the
/// absent list read as "no file changed".
#[test]
fn the_files_changed_since_the_grant_cross_with_their_bytes() {
    let known = report(8);
    assert_eq!(known.state, Known::Known(ReportState::Changed));
    assert_eq!(known.grant.as_ref().unwrap().pin, pin('4'));
    assert_eq!(known.pin, pin('7'));
    let change = |path: &str, change, granted: Option<char>, current: Option<char>| FileChange {
        path: path.into(),
        change: Known::Known(change),
        granted: granted.map(digest),
        current: current.map(digest),
    };
    assert_eq!(
        known.changes,
        Some((
            vec![
                change("pack.toml", FileChangeKind::Modified, Some('5'), Some('8')),
                change("ranges.csv", FileChangeKind::Added, None, Some('9')),
                change("old.driver.toml", FileChangeKind::Removed, Some('a'), None),
            ],
            0
        ))
    );
    assert!(known.conformance.is_none());
    check(known, body(8, "result"));
    let unknown = report(9);
    assert_eq!(unknown.state, Known::Known(ReportState::Changed));
    assert_eq!(unknown.changes, None);
    check(unknown, body(9, "result"));
}

/// The request of the conformance test and its passed and failed results cross with their
/// bytes: the failure with its vector, step, cause in both languages and the bytes sent and
/// received, the note with its capability. Catches the spelling of the operation, the two
/// languages or the two byte members swapped, and a member dropped.
#[test]
fn the_conformance_test_crosses_with_its_bytes() {
    let ask = PackAction::decode(&raw(body(10, "params"))).unwrap().value;
    assert_eq!(ask.operation, Known::Known(PackOperation::Test));
    assert_eq!(ask.expected, Some(pin('7')));
    check(ask, body(10, "params"));
    let passed = report(10);
    let result = passed.conformance.as_ref().unwrap();
    assert_eq!(result.verdict, Known::Known(ConformanceVerdict::Passed));
    assert_eq!((result.failures.len(), result.failures_omitted), (0, 0));
    let [note] = result.notes.as_slice() else {
        panic!("one note")
    };
    assert_eq!(
        (note.driver.as_str(), note.capability.as_str()),
        (PACK, "base")
    );
    assert_eq!(note.text.korean, "제공 안 됨: 기술 파일에 kick 선언 없음");
    assert!(
        passed
            .inspection
            .as_ref()
            .unwrap()
            .verification
            .iter()
            .all(|v| v.level == Known::Known(VerificationLevel::SelfSimulation))
    );
    check(passed.clone(), body(10, "result"));
    let failed = report(11);
    let result = failed.conformance.as_ref().unwrap();
    assert_eq!(result.verdict, Known::Known(ConformanceVerdict::Failed));
    let [failure] = result.failures.as_slice() else {
        panic!("one failure")
    };
    assert_eq!(
        (
            failure.driver.as_str(),
            failure.device_type.as_str(),
            failure.capability.as_str(),
            failure.vector.as_str(),
            failure.step,
            failure.detail.kind.as_str(),
        ),
        (
            PACK,
            "supply@1",
            "base",
            "declared_base",
            3,
            "conformance_failed"
        )
    );
    assert!(
        failure
            .detail
            .text
            .english
            .starts_with("independent twin differs")
    );
    assert!(
        failure
            .detail
            .text
            .korean
            .starts_with("독립 쌍둥이와 다르다")
    );
    assert_eq!(failure.sent.as_deref(), Some(&b"MEAS:VOLT?\n"[..]));
    assert_eq!(failure.received.as_deref(), Some(&b"11\n"[..]));
    check(failed, body(11, "result"));
}

/// The shapes the transcript does not hold: each `taken` line reads and writes back to its
/// bytes (an unknown change and verdict stay values, what is past a bound stays counted), and
/// each `refused` line is refused by the reader; a report of more than the bounds, which a hand
/// line would be too long for, is refused by the writer. Catches a rule of the shape that is not
/// held, and an unknown spelling refused or taken for a known one.
#[test]
fn a_pack_report_keeps_its_rules() {
    let mut lines = LINES.lines();
    assert_eq!(lines.next(), Some("hbs-lines 1 control"));
    let (mut taken, mut refused, mut kind) = (Vec::new(), Vec::new(), "");
    for line in lines {
        match line.strip_prefix("# ") {
            Some(comment) => kind = comment,
            None if kind.starts_with("taken") => taken.push((kind, line)),
            None => refused.push((kind, line)),
        }
    }
    let values: Vec<PackReport> = taken
        .iter()
        .map(|(what, line)| {
            let value = PackReport::decode(&raw(line))
                .unwrap_or_else(|e| panic!("{what}: {e:?}"))
                .value;
            check(value.clone(), line);
            value
        })
        .collect();
    let [unknown, counted, failures, partly] = values.as_slice() else {
        panic!("{}", values.len())
    };
    let (files, omitted) = unknown.changes.as_ref().unwrap();
    assert_eq!(files[0].change, Known::Unrecognized("renamed".into()));
    assert_eq!(*omitted, 2);
    assert_eq!(counted.changes, Some((vec![], 1)));
    let result = failures.conformance.as_ref().unwrap();
    assert_eq!(result.failures_omitted, 3);
    assert_eq!(
        (&result.failures[0].sent, &result.failures[0].received),
        (&None, &None)
    );
    assert_eq!(
        partly.conformance.as_ref().unwrap().verdict,
        Known::Unrecognized("partly".into())
    );
    assert_eq!(refused.len(), 10);
    for (what, line) in refused {
        assert!(PackReport::decode(&raw(line)).is_err(), "{what}");
    }
    let mut many = unknown.clone();
    if let Some((files, _)) = &mut many.changes {
        *files = vec![files[0].clone(); FILE_CHANGES_MAX + 1];
    }
    assert!(many.encode().is_err());
    let mut many = failures.clone();
    if let Some(result) = &mut many.conformance {
        result.failures = vec![result.failures[0].clone(); CONFORMANCE_FAILURES_MAX + 1];
    }
    assert!(many.encode().is_err());
}
