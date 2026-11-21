//! The nine stage-1 scenarios re-issued under the stage-2 loader and the stage-2 std pack
//! (package S2-C3 row j3, `hbs_record.md` 16.6, `hbs_wire.md` 21): the records
//! `fixtures/s2/runs/a_<id>.run.jsonl` and the sessions `fixtures/s2/transcripts/a_<id>.transcript`
//! held against the stage-1 references they re-issue, line by line, and the digest file
//! `fixtures/s2/digests/runs.txt` held against every record and session that cites it. Generic
//! JSON reads the files: a reading aid of the tests, not the codec under test (as in
//! `crate::support`). The expected line is built from the stage-1 line with `serde_json`, an
//! other way than the one the files were written with.
//!
//! A re-issue is its stage-1 file with exactly these changes and no other:
//!
//! - every record header cites the registry content digest of the std registry (`registry std`
//!   of `registry.txt`), the run input digest `run a_<id>` of `runs.txt`, the stage-2
//!   `supply.type.toml` (the file the type-set block `types board_a` of `runs.txt` names), and
//!   lists the packs (`std` 0.2.0 and the unread user place);
//! - `a_peer_faults` holds the engine's release of the `main.on` its first test leaves held (H2
//!   of `hbs_engine.md` 16.10: the stage-2 `supply@1` declares the pair `output`), as one record
//!   line before that test's `leave` and as one exchange after the `on` exchange;
//! - every session cites the type-set digest `types board_a` of `runs.txt` and opens `main` with
//!   the groups and ratings of the stage-2 twin;
//! - `a_sim_faults` asks for the method `fixture.no_such_method`, which no bundle uses
//!   (`hbs_wire.md` 21.1), where stage 1 asked for `device.subscribe`, which bundle B now serves
//!   (`hbs_sim.md` 21.2), and invokes the member `undeclared`, which the stage-2 `supply@1` does
//!   not declare, where stage 1 invoked `trip`, which the stage-2 type declares as an event
//!   reading.
//!
//! Each test names the slip it catches in its comment.

use crate::support::{File, parse, text, transcript};
use hbs_record::fixtures::{
    TEXT_RUN_DEMO_FAN, TEXT_RUN_DEMO_FAN_LIMIT, TEXT_RUN_FAIL_CURRENT, TEXT_RUN_FAIL_TEARDOWN,
    TEXT_RUN_FOREIGN_SETPOINT, TEXT_RUN_LIMIT_STATIC, TEXT_RUN_NO_VERDICT, TEXT_RUN_NOTHING,
    TEXT_RUN_PAIR, TEXT_RUN_PASS, TEXT_RUN_PEER_FAULTS, TEXT_RUN_S1_BOOT, TEXT_RUN_S2_FLASH,
    TEXT_RUN_S3_CYCLE, TEXT_RUN_SIM_LOST, TEXT_RUN_STREAM_FAULTS, TEXT_RUN_SUITE,
};
use hbs_record::fixtures::{
    events_fail_current, events_fail_teardown, events_foreign_setpoint, events_limit_static,
    events_no_verdict, events_nothing, events_pass, events_peer_faults, events_sim_lost,
};
use hbs_record::{Event, EventBody, PackItem, PackPlace};
use hbs_schema::UnitTable;
use hbs_wire::device::Method;
use hbs_wire::record::{decode_line, encode_line};
use serde_json::{Map, Value, json};

// Every file is read by `include_str!` with its path as one literal, outside any macro body, so
// the gate's scan names the files this crate compiles in (`tools/README.md`, "Compile-time
// reads").
const A_PASS: &str = include_str!("../../../../fixtures/s2/runs/a_pass.run.jsonl");
const A_FAIL_CURRENT: &str = include_str!("../../../../fixtures/s2/runs/a_fail_current.run.jsonl");
const A_FAIL_TEARDOWN: &str =
    include_str!("../../../../fixtures/s2/runs/a_fail_teardown.run.jsonl");
const A_LIMIT_STATIC: &str = include_str!("../../../../fixtures/s2/runs/a_limit_static.run.jsonl");
const A_FOREIGN_SETPOINT: &str =
    include_str!("../../../../fixtures/s2/runs/a_foreign_setpoint.run.jsonl");
const A_NOTHING: &str = include_str!("../../../../fixtures/s2/runs/a_nothing.run.jsonl");
const A_NO_VERDICT: &str = include_str!("../../../../fixtures/s2/runs/a_no_verdict.run.jsonl");
const A_PEER_FAULTS: &str = include_str!("../../../../fixtures/s2/runs/a_peer_faults.run.jsonl");
const A_SIM_LOST: &str = include_str!("../../../../fixtures/s2/runs/a_sim_lost.run.jsonl");

