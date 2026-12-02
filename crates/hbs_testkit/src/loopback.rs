//! One loopback connection with raw-byte replies after cumulative byte counts.

use crate::{job, supervisor};
use std::{
    fs::File,
    io::{self, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    path::Path,
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
    },
    thread,
    time::{Duration, Instant},
};

/// Tries to acquire the same loopback port as an orphan fixture, then releases it.
pub fn probe_loopback_port(port: u16) -> io::Result<()> {
    assert!(
        supervisor::in_worker(),
        "a loopback port probe needs a supervised worker"
    );
    TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map(drop)
}

/// One exchange: receive this many additional bytes, then write reply verbatim.
pub struct Exchange {
    pub receive: usize,
    pub reply: Vec<u8>,
}

#[derive(Default)]
struct Progress {
    received: usize,
    written: usize,
    connected: bool,
    ended: bool,
    exchanges: usize,
    held_reply: Option<usize>,
    reached: bool,
    /// Set before the connection ([`LoopbackPeer::close_later_connections`],
    /// [`LoopbackPeer::hold_later_connections`]).
    later_mode: Option<Later>,
    /// Later connections accepted (and closed at once, or held).
    later: usize,
    /// The listener's thread for later connections, from the first connection until `finish`
    /// or the handle's drop: it outlives the first connection, whose end a reconnect follows.
    closer: Option<Closer>,
}

/// Owns the completion observation, not a product listener. Dropping never waits.
pub struct LoopbackPeer {
    port: u16,
    boundaries: Vec<usize>,
    deadline: Instant,
    done: Receiver<io::Result<()>>,
    progress: Arc<Mutex<Progress>>,
    changed: Arc<Condvar>,
}

/// Binds only 127.0.0.1, creates a new journal and serves one connection in a worker.
/// Panics before binding outside a supervised worker, and on setup or completion failure.
pub fn loopback_peer(exchanges: Vec<Exchange>, journal: &Path, limit: Duration) -> LoopbackPeer {
    start_script(Script::Counts(exchanges, false), journal, limit)
}

/// Close the remote socket as soon as its last declared exchange is journalled.
pub fn loopback_disconnect(
    exchanges: Vec<Exchange>,
    journal: &Path,
    limit: Duration,
) -> LoopbackPeer {
    start_script(Script::Counts(exchanges, true), journal, limit)
}

enum Script {
    Counts(Vec<Exchange>, bool),
    Lines {
        turns: Vec<(&'static str, &'static str)>,
        aside: &'static str,
    },
}

/// Full LF-delimited requests and their raw replies. The sole aside line can repeat
/// without advancing the script (e.g. watchdog kicks). All bytes go to the journal.
pub fn loopback_lines(
    turns: Vec<(&'static str, &'static str)>,
    aside: &'static str,
    journal: &Path,
    limit: Duration,
) -> LoopbackPeer {
    assert!(!aside.is_empty() && aside.ends_with('\n'));
    assert!(turns.iter().all(|(command, _)| command.lines().count() == 1
        && command.ends_with('\n')
        && *command != aside));
    start_script(Script::Lines { turns, aside }, journal, limit)
}

