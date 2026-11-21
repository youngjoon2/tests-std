//! The identity state of a device (`hbs_bench.md` 31.3, contract change S3-CB), row by row:
//! the bench's `expect` against the reported identity, compared fail-closed (only every
//! declared key once with the same bytes is a match), the received texts kept as they came,
//! and the guarantees over arbitrary inputs.

use hbs_bench::fixtures::bench_desk3;
use hbs_bench::{IdentityGap, IdentityState, ReportedIdentity, identity_state};
use hbs_schema::Name;
use hbs_schema::fixtures::name;
use proptest::prelude::*;

fn expect(pairs: &[(&str, &str)]) -> Vec<(Name, String)> {
    pairs
        .iter()
        .map(|(key, text)| (name(key), (*text).to_owned()))
        .collect()
}

fn fields(pairs: &[(&str, &str)]) -> ReportedIdentity {
    ReportedIdentity::Fields(
        pairs
            .iter()
            .map(|(key, text)| ((*key).to_owned(), (*text).to_owned()))
            .collect(),
    )
}

fn missing(key: &str, expected: &str) -> IdentityGap {
    IdentityGap::Missing {
        key: name(key),
        expected: expected.to_owned(),
    }
}

fn differs(key: &str, expected: &str, reported: &str) -> IdentityGap {
    IdentityGap::Differs {
        key: name(key),
        expected: expected.to_owned(),
        reported: reported.to_owned(),
    }
}

fn mismatched(gaps: Vec<IdentityGap>) -> IdentityState {
    IdentityState::Mismatched { gaps }
}

const MODEL: (&str, &str) = ("model", "DP832");
const SERIAL: (&str, &str) = ("serial", "EXAMPLE0001");

/// Without `expect` nothing is held against a report: "선언 없음", whatever the driver reports
/// or whether it can report at all. It is not a match.
#[test]
fn without_expect_the_state_is_not_declared() {
    for reported in [
        fields(&[MODEL]),
        fields(&[]),
        ReportedIdentity::NoQuery,
        ReportedIdentity::Absent,
        ReportedIdentity::Unreadable {
            raw: "{".to_owned(),
        },
    ] {
        assert_eq!(
            identity_state(&[], &reported),
            IdentityState::NotDeclared,
            "{reported:?}"
        );
    }
}

/// With `expect` and a driver that has no identity query (`identify = "none"`): "확인할 수
/// 없음".
#[test]
fn a_driver_without_a_query_is_unverifiable() {
    assert_eq!(
        identity_state(&expect(&[MODEL]), &ReportedIdentity::NoQuery),
        IdentityState::Unverifiable
    );
    assert_eq!(
        identity_state(&expect(&[MODEL, SERIAL]), &ReportedIdentity::NoQuery),
        IdentityState::Unverifiable
    );
}

/// Every declared key reported once with the same bytes is "일치", in any reported order and
/// beside keys the bench does not declare.
#[test]
fn every_declared_key_with_its_bytes_is_a_match() {
    assert_eq!(
        identity_state(&expect(&[MODEL]), &fields(&[MODEL])),
        IdentityState::Matched
    );
    assert_eq!(
        identity_state(
            &expect(&[MODEL, SERIAL]),
            &fields(&[SERIAL, ("firmware", "1.0"), MODEL])
        ),
        IdentityState::Matched
    );
    assert_eq!(
        identity_state(&expect(&[("model", "")]), &fields(&[("model", "")])),
        IdentityState::Matched,
        "an empty text is compared like any other"
    );
}

/// A text that differs in any byte is "불일치": another model, another letter case, a space
/// more. The gap holds both texts as they are.
#[test]
fn a_text_that_differs_in_a_byte_is_a_mismatch() {
    for reported in ["DP811", "dp832", "DP832 ", " DP832", "DP832\n", "DP８32"] {
        assert_eq!(
            identity_state(&expect(&[MODEL]), &fields(&[("model", reported)])),
            mismatched(vec![differs("model", "DP832", reported)]),
            "{reported:?}"
        );
    }
}

/// A declared key the report does not carry is "불일치" (fail-closed): a key of another letter
/// case is another key.
#[test]
fn a_missing_key_is_a_mismatch() {
    assert_eq!(
        identity_state(&expect(&[MODEL, SERIAL]), &fields(&[MODEL])),
        mismatched(vec![missing("serial", "EXAMPLE0001")])
    );
    assert_eq!(
        identity_state(&expect(&[MODEL]), &fields(&[("Model", "DP832")])),
        mismatched(vec![missing("model", "DP832")])
    );
    assert_eq!(
        identity_state(&expect(&[MODEL]), &fields(&[])),
        mismatched(vec![missing("model", "DP832")])
    );
}

