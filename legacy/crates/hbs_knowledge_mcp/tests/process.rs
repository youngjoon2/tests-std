#![cfg(windows)]
// LN-3: test setup and assertions fail loudly; no allow in product code.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use hbs_rpc as test_rpc;
// Reuse T040/T056's entire-case deadline, output relay, exclusive directory and
// owned Job cleanup. Includes synchronous IO, spawn, joins, wait and Drop.
#[path = "../../hbs_rpc/tests/support/bounded.rs"]
mod bounded;
#[path = "support/fixture.rs"]
mod fixture;
#[path = "support/wire.rs"]
mod wire;
use bounded::block_on;
use futures::{Future, StreamExt, future::poll_fn};
use hbs_knowledge_mcp::*;
use hbs_rpc::{mcp::*, *};
use std::{
    ffi::OsString,
    fs,
    io::{BufRead, BufReader, Write},
    os::windows::{fs::OpenOptionsExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    task::Poll,
};

fn executable() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_hbs_knowledge_mcp"))
}
struct Peer {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
}
impl Peer {
    fn start(path: &Path) -> Self {
        Self::args(server_args(path).unwrap(), path.parent().unwrap())
    }
    fn args(args: Vec<OsString>, cwd: &Path) -> Self {
        // I10 launch rules: absolute native exe, separate argv, no shell/PATH,
        // hidden console. This child inherits the supervisor's OwnedTree Job.
        let mut child = Command::new(executable())
            .args(args)
            .current_dir(cwd)
            .creation_flags(0x08000000)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let input = child.stdin.take();
        let output = BufReader::new(child.stdout.take().unwrap());
        Self {
            child,
            input,
            output,
        }
    }
    fn send(&mut self, line: &str) {
        writeln!(self.input.as_mut().unwrap(), "{line}").unwrap();
    }
    fn read(&mut self) -> String {
        eprintln!("waiting for literal server response");
        let mut line = String::new();
        assert!(
            self.output.read_line(&mut line).unwrap() > 0,
            "server EOF before reply"
        );
        assert!(line.ends_with('\n'));
        line.pop();
        line
    }
    fn finish(mut self) -> std::process::Output {
        self.input.take();
        let output = self.child.wait_with_output().unwrap();
        // stdout was taken above: assert EOF through the actual reader too.
        let mut tail = String::new();
        assert_eq!(
            self.output.read_line(&mut tail).unwrap(),
            0,
            "unexpected stdout after final reply"
        );
        output
    }
}

fn snapshot_file() -> PathBuf {
    let cwd = bounded::directory("fake-knowledge").canonicalize().unwrap();
    let path = cwd.join("가짜 지식 snapshot.json");
    fs::write(&path, fixture::BYTES).unwrap();
    path
}

