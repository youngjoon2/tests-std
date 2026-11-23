//! One loopback connection with raw-byte replies after cumulative byte counts.

use crate::{job, supervisor};
use std::{
    fs::File,
    io::{self, Read, Write},
    net::{Ipv4Addr, TcpListener},
    path::Path,
    sync::{
        Arc, Condvar, Mutex,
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
    held_reply: Option<Barrier>,
}

#[derive(Clone, Copy)]
enum Barrier {
    Received(usize),
    Exchange(usize),
}

impl Barrier {
    fn holds(self, received: usize, exchange: usize) -> bool {
        match self {
            Self::Received(at) => at == received,
            Self::Exchange(index) => index == exchange,
        }
    }
}

/// Owns the completion observation, not a product listener. Dropping never waits.
pub struct LoopbackPeer {
    port: u16,
    deadline: Instant,
    done: Receiver<io::Result<()>>,
    progress: Arc<Mutex<Progress>>,
    changed: Arc<Condvar>,
}

/// Binds only 127.0.0.1, creates a new journal and serves one connection in a worker.
/// Panics before binding outside a supervised worker, and on setup or completion failure.
pub fn loopback_peer(exchanges: Vec<Exchange>, journal: &Path, limit: Duration) -> LoopbackPeer {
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
        exchanges: exchanges.len(),
        ..Progress::default()
    }));
    let state = progress.clone();
    let changed = Arc::new(Condvar::new());
    let wake = changed.clone();
    let (send, done) = mpsc::channel();
    thread::Builder::new()
        .name("loopback peer".to_owned())
        .spawn(move || {
            let result = serve(listener, exchanges, file, &state, &wake, deadline);
            state.lock().unwrap_or_else(|e| e.into_inner()).ended = true;
            wake.notify_all();
            let _ = send.send(result);
        })
        .unwrap_or_else(|error| {
            panic!("loopback peer on 127.0.0.1:{port}: starting the listener failed: {error}")
        });
    LoopbackPeer {
        port,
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
        self.hold(Barrier::Received(at));
    }

    /// Hold a zero-based exchange (including unsolicited data with no new request bytes).
    pub fn hold_exchange(&self, index: usize) {
        self.hold(Barrier::Exchange(index));
    }

    fn hold(&self, barrier: Barrier) {
        let mut state = self
            .progress
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        assert!(!state.connected && state.held_reply.is_none());
        state.held_reply = Some(barrier);
    }

    pub fn release_reply(&self) {
        assert!(
            self.progress
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .held_reply
                .take()
                .is_some()
        );
        self.changed.notify_all();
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

fn serve(
    listener: TcpListener,
    exchanges: Vec<Exchange>,
    mut journal: File,
    progress: &Mutex<Progress>,
    changed: &Condvar,
    deadline: Instant,
) -> io::Result<()> {
    let (mut socket, _) = listener.accept()?;
    drop(listener);
    progress
        .lock()
        .map_err(|_| io::Error::other("progress lock poisoned"))?
        .connected = true;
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
            let state = progress
                .lock()
                .map_err(|_| io::Error::other("progress lock poisoned"))?;
            let (state, _) = changed
                .wait_timeout_while(
                    state,
                    deadline.saturating_duration_since(Instant::now()),
                    |s| {
                        s.held_reply
                            .is_some_and(|barrier| barrier.holds(required, index))
                    },
                )
                .map_err(|_| io::Error::other("reply barrier poisoned"))?;
            if state
                .held_reply
                .is_some_and(|barrier| barrier.holds(required, index))
            {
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

fn connection_ended(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::ConnectionReset
            | io::ErrorKind::ConnectionAborted
            | io::ErrorKind::BrokenPipe
    )
}
