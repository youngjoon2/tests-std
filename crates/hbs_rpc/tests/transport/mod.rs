#![cfg(windows)]
// Assertions and fixture setup may panic in test code (LN-3).
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod device;
mod reserve;
mod safe_eof;
mod served;
mod termination;
use crate::support::*;
use futures::StreamExt;
use hbs_rpc::*;

#[test]
fn duplicate_ids_do_not_complete_any_request_and_valid_replies_still_work() {
    if supervised(
        "transport::duplicate_ids_do_not_complete_any_request_and_valid_replies_still_work",
    ) {
        return;
    }
    use futures::FutureExt;
    test(async {
        let mut peer = Fixture::start("duplicate_keys", Termination::Cooperative).await;
        let mut first = peer.conn().request("first", None).unwrap();
        let mut second = peer.conn().request("second", None).unwrap();
        for _ in 0..3 {
            let Event::Fault(error) = peer.events.next().await.unwrap() else {
                panic!()
            };
            assert_eq!(error.kind, ErrorKind::DuplicateKey);
            assert!(error.excerpt.starts_with(b"{\"jsonrpc\":"));
        }
        assert_eq!(
            peer.message().await.field("method").unwrap().get(),
            "\"duplicate_barrier\""
        );
        assert!((&mut first).now_or_never().is_none());
        assert!((&mut second).now_or_never().is_none());
        peer.release.set();
        assert_eq!(
            first.await.unwrap().field("result").unwrap().get(),
            "\"rpc:1\""
        );
        assert_eq!(
            second.await.unwrap().field("result").unwrap().get(),
            "\"rpc:2\""
        );
        peer.conn().close_stdin();
        assert_eq!(peer.conn().wait().await.unwrap().code, Some(0));
    });
}

#[test]
fn failed_runs_preserve_bounded_streams_and_actual_exit() {
    if supervised("transport::failed_runs_preserve_bounded_streams_and_actual_exit") {
        return;
    }
    test(async {
        for mode in ["capture_stdout_overflow", "capture_stderr_overflow"] {
            let failure = run(spec(mode, Termination::Cooperative)).await.unwrap_err();
            assert_eq!(failure.error.kind, ErrorKind::CaptureLimit);
            assert_eq!(failure.observed.exit, Some(Exit { code: Some(23) }));
            let stdout = failure.observed.stdout.unwrap();
            let stderr = failure.observed.stderr.unwrap();
            if mode == "capture_stdout_overflow" {
                assert_eq!(stdout.len(), MAX_CAPTURE_BYTES);
                assert_eq!(&stdout[..PRELUDE.len()], PRELUDE);
                assert!(stdout[PRELUDE.len()..].iter().all(|b| *b == b'x'));
                assert_eq!(stderr, b"other stream\x00\xff");
            } else {
                assert_eq!(stdout, [PRELUDE, b"other stream\x00\xff"].concat());
                assert_eq!(stderr.len(), MAX_CAPTURE_BYTES);
                assert!(stderr.iter().all(|b| *b == b'x'));
            }
        }
        let mut launch = spec("unused", Termination::Cooperative);
        launch.executable = "relative.exe".into();
        let failure = run(launch).await.unwrap_err();
        assert_eq!(failure.error.kind, ErrorKind::RelativeExecutable);
        assert_eq!(failure.observed, ObservedOutput::default());
        let mut launch = spec("unused", Termination::Cooperative);
        launch.executable = launch.cwd.join("fake-invalid.exe");
        std::fs::write(&launch.executable, b"not an executable").unwrap();
        let failure = run(launch).await.unwrap_err();
        assert_eq!(failure.error.kind, ErrorKind::Spawn);
        assert_eq!(failure.observed, ObservedOutput::default());
    });
}

#[test]
fn both_policies_isolate_a_windowless_console_with_inheritance_control() {
    if supervised("transport::both_policies_isolate_a_windowless_console_with_inheritance_control")
    {
        return;
    }
    // AC4 / WU-3 / F2. The bootstrap creates only a headless console; the peer
    // proves a no-flag child shares it, then exercises both real transport paths.
    use std::os::windows::process::CommandExt;
    use windows::Win32::System::Threading::CREATE_NO_WINDOW;
    let output = native_fixture_command("console_parent")
        .creation_flags(CREATE_NO_WINDOW.0)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        output.stdout,
        [PRELUDE, b"console isolation verified"].concat()
    );
}

