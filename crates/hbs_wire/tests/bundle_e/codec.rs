//! Package P3-N3W: the codec of bundle E against the same hand bytes. Every body of
//! `variants.lines` and of the two transcripts is read and written back byte for byte, the five
//! refused lines by the member the contract names; the bodies of bundles A to D that use no
//! member of bundle E keep their bytes; and what is cut, unknown or of another shape is refused
//! or kept as the contract says, without a panic.

use std::collections::BTreeMap;

use hbs_catalog::session::SessionState;
use hbs_record::version7::SecretMarker;
use hbs_schema::{ClockName, Name, Nanos, TimeInterval};
use hbs_wire::command::{Finished, Invoke as Callback, Method as Command, Run};
use hbs_wire::device::{
    ArgValue, Body, Close, DeviceOpen, DeviceOpened, Direction, Empty, Initialize, Initialized,
    Invoke, Invoked, MessageClass, MessageKind, Method, Outcome, Safe, SafeDone, SafePlan,
    SafePlanEntry, SafePlanStored, SafeReason, SafeReasonKind, SimAdvance, SimAdvanced,
    mask_transcript_line,
};
use hbs_wire::session::{
    ArgSlot, ArtifactReport, Basis, SESSION_ID_MAX, SafeSession, SessionEvent, SessionRead,
    SessionReply, SessionStart, SessionStop, SessionUpdate,
};
use hbs_wire::{Known, RawJson, WireError};
use serde_json::Value;
use serde_json::value::RawValue;

use super::{BENCH, SHAPES, SIM, VARIANTS};
use crate::support::raw;

/// A body read and written again: the unknown members of the reading, and the text written.
type Again = Result<(Vec<String>, String), WireError>;
type Reader = fn(&RawValue) -> Again;

fn again<T: Body>(text: &RawValue) -> Again {
    let read = T::decode(text)?;
    let written = read.value.encode()?;
    Ok((read.unknown_fields, written.get().to_owned()))
}

/// How the body of each line of `variants.lines` is read, in the order of [`SHAPES`].
const READERS: [Reader; 25] = [
    again::<SessionStart>,
    again::<SessionStart>,
    again::<SessionUpdate>,
    again::<SessionRead>,
    again::<SessionStop>,
    again::<SessionReply>,
    again::<SessionReply>,
    again::<SessionReply>,
    again::<SessionReply>,
    again::<SessionEvent>,
    again::<SafePlan>,
    again::<SafeDone>,
    again::<Invoke>,
    again::<Invoked>,
    again::<Invoke>,
    again::<Invoked>,
    again::<Invoke>,
    again::<Invoke>,
    again::<Run>,
    again::<Finished>,
    again::<SessionEvent>,
    again::<Invoked>,
    again::<SessionReply>,
    again::<SessionStop>,
    again::<Invoke>,
];

/// The lines of `variants.lines` this version takes; the rest are refused.
const TAKEN: usize = 20;

/// The member `key` of one JSON object, with its exact text.
fn member(line: &str, key: &str) -> Option<Box<RawValue>> {
    let mut members: BTreeMap<String, Box<RawValue>> = match serde_json::from_str(line) {
        Ok(members) => members,
        Err(error) => panic!("{line}: {error}"),
    };
    members.remove(key)
}

/// Each line of `variants.lines`: what it is, how it is read, and the body it holds (the
/// `params` of the lines that have an envelope).
fn variants() -> Vec<(&'static str, Reader, Box<RawValue>)> {
    let lines: Vec<&str> = VARIANTS.lines().skip(1).collect();
    assert_eq!(lines.len(), READERS.len());
    lines
        .into_iter()
        .zip(READERS)
        .zip(SHAPES)
        .map(|((line, reader), (what, _))| {
            let body = member(line, "params").unwrap_or_else(|| raw(line));
            (what, reader, body)
        })
        .collect()
}

/// The body of the variant `what`, read as `T`.
fn variant<T: Body>(what: &str) -> T {
    let Some((_, _, body)) = variants().into_iter().find(|(of, _, _)| *of == what) else {
        panic!("no variant `{what}`");
    };
    match T::decode(&body) {
        Ok(read) => read.value,
        Err(error) => panic!("{what}: {error:?}"),
    }
}

fn s(text: &str) -> String {
    text.to_owned()
}

fn name(text: &str) -> Name {
    match Name::new(text) {
        Some(name) => name,
        None => panic!("not a name: {text}"),
    }
}

