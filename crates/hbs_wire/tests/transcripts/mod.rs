//! The bytes of the reference transcripts and the simulated session profile they are written
//! in (`hbs_wire.md` 7 and 9.1): format line, LF only, line counts, envelopes and ids, the
//! order of a session, the fixed members of the simulated session, the registry digest they
//! cite, the masked versions, the error objects, the four errors of `sim_faults` (without
//! `detail`), and the virtual instant of every value the simulator answers.

use crate::support::{File, number, session, text, transcript, transcripts};
use hbs_record::fixtures::{TEXT_DIGESTS_RUNS, registry_digest};
use hbs_wire::device::{ErrorKind, Method};
use serde_json::{Value, json};

/// The sessions `hbs-sim.exe` itself answers (`hbs_wire.md` 9.1).
const SIMULATOR: [&str; 6] = [
    "pass",
    "fail_current",
    "fail_teardown",
    "foreign_setpoint",
    "no_verdict",
    "sim_faults",
];

/// The sessions the host runs to their end with the real simulator or the replay peer.
const FULL: [&str; 6] = [
    "pass",
    "fail_current",
    "fail_teardown",
    "foreign_setpoint",
    "no_verdict",
    "peer_faults",
];

#[test]
fn every_transcript_is_lf_utf8_without_bom_tab_or_blank_line() {
    for file in transcripts() {
        let bytes = file.text.as_bytes();
        assert!(
            !bytes.starts_with(&[0xEF, 0xBB, 0xBF]),
            "{}: BOM",
            file.name
        );
        assert!(!bytes.contains(&b'\r'), "{}: CR", file.name);
        assert!(!bytes.contains(&b'\t'), "{}: tab", file.name);
        assert!(bytes.is_ascii(), "{}: not ASCII", file.name);
        assert!(file.text.ends_with('\n'), "{}: no final LF", file.name);
        assert!(!file.text.contains("\n\n"), "{}: blank line", file.name);
        assert!(!file.text.contains(" \n"), "{}: trailing space", file.name);
        assert_eq!(
            file.text.lines().count(),
            file.lines,
            "{}: lines",
            file.name
        );
    }
}

#[test]
fn every_transcript_is_one_session_of_numbered_exchanges() {
    for file in transcripts() {
        let (exchanges, exit) = session(&file);
        let expected_exit = if file.name == "sim_lost" {
            Some(1)
        } else {
            None
        };
        assert_eq!(exit, expected_exit, "{}: exit line", file.name);
        assert!(!exchanges.is_empty(), "{}", file.name);
    }
}

fn methods(file: &File) -> Vec<String> {
    session(file).0.into_iter().map(|x| x.method).collect()
}

#[test]
fn a_full_session_opens_stores_the_plan_tests_safes_and_closes() {
    for name in FULL {
        let all = methods(&transcript(name));
        let n = all.len();
        assert_eq!(
            all[..3],
            ["initialize", "device.open", "device.safe_plan"],
            "{name}"
        );
        assert_eq!(
            all[n - 4..],
            ["device.safe", "device.invoke", "device.close", "shutdown"],
            "{name}"
        );
        for method in &all[3..n - 4] {
            assert!(
                method == "device.invoke" || method == "sim.advance",
                "{name}: {method} among the test calls"
            );
        }
    }
    let lost = methods(&transcript("sim_lost"));
    assert_eq!(lost[..3], ["initialize", "device.open", "device.safe_plan"]);
    assert!(lost[3..].iter().all(|m| m == "device.invoke"));
}