#[test]
fn argv_unicode_environment_and_hidden_console() {
    if supervised("transport::argv_unicode_environment_and_hidden_console") {
        return;
    }
    test(async {
        // AC1-5: WU-1..4, WU-9. Every policy hands them over alike.
        for policy in [
            Termination::Cooperative,
            Termination::OwnedTree,
            Termination::SafeOnEof,
        ] {
            let mut launch = spec("echo", policy);
            let folder = launch.cwd.join("한글 공백 🦀");
            std::fs::create_dir(&folder).unwrap();
            let exe = folder.join("대역 실행.exe");
            std::fs::copy(&launch.executable, &exe).unwrap();
            launch.executable = exe.clone();
            launch.cwd = folder.clone();
            let arguments = [
                "fixture entry.js",
                "a b",
                "a\"b",
                "ends\\",
                "two\\\\\"quotes",
                "",
                "한글",
                "🦀",
                "% & | ^ ! < > ; =",
            ];
            launch.args.extend(arguments.iter().map(|s| (*s).into()));
            env(&mut launch, "RPC_FIXTURE_한글", "값 🦀 공백");
            let output = run(launch).await.unwrap();
            assert_eq!(output.exit.code, Some(0));
            assert!(output.stderr.is_empty());
            assert!(output.stdout.starts_with(PRELUDE));
            let value: serde_json::Value =
                serde_json::from_slice(&output.stdout[PRELUDE.len()..]).unwrap();
            assert_eq!(value["args"], serde_json::json!(arguments));
            assert_eq!(
                std::path::PathBuf::from(value["executable"].as_str().unwrap())
                    .canonicalize()
                    .unwrap(),
                exe
            );
            assert_eq!(
                std::path::PathBuf::from(value["cwd"].as_str().unwrap())
                    .canonicalize()
                    .unwrap(),
                folder
            );
            assert_eq!(value["console"], false);
            let environment = value["environment"].as_object().unwrap();
            assert_eq!(environment["RPC_FIXTURE_한글"], "값 🦀 공백");
            assert_eq!(environment["RPC_FIXTURE_MODE"], "echo");
            // Rust/Windows may include SYSTEMROOT even with env_clear; freeze the actual
            // observed behavior after the first gate instead of accepting arbitrary keys.
            let extra: Vec<_> = environment
                .keys()
                .filter(|k| !k.starts_with("RPC_FIXTURE_"))
                .cloned()
                .collect();
            assert_eq!(extra, Vec::<String>::new());
        }
    });
}

#[test]
fn inherited_environment_preserves_and_overrides() {
    if supervised("transport::inherited_environment_preserves_and_overrides") {
        return;
    }
    test(async {
        // AC5 / ST-4: parent test environment is never mutated or printed.
        let mut launch = spec("inherit", Termination::Cooperative);
        env(&mut launch, "RPC_FIXTURE_KEEP", "kept value");
        env(&mut launch, "RPC_FIXTURE_OVERRIDE", "old value");
        let output = run(launch).await.unwrap();
        let value: serde_json::Value =
            serde_json::from_slice(&output.stdout[PRELUDE.len()..]).unwrap();
        assert_eq!(
            value,
            serde_json::json!({"kept":"kept value", "override":"new value"})
        );
    });
}

#[test]
fn rejects_launch_before_spawn_and_keeps_original_paths() {
    if supervised("transport::rejects_launch_before_spawn_and_keeps_original_paths") {
        return;
    }
    test(async {
        // AC3 / WU-2, WU-9. These inputs never execute a shim or PATH search.
        for (path, kind) in [
            ("relative.exe", ErrorKind::RelativeExecutable),
            ("bare", ErrorKind::RelativeExecutable),
            ("C:/fixture/no.CmD", ErrorKind::ScriptShim),
            ("C:/fixture/no.BAT", ErrorKind::ScriptShim),
            ("C:/fixture/entry.js", ErrorKind::NotExecutable),
            ("C:/fixture/not-present.exe", ErrorKind::MissingExecutable),
        ] {
            let mut launch = spec("echo", Termination::Cooperative);
            launch.executable = path.into();
            let error = run(launch).await.unwrap_err();
            assert_eq!(error.error.kind, kind);
            assert_eq!(error.error.path, Some(path.into()));
        }
        let mut launch = spec("echo", Termination::Cooperative);
        launch.cwd = launch.cwd.join("missing");
        let cwd = launch.cwd.clone();
        let error = run(launch).await.unwrap_err();
        assert_eq!(error.error.kind, ErrorKind::InvalidWorkingDirectory);
        assert_eq!(error.error.path, Some(cwd));
        let mut launch = spec("echo", Termination::Cooperative);
        env(&mut launch, "bad=name", "unused");
        assert_eq!(
            run(launch).await.unwrap_err().error.kind,
            ErrorKind::InvalidEnvironment
        );
    });
}

#[test]
fn captures_bytes_stderr_numeric_exit_and_true_empty_output() {
    if supervised("transport::captures_bytes_stderr_numeric_exit_and_true_empty_output") {
        return;
    }
    test(async {
        // AC6-7: no interpretation.
        let output = run(spec("bytes", Termination::Cooperative)).await.unwrap();
        assert_eq!(output.stdout, [PRELUDE, &[0xff, 0, 0xfe]].concat());
        assert_eq!(output.stderr, b"fixture stderr\x00\xff");
        assert_eq!(output.exit.code, Some(4));
        assert_eq!(
            run(spec("status_high", Termination::Cooperative))
                .await
                .unwrap()
                .exit
                .code,
            Some(4_294_967_295)
        );
        // A quiet empty list makes this same test-only executable emit zero bytes.
        let mut launch = spec("empty", Termination::Cooperative);
        launch.args = [
            "--list",
            "--exact",
            "no_such_rpc_fixture",
            "--format",
            "terse",
        ]
        .into_iter()
        .map(Into::into)
        .collect();
        let output = run(launch).await.unwrap();
        assert!(output.stdout.is_empty(), "{:?}", output.stdout);
        assert!(output.stderr.is_empty());
        assert_eq!(output.exit.code, Some(0));
    });
}