const T_PASS: &str = include_str!("../../../../fixtures/s2/transcripts/a_pass.transcript");
const T_FAIL_CURRENT: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_fail_current.transcript");
const T_FAIL_TEARDOWN: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_fail_teardown.transcript");
const T_FOREIGN_SETPOINT: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_foreign_setpoint.transcript");
const T_NO_VERDICT: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_no_verdict.transcript");
const T_SIM_FAULTS: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_sim_faults.transcript");
const T_PEER_FAULTS: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_peer_faults.transcript");
const T_SIM_LOST: &str = include_str!("../../../../fixtures/s2/transcripts/a_sim_lost.transcript");

const RUNS_TXT: &str = include_str!("../../../../fixtures/s2/digests/runs.txt");
const REGISTRY_TXT: &str = include_str!("../../../../fixtures/s2/digests/registry.txt");
const S1_BOOT_SESSION: &str =
    include_str!("../../../../fixtures/s2/transcripts/s1_boot.transcript");
const DEMO_FAN_SESSION: &str =
    include_str!("../../../../fixtures/s2/demo/transcripts/demo_fan.transcript");

const FORMAT_B: &str = "hbs-transcript 1 bundle B";

/// One re-issued record and the stage-1 record it re-issues.
struct Record {
    id: &'static str,
    text: &'static str,
    stage_one: &'static str,
}

fn records() -> [Record; 9] {
    [
        ("pass", A_PASS, TEXT_RUN_PASS),
        ("fail_current", A_FAIL_CURRENT, TEXT_RUN_FAIL_CURRENT),
        ("fail_teardown", A_FAIL_TEARDOWN, TEXT_RUN_FAIL_TEARDOWN),
        ("limit_static", A_LIMIT_STATIC, TEXT_RUN_LIMIT_STATIC),
        (
            "foreign_setpoint",
            A_FOREIGN_SETPOINT,
            TEXT_RUN_FOREIGN_SETPOINT,
        ),
        ("nothing", A_NOTHING, TEXT_RUN_NOTHING),
        ("no_verdict", A_NO_VERDICT, TEXT_RUN_NO_VERDICT),
        ("peer_faults", A_PEER_FAULTS, TEXT_RUN_PEER_FAULTS),
        ("sim_lost", A_SIM_LOST, TEXT_RUN_SIM_LOST),
    ]
    .map(|(id, text, stage_one)| Record {
        id,
        text,
        stage_one,
    })
}

/// One re-issued session and the stage-1 session it re-issues.
struct Session {
    id: &'static str,
    text: &'static str,
    stage_one: File,
}

fn sessions() -> [Session; 8] {
    [
        ("pass", T_PASS),
        ("fail_current", T_FAIL_CURRENT),
        ("fail_teardown", T_FAIL_TEARDOWN),
        ("foreign_setpoint", T_FOREIGN_SETPOINT),
        ("no_verdict", T_NO_VERDICT),
        ("sim_faults", T_SIM_FAULTS),
        ("peer_faults", T_PEER_FAULTS),
        ("sim_lost", T_SIM_LOST),
    ]
    .map(|(id, text)| Session {
        id,
        text,
        stage_one: transcript(id),
    })
}

/// The lines of a file without their LF. Panics unless the file ends with one LF.
fn lines_of(name: &str, text: &'static str) -> Vec<&'static str> {
    let Some(body) = text.strip_suffix('\n') else {
        panic!("{name}: the last line has no LF");
    };
    body.split('\n').collect()
}

/// One block of a digest file with hashed texts (`hbs_files.md` 29.4): `sha256:<hex>`, two
/// spaces, the label; then the hashed lines, each after two spaces.
struct Block {
    value: String,
    label: String,
    lines: Vec<String>,
}

fn blocks(name: &str, text: &'static str) -> Vec<Block> {
    let all = lines_of(name, text);
    assert_eq!(all[0], "hbs-digests 1", "{name}: format line");
    let mut out: Vec<Block> = Vec::new();
    for line in &all[1..] {
        if let Some(hashed) = line.strip_prefix("  ") {
            let Some(last) = out.last_mut() else {
                panic!("{name}: a hashed line before the first block: {line}");
            };
            last.lines.push(hashed.to_owned());
            continue;
        }
        let Some((value, label)) = line.split_once("  ") else {
            panic!("{name}: not a block line: {line}");
        };
        let hex = value.strip_prefix("sha256:").unwrap_or("");
        assert!(
            hex.len() == 64
                && hex
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
            "{name}: not a digest: {line}"
        );
        out.push(Block {
            value: value.to_owned(),
            label: label.to_owned(),
            lines: Vec::new(),
        });
    }
    out
}

fn block<'a>(name: &str, all: &'a [Block], label: &str) -> &'a Block {
    match all.iter().find(|b| b.label == label) {
        Some(found) => found,
        None => panic!("{name}: no block `{label}`"),
    }
}

/// The value `registry.txt` gives a label.
fn registry_value(label: &str) -> String {
    block("registry.txt", &blocks("registry.txt", REGISTRY_TXT), label)
        .value
        .clone()
}