#[test]
fn native_server_literal_roundtrip_and_eof() {
    if bounded::supervise("knowledge-tests") {
        return;
    }
    let path = snapshot_file();
    // AC3/4/5/8/11: wire literals and expected bytes are independently authored.
    for requested in ["2025-11-25", "2025-06-18", "2024-11-05", "fake-future"] {
        let mut peer = Peer::start(&path);
        peer.send(&wire::INIT.replace("2025-11-25", requested));
        let chosen = if requested == "fake-future" {
            "2025-11-25"
        } else {
            requested
        };
        assert_eq!(peer.read(), wire::initialized(chosen));
        peer.send(wire::READY);
        peer.send(wire::LIST);
        assert_eq!(peer.read(), wire::listed());
        peer.send(wire::SEARCH);
        assert_eq!(
            peer.read(),
            wire::tool_result("2", wire::SEARCH_PAYLOAD, false)
        );
        peer.send(wire::VERSIONS);
        assert_eq!(
            peer.read(),
            wire::tool_result("3", wire::VERSIONS_PAYLOAD, false)
        );
        peer.send(r#"{"jsonrpc":"2.0","id":99,"method":"ping"}"#);
        assert_eq!(peer.read(), r#"{"jsonrpc":"2.0","id":99,"result":{}}"#);
        let output = peer.finish();
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
    }
}

#[test]
fn native_server_exposes_each_snapshot_problem_and_rejects_bad_argv() {
    if bounded::supervise("knowledge-tests") {
        return;
    }
    let path = snapshot_file();
    let cwd = path.parent().unwrap();
    // AC2/9: one actual server per failure kind; no synthesized empty catalog.
    let cases = [
        ("absent", None, "missing", SnapshotErrorKind::Missing),
        (
            "oversize",
            Some(vec![b' '; MAX_SNAPSHOT_BYTES + 1]),
            "too_large",
            SnapshotErrorKind::TooLarge,
        ),
        (
            "unknown-version",
            Some(br#"{"format_version":99}"#.to_vec()),
            "unsupported_version",
            SnapshotErrorKind::UnsupportedVersion,
        ),
        (
            "shape",
            Some(b"{}".to_vec()),
            "shape",
            SnapshotErrorKind::Shape,
        ),
        (
            "encoding",
            Some(vec![0xff]),
            "invalid_utf8",
            SnapshotErrorKind::InvalidUtf8,
        ),
    ];
    for (name, bytes, kind, expected) in cases {
        let path = cwd.join(name);
        if let Some(bytes) = bytes {
            fs::write(&path, bytes).unwrap();
        }
        assert_eq!(load_snapshot(&path).unwrap_err().kind, expected);
        assert_snapshot_error(&path, kind);
    }
    let _locked = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&path)
        .unwrap();
    assert_eq!(
        load_snapshot(&path).unwrap_err().kind,
        SnapshotErrorKind::ReadFailed
    );
    assert_snapshot_error(&path, "read_failed");
    assert_eq!(
        load_snapshot(cwd).unwrap_err().kind,
        SnapshotErrorKind::ReadFailed
    );
    for args in [
        vec![],
        vec!["--snapshot".into()],
        vec!["--snapshot".into(), "relative".into()],
        vec![
            "--snapshot".into(),
            path.as_os_str().to_owned(),
            "extra".into(),
        ],
    ] {
        let output = Peer::args(args, cwd).finish();
        assert_eq!(output.status.code(), Some(2));
        assert!(!output.stderr.is_empty());
    }
}
fn assert_snapshot_error(path: &Path, kind: &str) {
    let mut peer = Peer::start(path);
    peer.send(wire::INIT);
    let reply = peer.read();
    assert!(reply.starts_with(r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32020,"message":"Snapshot unavailable","data":{"surrogate":{"status":"unavailable"},"detail":{"kind":"#),"{reply}");
    assert!(reply.contains(&format!("\"kind\":\"{kind}\"")), "{reply}");
    assert!(peer.finish().status.success());
}

async fn drive<T>(events: &mut McpEvents, future: impl Future<Output = T>) -> T {
    let mut future = std::pin::pin!(future);
    poll_fn(|cx| {
        // T060: repoll the future after EVERY event (including None), rather
        // than losing the wake generated while processing a response event.
        for _ in 0..=EVENT_CAPACITY {
            if let Poll::Ready(value) = future.as_mut().poll(cx) {
                return Poll::Ready(value);
            }
            match events.poll_next_unpin(cx) {
                Poll::Ready(Some(McpEvent::Transport(Event::Fault(error)))) => {
                    panic!("transport fault: {error}")
                }
                Poll::Ready(Some(_)) => {}
                Poll::Ready(None) | Poll::Pending => return future.as_mut().poll(cx),
            }
        }
        cx.waker().wake_by_ref();
        Poll::Pending
    })
    .await
}

#[test]
fn existing_i10_mcp_client_lists_and_calls_the_native_server() {
    if bounded::supervise("knowledge-tests") {
        return;
    }
    let path = snapshot_file();
    // Ensure the public encoder agrees with the shared handwritten fixture.
    fs::write(&path, encode_snapshot(&fixture::snapshot()).unwrap()).unwrap();
    block_on(async {
        let (connection, events) = connect(LaunchSpec {
            executable: executable(),
            args: server_args(&path).unwrap(),
            cwd: path.parent().unwrap().to_owned(),
            environment: Environment::ExplicitOnly(vec![]),
            termination: Termination::OwnedTree,
        })
        .await
        .unwrap();
        let (mut client, mut events) = McpClient::new(connection, events);
        let pending = client.initialize().unwrap();
        let info = drive(&mut events, pending).await.unwrap();
        assert_eq!(info.protocol_version(), "2025-11-25");
        assert_eq!(info.capabilities().get(), r#"{"tools":{}}"#);
        let pending = client.list_tools().unwrap();
        let list = drive(&mut events, pending).await.unwrap();
        let actual = format!(
            "[{}]",
            list.tools
                .iter()
                .map(|v| v.get())
                .collect::<Vec<_>>()
                .join(",")
        );
        assert_eq!(actual, wire::TOOLS);
        let args = RawValue::from_string(r#"{"query":"fake-a"}"#.into()).unwrap();
        let pending = client.call_tool("studio_knowledge_search", &args).unwrap();
        let result = drive(&mut events, pending).await.unwrap();
        let expected = wire::tool_result("2", wire::SEARCH_PAYLOAD, false);
        // The client owns IDs; compare the entire result token without using
        // the server's parser to derive any expected value.
        let expected = expected
            .split_once("\"result\":")
            .unwrap()
            .1
            .strip_suffix('}')
            .unwrap();
        assert_eq!(result.field("result").unwrap().get(), expected);
        let closing = client.close();
        assert_eq!(drive(&mut events, closing).await.unwrap().code, Some(0));
    });
}