#[test]
fn the_simulated_session_has_its_fixed_members() {
    for file in transcripts() {
        let mut call = 0;
        for x in session(&file).0 {
            let p = &x.params;
            let c = &x.context;
            match x.method.as_str() {
                "initialize" => {
                    assert_eq!(p["protocol"], 1, "{c}");
                    assert_eq!(p["host"], json!({"name": "hbs", "version": "*"}), "{c}");
                    let r = x.result();
                    assert_eq!(r["protocol"], 1, "{c}");
                    assert_eq!(
                        r["adapter"],
                        json!({"name": "hbs-sim", "version": "*"}),
                        "{c}"
                    );
                }
                "device.open" => {
                    assert_eq!(
                        *p,
                        json!({"instance": "main", "driver": "sim", "address": "sim:main",
                               "settings": {}, "mode": "normal", "deadline_ms": 5000}),
                        "{c}"
                    );
                    assert_eq!(
                        *x.result(),
                        json!({"device": "d1", "identity": null,
                               "endpoints": [{"id": "twin", "type": "supply@1", "groups": [],
                                              "channels": ["1"], "ratings": {}}],
                               "sent": []}),
                        "{c}"
                    );
                }
                "device.safe_plan" => {
                    assert_eq!(p["device"], "d1", "{c}");
                    assert_eq!(p["revision"], 1, "{c}");
                    assert_eq!(
                        p["plan"],
                        json!([{"endpoint": "twin", "channel": "1", "target": "off",
                                "delay_ms": 0, "grace_ms": 0}]),
                        "{c}"
                    );
                }
                "device.invoke" => {
                    call += 1;
                    assert_eq!(p["device"], "d1", "{c}");
                    assert_eq!(p["endpoint"], "twin", "{c}");
                    assert_eq!(p["channel"], "1", "{c}");
                    assert_eq!(p["deadline_ms"], 5000, "{c}");
                    assert_eq!(text(c, &p["call"]), format!("c{call}"), "{c}: call serial");
                }
                "device.safe" => {
                    assert_eq!(*p, json!({"device": "d1", "deadline_ms": 5000}), "{c}");
                }
                "device.close" => {
                    assert_eq!(*p, json!({"device": "d1"}), "{c}");
                    assert_eq!(*x.result(), json!({}), "{c}");
                }
                "shutdown" => {
                    assert_eq!(*p, json!({}), "{c}");
                    assert_eq!(*x.result(), json!({}), "{c}");
                }
                "sim.advance" => {
                    let to = number(c, &p["to_ns"]);
                    if let Some(reply) = &x.reply
                        && reply.get("result").is_some()
                    {
                        assert_eq!(*x.result(), json!({"delivered_through_ns": to}), "{c}");
                    }
                }
                other => assert_eq!(
                    (file.name, other),
                    ("sim_faults", "device.subscribe"),
                    "{c}: a method outside bundle A"
                ),
            }
        }
    }
}

#[test]
fn both_sides_cite_the_registry_digest_of_the_record_fixtures() {
    let hex = registry_digest().hex().to_owned();
    assert_eq!(hex.len(), 64);
    // The same value as the digest file lists for the hashed registry text.
    let listed = format!("sha256:{hex}  fixtures/s1/runs/digest_texts/registry.txt");
    assert_eq!(
        TEXT_DIGESTS_RUNS
            .lines()
            .filter(|line| *line == listed)
            .count(),
        1
    );
    for file in transcripts() {
        let (exchanges, _) = session(&file);
        let first = &exchanges[0];
        assert_eq!(first.method, "initialize", "{}", file.name);
        assert_eq!(
            first.params["manifest_sha256"],
            Value::from(hex.clone()),
            "{}",
            file.name
        );
        assert_eq!(
            first.result()["manifest_sha256"],
            Value::from(hex.clone()),
            "{}",
            file.name
        );
    }
}

