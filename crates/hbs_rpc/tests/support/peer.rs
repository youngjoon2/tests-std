//! Test-only peer, selected inside this Cargo test executable. No bin/example
//! target, build script, test feature, or runtime switch enters the library.
use super::*;
use std::io::{self, BufRead, Read, Write};
use windows::Win32::{
    Foundation::CloseHandle,
    System::{
        Console::{GetConsoleWindow, GetStdHandle, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE},
        Threading::{EVENT_MODIFY_STATE, OpenEventW, SYNCHRONIZATION_SYNCHRONIZE},
    },
};

fn send(text: &str) {
    let mut out = io::stdout().lock();
    writeln!(out, "{text}").unwrap();
    out.flush().unwrap();
}
fn event(key: &str, signal: bool) {
    let name = std::env::var(key).unwrap();
    let wide: Vec<_> = name.encode_utf16().chain(Some(0)).collect();
    unsafe {
        let access = if signal {
            EVENT_MODIFY_STATE
        } else {
            SYNCHRONIZATION_SYNCHRONIZE
        };
        let handle = OpenEventW(access, false, PCWSTR(wide.as_ptr())).unwrap();
        if signal {
            SetEvent(handle).unwrap();
        } else {
            assert_eq!(WaitForSingleObject(handle, INFINITE), WAIT_OBJECT_0);
        }
        CloseHandle(handle).unwrap();
    }
}
fn eof_hold() {
    let mut discard = [0; 4096];
    while io::stdin().read(&mut discard).unwrap_or(0) != 0 {}
    event("RPC_FIXTURE_EOF", true);
    event("RPC_FIXTURE_RELEASE", false);
}

#[test]
pub fn entry() {
    // This is only a test peer's explicit mode. Production code reads no env.
    let Ok(mode) = std::env::var("RPC_FIXTURE_MODE") else {
        return;
    };
    match mode.as_str() {
        "echo" => {
            let args: Vec<_> = std::env::args().skip_while(|v| v != "--").skip(1).collect();
            let environment: std::collections::BTreeMap<_, _> = std::env::vars().collect();
            let value = serde_json::json!({"args": args, "executable": std::env::current_exe().unwrap(), "cwd": std::env::current_dir().unwrap(), "environment": environment, "console": !unsafe { GetConsoleWindow() }.is_invalid()});
            print!("{value}");
            io::stdout().flush().unwrap();
        }
        "inherit" => {
            let mut launch = spec("echo", Termination::Cooperative);
            launch.environment = Environment::InheritAndOverride(vec![
                ("RPC_FIXTURE_MODE".into(), "echo".into()),
                ("RPC_FIXTURE_OVERRIDE".into(), "new value".into()),
            ]);
            let output = block_on(run(launch)).unwrap();
            // Never emit the inherited environment. Only fake fixture values.
            let value: serde_json::Value =
                serde_json::from_slice(&output.stdout[PRELUDE.len()..]).unwrap();
            let environment = &value["environment"];
            print!(
                "{}",
                serde_json::json!({"kept": environment["RPC_FIXTURE_KEEP"], "override": environment["RPC_FIXTURE_OVERRIDE"]})
            );
            io::stdout().flush().unwrap();
        }
        "status_high" => std::process::exit(-1),
        "bytes" => {
            io::stdout().write_all(&[0xff, 0, 0xfe]).unwrap();
            io::stderr().write_all(b"fixture stderr\x00\xff").unwrap();
            io::stdout().flush().unwrap();
            std::process::exit(4);
        }
        "empty" => {
            // The prelude belongs to libtest; true empty output is exercised by
            // closing stdout before peer behavior, and the capture unit test.
        }
        _ => rpc(&mode),
    }
    std::process::exit(0); // no libtest suffix; models an immediate process exit
}

