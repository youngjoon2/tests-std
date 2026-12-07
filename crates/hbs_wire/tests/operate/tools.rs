//! The MCP side of the operation server (6.5, 6.6): the handshake's result, the tool list, the
//! reading of `tools/call` and the request it becomes, the tool results, and the errors.

use super::{Line, case_lines, heads, member_text};
use hbs_wire::WireError;
use hbs_wire::knowledge::mcp;
use hbs_wire::operate::{
    BenchStart, ChannelFault, ChannelMessage, DebugAction, LookSetting, MCP_ID_BYTES, OperateError,
    Operation, RecordFormat, RequestId, RunTargetChoice, ServerFault, SettingInput,
    SimulationStart, TOOL_COUNT, channel_closed_result, check_mcp_id, decode_channel_line,
    decode_outcome, encode_request, initialize, operation_of_tool_call, tool_call_fault, tool_list,
    tool_result,
};
use serde_json::Value;
use serde_json::value::RawValue;

fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|error| panic!("{error}: {text}"))
}

fn is_tool_call(line: &Line) -> bool {
    line.head == "a>" && json(line.body)["method"] == "tools/call"
}

/// The tool list is the `tools/list` result of `look.operate`, byte for byte: the thirty-five
/// tools in the table's order with their sentences and closed schemas. Catches a tool out of
/// order, a schema member of another spelling or order (`minLength`, `minimum`, `enum`,
/// `required`), a `required` list written for a tool without one, and a sentence changed.
#[test]
fn the_tool_list_is_the_hand_references_bytes() {
    let reply = case_lines("look")
        .into_iter()
        .find(|line| line.head == "a<" && line.body.contains("\"tools\":["))
        .unwrap();
    let list = tool_list().unwrap();
    assert_eq!(list.get(), member_text(reply.body, "result"));
    let tools = json(list.get())["tools"].as_array().unwrap().len();
    assert_eq!(tools, TOOL_COUNT);
}

/// The handshake's result is the reference's: contract 41's negotiation with this server's
/// name, its version and the instructions. Catches the knowledge server's name or instructions
/// left in, and the members put in another order.
#[test]
fn the_handshake_result_is_the_references() {
    let call = case_lines("look")
        .into_iter()
        .find(|line| line.head == "a>" && json(line.body)["method"] == "initialize")
        .unwrap();
    let reply = case_lines("look")
        .into_iter()
        .find(|line| line.head == "a<" && line.body.contains("\"serverInfo\""))
        .unwrap();
    let params = RawValue::from_string(member_text(call.body, "params").to_owned()).unwrap();
    let params = mcp::params(Some(&params)).unwrap();
    let result = initialize(&params, "*").unwrap();
    assert_eq!(
        serde_json::to_string(&result).unwrap(),
        member_text(reply.body, "result")
    );
}