/// Acceptance 1. Every line the contract takes is read with no unknown member and written back
/// byte for byte; every line it refuses is refused by the member the contract names. Catches a
/// member written out of its place or not read, and a refused shape taken.
#[test]
fn every_variant_is_written_back_and_every_refused_one_names_its_member() {
    let all = variants();
    for (what, reader, body) in &all[..TAKEN] {
        assert_eq!(
            reader(body),
            Ok((Vec::new(), body.get().to_owned())),
            "{what}"
        );
    }
    let refused: Vec<(&str, Again)> = all[TAKEN..]
        .iter()
        .map(|(what, reader, body)| (*what, reader(body)))
        .collect();
    let wrong = |field| Err(WireError::WrongType { field });
    assert_eq!(
        refused,
        [
            ("refused: seq 0", wrong("seq")),
            (
                "refused: basis without clock",
                Err(WireError::Missing { field: "clock" })
            ),
            ("refused: upper-case digest", wrong("sha256")),
            ("refused: empty session id", wrong("session_id")),
            ("refused: a secret with a value", wrong("secret")),
        ]
    );
}

/// What the variants say, read into the types: a round trip alone would also pass a codec that
/// mixes two members of one shape up both ways. Catches a session entry read as a verb entry, an
/// unknown state taken for a known one, a marker read as a value, the two ends of a span or of an
/// event's time exchanged.
#[test]
fn the_variants_mean_what_the_contract_says() {
    let start: SessionStart = variant("start, bench");
    assert_eq!(
        (start.session.as_str(), start.session_id.as_str()),
        ("profile", "r1")
    );
    assert_eq!(
        start.artifact_dir.as_deref(),
        Some(r"C:\EXAMPLE\out\run\artifacts\c1")
    );
    let start: SessionStart = variant("start, simulator");
    assert_eq!(start.artifact_dir, None);
    let update: SessionUpdate = variant("update");
    let changed: Vec<&str> = update.args.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(changed, ["data", "period"]);

    let reply: SessionReply = variant("reply with values");
    assert_eq!(reply.state, Known::Known(SessionState::Running));
    assert_eq!(reply.values.map(|values| values.len()), Some(1));
    assert_eq!(reply.artifacts, None);
    let reply: SessionReply = variant("stop's reply with an artifact");
    assert_eq!(reply.values, None);
    let report = ArtifactReport {
        name: s("trace"),
        bytes: 24,
        sha256: s("98ae92ba6d10f28f98963e051d699ad7adaf0772112ab2f051e49b16136d296d"),
    };
    assert_eq!(reply.artifacts, Some(vec![report]));
    let reply: SessionReply = variant("reply in a state this version does not know");
    assert_eq!(reply.state, Known::Unrecognized(s("paused")));
    let reply: SessionReply = variant("start the device refused");
    assert_eq!(reply.outcome, Known::Known(Outcome::Rejected));
    assert_eq!(reply.state, Known::Known(SessionState::Failed));

    let event: SessionEvent = variant("session event");
    assert_eq!(
        (event.seq, event.state),
        (1, Known::Known(SessionState::Failed))
    );
    assert_eq!(
        event.t,
        TimeInterval {
            earliest: None,
            latest: Nanos(8_000_000_000)
        }
    );
    assert_eq!(event.clock, Known::Known(ClockName::Adapter));

    let plan: SafePlan = variant("safe plan with a session");
    let entries: Vec<(&str, Option<&str>)> = plan
        .plan
        .iter()
        .map(|entry| (entry.target.as_str(), entry.session_id.as_deref()))
        .collect();
    assert_eq!(
        entries,
        [
            ("profile", Some("r1")),
            ("replay_abort", None),
            ("bus_off", None)
        ]
    );
    let done: SafeDone = variant("safe with sessions");
    let session = |id: &str, commanded, state, reason| SafeSession {
        session_id: s(id),
        commanded,
        state: Known::Known(state),
        reason,
    };
    let busy = SafeReason {
        kind: Known::Known(SafeReasonKind::DeviceRejected),
        detail: Some(s("EXAMPLE busy")),
    };
    assert_eq!(
        done.sessions,
        Some(vec![
            session("r1", true, SessionState::Stopped, None),
            session("r2", false, SessionState::Unknown, None),
            session("r3", true, SessionState::Running, Some(busy)),
        ])
    );

    let invoked: Invoked = variant("invoked with an artifact");
    assert_eq!(invoked.basis, None);
    assert_eq!(invoked.artifacts.map(|reports| reports.len()), Some(1));
    let invoked: Invoked = variant("aggregate's answer");
    assert_eq!(
        invoked.basis,
        Some(Basis {
            samples: 2,
            lost: 0,
            from_ns: 0,
            to_ns: 25_000_000,
            clock: Known::Known(ClockName::Virtual),
        })
    );
    let bench: Invoke = variant("secret to a bench adapter");
    let value = bench.args[0].1.value().map(|value| value.value.get());
    assert_eq!(value, Some("\"EXAMPLE-KEY-0001\""));
    let marker = ArgSlot::Marker(SecretMarker::Stored(name("diag_key")));
    assert_eq!(marker.value(), None);
    let sim: Invoke = variant("secret to the simulator");
    assert_eq!(sim.args, [(s("key"), marker.clone())]);
    let run: Run = variant("command run");
    assert_eq!(run.args, [(s("key"), marker)]);
    assert_eq!(
        run.artifact_dir.as_deref(),
        Some(r"C:\EXAMPLE\out\run\artifacts\cmd1")
    );
    let finished: Finished = variant("command finished");
    assert_eq!(finished.artifacts.map(|reports| reports.len()), Some(1));
}

