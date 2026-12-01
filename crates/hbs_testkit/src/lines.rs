//! One output pipe of a started program, read to its end on its own thread in chunks and kept
//! for reads by line or by marker: the stdout of [`crate::Started`] and the stderr of
//! [`crate::Unread`].

use crate::bounded::Delivery;
use std::{
    io::{self, Read},
    sync::mpsc::{self, Receiver},
    thread,
    time::Instant,
};

/// The most bytes one line may hold.
const LINE_MAX: usize = 1024 * 1024;
/// The most bytes kept of one pipe.
const KEPT_MAX: usize = 16 * 1024 * 1024;
/// Chunks read ahead of the reads by line; the pipe's reader waits beyond that.
const CHUNKS_AHEAD: usize = 16;

enum Chunk {
    Bytes(Vec<u8>),
    End(io::Result<()>),
}

/// The bytes of one pipe read so far, the lines already returned, and how the pipe ended.
pub(crate) struct Captured {
    stream: &'static str,
    chunks: Receiver<Chunk>,
    bytes: Vec<u8>,
    consumed: usize,
    end: Option<io::Result<()>>,
}

/// What [`Captured::line`] found.
pub(crate) enum Line {
    /// The next line, its LF included.
    Full(Vec<u8>),
    /// The next line holds more than [`LINE_MAX`] bytes.
    TooLong,
    /// The pipe ended, or could not be read on, with no complete line left.
    Ended,
    /// The given time came first.
    NotYet,
}

impl Captured {
    /// Reads `pipe` (the `stream` of the program `caller` started) on its own thread.
    pub(crate) fn start(
        mut pipe: impl Read + Send + 'static,
        caller: &str,
        stream: &'static str,
    ) -> Self {
        let (send, chunks) = mpsc::sync_channel(CHUNKS_AHEAD);
        thread::Builder::new()
            .name(format!("{caller} {stream}"))
            .spawn(move || {
                let mut buffer = [0; 8192];
                loop {
                    match pipe.read(&mut buffer) {
                        Ok(0) => {
                            let _ = send.send(Chunk::End(Ok(())));
                            break;
                        }
                        Ok(count) => {
                            if send.send(Chunk::Bytes(buffer[..count].to_vec())).is_err() {
                                break;
                            }
                        }
                        Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                        Err(error) => {
                            let _ = send.send(Chunk::End(Err(error)));
                            break;
                        }
                    }
                }
            })
            .unwrap_or_else(|error| {
                panic!("{caller}: starting the {stream} reader failed: {error}")
            });
        Self {
            stream,
            chunks,
            bytes: Vec::new(),
            consumed: 0,
            end: None,
        }
    }

    /// The next LF-terminated line not returned yet, waiting for it until `until`. A partial
    /// line stays kept for the next call.
    pub(crate) fn line(&mut self, until: Instant) -> Line {
        loop {
            if let Some(offset) = self.bytes[self.consumed..]
                .iter()
                .position(|byte| *byte == b'\n')
            {
                if offset >= LINE_MAX {
                    return Line::TooLong;
                }
                let end = self.consumed + offset + 1;
                let line = self.bytes[self.consumed..end].to_vec();
                self.consumed = end;
                return Line::Full(line);
            }
            if self.bytes.len() - self.consumed >= LINE_MAX {
                return Line::TooLong;
            }
            if self.end.is_some() {
                return Line::Ended;
            }
            if !self.receive(until) {
                return Line::NotYet;
            }
        }
    }

    /// Whether the bytes read so far hold `marker`, returned lines included.
    pub(crate) fn holds(&self, marker: &[u8]) -> bool {
        self.bytes
            .windows(marker.len())
            .any(|window| window == marker)
    }

    /// Whether the pipe ended: its end was read, it failed, or more than [`KEPT_MAX`] bytes came.
    pub(crate) fn ended(&self) -> bool {
        self.end.is_some()
    }

    /// Why the pipe ended other than by its end: a failed read, or too many bytes.
    pub(crate) fn failure(&self) -> Option<&io::Error> {
        match &self.end {
            Some(Err(error)) => Some(error),
            _ => None,
        }
    }

    /// Takes the next chunk or the end, waiting until `deadline`. False when the deadline came
    /// first.
    pub(crate) fn receive(&mut self, deadline: Instant) -> bool {
        match self
            .chunks
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        {
            Ok(Chunk::Bytes(bytes)) => {
                if self.bytes.len().saturating_add(bytes.len()) > KEPT_MAX {
                    self.end = Some(Err(io::Error::other(format!(
                        "captured {} exceeds 16 MiB",
                        self.stream
                    ))));
                } else {
                    self.bytes.extend(bytes);
                }
            }
            Ok(Chunk::End(result)) => self.end = Some(result),
            Err(mpsc::RecvTimeoutError::Timeout) => return false,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                self.end = Some(Err(io::Error::other(format!(
                    "{} reader ended without a result",
                    self.stream
                ))))
            }
        }
        true
    }

    /// Every byte of the pipe once it ended, returned lines included; waits until `deadline`.
    pub(crate) fn collect(&mut self, deadline: Instant) -> Delivery<Vec<u8>> {
        while self.end.is_none() && self.receive(deadline) {}
        match self.end.take() {
            Some(Ok(())) => Delivery::Done(Ok(std::mem::take(&mut self.bytes))),
            Some(Err(error)) => Delivery::Done(Err(error)),
            None => Delivery::StillOpen,
        }
    }
}