fn runs_value(label: &str) -> String {
    block("runs.txt", &blocks("runs.txt", RUNS_TXT), label)
        .value
        .clone()
}

/// The digest of the stage-2 `supply.type.toml`: the file the hashed line `type supply@1
/// <digest>` of the block `types board_a` in `runs.txt` names. The file is found by its type id,
/// never by a path: the std pack sits at a staged place until the cutover S2-CX moves the same
/// bytes to `packs/std/`, and no test writes that staged path (`fixtures/README.md`, addition
/// 1), so the move changes no line of this test. The digest is bound to the bytes elsewhere: the
/// block's value is the SHA-256 of its text (`hbs_cli/tests/run_digests`), every re-issued
/// session cites that value (below), and `hbs_simhost/tests/reissues` computes it from the bytes
/// of the stage-2 type file.
fn std_supply() -> String {
    let all = blocks("runs.txt", RUNS_TXT);
    let named: Vec<&str> = block("runs.txt", &all, "types board_a")
        .lines
        .iter()
        .filter_map(|line| line.strip_prefix("type supply@1 "))
        .collect();
    match named.as_slice() {
        [digest] => (*digest).to_owned(),
        other => panic!("runs.txt: types board_a: not one supply@1 line: {other:?}"),
    }
}

/// The type file digests the stage-1 record of a scenario names (the stage-1 `supply.type.toml`).
fn stage_one_types(id: &str, stage_one: &str) -> Vec<String> {
    let context = format!("{id} stage-1 header");
    type_inputs(&context, &parse(&context, stage_one))
}

/// The hex digits of the type-set digest the re-issued sessions cite.
fn types_board_a() -> String {
    let value = runs_value("types board_a");
    match value.strip_prefix("sha256:") {
        Some(hex) => hex.to_owned(),
        None => panic!("runs.txt: types board_a: {value}"),
    }
}

/// `serde_json` writes a parsed line back to the same bytes (keys in their order, no space):
/// the expected lines below are built through it.
fn written(context: &str, value: &Value) -> String {
    match serde_json::to_string(value) {
        Ok(line) => line,
        Err(error) => panic!("{context}: {error}"),
    }
}

fn object_mut<'a>(context: &str, value: &'a mut Value) -> &'a mut Map<String, Value> {
    match value.as_object_mut() {
        Some(map) => map,
        None => panic!("{context}: not an object"),
    }
}

/// The stage-1 header with the members the stage-2 loading changes (`hbs_cli.md` 20.8).
fn expected_header(id: &str, stage_one: &str) -> String {
    let context = format!("a_{id} header");
    let mut value = parse(&context, stage_one);
    assert_eq!(
        written(&context, &value),
        stage_one,
        "{context}: stage-1 bytes"
    );
    let map = object_mut(&context, &mut value);
    map.insert(
        "registry".to_owned(),
        Value::from(registry_value("registry std")),
    );
    map.insert(
        "input_digest".to_owned(),
        Value::from(runs_value(&format!("run a_{id}"))),
    );
    let Some(inputs) = map.get_mut("inputs").and_then(Value::as_array_mut) else {
        panic!("{context}: no inputs");
    };
    let mut types = 0;
    for input in inputs.iter_mut() {
        if input["kind"] == "type" {
            types += 1;
            object_mut(&context, input).insert("in".to_owned(), Value::from(std_supply()));
        }
    }
    assert_eq!(types, 1, "{context}: one type file (`supply@1`)");
    let packs = json!([
        {"id": "std", "version": "0.2.0", "digest": registry_value("pack std 0.2.0"),
         "state": "product_unverified"},
        {"place": "user", "state": "not_read"}
    ]);
    let mut out = Map::new();
    for (key, member) in std::mem::take(map) {
        if key == "source" {
            out.insert("packs".to_owned(), packs.clone());
        }
        out.insert(key, member);
    }
    written(&context, &Value::Object(out))
}

/// The record line number `n` of a line, by reading its JSON.
fn line_n(context: &str, line: &str) -> u64 {
    match parse(context, line)["n"].as_u64() {
        Some(n) => n,
        None => panic!("{context}: no n"),
    }
}

