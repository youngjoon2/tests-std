//! The overlapped calls on one end of the conversation's named pipe, shared by the app's end
//! (`host`) and the server's end (`server`), and the line reading on top of them (contract 59,
//! 6.3: one UTF-8 JSON-RPC message per line, ended by LF, at most `CHANNEL_LINE_BYTES` without
//! it).
//!
//! Both ends read on a background thread while another thread writes, so the handle is opened
//! for overlapped I/O: a synchronous pipe handle serializes its calls, and a write would wait for
//! the pending read. Every call here waits for its own operation to complete before it returns,
//! so the `OVERLAPPED` and the buffer it names never outlive the call. A wait also ends when the
//! caller's stop event is set: the operation is then cancelled, and the call still waits until
//! the system is done with its storage.

use hbs_wire::operate::CHANNEL_LINE_BYTES;
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use windows::Win32::Foundation::{
    ERROR_BROKEN_PIPE, ERROR_IO_PENDING, ERROR_NO_DATA, ERROR_NOT_FOUND, ERROR_OPERATION_ABORTED,
    ERROR_PIPE_CONNECTED, ERROR_PIPE_NOT_CONNECTED, HANDLE, WAIT_OBJECT_0, WIN32_ERROR,
};
use windows::Win32::Storage::FileSystem::{ReadFile, WriteFile};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::Pipes::ConnectNamedPipe;
use windows::Win32::System::Threading::{CreateEventW, INFINITE, SetEvent, WaitForMultipleObjects};
use windows::core::PCWSTR;

/// How many bytes one read asks for.
const CHUNK_BYTES: usize = 64 * 1024;
/// How many bytes of a line a protocol error keeps as its excerpt (as `hbs_rpc` keeps).
pub(crate) const EXCERPT_BYTES: usize = 512;

/// The system's error of a failed Win32 call, as an `io::Error` with the Win32 code when there
/// is one, so that its text is the system's.
pub(crate) fn os_error(error: windows::core::Error) -> io::Error {
    match WIN32_ERROR::from_error(&error) {
        Some(code) => match i32::try_from(code.0) {
            Ok(raw) => io::Error::from_raw_os_error(raw),
            Err(_) => io::Error::other(error.message()),
        },
        None => io::Error::other(error.message()),
    }
}

/// The system's codes of a call on a pipe whose other end has gone: a read past the bytes it
/// left (`ERROR_BROKEN_PIPE`, "The pipe has been ended"), a write toward an end that closed or is
/// closing (`ERROR_NO_DATA`, "The pipe is being closed"; both ends here are in blocking mode, so
/// the code is never a non-blocking read that found nothing), and a call on a pipe that was
/// disconnected (`ERROR_PIPE_NOT_CONNECTED`, "No process is on the other end of the pipe").
const PIPE_END: [WIN32_ERROR; 3] = [ERROR_BROKEN_PIPE, ERROR_NO_DATA, ERROR_PIPE_NOT_CONNECTED];

/// Whether `error` is the end of the pipe: the other end closed it (or disconnected it), seen by
/// a read or by a write. Every other failure is not.
pub(crate) fn is_pipe_end(error: &io::Error) -> bool {
    PIPE_END
        .iter()
        .any(|code| i32::try_from(code.0).ok() == error.raw_os_error())
}

/// A manual-reset event of this process, unnamed and not inherited.
pub(crate) struct Event(OwnedHandle);

impl Event {
    pub(crate) fn new() -> io::Result<Event> {
        // SAFETY: an unnamed, unsignalled manual-reset event without security attributes; the
        // returned handle is valid and owned by nothing else, so OwnedHandle takes it.
        let handle =
            unsafe { CreateEventW(None, true, false, PCWSTR::null()) }.map_err(os_error)?;
        // SAFETY: see above; the handle is not null on success.
        Ok(Event(unsafe { OwnedHandle::from_raw_handle(handle.0) }))
    }

