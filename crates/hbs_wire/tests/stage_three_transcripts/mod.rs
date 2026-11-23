//! Contract 33e hand references. These tests use generic JSON, never the product codec.

mod codecs;
mod data;
mod shapes;

use crate::support::parse;
use serde_json::Value;

fn messages(text: &str) -> Vec<(char, Value)> {
    text.lines()
        .skip(1)
        .filter(|line| !line.starts_with('!'))
        .map(|line| {
            let side = match line.as_bytes().first() {
                Some(b'>') => '>',
                Some(b'<') => '<',
                _ => panic!("side"),
            };
            assert_eq!(line.as_bytes()[1], b' ');
            (side, parse("hand reference", &line[2..]))
        })
        .collect()
}

fn label(side: char, value: &Value) -> String {
    let body = if let Some(method) = value["method"].as_str() {
        method
    } else if value.get("error").is_some() {
        "error"
    } else if let Some(status) = value["result"]["status"].as_str() {
        status
    } else if value["result"].get("protocol").is_some() {
        "initialized"
    } else {
        "accepted"
    };
    format!("{side}{body}")
}

#[test]
fn every_file_has_its_named_version_bytes_count_and_replay_directive_positions() {
    // Mutation: extra/missing line, CR/BOM/tab/trailing space, or a misplaced aside/end.
    let files = data::files();
    assert_eq!(files.len(), 11);
    for file in files {
        assert!(!file.text.starts_with('\u{feff}'), "{}", file.name);
        assert!(!file.text.contains(['\r', '\t']));
        assert!(file.text.ends_with('\n') && !file.text.ends_with("\n\n"));
        assert_eq!(file.text.lines().count(), file.lines, "{}", file.name);
        let header = file.text.lines().next().unwrap();
        match file.name {
            "control/variants.lines" => assert_eq!(header, "hbs-lines 1 control"),
            "transcripts/variants.lines" => assert_eq!(header, "hbs-lines 1 bundle C"),
            "held_sim.script" => assert_eq!(header, "hbs-transcript 1 bundle B"),
            name if name.ends_with(".script") => {
                assert!(header.starts_with("hbs-transcript 1 control "))
            }
            _ => assert_eq!(header, "hbs-transcript 1 control"),
        }
        let mut ended = false;
        let mut request_seen = false;
        for (i, line) in file.text.lines().enumerate().skip(1) {
            assert!(!line.is_empty() && line.trim_end() == line && !ended);
            if line.starts_with("! aside ") {
                assert_eq!(file.name, "c_heartbeat.script");
                assert_eq!(i, 1);
                assert_eq!(
                    line,
                    "! aside {\"jsonrpc\":\"2.0\",\"method\":\"engine.heartbeat\","
                );
            } else if line.starts_with('!') {
                assert!(matches!(line, "! hold" | "! exit 1"));
                ended = true;
            } else {
                if line.starts_with("> ") {
                    request_seen = true;
                }
                if !file.name.ends_with("variants.lines") {
                    assert!(request_seen);
                }
                let value = parse(file.name, &line[2..]);
                shapes::envelope(&value);
                if !file.name.ends_with("variants.lines") {
                    assert_ne!(value["method"], "engine.heartbeat");
                    assert_ne!(value["method"], "run.safe");
                }
            }
        }
    }
}

