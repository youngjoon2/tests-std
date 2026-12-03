//! Contract change P3-C2 (ADR 0062 decision 5; `hbs_wire.md`, "P3-C2", the redaction): the hand
//! cases of the host's redaction checked against the rule they were written from, before package
//! P3-N4 gives `hbs_wire::secret::redact` its body (fixtures rule 8).

use hbs_wire::secret::{Held, RedactError, redact, secret_marker_text, sensitive_marker_text};

const CASES: &str = include_str!("../../../../fixtures/s15/secret/redact.cases");

struct Case {
    name: String,
    /// (marker text, value bytes)
    held: Vec<(String, Vec<u8>)>,
    input: String,
    output: String,
    count: usize,
}

fn cases() -> Vec<Case> {
    let mut lines = CASES.lines();
    assert_eq!(lines.next(), Some("hbs-redact 1"));
    lines
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let cells: Vec<&str> = line.split('|').collect();
            let [kind, name, held, input, output, count] = cells.as_slice() else {
                panic!("not six cells: {line}");
            };
            assert_eq!(*kind, "case");
            let held = held
                .split(';')
                .map(|one| {
                    let (who, value) = one
                        .split_once('=')
                        .unwrap_or_else(|| panic!("no value: {one}"));
                    let marker = if let Some(name) = who.strip_prefix("secret:") {
                        secret_marker_text(name)
                    } else if let Some(what) = who.strip_prefix("sensitive:") {
                        let (role, reading) = what
                            .split_once('.')
                            .unwrap_or_else(|| panic!("no reading: {what}"));
                        sensitive_marker_text(role, reading)
                    } else {
                        panic!("neither secret nor sensitive: {who}")
                    };
                    (marker, value.as_bytes().to_vec())
                })
                .collect();
            Case {
                name: (*name).to_owned(),
                held,
                input: (*input).to_owned(),
                output: (*output).to_owned(),
                count: count
                    .parse()
                    .unwrap_or_else(|error| panic!("{count}: {error}")),
            }
        })
        .collect()
}

fn hex(bytes: &[u8], upper: bool) -> String {
    bytes
        .iter()
        .map(|byte| {
            if upper {
                format!("{byte:02X}")
            } else {
                format!("{byte:02x}")
            }
        })
        .collect()
}

/// Every hand case keeps the rule: the output holds no held value, neither as text nor as its
/// lowercase or uppercase hex, and the count is the number of markers the redaction added. Catches
/// a hand output that still leaks a form of the value, and a count that is not the places replaced.
#[test]
fn the_hand_cases_keep_the_rule() {
    let cases = cases();
    assert_eq!(cases.len(), 8);
    for case in &cases {
        for (_, value) in &case.held {
            let text = String::from_utf8_lossy(value);
            for form in [text.to_string(), hex(value, false), hex(value, true)] {
                assert!(
                    !case.output.contains(&form),
                    "{}: `{form}` is left",
                    case.name
                );
            }
        }
        let markers = |text: &str| {
            case.held
                .iter()
                .map(|(marker, _)| text.matches(marker.as_str()).count())
                .sum::<usize>()
        };
        assert_eq!(
            markers(&case.output) - markers(&case.input),
            case.count,
            "{}",
            case.name
        );
    }
}

/// The redaction is a skeleton until package P3-N4. Catches a skeleton that answers a text.
#[test]
fn the_redaction_is_a_skeleton() {
    let held = [Held::Sensitive {
        role: "bus",
        reading: "seed",
        value: b"0a1b2c3d",
    }];
    assert_eq!(
        redact("seed 0a1b2c3d", &held),
        Err(RedactError::NotInThisStage)
    );
}