// Slips: a header member not changed (still the stage-1 type-set digest as `registry`, the
// stage-1 supply file, the stage-1 run input digest), a `types board_a` block that names the
// stage-1 supply file (the header would then keep it unseen), a wrong pack list or a pack list
// in the wrong place, a body line changed or dropped by the re-issue, a line number not shifted.
#[test]
fn every_record_is_its_stage_one_record_with_the_stage_two_header() {
    let stage_two = std_supply();
    for record in records() {
        let name = format!("a_{}.run.jsonl", record.id);
        let lines = lines_of(&name, record.text);
        let stage_one = lines_of(record.id, record.stage_one);
        let old = stage_one_types(record.id, stage_one[0]);
        assert_eq!(old.len(), 1, "{name}: one stage-1 type file");
        assert_ne!(old[0], stage_two, "{name}: the stage-1 supply file");
        assert_eq!(
            lines[0],
            expected_header(record.id, stage_one[0]),
            "{name}: header"
        );
        if record.id == "peer_faults" {
            // The release is line n 6; every later stage-1 line moves one down.
            assert_eq!(lines.len(), stage_one.len() + 1, "{name}: lines");
            for (index, old) in stage_one.iter().enumerate().skip(1) {
                let context = format!("{name} from stage-1 line {}", index + 1);
                let n = line_n(&context, old);
                if n < 6 {
                    assert_eq!(lines[index], *old, "{context}");
                    continue;
                }
                let mut value = parse(&context, old);
                object_mut(&context, &mut value).insert("n".to_owned(), Value::from(n + 1));
                assert_eq!(lines[index + 1], written(&context, &value), "{context}");
            }
        } else {
            assert_eq!(lines.len(), stage_one.len(), "{name}: lines");
            assert_eq!(lines[1..], stage_one[1..], "{name}: body");
        }
    }
}

