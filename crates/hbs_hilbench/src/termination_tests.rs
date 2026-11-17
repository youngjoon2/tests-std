//! T063: only this test's peer, with kernel-event barriers and T040 supervision.
#![allow(clippy::unwrap_used)]
use crate::{Session, inspect_tests};
use futures::{Future, StreamExt};
use hbs_rpc::{
    EndReason, Environment, Event, LaunchSpec, Termination,
    mcp::{McpClient, McpEvent, McpEvents},
};
use serde_json::Value;
use std::{
    ffi::c_void,
    io::BufRead,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    sync::atomic::{AtomicU64, Ordering},
    task::{Context, Poll},
};

use inspect_tests::bounded::{block_on, directory, supervise};

const INFINITE: u32 = u32::MAX;
const WAIT_OBJECT_0: u32 = 0;
const SYNCHRONIZE: u32 = 0x0010_0000;
const STD_OUTPUT_HANDLE: u32 = -11_i32 as u32;
static NEXT: AtomicU64 = AtomicU64::new(0);

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateEventW(
        attributes: *const c_void,
        manual_reset: i32,
        initial_state: i32,
        name: *const u16,
    ) -> *mut c_void;
    fn OpenEventW(access: u32, inherit: i32, name: *const u16) -> *mut c_void;
    fn SetEvent(handle: *mut c_void) -> i32;
    fn WaitForSingleObject(handle: *mut c_void, milliseconds: u32) -> u32;
    fn GetStdHandle(kind: u32) -> *mut c_void;
    fn GetLastError() -> u32;
}

struct Barrier {
    name: String,
    handle: OwnedHandle,
}

impl Barrier {
    fn new() -> Self {
        let name = format!(
            "Local\\hbs-session-termination-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let wide: Vec<_> = name.encode_utf16().chain(Some(0)).collect();
        // The test owns this newly created event, never an existing event.
        let handle = unsafe {
            let raw = CreateEventW(std::ptr::null(), 1, 0, wide.as_ptr());
            assert!(!raw.is_null());
            assert_ne!(GetLastError(), 183, "test event already exists");
            OwnedHandle::from_raw_handle(raw)
        };
        Self { name, handle }
    }

    fn release(&self) {
        assert_ne!(unsafe { SetEvent(self.handle.as_raw_handle()) }, 0);
    }
}

fn await_barrier(name: &str) {
    let wide: Vec<_> = name.encode_utf16().chain(Some(0)).collect();
    let handle = unsafe {
        let raw = OpenEventW(SYNCHRONIZE, 0, wide.as_ptr());
        assert!(!raw.is_null());
        OwnedHandle::from_raw_handle(raw)
    };
    assert_eq!(
        unsafe { WaitForSingleObject(handle.as_raw_handle(), INFINITE) },
        WAIT_OBJECT_0
    );
}

/// Runs only in inspect_tests::peer_entry after the list response was flushed.
pub(crate) fn close_stdout_after_prepare(plan: &Value, input: &mut impl BufRead) {
    let barriers = &plan["termination_barriers"];
    await_barrier(barriers["close_stdout"].as_str().unwrap());
    // Close only our own stdout. The peer and stderr remain alive at the next
    // barrier, so neither process exit nor Event::Ended can explain the signal.
    let stdout = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
    assert!(!stdout.is_null() && stdout as isize != -1);
    drop(unsafe { OwnedHandle::from_raw_handle(stdout) });
    await_barrier(barriers["finish"].as_str().unwrap());
    // Session close/Drop must still release stdin while signal clones survive.
    let mut line = String::new();
    assert_eq!(input.read_line(&mut line).unwrap(), 0);
    std::process::exit(0);
}

struct Peer {
    session: Option<Session>,
    events: McpEvents,
    close_stdout: Barrier,
    finish: Barrier,
}

impl Peer {
    fn start() -> Self {
        let close_stdout = Barrier::new();
        let finish = Barrier::new();
        let mut plan = inspect_tests::plan();
        plan["termination_barriers"] = serde_json::json!({
            "close_stdout": close_stdout.name,
            "finish": finish.name,
        });
        let workspace = directory("termination-peer");
        let (connection, events) = block_on(hbs_rpc::connect(LaunchSpec {
            executable: std::env::current_exe().unwrap(),
            args: [
                "--exact",
                "inspect_tests::peer_entry",
                "--nocapture",
                "--quiet",
            ]
            .map(Into::into)
            .into(),
            cwd: workspace.clone(),
            environment: Environment::ExplicitOnly(vec![(
                "T027_FAKE_PLAN".into(),
                plan.to_string().into(),
            )]),
            termination: Termination::Cooperative,
        }))
        .unwrap();
        let (client, events) = McpClient::new(connection, events);
        let mut peer = Self {
            session: Some(Session::new(client, workspace)),
            events,
            close_stdout,
            finish,
        };
        block_on(inspect_tests::drive(
            &mut peer.events,
            peer.session.as_mut().unwrap().prepare(),
        ))
        .0
        .unwrap();
        peer
    }