    /// Signals the event; it stays signalled.
    pub(crate) fn set(&self) -> io::Result<()> {
        // SAFETY: the handle is a live event owned by self.
        unsafe { SetEvent(self.handle()) }.map_err(os_error)
    }

    pub(crate) fn handle(&self) -> HANDLE {
        HANDLE(self.0.as_raw_handle())
    }
}

/// How an overlapped call ended.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Done<T> {
    Completed(T),
    /// The stop event was set and the operation was cancelled before it completed.
    Stopped,
}

/// How the call that begins an overlapped operation returned.
enum Begun {
    /// The operation is pending: wait for its event.
    Pending,
    /// The operation completed at once; its result is read without waiting.
    Finished,
    /// No operation was started and none is needed (a client was already connected).
    Nothing,
}

/// The usual reading of a call's return: TRUE is finished, `ERROR_IO_PENDING` pending.
fn begun(result: windows::core::Result<()>) -> io::Result<Begun> {
    match result {
        Ok(()) => Ok(Begun::Finished),
        Err(error) if error.code() == ERROR_IO_PENDING.to_hresult() => Ok(Begun::Pending),
        Err(error) => Err(os_error(error)),
    }
}

/// One overlapped operation that `start` begins with the `OVERLAPPED` it is given. It returns
/// when the operation completed or, once `stop` is set, when its cancellation completed.
fn overlapped(
    pipe: HANDLE,
    done: &Event,
    stop: &Event,
    start: impl FnOnce(*mut OVERLAPPED) -> io::Result<Begun>,
) -> io::Result<Done<u32>> {
    let mut request = OVERLAPPED {
        hEvent: done.handle(),
        ..Default::default()
    };
    let mut transferred = 0_u32;
    match start(&mut request)? {
        Begun::Nothing => return Ok(Done::Completed(0)),
        // Completed at once; the result is read below.
        Begun::Finished => {}
        Begun::Pending => {
            let handles = [done.handle(), stop.handle()];
            // SAFETY: both handles are live events owned by the caller for this call.
            let waited = unsafe { WaitForMultipleObjects(&handles, false, INFINITE) };
            if waited != WAIT_OBJECT_0 {
                let failed = (waited.0 != WAIT_OBJECT_0.0 + 1).then(io::Error::last_os_error);
                // SAFETY: the request is this call's own pending operation on `pipe`.
                let cancelled = unsafe { CancelIoEx(pipe, Some(&request)) };
                // SAFETY: waits until the system no longer uses the request and the buffer,
                // whether the cancellation or the operation finished first.
                let finished =
                    unsafe { GetOverlappedResult(pipe, &request, &mut transferred, true) };
                if let Some(failed) = failed {
                    return Err(failed);
                }
                return match finished {
                    Ok(()) => Ok(Done::Completed(transferred)),
                    Err(error) if error.code() == ERROR_OPERATION_ABORTED.to_hresult() => {
                        Ok(Done::Stopped)
                    }
                    Err(error) => match cancelled {
                        // ERROR_NOT_FOUND: the operation had completed; its own error stands.
                        Err(cancel) if cancel.code() != ERROR_NOT_FOUND.to_hresult() => {
                            Err(os_error(cancel))
                        }
                        _ => Err(os_error(error)),
                    },
                };
            }
        }
    }
    // SAFETY: the operation has completed (its event is signalled or the call returned TRUE).
    match unsafe { GetOverlappedResult(pipe, &request, &mut transferred, false) } {
        Ok(()) => Ok(Done::Completed(transferred)),
        // Cancelled before it completed: by the app's close, which cancels the calls of its end
        // (`host`) before the stop event wakes this wait. A stop as the other branch's.
        Err(error) if error.code() == ERROR_OPERATION_ABORTED.to_hresult() => Ok(Done::Stopped),
        Err(error) => Err(os_error(error)),
    }
}

