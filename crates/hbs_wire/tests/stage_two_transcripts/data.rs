//! The stage-2 reference files as data, and a reading of their lines as generic JSON. Generic
//! JSON is a reading aid of the tests, not the codec under test: it checks the hand-written
//! bytes independently of the codec (as `crate::support` does for stage 1).

use crate::support::{File, keys, lines, object, parse, text};
use hbs_record::fixtures::{
    TEXT_RUN_DEMO_FAN, TEXT_RUN_PAIR, TEXT_RUN_S1_BOOT, TEXT_RUN_S2_FLASH, TEXT_RUN_S3_CYCLE,
    TEXT_RUN_STREAM_FAULTS, TEXT_RUN_SUITE,
};
use hbs_wire::device::{Direction, MessageKind, Method};
use serde_json::Value;

pub const HEADER: &str = "hbs-transcript 1 bundle B";
pub const HEADER_VARIANTS: &str = "hbs-lines 1 bundle B";

// Every file is read by `include_str!` with its path as one literal, outside any macro body, so
// the gate's scan names the files this crate compiles in (`tools/README.md`, "Compile-time
// reads").
const S1_BOOT: &str = include_str!("../../../../fixtures/s2/transcripts/s1_boot.transcript");
const S2_FLASH: &str = include_str!("../../../../fixtures/s2/transcripts/s2_flash.transcript");
const S3_CYCLE: &str = include_str!("../../../../fixtures/s2/transcripts/s3_cycle.transcript");
const SUITE: &str = include_str!("../../../../fixtures/s2/transcripts/suite.transcript");
const STREAM_FAULTS: &str =
    include_str!("../../../../fixtures/s2/transcripts/stream_faults.transcript");
const PAIR: &str = include_str!("../../../../fixtures/s2/transcripts/pair.transcript");
const SIM_STREAMS: &str =
    include_str!("../../../../fixtures/s2/transcripts/sim_streams.transcript");
const DEMO_FAN: &str = include_str!("../../../../fixtures/s2/demo/transcripts/demo_fan.transcript");
const VARIANTS: &str = include_str!("../../../../fixtures/s2/transcripts/variants.lines");

/// The type-set digest (`hbs_files::registry_digest`) of the five std type files a run on
/// `ecu_a` gives the simulator (`hbs_cli.md` 20.8, A11: one file per type a role of the profile
/// uses). Hashed text, lines sorted by bytes, each with LF (`hbs_wire.md` 20.3):
/// `type can@1 <can>`, `type console@1 <console>`, `type debugger@1 <debugger>`,
/// `type relay@1 <relay>`, `type supply@1 <supply>` with the digests of
/// `fixtures/s2/digests/std.txt`.
pub const TYPES_ECU_A: &str = "701a1e6faff6ae19f43c9b60370e603b9fcfeef375797546f6bcb05dea832a47";
/// The same for a run on `rig_a` (demo project): `type demo.fan@1 <fan>`, `type supply@1
/// <supply>` with the digests of `demo.txt` and `std.txt`.
pub const TYPES_RIG_A: &str = "16e4ce58ba6e3048d77c794dde35707902d2d750ea1dfe8cd34d6764576541cf";

/// The type file digests each hashed text above names, in the order of its lines.
pub const TYPE_FILES_ECU_A: [(&str, &str); 5] = [
    (
        "can@1",
        "sha256:b018203fc994b3510f395db05c1da7060b2c09219e6c3d50e834be0741d95345",
    ),
    (
        "console@1",
        "sha256:8c4788717b07bcda3b3705a581f2376938a3a637f119635016414e19e64c1931",
    ),
    (
        "debugger@1",
        "sha256:bc5426d7dd8b5c96f12225cb8e0bd6e9ac4861c01a81dc27381c59c1247eb0df",
    ),
    (
        "relay@1",
        "sha256:eed369b81a8d1b210115a3fb7a1178d867195c8fa9fb177c58d3a37314c8d8be",
    ),
    (
        "supply@1",
        "sha256:a77b8fb48b1ce8d19192f882ed3c31e173c2c966b6bc367b5921f9559f1cf2cb",
    ),
];
pub const TYPE_FILES_RIG_A: [(&str, &str); 2] = [
    (
        "demo.fan@1",
        "sha256:c952313b7dd84449afa374ab05d74245d3c0bb9c3ef84d504613ade544d683da",
    ),
    (
        "supply@1",
        "sha256:a77b8fb48b1ce8d19192f882ed3c31e173c2c966b6bc367b5921f9559f1cf2cb",
    ),
];

