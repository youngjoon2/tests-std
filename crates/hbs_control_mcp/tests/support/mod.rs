//! What the server and host tests share: a small executor for the channel's futures, the two
//! ends a test can play on a pipe (the app's raw end, the server's raw end), the reading of an
//! `hbs-operate 1` reference into steps, the comparison of a line with a reference line whose
//! `"*"` values are masked (9: versions and the system's texts), and the app's long result.

use hbs_rpc::RawValue;
use hbs_testkit::Limits;
use hbs_wire::RawJson;
use hbs_wire::operate::{Approval, Outcome};
use std::fs::File;
use std::future::Future;
use std::io::{Read, Write};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{ERROR_PIPE_CONNECTED, ERROR_PIPE_NOT_CONNECTED, HANDLE};
use windows::Win32::Storage::FileSystem::PIPE_ACCESS_DUPLEX;
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, NAMED_PIPE_MODE, PIPE_NOWAIT, PIPE_READMODE_BYTE,
    PIPE_TYPE_BYTE, PIPE_WAIT, PeekNamedPipe,
};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::core::HSTRING;

/// The limits of a supervised case: test constants, not product timeouts.
pub const LIMITS: Limits = Limits {
    case: Duration::from_secs(60),
    reap: Duration::from_secs(10),
};

/// How many escaped quotes the long result holds.
const LONG_QUOTES: usize = 120_000;

/// The app's long result of `too-long.operate`: performed, card 1, facts of one text of
/// escaped quotes. Its channel line (about 240 KB) is within the line bound and longer than the
/// pipe's buffer (64 KB).
pub fn long_result() -> Outcome {
    let facts = format!("{{\"x\":\"{}\"}}", "\\\"".repeat(LONG_QUOTES));
    let facts = RawValue::from_string(facts).unwrap_or_else(|error| panic!("{error}"));
    Outcome::Performed {
        card: 1,
        approval: Approval::None,
        facts: RawJson::new(facts),
    }
}

struct Parker(Thread);

impl Wake for Parker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// Polls `future` on this thread until it is ready, parked between wakes.
pub fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(Parker(thread::current())));
    let mut context = Context::from_waker(&waker);
    let mut future = pin!(future);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return output,
            Poll::Pending => thread::park(),
        }
    }
}

/// Polls `future` once: whether it is ready now.
pub fn ready_now<F: Future>(future: F) -> Option<F::Output> {
    let waker = Waker::from(Arc::new(Parker(thread::current())));
    let mut context = Context::from_waker(&waker);
    match pin!(future).poll(&mut context) {
        Poll::Ready(output) => Some(output),
        Poll::Pending => None,
    }
}

static NEXT_NAME: AtomicU64 = AtomicU64::new(0);

/// A pipe name of the contract's form that no other test uses: this process, a counter and the
/// clock, as 32 lowercase hex digits.
pub fn fresh_pipe_name() -> String {
    let count = NEXT_NAME.fetch_add(1, Ordering::Relaxed);
    let clock = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.subsec_nanos());
    // SAFETY: no arguments, no state.
    let process = unsafe { GetCurrentProcessId() };
    let unique = (u128::from(process) << 96) | (u128::from(count) << 32) | u128::from(clock);
    format!("{}{unique:032x}", hbs_wire::operate::PIPE_PREFIX)
}

/// One end of a pipe a test plays with synchronous calls: lines out, lines in.
pub struct Peer {
    file: File,
    pending: Vec<u8>,
}

impl Peer {
    pub fn new(file: File) -> Peer {
        Peer {
            file,
            pending: Vec::new(),
        }
    }

    /// Opens the client end of `name` as a guest (read and write).
    pub fn guest(name: &str) -> std::io::Result<Peer> {
        std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(name)
            .map(Peer::new)
    }

    /// The next line without its LF; `None` at the end of the pipe.
    pub fn read_line(&mut self) -> Option<Vec<u8>> {
        loop {
            if let Some(at) = self.pending.iter().position(|byte| *byte == b'\n') {
                let rest = self.pending.split_off(at + 1);
                let mut line = std::mem::replace(&mut self.pending, rest);
                line.pop();
                return Some(line);
            }
            let mut chunk = [0_u8; 64 * 1024];
            match self.file.read(&mut chunk) {
                Ok(0) => {
                    assert!(self.pending.is_empty(), "bytes without an LF at the end");
                    return None;
                }
                Ok(count) => self.pending.extend_from_slice(&chunk[..count]),
                // A pipe the other end disconnected reads as its end too.
                Err(error)
                    if error.raw_os_error() == i32::try_from(ERROR_PIPE_NOT_CONNECTED.0).ok() =>
                {
                    return None;
                }
                Err(error) => panic!("reading the pipe failed: {error}"),
            }
        }
    }