#[test]
fn each_scenario_matches_the_independent_ordered_exchange_table() {
    // Mutation: accepting Stop as Finished, progress on a refusal, early credit, or no shutdown.
    let common = [">engine.initialize", "<initialized"];
    for (text, tail) in [
        (data::HANDSHAKE, vec![">engine.shutdown", "<accepted"]),
        (
            data::BOOT,
            vec![
                ">run.start",
                "<started",
                "<run.progress",
                "<run.finished",
                ">run.credit",
                ">engine.shutdown",
                "<accepted",
            ],
        ),
        (
            data::DIGEST,
            vec![
                ">run.start",
                "<not_started",
                ">engine.shutdown",
                "<accepted",
            ],
        ),
        (
            data::REFUSED,
            vec![
                ">run.start",
                "<started",
                "<run.finished",
                ">engine.shutdown",
                "<accepted",
            ],
        ),
        (
            data::STOP,
            vec![
                ">run.start",
                "<started",
                "<run.progress",
                ">run.credit",
                ">run.stop",
                "<requested",
                "<run.finished",
                ">engine.shutdown",
                "<accepted",
            ],
        ),
        (data::LOST, vec![">run.start", "<started", "<run.progress"]),
        (data::UNKNOWN, vec![">run.start"]),
        (
            data::HEARTBEAT,
            vec![
                ">run.start",
                "<started",
                "<run.progress",
                ">run.credit",
                ">run.stop",
                "<requested",
                "<run.finished",
                ">engine.shutdown",
                "<accepted",
            ],
        ),
    ] {
        let parsed = messages(text);
        let actual: Vec<_> = parsed
            .iter()
            .map(|(side, value)| label(*side, value))
            .collect();
        let expected: Vec<_> = common.iter().copied().chain(tail).collect();
        assert_eq!(actual, expected);
        let mut outstanding = None;
        let mut next = 1;
        for (side, value) in &parsed {
            shapes::control(value);
            if *side == '>' && value.get("id").is_some() {
                assert!(outstanding.is_none());
                let id = format!("rpc:{next}");
                assert_eq!(value["id"], id);
                outstanding = Some(id);
                next += 1;
            } else if *side == '<' && value.get("id").is_some() {
                assert_eq!(value["id"].as_str(), outstanding.as_deref());
                outstanding = None;
            }
            for object in [&value["params"], &value["result"]] {
                if let Some(target) = object.get("target") {
                    assert_eq!(target, "simulated");
                }
            }
        }
        assert_eq!(outstanding.is_some(), text == data::UNKNOWN);
    }
    for (text, code) in [
        (data::BOOT, 0),
        (data::REFUSED, 2),
        (data::STOP, 4),
        (data::HEARTBEAT, 2),
    ] {
        let parsed = messages(text);
        let finished: Vec<_> = parsed
            .iter()
            .filter(|(_, value)| value["method"] == "run.finished")
            .collect();
        assert_eq!(finished.len(), 1);
        assert_eq!(finished[0].1["params"]["exit_code"], code);
        assert_eq!(finished[0].1["params"]["complete"], true);
    }
}

#[test]
fn source_records_pin_the_saved_files_digests_and_first_test_position() {
    // Mutation: pre-CS digest, guessed progress line/title, or an unrelated digest refusal.
    for (text, record) in [
        (data::BOOT, data::BOOT_RECORD),
        (data::STOP, data::LOST_RECORD),
        (data::REFUSED, data::REFUSED_RECORD),
    ] {
        let header = parse("record header", record.lines().next().unwrap());
        let parsed = messages(text);
        let start = &parsed[2].1["params"];
        for (list, kind) in [("tests", "test"), ("profile_chain", "dut")] {
            let expected: Vec<_> = header["inputs"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|v| v["kind"] == kind)
                .collect();
            assert_eq!(start[list].as_array().unwrap().len(), expected.len());
            for (input, old) in start[list].as_array().unwrap().iter().zip(expected) {
                assert_eq!(
                    input["sha256"].as_str().unwrap(),
                    old["in"].as_str().unwrap().strip_prefix("sha256:").unwrap()
                );
                assert_eq!(input["path"], "*");
            }
        }
        assert_eq!(
            start["input_sha256"].as_str().unwrap(),
            header["input_digest"]
                .as_str()
                .unwrap()
                .strip_prefix("sha256:")
                .unwrap()
        );
        let progress = parsed
            .iter()
            .find(|(_, value)| value["method"] == "run.progress");
        let enters: Vec<_> = record
            .lines()
            .map(|line| parse("record", line))
            .filter(|v| v["k"] == "enter" && v["scope"] == "test")
            .collect();
        if let Some((_, progress)) = progress {
            let frame = &progress["params"]["frames"][0];
            assert_eq!(frame["step"], enters[0]["step"]);
            assert_eq!(frame["title"], enters[0]["title"]);
            assert_eq!(frame["kind"], "test");
            assert_eq!(frame["iteration"], serde_json::json!([]));
        } else {
            assert!(enters.is_empty());
        }
    }
    let boot = messages(data::BOOT);
    let pin = format!(
        "sha256:{}  run s1_boot",
        boot[2].1["params"]["input_sha256"].as_str().unwrap()
    );
    assert!(data::RUN_DIGESTS.lines().any(|line| line == pin));
    let digest = messages(data::DIGEST);
    let mut changed = boot[2].1.clone();
    changed["params"]["tests"][0]["sha256"] = Value::String("a".repeat(64));
    assert_eq!(digest[2].1, changed);
    let refusal = &digest[3].1["result"];
    assert_eq!(refusal["data"]["expected"], "a".repeat(64));
    assert_eq!(
        refusal["data"]["actual"],
        boot[2].1["params"]["tests"][0]["sha256"]
    );
    assert_eq!(refusal["data"]["path"], "*");
    assert_eq!(
        refusal["message"],
        format!(
            "hbs: tests/s1_boot.hbt: 다이제스트가 다르다: 기대 {}, 읽은 바이트 {}",
            "a".repeat(64),
            refusal["data"]["actual"].as_str().unwrap()
        )
    );
}