fn start_script(script: Script, journal: &Path, limit: Duration) -> LoopbackPeer {
    if !supervisor::in_worker() {
        panic!(
            "loopback_peer was called outside a supervised worker; call supervise first in the test"
        );
    }
    let deadline = job::deadline_after(Instant::now(), limit);
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap_or_else(|error| panic!("loopback peer on 127.0.0.1:0: binding failed: {error}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|error| panic!("loopback peer: reading the address failed: {error}"))
        .port();
    let mut file = File::create_new(journal).unwrap_or_else(|error| {
        panic!(
            "loopback peer on 127.0.0.1:{port}: creating journal {} failed: {error}",
            journal.display()
        )
    });
    writeln!(file, "# port {port}")
        .and_then(|()| file.flush())
        .unwrap_or_else(|error| {
            panic!("loopback peer on 127.0.0.1:{port}: writing journal failed: {error}")
        });
    let progress = Arc::new(Mutex::new(Progress {
        exchanges: match &script {
            Script::Counts(rows, _) => rows.len(),
            Script::Lines { turns, .. } => turns.len(),
        },
        ..Progress::default()
    }));
    let boundaries = match &script {
        Script::Counts(rows, _) => {
            let mut total = 0usize;
            rows.iter()
                .map(|row| {
                    total = total
                        .checked_add(row.receive)
                        .unwrap_or_else(|| panic!("loopback exchange count overflow"));
                    total
                })
                .collect()
        }
        Script::Lines { .. } => Vec::new(),
    };
    let state = progress.clone();
    let changed = Arc::new(Condvar::new());
    let wake = changed.clone();
    let (send, done) = mpsc::channel();
    thread::Builder::new()
        .name("loopback peer".to_owned())
        .spawn(move || {
            let result = serve(listener, script, file, &state, &wake, deadline);
            state.lock().unwrap_or_else(|e| e.into_inner()).ended = true;
            wake.notify_all();
            let _ = send.send(result);
        })
        .unwrap_or_else(|error| {
            panic!("loopback peer on 127.0.0.1:{port}: starting the listener failed: {error}")
        });
    LoopbackPeer {
        port,
        boundaries,
        deadline,
        done,
        progress,
        changed,
    }
}

impl LoopbackPeer {
    pub fn port(&self) -> u16 {
        self.port
    }

    /// Hold the reply at a cumulative receive boundary until the test releases it.
    /// Install the barrier before starting the client.
    pub fn hold_reply(&self, at: usize) {
        let index = self
            .boundaries
            .iter()
            .position(|n| *n == at)
            .unwrap_or_else(|| panic!("reply hold must be at a declared receive boundary"));
        self.hold_exchange(index);
    }

    /// Hold a zero-based exchange (including unsolicited data with no new request bytes).
    pub fn hold_exchange(&self, index: usize) {
        assert!(index < self.boundaries.len(), "no such loopback exchange");
        let mut state = self
            .progress
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        assert!(!state.connected && state.held_reply.is_none());
        state.held_reply = Some(index);
    }

    pub fn release_reply(&self) {
        let state = self.progress.lock().unwrap_or_else(|e| e.into_inner());
        if !state.connected || state.held_reply.is_none() {
            drop(state);
            panic!("no connected reply barrier");
        }
        let (mut state, _) = self
            .changed
            .wait_timeout_while(
                state,
                self.deadline.saturating_duration_since(Instant::now()),
                |s| !s.reached && !s.ended,
            )
            .unwrap_or_else(|e| e.into_inner());
        if !state.reached {
            drop(state);
            panic!("loopback exchange did not reach its reply barrier");
        }
        state.held_reply = None;
        state.reached = false;
        drop(state);
        self.changed.notify_all();
    }

    /// Accept every later connection and close it at once, without reading it, instead of
    /// closing the listener after the first connection. A reconnect then meets the end of its
    /// stream as soon as it connects; a refused connect on Windows loopback takes about 2 s of
    /// SYN retries first, which a case whose host bounds the reconnect cannot spare (package
    /// LOAD-2). Call before the client connects.
    pub fn close_later_connections(&self) {
        self.later(Later::Close, "close_later_connections");
    }

    /// Accept every later connection and hold it, unread and unanswered, until the peer's
    /// `finish` or the handle's drop, instead of closing the listener after the first connection
    /// (package ENG-LATE). A reconnect then meets a device that never answers, as a slow device
    /// would: its own deadline ends it, while nothing it sends reaches the journal. Call before the
    /// client connects, and not with [`LoopbackPeer::close_later_connections`].
    pub fn hold_later_connections(&self) {
        self.later(Later::Hold, "hold_later_connections");
    }

    fn later(&self, mode: Later, call: &str) {
        let mut state = self
            .progress
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        // Not while holding the lock: the panic would poison it for the serving thread.
        if state.connected {
            drop(state);
            panic!("{call} must come before the connection");
        }
        if state.later_mode.is_some_and(|set| set != mode) {
            drop(state);
            panic!("{call}: the later connections already have another treatment");
        }
        state.later_mode = Some(mode);
    }

    /// How many later connections [`LoopbackPeer::close_later_connections`] or
    /// [`LoopbackPeer::hold_later_connections`] accepted.
    pub fn later_connections(&self) -> usize {
        self.progress
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .later
    }

    /// Waits until the peer accepted `count` later connections, within the peer's limit (the
    /// event a case waits for before it looks at a held connection). Panics past the limit.
    pub fn wait_later_connections(&self, count: usize) {
        let state = self.progress.lock().unwrap_or_else(|e| e.into_inner());
        let (state, _) = self
            .changed
            .wait_timeout_while(
                state,
                self.deadline.saturating_duration_since(Instant::now()),
                |s| s.later < count,
            )
            .unwrap_or_else(|e| e.into_inner());
        let later = state.later;
        drop(state);
        assert!(
            later >= count,
            "expected {count} later connections, accepted {later}"
        );
    }

    /// Wait for these exact byte-count boundaries before triggering a cancellation or EOF.
    pub fn wait_received(&self, count: usize) {
        let state = self.progress.lock().unwrap_or_else(|e| e.into_inner());
        let (state, _) = self
            .changed
            .wait_timeout_while(
                state,
                self.deadline.saturating_duration_since(Instant::now()),
                |s| !s.ended && s.received < count,
            )
            .unwrap_or_else(|e| e.into_inner());
        assert!(
            state.received >= count,
            "expected {count} bytes, received {}",
            state.received
        );
    }

    /// Waits for the peer to close and the journal to close, within the original limit.
    pub fn finish(self) {
        let result = self
            .done
            .recv_timeout(self.deadline.saturating_duration_since(Instant::now()));
        if matches!(result, Ok(Ok(()))) {
            return;
        }
        let progress = self
            .progress
            .lock()
            .unwrap_or_else(|error| panic!("loopback peer: progress lock failed: {error}"));
        let waiting = if !progress.connected {
            "accepting a connection".to_owned()
        } else if progress.written < progress.exchanges {
            format!("bytes of exchange {}", progress.written + 1)
        } else {
            "the connection to end".to_owned()
        };
        panic!(
            "loopback peer on 127.0.0.1:{}: {result:?}\nwaited for: {waiting}; received bytes: {}; written exchanges: {}",
            self.port, progress.received, progress.written
        );
    }
}

impl Drop for LoopbackPeer {
    /// Stops the thread of [`LoopbackPeer::close_later_connections`] or
    /// [`LoopbackPeer::hold_later_connections`] (closing what it holds), without waiting for it.
    fn drop(&mut self) {
        let closer = self
            .progress
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .closer
            .take();
        drop(closer);
    }
}

fn serve(
    listener: TcpListener,
    script: Script,
    mut journal: File,
    progress: &Arc<Mutex<Progress>>,
    changed: &Arc<Condvar>,
    deadline: Instant,
) -> io::Result<()> {
    let (mut socket, _) = listener.accept()?;
    {
        let mut state = progress
            .lock()
            .map_err(|_| io::Error::other("progress lock poisoned"))?;
        state.connected = true;
        if let Some(mode) = state.later_mode {
            state.closer = Some(Closer::start(
                listener,
                mode,
                progress.clone(),
                changed.clone(),
            )?);
        } else {
            drop(listener);
        }
    }
    let (exchanges, disconnect) = match script {
        Script::Counts(rows, disconnect) => (rows, disconnect),
        Script::Lines { turns, aside } => {
            return serve_lines(socket, turns, aside, journal, progress, changed, deadline);
        }
    };
    let mut received = 0usize;
    let mut threshold = 0usize;
    let mut index = 0usize;
    let mut buffer = [0u8; 8192];
    loop {
        while let Some(exchange) = exchanges.get(index) {
            let required = threshold
                .checked_add(exchange.receive)
                .ok_or_else(|| io::Error::other("exchange byte count overflow"))?;
            if received < required {
                break;
            }
            let mut state = progress
                .lock()
                .map_err(|_| io::Error::other("progress lock poisoned"))?;
            if state.held_reply == Some(index) {
                state.reached = true;
                changed.notify_all();
            }
            let (state, _) = changed
                .wait_timeout_while(
                    state,
                    deadline.saturating_duration_since(Instant::now()),
                    |s| s.held_reply == Some(index),
                )
                .map_err(|_| io::Error::other("reply barrier poisoned"))?;
            if state.held_reply == Some(index) {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "held loopback reply",
                ));
            }
            drop(state);
            if let Err(error) = socket.write_all(&exchange.reply) {
                if connection_ended(&error) {
                    return Ok(());
                }
                return Err(error);
            }
            threshold = required;
            index += 1;
            progress
                .lock()
                .map_err(|_| io::Error::other("progress lock poisoned"))?
                .written = index;
        }
        if disconnect && index == exchanges.len() {
            return Ok(());
        }
        match socket.read(&mut buffer) {
            Ok(0) => return Ok(()),
            Ok(count) => {
                journal.write_all(&buffer[..count])?;
                journal.flush()?;
                received = received
                    .checked_add(count)
                    .ok_or_else(|| io::Error::other("received byte count overflow"))?;
                progress
                    .lock()
                    .map_err(|_| io::Error::other("progress lock poisoned"))?
                    .received = received;
                changed.notify_all();
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) if connection_ended(&error) => return Ok(()),
            Err(error) => return Err(error),
        }
    }
}

