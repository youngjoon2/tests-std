//! Observe initialization cleanup before the fixture's own cleanup can mask it.
#![allow(
    clippy::unwrap_used,
    reason = "test setup and assertions fail loudly on purpose"
)]
use super::*;
use crate::{Environment, LaunchSpec, Termination};
use futures::{StreamExt, executor::block_on};
#[path = "../../tests/support/kit.rs"]
mod kit;
use kit::supervised;
use std::{
    io::{BufRead, Write},
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
};

struct Fixture {
    client: McpClient,
    process: OwnedHandle,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.client.close_stdin();
        unsafe {
            use windows::Win32::{
                Foundation::HANDLE,
                System::Threading::{INFINITE, WaitForSingleObject},
            };
            WaitForSingleObject(HANDLE(self.process.as_raw_handle()), INFINITE);
        }
    }
}

async fn notification(events: &mut McpEvents, expected: &str) {
    loop {
        let event = events.next().await.unwrap();
        if let McpEvent::Transport(Event::Message(message)) = event
            && matches!(&message.kind, MessageKind::Notification { method } if method == expected)
        {
            return;
        }
    }
}

#[test]
fn initialization_failure_and_abandonment_close_stdin_before_explicit_close() {
    if supervised(
        "mcp::tests::initialization_failure_and_abandonment_close_stdin_before_explicit_close",
    ) {
        return;
    }
    block_on(async {
        for mode in ["failure", "abandon"] {
            let cwd = kit::directory("peer");
            let (connection, events) = crate::connect(LaunchSpec {
                executable: std::env::current_exe().unwrap(),
                args: [
                    "--exact",
                    "mcp::tests::stdin_peer",
                    "--nocapture",
                    "--quiet",
                ]
                .map(Into::into)
                .into(),
                cwd: cwd.canonicalize().unwrap(),
                environment: Environment::ExplicitOnly(vec![(
                    "MCP_STDIN_FIXTURE".into(),
                    mode.into(),
                )]),
                termination: Termination::Cooperative,
            })
            .await
            .unwrap();
            let process = unsafe {
                use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE};
                OwnedHandle::from_raw_handle(
                    OpenProcess(PROCESS_SYNCHRONIZE, false, connection.pid())
                        .unwrap()
                        .0,
                )
            };
            let (client, mut events) = McpClient::new(connection, events);
            let mut fixture = Fixture { client, process };
            let pending = fixture.client.initialize().unwrap();
            notification(&mut events, "fixture/received").await;
            if mode == "abandon" {
                drop(pending);
            } else {
                assert!(matches!(pending.await, Err(McpError::InvalidResult { .. })));
            }

            // Deterministic negative observation at the actual writer, not the
            // MCP phase gate. A missing guard close fails here without hanging.
            let probe = lock(&fixture.client.session)
                .connection
                .notify("fixture/probe", None);
            assert!(
                matches!(
                    probe,
                    Err(Error {
                        kind: crate::ErrorKind::Closed,
                        ..
                    })
                ),
                "stdin writer still open: {mode}"
            );
            // Also observe real pipe EOF and voluntary process exit before
            // calling close or dropping the client.
            notification(&mut events, "fixture/eof").await;
            assert_eq!(fixture.client.wait().await.unwrap().code, Some(0));
        }
    });
}

#[test]
fn stdin_peer() {
    let Ok(mode) = std::env::var("MCP_STDIN_FIXTURE") else {
        return;
    };
    let mut input = std::io::stdin().lock();
    let mut line = String::new();
    assert!(input.read_line(&mut line).unwrap() > 0);
    let message = Message::parse(line.as_bytes()).unwrap();
    let id = message.field("id").unwrap().get();
    if mode == "failure" {
        println!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{}}}}"#);
    }
    println!(r#"{{"jsonrpc":"2.0","method":"fixture/received"}}"#);
    std::io::stdout().flush().unwrap();
    line.clear();
    // On a mutation the probe may have been queued before the parent detects
    // failure. Drain it so fixture cleanup still ends this exact child.
    while input.read_line(&mut line).unwrap() != 0 {
        line.clear();
    }
    println!(r#"{{"jsonrpc":"2.0","method":"fixture/eof"}}"#);
    std::io::stdout().flush().unwrap();
    std::process::exit(0);
}
