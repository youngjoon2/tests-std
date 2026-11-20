//! The reference transcripts as data: their texts, their lines, and the request and reply of
//! each exchange as generic JSON. Generic JSON here is a reading aid of the tests, not the
//! codec under test: it checks the hand-written bytes independently of the codec.

use serde_json::value::RawValue;
use serde_json::{Map, Value};

/// One JSON text as the raw value a body is decoded from.
pub fn raw(text: &str) -> Box<RawValue> {
    match RawValue::from_string(text.to_owned()) {
        Ok(raw) => raw,
        Err(error) => panic!("{text}: not JSON: {error}"),
    }
}

/// `text` as a JSON string, escaped by `serde_json` (not by the codec under test): the value
/// of an argument (`hbs_wire.md` 3).
pub fn json_string(text: &str) -> hbs_wire::RawJson {
    match serde_json::to_string(text) {
        Ok(json) => hbs_wire::RawJson::new(raw(&json)),
        Err(error) => panic!("{text:?}: {error}"),
    }
}

pub const HEADER_TRANSCRIPT: &str = "hbs-transcript 1 bundle A";
pub const HEADER_VARIANTS: &str = "hbs-lines 1 bundle A";

pub struct File {
    pub name: &'static str,
    pub text: &'static str,
    /// Lines of the file, the format line included.
    pub lines: usize,
}

// Every file is read by `include_str!` with its path as one literal, outside any macro body, so
// the gate's scan names the files this crate compiles in (`tools/README.md`, "Compile-time
// reads"): a change to one of them selects `hbs_wire` as their reader.
const PASS: &str = include_str!("../../../../fixtures/s1/transcripts/pass.transcript");
const FAIL_CURRENT: &str =
    include_str!("../../../../fixtures/s1/transcripts/fail_current.transcript");
const FAIL_TEARDOWN: &str =
    include_str!("../../../../fixtures/s1/transcripts/fail_teardown.transcript");
const FOREIGN_SETPOINT: &str =
    include_str!("../../../../fixtures/s1/transcripts/foreign_setpoint.transcript");
const NO_VERDICT: &str = include_str!("../../../../fixtures/s1/transcripts/no_verdict.transcript");
const SIM_FAULTS: &str = include_str!("../../../../fixtures/s1/transcripts/sim_faults.transcript");
const PEER_FAULTS: &str =
    include_str!("../../../../fixtures/s1/transcripts/peer_faults.transcript");
const SIM_LOST: &str = include_str!("../../../../fixtures/s1/transcripts/sim_lost.transcript");
const VARIANTS: &str = include_str!("../../../../fixtures/s1/transcripts/variants.lines");

/// The eight reference sessions with their line counts (`hbs_wire.md` 9.1). Each name is the
/// stem of the file its text was read from.
pub fn transcripts() -> Vec<File> {
    [
        ("pass", PASS, 77),
        ("fail_current", FAIL_CURRENT, 87),
        ("fail_teardown", FAIL_TEARDOWN, 87),
        ("foreign_setpoint", FOREIGN_SETPOINT, 21),
        ("no_verdict", NO_VERDICT, 25),
        ("sim_faults", SIM_FAULTS, 21),
        ("peer_faults", PEER_FAULTS, 39),
        ("sim_lost", SIM_LOST, 15),
    ]
    .into_iter()
    .map(|(name, text, lines)| File { name, text, lines })
    .collect()
}

pub fn transcript(name: &str) -> File {
    match transcripts().into_iter().find(|file| file.name == name) {
        Some(file) => file,
        None => panic!("no reference transcript {name}"),
    }
}

pub fn variants() -> File {
    File {
        name: "variants",
        text: VARIANTS,
        lines: 29,
    }
}

/// The lines of a file without their LF. Panics unless every line ends with LF.
pub fn lines(file: &File) -> Vec<&'static str> {
    let Some(body) = file.text.strip_suffix('\n') else {
        panic!("{}: the last line has no LF", file.name);
    };
    body.split('\n').collect()
}

pub fn parse(context: &str, text: &str) -> Value {
    match serde_json::from_str::<Value>(text) {
        Ok(value) => value,
        Err(error) => panic!("{context}: not JSON: {error}: {text}"),
    }
}

pub fn object<'a>(context: &str, value: &'a Value) -> &'a Map<String, Value> {
    match value.as_object() {
        Some(map) => map,
        None => panic!("{context}: not an object: {value}"),
    }
}

pub fn keys(map: &Map<String, Value>) -> Vec<&str> {
    map.keys().map(String::as_str).collect()
}

pub fn text<'a>(context: &str, value: &'a Value) -> &'a str {
    match value.as_str() {
        Some(text) => text,
        None => panic!("{context}: not a string: {value}"),
    }
}

