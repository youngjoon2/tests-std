//! Contract change P3-C2 (ADR 0061, ADR 0062; `hbs_record.md`, "기록 판 7"): the hand lines of
//! record version 7 checked against the member tables and the artifact rules they were written
//! from (fixtures rule 8), and read and written by the codec (package P3-N3R).

use hbs_record::version7::{
    ArtifactOutcome, Basis, SecretMarker, SecretStore, SecretsHeader, SessionWord,
};
use hbs_record::{
    Event, EventBody, InputKind, LineValue, RefusalError, ResourceEvent, ResourceOp,
    ResourceOutcome,
};
use hbs_schema::{ClockName, Name, Nanos, UnitTable};
use hbs_wire::WireError;
use hbs_wire::record::{decode_line, encode_line};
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

/// The line of the schema's reason this version does not read yet: `hbs_schema`'s label
/// `samples_lost` comes with the engine's aggregate judgment (package P3-N2).
const SAMPLES_LOST: &str = "\"reason\":\"samples_lost\"";

fn decoded(line: &str) -> Event {
    let read = decode_line(line, &UnitTable::product())
        .unwrap_or_else(|error| panic!("{error:?}: {line}"));
    assert!(
        read.unknown_fields.is_empty(),
        "{:?}: {line}",
        read.unknown_fields
    );
    read.value
}

fn hand(n: u64) -> &'static str {
    let start = format!("\"n\":{n},");
    LINES
        .lines()
        .find(|line| line.contains(&start))
        .unwrap_or_else(|| panic!("no line {n}"))
}

/// Every hand line reads with nothing unknown and writes back to its bytes. Catches a member
/// written in another place, dropped on reading or left unknown, and a line read as another kind.
#[test]
fn every_line_of_version_7_reads_and_writes_as_its_hand_bytes() {
    let mut waiting = 0;
    for line in LINES.lines().skip(1) {
        if line.contains(SAMPLES_LOST) {
            assert_eq!(
                decode_line(line, &UnitTable::product()),
                Err(WireError::WrongType { field: "reason" })
            );
            waiting += 1;
            continue;
        }
        let event = decoded(line);
        let written = encode_line(&event, &UnitTable::product())
            .unwrap_or_else(|error| panic!("{error:?}: {line}"));
        assert_eq!(written, line);
    }
    assert_eq!(waiting, 1);
}

fn resource(n: u64) -> ResourceEvent {
    match decoded(hand(n)).body {
        EventBody::Resource(line) => line,
        other => panic!("{other:?}"),
    }
}

