//! T020 integration-test-only stdio peer. No product target or feature.
use super::*;
use std::io::{self, BufRead, Write};
pub const ERROR: &str = r#"{"code":-32602,"message":"fixture error","data":{"n":184467440737095516160003},"extension":1e-999}"#;
fn send(text: &str) {
    let mut out = io::stdout().lock();
    writeln!(out, "{text}").unwrap();
    out.flush().unwrap();
}
fn response(id: &Value, key: &str, body: &str) {
    send(&format!(r#"{{"jsonrpc":"2.0","id":{id},"{key}":{body}}}"#));
}
fn receive(input: &mut impl BufRead, record: &mut impl Write) -> Option<Value> {
    let mut line = String::new();
    if input.read_line(&mut line).unwrap() == 0 {
        return None;
    }
    record.write_all(line.as_bytes()).unwrap();
    record.flush().unwrap();
    Some(serde_json::from_str(&line).unwrap())
}
fn close_stdout() {
    use windows::Win32::{
        Foundation::CloseHandle,
        System::Console::{GetStdHandle, STD_OUTPUT_HANDLE},
    };
    unsafe {
        CloseHandle(GetStdHandle(STD_OUTPUT_HANDLE).unwrap()).unwrap();
    }
}
fn seen() {
    send(r#"{"jsonrpc":"2.0","method":"fixture/request_seen"}"#);
}
#[test]
pub fn entry() {
    let Ok(plan) = std::env::var("MCP_T020_FIXTURE") else {
        return;
    };
    let plan: Value = serde_json::from_str(&plan).unwrap();
    let mut input = io::stdin().lock();
    let mut record = std::fs::File::create("received.jsonl").unwrap();
    let mut page = 0;
    let mut calls = 0;
    let mut initialized = false;
    while let Some(request) = receive(&mut input, &mut record) {
        let method = request["method"].as_str().unwrap();
        let id = &request["id"];
        match method {
            "initialize" => {
                assert!(!initialized);
                if plan["exit_initialize"] == true {
                    std::process::exit(7);
                }
                if plan["stdout_initialize"] == true {
                    close_stdout();
                    continue;
                }
                if plan["silence_initialize"] == true {
                    seen();
                    continue;
                }
                if plan["duplex"] == true {
                    send(r#"{"jsonrpc":"2.0","id":"peer-ping","method":"ping"}"#);
                    let Some(reply) = receive(&mut input, &mut record) else {
                        break;
                    };
                    assert_eq!(reply, json!({"jsonrpc":"2.0","id":"peer-ping","result":{}}));
                }
                if let Some(error) = plan["initialize_error"].as_str() {
                    response(id, "error", error);
                } else {
                    response(id, "result", plan["initialize"].as_str().unwrap());
                }
            }
            "notifications/initialized" => {
                assert!(!initialized);
                initialized = true;
            }
            "tools/list" | "tools/call" => {
                assert!(initialized, "tool request before initialized");
                let operation = if method == "tools/list" {
                    "list"
                } else {
                    "call"
                };
                if plan["fault_operation"] == operation {
                    match plan["fault"].as_str().unwrap() {
                        "error" => response(id, "error", ERROR),
                        "stdout" => close_stdout(),
                        "exit" => std::process::exit(7),
                        _ => panic!(),
                    }
                    continue;
                }
                if method == "tools/list" {
                    if let Some(mode) = plan["pagination"].as_str() {
                        let cursor = if mode == "repeat" {
                            "same".into()
                        } else {
                            format!("page-{page}")
                        };
                        let result = match mode {
                            "tools" => {
                                json!({"tools":vec![json!({"name":"x","inputSchema":{"type":"object"}}); 256],"nextCursor":cursor})
                            }
                            // < 256 KiB per frame, accumulated past 4 MiB; never
                            // allocate an input-sized unbounded stream in tests.
                            "bytes" => {
                                json!({"tools":[],"padding":"x".repeat(128 * 1024),"nextCursor":cursor})
                            }
                            _ => json!({"tools":[],"nextCursor":cursor}),
                        };
                        response(id, "result", &result.to_string());
                    } else {
                        response(
                            id,
                            "result",
                            plan["pages"][page].as_str().unwrap_or(r#"{"tools":[]}"#),
                        );
                    }
                    page += 1;
                } else {
                    calls += 1;
                    if plan["duplicate_methods"] == true {
                        send(r#"{"jsonrpc":"2.0","id":7,"method":"other","method":"ping"}"#);
                        send(r#"{"jsonrpc":"2.0","id":8,"method":"ping","method":"other"}"#);
                    }
                    if plan["exit_after_calls"]
                        .as_u64()
                        .is_some_and(|n| calls >= n)
                    {
                        std::process::exit(7);
                    }
                    if plan["exit_after_calls"].is_number() {
                        continue;
                    }
                    if plan["silence_call"] == true {
                        seen();
                        continue;
                    }
                    if plan["duplex"] == true {
                        send("fixture noise");
                        for method in [
                            "notifications/tools/list_changed",
                            "notifications/message",
                            "fixture/unknown",
                        ] {
                            send(
                                &json!({"jsonrpc":"2.0","method":method,"params":{"unknown":true}})
                                    .to_string(),
                            );
                        }
                        for (index, method) in [
                            "roots/list",
                            "sampling/createMessage",
                            "elicitation/create",
                            "fixture/method",
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            let peer_id = format!("peer-{index}");
                            send(
                                &json!({"jsonrpc":"2.0","id":peer_id,"method":method}).to_string(),
                            );
                            let Some(reply) = receive(&mut input, &mut record) else {
                                std::process::exit(0);
                            };
                            assert_eq!(reply["id"], peer_id);
                            assert_eq!(reply["error"]["code"], -32601);
                        }
                    }
                    response(
                        id,
                        "result",
                        plan["call"].as_str().unwrap_or(r#"{"content":[]}"#),
                    );
                }
            }
            _ => panic!("unexpected client message"),
        }
    }
    std::process::exit(0);
}
