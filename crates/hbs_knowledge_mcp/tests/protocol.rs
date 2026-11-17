// LN-3: literal fixture assertions fail loudly.
#![allow(clippy::unwrap_used)]
#[path = "support/fixture.rs"]
mod fixture;
#[path = "support/wire.rs"]
mod wire;
use hbs_catalog::*;
use hbs_knowledge_mcp::*;
use serde_json::{Value, json};

fn transcript(s: Snapshot, lines: &[&str]) -> Vec<String> {
    bytes(s, format!("{}\n", lines.join("\n")).as_bytes())
        .lines()
        .map(str::to_owned)
        .collect()
}
fn bytes(s: Snapshot, input: &[u8]) -> String {
    let mut output = Vec::new();
    serve(Ok(s), input, &mut output, Vec::new()).unwrap();
    String::from_utf8(output).unwrap()
}
fn fault(id: &str, code: i32, message: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":{code},"message":"{message}","data":{{"surrogate":{{"status":"declared","scenario":"fake-knowledge"}},"detail":null}}}}}}"#
    )
}

#[test]
fn literal_requests_and_raw_replies_for_revisions_tools_and_fields() {
    // MCP lifecycle version negotiation + interface §3: unknown -> latest.
    for (requested, chosen) in [
        ("2025-11-25", "2025-11-25"),
        ("2025-06-18", "2025-06-18"),
        ("2024-11-05", "2024-11-05"),
        ("fake-future", "2025-11-25"),
    ] {
        let init = wire::INIT.replace("2025-11-25", requested);
        assert_eq!(
            transcript(
                fixture::snapshot(),
                &[&init, wire::READY, wire::LIST, wire::SEARCH, wire::VERSIONS]
            ),
            [
                wire::initialized(chosen),
                wire::listed(),
                wire::tool_result("2", wire::SEARCH_PAYLOAD, false),
                wire::tool_result("3", wire::VERSIONS_PAYLOAD, false)
            ]
        );
    }
    // AC5: command expectation comes from the independent handwritten fixture,
    // not from product parsing/encoding or a captured implementation response.
    let literal: Value = serde_json::from_slice(fixture::BYTES).unwrap();
    let payload = format!(
        r#"{{"surrogate":{{"status":"declared","scenario":"fake-knowledge"}},"status":"ok","index":0,"command":{}}}"#,
        literal["commands"][0]
    );
    let result = transcript(
        fixture::snapshot(),
        &[
            wire::INIT,
            wire::READY,
            r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"studio_knowledge_command","arguments":{"index":0}}}"#,
        ],
    );
    assert_eq!(result[1], wire::tool_result("5", &payload, false));
}