#[test]
fn reordered_responses_unique_ids_and_last_reply_survive_exit() {
    if supervised("transport::reordered_responses_unique_ids_and_last_reply_survive_exit") {
        return;
    }
    test(async {
        // AC8-9,14,23: asynchronous futures, reversed replies, final buffered reply.
        let mut peer = Fixture::start("reverse", Termination::OwnedTree).await;
        let first = peer.conn().request("first", None).unwrap();
        let second = peer.conn().request("second", None).unwrap();
        assert_ne!(first.id, second.id);
        let (first, second) = futures::join!(first, second);
        assert_eq!(first.unwrap().field("result").unwrap().get(), "\"rpc:1\"");
        assert_eq!(second.unwrap().field("result").unwrap().get(), "\"rpc:2\"");
        peer.conn().close_stdin();
        assert_eq!(peer.conn().wait().await.unwrap().code, Some(0));
        let mut peer = Fixture::start("last", Termination::OwnedTree).await;
        let reply = peer.conn().request("once", None).unwrap().await.unwrap();
        assert!(reply.field("result").is_some());
        assert_eq!(peer.conn().wait().await.unwrap().code, Some(0));
    });
}

#[test]
fn duplex_ids_precision_extensions_and_explicit_notification() {
    if supervised("transport::duplex_ids_precision_extensions_and_explicit_notification") {
        return;
    }
    test(async {
        // AC8-10: T003 report section 1 permission requests; FB-2 no value loss.
        let mut peer = Fixture::start("duplex", Termination::OwnedTree).await;
        let a = peer.message().await;
        let b = peer.message().await;
        let MessageKind::Request { id: a_id, .. } = &a.kind else {
            panic!()
        };
        let MessageKind::Request { id: b_id, .. } = &b.kind else {
            panic!()
        };
        assert_eq!(a_id, &Id::String("1".into()));
        assert_eq!(b_id, &Id::Number("1".into()));
        assert_eq!(
            a.field("params").unwrap().get(),
            r#"{"n":184467440737095516160,"d":0.123456789012345678901234567890}"#
        );
        assert_eq!(a.field("extension").unwrap().get(), r#"{"keep":true}"#);
        peer.conn()
            .respond(a_id, Outcome::Result(&raw("true")))
            .unwrap()
            .await
            .unwrap();
        peer.conn()
            .respond(
                b_id,
                Outcome::Error(&raw(r#"{"code":-7,"message":"denied","data":[1,2]}"#)),
            )
            .unwrap()
            .await
            .unwrap();
        let a = peer.message().await;
        let b = peer.message().await;
        assert!(a.field("params").unwrap().get().contains("\"id\":\"1\""));
        assert!(b.field("params").unwrap().get().contains("\"id\":1"));
        peer.conn()
            .notify("explicit", Some(&raw("[]")))
            .unwrap()
            .await
            .unwrap();
        assert_eq!(
            peer.message().await.field("method").unwrap().get(),
            "\"notified\""
        );
        peer.conn().close_stdin();
        peer.conn().wait().await.unwrap();
        for mode in ["last", "error"] {
            let mut peer = Fixture::start(mode, Termination::OwnedTree).await;
            let response = peer
                .conn()
                .request("precision", None)
                .unwrap()
                .await
                .unwrap();
            let body = response
                .field(if mode == "error" { "error" } else { "result" })
                .unwrap()
                .get();
            assert!(body.contains("184467440737095516160"));
            assert!(body.contains("0.123456789012345678901234567890"));
            assert!(response.field("unknown").is_some());
            peer.conn().close_stdin();
            peer.conn().wait().await.unwrap();
        }
    });
}

#[test]
fn malformed_input_is_visible_and_connection_continues() {
    if supervised("transport::malformed_input_is_visible_and_connection_continues") {
        return;
    }
    test(async {
        // AC11 / ER-1,2,4: distinct recoverable line failures with bytes.
        let mut peer = Fixture::start("invalid", Termination::OwnedTree).await;
        for kind in [
            ErrorKind::InvalidJson,
            ErrorKind::InvalidUtf8,
            ErrorKind::InvalidVersion,
            ErrorKind::BatchUnsupported,
            ErrorKind::UnknownId,
            ErrorKind::InvalidResponse,
            ErrorKind::InvalidResponse,
        ] {
            let Event::Fault(error) = peer.events.next().await.unwrap() else {
                panic!()
            };
            assert_eq!(error.kind, kind);
            assert!(!error.excerpt.is_empty());
        }
        // Contract 20 amends "malformed input is not discarded" for device
        // connections only: a `connect` connection delivered these and drops nothing.
        assert_eq!(peer.conn().dropped(), DropCount::default());
        assert!(
            peer.conn()
                .request("still-open", None)
                .unwrap()
                .await
                .is_ok()
        );
        peer.conn().close_stdin();
        peer.conn().wait().await.unwrap();
        let mut peer = Fixture::start("duplicate", Termination::OwnedTree).await;
        peer.conn().request("once", None).unwrap().await.unwrap();
        let Event::Fault(error) = peer.events.next().await.unwrap() else {
            panic!()
        };
        assert_eq!(error.kind, ErrorKind::DuplicateResponse);
        assert!(!error.excerpt.is_empty());
    });
}

#[test]
fn requests_are_sent_once_and_dropping_wait_does_not_send_cancel() {
    if supervised("transport::requests_are_sent_once_and_dropping_wait_does_not_send_cancel") {
        return;
    }
    test(async {
        // AC13-15 / I7 / HB-2. Read peer's own journal.
        for mode in ["lost", "no_response"] {
            let release = Signal::new();
            let eof = Signal::new();
            let mut launch = spec(mode, Termination::OwnedTree);
            let path = launch.cwd.join("received.jsonl");
            env(&mut launch, "RPC_FIXTURE_RELEASE", &release.name);
            env(&mut launch, "RPC_FIXTURE_EOF", &eof.name);
            let (mut connection, _events) = connect(launch).await.unwrap();
            let process = handle(connection.pid());
            let pending = connection
                .request("single-action", Some(&raw("{}")))
                .unwrap();
            if mode == "lost" {
                assert_eq!(
                    pending.await.unwrap_err(),
                    RequestError::NoResponse(EndReason::StdoutClosed)
                );
            } else {
                drop(pending);
                connection
                    .notify("explicit-notification", None)
                    .unwrap()
                    .await
                    .unwrap();
                connection.close_stdin();
            }
            connection.wait().await.unwrap();
            ended(&process);
            let received = std::fs::read_to_string(path).unwrap();
            let lines: Vec<_> = received.lines().collect();
            assert_eq!(lines.len(), if mode == "lost" { 1 } else { 2 });
            assert_eq!(received.matches("single-action").count(), 1);
            assert!(!received.contains("cancel"));
        }
    });
}

#[test]
fn stdout_close_finishes_pending_without_killing_cooperative_child() {
    if supervised("transport::stdout_close_finishes_pending_without_killing_cooperative_child") {
        return;
    }
    test(async {
        // AC14,18: pipe EOF and process lifetime are independent (I8, HB-1).
        let mut peer = Fixture::start("closed_stdout", Termination::Cooperative).await;
        match peer.conn().request("unanswered", None) {
            Ok(pending) => assert_eq!(
                pending.await.unwrap_err(),
                RequestError::NoResponse(EndReason::StdoutClosed)
            ),
            Err(error) => assert_eq!(error.kind, ErrorKind::Closed),
        }
        peer.eof.wait();
        assert_eq!(peer.conn().termination().await, EndReason::StdoutClosed);
        let mut observed = Box::pin(peer.conn().process_exit());
        assert!(futures::FutureExt::now_or_never(observed.as_mut()).is_none());
        assert!(alive(&peer.processes[0]));
        assert_eq!(
            peer.conn().terminate().await.unwrap_err().kind,
            ErrorKind::ForceForbidden
        );
        peer.release.set();
        assert_eq!(observed.await.unwrap().code, Some(0));
        assert_eq!(peer.conn().wait().await.unwrap().code, Some(0));
    });
}

#[test]
fn write_failure_ends_pending_without_retry() {
    if supervised("transport::write_failure_ends_pending_without_retry") {
        return;
    }
    test(async {
        // AC13, ER-5: write failure is typed and may indicate partial delivery.
        let mut peer = Fixture::start("closed_stdin", Termination::Cooperative).await;
        peer.eof.wait();
        let pending = peer.conn().request("only-once", None).unwrap();
        let error = pending.await.unwrap_err();
        assert!(matches!(
            error,
            RequestError::NoResponse(EndReason::Fault(Error {
                kind: ErrorKind::Write,
                ..
            }))
        ));
        assert_eq!(
            peer.conn().request("later", None).err().unwrap().kind,
            ErrorKind::Closed
        );
        assert!(alive(&peer.processes[0]));
        assert!(
            std::fs::read(peer.cwd.join("received.jsonl"))
                .unwrap()
                .is_empty()
        );
        peer.release.set();
        peer.conn().wait().await.unwrap();
    });
}

#[test]
fn all_pending_finish_on_stdout_eof_before_process_exit() {
    if supervised("transport::all_pending_finish_on_stdout_eof_before_process_exit") {
        return;
    }
    test(async {
        // AC14,18: all requests wake even though the cooperative peer remains alive.
        let mut peer = Fixture::start("close_after_three", Termination::Cooperative).await;
        let mut pending = Vec::new();
        for _ in 0..3 {
            pending.push(peer.conn().request("one-delivery", None).unwrap());
        }
        for pending in pending {
            assert_eq!(
                pending.await.unwrap_err(),
                RequestError::NoResponse(EndReason::StdoutClosed)
            );
        }
        peer.eof.wait();
        assert!(alive(&peer.processes[0]));
        let journal = std::fs::read_to_string(peer.cwd.join("received.jsonl")).unwrap();
        assert_eq!(journal.lines().count(), 3);
        for id in 1..=3 {
            assert_eq!(journal.matches(&format!("rpc:{id}")).count(), 1);
        }
        peer.release.set();
        peer.conn().wait().await.unwrap();
    });
}

#[test]
fn pending_capacity_and_id_history_are_bounded() {
    if supervised("transport::pending_capacity_and_id_history_are_bounded") {
        return;
    }
    test(async {
        // AC9 and memory constraint: response-future cancellation reserves its id.
        let mut peer = Fixture::start("no_response", Termination::OwnedTree).await;
        let mut pending = Vec::new();
        for _ in 0..MAX_PENDING_REQUESTS {
            pending.push(peer.conn().request("no-reply", None).unwrap());
            assert_eq!(
                peer.message().await.field("method").unwrap().get(),
                "\"observed\""
            );
        }
        assert_eq!(
            peer.conn().request("over-limit", None).err().unwrap().kind,
            ErrorKind::PendingLimit
        );
        drop(pending);
        assert_eq!(
            peer.conn()
                .request("still-reserved", None)
                .err()
                .unwrap()
                .kind,
            ErrorKind::PendingLimit
        );
        peer.conn().close_stdin();
        peer.conn().wait().await.unwrap();
        let mut peer = Fixture::start("reply_observed", Termination::OwnedTree).await;
        let mut unread = Vec::new();
        for _ in 0..MAX_PENDING_REQUESTS {
            unread.push(peer.conn().request("unconsumed", None).unwrap());
            // Same stdout reader delivers the response before this notification.
            assert_eq!(
                peer.message().await.field("method").unwrap().get(),
                "\"delivered\""
            );
        }
        assert_eq!(
            peer.conn().request("bounded", None).err().unwrap().kind,
            ErrorKind::PendingLimit
        );
        unread.pop().unwrap().await.unwrap();
        peer.conn()
            .request("released-slot", None)
            .unwrap()
            .await
            .unwrap();
        drop(unread);
        peer.conn().close_stdin();
        peer.conn().wait().await.unwrap();
        let mut peer = Fixture::start("reply", Termination::OwnedTree).await;
        let mut ids = std::collections::BTreeSet::new();
        for _ in 0..MAX_PENDING_REQUESTS + 4 {
            let response = peer.conn().request("reply", None).unwrap();
            assert!(ids.insert(response.id.clone()));
            response.await.unwrap();
        }
        peer.conn().close_stdin();
        peer.conn().wait().await.unwrap();
    });
}

#[test]
fn rpc_stderr_is_separate_and_complete() {
    if supervised("transport::rpc_stderr_is_separate_and_complete") {
        return;
    }
    test(async {
        // AC6,23: bytes, not decoded or mixed into stdout.
        let mut peer = Fixture::start("stderr", Termination::OwnedTree).await;
        peer.conn().request("reply", None).unwrap().await.unwrap();
        peer.conn().close_stdin();
        peer.conn().wait().await.unwrap();
        let mut stderr = hbs_testkit::StreamedStderr::default();
        while let Some(event) = peer.events.next().await {
            match event {
                Event::Stderr(bytes) => stderr.push(&bytes),
                Event::StderrDropped(loss) => {
                    assert!(!loss.overflowed);
                    stderr.dropped(loss.bytes);
                }
                Event::Ended(_) => {}
                event => panic!("{event:?}"),
            }
        }
        let loss = peer.conn().stderr_loss();
        stderr.finish(loss.bytes, loss.overflowed);
        stderr.assert_bytes(b"separate stderr\x00\xff");
    });
}

// This fixture can drop Events independently of its process owner. All waits
// run inside a supervised worker; its files use spec()'s unique folder in the
// worker's case folder, which the supervisor removes after a successful case.
struct StderrPeer {
    connection: Connection,
    events: Option<Events>,
    cwd: std::path::PathBuf,
    process: std::os::windows::io::OwnedHandle,
    start: Signal,
    written: Signal,
    release: Signal,
}

impl StderrPeer {
    async fn start(mode: &str, policy: Termination) -> Self {
        let start = Signal::new();
        let written = Signal::new();
        let release = Signal::new();
        let mut launch = spec(mode, policy);
        env(&mut launch, "RPC_FIXTURE_START", &start.name);
        env(&mut launch, "RPC_FIXTURE_EOF", &written.name);
        env(&mut launch, "RPC_FIXTURE_RELEASE", &release.name);
        let cwd = launch.cwd.clone();
        let (connection, events) = connect(launch).await.unwrap();
        let process = handle(connection.pid());
        let mut peer = Self {
            connection,
            events: Some(events),
            cwd,
            process,
            start,
            written,
            release,
        };
        for expected in [b"".as_slice(), b"running 1 test".as_slice()] {
            let Event::Fault(error) = peer.events().next().await.unwrap() else {
                panic!("expected libtest prelude")
            };
            assert_eq!(error.kind, ErrorKind::InvalidJson);
            assert_eq!(error.excerpt, expected);
        }
        let Event::Message(message) = peer.events().next().await.unwrap() else {
            panic!("expected ready message")
        };
        assert_eq!(message.field("method").unwrap().get(), "\"ready\"");
        peer
    }

    fn events(&mut self) -> &mut Events {
        self.events.as_mut().unwrap()
    }

    fn assert_all_writes_succeeded(&self) {
        assert_eq!(
            std::fs::read_to_string(self.cwd.join("stderr-write.txt")).unwrap(),
            format!("{}\nfalse\n", peer::STDERR_BURST_BYTES)
        );
    }
}

impl Drop for StderrPeer {
    fn drop(&mut self) {
        // Release every peer barrier even if an assertion unwinds. Cooperative
        // peers leave by their own protocol; only this fixture's PID is awaited.
        self.start.set();
        self.release.set();
        ended(&self.process);
    }
}

#[test]
fn bounded_device_stderr_capture_preserves_a_burst_without_consuming_event_slots() {
    if supervised(
        "transport::bounded_device_stderr_capture_preserves_a_burst_without_consuming_event_slots",
    ) {
        return;
    }
    test(async {
        let start = Signal::new();
        let written = Signal::new();
        let release = Signal::new();
        let mut launch = spec("stderr_overflow", Termination::OwnedTree);
        env(&mut launch, "RPC_FIXTURE_START", &start.name);
        env(&mut launch, "RPC_FIXTURE_EOF", &written.name);
        env(&mut launch, "RPC_FIXTURE_RELEASE", &release.name);
        let (connection, mut events, capture) = connect_device_capturing_stderr(
            launch,
            DevicePolicy {
                classify: |_| Intake::Normal,
                reserve: 0,
            },
        )
        .await
        .unwrap();
        start.set();
        written.wait();
        release.set();
        assert_eq!(connection.wait().await.unwrap().code, Some(0));
        let raw = capture.await.unwrap();
        assert_eq!(raw, vec![b'x'; peer::STDERR_BURST_BYTES]);
        let mut methods = Vec::new();
        while let Some(event) = events.next().await {
            match event {
                Event::Message(m) => methods.push(m.field("method").unwrap().get().to_owned()),
                Event::Fault(e) if e.kind == ErrorKind::InvalidJson => {}
                Event::Ended(_) => {}
                other => panic!("unexpected stream event: {other:?}"),
            }
        }
        assert_eq!(methods, [r#""ready""#, r#""after-stderr""#]);
        assert_eq!(connection.stderr_loss(), StderrLoss::default());
    });
}

#[test]
fn stderr_overflow_preserves_rpc_and_reports_every_discarded_byte() {
    if supervised("transport::stderr_overflow_preserves_rpc_and_reports_every_discarded_byte") {
        return;
    }
    test(async {
        for policy in [Termination::Cooperative, Termination::OwnedTree] {
            let mut peer = StderrPeer::start("stderr_overflow", policy).await;
            peer.start.set();
            // No Events are consumed until all writes and worker reads finish.
            // The peer needs more than the bounded queue's storage to finish.
            peer.written.wait();
            peer.assert_all_writes_succeeded();
            assert!(peer.connection.end_reason().is_none());
            assert!(alive(&peer.process));
            peer.release.set();
            assert_eq!(peer.connection.wait().await.unwrap().code, Some(0));
            let mut received = 0;
            let mut discarded = 0;
            let mut messages = 0;
            let mut ended = false;
            while let Some(event) = peer.events().next().await {
                assert!(!ended, "event after terminal");
                match event {
                    Event::Stderr(bytes) => {
                        assert!(bytes.len() <= 4096);
                        assert!(bytes.iter().all(|byte| *byte == b'x'));
                        received += bytes.len() as u64;
                    }
                    Event::StderrDropped(loss) => {
                        assert!(!loss.overflowed);
                        assert!(loss.bytes > 0);
                        discarded += loss.bytes;
                    }
                    Event::Message(message) => {
                        assert_eq!(message.field("method").unwrap().get(), "\"after-stderr\"");
                        messages += 1;
                    }
                    Event::Ended(EndReason::StdoutClosed) => {
                        assert_eq!(received + discarded, peer::STDERR_BURST_BYTES as u64);
                        ended = true;
                    }
                    event => panic!("unexpected overflow event: {event:?}"),
                }
            }
            assert!(ended);
            assert_eq!(messages, 1);
            assert!(received <= ((EVENT_CAPACITY - 1) * 4096) as u64);
            assert!(discarded > 0);
            assert_eq!(
                peer.connection.stderr_loss(),
                StderrLoss {
                    bytes: discarded,
                    overflowed: false
                }
            );
        }
    });
}

#[test]
fn mixed_overflow_reports_stderr_before_the_terminal_fault() {
    if supervised("transport::mixed_overflow_reports_stderr_before_the_terminal_fault") {
        return;
    }
    test(async {
        for policy in [Termination::Cooperative, Termination::OwnedTree] {
            let mut peer = StderrPeer::start("stderr_mixed_overflow", policy).await;
            let pending = peer.connection.request("unanswered", None).unwrap();
            peer.start.set();
            peer.written.wait();
            peer.assert_all_writes_succeeded();
            assert!(matches!(
                pending.await,
                Err(RequestError::NoResponse(EndReason::Fault(Error {
                    kind: ErrorKind::QueueFull,
                    ..
                })))
            ));
            peer.release.set();
            assert_eq!(peer.connection.wait().await.unwrap().code, Some(0));
            let mut received = 0;
            let mut discarded = 0;
            let mut terminal = false;
            while let Some(event) = peer.events().next().await {
                assert!(!terminal, "event after QueueFull");
                match event {
                    Event::Stderr(bytes) => received += bytes.len() as u64,
                    Event::StderrDropped(loss) => {
                        assert!(!loss.overflowed);
                        discarded += loss.bytes;
                    }
                    Event::Message(message) => {
                        assert_eq!(message.field("method").unwrap().get(), "\"flood\"");
                    }
                    Event::Fault(error) => {
                        assert_eq!(error.kind, ErrorKind::QueueFull);
                        assert_eq!(received + discarded, peer::STDERR_BURST_BYTES as u64);
                        assert_eq!(peer.connection.stderr_loss().bytes, discarded);
                        terminal = true;
                    }
                    event => panic!("unexpected mixed-overflow event: {event:?}"),
                }
            }
            assert!(terminal);
            assert!(discarded > 0);
            assert!(peer.events().next().await.is_none());
        }
    });
}

#[test]
fn stderr_is_drained_after_receiver_drop_and_terminal_event() {
    if supervised("transport::stderr_is_drained_after_receiver_drop_and_terminal_event") {
        return;
    }
    test(async {
        for policy in [Termination::Cooperative, Termination::OwnedTree] {
            for mode in ["stderr_dropped_events", "stderr_after_terminal"] {
                let mut peer = StderrPeer::start(mode, policy).await;
                if mode == "stderr_dropped_events" {
                    drop(peer.events.take());
                    peer.start.set();
                    peer.written.wait();
                    peer.assert_all_writes_succeeded();
                    assert!(peer.connection.end_reason().is_none());
                } else {
                    let pending = peer.connection.request("unanswered", None).unwrap();
                    peer.start.set();
                    peer.written.wait();
                    assert!(matches!(
                        pending.await,
                        Err(RequestError::NoResponse(EndReason::Fault(Error {
                            kind: ErrorKind::QueueFull,
                            ..
                        })))
                    ));
                    let mut terminal = false;
                    while let Some(event) = peer.events().next().await {
                        assert!(!terminal);
                        match event {
                            Event::Message(_) => {}
                            Event::Fault(error) => {
                                assert_eq!(error.kind, ErrorKind::QueueFull);
                                terminal = true;
                            }
                            event => panic!("unexpected terminal event: {event:?}"),
                        }
                    }
                    assert!(terminal);
                    assert_eq!(peer.connection.stderr_loss(), StderrLoss::default());
                }
                assert!(alive(&peer.process));
                // In the terminal case, only now may the peer start stderr.
                peer.release.set();
                assert_eq!(peer.connection.wait().await.unwrap().code, Some(0));
                peer.assert_all_writes_succeeded();
                assert_eq!(
                    peer.connection.stderr_loss(),
                    StderrLoss {
                        bytes: peer::STDERR_BURST_BYTES as u64,
                        overflowed: false
                    }
                );
                if let Some(events) = &mut peer.events {
                    assert!(events.next().await.is_none(), "terminal stream reopened");
                }
            }
        }
    });
}

#[test]
fn cancelling_capture_future_obeys_the_launch_policy() {
    if supervised("transport::cancelling_capture_future_obeys_the_launch_policy") {
        return;
    }
    // AC16-18 / I8: run() cancellation has the same ownership as connect().
    for policy in [
        Termination::OwnedTree,
        Termination::Cooperative,
        Termination::SafeOnEof,
    ] {
        let release = Signal::new();
        let eof = Signal::new();
        let mut launch = spec("hold", policy);
        let cwd = launch.cwd.clone();
        env(&mut launch, "RPC_FIXTURE_RELEASE", &release.name);
        env(&mut launch, "RPC_FIXTURE_EOF", &eof.name);
        let (abort, registration) = futures::future::AbortHandle::new_pair();
        let worker = std::thread::spawn(move || {
            futures::executor::block_on(futures::future::Abortable::new(run(launch), registration))
        });
        eof.wait();
        let pid: u32 = std::fs::read_to_string(cwd.join("pid.txt"))
            .unwrap()
            .parse()
            .unwrap();
        let process = handle(pid);
        abort.abort();
        assert!(worker.join().unwrap().is_err());
        if policy != Termination::OwnedTree {
            assert!(alive(&process));
            release.set();
        }
        ended(&process);
    }
}

#[test]
fn oversized_line_and_unread_events_are_bounded_and_fatal() {
    if supervised("transport::oversized_line_and_unread_events_are_bounded_and_fatal") {
        return;
    }
    test(async {
        // AC12 and memory constraint / ST-3. Only one 4 KiB chunk in peer generation.
        let mut peer = Fixture::start("long", Termination::Cooperative).await;
        let Event::Fault(error) = peer.events.next().await.unwrap() else {
            panic!()
        };
        assert_eq!(error.kind, ErrorKind::LineLimit);
        assert_eq!(error.excerpt.len(), 512);
        peer.eof.wait();
        assert!(alive(&peer.processes[0]));
        peer.release.set();
        peer.conn().wait().await.unwrap();
        let mut peer = Fixture::start("flood", Termination::OwnedTree).await;
        if let Ok(pending) = peer.conn().request("unanswered", None) {
            assert!(pending.await.is_err());
        }
        let mut count = 0;
        while let Some(event) = peer.events.next().await {
            count += 1;
            if let Event::Fault(error) = event {
                assert_eq!(error.kind, ErrorKind::QueueFull);
                break;
            }
        }
        assert!(count <= EVENT_CAPACITY + 1);
        // F4 / AC24: QueueFull is the terminal stream item, not Ended. Reaping
        // still completes independently via wait/terminate after the stream ends.
        assert!(peer.events.next().await.is_none());
        peer.conn().terminate().await.unwrap();
        assert!(peer.events.next().await.is_none());
    });
}

#[test]
fn owned_tree_explicit_drop_and_owner_process_exit_reap_descendants() {
    if supervised("transport::owned_tree_explicit_drop_and_owner_process_exit_reap_descendants") {
        return;
    }
    test(async {
        // AC16-17,20: interfaces 4.9; T003 section 6/7.8. Only known own PIDs.
        for mode in ["explicit", "drop", "owner-exit"] {
            let mut peer = Fixture::start(
                if mode == "owner-exit" {
                    "owner_exit"
                } else {
                    "tree"
                },
                if mode == "owner-exit" {
                    Termination::Cooperative
                } else {
                    Termination::OwnedTree
                },
            )
            .await;
            let message = peer.message().await;
            let params: serde_json::Value =
                serde_json::from_str(message.field("params").unwrap().get()).unwrap();
            if mode == "owner-exit" {
                peer.track(params["child"].as_u64().unwrap() as u32);
                peer.track(params["grand"]["pid"].as_u64().unwrap() as u32);
            } else {
                peer.track(params["pid"].as_u64().unwrap() as u32);
            }
            for process in &peer.processes {
                assert!(alive(process));
            }
            if mode == "explicit" {
                peer.conn().terminate().await.unwrap();
                assert!(peer.processes.iter().all(|process| !alive(process)));
            } else if mode == "drop" {
                drop(peer.connection.take());
            } else {
                peer.conn().close_stdin();
                peer.conn().wait().await.unwrap();
            }
            for process in &peer.processes {
                ended(process);
                assert!(!alive(process));
            }
        }
    });
}

#[test]
fn cooperative_close_drop_and_caller_unwind_never_force_termination() {
    if supervised("transport::cooperative_close_drop_and_caller_unwind_never_force_termination") {
        return;
    }
    test(async {
        // AC18-19 / I8, HB-1: EOF is not forced termination; event releases the peer.
        for drop_mode in [false, true] {
            let mut peer = Fixture::start("hold", Termination::Cooperative).await;
            assert_eq!(
                peer.conn().terminate().await.unwrap_err().kind,
                ErrorKind::ForceForbidden
            );
            if drop_mode {
                drop(peer.connection.take());
            } else {
                peer.conn().close_stdin();
            }
            peer.eof.wait();
            assert!(alive(&peer.processes[0]));
            peer.release.set();
            if !drop_mode {
                assert_eq!(peer.conn().wait().await.unwrap().code, Some(0));
            }
        }
        let mut peer = Fixture::start("hold", Termination::Cooperative).await;
        let connection = peer.connection.take().unwrap();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            let _connection = connection;
            panic!("fixture caller failure");
        }));
        assert!(result.is_err());
        peer.eof.wait();
        assert!(alive(&peer.processes[0]));
        peer.release.set();
    });
}

#[test]
fn owned_root_exit_reaps_stdout_holding_descendant_before_wait_and_ended() {
    if supervised(
        "transport::owned_root_exit_reaps_stdout_holding_descendant_before_wait_and_ended",
    ) {
        return;
    }
    test(async {
        // AC17,20,24 / F1,F3: root exits naturally; its live descendant keeps
        // stdout open. Keep Connection alive to exclude kill-on-drop as evidence.
        for policy in [Termination::OwnedTree, Termination::SafeOnEof] {
            let mut peer = Fixture::start("root_exits", policy).await;
            // The descendant is also libtest: its two prelude lines use inherited stdout.
            for expected in [b"".as_slice(), b"running 1 test".as_slice()] {
                let Event::Fault(error) = peer.events.next().await.unwrap() else {
                    panic!()
                };
                assert_eq!(error.kind, ErrorKind::InvalidJson);
                assert_eq!(error.excerpt, expected);
            }
            let message = peer.message().await;
            let params: serde_json::Value =
                serde_json::from_str(message.field("params").unwrap().get()).unwrap();
            peer.track(params["pid"].as_u64().unwrap() as u32);
            assert!(peer.processes.iter().all(alive));
            peer.eof.set();
            assert_eq!(peer.conn().wait().await.unwrap().code, Some(0));
            assert!(peer.processes.iter().all(|process| !alive(process)));
            assert!(matches!(peer.events.next().await, Some(Event::Ended(_))));
            assert!(peer.events.next().await.is_none());
            assert!(peer.connection.is_some());
        }
    });
}

#[test]
fn owned_capture_reaps_stdout_holding_descendant_on_root_exit() {
    if supervised("transport::owned_capture_reaps_stdout_holding_descendant_on_root_exit") {
        return;
    }
    // AC7,17,20 / F1,F3: run cannot finish its captures until the descendant exits.
    for policy in [Termination::OwnedTree, Termination::SafeOnEof] {
        let release = Signal::new();
        let exit_root = Signal::new();
        let ready = Signal::new();
        let mut launch = spec("capture_root_exits", policy);
        let cwd = launch.cwd.clone();
        env(&mut launch, "RPC_FIXTURE_RELEASE", &release.name);
        env(&mut launch, "RPC_FIXTURE_EOF", &exit_root.name);
        env(&mut launch, "RPC_FIXTURE_READY", &ready.name);
        let worker = std::thread::spawn(move || futures::executor::block_on(run(launch)));
        ready.wait();
        let processes: Vec<_> = ["pid.txt", "descendant.txt"]
            .into_iter()
            .map(|file| {
                handle(
                    std::fs::read_to_string(cwd.join(file))
                        .unwrap()
                        .parse()
                        .unwrap(),
                )
            })
            .collect();
        assert!(processes.iter().all(alive));
        exit_root.set();
        let output = worker.join().unwrap().unwrap();
        assert_eq!(output.exit.code, Some(0));
        assert!(output.stderr.is_empty());
        assert!(processes.iter().all(|process| !alive(process)));
    }
}
