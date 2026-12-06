//! Contract change P3-C2 and its fix round 1 (ADR 0062 decisions 5, 12 and 14; `hbs_wire.md`,
//! "P3-C2", the redaction): the hand cases of the host's redaction checked against the rule they
//! were written from, rebuilt here, before package P3-N4 gives `hbs_wire::secret::redact` its body
//! (fixtures rule 8).

use hbs_wire::secret::{
    Held, REDACT_MIN_BYTES, RedactError, redact, secret_marker_text, sensitive_marker_text,
};

const CASES: &str = include_str!("../../../../fixtures/s15/secret/redact.cases");

struct Case {
    name: String,
    /// (marker text, value bytes)
    held: Vec<(String, Vec<u8>)>,
    input: String,
    output: String,
    count: u64,
}

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|at| {
            u8::from_str_radix(&text[at..at + 2], 16)
                .unwrap_or_else(|error| panic!("{text}: {error}"))
        })
        .collect()
}

fn cases() -> Vec<Case> {
    let mut lines = CASES.lines();
    assert_eq!(lines.next(), Some("hbs-redact 2"));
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
                    let bytes = match value.strip_prefix("hex:") {
                        Some(hex) => unhex(hex),
                        None => value.as_bytes().to_vec(),
                    };
                    (marker, bytes)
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

/// A text escaped as `hbs_wire` writes a JSON string (`hbs_wire.md` 4): `"` and `\` with a
/// backslash, the control characters as short escapes or lowercase `\u00xx`, the rest as is.
fn escaped(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '"' => "\\\"".to_owned(),
            '\\' => "\\\\".to_owned(),
            '\n' => "\\n".to_owned(),
            '\r' => "\\r".to_owned(),
            '\t' => "\\t".to_owned(),
            '\u{8}' => "\\b".to_owned(),
            '\u{c}' => "\\f".to_owned(),
            c if (c as u32) < 0x20 => format!("\\u{:04x}", c as u32),
            c => c.to_string(),
        })
        .collect()
}

/// The forms of a held value the redaction looks for: none for a value under the bound.
fn forms(value: &[u8]) -> Vec<String> {
    if value.len() < REDACT_MIN_BYTES {
        return Vec::new();
    }
    let mut forms = Vec::new();
    if let Ok(text) = std::str::from_utf8(value) {
        forms.push(text.to_owned());
        forms.push(escaped(text));
    }
    forms.push(hex(value, false));
    forms.push(hex(value, true));
    forms.dedup();
    forms
}

/// The rule of the contract, rebuilt: from the left, no overlap, the longest form where several
/// begin at one place, a marker text in the input copied whole.
fn rule(input: &str, held: &[(String, Vec<u8>)]) -> (String, u64) {
    let forms: Vec<(String, &str)> = held
        .iter()
        .flat_map(|(marker, value)| {
            forms(value)
                .into_iter()
                .map(move |form| (form, marker.as_str()))
        })
        .collect();
    let (mut out, mut count, mut at) = (String::new(), 0, 0);
    while at < input.len() {
        let rest = &input[at..];
        if rest.starts_with("[secret:") || rest.starts_with("[sensitive:") {
            let end = rest.find(']').map_or(rest.len(), |end| end + 1);
            out.push_str(&rest[..end]);
            at += end;
            continue;
        }
        let best = forms
            .iter()
            .filter(|(form, _)| rest.starts_with(form.as_str()))
            .max_by_key(|(form, _)| form.len());
        if let Some((form, marker)) = best {
            out.push_str(marker);
            count += 1;
            at += form.len();
        } else {
            let c = rest.chars().next().unwrap_or_default();
            out.push(c);
            at += c.len_utf8();
        }
    }
    (out, count)
}

/// Every hand case is what the rule gives: the same output and the same count. And no output
/// holds a form of a value of the bound or more. All the rule's branches have a case (two values
/// at one place, two overlapping values, a marker in the input, a value under the bound, an escaped
/// form, both hex cases). Catches a hand output written against another rule, such as the shorter
/// value first or a later longer match over a leftmost one.
#[test]
fn the_hand_cases_are_what_the_rule_gives() {
    let cases = cases();
    assert_eq!(cases.len(), 14);
    for case in &cases {
        assert_eq!(
            rule(&case.input, &case.held),
            (case.output.clone(), case.count),
            "{}",
            case.name
        );
        // The output outside its marker texts (a marker's own letters are no value).
        let mut outside = String::new();
        let mut rest = case.output.as_str();
        while let Some(at) = rest.find("[secret:").or_else(|| rest.find("[sensitive:")) {
            let at = [rest.find("[secret:"), rest.find("[sensitive:")]
                .into_iter()
                .flatten()
                .min()
                .unwrap_or(at);
            outside.push_str(&rest[..at]);
            outside.push(' ');
            rest = rest[at..].split_once(']').map_or("", |(_, after)| after);
        }
        outside.push_str(rest);
        for (_, value) in &case.held {
            for form in forms(value) {
                assert!(!outside.contains(&form), "{}: `{form}` is left", case.name);
            }
        }
    }
    let names: Vec<&str> = cases.iter().map(|case| case.name.as_str()).collect();
    for name in [
        "longer-first",
        "left-first",
        "inside-a-marker",
        "short-value",
        "empty-value",
        "json-escaped",
        "sensitive-bytes",
    ] {
        assert!(names.contains(&name), "no case {name}");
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
    assert_eq!(REDACT_MIN_BYTES, 4);
}