fn serve_lines(
    mut socket: std::net::TcpStream,
    turns: Vec<(&str, &str)>,
    aside: &str,
    mut journal: File,
    progress: &Mutex<Progress>,
    changed: &Condvar,
    deadline: Instant,
) -> io::Result<()> {
    let mut turns = turns.into_iter();
    let mut line = Vec::new();
    let mut buf = [0; 1024];
    loop {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "line script deadline"))?;
        socket.set_read_timeout(Some(remaining))?;
        socket.set_write_timeout(Some(remaining))?;
        let n = socket.read(&mut buf)?;
        if n == 0 {
            return if turns.len() == 0 && line.is_empty() {
                Ok(())
            } else {
                Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "device command missing or partial",
                ))
            };
        }
        journal.write_all(&buf[..n])?;
        journal.flush()?;
        for byte in &buf[..n] {
            if line.len() >= 65536 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "device line exceeds 64 KiB",
                ));
            }
            line.push(*byte);
            if *byte != b'\n' {
                continue;
            }
            if line != aside.as_bytes() {
                let (expected, reply) = turns
                    .next()
                    .ok_or_else(|| io::Error::other(format!("unexpected device line {line:?}")))?;
                if line != expected.as_bytes() {
                    return Err(io::Error::other(format!(
                        "expected {expected:?}, received {line:?}"
                    )));
                }
                socket.write_all(reply.as_bytes())?;
                progress
                    .lock()
                    .map_err(|_| io::Error::other("progress lock poisoned"))?
                    .written += 1;
            }
            line.clear();
        }
        progress
            .lock()
            .map_err(|_| io::Error::other("progress lock poisoned"))?
            .received += n;
        changed.notify_all();
    }
}