/// Who writes the lines of a session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// `hbs.exe` writes the `> ` lines and the real simulator the `< ` lines.
    Simulator,
    /// `hbs.exe` writes the `> ` lines and the replay peer, placed as `hbs-sim.exe`, the `< `
    /// lines (`stream_faults`).
    Replay,
    /// A test of `hbs_simhost` writes the `> ` lines one by one and the real simulator answers
    /// (`sim_streams`).
    Driven,
}

pub struct Session {
    pub file: File,
    pub side: Side,
    /// The type-set digest both sides cite in `initialize`.
    pub manifest: &'static str,
    /// The roles the session opens, in open order.
    pub roles: &'static [&'static str],
    /// The reference record of the same scenario.
    pub record: Option<&'static str>,
}

/// The eight sessions with their line counts (`hbs_wire.md` 20.1). Each name is the stem of the
/// file its text was read from.
pub fn sessions() -> Vec<Session> {
    use Side::{Driven, Replay, Simulator};
    const FULL: &[&str] = &["main", "ign", "uart", "bus"];
    vec![
        made(
            "s1_boot",
            S1_BOOT,
            75,
            Simulator,
            &["main", "ign", "uart"],
            Some(TEXT_RUN_S1_BOOT),
        ),
        made(
            "s2_flash",
            S2_FLASH,
            63,
            Simulator,
            &["main", "probe"],
            Some(TEXT_RUN_S2_FLASH),
        ),
        made(
            "s3_cycle",
            S3_CYCLE,
            95,
            Simulator,
            &["main", "bus"],
            Some(TEXT_RUN_S3_CYCLE),
        ),
        made("suite", SUITE, 161, Simulator, FULL, Some(TEXT_RUN_SUITE)),
        made(
            "stream_faults",
            STREAM_FAULTS,
            72,
            Replay,
            FULL,
            Some(TEXT_RUN_STREAM_FAULTS),
        ),
        made(
            "pair",
            PAIR,
            41,
            Simulator,
            &["main", "ign"],
            Some(TEXT_RUN_PAIR),
        ),
        made("sim_streams", SIM_STREAMS, 49, Driven, FULL, None),
        made(
            "demo_fan",
            DEMO_FAN,
            67,
            Simulator,
            &["main", "cooler"],
            Some(TEXT_RUN_DEMO_FAN),
        ),
    ]
}

/// One session of the table. The demo project's run gives the simulator the type set of
/// `rig_a`; every other session is a run on `ecu_a` of the example project (or, for
/// `sim_streams`, the simulator started with that run's inputs).
fn made(
    name: &'static str,
    text: &'static str,
    lines: usize,
    side: Side,
    roles: &'static [&'static str],
    record: Option<&'static str>,
) -> Session {
    Session {
        file: File { name, text, lines },
        side,
        manifest: if name == "demo_fan" {
            TYPES_RIG_A
        } else {
            TYPES_ECU_A
        },
        roles,
        record,
    }
}

pub fn session(name: &str) -> Session {
    match sessions().into_iter().find(|s| s.file.name == name) {
        Some(session) => session,
        None => panic!("no stage-2 transcript {name}"),
    }
}

pub fn variants() -> File {
    File {
        name: "variants_b",
        text: VARIANTS,
        lines: 41,
    }
}

/// One message line.
#[derive(Clone, Debug)]
pub enum Msg {
    Request {
        id: String,
        method: String,
        params: Value,
    },
    /// A reply: `result` or `error` with the envelope.
    Reply {
        id: String,
        body: Value,
    },
    Note {
        method: String,
        params: Value,
    },
}

pub struct Line {
    pub context: String,
    /// The line's number in its file (the format line is 1).
    pub number: usize,
    /// A `> ` line: written by the host (or by the test that drives the simulator).
    pub down: bool,
    pub msg: Msg,
}

/// The lines after the format line. Checks the prefix, the envelope in the order `hbs_rpc`
/// writes it (its keys sorted by byte value), and the side: a request and a host notification
/// (`device.credit`) are `> ` lines, a reply and an adapter notification (`device.event`,
/// `log`) are `< ` lines (`hbs_wire.md` 17.1, `hbs_testkit.md` 6.2).
pub fn read(file: &File, header: &str) -> Vec<Line> {
    let all = lines(file);
    assert_eq!(all[0], header, "{}: format line", file.name);
    all.iter()
        .enumerate()
        .skip(1)
        .map(|(index, line)| line_at(file.name, index + 1, line))
        .collect()
}

