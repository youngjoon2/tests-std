//! The agent's MCP input, read on a thread of its own so that the server can wait for the app
//! and for the agent at once (a cancellation can come while a call waits for its answer).
//! Frames are the lines of contract 41: LF-ended, CRLF taken, at most `MAX_LINE_BYTES` without
//! the end.

use super::Input;
use hbs_rpc::MAX_LINE_BYTES;
use std::io::{self, BufRead};
use std::sync::mpsc::SyncSender;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;

/// One read of the agent's input.
#[derive(Debug)]
pub(super) enum Frame {
    Line(Vec<u8>),
    /// A line over the frame bound; it was read to its end and dropped.
    Oversized,
    /// Bytes without an LF before the end of the input.
    Unterminated,
    /// The input ended.
    End,
    /// Reading the input failed: the system's text.
    Failed(String),
}

/// Whether the input thread may read the next line. The server closes it while its queue of
/// calls waiting for the app is full, so the calls an agent sends ahead stay bounded.
pub(super) struct Admission {
    open: Mutex<bool>,
    changed: Condvar,
}

impl Admission {
    pub(super) fn new() -> Admission {
        Admission {
            open: Mutex::new(true),
            changed: Condvar::new(),
        }
    }

    pub(super) fn set(&self, open: bool) {
        *self.open.lock().unwrap_or_else(PoisonError::into_inner) = open;
        self.changed.notify_all();
    }

    fn wait_open(&self) {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        while !*open {
            open = self
                .changed
                .wait(open)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// Starts the input thread. It ends after the input's end, a failure, or when the server has
/// stopped taking its frames.
pub(super) fn start(
    mut input: impl BufRead + Send + 'static,
    events: SyncSender<Input>,
    admission: Arc<Admission>,
) -> io::Result<()> {
    thread::Builder::new()
        .name("hbs_control_mcp stdin".to_owned())
        .spawn(move || {
            loop {
                admission.wait_open();
                let frame = frame(&mut input);
                let last = matches!(frame, Frame::End | Frame::Failed(_));
                if events.send(Input::Agent(frame)).is_err() || last {
                    break;
                }
            }
        })
        .map(drop)
}

fn frame(input: &mut impl BufRead) -> Frame {
    match read_frame(input) {
        Ok(Some(frame)) => frame,
        Ok(None) => Frame::End,
        Err(error) => Frame::Failed(error.to_string()),
    }
}

/// One frame, holding at most the bound and one CR.
fn read_frame(input: &mut impl BufRead) -> io::Result<Option<Frame>> {
    let mut bytes = Vec::new();
    let mut oversized = false;
    loop {
        let available = match input.fill_buf() {
            Ok(available) => available,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if available.is_empty() {
            return Ok(if oversized {
                Some(Frame::Oversized)
            } else if bytes.is_empty() {
                None
            } else {
                Some(Frame::Unterminated)
            });
        }
        let lf = available.iter().position(|&byte| byte == b'\n');
        let count = lf.unwrap_or(available.len());
        if !oversized {
            // One byte more admits a CR before the LF without shortening the bound.
            let keep = count.min(MAX_LINE_BYTES + 1 - bytes.len());
            bytes.extend_from_slice(&available[..keep]);
            oversized =
                keep < count || (bytes.len() > MAX_LINE_BYTES && bytes.last() != Some(&b'\r'));
        }
        input.consume(count + usize::from(lf.is_some()));
        if lf.is_some() {
            if bytes.last() == Some(&b'\r') {
                bytes.pop();
            }
            return Ok(Some(if oversized {
                Frame::Oversized
            } else {
                Frame::Line(bytes)
            }));
        }
    }
}