    /// Waits for one byte the other end writes and takes it; `None` at the end of the pipe.
    pub fn take_byte(&mut self) -> Option<u8> {
        let mut byte = [0_u8; 1];
        match self.file.read(&mut byte) {
            Ok(0) => None,
            Ok(_) => Some(byte[0]),
            Err(error) => panic!("reading the pipe failed: {error}"),
        }
    }

    pub fn write_line(&mut self, line: &[u8]) {
        let mut bytes = line.to_vec();
        bytes.push(b'\n');
        self.file
            .write_all(&bytes)
            .unwrap_or_else(|error| panic!("writing the pipe failed: {error}"));
    }

    /// Bytes waiting to be read on the pipe (none in `pending` either).
    pub fn waiting(&self) -> usize {
        let available = self
            .available()
            .unwrap_or_else(|error| panic!("PeekNamedPipe: {error}"));
        self.pending.len() + available
    }

    /// The bytes the pipe holds for this end (`PeekNamedPipe`); the system's error once the
    /// other end has closed it.
    fn available(&self) -> windows::core::Result<usize> {
        let mut available = 0_u32;
        // SAFETY: a live pipe handle; only the count is written.
        unsafe {
            PeekNamedPipe(
                HANDLE(self.file.as_raw_handle()),
                None,
                0,
                None,
                Some(&mut available),
                None,
            )
        }?;
        Ok(available as usize)
    }

    /// Waits until the other end has written bytes, without taking any of them: a read of no
    /// bytes returns once bytes wait (or the pipe has ended). Whether bytes wait.
    pub fn await_bytes(&mut self) -> bool {
        if !self.pending.is_empty() {
            return true;
        }
        if let Err(error) = self.file.read(&mut []) {
            panic!("waiting on the pipe failed: {error}");
        }
        self.available().is_ok_and(|available| available > 0)
    }

    /// The bytes left up to the pipe's end (those of a line read in part first).
    pub fn read_rest(&mut self) -> Vec<u8> {
        let mut rest = std::mem::take(&mut self.pending);
        loop {
            let mut chunk = [0_u8; 64 * 1024];
            match self.file.read(&mut chunk) {
                Ok(0) => return rest,
                Ok(count) => rest.extend_from_slice(&chunk[..count]),
                Err(error)
                    if error.raw_os_error() == i32::try_from(ERROR_PIPE_NOT_CONNECTED.0).ok() =>
                {
                    return rest;
                }
                Err(error) => panic!("reading the pipe failed: {error}"),
            }
        }
    }

    pub fn handle(&self) -> HANDLE {
        HANDLE(self.file.as_raw_handle())
    }
}

/// A pipe of `name` made by the test (default security), not yet connected.
pub fn try_make_pipe(name: &str, instances: u32, nowait: bool) -> std::io::Result<OwnedHandle> {
    let wait = if nowait { PIPE_NOWAIT } else { PIPE_WAIT };
    let mode = NAMED_PIPE_MODE(PIPE_TYPE_BYTE.0 | PIPE_READMODE_BYTE.0 | wait.0);
    // SAFETY: a valid name; no security attributes.
    let handle = unsafe {
        CreateNamedPipeW(
            &HSTRING::from(name),
            PIPE_ACCESS_DUPLEX,
            mode,
            instances,
            64 * 1024,
            64 * 1024,
            0,
            None,
        )
    };
    if handle.is_invalid() {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: the handle was just made and nothing else owns it.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle.0) })
}

pub fn make_pipe(name: &str, instances: u32, nowait: bool) -> OwnedHandle {
    try_make_pipe(name, instances, nowait)
        .unwrap_or_else(|error| panic!("CreateNamedPipeW {name}: {error}"))
}

/// Waits for the client of a pipe the test made.
pub fn accept(pipe: OwnedHandle) -> Peer {
    // SAFETY: a live pipe handle in blocking mode.
    match unsafe { ConnectNamedPipe(HANDLE(pipe.as_raw_handle()), None) } {
        Ok(()) => {}
        Err(error) if error.code() == ERROR_PIPE_CONNECTED.to_hresult() => {}
        Err(error) => panic!("ConnectNamedPipe: {error}"),
    }
    Peer::new(File::from(pipe))
}