#[test]
fn missing_ambiguous_not_declared_and_search_limit_are_explicit() {
    // Interface §4: same Catalog search order, no normalization or silent cap.
    let s = fixture::snapshot();
    let command = s.catalog.commands()[0].clone();
    let versions = s.catalog.versions().clone();
    let commands: Vec<_> = (0..33)
        .map(|i| {
            let mut c = command.clone();
            c.name = format!("Fake {i}");
            c
        })
        .collect();
    let s = Snapshot {
        catalog: Catalog::new(versions, commands),
        surrogate: Surrogate::NotDeclared,
    };
    assert_eq!(
        s.catalog
            .search("fake-a")
            .iter()
            .map(|m| m.command_index)
            .collect::<Vec<_>>(),
        (0..33).collect::<Vec<_>>()
    );
    let summaries:Vec<_> = (0..32).map(|i| json!({"index":i,"name":format!("Fake {i}"),"name_evidence":{"status":"confirmed"}})).collect();
    let expected_search = format!(
        r#"{{"surrogate":{{"status":"not_declared"}},"status":"ok","matches":{},"total":33,"truncated":true,"matching_evidence":{{"status":"unverified","contracts":["HC-188"]}}}}"#,
        json!(summaries)
    );
    let expected_ambiguous = format!(
        r#"{{"surrogate":{{"status":"not_declared"}},"matching_evidence":{{"status":"unverified","contracts":["HC-188"]}},"status":"ambiguous","candidates":{},"total":33,"truncated":true}}"#,
        json!(summaries)
    );
    let result = transcript(
        s,
        &[
            wire::INIT,
            wire::READY,
            wire::SEARCH,
            r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"studio_knowledge_command","arguments":{"name":"FAKE-A"}}}"#,
            r#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"studio_knowledge_command","arguments":{"name":"missing"}}}"#,
            r#"{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"studio_knowledge_command","arguments":{"index":99}}}"#,
        ],
    );
    assert_eq!(result[1], wire::tool_result("2", &expected_search, false));
    assert_eq!(result[2], wire::tool_result("6", &expected_ambiguous, true));
    assert_eq!(
        result[3],
        wire::tool_result(
            "7",
            r#"{"surrogate":{"status":"not_declared"},"matching_evidence":{"status":"unverified","contracts":["HC-188"]},"status":"not_found"}"#,
            true
        )
    );
    assert_eq!(
        result[4],
        wire::tool_result(
            "8",
            r#"{"surrogate":{"status":"not_declared"},"status":"not_found"}"#,
            true
        )
    );
}

#[test]
fn distinct_errors_keep_connection_and_ping_alive() {
    // MCP tools errors, ping; interface §3.2 assigns distinct Studio codes.
    let result = transcript(
        fixture::snapshot(),
        &[
            wire::LIST,
            wire::INIT,
            wire::LIST,
            wire::READY,
            r#"{"jsonrpc":"2.0","id":9,"method":"missing"}"#,
            r#"{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"missing","arguments":{}}}"#,
            r#"{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"studio_knowledge_search","arguments":{"query":3}}}"#,
            r#"{"jsonrpc":"2.0","id":12,"method":"ping"}"#,
        ],
    );
    assert_eq!(
        result,
        [
            fault("4", -32010, "Initialization incomplete"),
            wire::initialized("2025-11-25"),
            fault("4", -32010, "Initialization incomplete"),
            fault("9", -32601, "Method not found"),
            fault("10", -32012, "Unknown tool"),
            fault("11", -32602, "Invalid parameters"),
            r#"{"jsonrpc":"2.0","id":12,"result":{}}"#.into()
        ]
    );
    for (line, code) in [
        ("{", -32700),
        (
            r#"{"jsonrpc":"2.0","id":1,"\u0069d":2,"method":"ping"}"#,
            -32011,
        ),
        (
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"studio_knowledge_search","arguments":{"query":"x","\u0071uery":"y"}}}"#,
            -32011,
        ),
        (r#"{"jsonrpc":"2.0","id":null,"method":"ping"}"#, -32600),
        (r#"{"jsonrpc":"2.0","id":1.5,"method":"ping"}"#, -32600),
        ("[]", -32600),
    ] {
        let replies = transcript(
            fixture::snapshot(),
            &[
                wire::INIT,
                wire::READY,
                line,
                r#"{"jsonrpc":"2.0","id":"alive","method":"ping"}"#,
            ],
        );
        assert!(
            replies[1].contains(&format!("\"code\":{code},")),
            "{replies:?}"
        );
        assert_eq!(replies[2], r#"{"jsonrpc":"2.0","id":"alive","result":{}}"#);
    }
}

#[test]
fn boundaries_notifications_and_arbitrary_lines_are_deterministic() {
    // AC7/8/10: drain oversized input, no allocation beyond fixed frame cap.
    let input = format!(
        "{}\n{{\"jsonrpc\":\"2.0\",\"id\":99,\"method\":\"ping\"}}\n",
        "x".repeat(MAX_REQUEST_BYTES + 1)
    );
    let out = bytes(fixture::snapshot(), input.as_bytes());
    assert_eq!(
        out,
        format!(
            "{}\n{{\"jsonrpc\":\"2.0\",\"id\":99,\"result\":{{}}}}\n",
            fault("null", -32013, "Input line exceeds limit")
        )
    );
    let ping = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
    let boundary = format!("{ping}{}\r\n", " ".repeat(MAX_REQUEST_BYTES - ping.len()));
    assert_eq!(
        bytes(fixture::snapshot(), boundary.as_bytes()),
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n"
    );
    assert!(
        bytes(
            fixture::snapshot(),
            b"{\"jsonrpc\":\"2.0\",\"method\":\"ping\"}\n"
        )
        .is_empty()
    );
    assert!(
        bytes(
            fixture::snapshot(),
            b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n"
        )
        .is_empty()
    );
    assert!(bytes(fixture::snapshot(), b"{}").contains("EOF before newline"));
    let mut seed = 43_u64;
    for n in 0..512 {
        let mut data: Vec<u8> = (0..n % 96)
            .map(|_| {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                (seed >> 24) as u8
            })
            .collect();
        data.push(b'\n');
        assert_eq!(
            bytes(fixture::snapshot(), &data),
            bytes(fixture::snapshot(), &data)
        );
    }
    for depth in [127, 128, 256] {
        let deep = format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\",\"params\":{{\"nested\":{}0{}}}}}\n",
            "[".repeat(depth),
            "]".repeat(depth)
        );
        let _ = bytes(fixture::snapshot(), deep.as_bytes());
    }
}