/// Acceptance 2. Every line of the two transcripts: its body is read with no unknown member and
/// written back byte for byte, and the line is its own mask; a line with a real folder in its
/// masked place masks to the hand line. Catches a body of the sessions the codec does not give
/// back, and a place left out of the mask.
#[test]
fn every_line_of_the_transcripts_is_written_back() {
    let mut bodies: BTreeMap<&str, usize> = BTreeMap::new();
    let mut places = 0;
    for transcript in [SIM, BENCH] {
        let mut asked: BTreeMap<String, Method> = BTreeMap::new();
        for line in transcript.lines().skip(1).map(|line| &line[2..]) {
            let id = member(line, "id").map(|id| id.get().to_owned());
            let method = member(line, "method").map(|method| {
                let method: String = serde_json::from_str(method.get()).unwrap_or_default();
                Method::parse(&method).unwrap_or_else(|| panic!("no method: {line}"))
            });
            let (method, body, reader) = match (method, id) {
                (Some(method), id) => {
                    let request_kind = method.kind() == MessageKind::Request;
                    assert_eq!(id.is_some(), request_kind, "{line}");
                    if let Some(id) = id {
                        asked.insert(id, method);
                    }
                    (method, member(line, "params"), request(method))
                }
                (None, Some(id)) => {
                    let method = asked[&id];
                    (method, member(line, "result"), result(method))
                }
                (None, None) => panic!("no message: {line}"),
            };
            let Some(body) = body else {
                panic!("no body: {line}");
            };
            assert_eq!(
                reader(&body),
                Ok((Vec::new(), body.get().to_owned())),
                "{line}"
            );
            *bodies.entry(method.as_str()).or_default() += 1;
            let real = line.replace(
                r#""artifact_dir":"*""#,
                r#""artifact_dir":"C:\\EXAMPLE\\out\\run\\artifacts\\c1""#,
            );
            places += usize::from(real != line);
            assert_eq!(mask_transcript_line(&real), Ok(s(line)));
            assert_eq!(mask_transcript_line(line), Ok(s(line)));
        }
    }
    assert_eq!(places, 3);
    for method in &Method::ALL[19..] {
        assert!(bodies.contains_key(method.as_str()), "{method:?}");
    }
}

/// How the params of a request or a notification of the two transcripts are read.
fn request(method: Method) -> Reader {
    match method {
        Method::Initialize => again::<Initialize>,
        Method::DeviceOpen => again::<DeviceOpen>,
        Method::DeviceSafePlan => again::<SafePlan>,
        Method::DeviceInvoke => again::<Invoke>,
        Method::DeviceSafe => again::<Safe>,
        Method::DeviceClose => again::<Close>,
        Method::Shutdown => again::<Empty>,
        Method::SimAdvance => again::<SimAdvance>,
        Method::DeviceSessionStart => again::<SessionStart>,
        Method::DeviceSessionUpdate => again::<SessionUpdate>,
        Method::DeviceSessionRead => again::<SessionRead>,
        Method::DeviceSessionStop => again::<SessionStop>,
        Method::DeviceSessionEvent => again::<SessionEvent>,
        other => panic!("not in the transcripts: {other:?}"),
    }
}

/// How the result of a request of the two transcripts is read.
fn result(method: Method) -> Reader {
    match method {
        Method::Initialize => again::<Initialized>,
        Method::DeviceOpen => again::<DeviceOpened>,
        Method::DeviceSafePlan => again::<SafePlanStored>,
        Method::DeviceInvoke => again::<Invoked>,
        Method::DeviceSafe => again::<SafeDone>,
        Method::DeviceClose | Method::Shutdown => again::<Empty>,
        Method::SimAdvance => again::<SimAdvanced>,
        Method::DeviceSessionStart
        | Method::DeviceSessionUpdate
        | Method::DeviceSessionRead
        | Method::DeviceSessionStop => again::<SessionReply>,
        other => panic!("not in the transcripts: {other:?}"),
    }
}