/// The Win32 code of `ConnectNamedPipe` on a pipe in non-blocking mode (0 when it returned
/// TRUE): `ERROR_PIPE_LISTENING` while no client has come.
pub fn connect_state(pipe: &OwnedHandle) -> u32 {
    // SAFETY: a live pipe handle in non-blocking mode; the call does not wait.
    match unsafe { ConnectNamedPipe(HANDLE(pipe.as_raw_handle()), None) } {
        Ok(()) => 0,
        Err(error) => (error.code().0 as u32) & 0xFFFF,
    }
}

/// One step of an `hbs-operate 1` reference (9).
#[derive(Clone, Debug)]
pub enum Step {
    /// `a> `: the agent writes this line to the server.
    AgentWrites(String),
    /// `a< `: the server writes this line to the agent.
    ServerAnswers(String),
    /// `p> `: the server writes this line to the pipe.
    ServerSends(String),
    /// `p< `: the app writes this line to the pipe.
    AppWrites(String),
    /// `! channel closed by the app`: the app closes its end.
    AppCloses,
    /// `! pipe quiet` (this crate's references only): nothing waits on the pipe.
    PipeQuiet,
    /// `! long result <id>` (this crate's references only): the app answers `<id>` with the
    /// long result the test builds.
    LongResult(String),
}

/// The steps of a reference; `!` lines other than the two above and `#` lines are not steps.
pub fn steps(text: &str) -> Vec<Step> {
    let mut lines = text.split_terminator('\n');
    let head = lines.next().unwrap_or_default();
    assert!(head.starts_with("hbs-operate 1 "), "format line {head}");
    lines
        .filter_map(|line| {
            let body = line.get(3..).unwrap_or_default().to_owned();
            match line.get(..3) {
                Some("a> ") => Some(Step::AgentWrites(body)),
                Some("a< ") => Some(Step::ServerAnswers(body)),
                Some("p> ") => Some(Step::ServerSends(body)),
                Some("p< ") => Some(Step::AppWrites(body)),
                _ if line.starts_with("! channel closed by the app") => Some(Step::AppCloses),
                _ if line == "! pipe quiet" => Some(Step::PipeQuiet),
                _ => line
                    .strip_prefix("! long result ")
                    .map(|id| Step::LongResult(id.to_owned())),
            }
        })
        .collect()
}

/// Whether `actual` is `expected` where every `"*"` of `expected` stands for one JSON string.
pub fn masked_eq(expected: &str, actual: &str) -> bool {
    let mut rest = actual;
    let mut parts = expected.split("\"*\"");
    let Some(first) = parts.next() else {
        return actual.is_empty();
    };
    let Some(after) = rest.strip_prefix(first) else {
        return false;
    };
    rest = after;
    for part in parts {
        // One JSON string: a quote, characters and escapes, a quote.
        let Some(inside) = rest.strip_prefix('"') else {
            return false;
        };
        let mut end = None;
        let mut escaped = false;
        for (at, letter) in inside.char_indices() {
            match (escaped, letter) {
                (true, _) => escaped = false,
                (false, '\\') => escaped = true,
                (false, '"') => {
                    end = Some(at);
                    break;
                }
                _ => {}
            }
        }
        let Some(end) = end else {
            return false;
        };
        let Some(after) = inside[end + 1..].strip_prefix(part) else {
            return false;
        };
        rest = after;
    }
    rest.is_empty()
}

/// Asserts that `actual` is the reference line `expected` (masks taken).
#[track_caller]
pub fn assert_line(case: &str, expected: &str, actual: &[u8]) {
    let actual = std::str::from_utf8(actual).unwrap_or_else(|error| panic!("{case}: {error}"));
    assert!(
        masked_eq(expected, actual),
        "{case}:\nexpected {expected}\n  actual {actual}"
    );
}

/// A `"*"` of a reference line stands for one JSON string and nothing else. Catches a mask that
/// takes a number, the rest of the line, or a different text around it.
#[test]
fn a_mask_stands_for_one_string_only() {
    assert!(masked_eq(r#"{"v":"*","q":1}"#, r#"{"v":"0.1.0","q":1}"#));
    assert!(masked_eq(r#"{"v":"*"}"#, r#"{"v":"a \"b\" c"}"#));
    assert!(!masked_eq(r#"{"v":"*","q":1}"#, r#"{"v":"0.1.0","q":2}"#));
    assert!(!masked_eq(r#"{"v":"*"}"#, r#"{"v":1}"#));
    assert!(!masked_eq(r#"{"v":"*"}"#, r#"{"v":"x"} "#));
    assert!(masked_eq("abc", "abc"));
    assert!(!masked_eq("abc", "abcd"));
}
