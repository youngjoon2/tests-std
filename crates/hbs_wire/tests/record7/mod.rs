//! Contract change P3-C2 (ADR 0061, ADR 0062; `hbs_record.md`, "기록 판 7"): the hand lines of
//! record version 7 checked against the member tables and the artifact rules they were written
//! from, before package P3-N3 writes and reads them (fixtures rule 8).

use hbs_record::version7::{ArtifactOutcome, SecretStore, SessionWord};
use serde_json::{Map, Value};

const LINES: &str = include_str!("../../../../fixtures/s15/record7/v7.lines");

fn lines() -> Vec<Map<String, Value>> {
    let mut lines = LINES.lines();
    assert_eq!(lines.next(), Some("hbs-lines 1 record"));
    lines
        .map(|line| match serde_json::from_str::<Value>(line) {
            Ok(Value::Object(object)) => object,
            other => panic!("not a JSON object ({other:?}): {line}"),
        })
        .collect()
}

/// The members of a line kind of version 7 in the order of `hbs_record.md` ("기록 판 7").
fn order(kind: &str) -> &'static [&'static str] {
    match kind {
        "resource" => &[
            "k",
            "n",
            "step",
            "op",
            "handle",
            "reading",
            "session",
            "session_id",
            "args",
            "t",
            "at",
            "clock",
            "outcome",
            "error",
            "refusal",
            "state",
            "values",
            "release",
            "path",
            "items",
            "detail",
            "redacted",
            "source",
        ],
        "artifact" => &[
            "k", "n", "step", "handle", "call", "name", "media", "path", "bytes", "digest",
            "reported", "outcome", "detail", "redacted", "source",
        ],
        "read" => &[
            "k", "n", "step", "reading", "handle", "args", "cause", "t", "clock", "outcome",
            "values", "basis", "detail", "redacted", "source",
        ],
        "verdict" => &[
            "k",
            "n",
            "step",
            "unrun",
            "mode",
            "ordinal",
            "window",
            "hold",
            "evidence",
            "clock",
            "value",
            "origin",
            "computed_from",
            "samples",
            "gap",
            "read_late",
            "basis",
            "through",
            "verdict",
            "reason",
            "notes",
            "redacted",
            "source",
        ],
        "let" => &[
            "k", "n", "step", "name", "reading", "value", "origin", "evidence", "clock",
            "redacted", "source",
        ],
        "action" => &[
            "k",
            "n",
            "step",
            "verb",
            "args",
            "t",
            "clock",
            "outcome",
            "error",
            "refusal",
            "precondition",
            "below_min",
            "detail",
            "release",
            "redacted",
            "source",
        ],
        "safe" => &[
            "k", "n", "role", "t", "clock", "outcome", "channels", "sessions", "detail",
            "redacted", "source",
        ],
        other => panic!("no order for `{other}`"),
    }
}

/// Every line but the headers has its members in the contract's order (a subsequence of the
/// table), the headers are of version 7 with `secrets` last before `source`, and every `state` is
/// a session word; a safe line's `sessions` elements are `session_id, commanded, state, reason?`.
/// Catches a hand line written in another order, a version-7 member put elsewhere than its table
/// says, a state the record cannot read, and a safe line that drops the answer's reason.
#[test]
fn the_lines_of_version_7_have_the_members_of_the_contract_in_its_order() {
    let (mut headers, mut safe_sessions, mut reasons) = (0, 0, 0);
    for line in lines() {
        let kind = line["k"].as_str().unwrap_or_default().to_owned();
        let members: Vec<&str> = line.keys().map(String::as_str).collect();
        if kind == "header" {
            headers += 1;
            assert_eq!(line["record"].as_u64(), Some(7));
            assert_eq!(members[members.len() - 2..], ["secrets", "source"]);
            let secrets = line["secrets"].as_object().cloned().unwrap_or_default();
            let store = secrets["store"].as_str().unwrap_or_default();
            assert!(SecretStore::parse(store).is_some(), "{store}");
            let simulated = line["target"].as_str() == Some("simulated");
            assert_eq!(
                SecretStore::parse(store),
                Some(if simulated {
                    SecretStore::NotRead
                } else {
                    SecretStore::Read
                })
            );
            continue;
        }
        let table = order(&kind);
        let mut at = 0;
        for member in &members {
            let Some(found) = table[at..].iter().position(|of| of == member) else {
                panic!("`{member}` out of the order of `{kind}`: {members:?}");
            };
            at += found + 1;
        }
        let sessions = line
            .get("sessions")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let states = line
            .get("state")
            .into_iter()
            .chain(sessions.iter().filter_map(|session| session.get("state")));
        for state in states {
            let state = state.as_str().unwrap_or_default();
            assert!(SessionWord::parse(state).is_some(), "{state}");
        }
        for session in &sessions {
            let keys: Vec<&str> = session
                .as_object()
                .map(|object| object.keys().map(String::as_str).collect())
                .unwrap_or_default();
            let full = ["session_id", "commanded", "state", "reason"];
            assert!(keys == full[..3] || keys == full, "{keys:?}");
            assert!(session["commanded"].is_boolean() || session["commanded"].is_null());
            safe_sessions += 1;
            reasons += usize::from(session.get("reason").is_some());
        }
    }
    assert_eq!(headers, 2);
    // A safe line keeps the answer's reason of a stop it could not finish, as received (F3).
    assert!(safe_sessions >= 3 && reasons >= 1);
}