/// Reads what is there into `buffer`, up to its length. `Completed(0)` is not the end of the
/// pipe; the end is an error that [`is_pipe_end`] names.
pub(crate) fn read(
    pipe: HANDLE,
    buffer: &mut [u8],
    done: &Event,
    stop: &Event,
) -> io::Result<Done<usize>> {
    let read = overlapped(pipe, done, stop, |request| {
        // SAFETY: the buffer and the request outlive the operation (`overlapped` waits).
        begun(unsafe { ReadFile(pipe, Some(buffer), None, Some(request)) })
    })?;
    Ok(match read {
        Done::Completed(count) => Done::Completed(count as usize),
        Done::Stopped => Done::Stopped,
    })
}

/// The call that begins one write, as [`write_all`] hands it to its `begin`.
pub(crate) type BeginWrite<'a> = &'a mut dyn FnMut() -> windows::core::Result<()>;

/// Writes all of `bytes`. Each write call begins inside `begin`, which makes the call it is
/// given and gives what it gave, or gives `None` without making it: the write then ends
/// `Stopped` and writes no more. The app's end begins its writes under the lock its close takes
/// (`host`), so that the close cancels every write that has begun and no write begins after it.
pub(crate) fn write_all(
    pipe: HANDLE,
    mut bytes: &[u8],
    done: &Event,
    stop: &Event,
    mut begin: impl FnMut(BeginWrite<'_>) -> Option<windows::core::Result<()>>,
) -> io::Result<Done<()>> {
    while !bytes.is_empty() {
        let chunk = bytes;
        let mut refused = false;
        let written = overlapped(pipe, done, stop, |request| {
            // SAFETY: the bytes and the request outlive the operation (`overlapped` waits).
            let mut call = || unsafe { WriteFile(pipe, Some(chunk), None, Some(request)) };
            match begin(&mut call) {
                Some(result) => begun(result),
                None => {
                    refused = true;
                    Ok(Begun::Nothing)
                }
            }
        })?;
        if refused {
            return Ok(Done::Stopped);
        }
        match written {
            Done::Completed(0) => {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "the pipe took no bytes",
                ));
            }
            Done::Completed(count) => bytes = &bytes[(count as usize).min(bytes.len())..],
            Done::Stopped => return Ok(Done::Stopped),
        }
    }
    Ok(Done::Completed(()))
}

/// Waits for the client of the app's pipe (`ConnectNamedPipe`). A client that connected before
/// the call, or that connected and closed already (its bytes stay readable), is connected.
pub(crate) fn connect(pipe: HANDLE, done: &Event, stop: &Event) -> io::Result<Done<()>> {
    let connected = overlapped(pipe, done, stop, |request| {
        // SAFETY: the request outlives the operation (`overlapped` waits).
        match unsafe { ConnectNamedPipe(pipe, Some(request)) } {
            Err(error)
                if error.code() == ERROR_PIPE_CONNECTED.to_hresult()
                    || error.code() == ERROR_NO_DATA.to_hresult() =>
            {
                Ok(Begun::Nothing)
            }
            other => begun(other),
        }
    })?;
    Ok(match connected {
        Done::Completed(_) => Done::Completed(()),
        Done::Stopped => Done::Stopped,
    })
}

/// One read of [`Lines::next`].
#[derive(Debug)]
pub(crate) enum Line {
    /// One line without its LF.
    Text(Vec<u8>),
    /// A line longer than `CHANNEL_LINE_BYTES`: its first `EXCERPT_BYTES` bytes. The rest up to
    /// its LF was read and dropped.
    TooLong(Vec<u8>),
    /// Bytes without an LF before the end of the pipe. The next read is the end.
    Unterminated(Vec<u8>),
    /// The pipe ended (the other end closed it: [`is_pipe_end`]) or failed.
    End(io::Error),
    /// The stop event was set.
    Stopped,
}

/// The lines one end reads, in order. At most one line and one read are held.
pub(crate) struct Lines {
    pending: Vec<u8>,
    chunk: Vec<u8>,
    done: Event,
    /// The excerpt of a line being dropped for its length, until its LF.
    dropping: Option<Vec<u8>>,
    ended: Option<io::Error>,
}