/// Every `tools/call` of the references reads into the operation whose request is the next
/// `p>` line of its reference, or is refused before the app as the next `a<` error says:
/// `unknown_tool` with the name, `invalid_params` for `"file":3`. Catches an argument read
/// under another name, a request written with its arguments reordered, a call that reaches the
/// app though its name is not in the table, and a refusal of another code or data.
#[test]
fn every_tool_call_becomes_the_references_request_or_its_error() {
    let (mut passed, mut refused) = (0, 0);
    for (case, _) in super::OPERATE {
        let lines = case_lines(case);
        for (at, line) in lines.iter().enumerate() {
            if !is_tool_call(line) {
                continue;
            }
            let next = lines[at + 1];
            let params = member_text(line.body, "params");
            match operation_of_tool_call(params) {
                Ok(operation) => {
                    passed += 1;
                    if next.head != "p>" {
                        // The channel has ended: the server answers channel_closed itself.
                        assert_eq!(case, "channel-closed", "{case}:{}", line.number);
                        continue;
                    }
                    let ChannelMessage::Request { id, .. } =
                        decode_channel_line(next.body.as_bytes()).unwrap()
                    else {
                        panic!("{case}:{}: not a request", next.number);
                    };
                    assert_eq!(
                        encode_request(&id, &operation).as_deref(),
                        Ok(next.body),
                        "{case}:{}",
                        line.number
                    );
                }
                Err(error) => {
                    refused += 1;
                    assert_eq!(next.head, "a<", "{case}:{}", line.number);
                    let call_id = RawValue::from_string(json(line.body)["id"].to_string()).unwrap();
                    assert_eq!(
                        mcp::failure(Some(&call_id), tool_call_fault(&error)),
                        next.body,
                        "{case}:{}",
                        line.number
                    );
                }
            }
        }
    }
    assert_eq!(
        passed, 26,
        "the tool calls of the references the server passes on"
    );
    assert_eq!(refused, 3, "unavailable refuses three calls");
    assert_eq!(
        operation_of_tool_call(r#"{"name":"start_simulation","arguments":{"file":3}}"#),
        Err(OperateError::Wire(WireError::WrongType { field: "file" }))
    );
    assert_eq!(
        operation_of_tool_call(
            r#"{"name":"install_pack","arguments":{"folder":"C:\\EXAMPLE\\pack","place":"project"}}"#
        ),
        Err(OperateError::UnknownTool("install_pack".to_owned()))
    );
}

/// Every tool result of the references carries, as its one text, the result object the app
/// wrote for that call (or the server's own `channel_closed`), and is an error exactly when the
/// outcome is not `performed`; written with contract 41's envelope it is the reference's line.
/// Catches a tool result that rewrites the app's bytes, an `isError` of the other sense, a
/// `channel_closed` with other words, and a body contract 41's writer would not carry byte for
/// byte.
#[test]
fn every_tool_result_is_the_apps_result_as_its_text() {
    let mut checked = 0;
    for (case, _) in super::OPERATE {
        let results = heads(case, "p<")
            .into_iter()
            .filter(|line| line.contains("\"outcome\""))
            .map(|line| member_text(line, "result"))
            .collect::<Vec<_>>();
        for line in heads(case, "a<") {
            if !line.contains("\"content\":") {
                continue;
            }
            checked += 1;
            let result = member_text(line, "result");
            let body = json(result);
            let text = body["content"][0]["text"].as_str().unwrap();
            let call_id = RawValue::from_string(json(line)["id"].to_string()).unwrap();
            if json(text)["outcome"] == "channel_closed" {
                let closed = channel_closed_result().unwrap();
                assert_eq!(closed.get(), result, "{case}");
                assert_eq!(mcp::success(&call_id, &json(closed.get())), line, "{case}");
                continue;
            }
            assert!(
                results.contains(&text),
                "{case}: {text} is no result of the app"
            );
            let outcome = decode_outcome(text).unwrap();
            let written = tool_result(&outcome).unwrap();
            assert_eq!(written.get(), result, "{case}");
            assert_eq!(body["isError"], Value::Bool(outcome.is_error()), "{case}");
            // The whole line as the server writes it with contract 41's envelope.
            assert_eq!(mcp::success(&call_id, &json(written.get())), line, "{case}");
        }
    }
    assert_eq!(checked, 24, "the tool results of the references");
}

/// The server's handshake errors are the references' lines: `-32021 channel_unavailable` with
/// the refusal as `detail`, `-32020 ticket_unavailable` with the cause. Catches another code,
/// another message, or the detail outside `data.detail`.
#[test]
fn the_servers_handshake_errors_are_the_references() {
    let id = RawValue::from_string("1".to_owned()).unwrap();
    assert_eq!(
        mcp::failure(
            Some(&id),
            ServerFault::GreetingRefused(ChannelFault::TicketRefused).fault()
        ),
        heads("ticket-refused", "a<")[0]
    );
    assert_eq!(
        mcp::failure(
            Some(&id),
            ServerFault::TicketUnavailable {
                detail: "*".to_owned()
            }
            .fault()
        ),
        heads("ticket-unavailable", "a<")[0]
    );
    assert_eq!(
        mcp::failure(
            Some(&id),
            ServerFault::ChannelUnavailable {
                detail: "The system cannot find the file specified.".to_owned()
            }
            .fault()
        ),
        r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32021,"message":"channel_unavailable","data":{"detail":"The system cannot find the file specified."}}}"#
    );
}