/// The five methods stand after the nineteen of the bundles before, each with its direction, its
/// kind and the normal class. Catches a method put before an older one, the event made a request
/// or a message of the host, and a session call on another lane.
#[test]
fn the_methods_of_bundle_e_follow_the_frozen_ones() {
    use Direction::{AdapterToHost as Up, HostToAdapter as Down};
    use MessageKind::{Notification, Request};
    let table: Vec<_> = Method::ALL
        .iter()
        .map(|method| (method.as_str(), method.direction(), method.kind()))
        .collect();
    assert_eq!(
        table,
        [
            ("initialize", Down, Request),
            ("device.open", Down, Request),
            ("device.safe_plan", Down, Request),
            ("device.invoke", Down, Request),
            ("device.safe", Down, Request),
            ("device.close", Down, Request),
            ("shutdown", Down, Request),
            ("sim.advance", Down, Request),
            ("device.subscribe", Down, Request),
            ("device.mark", Down, Request),
            ("device.credit", Down, Notification),
            ("device.event", Up, Notification),
            ("log", Up, Notification),
            ("device.cancel", Down, Notification),
            ("device.kick", Down, Notification),
            ("device.health", Down, Request),
            ("tunnel.write", Up, Notification),
            ("tunnel.read", Down, Notification),
            ("driver.discover", Down, Request),
            ("device.session_start", Down, Request),
            ("device.session_update", Down, Request),
            ("device.session_read", Down, Request),
            ("device.session_stop", Down, Request),
            ("device.session_event", Up, Notification),
        ]
    );
    for method in &Method::ALL[19..] {
        assert_eq!(method.class(), MessageClass::Normal, "{method:?}");
        assert_eq!(Method::parse(method.as_str()), Some(*method));
    }
    assert_eq!(Command::ALL.len(), 4);
}

/// Reads `bytes` as `body`, writes `body` as `bytes`.
fn keeps<T: Body + PartialEq + std::fmt::Debug>(body: T, bytes: &str) {
    let read = T::decode(&raw(bytes)).map(|read| (read.value, read.unknown_fields));
    let written = body.encode().map(|text| text.get().to_owned());
    assert_eq!(written, Ok(s(bytes)));
    assert_eq!(read, Ok((body, Vec::new())));
}

/// Acceptance 3. Each body of bundles A to D that bundle E widened, without a member of bundle E,
/// has the bytes it had before: the hand bytes here are those of the frozen tables (`hbs_wire.md`
/// 3, 24.2, 32 and "P2-C"). Catches a new member written when it is not used (a `null`, an empty
/// list) and a value argument written otherwise.
#[test]
fn a_body_without_a_member_of_bundle_e_keeps_its_bytes() {
    let amount = || {
        ArgSlot::from(ArgValue {
            value: RawJson::new(raw("\"12.0\"")),
            unit: Some(s("V")),
            kind: None,
        })
    };
    keeps(
        SafePlan {
            device: s("d1"),
            revision: 2,
            plan: vec![SafePlanEntry {
                endpoint: s("e1"),
                channel: s("1"),
                target: s("off"),
                delay_ms: 0,
                grace_ms: 50,
                session_id: None,
            }],
        },
        r#"{"device":"d1","revision":2,"plan":[{"endpoint":"e1","channel":"1","target":"off","delay_ms":0,"grace_ms":50}]}"#,
    );
    keeps(
        SafeDone {
            channels: Vec::new(),
            sessions: None,
        },
        r#"{"channels":[]}"#,
    );
    keeps(
        Invoke {
            device: s("d1"),
            endpoint: s("e1"),
            call: s("c1"),
            verb: s("set"),
            channel: Some(s("1")),
            args: vec![(s("voltage"), amount())],
            deadline_ms: 5000,
            artifact_dir: None,
        },
        r#"{"device":"d1","endpoint":"e1","call":"c1","verb":"set","channel":"1","args":{"voltage":{"value":"12.0","unit":"V"}},"deadline_ms":5000}"#,
    );
    keeps(
        Invoked {
            outcome: Known::Known(Outcome::Done),
            values: Vec::new(),
            basis: None,
            artifacts: None,
        },
        r#"{"outcome":"done","values":{}}"#,
    );
    keeps(
        Run {
            command: s("example.ramp@1"),
            args: vec![(s("to"), amount())],
            roles: vec![(s("out"), s("main"))],
            deadline_ms: 5000,
            artifact_dir: None,
        },
        r#"{"command":"example.ramp@1","args":{"to":{"value":"12.0","unit":"V"}},"roles":{"out":"main"},"deadline_ms":5000}"#,
    );
    keeps(
        Callback {
            parent: s("rpc:2"),
            role: s("out"),
            member: s("set"),
            args: vec![(s("voltage"), amount())],
        },
        r#"{"parent":"rpc:2","role":"out","member":"set","args":{"voltage":{"value":"12.0","unit":"V"}}}"#,
    );
    keeps(
        Finished {
            outcome: Known::Known(Outcome::Failed),
            outputs: Vec::new(),
            detail: Some(s("no_capture")),
            artifacts: None,
        },
        r#"{"outcome":"failed","outputs":{},"detail":"no_capture"}"#,
    );
}