/// A report that is absent or could not be read carries no key: every declared key is
/// missing. An unknown identity is never a match.
#[test]
fn an_absent_or_unreadable_report_is_a_mismatch() {
    let both = vec![missing("model", "DP832"), missing("serial", "EXAMPLE0001")];
    assert_eq!(
        identity_state(&expect(&[MODEL, SERIAL]), &ReportedIdentity::Absent),
        mismatched(both.clone())
    );
    assert_eq!(
        identity_state(
            &expect(&[MODEL, SERIAL]),
            &ReportedIdentity::Unreadable {
                raw: "model=DP832".to_owned()
            }
        ),
        mismatched(both)
    );
}

/// A key the report gives twice is not picked from: "불일치", also when both texts are the
/// declared one.
#[test]
fn a_key_reported_twice_is_a_mismatch() {
    for second in ["DP832", "DP811"] {
        assert_eq!(
            identity_state(&expect(&[MODEL]), &fields(&[MODEL, ("model", second)])),
            mismatched(vec![IdentityGap::Repeated {
                key: name("model"),
                expected: "DP832".to_owned(),
                reported: vec!["DP832".to_owned(), second.to_owned()],
            }]),
            "{second}"
        );
    }
}

/// The gaps follow the order of `expect`, one per declared key that is not matched.
#[test]
fn the_gaps_follow_the_order_of_expect() {
    assert_eq!(
        identity_state(
            &expect(&[SERIAL, MODEL, ("firmware", "1.0")]),
            &fields(&[("model", "X"), SERIAL])
        ),
        mismatched(vec![
            differs("model", "DP832", "X"),
            missing("firmware", "1.0"),
        ])
    );
}

/// The `expect` of `desk3`'s supply is held against a report as written in the bench file.
#[test]
fn the_supply_of_desk3_is_checked_by_its_expect() {
    let bench = bench_desk3();
    let psu = &bench.devices[0];
    assert_eq!(psu.expect, expect(&[MODEL]));
    assert_eq!(
        identity_state(&psu.expect, &fields(&[MODEL, SERIAL])),
        IdentityState::Matched
    );
    assert_eq!(
        identity_state(&psu.expect, &fields(&[("model", "DP831")])),
        mismatched(vec![differs("model", "DP832", "DP831")])
    );
    let relay = &bench.devices[1];
    assert!(relay.expect.is_empty());
    assert_eq!(
        identity_state(&relay.expect, &ReportedIdentity::NoQuery),
        IdentityState::NotDeclared
    );
}

// ---- guarantees ----

const KEYS: [&str; 3] = ["model", "serial", "Model"];
const TEXTS: [&str; 4] = ["DP832", "dp832", "DP832 ", ""];

fn any_pairs() -> impl Strategy<Value = Vec<(usize, usize)>> {
    proptest::collection::vec((0..KEYS.len(), 0..TEXTS.len()), 0..4)
}

fn any_report() -> impl Strategy<Value = ReportedIdentity> {
    prop_oneof![
        Just(ReportedIdentity::NoQuery),
        Just(ReportedIdentity::Absent),
        Just(ReportedIdentity::Unreadable {
            raw: "model".to_owned()
        }),
        any_pairs().prop_map(|pairs| ReportedIdentity::Fields(
            pairs
                .into_iter()
                .map(|(key, text)| (KEYS[key].to_owned(), TEXTS[text].to_owned()))
                .collect()
        )),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 1024, ..ProptestConfig::default() })]

    /// Any input gives an answer without a panic, the same twice. A match is only ever a
    /// report of fields that carries every declared key exactly once with its bytes; a
    /// mismatch has one gap per declared key that is not matched (`hbs_bench.md` 31.6).
    #[test]
    fn a_match_is_only_every_declared_key_once_with_its_bytes(
        declared in any_pairs(),
        reported in any_report(),
    ) {
        let declared: Vec<(Name, String)> = declared
            .into_iter()
            .map(|(key, text)| (name(KEYS[key]), TEXTS[text].to_owned()))
            .collect();
        let state = identity_state(&declared, &reported);
        prop_assert_eq!(&state, &identity_state(&declared, &reported));
        let once_with_bytes = |fields: &[(String, String)]| {
            declared.iter().all(|(key, text)| {
                let found: Vec<&String> = fields
                    .iter()
                    .filter(|(reported, _)| reported == key.as_str())
                    .map(|(_, text)| text)
                    .collect();
                found.len() == 1 && found[0] == text
            })
        };
        match (&state, &reported) {
            (IdentityState::NotDeclared, _) => prop_assert!(declared.is_empty()),
            (IdentityState::Unverifiable, ReportedIdentity::NoQuery) => {
                prop_assert!(!declared.is_empty());
            }
            (IdentityState::Matched, ReportedIdentity::Fields(fields)) => {
                prop_assert!(!declared.is_empty());
                prop_assert!(once_with_bytes(fields));
            }
            (IdentityState::Mismatched { gaps }, _) => {
                prop_assert!(!declared.is_empty());
                prop_assert!(!gaps.is_empty() && gaps.len() <= declared.len());
                if let ReportedIdentity::Fields(fields) = &reported {
                    prop_assert!(!once_with_bytes(fields));
                }
            }
            (state, reported) => prop_assert!(false, "{:?} for {:?}", state, reported),
        }
    }
}