/// One hand-written call of every operation with all its arguments, the operation it is and the
/// request arguments the server passes on. Catches an argument of any of the thirty-five read
/// under another name or into another field, an optional argument dropped, and the written
/// order of the arguments not the table's.
#[test]
fn every_operation_reads_from_its_call_and_is_passed_on_as_written() {
    let file = || "tests/a.hbt".to_owned();
    let cases: Vec<(&str, &str, Operation)> = vec![
        ("get_state", "{}", Operation::GetState),
        (
            "list_tests",
            r#"{"file":"tests/a.hbt"}"#,
            Operation::ListTests { file: Some(file()) },
        ),
        (
            "get_diagnostics",
            r#"{"file":"tests/a.hbt"}"#,
            Operation::GetDiagnostics { file: Some(file()) },
        ),
        (
            "get_plan",
            r#"{"file":"tests/a.hbt","profile":"board"}"#,
            Operation::GetPlan {
                file: file(),
                profile: Some("board".to_owned()),
            },
        ),
        ("get_run", "{}", Operation::GetRun),
        (
            "list_records",
            r#"{"offset":64}"#,
            Operation::ListRecords { offset: Some(64) },
        ),
        (
            "get_record",
            r#"{"id":"20261127T000000Z-1","offset":32}"#,
            Operation::GetRecord {
                id: "20261127T000000Z-1".to_owned(),
                offset: Some(32),
            },
        ),
        ("list_packs", "{}", Operation::ListPacks),
        ("list_profiles", "{}", Operation::ListProfiles),
        ("list_benches", "{}", Operation::ListBenches),
        (
            "open_folder",
            r#"{"path":"C:\\EXAMPLE\\example"}"#,
            Operation::OpenFolder {
                path: r"C:\EXAMPLE\example".to_owned(),
            },
        ),
        (
            "new_project",
            r#"{"folder":"C:\\EXAMPLE\\projects","project":"bench_a","profile":"board_a"}"#,
            Operation::NewProject {
                folder: r"C:\EXAMPLE\projects".to_owned(),
                project: "bench_a".to_owned(),
                profile: "board_a".to_owned(),
            },
        ),
        (
            "open_example",
            r#"{"folder":"C:\\EXAMPLE"}"#,
            Operation::OpenExample {
                folder: r"C:\EXAMPLE".to_owned(),
            },
        ),
        (
            "open_document",
            r#"{"path":"tests/a.hbt"}"#,
            Operation::OpenDocument { path: file() },
        ),
        (
            "new_test",
            r#"{"path":"tests/a.hbt"}"#,
            Operation::NewTest { path: file() },
        ),
        (
            "save_document",
            r#"{"path":"tests/a.hbt"}"#,
            Operation::SaveDocument { path: file() },
        ),
        (
            "import_test",
            r#"{"source":"legacy/a.csv","target":"tests/a.hbt"}"#,
            Operation::ImportTest {
                source: "legacy/a.csv".to_owned(),
                target: file(),
            },
        ),
        (
            "export_test",
            r#"{"source":"tests/a.hbt","target":"out/a.csv"}"#,
            Operation::ExportTest {
                source: file(),
                target: "out/a.csv".to_owned(),
            },
        ),
        (
            "export_record",
            r#"{"id":"20261127T000000Z-1","format":"lines","path":"out/a.csv"}"#,
            Operation::ExportRecord {
                id: "20261127T000000Z-1".to_owned(),
                format: RecordFormat::Lines,
                path: "out/a.csv".to_owned(),
            },
        ),
        (
            "set_setting",
            r#"{"key":"ui_font_size","value":14}"#,
            Operation::SetSetting {
                key: LookSetting::UiFontSize,
                value: SettingInput::Integer(14),
            },
        ),
        (
            "set_setting",
            r#"{"key":"theme_mode","value":"dark"}"#,
            Operation::SetSetting {
                key: LookSetting::ThemeMode,
                value: SettingInput::Text("dark".to_owned()),
            },
        ),
        (
            "choose_dut",
            r#"{"profile":"board"}"#,
            Operation::ChooseDut {
                profile: "board".to_owned(),
            },
        ),
        (
            "choose_bench",
            r#"{"bench":"desk1"}"#,
            Operation::ChooseBench {
                bench: "desk1".to_owned(),
            },
        ),
        (
            "choose_target",
            r#"{"target":"bench"}"#,
            Operation::ChooseTarget {
                target: RunTargetChoice::Bench,
            },
        ),
        (
            "start_simulation",
            r#"{"file":"tests/a.hbt","test":"T1","tag":"smoke","profile":"board","debug":true}"#,
            Operation::StartSimulation(SimulationStart {
                file: file(),
                test: Some("T1".to_owned()),
                tag: Some("smoke".to_owned()),
                profile: Some("board".to_owned()),
                debug: true,
            }),
        ),
        (
            "debug_control",
            r#"{"action":"step_out"}"#,
            Operation::DebugControl {
                action: DebugAction::StepOut,
            },
        ),
        (
            "set_breakpoint",
            r#"{"file":"tests/a.hbt","line":12,"on":false}"#,
            Operation::SetBreakpoint {
                file: file(),
                line: 12,
                on: false,
            },
        ),
        (
            "replay_plan",
            r#"{"file":"tests/a.hbt","profile":"board"}"#,
            Operation::ReplayPlan {
                file: file(),
                profile: Some("board".to_owned()),
            },
        ),
        (
            "bench_discover",
            r#"{"driver":"std","transport":"serial"}"#,
            Operation::BenchDiscover {
                driver: "std".to_owned(),
                transport: "serial".to_owned(),
            },
        ),
        ("bench_connect", "{}", Operation::BenchConnect),
        ("bench_preflight", "{}", Operation::BenchPreflight),
        (
            "start_bench_run",
            r#"{"file":"tests/a.hbt","test":"T1","tag":"smoke","debug":true}"#,
            Operation::StartBenchRun(BenchStart {
                file: file(),
                test: Some("T1".to_owned()),
                tag: Some("smoke".to_owned()),
                debug: true,
            }),
        ),
        ("bench_close", "{}", Operation::BenchClose),
        ("stop_run", "{}", Operation::StopRun),
        ("pause_run", "{}", Operation::PauseRun),
        ("make_safe", "{}", Operation::MakeSafe),
    ];
    let mut rows: Vec<usize> = cases.iter().map(|(_, _, op)| op.index()).collect();
    rows.sort_unstable();
    rows.dedup();
    assert_eq!(rows, (0..TOOL_COUNT).collect::<Vec<_>>());
    let id = RequestId("op:7".to_owned());
    for (name, arguments, expected) in cases {
        let call = format!(r#"{{"name":"{name}","arguments":{arguments}}}"#);
        assert_eq!(
            operation_of_tool_call(&call),
            Ok(expected.clone()),
            "{call}"
        );
        let line = format!(
            r#"{{"jsonrpc":"2.0","id":"op:7","method":"operate.request","params":{{"operation":"{name}","arguments":{arguments}}}}}"#
        );
        assert_eq!(encode_request(&id, &expected).as_deref(), Ok(line.as_str()));
        assert_eq!(
            decode_channel_line(line.as_bytes()),
            Ok(ChannelMessage::Request {
                id: id.clone(),
                operation: expected
            })
        );
    }
}

/// A call reads as MCP has it: no `arguments` is the empty object, `_meta` is taken and
/// dropped, `debug` false is not passed on. Catches a reader that needs `arguments`, refuses
/// `_meta`, or passes a false `debug` on to the app.
#[test]
fn a_call_reads_as_mcp_has_it() {
    assert_eq!(
        operation_of_tool_call(r#"{"name":"get_state"}"#),
        Ok(Operation::GetState)
    );
    assert_eq!(
        operation_of_tool_call(
            r#"{"name":"get_state","arguments":{},"_meta":{"progressToken":1}}"#
        ),
        Ok(Operation::GetState)
    );
    assert_eq!(
        operation_of_tool_call(r#"{"name":"get_state","_meta":1}"#),
        Err(OperateError::Wire(WireError::WrongType { field: "_meta" }))
    );
    assert_eq!(
        operation_of_tool_call(r#"{"name":"save_document"}"#),
        Err(OperateError::Wire(WireError::Missing { field: "path" }))
    );
    assert_eq!(
        operation_of_tool_call(r#"{"name":"get_state","arguments":{},"extra":1}"#),
        Err(OperateError::UnknownMember("extra".to_owned()))
    );
    let call = r#"{"name":"start_simulation","arguments":{"file":"a.hbt","debug":false}}"#;
    let operation = operation_of_tool_call(call).unwrap();
    assert_eq!(
        encode_request(&RequestId("op:2".to_owned()), &operation).as_deref(),
        Ok(
            r#"{"jsonrpc":"2.0","id":"op:2","method":"operate.request","params":{"operation":"start_simulation","arguments":{"file":"a.hbt"}}}"#
        )
    );
}

/// A valid value of one property of a hand schema.
fn valid(schema: &Value) -> Value {
    if let Some(choices) = schema["enum"].as_array() {
        return choices[0].clone();
    }
    match &schema["type"] {
        Value::String(kind) if kind == "string" => Value::String("x".to_owned()),
        Value::String(kind) if kind == "integer" => schema["minimum"].clone(),
        Value::String(kind) if kind == "boolean" => Value::Bool(true),
        Value::Array(_) => Value::String("x".to_owned()),
        other => panic!("no value for {other}"),
    }
}

/// The values a property's schema refuses (each is refused as `WrongType` of the property).
fn invalid(schema: &Value) -> Vec<Value> {
    let mut cases = vec![Value::Array(Vec::new())];
    if schema["enum"].is_array() {
        cases.push(Value::String("other".to_owned()));
    }
    if schema["minLength"] == 1 {
        cases.push(Value::String(String::new()));
    }
    if let Some(minimum) = schema["minimum"].as_i64() {
        cases.push(Value::from(minimum - 1));
        cases.push(Value::from(1.5));
    }
    if schema["type"] == "boolean" {
        cases.push(Value::String("true".to_owned()));
    }
    cases
}

/// Whether `result` is the refusal `kind` (`Missing`, `WrongType`) of the property `property`.
fn refused_as(result: &Result<Operation, OperateError>, kind: &str, property: &str) -> bool {
    match result {
        Err(OperateError::Wire(WireError::Missing { field })) => {
            kind == "missing" && *field == property
        }
        Err(OperateError::Wire(WireError::WrongType { field })) => {
            kind == "wrong" && *field == property
        }
        _ => false,
    }
}

/// The tools' schemas in the hand reference are what the reader holds, case by case for every
/// property of every tool: a call with valid values reads; each required property left out is
/// `Missing`; each property given an array, a spelling outside its `enum`, an empty text where
/// `minLength` is 1, a number under its `minimum` or a fraction, or a text for a boolean is
/// `WrongType` of that property; an extra property is `UnknownMember`. Catches a reader whose
/// table drifts from the list the agent sees: a property it does not know, a bound it does not
/// keep, a required one it lets pass.
#[test]
fn the_reader_keeps_every_schema_of_the_hand_tool_list() {
    let reply = case_lines("look")
        .into_iter()
        .find(|line| line.head == "a<" && line.body.contains("\"tools\":["))
        .unwrap();
    let list = json(member_text(reply.body, "result"));
    let mut seen = 0;
    for tool in list["tools"].as_array().unwrap() {
        let name = tool["name"].as_str().unwrap();
        let schema = &tool["inputSchema"];
        let properties = schema["properties"].as_object().unwrap();
        let required: Vec<&str> = schema["required"]
            .as_array()
            .map(|names| names.iter().map(|n| n.as_str().unwrap()).collect())
            .unwrap_or_default();
        let mut arguments = serde_json::Map::new();
        for (property, kind) in properties {
            arguments.insert(property.clone(), valid(kind));
        }
        let call = |arguments: &serde_json::Map<String, Value>| {
            operation_of_tool_call(
                &serde_json::json!({"name": name, "arguments": arguments}).to_string(),
            )
        };
        assert!(call(&arguments).is_ok(), "{name}: {:?}", call(&arguments));
        for (property, kind) in properties {
            if required.contains(&property.as_str()) {
                let mut without = arguments.clone();
                without.remove(property);
                let result = call(&without);
                assert!(
                    refused_as(&result, "missing", property),
                    "{name}.{property}: {result:?}"
                );
            }
            for value in invalid(kind) {
                let mut bad = arguments.clone();
                bad.insert(property.clone(), value.clone());
                let result = call(&bad);
                assert!(
                    refused_as(&result, "wrong", property),
                    "{name}.{property} = {value}: {result:?}"
                );
            }
            seen += 1;
        }
        let mut extra = arguments.clone();
        extra.insert("extra".to_owned(), Value::Bool(true));
        assert_eq!(
            call(&extra),
            Err(OperateError::UnknownMember("arguments.extra".to_owned())),
            "{name}"
        );
    }
    assert_eq!(seen, 44, "the properties of the thirty-five schemas");
}

/// The MCP request id bound (judgment W4): an id of 256 bytes of JSON is taken, one of 257 is
/// refused with -32600 and its cause, a line that answers no id, written by hand. Catches a
/// bound off by one, an id measured without its quotes, and a refusal of another code, message
/// or data, or one that echoes the long id.
#[test]
fn a_tool_call_with_an_id_over_the_bound_is_refused_before_the_app() {
    assert_eq!(MCP_ID_BYTES, 256);
    let fitting = format!("\"{}\"", "x".repeat(254));
    assert_eq!(fitting.len(), 256);
    assert_eq!(check_mcp_id(&fitting), Ok(()));
    let number = "9".repeat(256);
    assert_eq!(check_mcp_id(&number), Ok(()));
    let over = format!("\"{}\"", "x".repeat(255));
    assert_eq!(over.len(), 257);
    let refusal = check_mcp_id(&over);
    assert_eq!(refusal, Err(ServerFault::RequestIdTooLong { bytes: 257 }));
    let fault = refusal.err().map(|fault| fault.fault()).unwrap();
    assert_eq!(
        mcp::failure(None, fault),
        r#"{"jsonrpc":"2.0","id":null,"error":{"code":-32600,"message":"request_id_limit","data":{"detail":"The request id is 257 bytes of JSON; the bound is 256 bytes"}}}"#
    );
}

/// Package UXR-W3I (ADR 0072 decision 1, ACC-7.43): revoking an unattended permit is a person's
/// alone, so the operation table has no tool that names a permit and a call of one is
/// `unknown_tool` before its arguments are read (the server's reply, contract 59 6.5); the table
/// keeps its thirty-five tools. Catches a permit tool added to the AI's table or a revoke that
/// an AI's call would reach.
#[test]
fn no_tool_lists_or_revokes_a_permit() {
    assert_eq!(hbs_wire::operate::OPERATIONS.len(), TOOL_COUNT);
    assert_eq!(TOOL_COUNT, 35);
    for spec in hbs_wire::operate::OPERATIONS {
        assert!(!spec.name.contains("permit"), "{}", spec.name);
    }
    for (name, call) in [
        (
            "revoke_permit",
            r#"{"name":"revoke_permit","arguments":{"permit":"example_permit"}}"#,
        ),
        ("list_permits", r#"{"name":"list_permits","arguments":{}}"#),
        (
            "manage_permit",
            r#"{"name":"manage_permit","arguments":{"operation":"revoke","permit":3}}"#,
        ),
    ] {
        let refused = operation_of_tool_call(call);
        assert_eq!(refused, Err(OperateError::UnknownTool(name.to_owned())));
        let fault = tool_call_fault(&refused.unwrap_err());
        assert_eq!((fault.code, fault.message), (-32602, "unknown_tool"));
    }
}

/// Package UXR-W3O (ADR 0072 decision 4, ACC-7.50): a pack's conformance test starts driver
/// processes and changes this PC's verification levels, and it is a person's: the operation
/// table has no tool for it (nor one that allows a pack), and a call of one is `unknown_tool`
/// before its arguments are read. Catches such a tool added to the AI's table.
#[test]
fn no_tool_runs_a_conformance_test_or_allows_a_pack() {
    assert_eq!(hbs_wire::operate::OPERATIONS.len(), TOOL_COUNT);
    for spec in hbs_wire::operate::OPERATIONS {
        for word in ["conformance", "test_pack", "pack_test", "enable", "allow"] {
            assert!(!spec.name.contains(word), "{}", spec.name);
        }
    }
    for (name, call) in [
        (
            "test_pack",
            r#"{"name":"test_pack","arguments":{"pack":3}}"#,
        ),
        (
            "manage_pack",
            r#"{"name":"manage_pack","arguments":{"operation":"test"}}"#,
        ),
        (
            "conformance_test",
            r#"{"name":"conformance_test","arguments":{}}"#,
        ),
    ] {
        let refused = operation_of_tool_call(call);
        assert_eq!(refused, Err(OperateError::UnknownTool(name.to_owned())));
        let fault = tool_call_fault(&refused.unwrap_err());
        assert_eq!((fault.code, fault.message), (-32602, "unknown_tool"));
    }
}