    fn session(&self) -> &Session {
        self.session.as_ref().unwrap()
    }
}

impl Drop for Peer {
    fn drop(&mut self) {
        // Also unblock the peer during assertion unwinding. The supervisor
        // bounds the complete case and cleanup if a product regression hangs.
        self.close_stdout.release();
        self.finish.release();
        drop(self.session.take());
        block_on(async { while self.events.next().await.is_some() {} });
    }
}

#[test]
fn session_signal_forwards_idle_stdout_closure_before_process_exit() {
    if supervise("inspect-tests") {
        return;
    }
    let mut peer = Peer::start();
    let retained = peer.session().termination();
    let mut waiting = Box::pin(retained.clone());
    let mut cx = Context::from_waker(futures::task::noop_waker_ref());
    assert!(waiting.as_mut().poll(&mut cx).is_pending());
    assert!(peer.session().end_reason().is_none());

    peer.close_stdout.release();
    // T063 decisions 1, 2, 7: prepare has finished; no RPC is pending, and
    // McpEvents is not polled between closure and observing the transport end.
    let reason = block_on(waiting);
    assert!(matches!(reason, EndReason::StdoutClosed));
    assert_eq!(peer.session().end_reason(), Some(reason.clone()));
    assert_eq!(block_on(peer.session().termination()), reason);

    // Decision 3: the peer still holds stderr and waits at its finish barrier.
    while let Poll::Ready(event) = peer.events.poll_next_unpin(&mut cx) {
        assert!(event.is_some(), "stream ended before peer release");
        assert!(!matches!(event, Some(McpEvent::Transport(Event::Ended(_)))));
    }
    let mut close = Box::pin(peer.session.as_mut().unwrap().close());
    assert!(close.as_mut().poll(&mut cx).is_pending());
    peer.finish.release();
    assert_eq!(block_on(close).unwrap().code, Some(0));
    // Decision 5: keeping the signal does not prevent close/reaping.
    assert_eq!(block_on(retained), reason);
}

#[test]
fn retained_session_signal_does_not_keep_session_or_stdin_alive() {
    if supervise("inspect-tests") {
        return;
    }
    let mut peer = Peer::start();
    let retained = peer.session().termination();
    assert!(peer.session().end_reason().is_none());
    // T063 decisions 5, 7: Session Drop must close stdin even though signal
    // clones remain pending. No prior EOF has closed stdin on Drop's behalf.
    // The peer cannot exit until it observes that stdin EOF.
    drop(peer.session.take());
    assert_eq!(block_on(retained.clone()), EndReason::OwnerDropped);
    peer.close_stdout.release();
    peer.finish.release();
    let seen = block_on(async {
        let mut seen = Vec::new();
        while let Some(event) = peer.events.next().await {
            seen.push(event);
        }
        seen
    });
    assert!(matches!(
        seen.last(),
        Some(McpEvent::Transport(Event::Ended(EndReason::OwnerDropped)))
    ));
    assert_eq!(block_on(retained), EndReason::OwnerDropped);
}
