#![allow(clippy::unwrap_used)]
use super::*;
use hbs_rpc::{Environment, Exit, Termination};

fn observed(report: &mut Report, text: &[u8]) -> Value {
    report.cli(
        "Fixture",
        &Query::Capabilities,
        Ok(Output {
            stdout: text.to_vec(),
            stderr: Vec::new(),
            exit: Exit { code: Some(0) },
        }),
    );
    serde_json::from_slice(&report.bytes("Fixture").unwrap()).unwrap()
}
fn tree(text: &str) -> Value {
    observed(&mut Report::new(), text.as_bytes())["stages"][0]["shape"].clone()
}

#[test]
fn shared_shape_fixture_has_order_duplicates_and_redacted_value_key() {
    let actual = tree(include_str!("../../fixtures/probe-input.json"));
    let expected: Value =
        serde_json::from_str(include_str!("../../fixtures/probe-shape.json")).unwrap();
    assert_eq!(actual, expected);
}

#[test]
fn ordered_duplicate_keys_and_exact_numeric_token_classes() {
    let value = tree(
        r#"{"b":null,"a":true,"\u0062":[1,-0,1.0,1e0,999999999999999999999999999999999999,1e9999,"secret"]}"#,
    );
    let fields = value["fields"].as_array().unwrap();
    assert_eq!(
        fields
            .iter()
            .map(|f| f["key"]["literal"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["b", "a", "b"]
    );
    assert_eq!(fields[2]["duplicate"], true);
    let array = &fields[2]["shape"];
    assert_eq!(array["count"], 7);
    assert_eq!(
        array["variants"],
        json!([
            {"shape":{"type":"integer"},"count":3},
            {"shape":{"type":"number"},"count":3},
            {"shape":{"type":"string"},"count":1}
        ])
    );
    assert_eq!(fields[0]["shape"]["type"], "null");
    assert_eq!(fields[1]["shape"]["type"], "boolean");
}

#[test]
fn invalid_bytes_and_multiple_documents_are_not_empty_objects() {
    for (bytes, utf8, json) in [
        (vec![255, 254], false, false),
        (b"{} {}".to_vec(), true, false),
        (b"not json".to_vec(), true, false),
        (Vec::new(), true, false),
    ] {
        let value = observed(&mut Report::new(), &bytes);
        let stage = &value["stages"][0];
        assert_eq!(stage["stdout_bytes"], bytes.len());
        assert_eq!(stage["stdout_utf8"], utf8);
        assert_eq!(stage["stdout_one_json"], json);
        assert!(stage.get("shape").is_none());
        assert!(value["privacy_limited"].as_bool().unwrap());
    }
}

#[test]
fn fixed_seed_private_values_and_keys_across_stages_never_escape() {
    // Small deterministic property corpus; no environment or personal data.
    let mut seed = 0x8922_55aa_u64;
    for index in 0..192 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let secret = match index % 3 {
            0 => format!("가짜전용-{seed:016x}"),
            1 => format!("C:/FAKE-ONLY/{seed:016x}/file"),
            _ => format!("987654321{seed:020}"),
        };
        let encoded = serde_json::to_string(&secret).unwrap();
        let mut report = Report::new();
        observed(
            &mut report,
            format!(r#"{{{encoded}:1,"value":{encoded}}}"#).as_bytes(),
        );
        let value = observed(
            &mut report,
            format!(r#"{{"later":{{{encoded}:[{encoded}]}}}}"#).as_bytes(),
        );
        let output = serde_json::to_string(&value).unwrap();
        assert!(!output.contains(&secret));
        assert!(!output.contains(&encoded));
        assert!(output.contains("StringValue"));
        let names = value["disclosed_names"].as_array().unwrap();
        assert!(names.iter().all(|n| n.as_str() != Some(&secret)));
    }
}

#[test]
fn values_beyond_shape_depth_and_node_limits_still_redact_keys() {
    let secret = "FAKE-ONLY-deep-secret";
    let deep = format!("{}\"{secret}\"{}", "[".repeat(80), "]".repeat(80));
    let input = format!(r#"{{"{secret}":1,"deep":{deep}}}"#);
    let output = serde_json::to_string(&tree(&input)).unwrap();
    assert!(!output.contains(secret));
    assert!(output.contains("Depth"));
    let wide = format!(
        r#"{{"FAKE-ONLY-late":1,"values":[{},"FAKE-ONLY-late"]}}"#,
        vec!["0"; 2200].join(",")
    );
    let output = serde_json::to_string(&tree(&wide)).unwrap();
    assert!(!output.contains("FAKE-ONLY-late"));
    assert!(output.contains("omitted_elements"));
}

#[test]
fn large_arrays_count_repeated_shapes_and_bound_distinct_shapes() {
    let array = tree(&format!("[{}]", vec!["null"; 1000].join(",")));
    assert_eq!(array["count"], 1000);
    assert_eq!(
        array["variants"],
        json!([{"shape":{"type":"null"},"count":1000}])
    );
    let input = format!(
        "[{}]",
        (0..40)
            .map(|i| format!(r#"{{"key{i}":false}}"#))
            .collect::<Vec<_>>()
            .join(",")
    );
    let array = tree(&input);
    assert_eq!(array["count"], 40);
    assert_eq!(
        array["variants"].as_array().unwrap().len(),
        MAX_ARRAY_SHAPES
    );
    assert_eq!(array["omitted_elements"], 24);
}

#[test]
fn report_budget_omits_details_without_losing_stage_errors() {
    let input = format!(
        "{{{}}}",
        (0..900)
            .map(|i| format!("\"key{i:04}{}\":null", "x".repeat(180)))
            .collect::<Vec<_>>()
            .join(",")
    );
    let mut report = Report::new();
    for _ in 0..6 {
        report.cli(
            "Fixture",
            &Query::Capabilities,
            Ok(Output {
                stdout: input.as_bytes().to_vec(),
                stderr: Vec::new(),
                exit: Exit { code: Some(0) },
            }),
        );
    }
    let bytes = report.bytes("Finished").unwrap();
    assert!(bytes.len() <= MAX_REPORT_BYTES);
    let value: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(value["report_size_limited"], true);
    assert_eq!(value["stages"].as_array().unwrap().len(), 6);
    assert_eq!(value["stages"][0]["details_omitted"], "ReportBytes");
}

#[test]
fn mcp_whitelist_excludes_descriptions_versions_defaults_and_private_aliases() {
    let mut report = Report::new();
    report.message("McpInitialize",r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":{"name":"FAKE-ONLY-server","version":"FAKE-ONLY-version"}}}"#,true);
    report.message("McpListTools",r#"{"jsonrpc":"2.0","id":2,"result":{"tools":[{"name":"fake_query","description":"FAKE-ONLY-description","inputSchema":{"type":"object","properties":{"path":{"type":"string","default":"FAKE-ONLY-default"},"FAKE-ONLY-description":{"type":"number"}},"required":["path"]}}]}}"#,false);
    let bytes = report.bytes("McpClose").unwrap();
    let text = std::str::from_utf8(&bytes).unwrap();
    for private in [
        "FAKE-ONLY-server",
        "FAKE-ONLY-version",
        "FAKE-ONLY-description",
        "FAKE-ONLY-default",
    ] {
        assert!(!text.contains(private));
    }
    let value: Value = serde_json::from_slice(&bytes).unwrap();
    let names = value["disclosed_names"].as_array().unwrap();
    for allowed in [
        "fake_query",
        "path",
        "2025-11-25",
        "object",
        "string",
        "number",
    ] {
        assert!(names.contains(&json!(allowed)), "{allowed}");
    }
    assert!(text.contains("StringValue"));
    assert!(!text.contains("stdout_bytes"));
}

#[test]
fn prior_private_values_override_mcp_name_allowlist() {
    let mut report = Report::new();
    observed(&mut report, br#"{"secret":"fake_query"}"#);
    report.message("McpListTools",r#"{"jsonrpc":"2.0","id":2,"result":{"tools":[{"name":"fake_query","inputSchema":{"type":"object"}}]}}"#,false);
    assert!(
        !std::str::from_utf8(&report.bytes("Finished").unwrap())
            .unwrap()
            .contains("fake_query")
    );
}

#[test]
fn first_command_is_unambiguous_and_does_not_require_other_valid_entries() {
    let raw: &RawValue =
        serde_json::from_str(r#"{"commands":[{"name":"FAKE-FIRST"},{"name":"a","name":"b"}]}"#)
            .unwrap();
    assert_eq!(
        wire::probe_first_command(raw).as_deref(),
        Some("FAKE-FIRST")
    );
    let raw: &RawValue =
        serde_json::from_str(r#"{"commands":[{"name":"a","name":"b"},{"name":"FAKE-SECOND"}]}"#)
            .unwrap();
    assert_eq!(
        wire::probe_first_command(raw).as_deref(),
        Some("FAKE-SECOND")
    );
}

#[test]
fn query_specs_are_exact_read_only_commands_with_cooperative_termination() {
    let queries = [
        (Query::Capabilities, vec!["capabilities", "--json"]),
        (Query::Catalog, vec!["catalog", "--json"]),
        (Query::KbStatus, vec!["kb", "status", "--json"]),
        (
            Query::KbGet {
                id: KbId::for_command("FAKE-FIRST"),
            },
            vec!["kb", "get", "cmd:FAKE-FIRST", "--json"],
        ),
        (
            wire::probe_search("FAKE-FIRST".into()),
            vec![
                "kb",
                "search",
                "FAKE-FIRST",
                "--kind",
                "command",
                "--top-k",
                "1",
                "--json",
            ],
        ),
    ];
    for (query, args) in queries {
        let spec = wire::launch(
            "C:/FAKE-ONLY/peer.exe".into(),
            "C:/FAKE-ONLY/work".into(),
            &query,
        );
        assert_eq!(
            spec.args,
            args.iter().map(OsString::from).collect::<Vec<_>>()
        );
        assert_eq!(spec.termination, Termination::Cooperative);
        assert!(matches!(
            spec.environment,
            Environment::InheritAndOverride(_)
        ));
    }
    let spec = wire::inspect_launch("C:/FAKE-ONLY/peer.exe".into(), "C:/FAKE-ONLY/work".into());
    assert_eq!(
        spec.args,
        ["mcp", "serve", "--workspace", "C:/FAKE-ONLY/work"].map(OsString::from)
    );
    assert_eq!(spec.termination, Termination::Cooperative);
}

#[test]
fn privacy_saturation_and_long_names_are_explicit_and_bounded() {
    let mut privacy = Privacy::default();
    let raw = serde_json::to_string(
        &(0..8300)
            .map(|n| format!("FAKE-ONLY-{n}"))
            .collect::<Vec<_>>(),
    )
    .unwrap();
    privacy.observe(&raw, &[]);
    assert!(privacy.saturated());
    assert_eq!(
        privacy.name("unrelated", true),
        json!({"redacted":"PrivacyLimit"})
    );
    let privacy = Privacy::default();
    assert_eq!(
        privacy.name(&"x".repeat(257), true),
        json!({"redacted":"NameBytes"})
    );
    assert_eq!(
        privacy.name(&"x".repeat(256), true)["literal"],
        "x".repeat(256)
    );
}

#[test]
fn same_mcp_value_in_private_position_is_not_allowed_by_another_occurrence() {
    let mut report = Report::new();
    report.message("McpListTools",r#"{"jsonrpc":"2.0","id":2,"result":{"tools":[{"name":"FAKE-ONLY-hidden","description":"FAKE-ONLY-hidden","inputSchema":{"type":"object","properties":{"FAKE-ONLY-hidden":{"type":"string"}},"required":["FAKE-ONLY-hidden"]}}]}}"#,false);
    assert!(
        !std::str::from_utf8(&report.bytes("McpClose").unwrap())
            .unwrap()
            .contains("FAKE-ONLY-hidden")
    );
}

#[test]
fn schema_metadata_distinguishes_duplicate_keys_from_non_objects() {
    let mut report = Report::new();
    report.message("McpListTools",r#"{"jsonrpc":"2.0","id":2,"result":{"tools":[{"name":"fake_query","inputSchema":{"type":"object","properties":{"a":{"type":"string"},"a":{"type":"integer"}}}},{"name":"fake_other","inputSchema":{"properties":false}}]}}"#,false);
    let value: Value = serde_json::from_slice(&report.bytes("McpClose").unwrap()).unwrap();
    let tools = &value["stages"][0]["metadata"]["tools"];
    assert_eq!(tools[0]["input"]["properties"]["failure"], "DuplicateKey");
    assert_eq!(tools[1]["input"]["properties"]["failure"], "ExpectedObject");
}

#[test]
fn checkpoints_remain_readable_while_pending_and_remove_old_tail_after_redaction() {
    use std::{future::Future, task::Context};
    let target = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("target");
    let root = (0..)
        .find_map(|suffix| {
            let path = target.join(format!("T089-checkpoint-{}-{suffix}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => Some(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => None,
                Err(e) => panic!("reserve own directory: {e}"),
            }
        })
        .unwrap();
    let path = root.join("report.json");
    let mut file = File::create_new(&path).unwrap();
    let mut report = Report::new();
    observed(&mut report, br#"{"FAKE-ONLY-name-before-later-value":1}"#);
    report.save(&mut file, "McpClose").unwrap();
    let before = fs::read(&path).unwrap();
    // No child or sleep: the persisted checkpoint must not depend on the next
    // operation completing. Actual double scenarios all exit at stdin EOF.
    let mut pending = std::pin::pin!(std::future::pending::<()>());
    assert!(
        pending
            .as_mut()
            .poll(&mut Context::from_waker(futures::task::noop_waker_ref()))
            .is_pending()
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    let value: Value = serde_json::from_slice(&before).unwrap();
    assert_eq!(value["complete"], false);
    assert_eq!(value["active"], "McpClose");
    report
        .privacy
        .observe(r#""FAKE-ONLY-name-before-later-value""#, &[]);
    report.save(&mut file, "McpClose").unwrap();
    let after = fs::read(&path).unwrap();
    assert!(after.len() < before.len());
    assert!(
        !std::str::from_utf8(&after)
            .unwrap()
            .contains("FAKE-ONLY-name-before-later-value")
    );
    serde_json::from_slice::<Value>(&after).unwrap();
    drop(file);
    fs::remove_dir_all(root).unwrap();
}