impl Lines {
    pub(crate) fn new() -> io::Result<Lines> {
        Ok(Lines {
            pending: Vec::new(),
            chunk: vec![0; CHUNK_BYTES],
            done: Event::new()?,
            dropping: None,
            ended: None,
        })
    }

    pub(crate) fn next(&mut self, pipe: HANDLE, stop: &Event) -> Line {
        loop {
            if let Some(at) = self.pending.iter().position(|byte| *byte == b'\n') {
                let rest = self.pending.split_off(at + 1);
                let mut line = std::mem::replace(&mut self.pending, rest);
                line.pop();
                if let Some(excerpt) = self.dropping.take() {
                    return Line::TooLong(excerpt);
                }
                if line.len() > CHANNEL_LINE_BYTES {
                    line.truncate(EXCERPT_BYTES);
                    return Line::TooLong(line);
                }
                return Line::Text(line);
            }
            if self.pending.len() > CHANNEL_LINE_BYTES {
                let mut excerpt = std::mem::take(&mut self.pending);
                if self.dropping.is_none() {
                    excerpt.truncate(EXCERPT_BYTES);
                    self.dropping = Some(excerpt);
                }
            }
            if let Some(error) = self.ended.take() {
                if let Some(excerpt) = self.dropping.take() {
                    self.ended = Some(error);
                    return Line::Unterminated(excerpt);
                }
                if !self.pending.is_empty() {
                    self.ended = Some(error);
                    return Line::Unterminated(std::mem::take(&mut self.pending));
                }
                return Line::End(error);
            }
            match read(pipe, &mut self.chunk, &self.done, stop) {
                Ok(Done::Completed(count)) => {
                    if self.dropping.is_some() {
                        // Only the bytes from the LF on are kept while a long line is dropped.
                        if let Some(at) = self.chunk[..count].iter().position(|byte| *byte == b'\n')
                        {
                            self.pending.extend_from_slice(&self.chunk[at..count]);
                        }
                    } else {
                        self.pending.extend_from_slice(&self.chunk[..count]);
                    }
                }
                Ok(Done::Stopped) => return Line::Stopped,
                Err(error) => self.ended = Some(error),
            }
        }
    }
}

/// The first `EXCERPT_BYTES` bytes of a line as text (`hbs_rpc` keeps the same bound).
pub(crate) fn excerpt(line: &[u8]) -> String {
    String::from_utf8_lossy(&line[..line.len().min(EXCERPT_BYTES)]).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::{
        ERROR_ACCESS_DENIED, ERROR_INVALID_HANDLE, ERROR_PIPE_BUSY, ERROR_PIPE_LISTENING,
    };

    fn os(code: WIN32_ERROR) -> io::Error {
        io::Error::from_raw_os_error(i32::try_from(code.0).unwrap_or_else(|e| panic!("{e}")))
    }

    /// The pipe's end is the three codes of the other end gone, and nothing else: not a pipe that
    /// no client has joined yet, a busy pipe, a refused or invalid handle, a cancelled call, or a
    /// failure without a system code. Catches a set that loses one of the three (a write toward
    /// an end that has gone would then say the system's text) and a set that takes the code of
    /// another failure (that failure would then say the channel ended).
    #[test]
    fn the_pipe_end_is_the_other_end_gone_and_nothing_else() {
        for code in [ERROR_BROKEN_PIPE, ERROR_NO_DATA, ERROR_PIPE_NOT_CONNECTED] {
            assert!(is_pipe_end(&os(code)), "{code:?}");
        }
        for code in [
            ERROR_PIPE_LISTENING,
            ERROR_PIPE_BUSY,
            ERROR_ACCESS_DENIED,
            ERROR_INVALID_HANDLE,
            ERROR_OPERATION_ABORTED,
        ] {
            assert!(!is_pipe_end(&os(code)), "{code:?}");
        }
        let took_none = io::Error::new(io::ErrorKind::WriteZero, "the pipe took no bytes");
        assert!(!is_pipe_end(&took_none));
    }
}