/// What the peer does with each connection after the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Later {
    /// Accept it and close it at once ([`LoopbackPeer::close_later_connections`]).
    Close,
    /// Accept it and hold it open, unread, until the peer stops
    /// ([`LoopbackPeer::hold_later_connections`]).
    Hold,
}

/// Accepts each later connection on the listener and closes or holds it, until dropped.
struct Closer {
    port: u16,
    stop: Arc<AtomicBool>,
}

impl Closer {
    fn start(
        listener: TcpListener,
        mode: Later,
        progress: Arc<Mutex<Progress>>,
        changed: Arc<Condvar>,
    ) -> io::Result<Self> {
        let port = listener.local_addr()?.port();
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        thread::Builder::new()
            .name("loopback peer later connections".to_owned())
            .spawn(move || {
                // The held connections end with this thread: their sockets close here.
                let mut held = Vec::new();
                while let Ok((socket, _)) = listener.accept() {
                    if stopped.load(Ordering::SeqCst) {
                        break;
                    }
                    // Counted before the close: whoever sees the end of the stream sees the count.
                    progress.lock().unwrap_or_else(|e| e.into_inner()).later += 1;
                    changed.notify_all();
                    match mode {
                        Later::Close => drop(socket),
                        Later::Hold => held.push(socket),
                    }
                }
                drop(held);
            })?;
        Ok(Self { port, stop })
    }
}

impl Drop for Closer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // The connection wakes the accept, which sees the flag and ends with the listener. If it
        // fails the thread stays in accept until the worker ends (12.4 rule 8); a drop cannot
        // report it.
        if let Ok(wake) = TcpStream::connect((Ipv4Addr::LOCALHOST, self.port)) {
            drop(wake);
        }
    }
}

fn connection_ended(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::ConnectionReset
            | io::ErrorKind::ConnectionAborted
            | io::ErrorKind::BrokenPipe
    )
}