/// Each of the six outcomes has an `artifact` line, and each line holds what its outcome says the
/// host knows: a stored artifact the measure and no report beside it, a declared-only one neither,
/// a missing one the report and no measure, a mismatch both and different, an oversized one its
/// size and no digest, an incomplete one its size. Every path is `artifacts/<call>/<name>`.
/// Catches a hand line whose members contradict its outcome (a made-up digest of a file never read
/// to its end, a measure of a file that is not there).
#[test]
fn each_artifact_outcome_holds_what_the_host_knows() {
    let mut seen: Vec<ArtifactOutcome> = Vec::new();
    for line in lines() {
        if line["k"].as_str() != Some("artifact") {
            continue;
        }
        let outcome = line["outcome"]
            .as_str()
            .and_then(ArtifactOutcome::parse)
            .unwrap_or_else(|| panic!("an outcome: {line:?}"));
        let has = |member: &str| line.contains_key(member);
        let (bytes, digest, reported) = (has("bytes"), has("digest"), has("reported"));
        match outcome {
            ArtifactOutcome::Saved => assert!(bytes && digest && !reported),
            ArtifactOutcome::NotProduced => assert!(!bytes && !digest && !reported),
            ArtifactOutcome::Missing => assert!(!bytes && !digest && reported),
            ArtifactOutcome::Mismatch => {
                assert!(bytes && digest && reported);
                let measured = (&line["bytes"], &line["digest"]);
                let said = (&line["reported"]["bytes"], &line["reported"]["digest"]);
                assert_ne!(measured, said);
            }
            ArtifactOutcome::TooLarge => assert!(bytes && !digest),
            ArtifactOutcome::Incomplete => assert!(bytes),
        }
        let path = format!(
            "artifacts/{}/{}",
            line["call"].as_str().unwrap_or_default(),
            line["name"].as_str().unwrap_or_default()
        );
        assert_eq!(line["path"].as_str(), Some(path.as_str()));
        seen.push(outcome);
    }
    for outcome in ArtifactOutcome::ALL {
        assert!(seen.contains(&outcome), "no line of {}", outcome.as_str());
    }
}

/// No line holds a secret's value: the made-up value of the bench transcript appears nowhere, a
/// secret stands as `{"secret":<name>}` and a sensitive value as `{"sensitive":<role>.<reading>}`
/// with no `value` beside it, and the line whose text the host masked counts the places. Catches a
/// hand record that leaks the value it masks elsewhere, and a marker written with a value.
#[test]
fn no_line_holds_a_secret_s_value() {
    assert!(!LINES.contains("EXAMPLE-KEY-0001"));
    assert!(!LINES.contains("4558414d504c452d4b45592d30303031"));
    let mut markers = 0;
    for line in lines() {
        let text = serde_json::to_string(&line).unwrap_or_default();
        for marker in ["{\"secret\":", "{\"sensitive\":"] {
            for (at, _) in text.match_indices(marker) {
                let rest = &text[at..];
                let end = rest.find('}').unwrap_or(rest.len());
                assert!(!rest[..end].contains("\"value\""), "{text}");
                markers += 1;
            }
        }
        if let Some(count) = line.get("redacted") {
            let places = text.matches("[secret:").count() + text.matches("[sensitive:").count();
            assert_eq!(count.as_u64(), Some(places as u64), "{text}");
        }
    }
    assert!(markers >= 4);
}