#[test]
fn replay_scripts_pin_loss_boundaries_and_copy_only_the_existing_device_exchanges() {
    // Mutation: invented held-device reply, a start answer before outcome loss, or loss before progress.
    assert_eq!(data::HELD, data::OLD_LOST.replace("! exit 1", "! hold"));
    assert!(
        data::HELD
            .lines()
            .nth_back(1)
            .unwrap()
            .contains("\"verb\":\"current\"")
    );
    assert_eq!(messages(data::LOST), messages(data::BOOT)[..5]);
    assert_eq!(messages(data::UNKNOWN), messages(data::BOOT)[..3]);
    assert_eq!(data::LOST.lines().last(), Some("! exit 1"));
    assert_eq!(data::UNKNOWN.lines().last(), Some("! exit 1"));
    assert_eq!(
        data::HEARTBEAT
            .lines()
            .filter(|s| s.starts_with("! aside "))
            .count(),
        1
    );
    // The aside body is intentionally unexecuted until S3-F1, not a passed replay test.
}

#[test]
fn variants_cover_every_control_method_refusal_error_and_named_unknown_line() {
    // Mutation: missing spelling, wrong code, moved unknown member, or reversed body member order.
    let parsed = messages(data::CONTROL);
    for (side, value) in &parsed {
        shapes::control(value);
        if let Some(method) = value["method"].as_str() {
            let (expected_side, request) = match method {
                "engine.initialize" | "run.start" | "run.stop" | "engine.shutdown" => ('>', true),
                "engine.heartbeat" | "run.credit" => ('>', false),
                "run.progress" | "run.finished" => ('<', false),
                _ => panic!("undeclared control method"),
            };
            assert_eq!(*side, expected_side);
            assert_eq!(value.get("id").is_some(), request);
        } else {
            assert_eq!(*side, '<');
        }
    }
    let methods: Vec<_> = parsed
        .iter()
        .filter_map(|(_, v)| v["method"].as_str())
        .collect();
    assert_eq!(
        methods,
        [
            "engine.initialize",
            "run.start",
            "run.stop",
            "engine.heartbeat",
            "run.progress",
            "run.credit",
            "run.finished",
            "engine.shutdown",
            "engine.initialize",
            "run.progress"
        ]
    );
    let refusals: Vec<_> = parsed
        .iter()
        .filter(|(_, v)| v["result"]["status"] == "not_started")
        .map(|(_, v)| v["result"]["kind"].as_str().unwrap())
        .collect();
    assert_eq!(
        refusals,
        [
            "digest_mismatch",
            "usage",
            "load",
            "busy",
            "example_refusal"
        ]
    );
    let errors: Vec<_> = parsed
        .iter()
        .filter_map(|(_, v)| v.get("error"))
        .map(|e| {
            (
                e["code"].as_i64().unwrap(),
                e["data"]["kind"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        errors,
        [
            (101, "not_sent"),
            (102, "outcome_unknown"),
            (103, "io"),
            (104, "unsupported"),
            (105, "protocol_mismatch"),
            (106, "invalid_request"),
            (107, "busy"),
            (199, "example_error")
        ]
    );
    assert_eq!(parsed[8].1["result"]["status"], "example_status"); // file line 10
    assert_eq!(parsed[9].1["result"]["data"]["example_payload"], "kept"); // line 11
    assert_eq!(parsed[26].1["params"]["example_extra"], true); // line 28
    assert_eq!(parsed[27].1["params"]["target"], "example_target"); // line 29
    assert_eq!(parsed[27].1["params"]["frames"][0]["kind"], "example_frame");
    assert_eq!(parsed[28].1["result"]["protocol"], 2); // line 30
    assert_eq!(
        parsed[13].1["params"]["frames"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["kind"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["test", "group", "step"]
    );
}

#[test]
fn bundle_c_variants_pin_notifications_bounds_reasons_health_and_control_lines() {
    // Mutation: cancel/kick becomes a request, absent bound becomes zero, or a false channel loses its reason.
    let parsed = messages(data::DEVICE);
    for (_, value) in &parsed {
        shapes::device(value);
    }
    let methods: Vec<_> = parsed
        .iter()
        .filter_map(|(side, v)| {
            v["method"]
                .as_str()
                .map(|m| (*side, m, v.get("id").is_some()))
        })
        .collect();
    assert_eq!(
        methods,
        [
            ('>', "device.cancel", false),
            ('>', "device.kick", false),
            ('>', "device.health", true),
            ('<', "tunnel.write", false),
            ('>', "tunnel.read", false),
            ('>', "device.open", true),
            ('>', "device.safe", true)
        ]
    );
    let health: Vec<_> = parsed[3..7]
        .iter()
        .map(|(_, v)| v["result"]["status"].as_str().unwrap())
        .collect();
    assert_eq!(
        health,
        ["healthy", "unhealthy", "unknown", "example_health"]
    );
    let reasons: Vec<_> = parsed[13].1["result"]["channels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["reason"]["kind"].as_str().unwrap())
        .collect();
    assert_eq!(
        reasons,
        [
            "unsupported",
            "rejected",
            "device_rejected",
            "io",
            "world_error",
            "example_reason"
        ]
    );
    assert_eq!(parsed[10].1["result"]["eof_deadline_ms"], 5000);
    assert_eq!(parsed[10].1["result"]["latency_bound_ms"], 100);
    assert!(parsed[14].1["result"].get("eof_deadline_ms").is_none());
    assert!(parsed[14].1["result"].get("latency_bound_ms").is_none());
    assert_eq!(parsed[15].1["result"]["eof_deadline_ms"], 0);
    assert_eq!(parsed[16].1["result"]["latency_bound_ms"], 0);
    assert_eq!(parsed[19].1["result"]["example_extra"], 7); // line 21
    assert_eq!(
        parsed[20].1["result"]["channels"][0]["reason"]["example_extra"],
        "kept"
    ); // line 22
    assert_eq!(
        parsed[21].1["result"]["control_lines"]["example_extra"],
        true
    ); // line 23
    assert_eq!(parsed[11].1["result"]["identity"]["serial"], "EXAMPLE0001");
}

fn strings(value: &Value, path: &str, output: &mut Vec<(String, String)>) {
    match value {
        Value::String(text) => output.push((path.to_owned(), text.clone())),
        Value::Array(items) => {
            for item in items {
                strings(item, &format!("{path}[]"), output);
            }
        }
        Value::Object(map) => {
            for (key, value) in map {
                strings(value, &format!("{path}.{key}"), output);
            }
        }
        _ => {}
    }
}

#[test]
fn masks_digests_addresses_and_identifiers_are_only_the_declared_examples() {
    // Mutation: masking a digest/title, exposing a path, or replacing an example address/identity.
    let allowed_stars = [
        ".params.client.version",
        ".result.engine.version",
        ".result.adapter.version",
        ".params.tests[].path",
        ".params.profile_chain[].path",
        ".params.output_parent",
        ".result.run",
        ".result.directory",
        ".result.started_utc",
        ".params.run",
        ".params.directory",
        ".result.data.path",
        ".result.data.run",
        ".params.host.version",
    ];
    for file in data::files() {
        for (_, value) in messages(file.text) {
            let mut found = Vec::new();
            strings(&value, "", &mut found);
            for (path, text) in found {
                if text == "*" {
                    assert!(
                        allowed_stars.contains(&path.as_str()),
                        "{}: {path}",
                        file.name
                    );
                }
                if allowed_stars.contains(&path.as_str()) {
                    assert_eq!(text, "*", "{}: {path}", file.name);
                }
                if path.ends_with("sha256") || path.ends_with(".in") {
                    let hex = text.strip_prefix("sha256:").unwrap_or(&text);
                    assert_eq!(hex.len(), 64, "{}: {path}", file.name);
                    assert!(
                        hex.bytes()
                            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                    );
                }
                if path.ends_with(".address") {
                    assert!(matches!(text.as_str(), "sim:main" | "tunnel:EXAMPLE0001"));
                }
                if path.ends_with(".serial") {
                    assert_eq!(text, "EXAMPLE0001");
                }
                if path.ends_with(".path")
                    || path.ends_with(".directory")
                    || path.ends_with(".output_parent")
                {
                    assert_eq!(text, "*");
                }
            }
        }
    }
}