#[test]
fn only_the_two_masked_versions_are_written_as_the_mask() {
    for file in transcripts() {
        assert_eq!(file.text.matches("\"*\"").count(), 2, "{}", file.name);
        assert_eq!(
            file.text.matches(r#""version":"*""#).count(),
            2,
            "{}",
            file.name
        );
    }
}

#[test]
fn every_error_object_carries_the_code_and_message_of_its_kind() {
    for file in transcripts() {
        for x in session(&file).0 {
            let Some(error) = x.reply.as_ref().and_then(|r| r.get("error")) else {
                continue;
            };
            let kind = text(&x.context, &error["data"]["kind"]);
            let Some(known) = ErrorKind::parse(kind) else {
                panic!("{}: kind {kind} outside the table in a session", x.context);
            };
            assert_eq!(error["code"], known.code(), "{}", x.context);
            assert_eq!(error["message"], kind, "{}", x.context);
        }
    }
}

#[test]
fn sim_faults_holds_the_four_errors_the_simulator_itself_gives() {
    let (exchanges, _) = session(&transcript("sim_faults"));
    let errors: Vec<(String, String, &str)> = exchanges
        .iter()
        .filter(|x| x.reply.as_ref().is_some_and(|r| r.get("error").is_some()))
        .map(|x| {
            let kind = text(&x.context, &x.error()["data"]["kind"]);
            // The simulator's own errors carry no `detail` (`hbs_sim.md` 22).
            assert_eq!(x.error()["data"], json!({"kind": kind}), "{}", x.context);
            (x.method.clone(), x.params.to_string(), kind)
        })
        .collect();
    assert_eq!(
        errors,
        [
            ("device.subscribe".to_owned(), "{}".to_owned(), "unsupported"),
            (
                "sim.advance".to_owned(),
                r#"{"to_ns":99999999}"#.to_owned(),
                "out_of_range"
            ),
            (
                "device.invoke".to_owned(),
                r#"{"device":"d1","endpoint":"twin","call":"c1","verb":"trip","channel":"1","args":{},"deadline_ms":5000}"#
                    .to_owned(),
                "unsupported"
            ),
            (
                "device.safe_plan".to_owned(),
                r#"{"device":"d1","revision":1,"plan":[{"endpoint":"twin","channel":"1","target":"off","delay_ms":0,"grace_ms":0}]}"#
                    .to_owned(),
                "out_of_range"
            ),
        ]
    );
    // The unknown method is one no bundle-A table holds (it is of bundle B since contract 29b,
    // which the simulator does not serve yet); the time below is under the time the session
    // reached; the stale revision is the stored one.
    assert!(
        Method::parse("device.subscribe").is_some_and(|method| !Method::ALL[..8].contains(&method))
    );
    let advanced: Vec<u64> = exchanges
        .iter()
        .filter(|x| x.method == "sim.advance")
        .map(|x| number(&x.context, &x.params["to_ns"]))
        .collect();
    assert_eq!(advanced, [100_000_000, 99_999_999]);
    let stored = exchanges
        .iter()
        .find(|x| x.method == "device.safe_plan")
        .map(|x| x.result()["stored"].clone());
    assert_eq!(stored, Some(json!(1)));
}

/// The simulator gives an error only in `sim_faults`, and every value it answers carries the
/// virtual instant: `t` = [now, now] with now the last time `sim.advance` reached, and the
/// clock `virtual` (`hbs_wire.md` 6, rule 4). The slips it catches: an error reply in a
/// scenario session, a value with another time or clock than the simulator host gives.
#[test]
fn the_simulator_answers_errors_only_in_sim_faults_and_values_at_the_virtual_instant() {
    for name in SIMULATOR {
        let mut now = 0u64;
        let mut values = 0;
        for x in session(&transcript(name)).0 {
            let c = &x.context;
            let Some(reply) = &x.reply else {
                panic!("{c}: the simulator answers every request");
            };
            if reply.get("error").is_some() {
                assert_eq!(name, "sim_faults", "{c}: an error in a scenario session");
                continue;
            }
            match x.method.as_str() {
                "sim.advance" => now = number(c, &x.params["to_ns"]),
                "device.invoke" => {
                    let Some(answered) = x.result()["values"].as_object() else {
                        panic!("{c}: values is not an object");
                    };
                    for (field, value) in answered {
                        assert_eq!(value["t"], json!([now, now]), "{c}: {field}");
                        assert_eq!(value["clock"], "virtual", "{c}: {field}");
                        values += 1;
                    }
                }
                _ => {}
            }
        }
        assert_eq!(values > 0, name != "sim_faults", "{name}: values answered");
    }
}
