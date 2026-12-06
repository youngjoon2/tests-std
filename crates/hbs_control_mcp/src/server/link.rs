//! The server's end of the conversation's pipe (contract 59, 6.3): opened by name (read and
//! write, never made), written by the server's loop and read by a thread of its own.

use super::Input;
use crate::pipe::{self, Done, Event, Line, Lines};
use std::fs::OpenOptions;
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{AsRawHandle, OwnedHandle};
use std::sync::Arc;
use std::sync::mpsc::SyncSender;
use std::thread;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{FILE_FLAG_OVERLAPPED, SECURITY_IDENTIFICATION};

/// One read of the app's lines.
#[derive(Debug)]
pub(super) enum AppLine {
    Line(Vec<u8>),
    /// A line over the channel's bound, or bytes without an LF before the end: its excerpt.
    Unreadable(String),
    /// The pipe ended or failed: the system's text.
    End(String),
}

struct Shared {
    pipe: OwnedHandle,
    stop: Event,
}

/// The open end. Dropping it closes the server's handle once the reader has stopped too.
pub(super) struct Client {
    shared: Arc<Shared>,
    done: Event,
}

impl Client {
    /// Opens the pipe the ticket names. The app may impersonate the server only to identify it
    /// (a pipe made by another program under that name learns no more than who connected).
    pub(super) fn open(name: &str) -> io::Result<Client> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(FILE_FLAG_OVERLAPPED.0)
            .security_qos_flags(SECURITY_IDENTIFICATION.0)
            .open(name)?;
        Ok(Client {
            shared: Arc::new(Shared {
                pipe: OwnedHandle::from(file),
                stop: Event::new()?,
            }),
            done: Event::new()?,
        })
    }

    /// Writes one line and its LF; returns when it is written.
    pub(super) fn write_line(&self, line: &str) -> io::Result<()> {
        let mut bytes = Vec::with_capacity(line.len() + 1);
        bytes.extend_from_slice(line.as_bytes());
        bytes.push(b'\n');
        // The server's writes begin at once: only its stop ends them.
        let begin = |call: pipe::BeginWrite<'_>| Some(call());
        match pipe::write_all(
            handle(&self.shared),
            &bytes,
            &self.done,
            &self.shared.stop,
            begin,
        )? {
            Done::Completed(()) => Ok(()),
            Done::Stopped => Err(io::Error::other("the server stopped its end of the pipe")),
        }
    }

    /// Starts the thread that reads the app's lines into `events`, in order, until the pipe
    /// ends or [`Client::stop`].
    pub(super) fn read_into(&self, events: SyncSender<Input>) -> io::Result<()> {
        let shared = Arc::clone(&self.shared);
        let mut lines = Lines::new()?;
        thread::Builder::new()
            .name("hbs_control_mcp pipe".to_owned())
            .spawn(move || {
                loop {
                    let line = match lines.next(handle(&shared), &shared.stop) {
                        Line::Text(line) => AppLine::Line(line),
                        Line::TooLong(head) | Line::Unterminated(head) => {
                            AppLine::Unreadable(pipe::excerpt(&head))
                        }
                        Line::End(error) => AppLine::End(error.to_string()),
                        Line::Stopped => break,
                    };
                    let last = matches!(line, AppLine::End(_));
                    if events.send(Input::App(line)).is_err() || last {
                        break;
                    }
                }
            })
            .map(drop)
    }

    /// Stops the reader; the handle closes when it has stopped (the app's next read ends).
    pub(super) fn stop(self) -> io::Result<()> {
        self.shared.stop.set()
    }
}

fn handle(shared: &Shared) -> HANDLE {
    HANDLE(shared.pipe.as_raw_handle())
}