fn line_at(name: &str, number: usize, line: &str) -> Line {
    let context = format!("{name} line {number}");
    let (down, json) = if let Some(json) = line.strip_prefix("> ") {
        (true, json)
    } else if let Some(json) = line.strip_prefix("< ") {
        (false, json)
    } else {
        panic!("{context}: neither a `> ` nor a `< ` line: {line}");
    };
    let value = parse(&context, json);
    let map = object(&context, &value);
    assert_eq!(map["jsonrpc"], "2.0", "{context}");
    let envelope = keys(map);
    let msg = if envelope == ["id", "jsonrpc", "method", "params"] {
        Msg::Request {
            id: text(&context, &map["id"]).to_owned(),
            method: text(&context, &map["method"]).to_owned(),
            params: map["params"].clone(),
        }
    } else if envelope == ["jsonrpc", "method", "params"] {
        Msg::Note {
            method: text(&context, &map["method"]).to_owned(),
            params: map["params"].clone(),
        }
    } else if envelope == ["id", "jsonrpc", "result"] || envelope == ["error", "id", "jsonrpc"] {
        Msg::Reply {
            id: text(&context, &map["id"]).to_owned(),
            body: value.clone(),
        }
    } else {
        panic!("{context}: envelope {envelope:?}");
    };
    match &msg {
        Msg::Request { method, .. } => {
            assert!(down, "{context}: a request on a `< ` line");
            let Some(known) = Method::parse(method) else {
                panic!("{context}: method {method}");
            };
            assert_eq!(known.kind(), MessageKind::Request, "{context}: {method}");
            assert_eq!(known.direction(), Direction::HostToAdapter, "{context}");
        }
        Msg::Note { method, .. } => {
            let Some(known) = Method::parse(method) else {
                panic!("{context}: method {method}");
            };
            assert_eq!(
                known.kind(),
                MessageKind::Notification,
                "{context}: {method}"
            );
            let host = known.direction() == Direction::HostToAdapter;
            assert_eq!(host, down, "{context}: {method} on the wrong side");
        }
        Msg::Reply { .. } => assert!(!down, "{context}: a reply on a `> ` line"),
    }
    Line {
        context,
        number,
        down,
        msg,
    }
}

/// One request of a session, what the adapter wrote before its reply, and its reply.
pub struct Exchange {
    pub context: String,
    pub method: String,
    pub params: Value,
    /// The adapter's notifications written after the request and before its reply, in order
    /// (method, params).
    pub before: Vec<(String, Value)>,
    /// The host's notifications written after the request and before its reply.
    pub credits: Vec<Value>,
    pub reply: Option<Value>,
}

impl Exchange {
    pub fn result(&self) -> &Value {
        match self.reply.as_ref().and_then(|reply| reply.get("result")) {
            Some(result) => result,
            None => panic!("{}: no result: {:?}", self.context, self.reply),
        }
    }

    pub fn error(&self) -> Option<&Value> {
        self.reply.as_ref().and_then(|reply| reply.get("error"))
    }

    /// The `device.event` params among `before`.
    pub fn events(&self) -> Vec<&Value> {
        self.before
            .iter()
            .filter(|(method, _)| method == "device.event")
            .map(|(_, params)| params)
            .collect()
    }
}

/// The exchanges of a session in order. Checks the session rules of `hbs_wire.md` 20.2:
/// request ids `rpc:1`, `rpc:2`, ... in order; one exchange outstanding (a request only after
/// the reply of the one before); one reply per request with its id; between a request and its
/// reply only notifications; an adapter notification only while a request is outstanding.
/// Only the last request of a session may lack its reply.
pub fn exchanges(session: &Session) -> Vec<Exchange> {
    let mut all: Vec<Exchange> = Vec::new();
    for line in read(&session.file, HEADER) {
        let c = &line.context;
        let open = all.last().is_some_and(|x| x.reply.is_none());
        match line.msg {
            Msg::Request { id, method, params } => {
                assert!(!open, "{c}: a request while one is outstanding");
                assert_eq!(id, format!("rpc:{}", all.len() + 1), "{c}: request id");
                all.push(Exchange {
                    context: c.clone(),
                    method,
                    params,
                    before: Vec::new(),
                    credits: Vec::new(),
                    reply: None,
                });
            }
            Msg::Reply { id, body } => {
                assert!(open, "{c}: a reply without an outstanding request");
                let n = all.len();
                let Some(last) = all.last_mut() else {
                    panic!("{c}: a reply before the first request");
                };
                assert_eq!(id, format!("rpc:{n}"), "{c}: reply id");
                last.reply = Some(body);
            }
            Msg::Note { method, params } => {
                let Some(last) = all.last_mut() else {
                    panic!("{c}: a notification before the first request");
                };
                if line.down {
                    if last.reply.is_none() {
                        last.credits.push(params);
                    }
                } else {
                    assert!(
                        last.reply.is_none(),
                        "{c}: an adapter notification with no request outstanding"
                    );
                    last.before.push((method, params));
                }
            }
        }
    }
    let unanswered = all.iter().filter(|x| x.reply.is_none()).count();
    assert!(
        unanswered <= 1,
        "{}: requests without a reply",
        session.file.name
    );
    all
}