pub fn number(context: &str, value: &Value) -> u64 {
    match value.as_u64() {
        Some(number) => number,
        None => panic!("{context}: not an unsigned integer: {value}"),
    }
}

/// One message line of a transcript or of `variants.lines`.
pub enum Line {
    Request {
        id: String,
        method: String,
        params: Value,
    },
    Reply {
        id: String,
        /// The whole reply object: `result` or `error` with the envelope.
        body: Value,
    },
    Exit(u8),
}

/// Reads one line after the format line. Checks the envelope: the prefix, the members of the
/// envelope in the order `hbs_rpc` writes them (its keys sorted by byte value), `jsonrpc`.
pub fn message(context: &str, line: &str) -> Line {
    if let Some(code) = line.strip_prefix("! exit ") {
        return match code.parse::<u8>() {
            Ok(number) if number.to_string() == code => Line::Exit(number),
            _ => panic!("{context}: not an exit code: {line}"),
        };
    }
    if let Some(json) = line.strip_prefix("> ") {
        let value = parse(context, json);
        let map = object(context, &value);
        assert_eq!(
            keys(map),
            ["id", "jsonrpc", "method", "params"],
            "{context}: request envelope"
        );
        assert_eq!(map["jsonrpc"], "2.0", "{context}");
        return Line::Request {
            id: text(context, &map["id"]).to_owned(),
            method: text(context, &map["method"]).to_owned(),
            params: map["params"].clone(),
        };
    }
    if let Some(json) = line.strip_prefix("< ") {
        let value = parse(context, json);
        let map = object(context, &value);
        let envelope = keys(map);
        assert!(
            envelope == ["id", "jsonrpc", "result"] || envelope == ["error", "id", "jsonrpc"],
            "{context}: reply envelope {envelope:?}"
        );
        assert_eq!(map["jsonrpc"], "2.0", "{context}");
        return Line::Reply {
            id: text(context, &map["id"]).to_owned(),
            body: value.clone(),
        };
    }
    panic!("{context}: neither a request, a reply nor an exit line: {line}");
}

/// One request of a session with its reply (`None` when the session ends before the reply).
pub struct Exchange {
    pub context: String,
    pub method: String,
    pub params: Value,
    pub reply: Option<Value>,
}

impl Exchange {
    pub fn result(&self) -> &Value {
        match self.reply.as_ref().and_then(|reply| reply.get("result")) {
            Some(result) => result,
            None => panic!("{}: no result: {:?}", self.context, self.reply),
        }
    }

    pub fn error(&self) -> &Value {
        match self.reply.as_ref().and_then(|reply| reply.get("error")) {
            Some(error) => error,
            None => panic!("{}: no error: {:?}", self.context, self.reply),
        }
    }
}

/// The exchanges of a session in order, and the exit code of its last line if it has one.
/// Checks the session rules of `hbs_wire.md` 9.1: request ids `rpc:1`, `rpc:2`, ... in
/// order, one reply per request with the request's id, an exit line only as the last line
/// and right after a request.
pub fn session(file: &File) -> (Vec<Exchange>, Option<u8>) {
    let all = lines(file);
    assert_eq!(all[0], HEADER_TRANSCRIPT, "{}: format line", file.name);
    let mut exchanges: Vec<Exchange> = Vec::new();
    let mut exit = None;
    for (index, line) in all.iter().enumerate().skip(1) {
        let context = format!("{} line {}", file.name, index + 1);
        assert!(exit.is_none(), "{context}: a line after the exit line");
        match message(&context, line) {
            Line::Request { id, method, params } => {
                if let Some(last) = exchanges.last() {
                    assert!(
                        last.reply.is_some(),
                        "{context}: the request before has no reply"
                    );
                }
                assert_eq!(
                    id,
                    format!("rpc:{}", exchanges.len() + 1),
                    "{context}: request id"
                );
                exchanges.push(Exchange {
                    context,
                    method,
                    params,
                    reply: None,
                });
            }
            Line::Reply { id, body } => {
                let open = exchanges.len();
                let Some(last) = exchanges.last_mut() else {
                    panic!("{context}: a reply before the first request");
                };
                assert!(last.reply.is_none(), "{context}: a second reply");
                assert_eq!(id, format!("rpc:{open}"), "{context}: reply id");
                last.reply = Some(body);
            }
            Line::Exit(code) => {
                let Some(last) = exchanges.last() else {
                    panic!("{context}: an exit line before the first request");
                };
                assert!(
                    last.reply.is_none(),
                    "{context}: an exit line after a reply"
                );
                exit = Some(code);
            }
        }
    }
    if exit.is_none()
        && let Some(last) = exchanges.last()
    {
        assert!(
            last.reply.is_some(),
            "{}: the last request has no reply",
            file.name
        );
    }
    (exchanges, exit)
}