/// The lines read as their values: a session's start, its refused update, its end and its release,
/// a handle's read, an aggregate's basis, the markers, the header's secrets and table, a masked
/// line and a safe line's sessions. Catches two members read as each other (`t` and `at`, `from`
/// and `to`, `state` and `outcome`) and a marker read as a word.
#[test]
fn the_lines_of_version_7_read_as_their_values() {
    let name = |text: &str| Name::new(text).unwrap();
    let start = resource(3);
    let part = start.session.unwrap();
    assert_eq!(start.op, ResourceOp::Start);
    assert_eq!(part.session, Some((name("bus"), name("periodic"))));
    assert_eq!(part.session_id.as_deref(), Some("r1"));
    assert_eq!(part.args.len(), 3);
    assert_eq!(part.state, Some(SessionWord::Running));
    assert_eq!(part.values[0].field, name("sent"));
    assert_eq!(start.reading, None);
    let refused = resource(5);
    assert_eq!(refused.outcome, ResourceOutcome::Refused);
    let part = refused.session.unwrap();
    assert!(matches!(part.refusal, Some(RefusalError::ArgUnfit(ref args)) if args.len() == 1));
    assert_eq!((part.t, part.clock, part.state), (None, None, None));
    let ended = resource(15);
    assert_eq!(ended.op, ResourceOp::Ended);
    assert_eq!(ended.outcome, ResourceOutcome::Unknown);
    assert_eq!(ended.detail.unwrap().kind, "port_lost");
    let part = ended.session.unwrap();
    assert_eq!((part.t, part.at), (None, Some(Nanos(50_000_000))));
    assert_eq!(part.state, Some(SessionWord::Unknown));
    let released = resource(14);
    assert!(released.engine_release && released.step.is_none());
    assert_eq!(released.session.unwrap().state, Some(SessionWord::Stopped));

    let EventBody::Read(read) = decoded(hand(6)).body else {
        panic!("a read");
    };
    assert_eq!(read.handle, Some(name("hb")));
    assert_eq!(read.reading, name("periodic"));
    let EventBody::Read(read) = decoded(hand(8)).body else {
        panic!("a read");
    };
    let basis = Basis {
        samples: 2,
        lost: 0,
        from: Nanos(0),
        to: Nanos(25_000_000),
        clock: ClockName::Virtual,
    };
    assert_eq!(read.basis, Some(basis));
    let EventBody::Verdict(verdict) = decoded(hand(11)).body else {
        panic!("a verdict");
    };
    assert_eq!(verdict.basis, Some(basis));

    let stored = LineValue::Secret(SecretMarker::Stored(name("diag_key")));
    let sensitive = LineValue::Secret(SecretMarker::Sensitive {
        role: name("bus"),
        reading: name("seed"),
    });
    let EventBody::Action(action) = decoded(hand(16)).body else {
        panic!("an action");
    };
    assert_eq!(action.args[0].1, stored);
    let EventBody::Read(read) = decoded(hand(17)).body else {
        panic!("a read");
    };
    assert_eq!(read.values[0].value, sensitive);
    let EventBody::Let(line) = decoded(hand(18)).body else {
        panic!("a let");
    };
    assert_eq!(line.value, sensitive);
    assert_eq!(sensitive.known(), None);

    for (line, store) in LINES
        .lines()
        .skip(1)
        .zip([SecretStore::Read, SecretStore::NotRead])
    {
        let EventBody::Header(header) = decoded(line).body else {
            panic!("a header");
        };
        let names = vec![name("diag_key")];
        assert_eq!(header.secrets, Some(SecretsHeader { store, names }));
        assert_eq!(header.inputs[2].kind, InputKind::Table);
    }
    assert_eq!(decoded(hand(28)).redacted, Some(1));
    assert_eq!(decoded(hand(27)).redacted, None);
    let EventBody::Safe(safe) = decoded(hand(29)).body else {
        panic!("a safe line");
    };
    let sessions: Vec<_> = safe
        .sessions
        .iter()
        .map(|s| {
            (
                s.session_id.as_str(),
                s.commanded,
                s.state,
                s.reason.is_some(),
            )
        })
        .collect();
    assert_eq!(
        sessions,
        [
            ("r2", Some(true), SessionWord::Stopped, false),
            ("r3", Some(true), SessionWord::Running, true),
            ("r4", None, SessionWord::Unknown, false),
        ]
    );
}