fn rpc(mode: &str) {
    std::fs::write("pid.txt", std::process::id().to_string()).unwrap();
    let mut record = std::fs::File::create("received.jsonl").unwrap();
    send(r#"{"jsonrpc":"2.0","method":"ready"}"#);
    match mode {
        "hold" => {
            eof_hold();
            return;
        }
        "tree" => {
            let mut launch = spec("hold", Termination::Cooperative);
            env(
                &mut launch,
                "RPC_FIXTURE_RELEASE",
                std::env::var("RPC_FIXTURE_RELEASE").unwrap(),
            );
            env(
                &mut launch,
                "RPC_FIXTURE_EOF",
                std::env::var("RPC_FIXTURE_EOF").unwrap(),
            );
            let (child, _events) = block_on(connect(launch)).unwrap();
            send(&format!(
                r#"{{"jsonrpc":"2.0","method":"descendant","params":{{"pid":{}}}}}"#,
                child.pid()
            ));
            eof_hold();
            // Job termination, not this path, ends the normal tree test.
            drop(child);
            return;
        }
        "owner_exit" => {
            let mut launch = spec("tree", Termination::OwnedTree);
            env(
                &mut launch,
                "RPC_FIXTURE_RELEASE",
                std::env::var("RPC_FIXTURE_RELEASE").unwrap(),
            );
            env(
                &mut launch,
                "RPC_FIXTURE_EOF",
                std::env::var("RPC_FIXTURE_EOF").unwrap(),
            );
            let (child, mut events) = block_on(connect(launch)).unwrap();
            block_on(async {
                while let Some(event) = events.next().await {
                    if let Event::Message(message) = event
                        && message.field("method").unwrap().get() == "\"descendant\""
                    {
                        send(&format!(
                            r#"{{"jsonrpc":"2.0","method":"owned","params":{{"child":{},"grand":{}}}}}"#,
                            child.pid(),
                            message.field("params").unwrap().get()
                        ));
                        break;
                    }
                }
            });
            let mut discard = Vec::new();
            io::stdin().read_to_end(&mut discard).unwrap();
            std::process::exit(0); // deliberately bypass Rust Drop to test OS job close
        }
        "invalid" => {
            for bytes in [
                b"stdout log\n".as_slice(),
                b"\xff\n",
                b"{\"jsonrpc\":\"1.0\",\"method\":\"x\"}\n",
                b"[]\n",
                b"{\"jsonrpc\":\"2.0\",\"id\":77,\"result\":0}\n",
                b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":0,\"error\":{}}\n",
                b"{\"jsonrpc\":\"2.0\",\"id\":1}\n",
            ] {
                io::stdout().write_all(bytes).unwrap();
            }
            io::stdout().flush().unwrap();
        }
        "long" => {
            let chunk = [b'x'; 4096];
            for _ in 0..(MAX_LINE_BYTES / chunk.len()) {
                io::stdout().write_all(&chunk).unwrap();
            }
            io::stdout().write_all(b"x\n").unwrap();
            io::stdout().flush().unwrap();
            eof_hold();
            return;
        }
        "flood" => {
            for _ in 0..EVENT_CAPACITY + 8 {
                if writeln!(io::stdout(), "{{\"jsonrpc\":\"2.0\",\"method\":\"flood\"}}").is_err() {
                    break;
                }
            }
            let _ = io::stdout().flush();
            event("RPC_FIXTURE_EOF", true);
            event("RPC_FIXTURE_RELEASE", false);
            return;
        }
        "closed_stdout" => {
            unsafe {
                CloseHandle(GetStdHandle(STD_OUTPUT_HANDLE).unwrap()).unwrap();
            }
            eof_hold();
            return;
        }
        "closed_stdin" => {
            unsafe {
                CloseHandle(GetStdHandle(STD_INPUT_HANDLE).unwrap()).unwrap();
            }
            event("RPC_FIXTURE_EOF", true);
            event("RPC_FIXTURE_RELEASE", false);
            return;
        }
        "duplex" => {
            send(
                r#"{"jsonrpc":"2.0","id":"1","method":"permission","params":{"n":184467440737095516160,"d":0.123456789012345678901234567890},"extension":{"keep":true}}"#,
            );
            send(r#"{"jsonrpc":"2.0","id":1,"method":"permission","params":[]}"#);
        }
        _ => {}
    }
    let mut requests = Vec::new();
    let mut received = 0;
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        writeln!(record, "{line}").unwrap();
        record.flush().unwrap();
        received += 1;
        let value: serde_json::Value = serde_json::from_str(&line).unwrap();
        if mode == "duplex" && value.get("method").is_none() {
            send(&format!(
                r#"{{"jsonrpc":"2.0","method":"receipt","params":{line}}}"#
            ));
            continue;
        }
        if value.get("id").is_none() {
            if mode == "duplex" {
                send(r#"{"jsonrpc":"2.0","method":"notified"}"#);
            }
            continue;
        }
        let id = value["id"].to_string();
        if mode == "lost" {
            return;
        }
        if mode == "no_response" {
            send(r#"{"jsonrpc":"2.0","method":"observed"}"#);
            continue;
        }
        if mode == "close_after_three" {
            if received == 3 {
                unsafe {
                    CloseHandle(GetStdHandle(STD_OUTPUT_HANDLE).unwrap()).unwrap();
                }
                // Leave the for-loop and release StdinLock before reading EOF.
                break;
            }
            continue;
        }
        if mode == "stderr" {
            io::stderr().write_all(b"separate stderr\x00\xff").unwrap();
            io::stderr().flush().unwrap();
        }
        if mode == "reverse" {
            requests.push(id);
            if requests.len() == 2 {
                for id in requests.drain(..).rev() {
                    send(&format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{id}}}"#));
                }
            }
            continue;
        }
        if mode == "error" {
            send(&format!(
                r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":-184467440737095516160,"message":"fixture error","data":{{"precise":0.123456789012345678901234567890}},"extra":7}},"unknown":true}}"#
            ));
        } else {
            let response = format!(
                r#"{{"jsonrpc":"2.0","id":{id},"result":{{"large":184467440737095516160,"decimal":0.123456789012345678901234567890}},"unknown":{{"retained":true}}}}"#
            );
            send(&response);
            if mode == "duplicate" {
                send(&response);
            }
            if mode == "reply_observed" {
                send(r#"{"jsonrpc":"2.0","method":"delivered"}"#);
            }
        }
        if mode == "last" {
            return;
        }
    }
    if mode == "close_after_three" {
        eof_hold();
    }
}