/// The place of the new members beside the other optional ones: `Invoked` has `basis` before
/// `artifacts`, `Finished` has `artifacts` after `detail`; and the marker of a sensitive value.
/// Catches two members written in the other order, which no variant holds together.
#[test]
fn the_new_members_stand_in_the_contracts_order_beside_each_other() {
    let sha256 = "a".repeat(64);
    let report = || {
        Some(vec![ArtifactReport {
            name: s("trace"),
            bytes: 0,
            sha256: sha256.clone(),
        }])
    };
    keeps(
        Invoked {
            outcome: Known::Known(Outcome::Done),
            values: Vec::new(),
            basis: Some(Basis {
                samples: 1,
                lost: 2,
                from_ns: 3,
                to_ns: 4,
                clock: Known::Unrecognized(s("wall")),
            }),
            artifacts: report(),
        },
        &format!(
            r#"{{"outcome":"done","values":{{}},"basis":{{"samples":1,"lost":2,"span":[3,4],"clock":"wall"}},"artifacts":[{{"name":"trace","bytes":0,"sha256":"{sha256}"}}]}}"#
        ),
    );
    keeps(
        Finished {
            outcome: Known::Known(Outcome::Failed),
            outputs: Vec::new(),
            detail: Some(s("stopped")),
            artifacts: report(),
        },
        &format!(
            r#"{{"outcome":"failed","outputs":{{}},"detail":"stopped","artifacts":[{{"name":"trace","bytes":0,"sha256":"{sha256}"}}]}}"#
        ),
    );
    let seed = ArgSlot::Marker(SecretMarker::Sensitive {
        role: name("bus"),
        reading: name("seed"),
    });
    keeps(
        Callback {
            parent: s("rpc:2"),
            role: s("out"),
            member: s("unlock"),
            args: vec![(s("key"), seed)],
        },
        r#"{"parent":"rpc:2","role":"out","member":"unlock","args":{"key":{"sensitive":"bus.seed"}}}"#,
    );
}

