//! Test-only peer, selected inside this Cargo test executable. No bin/example
//! target, build script, test feature, or runtime switch enters the library.
use super::*;
use std::{
    io::{self, BufRead, Read, Write},
    sync::{Arc, atomic::AtomicBool},
};
use windows::Win32::{
    Foundation::CloseHandle,
    System::{
        Console::{
            GetConsoleProcessList, GetConsoleWindow, GetStdHandle, STD_INPUT_HANDLE,
            STD_OUTPUT_HANDLE,
        },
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

// More bytes than sixteen maximum-sized stderr events, generated from one
// fixed buffer. No pipe write failure may panic while exercising a closed reader.
pub const STDERR_BURST_BYTES: usize = (EVENT_CAPACITY + 16) * 4096;
fn stderr_burst() {
    let chunk = [b'x'; 4096];
    let mut bytes = 0;
    let mut failed = false;
    let mut stderr = io::stderr().lock();
    while bytes < STDERR_BURST_BYTES {
        match stderr.write(&chunk[..chunk.len().min(STDERR_BURST_BYTES - bytes)]) {
            Ok(0) | Err(_) => {
                failed = true;
                break;
            }
            Ok(written) => bytes += written,
        }
    }
    failed |= stderr.flush().is_err();
    std::fs::write("stderr-write.txt", format!("{bytes}\n{failed}\n")).unwrap();
}

fn stderr_scenario(mode: &str) {
    // The test consumes libtest's prelude and ready message before this barrier.
    event("RPC_FIXTURE_START", false);
    if mode != "stderr_after_terminal" {
        stderr_burst();
    }
    if matches!(mode, "stderr_mixed_overflow" | "stderr_after_terminal") {
        for _ in 0..EVENT_CAPACITY + 8 {
            if writeln!(io::stdout(), "{{\"jsonrpc\":\"2.0\",\"method\":\"flood\"}}").is_err() {
                break;
            }
        }
        let _ = io::stdout().flush();
    } else if mode == "stderr_overflow" {
        let _ = writeln!(
            io::stdout(),
            "{{\"jsonrpc\":\"2.0\",\"method\":\"after-stderr\"}}"
        );
        let _ = io::stdout().flush();
    }
    event("RPC_FIXTURE_EOF", true);
    event("RPC_FIXTURE_RELEASE", false);
    if mode == "stderr_after_terminal" {
        // The caller has already received QueueFull followed by None.
        stderr_burst();
    }
}

/// "lanes": how many requests the peer reads before it holds, in the middle
/// of the next frame, until the test releases it.
pub const LANES_READ_BEFORE_HOLD: usize = 15;
/// "serve_intake": `log` notifications the test sends after its sixteen
/// normal ones fill the served queue, and after its urgent request.
pub const INTAKE_LOGS_BEFORE: u64 = 5;
pub const INTAKE_LOGS_AFTER: u64 = 3;
/// "serve_notes": the notes the served peer writes before its first answer.
/// Fewer than the test's receive queue holds, since the test consumes no
/// event while it waits for that answer.
pub const NOTES_BEFORE_FIRST: usize = 5;

fn journal(record: &mut std::fs::File, line: &str) {
    record.write_all(line.as_bytes()).unwrap();
    record.flush().unwrap();
}

/// A flood on both output pipes while the test drives the lanes: `log`
/// notifications (lossy on the test's device connection), lines that are not
/// protocol messages, and stderr. It runs from the first request until the
/// urgent request has been answered, then writes what it wrote to a file.
fn lanes(record: &mut std::fs::File) {
    event("RPC_FIXTURE_START", false);
    let stop = Arc::new(AtomicBool::new(false));
    let (flooded, past_headroom) = std::sync::mpsc::channel();
    let flood = {
        let stop = stop.clone();
        std::thread::spawn(move || {
            let (mut items, mut bytes) = (0_u64, 0_u64);
            while !stop.load(Ordering::SeqCst) {
                let mut out = io::stdout().lock();
                out.write_all(b"{\"jsonrpc\":\"2.0\",\"method\":\"log\"}\nnot a protocol line\n")
                    .unwrap();
                out.flush().unwrap();
                drop(out);
                io::stderr().write_all(&[b'e'; 64]).unwrap();
                items += 1;
                bytes += 64;
                // More of each kind than the whole queue holds: with no
                // event consumed, some of each kind must be dropped.
                if items == (2 * EVENT_CAPACITY) as u64 {
                    flooded.send(()).unwrap();
                }
            }
            (items, bytes)
        })
    };
    let mut input = io::stdin().lock();
    let mut line = String::new();
    for _ in 0..LANES_READ_BEFORE_HOLD {
        line.clear();
        input.read_line(&mut line).unwrap();
        journal(record, &line);
    }
    // Bytes of the next frame are here: the test's writer took it from its
    // queue and is writing it. The frame is larger than the pipe holds, so
    // the writer stays inside it while this peer holds.
    assert!(!input.fill_buf().unwrap().is_empty());
    // The test sends its urgent request only after the flood wrote more of
    // each kind than the receive queue can hold.
    past_headroom.recv().unwrap();
    event("RPC_FIXTURE_READY", true);
    event("RPC_FIXTURE_RELEASE", false);
    loop {
        line.clear();
        if input.read_line(&mut line).unwrap() == 0 {
            break;
        }
        journal(record, &line);
        let value: serde_json::Value = serde_json::from_str(&line).unwrap();
        if value["method"] == "urgent" {
            send(&format!(
                r#"{{"jsonrpc":"2.0","id":{},"result":"urgent"}}"#,
                value["id"]
            ));
            stop.store(true, Ordering::SeqCst);
        }
    }
    let (items, bytes) = flood.join().unwrap();
    std::fs::write("flood.txt", format!("{items} {bytes}")).unwrap();
}

/// "flow_lanes": holds once the first bytes of the test's first frame are
/// here, until the test releases it, then journals every line to its EOF.
fn flow_lanes(record: &mut std::fs::File) {
    let mut input = io::stdin().lock();
    // The first frame is larger than the pipe holds: once its first bytes
    // are here, the test's writer is inside it and stays there while this
    // peer holds.
    assert!(!input.fill_buf().unwrap().is_empty());
    event("RPC_FIXTURE_READY", true);
    event("RPC_FIXTURE_RELEASE", false);
    let mut line = String::new();
    while input.read_line(&mut line).unwrap() != 0 {
        journal(record, &line);
        line.clear();
    }
}

fn next_event(events: &mut Events) -> Option<Event> {
    block_on(events.next())
}

/// The served side writes notifications between its answers (contract
/// 29a): five notes and the first answer, then it holds until the test has
/// looked at its events; then a note, the second answer and a note. It
/// closes its output, after which a notification is refused, and exits when
/// its input ends.
fn serve_notes() {
    let (server, mut events) = serve_stdio(DevicePolicy {
        classify,
        reserve: 0,
    })
    .unwrap();
    let mut requests = Vec::new();
    for expected in ["first", "second"] {
        let Some(Event::Message(message)) = next_event(&mut events) else {
            panic!("expected the request {expected}")
        };
        let MessageKind::Request { id, method } = message.kind else {
            panic!("expected a request: {message:?}")
        };
        assert_eq!(method, expected);
        requests.push(id);
    }
    let note = |index: usize| {
        server
            .notify("note", Some(&raw(&format!("[{index}]"))))
            .unwrap()
    };
    let mut receipts: Vec<Receipt> = (0..NOTES_BEFORE_FIRST).map(note).collect();
    receipts.push(
        server
            .respond(&requests[0], Outcome::Result(&raw("\"first\"")))
            .unwrap(),
    );
    // Nothing more is queued until the test has looked at its events.
    event("RPC_FIXTURE_RELEASE", false);
    receipts.push(note(NOTES_BEFORE_FIRST));
    receipts.push(
        server
            .respond(&requests[1], Outcome::Result(&raw("\"second\"")))
            .unwrap(),
    );
    receipts.push(note(NOTES_BEFORE_FIRST + 1));
    for receipt in receipts {
        block_on(receipt).unwrap();
    }
    server.close_output();
    let late = server.notify("late", None).err().unwrap();
    assert_eq!(
        (late.kind, late.detail.as_str()),
        (ErrorKind::Closed, "stdout closed")
    );
    assert_eq!(block_on(server.termination()), EndReason::InputClosed);
}

/// The served side sees the end of its input on its own reader thread while
/// the caller's thread is blocked (here on the release event, as in device
/// IO), then answers a request received before that end, closes its output
/// and holds until the test has seen that close.
fn serve_eof() {
    let policy = DevicePolicy {
        classify,
        reserve: 0,
    };
    let (server, mut events) = serve_stdio(policy).unwrap();
    let watcher = {
        let input_end = server.termination();
        std::thread::spawn(move || {
            let reason = block_on(input_end);
            event("RPC_FIXTURE_EOF", true);
            reason
        })
    };
    event("RPC_FIXTURE_RELEASE", false);
    assert_eq!(watcher.join().unwrap(), EndReason::InputClosed);
    assert_eq!(server.end_reason(), Some(EndReason::InputClosed));
    // Everything received before the end comes first, the end last.
    let Some(Event::Message(work)) = next_event(&mut events) else {
        panic!("expected the request")
    };
    let MessageKind::Request { id, method } = work.kind else {
        panic!("expected a request: {work:?}")
    };
    assert_eq!(method, "work");
    let Some(Event::Message(note)) = next_event(&mut events) else {
        panic!("expected the notification")
    };
    assert!(matches!(&note.kind, MessageKind::Notification { method } if method == "note"));
    assert!(matches!(
        next_event(&mut events),
        Some(Event::Ended(EndReason::InputClosed))
    ));
    assert!(next_event(&mut events).is_none());
    // The output stays open after the input ended.
    block_on(
        server
            .respond(&id, Outcome::Result(&raw("\"after the input ended\"")))
            .unwrap(),
    )
    .unwrap();
    server.close_output();
    assert_eq!(
        server
            .respond(&id, Outcome::Result(&raw("1")))
            .err()
            .unwrap()
            .kind,
        ErrorKind::Closed
    );
    event("RPC_FIXTURE_START", false);
    // One server per process, also after the first one is gone.
    drop(server);
    assert_eq!(
        serve_stdio(policy).err().unwrap().kind,
        ErrorKind::AlreadyServing
    );
}

/// The served side's receive classes. Nothing is consumed until the whole
/// input was read: sixteen normal notifications fill the queue, the lossy
/// ones after them are dropped and counted, the urgent request takes the
/// reserved slot.
fn serve_intake() {
    let (server, mut events) = serve_stdio(DevicePolicy {
        classify,
        reserve: 0,
    })
    .unwrap();
    assert_eq!(block_on(server.termination()), EndReason::InputClosed);
    for index in 0..EVENT_CAPACITY {
        let Some(Event::Message(message)) = next_event(&mut events) else {
            panic!("expected normal notification {index}")
        };
        assert_eq!(message.field("params").unwrap().get(), format!("[{index}]"));
    }
    let lost = |messages| DropCount {
        messages,
        faults: 0,
        overflowed: false,
    };
    let Some(Event::Dropped(count)) = next_event(&mut events) else {
        panic!("expected the drops ahead of the urgent request")
    };
    assert_eq!(count, lost(INTAKE_LOGS_BEFORE));
    let Some(Event::Message(urgent)) = next_event(&mut events) else {
        panic!("expected the urgent request in the reserved slot")
    };
    let MessageKind::Request { id, method } = urgent.kind else {
        panic!("expected a request: {urgent:?}")
    };
    assert_eq!(method, "urgent");
    let Some(Event::Dropped(count)) = next_event(&mut events) else {
        panic!("expected the drops ahead of the end")
    };
    assert_eq!(count, lost(INTAKE_LOGS_AFTER));
    assert!(matches!(
        next_event(&mut events),
        Some(Event::Ended(EndReason::InputClosed))
    ));
    assert!(next_event(&mut events).is_none());
    block_on(
        server
            .respond(&id, Outcome::Result(&raw("\"urgent\"")))
            .unwrap(),
    )
    .unwrap();
    server.close_output();
}

fn console_probe() -> serde_json::Value {
    // Only our isolated fixture console, never process names or window lists.
    let mut pids = [0; 4];
    let count = unsafe { GetConsoleProcessList(&mut pids) } as usize;
    assert!((1..=pids.len()).contains(&count));
    serde_json::json!({"pid": std::process::id(), "pids": &pids[..count], "window": !unsafe { GetConsoleWindow() }.is_invalid()})
}

#[test]
pub fn entry() {
    // This is only a test peer's explicit mode. Production code reads no env.
    let Ok(mode) = std::env::var("RPC_FIXTURE_MODE") else {
        return;
    };
    match mode.as_str() {
        "console_probe" => {
            print!("{}", console_probe());
            io::stdout().flush().unwrap();
        }
        "console_parent" => {
            use std::os::windows::process::CommandExt;
            let parent = console_probe();
            assert_eq!(parent["window"], false);
            assert_eq!(parent["pids"], serde_json::json!([std::process::id()]));
            // Positive control: omitting the flag must attach to this parent's
            // windowless console. This proves the detector can reject that bug.
            let control = native_fixture_command("console_probe")
                .creation_flags(0)
                .output()
                .unwrap();
            assert!(control.status.success());
            let shared: serde_json::Value =
                serde_json::from_slice(&control.stdout[PRELUDE.len()..]).unwrap();
            assert_eq!(shared["pids"].as_array().unwrap().len(), 2);
            assert!(shared["pids"].as_array().unwrap().contains(&parent["pid"]));
            for policy in [Termination::Cooperative, Termination::OwnedTree] {
                let output = block_on(run(spec("console_probe", policy))).unwrap();
                assert_eq!(output.exit.code, Some(0));
                let child: serde_json::Value =
                    serde_json::from_slice(&output.stdout[PRELUDE.len()..]).unwrap();
                assert_eq!(child["window"], false);
                assert_eq!(child["pids"], serde_json::json!([child["pid"]]));
            }
            print!("console isolation verified");
            io::stdout().flush().unwrap();
        }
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
        "capture_stdout_overflow" | "capture_stderr_overflow" => {
            let mut out = io::stdout();
            let mut err = io::stderr();
            let (large, small): (&mut dyn Write, &mut dyn Write) =
                if mode == "capture_stdout_overflow" {
                    (&mut out, &mut err)
                } else {
                    (&mut err, &mut out)
                };
            small.write_all(b"other stream\x00\xff").unwrap();
            small.flush().unwrap();
            for _ in 0..MAX_CAPTURE_BYTES / 4096 {
                large.write_all(&[b'x'; 4096]).unwrap();
            }
            large.write_all(b"overflow").unwrap();
            large.flush().unwrap();
            std::process::exit(23);
        }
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
        "pipe_holder" => {
            // Keep inherited stdout/stderr open after the root exits. No input
            // or timer controls this descendant; only the test's release event.
            event("RPC_FIXTURE_EOF", true);
            event("RPC_FIXTURE_RELEASE", false);
        }
        _ => rpc(&mode),
    }
    std::process::exit(0); // no libtest suffix; models an immediate process exit
}

fn rpc(mode: &str) {
    std::fs::write("pid.txt", std::process::id().to_string()).unwrap();
    let mut record = std::fs::File::create("received.jsonl").unwrap();
    send(r#"{"jsonrpc":"2.0","method":"ready"}"#);
    if let Some(parameters) = mode.strip_prefix("serve_reserve_") {
        let (reserve, extra) = parameters.split_once('_').unwrap();
        serve_reserve(reserve.parse().unwrap(), extra == "1");
        return;
    }
    match mode {
        "reserve_flood" => {
            let mut line = String::new();
            io::stdin().read_line(&mut line).unwrap();
            let request: serde_json::Value = serde_json::from_str(&line).unwrap();
            let reserve = request["params"][0].as_u64().unwrap() as usize;
            let extra = request["params"][1].as_bool().unwrap();
            for _ in 0..32 {
                send(r#"{"jsonrpc":"2.0","method":"log"}"#);
                send("malformed");
            }
            stderr_burst();
            for index in 0..reserve + usize::from(extra) {
                let _ = writeln!(
                    io::stdout(),
                    r#"{{"jsonrpc":"2.0","method":"normal","params":[{index}]}}"#
                );
            }
            let _ = writeln!(
                io::stdout(),
                r#"{{"jsonrpc":"2.0","id":{},"result":null}}"#,
                request["id"]
            );
            let _ = io::stdout().flush();
            eof_hold();
            return;
        }
        "identity" => {
            let stamp = own_stamp().unwrap();
            let job = containment();
            let params = serde_json::json!({"pid": stamp.pid, "created": stamp.created,
                "in_job": job.in_job.unwrap(), "kill_on_close": job.kill_on_close.unwrap(),
                "breakaway_ok": job.breakaway.unwrap()});
            send(&format!(
                r#"{{"jsonrpc":"2.0","method":"identity","params":{params}}}"#
            ));
        }
        "eof_exit" => {
            eof_hold();
            std::fs::write("eof.txt", b"stdin EOF").unwrap();
            std::process::exit(37);
        }
        "safe_owner_exit" | "owned_eof_owner_exit" => {
            let policy = if mode == "safe_owner_exit" {
                Termination::SafeOnEof
            } else {
                Termination::OwnedTree
            };
            let mut launch = spec("eof_exit", policy);
            for key in ["RPC_FIXTURE_RELEASE", "RPC_FIXTURE_EOF"] {
                env(&mut launch, key, std::env::var(key).unwrap());
            }
            let (child, mut events) = block_on(connect(launch)).unwrap();
            for _ in 0..3 {
                block_on(events.next()).unwrap();
            }
            send(&format!(
                r#"{{"jsonrpc":"2.0","method":"child","params":{{"pid":{}}}}}"#,
                child.pid()
            ));
            let mut discard = Vec::new();
            io::stdin().read_to_end(&mut discard).unwrap();
            std::process::exit(0);
        }
        "stderr_overflow"
        | "stderr_mixed_overflow"
        | "stderr_after_terminal"
        | "stderr_dropped_events" => {
            stderr_scenario(mode);
            return;
        }
        "lanes" => {
            lanes(&mut record);
            return;
        }
        "serve_eof" => {
            serve_eof();
            return;
        }
        "serve_intake" => {
            serve_intake();
            return;
        }
        "serve_callback" | "serve_callback_eof" => {
            serve_callback(mode == "serve_callback_eof");
            return;
        }
        "serve_notes" => {
            serve_notes();
            return;
        }
        "flow_lanes" => {
            flow_lanes(&mut record);
            return;
        }
        "root_exits" | "capture_root_exits" => {
            use std::{
                os::windows::process::CommandExt,
                process::{Command, Stdio},
            };
            use windows::Win32::System::Threading::CREATE_NO_WINDOW;
            let ready = Signal::new();
            let launch = spec("pipe_holder", Termination::Cooperative);
            let child = Command::new(&launch.executable)
                .args(&launch.args)
                .current_dir(&launch.cwd)
                .env_clear()
                .env("RPC_FIXTURE_MODE", "pipe_holder")
                .env("RPC_FIXTURE_EOF", &ready.name)
                .env(
                    "RPC_FIXTURE_RELEASE",
                    std::env::var("RPC_FIXTURE_RELEASE").unwrap(),
                )
                .stdin(Stdio::null())
                .stdout(Stdio::inherit())
                .stderr(Stdio::inherit())
                .creation_flags(CREATE_NO_WINDOW.0)
                .spawn()
                .unwrap();
            ready.wait();
            std::fs::write("descendant.txt", child.id().to_string()).unwrap();
            send(&format!(
                r#"{{"jsonrpc":"2.0","method":"descendant","params":{{"pid":{}}}}}"#,
                child.id()
            ));
            if mode == "capture_root_exits" {
                event("RPC_FIXTURE_READY", true);
            }
            // The caller pins both process identities before allowing root exit.
            event("RPC_FIXTURE_EOF", false);
            std::process::exit(0);
        }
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
        "flood" | "termination_flood" => {
            if mode == "termination_flood" {
                event("RPC_FIXTURE_START", false);
            }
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
        "closed_stdout" | "idle_stdout_close" => {
            if mode == "idle_stdout_close" {
                event("RPC_FIXTURE_START", false);
            }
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
        if mode == "held_reply" {
            // Say the request arrived, then hold its reply behind the barrier.
            event("RPC_FIXTURE_EOF", true);
            event("RPC_FIXTURE_RELEASE", false);
        }
        if mode == "duplicate_keys" {
            requests.push(id);
            if requests.len() == 2 {
                send(r#"{"jsonrpc":"2.0","id":"rpc:1","id":"rpc:2","result":{}}"#);
                send(r#"{"jsonrpc":"2.0","id":"rpc:1","id":null,"result":{}}"#);
                send(r#"{"jsonrpc":"2.0","id":"rpc:2","id":"rpc:1","result":{}}"#);
                send(r#"{"jsonrpc":"2.0","method":"duplicate_barrier"}"#);
                event("RPC_FIXTURE_RELEASE", false);
                for id in requests.drain(..) {
                    send(&format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{id}}}"#));
                }
            }
            continue;
        }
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

fn serve_reserve(reserve: usize, extra: bool) {
    let (server, mut events) = serve_stdio(DevicePolicy { classify, reserve }).unwrap();
    let end = block_on(server.termination());
    if extra {
        assert!(matches!(
            end,
            EndReason::Fault(Error {
                kind: ErrorKind::QueueFull,
                ..
            })
        ));
    } else {
        assert_eq!(end, EndReason::InputClosed);
    }
    let (mut logs, mut faults, mut normals) = (0, 0, Vec::new());
    while let Some(event) = next_event(&mut events) {
        match event {
            Event::Message(message) => match &message.kind {
                MessageKind::Notification { method } if method == "log" => logs += 1,
                MessageKind::Notification { method } if method == "normal" => {
                    normals.push(message.field("params").unwrap().get().to_owned())
                }
                _ => panic!("unexpected message: {message:?}"),
            },
            Event::Fault(error) => {
                if extra && error.kind == ErrorKind::QueueFull {
                    assert_eq!(EndReason::Fault(error), end);
                } else {
                    assert_eq!(error.kind, ErrorKind::InvalidJson);
                    faults += 1;
                }
            }
            Event::Dropped(count) => {
                assert!(!count.overflowed);
                logs += count.messages;
                faults += count.faults;
            }
            Event::Ended(reason) => assert_eq!(reason, end),
            other => panic!("unexpected event: {other:?}"),
        }
    }
    assert_eq!((logs, faults), (32, 32));
    assert_eq!(
        normals,
        (0..reserve)
            .map(|index| format!("[{index}]"))
            .collect::<Vec<_>>()
    );
    server.close_output();
}

fn serve_callback(close: bool) {
    let (server, mut events) = serve_stdio(DevicePolicy {
        classify,
        reserve: 1,
    })
    .unwrap();
    let Some(Event::Message(msg)) = next_event(&mut events) else {
        panic!("outer request missing")
    };
    let MessageKind::Request { id, method } = msg.kind else {
        panic!("outer request required")
    };
    assert_eq!(method, "outer");
    let first = server.request("first", None).unwrap();
    let second = server.request("second", None).unwrap();
    assert_eq!(first.id, id);
    assert_ne!(second.id, id);
    if close {
        for pending in [first, second] {
            assert!(matches!(
                block_on(pending),
                Err(RequestError::NoResponse(EndReason::InputClosed))
            ));
        }
        assert_eq!(
            server.request("late", None).err().unwrap().kind,
            ErrorKind::Closed
        );
    } else {
        assert_eq!(
            block_on(second).unwrap().field("result").unwrap().get(),
            "22"
        );
        assert_eq!(
            block_on(first).unwrap().field("result").unwrap().get(),
            "11"
        );
    }
    block_on(server.respond(&id, Outcome::Result(&raw("33"))).unwrap()).unwrap();
    assert_eq!(block_on(server.termination()), EndReason::InputClosed);
}
