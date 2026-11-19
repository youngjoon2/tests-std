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
    let plan_path = std::env::var_os("HBS_TEST_ACP_PLAN")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| "acp-fixture-plan.json".into());
    let Ok(bytes) = std::fs::read(plan_path) else {
        return;
    };
    let plan: Value = serde_json::from_slice(&bytes).unwrap();
    if let Some(names) = plan["observe_env"].as_array() {
        let observed: serde_json::Map<_, _> = names
            .iter()
            .map(|name| {
                let name = name.as_str().unwrap();
                (
                    name.to_owned(),
                    std::env::var_os(name)
                        .map(|value| json!(value.to_str().unwrap()))
                        .unwrap_or(Value::Null),
                )
            })
            .collect();
        std::fs::write("environment.json", serde_json::to_vec(&observed).unwrap()).unwrap();
    }
    let mut input = io::stdin().lock();
    if let Some(paths) = plan["require_files"].as_array() {
        for path in paths {
            assert!(std::path::Path::new(path.as_str().unwrap()).is_file());
        }
    }
    if let Some(path) = plan["startup_probe"].as_str() {
        let mut entries: Vec<_> = std::fs::read_dir(".")
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_str().unwrap().to_owned())
            .collect();
        entries.sort();
        let observation = json!({"cwd":std::env::current_dir().unwrap(),"entries":entries,"pid":std::process::id()});
        std::fs::write(path, observation.to_string()).unwrap();
    }
    let mut journal =
        std::fs::File::create(plan["journal"].as_str().unwrap_or("received.jsonl")).unwrap();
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
                    if let Some(check) = step.get("assert_file") {
                        assert_eq!(
                            std::fs::read(check["path"].as_str().unwrap()).unwrap(),
                            check["content"].as_str().unwrap().as_bytes()
                        );
                    }
                    if let Some(write) = step.get("write") {
                        std::fs::write(
                            write["path"].as_str().unwrap(),
                            write["content"].as_str().unwrap(),
                        )
                        .unwrap();
                    }
                    if let Some(path) = step["mkdir"].as_str() {
                        std::fs::create_dir_all(path).unwrap();
                    }
                    if let Some(path) = step["remove"].as_str() {
                        std::fs::remove_file(path).unwrap();
                    }
                    if let Some(rename) = step.get("rename") {
                        std::fs::rename(
                            rename["from"].as_str().unwrap(),
                            rename["to"].as_str().unwrap(),
                        )
                        .unwrap();
                    }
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
    let plan_path = std::env::var_os("HBS_TEST_ACP_PLAN")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| "acp-fixture-plan.json".into());
    if !plan_path.exists() {
        return;
    }
    println!("descendant-ready");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    let _ = io::stdin().read_line(&mut input);
}