// Slips: no release (the stage-1 body kept although the stage-2 pack makes `on` and `off` a
// pair), a release after the `leave` or before the `on`, a release that names another step
// than its test, another verb than the role's safe action, or no `release` member.
#[test]
fn a_peer_faults_releases_the_on_its_first_test_leaves_held_before_the_leave() {
    let lines = lines_of("a_peer_faults.run.jsonl", A_PEER_FAULTS);
    let context = "a_peer_faults.run.jsonl";
    let enter = parse(context, lines[2]);
    assert_eq!(enter["k"], "enter", "{context}: line 3");
    assert_eq!(
        enter["step"]["path"],
        json!(["file", "test:1"]),
        "{context}"
    );
    let on = parse(context, lines[5]);
    assert_eq!(on["verb"], "main.on", "{context}: line 6");
    assert_eq!(on["outcome"], "done", "{context}");
    let release = json!({
        "k": "action", "n": 6, "step": enter["step"].clone(), "verb": "main.off",
        "t": [0, 0], "clock": "virtual", "outcome": "done", "release": "engine",
        "source": "simulated"
    });
    assert_eq!(lines[6], written(context, &release), "{context}: line 7");
    let leave = parse(context, lines[7]);
    assert_eq!(leave["k"], "leave", "{context}: line 8");
    assert_eq!(leave["step"], enter["step"], "{context}");
    assert_eq!(leave["flow"], "ran_to_end", "{context}");
    // The only engine release of all nine records.
    let releases: usize = records()
        .iter()
        .map(|r| r.text.matches(r#""release":"engine""#).count())
        .sum();
    assert_eq!(releases, 1);
}

/// The endpoint of `main` as the stage-2 simulator opens it (`hbs_sim.md` 21.2, `hbs_wire.md`
/// 20.2): the twin's groups and ratings of the stage-2 `supply.type.toml`.
fn stage_two_main() -> Value {
    json!({"id": "twin", "type": "supply@1",
        "groups": ["protection", "watchdog", "remote_sense"], "channels": ["1"],
        "ratings": {"items": [{"kind": "voltage", "max": {"value": "30", "unit": "V"}},
                              {"kind": "current", "max": {"value": "5", "unit": "A"}}]}})
}

/// One line of a session as its prefix and its JSON (`None` for an exit line).
fn split(context: &str, line: &str) -> (&'static str, Option<Value>) {
    if line.starts_with("! exit ") {
        return ("", None);
    }
    if let Some(json) = line.strip_prefix("> ") {
        return ("> ", Some(parse(context, json)));
    }
    if let Some(json) = line.strip_prefix("< ") {
        return ("< ", Some(parse(context, json)));
    }
    panic!("{context}: not a session line: {line}");
}

/// Moves a request id `rpc:<k>` and a call id `c<k>` one up from the given ones on.
fn renumbered(context: &str, value: &mut Value, from_rpc: u64, from_call: u64) {
    let map = object_mut(context, value);
    if let Some(id) = map.get("id").and_then(Value::as_str)
        && let Some(k) = id.strip_prefix("rpc:").and_then(|k| k.parse::<u64>().ok())
        && k >= from_rpc
    {
        map.insert("id".to_owned(), Value::from(format!("rpc:{}", k + 1)));
    }
    if let Some(params) = map.get_mut("params").and_then(Value::as_object_mut)
        && let Some(call) = params.get("call").and_then(Value::as_str)
        && let Some(k) = call.strip_prefix('c').and_then(|k| k.parse::<u64>().ok())
        && k >= from_call
    {
        params.insert("call".to_owned(), Value::from(format!("c{}", k + 1)));
    }
}

/// The stage-1 session line with what the stage-2 pack and simulator change.
fn expected_line(session: &str, context: &str, old: &str, method: &mut String) -> String {
    let (prefix, value) = split(context, old);
    let Some(mut value) = value else {
        return old.to_owned();
    };
    assert_eq!(
        format!("{prefix}{}", written(context, &value)),
        old,
        "{context}: stage-1 bytes"
    );
    if prefix == "> " {
        *method = text(context, &value["method"]).to_owned();
    }
    let hex = types_board_a();
    match (prefix, method.as_str()) {
        ("> ", "initialize") => {
            value["params"]["manifest_sha256"] = Value::from(hex);
        }
        ("< ", "initialize") => {
            value["result"]["manifest_sha256"] = Value::from(hex);
        }
        ("< ", "device.open") => {
            value["result"]["endpoints"][0] = stage_two_main();
        }
        ("> ", "device.subscribe") if session == "sim_faults" => {
            value["method"] = Value::from(NO_METHOD);
        }
        ("> ", "device.invoke") if session == "sim_faults" => {
            assert_eq!(value["params"]["verb"], "trip", "{context}: stage-1 member");
            value["params"]["verb"] = Value::from(UNDECLARED);
        }
        _ => {}
    }
    if session == "peer_faults" {
        renumbered(context, &mut value, 7, 4);
    }
    format!("{prefix}{}", written(context, &value))
}

// Slips: the stage-1 format line kept, the stage-1 type-set digest kept on either side, the
// stage-1 open answer (no groups, no ratings) kept, any other line changed by the re-issue,
// the stage-1 `device.subscribe` or the stage-1 member `trip` kept in `a_sim_faults`, the
// inserted exchange of `a_peer_faults` missing or its later ids and call ids not moved.
#[test]
fn every_session_is_its_stage_one_session_with_the_stage_two_pack() {
    for session in sessions() {
        let name = format!("a_{}.transcript", session.id);
        let lines = lines_of(&name, session.text);
        let old = lines_of(session.stage_one.name, session.stage_one.text);
        assert_eq!(lines[0], FORMAT_B, "{name}: format line");
        assert_eq!(
            old[0], "hbs-transcript 1 bundle A",
            "{name}: stage-1 format line"
        );
        let inserted = if session.id == "peer_faults" { 2 } else { 0 };
        assert_eq!(lines.len(), old.len() + inserted, "{name}: lines");
        let mut method = String::new();
        let mut at = 1;
        for (index, line) in old.iter().enumerate().skip(1) {
            let context = format!("{name} from stage-1 line {}", index + 1);
            let expected = expected_line(session.id, &context, line, &mut method);
            assert_eq!(lines[at], expected, "{context}");
            at += 1;
            if session.id == "peer_faults" && line.starts_with(r#"< {"id":"rpc:6","#) {
                // The release (H2) is the next exchange: the stage-1 request of `on` and its
                // answer, as the call of the safe action `off`.
                let (_, request) = split(&context, old[index - 1]);
                let Some(mut request) = request else {
                    panic!("{context}: no request");
                };
                assert_eq!(request["params"]["verb"], "on", "{context}");
                request["id"] = Value::from("rpc:7");
                request["params"]["call"] = Value::from("c4");
                request["params"]["verb"] = Value::from("off");
                assert_eq!(lines[at], format!("> {}", written(&context, &request)));
                let (_, answer) = split(&context, line);
                let Some(mut answer) = answer else {
                    panic!("{context}: no answer");
                };
                assert_eq!(
                    answer["result"],
                    json!({"outcome": "done", "values": {}}),
                    "{context}"
                );
                answer["id"] = Value::from("rpc:7");
                assert_eq!(lines[at + 1], format!("< {}", written(&context, &answer)));
                at += 2;
            }
        }
        assert_eq!(at, lines.len(), "{name}");
    }
}

// Slips: an open answer that is not the one the stage-2 sessions of `hbs_wire.md` 20 hold for
// `main` (another group, another rating, the stage-1 empty members).
#[test]
fn every_session_opens_main_as_the_stage_two_sessions_do() {
    let stage_two = lines_of("s1_boot.transcript", S1_BOOT_SESSION);
    let open = parse("s1_boot.transcript line 5", &stage_two[4][2..]);
    assert_eq!(open["result"]["endpoints"][0], stage_two_main());
    for session in sessions() {
        let name = format!("a_{}.transcript", session.id);
        let lines = lines_of(&name, session.text);
        assert!(lines[3].contains(r#""method":"device.open""#), "{name}");
        let answer = parse(&name, &lines[4][2..]);
        assert_eq!(
            answer["result"]["endpoints"][0], open["result"]["endpoints"][0],
            "{name}"
        );
    }
}

/// The method `a_sim_faults` asks for in place of a method outside the bundles: the one name
/// `hbs_wire.md` 21.1 reserves, which no bundle uses (not a name a later bundle plans, such as
/// bundle C's `device.kick`).
const NO_METHOD: &str = "fixture.no_such_method";

/// The member `a_sim_faults` invokes in place of a member the type does not declare.
const UNDECLARED: &str = "undeclared";

/// The names the stage-2 `supply@1` declares (`hbs_catalog.md` 17.2, the std table): its verbs,
/// readings, event readings, groups and stream, written out by hand. `trip` is the event
/// reading of the group `protection`.
const STAGE_TWO_SUPPLY_NAMES: [&str; 19] = [
    "set",
    "on",
    "off",
    "voltage",
    "current",
    "setpoint",
    "output",
    "protection",
    "set_ovp",
    "set_ocp",
    "clear_trip",
    "trip",
    "watchdog",
    "arm",
    "kick",
    "remote_sense",
    "sense",
    "ramp",
    "telemetry",
];

// Slips: the stage-1 bundle-B method kept (bundle B is served in stage 2, so its answer would
// be `rejected` with a detail that is no contract), a method the codec knows, a name a later
// bundle plans (bundle C's `device.kick`: the reference would turn false when bundle C is
// served), an error that is not `unsupported` or carries a detail.
#[test]
fn a_sim_faults_asks_for_a_method_outside_bundles_a_and_b() {
    assert!(Method::parse("device.subscribe").is_some());
    assert!(Method::parse(NO_METHOD).is_none());
    for planned in ["device.cancel", "device.kick", "device.health"] {
        assert_ne!(NO_METHOD, planned);
    }
    let lines = lines_of("a_sim_faults.transcript", T_SIM_FAULTS);
    let request = parse("a_sim_faults line 8", &lines[7][2..]);
    assert_eq!(
        request,
        json!({"id": "rpc:4", "jsonrpc": "2.0", "method": NO_METHOD, "params": {}})
    );
    let answer = parse("a_sim_faults line 9", &lines[8][2..]);
    assert_eq!(
        answer["error"],
        json!({"code": 5, "message": "unsupported", "data": {"kind": "unsupported"}})
    );
    // The four errors of `sim_faults` stay four, each without a detail.
    let errors: Vec<&str> = lines
        .iter()
        .filter(|line| line.starts_with(r#"< {"error""#))
        .copied()
        .collect();
    assert_eq!(errors.len(), 4);
    assert!(errors.iter().all(|line| !line.contains(r#""detail""#)));
}

// Slips: the stage-1 member `trip` kept (the stage-2 `supply@1` declares it as the event reading
// of `protection`, so the case would fix the answer to an event reading, not to a member the type
// lacks), a name the stage-2 type declares (`kick` would be a verb the twin answers), an answer
// that is not `unsupported` or carries a detail.
#[test]
fn a_sim_faults_invokes_a_member_the_stage_two_supply_does_not_declare() {
    assert!(STAGE_TWO_SUPPLY_NAMES.contains(&"trip"));
    assert!(!STAGE_TWO_SUPPLY_NAMES.contains(&UNDECLARED));
    let lines = lines_of("a_sim_faults.transcript", T_SIM_FAULTS);
    let invokes: Vec<(usize, Value)> = lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| {
            let json = line.strip_prefix("> ")?;
            let value = parse("a_sim_faults", json);
            (value["method"] == "device.invoke").then_some((index, value))
        })
        .collect();
    let [(index, request)] = invokes.as_slice() else {
        panic!("a_sim_faults: not one device.invoke: {invokes:?}");
    };
    assert_eq!(
        request["params"]["verb"],
        UNDECLARED,
        "a_sim_faults line {}",
        index + 1
    );
    let answer = parse("a_sim_faults", &lines[index + 1][2..]);
    assert_eq!(
        answer["error"],
        json!({"code": 5, "message": "unsupported", "data": {"kind": "unsupported"}}),
        "a_sim_faults line {}",
        index + 2
    );
}

/// What a record header says its run input digest hashes (`hbs_files.md` 29.3): one line per
/// input that is not a type file, in the header's order, then the registry line.
fn hashed_inputs(context: &str, header: &Value) -> Vec<String> {
    let Some(inputs) = header["inputs"].as_array() else {
        panic!("{context}: no inputs");
    };
    let mut lines: Vec<String> = inputs
        .iter()
        .filter(|input| input["kind"] != "type")
        .map(|input| {
            format!(
                "{} {}",
                text(context, &input["kind"]),
                text(context, &input["in"])
            )
        })
        .collect();
    lines.push(format!("registry {}", text(context, &header["registry"])));
    lines
}

/// The type file digests a record header names, in its order.
fn type_inputs(context: &str, header: &Value) -> Vec<String> {
    let Some(inputs) = header["inputs"].as_array() else {
        panic!("{context}: no inputs");
    };
    inputs
        .iter()
        .filter(|input| input["kind"] == "type")
        .map(|input| text(context, &input["in"]).to_owned())
        .collect()
}

/// Every record that cites a block of `runs.txt`: the eight of row j1 and the nine re-issues.
fn citing_records() -> Vec<(String, &'static str)> {
    let mut out: Vec<(String, &'static str)> = [
        ("s1_boot", TEXT_RUN_S1_BOOT),
        ("s2_flash", TEXT_RUN_S2_FLASH),
        ("s3_cycle", TEXT_RUN_S3_CYCLE),
        ("suite", TEXT_RUN_SUITE),
        ("stream_faults", TEXT_RUN_STREAM_FAULTS),
        ("pair", TEXT_RUN_PAIR),
        ("demo_fan", TEXT_RUN_DEMO_FAN),
        ("demo_fan_limit", TEXT_RUN_DEMO_FAN_LIMIT),
    ]
    .into_iter()
    .map(|(id, text)| (id.to_owned(), text))
    .collect();
    out.extend(records().map(|r| (format!("a_{}", r.id), r.text)));
    out
}

// Slips: a block missing, out of its order or labelled otherwise, a hashed text that names
// another input than the record does (another test file, a listed profile left out, the
// stage-1 registry digest), a record that cites another value than its block.
#[test]
fn runs_txt_holds_the_run_input_digest_of_every_record_with_its_text() {
    let all = blocks("runs.txt", RUNS_TXT);
    let mut labels: Vec<String> = citing_records()
        .iter()
        .map(|(id, _)| format!("run {id}"))
        .collect();
    labels.extend(["types ecu_a", "types rig_a", "types board_a"].map(str::to_owned));
    assert_eq!(
        all.iter().map(|b| b.label.clone()).collect::<Vec<_>>(),
        labels
    );
    for (id, record) in citing_records() {
        let context = format!("{id}.run.jsonl header");
        let header = parse(&context, lines_of(&id, record)[0]);
        let found = block("runs.txt", &all, &format!("run {id}"));
        assert_eq!(header["input_digest"], found.value.as_str(), "{context}");
        assert_eq!(found.lines, hashed_inputs(&context, &header), "{context}");
    }
}

// Slips: a type-set block that names other type files than the records of that profile give
// the simulator, lines out of byte order, a session that cites another type set than its
// block (the stage-1 one, the registry content digest of the header).
#[test]
fn runs_txt_holds_the_type_set_every_session_cites() {
    let all = blocks("runs.txt", RUNS_TXT);
    let cases: [(&str, &str, &'static str); 3] = [
        ("ecu_a", "s1_boot.transcript", S1_BOOT_SESSION),
        ("rig_a", "demo_fan.transcript", DEMO_FAN_SESSION),
        ("board_a", "a_pass.transcript", T_PASS),
    ];
    for (profile, session, text_of) in cases {
        let found = block("runs.txt", &all, &format!("types {profile}"));
        let mut sorted = found.lines.clone();
        sorted.sort_unstable();
        assert_eq!(found.lines, sorted, "types {profile}: byte order");
        let lines = lines_of(session, text_of);
        let hex = found.value.trim_start_matches("sha256:");
        for index in [1, 2] {
            let line = parse(session, &lines[index][2..]);
            let cited = if index == 1 {
                &line["params"]["manifest_sha256"]
            } else {
                &line["result"]["manifest_sha256"]
            };
            assert_eq!(*cited, hex, "{session} line {}", index + 1);
        }
    }
    // The type file digests of each block are those the records of the profile name.
    let record_of = |text: &'static str| parse("header", lines_of("record", text)[0]);
    for (profile, record) in [
        ("ecu_a", TEXT_RUN_S1_BOOT),
        ("rig_a", TEXT_RUN_DEMO_FAN),
        ("board_a", A_PASS),
    ] {
        let found = block("runs.txt", &all, &format!("types {profile}"));
        let mut named: Vec<String> = found
            .lines
            .iter()
            .map(|line| match line.rsplit_once(' ') {
                Some((head, file)) if head.starts_with("type ") => file.to_owned(),
                _ => panic!("types {profile}: not a type line: {line}"),
            })
            .collect();
        let mut cited = type_inputs(profile, &record_of(record));
        named.sort_unstable();
        cited.sort_unstable();
        assert_eq!(named, cited, "types {profile}");
    }
    // Every re-issued session cites the one type set of `board_a`.
    for session in sessions() {
        let lines = lines_of(session.id, session.text);
        assert_eq!(
            lines[1].matches(&types_board_a()).count(),
            1,
            "{}",
            session.id
        );
        assert_eq!(
            lines[2].matches(&types_board_a()).count(),
            1,
            "{}",
            session.id
        );
    }
}

// Slips: a re-issued file with a CR, a tab, a blank line, a byte outside ASCII, a BOM, or
// without its final LF; `runs.txt` with any of them.
#[test]
fn every_reissued_file_and_runs_txt_are_ascii_lf_without_blank_lines() {
    let mut files: Vec<(String, &'static str)> = records()
        .map(|r| (format!("a_{}.run.jsonl", r.id), r.text))
        .into_iter()
        .collect();
    files.extend(sessions().map(|s| (format!("a_{}.transcript", s.id), s.text)));
    files.push(("runs.txt".to_owned(), RUNS_TXT));
    for (name, text) in files {
        let bytes = text.as_bytes();
        assert!(bytes.is_ascii(), "{name}: not ASCII");
        assert!(!bytes.contains(&b'\r'), "{name}: CR");
        assert!(!bytes.contains(&b'\t'), "{name}: tab");
        assert!(text.ends_with('\n'), "{name}: no final LF");
        assert!(!text.contains("\n\n"), "{name}: blank line");
        assert!(!text.contains(" \n"), "{name}: trailing space");
    }
}

/// The re-issued sessions as (file stem, text, line count), for the codec's tests
/// (`crate::stage_two_transcripts`): each with the format line of bundle B.
pub(crate) fn reissued_sessions() -> Vec<(&'static str, &'static str, usize)> {
    sessions()
        .into_iter()
        .map(|session| {
            let name = match session.id {
                "pass" => "a_pass",
                "fail_current" => "a_fail_current",
                "fail_teardown" => "a_fail_teardown",
                "foreign_setpoint" => "a_foreign_setpoint",
                "no_verdict" => "a_no_verdict",
                "sim_faults" => "a_sim_faults",
                "peer_faults" => "a_peer_faults",
                _ => "a_sim_lost",
            };
            (name, session.text, session.text.lines().count())
        })
        .collect()
}

/// The typed form of the stage-1 record a re-issue re-issues.
fn stage_one_events(id: &str) -> Vec<Event> {
    match id {
        "pass" => events_pass(),
        "fail_current" => events_fail_current(),
        "fail_teardown" => events_fail_teardown(),
        "limit_static" => events_limit_static(),
        "foreign_setpoint" => events_foreign_setpoint(),
        "nothing" => events_nothing(),
        "no_verdict" => events_no_verdict(),
        "peer_faults" => events_peer_faults(),
        _ => events_sim_lost(),
    }
}

/// Every line of every re-issued record is read by the codec (`hbs_wire.md` 21.3, S2-N12) and
/// written back as its bytes. Its header is the stage-1 header with the four members the
/// re-issue changes (`registry`, `input_digest`, the supply file of `inputs`, the stage-2
/// `packs`: `std` 0.2.0 and the unread user place), and every body line is the stage-1 typed
/// event of its place (`a_peer_faults`: the release `n` 6, the later lines one down).
/// Catches: a pack list read into the wrong items or not read, a header written back without
/// it, a re-issued body line that the codec reads other than stage 1 did.
#[test]
fn every_reissued_record_line_is_read_and_written_back_by_the_codec() {
    let units = UnitTable::product();
    for record in records() {
        let name = format!("a_{}.run.jsonl", record.id);
        let lines = lines_of(&name, record.text);
        let stage_one = stage_one_events(record.id);
        let mut read = Vec::new();
        for (index, line) in lines.iter().enumerate() {
            let context = format!("{name} line {}", index + 1);
            let received = match decode_line(line, &units) {
                Ok(received) => received,
                Err(error) => panic!("{context}: {error:?}"),
            };
            assert_eq!(received.unknown_fields, Vec::<String>::new(), "{context}");
            assert_eq!(
                encode_line(&received.value, &units).as_deref(),
                Ok(*line),
                "{context}: written back"
            );
            read.push(received.value);
        }
        let (EventBody::Header(header), EventBody::Header(old)) =
            (&read[0].body, &stage_one[0].body)
        else {
            panic!("{name}: both start with their header");
        };
        let [PackItem::Pack(std), PackItem::NotRead { place }] = header.packs.as_slice() else {
            panic!("{name}: packs {:?}", header.packs);
        };
        assert_eq!(
            (std.id.as_str(), std.version.as_str(), std.state.as_str()),
            ("std", "0.2.0", "product_unverified")
        );
        assert_eq!(*place, PackPlace::User);
        let mut expected = old.clone();
        expected.registry = header.registry.clone();
        expected.input_digest = header.input_digest.clone();
        expected.inputs = header.inputs.clone();
        expected.packs = header.packs.clone();
        assert_eq!(header, &expected, "{name}: only the re-issued members");
        assert_ne!(header.registry, old.registry, "{name}: registry");
        let body: Vec<Event> = if record.id == "peer_faults" {
            let EventBody::Action(release) = &read[6].body else {
                panic!("{name}: n 6 is the release");
            };
            assert!(
                release.engine_release,
                "{name}: n 6 is released by the engine"
            );
            read.iter()
                .enumerate()
                .filter(|(index, _)| *index != 6)
                .map(|(_, event)| {
                    let mut event = event.clone();
                    if event.n > 6 {
                        event.n -= 1;
                    }
                    event
                })
                .collect()
        } else {
            read.clone()
        };
        assert_eq!(body.len(), stage_one.len(), "{name}");
        assert_eq!(body[1..], stage_one[1..], "{name}: body lines");
    }
}
