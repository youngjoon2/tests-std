//! Synthetic scripted ACP peer. No product protocol constructors are used.
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};

fn send(text: &str) {
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{text}").unwrap();
    stdout.flush().unwrap();
}
fn response(id: &Value, field: &str, body: &str) {
    send(&format!(
        r#"{{"jsonrpc":"2.0","id":{id},"{field}":{body}}}"#
    ));
}
fn receive(input: &mut impl BufRead, journal: &mut impl Write) -> Option<Value> {
    let mut line = String::new();
    if input.read_line(&mut line).unwrap() == 0 {
        return None;
    }
    journal.write_all(line.as_bytes()).unwrap();
    journal.flush().unwrap();
    Some(serde_json::from_str(&line).unwrap())
}

#[test]
pub fn entry() {
    // The parent chooses this test by name and supplies a plan in its own target
    // directory. Ordinary cargo test runs never find that file in crate cwd.
    let Ok(bytes) = std::fs::read("acp-fixture-plan.json") else {
        return;
    };
    let plan: Value = serde_json::from_slice(&bytes).unwrap();
    let mut input = io::stdin().lock();
    let mut journal = std::fs::File::create("received.jsonl").unwrap();
    let mut turns = 0;
    while let Some(request) = receive(&mut input, &mut journal) {
        match request["method"].as_str().unwrap() {
            "initialize" => {
                if let Some(error) = plan["initialize_error"].as_str() {
                    response(&request["id"], "error", error);
                } else {
                    response(
                        &request["id"],
                        "result",
                        plan["initialize"].as_str().unwrap(),
                    );
                }
            }
            "session/new" => {
                if let Some(error) = plan["new_error"].as_str() {
                    response(&request["id"], "error", error);
                } else {
                    response(&request["id"], "result", plan["new"].as_str().unwrap());
                    if let Some(updates) = plan["new_updates"].as_array() {
                        for update in updates {
                            send(update.as_str().unwrap());
                        }
                    }
                }
            }
            "session/prompt" => {
                for step in plan["turns"][turns].as_array().unwrap() {
                    if let Some(raw) = step["send"].as_str() {
                        send(raw);
                    }
                    if let Some(count) = step["receive"].as_u64() {
                        for _ in 0..count {
                            if receive(&mut input, &mut journal).is_none() {
                                std::process::exit(0);
                            }
                        }
                    }
                    if let Some(result) = step["result"].as_str() {
                        response(&request["id"], "result", result);
                    }
                    if let Some(error) = step["error"].as_str() {
                        response(&request["id"], "error", error);
                    }
                    if let Some(code) = step["exit"].as_i64() {
                        std::process::exit(code as i32);
                    }
                    if step["descendant"] == true {
                        use std::os::windows::process::CommandExt;
                        let mut child =
                            std::process::Command::new(std::env::current_exe().unwrap())
                                .args(["--exact", "peer::descendant", "--nocapture", "--quiet"])
                                .creation_flags(0x08000000)
                                .stdin(std::process::Stdio::piped())
                                .stdout(std::process::Stdio::piped())
                                .spawn()
                                .unwrap();
                        let mut output = io::BufReader::new(child.stdout.take().unwrap());
                        let mut line = String::new();
                        loop {
                            line.clear();
                            assert_ne!(output.read_line(&mut line).unwrap(), 0);
                            if line.trim() == "descendant-ready" {
                                break;
                            }
                        }
                        send(&json!({"jsonrpc":"2.0","method":"_fixture/descendant","params":{"pid":child.id()}}).to_string());
                        // OwnedTree, not stdin EOF, must reap this child. Keep
                        // its stdin alive after the synthetic root's normal exit.
                        std::mem::forget(child);
                    }
                }
                turns += 1;
            }
            other => panic!("unexpected client method: {other}"),
        }
    }
    std::process::exit(0);
}

#[test]
pub fn descendant() {
    if !std::path::Path::new("acp-fixture-plan.json").exists() {
        return;
    }
    println!("descendant-ready");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    let _ = io::stdin().read_line(&mut input);
}