/// The shapes the contract leaves out are no lines, each refused with its member: a hand line with
/// one text of it changed. Catches a reader that takes a line it cannot write back, a marker with
/// a value beside it, a masked count of 0, and an artifact whose members contradict its outcome or
/// whose path leaves its call's folder.
#[test]
fn the_excluded_shapes_are_refused_with_their_member() {
    let wrong = |field| WireError::WrongType { field };
    let missing = |field| WireError::Missing { field };
    let cases: Vec<(u64, &str, &str, WireError)> = vec![
        // A value beside a marker, both markers, and a marker that names nothing.
        (
            16,
            "{\"secret\":\"diag_key\"}",
            "{\"secret\":\"diag_key\",\"value\":\"1\"}",
            wrong("secret"),
        ),
        (
            16,
            "{\"secret\":\"diag_key\"}",
            "{\"secret\":\"diag_key\",\"as\":\"int\"}",
            wrong("secret"),
        ),
        (
            16,
            "{\"secret\":\"diag_key\"}",
            "{\"secret\":\"diag_key\",\"sensitive\":\"bus.seed\"}",
            wrong("secret"),
        ),
        (
            19,
            "{\"sensitive\":\"bus.seed\"}",
            "{\"sensitive\":\"bus.seed\",\"unit\":\"V\"}",
            wrong("sensitive"),
        ),
        (
            19,
            "{\"sensitive\":\"bus.seed\"}",
            "{\"sensitive\":\"seed\"}",
            wrong("sensitive"),
        ),
        (28, "\"redacted\":1", "\"redacted\":0", wrong("redacted")),
        (8, "\"lost\":0,", "", missing("lost")),
        // A session's lines.
        (3, "\"session\":\"bus.periodic\",", "", missing("session")),
        (3, "\"session_id\":\"r1\",", "", missing("session_id")),
        (
            3,
            "\"session_id\":\"r1\"",
            "\"session_id\":\"\"",
            wrong("session_id"),
        ),
        (
            3,
            "\"session\":\"bus.periodic\"",
            "\"reading\":\"bus.log\",\"session\":\"bus.periodic\"",
            wrong("reading"),
        ),
        (
            4,
            "\"session_id\":\"r1\"",
            "\"session\":\"bus.periodic\",\"session_id\":\"r1\"",
            wrong("session"),
        ),
        (
            4,
            "\"clock\":\"virtual\",\"outcome\"",
            "\"outcome\"",
            missing("clock"),
        ),
        (
            4,
            "\"outcome\":\"done\"",
            "\"outcome\":\"failed\"",
            wrong("values"),
        ),
        (
            4,
            "\"outcome\":\"done\"",
            "\"outcome\":\"done\",\"error\":\"arg_unfit\"",
            wrong("error"),
        ),
        (5, "\"error\":\"arg_unfit\",", "", missing("error")),
        (12, "\"at\":37000000", "\"t\":[0,0]", wrong("t")),
        (
            12,
            "\"at\":37000000,\"clock\":\"virtual\",",
            "",
            missing("at"),
        ),
        (12, "\"state\":\"finished\",", "", missing("state")),
        (
            12,
            "\"outcome\":\"done\"",
            "\"outcome\":\"not_sent\"",
            wrong("outcome"),
        ),
        (
            13,
            "\"state\":\"finished\"",
            "\"state\":\"paused\"",
            wrong("state"),
        ),
        (
            13,
            "\"state\":\"finished\"",
            "\"state\":\"finished\",\"items\":3",
            wrong("items"),
        ),
        (
            29,
            "\"session_id\":\"r4\",\"commanded\":null",
            "\"session_id\":\"r4\"",
            missing("commanded"),
        ),
        // Artifacts.
        (22, "\"bytes\":24,", "", missing("bytes")),
        (
            22,
            "\"outcome\":\"saved\"",
            "\"outcome\":\"missing\"",
            wrong("bytes"),
        ),
        (
            22,
            "artifacts/c1/trace",
            "artifacts/c2/trace",
            wrong("path"),
        ),
        (22, "c1", "..", wrong("call")),
        (
            24,
            "\"outcome\":\"missing\"",
            "\"outcome\":\"not_produced\"",
            wrong("reported"),
        ),
        (
            25,
            "\"outcome\":\"mismatch\"",
            "\"outcome\":\"saved\"",
            wrong("reported"),
        ),
        (
            26,
            "\"outcome\":\"too_large\"",
            "\"outcome\":\"stored\"",
            wrong("outcome"),
        ),
    ];
    for (n, from, to, error) in cases {
        let line = hand(n);
        assert!(line.contains(from), "{from}: {line}");
        let changed = line.replace(from, to);
        assert_eq!(
            decode_line(&changed, &UnitTable::product()).map(|read| read.value),
            Err(error),
            "{changed}"
        );
    }
    let header = LINES.lines().nth(1).unwrap_or_default();
    for (from, to, error) in [
        ("\"names\":[\"diag_key\"]", "\"names\":[]", wrong("names")),
        ("\"store\":\"read\"", "\"store\":\"kept\"", wrong("store")),
    ] {
        let changed = header.replace(from, to);
        assert_eq!(
            decode_line(&changed, &UnitTable::product()).map(|read| read.value),
            Err(error)
        );
    }
}

/// What would not be read back is not written: a masked count of 0, a session's line without its
/// session, a stream's line with a session's outcome, an artifact whose outcome its members
/// contradict. Catches a writer that puts a line in the record no reader takes.
#[test]
fn a_line_that_would_not_be_read_back_is_not_written() {
    let refused = |event: &Event| encode_line(event, &UnitTable::product()).err();
    let mut masked = decoded(hand(28));
    masked.redacted = Some(0);
    assert_eq!(
        refused(&masked),
        Some(WireError::WrongType { field: "redacted" })
    );
    let unencodable = |n: u64, change: &dyn Fn(&mut EventBody)| {
        let mut event = decoded(hand(n));
        change(&mut event.body);
        let error = refused(&event);
        assert!(
            matches!(error, Some(WireError::Unencodable { .. })),
            "{error:?}: {event:?}"
        );
    };
    unencodable(12, &|body| {
        if let EventBody::Resource(line) = body {
            line.session = None;
        }
    });
    unencodable(13, &|body| {
        if let EventBody::Resource(line) = body {
            line.session = Some(Box::default());
        }
    });
    unencodable(14, &|body| {
        if let EventBody::Resource(line) = body {
            line.session = None;
            line.outcome = ResourceOutcome::NotSent;
        }
    });
    unencodable(22, &|body| {
        if let EventBody::Artifact(line) = body {
            line.outcome = ArtifactOutcome::Missing;
        }
    });
    unencodable(10, &|body| {
        if let EventBody::Read(line) = body {
            line.values.clear();
            line.outcome = hbs_record::ActionOutcome::Issued(hbs_record::LineOutcome::Unknown);
        }
    });
}