#[test]
fn failed_initialization_cannot_restart_and_unique_alias_is_complete() {
    // Interface §3.1: a valid initialize envelope is one attempt, including
    // invalid parameters. Notifications never complete it before a success.
    for bad in [
        r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":[]}"#,
        r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{}}"#,
        r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25","protocolVersion":"2024-11-05"}}"#,
    ] {
        let result = transcript(fixture::snapshot(), &[bad, wire::READY, wire::INIT]);
        assert_eq!(
            result[1],
            fault("1", -32010, "Initialization already attempted")
        );
    }
    // Interface §4: exact lookup retains the complete record, not an alias
    // normalization or an inferred command. Empty alias is a supplied value.
    let literal: Value = serde_json::from_slice(fixture::BYTES).unwrap();
    let expected = format!(
        r#"{{"surrogate":{{"status":"declared","scenario":"fake-knowledge"}},"matching_evidence":{{"status":"unverified","contracts":["HC-188"]}},"status":"ok","index":0,"command":{}}}"#,
        literal["commands"][0]
    );
    for name in ["fake-a", ""] {
        let line = format!(
            r#"{{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{{"name":"studio_knowledge_command","arguments":{{"name":"{name}"}}}}}}"#
        );
        let replies = transcript(fixture::snapshot(), &[wire::INIT, wire::READY, &line]);
        assert_eq!(replies[1], wire::tool_result("5", &expected, false));
    }
}

#[test]
fn duplicate_parameter_error_contains_original_bytes_and_decoded_key() {
    // FB-9 / interface §3.2: evidence must show both conflicting spellings.
    let raw =
        r#"{"name":"studio_knowledge_search","arguments":{"query":"first","\u0071uery":"second"}}"#;
    let request = format!(r#"{{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{raw}}}"#);
    let replies = transcript(fixture::snapshot(), &[wire::INIT, wire::READY, &request]);
    let detail = json!({"reason":"DuplicateKey { key: \"query\" }","excerpt":raw.as_bytes()});
    let expected = format!(
        r#"{{"jsonrpc":"2.0","id":9,"error":{{"code":-32011,"message":"Duplicate object key","data":{{"surrogate":{{"status":"declared","scenario":"fake-knowledge"}},"detail":{detail}}}}}}}"#
    );
    assert_eq!(replies[1], expected);
}