/// The folder of a call's artifacts is masked in the params of the three requests that carry it
/// and nowhere else. Catches a mask that hides a member of the same name elsewhere.
#[test]
fn the_folder_of_the_artifacts_is_masked_only_where_it_stands() {
    for method in ["device.session_start", "device.invoke", "command.run"] {
        let line = |dir: &str| {
            format!(
                r#"{{"method":"{method}","params":{{"args":{{"artifact_dir":{{"value":"1"}}}},"artifact_dir":{dir}}},"artifact_dir":"x"}}"#
            )
        };
        let masked = mask_transcript_line(&line(r#""C:\\EXAMPLE""#));
        assert_eq!(masked, Ok(line(r#""*""#)), "{method}");
    }
    for line in [
        r#"{"method":"device.session_update","params":{"artifact_dir":"C:\\EXAMPLE"}}"#,
        r#"{"method":"device.session_stop","params":{"artifact_dir":"C:\\EXAMPLE"}}"#,
        r#"{"method":"host.invoke","params":{"artifact_dir":"C:\\EXAMPLE"}}"#,
        r#"{"result":{"artifact_dir":"C:\\EXAMPLE"}}"#,
    ] {
        assert_eq!(mask_transcript_line(line), Ok(s(line)));
    }
}

/// Members that hold an object whose keys are names the sender chose: anything may stand there
/// and any of it may be gone.
const NAMED: [&str; 4] = ["args", "values", "outputs", "roles"];

#[derive(Clone)]
enum Step {
    Key(String),
    At(usize),
}

impl Step {
    fn text(&self) -> String {
        match self {
            Step::Key(key) => key.clone(),
            Step::At(at) => at.to_string(),
        }
    }
}

/// One object this version reads by its members: where it stands in its body, and the member that
/// holds it (or the list it is in).
struct Place {
    path: Vec<Step>,
    holder: String,
}

/// Every such object of `value`.
fn objects(value: &Value, path: &[Step], holder: &str, found: &mut Vec<Place>) {
    let below = |step: Step| {
        let mut path = path.to_vec();
        path.push(step);
        path
    };
    match value {
        Value::Object(members) => {
            let named = NAMED.contains(&holder);
            if !named {
                found.push(Place {
                    path: path.to_vec(),
                    holder: s(holder),
                });
            }
            for (key, member) in members {
                // A member the sender named is read by its own members, whatever its name.
                let holder = if named { "" } else { key };
                objects(member, &below(Step::Key(key.clone())), holder, found);
            }
        }
        Value::Array(items) => {
            for (at, item) in items.iter().enumerate() {
                objects(item, &below(Step::At(at)), holder, found);
            }
        }
        _ => {}
    }
}

/// The members of the object at `path` in `value`.
fn at<'v>(value: &'v mut Value, path: &[Step]) -> &'v mut serde_json::Map<String, Value> {
    let place = path.iter().fold(value, |value, step| match step {
        Step::Key(key) => &mut value[key.as_str()],
        Step::At(at) => &mut value[*at],
    });
    match place.as_object_mut() {
        Some(members) => members,
        None => panic!("not an object"),
    }
}

/// One taken variant as generic JSON, with every object in it.
struct Structured {
    what: &'static str,
    reader: Reader,
    value: Value,
    places: Vec<Place>,
}

fn structured() -> Vec<Structured> {
    variants()
        .into_iter()
        .take(TAKEN)
        .map(|(what, reader, body)| {
            let value: Value = match serde_json::from_str(body.get()) {
                Ok(value) => value,
                Err(error) => panic!("{what}: {error}"),
            };
            let mut places = Vec::new();
            objects(&value, &[], "", &mut places);
            Structured {
                what,
                reader,
                value,
                places,
            }
        })
        .collect()
}

/// A body cut of any one member, at any depth: a member the contract marks `?` may be gone and the
/// rest is written back; any other is `Missing` by its own name (a marker cut of its member is an
/// argument without a value). Catches a required member given a default, and an optional one
/// required.
#[test]
fn a_body_without_one_of_its_members_is_refused_by_that_member() {
    let (mut refused, mut taken) = (0, 0);
    for body in structured() {
        let what = body.what;
        for place in &body.places {
            let mut whole = body.value.clone();
            let keys: Vec<String> = at(&mut whole, &place.path).keys().cloned().collect();
            for key in keys {
                let mut cut = body.value.clone();
                at(&mut cut, &place.path).shift_remove(&key);
                let text = cut.to_string();
                let optional = match key.as_str() {
                    "channel" => place.path.is_empty(),
                    "session_id" => place.holder == "plan",
                    "values" => what == "reply with values",
                    "artifact_dir" | "artifacts" | "basis" | "sessions" | "reason" | "detail"
                    | "unit" | "as" => true,
                    _ => false,
                };
                let got = (body.reader)(&raw(&text));
                if optional {
                    taken += 1;
                    assert_eq!(got, Ok((Vec::new(), text)), "{what} without {key}");
                    continue;
                }
                refused += 1;
                let expected = if key == "secret" {
                    "value"
                } else {
                    key.as_str()
                };
                assert!(
                    matches!(got, Err(WireError::Missing { field }) if field == expected),
                    "{what} without {key}: {got:?}"
                );
            }
        }
    }
    assert!(refused > 100 && taken > 20, "{refused} {taken}");
}

/// A member this version does not know, in any object of any body: named by its path, the rest
/// read as if it were not there. In a marker it is refused: a marker is one member alone. Catches
/// an unknown member dropped unsaid and a marker taken with something beside it.
#[test]
fn an_unknown_member_is_named_by_its_path_and_never_stands_in_a_marker() {
    let mut markers = 0;
    for body in structured() {
        let what = body.what;
        for place in &body.places {
            let mut more = body.value.clone();
            let members = at(&mut more, &place.path);
            let marker = members.contains_key("secret");
            members.insert(s("x_new"), serde_json::json!({"a": [1]}));
            let got = (body.reader)(&raw(&more.to_string()));
            if marker {
                markers += 1;
                assert_eq!(got, Err(WireError::WrongType { field: "secret" }), "{what}");
                continue;
            }
            let mut path: Vec<String> = place.path.iter().map(Step::text).collect();
            path.push(s("x_new"));
            let expected = (vec![path.join(".")], body.value.to_string());
            assert_eq!(got, Ok(expected), "{what}");
        }
    }
    assert_eq!(markers, 2);
}

/// A spelling this version does not know, in each member that keeps one: read and written back as
/// it came. Catches a spelling refused, or another taken in its place.
#[test]
fn an_unknown_spelling_is_kept_where_the_contract_keeps_it() {
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for body in structured() {
        for place in &body.places {
            for key in ["outcome", "state", "clock", "origin", "as", "kind"] {
                let mut other = body.value.clone();
                let Some(spelling) = at(&mut other, &place.path).get_mut(key) else {
                    continue;
                };
                *spelling = Value::String(s("x_new"));
                let text = other.to_string();
                let got = (body.reader)(&raw(&text));
                assert_eq!(got, Ok((Vec::new(), text)), "{} {key}", body.what);
                *seen.entry(key).or_default() += 1;
            }
        }
    }
    assert_eq!(seen.len(), 6, "{seen:?}");
}

/// A line cut at any byte is no body and no message: every beginning of every hand line is
/// refused where it is read as JSON. Catches a reader that takes or panics on part of a line.
#[test]
fn every_beginning_of_a_line_is_refused() {
    let messages = SIM
        .lines()
        .chain(BENCH.lines())
        .filter_map(|line| line.strip_prefix("> ").or_else(|| line.strip_prefix("< ")));
    let mut cuts = 0;
    for line in VARIANTS.lines().skip(1).chain(messages) {
        for end in (0..line.len()).filter(|end| line.is_char_boundary(*end)) {
            let cut = &line[..end];
            assert!(RawValue::from_string(s(cut)).is_err(), "{cut}");
            assert_eq!(
                mask_transcript_line(cut),
                Err(WireError::NotObject),
                "{cut}"
            );
            cuts += 1;
        }
    }
    assert!(cuts > 10_000, "{cuts}");
}

/// A `device.session_stop` with this JSON text as its id.
fn stop(id: &str) -> String {
    format!(r#"{{"device":"d1","call":"c1","session_id":{id},"deadline_ms":1}}"#)
}

/// A `device.invoke` with this JSON text as its one argument.
fn argument(slot: &str) -> String {
    format!(
        r#"{{"device":"d1","endpoint":"e1","call":"c1","verb":"unlock","args":{{"key":{slot}}},"deadline_ms":1}}"#
    )
}

/// `text`, read as `T`, is refused by the member `field`.
fn wrong<T: Body>(text: &str, field: &'static str) {
    assert_eq!(
        again::<T>(&raw(text)),
        Err(WireError::WrongType { field }),
        "{text}"
    );
}

/// The ids of sessions the contract refuses, in a call, a plan and a safe's answer, and the shapes
/// of that answer. Catches the bound of 64 bytes taken one too wide and an id of a plan's entry
/// left unchecked.
#[test]
fn a_session_id_outside_its_bound_is_refused_wherever_it_stands() {
    let quoted = |length: usize| format!("\"{}\"", "r".repeat(length));
    let longest = stop(&quoted(SESSION_ID_MAX));
    assert_eq!(
        again::<SessionStop>(&raw(&longest)),
        Ok((Vec::new(), longest.clone()))
    );
    for id in [quoted(SESSION_ID_MAX + 1), s("\"\""), s("7"), s("null")] {
        wrong::<SessionStop>(&stop(&id), "session_id");
        wrong::<SessionRead>(&stop(&id), "session_id");
        wrong::<SafePlan>(
            &format!(
                r#"{{"device":"d1","revision":1,"plan":[{{"endpoint":"e1","channel":"1","target":"profile","delay_ms":0,"grace_ms":0,"session_id":{id}}}]}}"#
            ),
            "session_id",
        );
        wrong::<SafeDone>(
            &format!(
                r#"{{"channels":[],"sessions":[{{"session_id":{id},"commanded":true,"state":"stopped"}}]}}"#
            ),
            "session_id",
        );
    }
    wrong::<SafeDone>(
        r#"{"channels":[],"sessions":[{"session_id":"r1","commanded":null,"state":"stopped"}]}"#,
        "commanded",
    );
    wrong::<SafeDone>(r#"{"channels":[],"sessions":{}}"#, "sessions");
    wrong::<SafeDone>(r#"{"channels":[],"sessions":null}"#, "sessions");
}

/// The numbers, times and spans of an event and a basis in another form. Catches a fraction, a
/// text or an open end taken where the contract has integers.
#[test]
fn an_event_or_a_basis_of_another_form_is_refused_by_its_member() {
    for (seq, t, field) in [
        ("\"1\"", "[1,1]", "seq"),
        ("1.0", "[1,1]", "seq"),
        ("1", "[1]", "t"),
        ("1", "[1,null]", "t"),
    ] {
        wrong::<SessionEvent>(
            &format!(
                r#"{{"device":"d1","session_id":"r1","seq":{seq},"state":"finished","t":{t},"clock":"adapter"}}"#
            ),
            field,
        );
    }
    for (samples, lost, span, field) in [
        ("-1", "0", "[0,1]", "samples"),
        ("1", "0.5", "[0,1]", "lost"),
        ("1", "0", "[0]", "span"),
        ("1", "0", "[null,1]", "span"),
    ] {
        wrong::<Invoked>(
            &format!(
                r#"{{"outcome":"done","values":{{}},"basis":{{"samples":{samples},"lost":{lost},"span":{span},"clock":"adapter"}}}}"#
            ),
            field,
        );
    }
    for basis in ["[]", "null", "7"] {
        wrong::<Invoked>(
            &format!(r#"{{"outcome":"done","values":{{}},"basis":{basis}}}"#),
            "basis",
        );
    }
    wrong::<SessionReply>(r#"{"outcome":"done","state":7}"#, "state");
    wrong::<SessionReply>(
        r#"{"outcome":"done","state":"running","values":[]}"#,
        "values",
    );
}

/// The reports of artifacts the contract refuses, in the three answers that carry them. Catches a
/// digest of another length or alphabet, two claims about one file and one answer left unchecked.
#[test]
fn a_report_of_artifacts_of_another_form_is_refused_by_its_member() {
    let hex = "0123456789abcdef".repeat(4);
    let one = |name: &str, bytes: &str, sha256: &str| {
        format!(r#"{{"name":"{name}","bytes":{bytes},"sha256":"{sha256}"}}"#)
    };
    let twice = format!("[{},{}]", one("a", "1", &hex), one("a", "2", &hex));
    let mut cases = vec![
        (s("{}"), "artifacts"),
        (s("null"), "artifacts"),
        (s("[7]"), "artifacts"),
        (twice, "artifacts"),
        (format!("[{}]", one("a", "\"24\"", &hex)), "bytes"),
    ];
    for sha256 in [
        s(&hex[1..]),
        format!("{hex}0"),
        format!("g{}", &hex[1..]),
        format!("sha256:{hex}"),
    ] {
        cases.push((format!("[{}]", one("a", "24", &sha256)), "sha256"));
    }
    for (reports, field) in cases {
        wrong::<SessionReply>(
            &format!(r#"{{"outcome":"done","state":"stopped","artifacts":{reports}}}"#),
            field,
        );
        wrong::<Invoked>(
            &format!(r#"{{"outcome":"done","values":{{}},"artifacts":{reports}}}"#),
            field,
        );
        wrong::<Finished>(
            &format!(r#"{{"outcome":"done","outputs":{{}},"artifacts":{reports}}}"#),
            field,
        );
    }
    wrong::<Run>(
        r#"{"command":"a@1","args":{},"roles":{},"deadline_ms":1,"artifact_dir":7}"#,
        "artifact_dir",
    );
}

/// The arguments that are neither a value nor a marker. Catches a marker that names nothing, and a
/// value taken beside a marker in either order.
#[test]
fn an_argument_is_a_value_or_a_marker_and_nothing_between() {
    for (slot, field) in [
        ("7", "args"),
        (r#"{"secret":7}"#, "secret"),
        (r#"{"secret":""}"#, "secret"),
        (r#"{"secret":"no name"}"#, "secret"),
        (r#"{"secret":"a","sensitive":"b.c"}"#, "secret"),
        (r#"{"value":"1","unit":"V","secret":"a"}"#, "secret"),
        (r#"{"sensitive":null}"#, "sensitive"),
        (r#"{"sensitive":"bus"}"#, "sensitive"),
        (r#"{"sensitive":"bus.a.b"}"#, "sensitive"),
        (r#"{"sensitive":".seed"}"#, "sensitive"),
        (r#"{"as":"text","sensitive":"bus.seed"}"#, "sensitive"),
        (r#"{"sensitive":"bus.seed","value":"1"}"#, "sensitive"),
    ] {
        wrong::<Invoke>(&argument(slot), field);
    }
    assert_eq!(
        again::<Invoke>(&raw(&argument(r#"{"secret":"a","secret":"b"}"#))),
        Err(WireError::DuplicateKey { key: s("secret") })
    );
}

/// What this version does not write: an id, an event number or a digest it would not read back, a
/// reply with an empty `values`, a known state held as unknown. A reply received with an empty
/// `values` says so. Catches a body written that its reader refuses.
#[test]
fn a_body_that_would_not_be_read_back_is_not_written() {
    fn written(body: &impl Body) -> Result<String, WireError> {
        body.encode().map(|text| text.get().to_owned())
    }
    let wrong = |field| Err(WireError::WrongType { field });
    for id in [String::new(), "r".repeat(SESSION_ID_MAX + 1)] {
        let stop = SessionStop {
            device: s("d1"),
            call: s("c1"),
            session_id: id.clone(),
            deadline_ms: 1,
        };
        assert_eq!(written(&stop), wrong("session_id"));
        let plan = SafePlan {
            device: s("d1"),
            revision: 1,
            plan: vec![SafePlanEntry {
                endpoint: s("e1"),
                channel: s("1"),
                target: s("profile"),
                delay_ms: 0,
                grace_ms: 0,
                session_id: Some(id),
            }],
        };
        assert_eq!(written(&plan), wrong("session_id"));
    }
    let event = SessionEvent {
        device: s("d1"),
        session_id: s("r1"),
        seq: 0,
        state: Known::Known(SessionState::Finished),
        t: TimeInterval {
            earliest: None,
            latest: Nanos(1),
        },
        clock: Known::Known(ClockName::Adapter),
        detail: None,
    };
    assert_eq!(written(&event), wrong("seq"));
    let reply = SessionReply {
        outcome: Known::Known(Outcome::Done),
        state: Known::Known(SessionState::Stopped),
        values: None,
        artifacts: None,
    };
    let report = |sha256: String| ArtifactReport {
        name: s("trace"),
        bytes: 1,
        sha256,
    };
    let upper = SessionReply {
        artifacts: Some(vec![report("A".repeat(64))]),
        ..reply.clone()
    };
    assert_eq!(written(&upper), wrong("sha256"));
    let twice = SessionReply {
        artifacts: Some(vec![report("a".repeat(64)), report("b".repeat(64))]),
        ..reply.clone()
    };
    assert_eq!(written(&twice), wrong("artifacts"));
    let empty = SessionReply {
        values: Some(Vec::new()),
        ..reply.clone()
    };
    assert!(matches!(
        written(&empty),
        Err(WireError::Unencodable { .. })
    ));
    let received =
        SessionReply::decode(&raw(r#"{"outcome":"done","state":"stopped","values":{}}"#));
    assert_eq!(received.map(|read| read.value), Ok(empty));
    let held = SessionReply {
        state: Known::Unrecognized(s("stopped")),
        ..reply
    };
    assert!(matches!(written(&held), Err(WireError::Unencodable { .. })));
}
