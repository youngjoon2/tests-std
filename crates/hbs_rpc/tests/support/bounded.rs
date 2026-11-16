//! Test-only isolation: even a blocked synchronous read/Drop is contained in
//! a worker process. The supervising libtest thread never holds that wait.
// LN-3: fixture setup and assertions intentionally fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::test_rpc as rpc;
use futures::{StreamExt, future::poll_fn};
use std::{
    future::Future,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    task::{Context, Poll, Wake, Waker},
    time::{Duration, Instant},
};

// The double allows 10 s per exchange. A case here may launch dozens of peers;
// allow 30 s for the entire case on the shared build PC, including every read,
// event, thread join and fixture Drop. Setup/reaping each get another 10 s.
// These are test constants, never product timeout/settings/environment knobs.
const CASE_LIMIT: Duration = Duration::from_secs(30);
const REAP_LIMIT: Duration = Duration::from_secs(10);
const WORKER: &str = "T040-bounded-test-worker";
static NEXT: AtomicU64 = AtomicU64::new(0);

struct Notify(mpsc::SyncSender<()>);
impl Wake for Notify {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }
    fn wake_by_ref(self: &Arc<Self>) {
        let _ = self.0.try_send(());
    }
}

// Wait on actual wakeups with one absolute deadline (including repeated
// wakeups). No sleep, process polling, detached test thread or timer thread.
fn until<T>(limit: Duration, future: impl Future<Output = T>) -> Result<T, &'static str> {
    let deadline = Instant::now() + limit;
    let (send, receive) = mpsc::sync_channel(1);
    let waker = Waker::from(Arc::new(Notify(send)));
    let mut context = Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);
    loop {
        if Instant::now() >= deadline {
            return Err("deadline exceeded");
        }
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return Ok(value);
        }
        receive
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .map_err(|_| "deadline exceeded")?;
    }
}

fn remember(log: &mut Vec<u8>, bytes: &[u8]) {
    // Diagnostics only: retain the last 64 KiB, not unbounded child output.
    const CAPACITY: usize = 64 * 1024;
    let bytes = &bytes[bytes.len().saturating_sub(CAPACITY)..];
    let remove = (log.len() + bytes.len()).saturating_sub(CAPACITY);
    log.drain(..remove);
    log.extend_from_slice(bytes);
}

async fn drive<T>(
    events: &mut rpc::Events,
    future: impl Future<Output = T>,
    log: &mut Vec<u8>,
) -> T {
    let mut future = std::pin::pin!(future);
    poll_fn(|cx| {
        // Bound each poll as well, so continuous output cannot starve deadline
        // checks. Faults here are libtest's plain stdout, not protocol evidence.
        for _ in 0..rpc::EVENT_CAPACITY {
            match events.poll_next_unpin(cx) {
                Poll::Ready(Some(rpc::Event::Stderr(bytes))) => remember(log, &bytes),
                Poll::Ready(Some(rpc::Event::Fault(error))) => {
                    remember(log, &error.excerpt);
                    remember(log, b"\n");
                }
                Poll::Ready(Some(_)) => {}
                Poll::Ready(None) | Poll::Pending => break,
            }
        }
        future.as_mut().poll(cx)
    })
    .await
}

/// Put this before a test's first child launch, after any serial lock. libtest
/// accepts --skip as an inert marker; no new environment variable is needed.
/// The worker runs the unchanged assertions. Its whole process tree belongs to
/// the supervisor's OwnedTree, including peers created before fixture setup or
/// before their PIDs have been reported. I10 supplies suspended spawn/job setup.
pub fn supervise(group: &str) -> bool {
    if std::env::args().any(|arg| arg == WORKER) {
        return false;
    }
    let thread = std::thread::current();
    let name = thread.name().expect("libtest case name");
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .join(group)
        .join(format!(
            "case-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
    std::fs::create_dir_all(directory.parent().unwrap()).unwrap();
    std::fs::create_dir(&directory).expect("create only this case's new directory");
    let launch = rpc::LaunchSpec {
        executable: std::env::current_exe().unwrap(),
        args: [
            "--exact",
            name,
            "--nocapture",
            "--quiet",
            "--test-threads=1",
            "--skip",
            WORKER,
        ]
        .map(Into::into)
        .into(),
        cwd: directory.clone(),
        environment: rpc::Environment::InheritAndOverride(Vec::new()),
        termination: rpc::Termination::OwnedTree,
    };
    let (mut connection, mut events) = until(REAP_LIMIT, rpc::connect(launch))
        .expect("waiting for supervised test launch")
        .expect("launch supervised test");
    let mut log = Vec::new();
    let start = Instant::now();
    let result = until(CASE_LIMIT, drive(&mut events, connection.wait(), &mut log));
    // Reap on BOTH paths. No process-name/PID search; only the owned Job. This
    // also contains a worker panicking while its own fixture Drop is blocked.
    let reaped = until(
        REAP_LIMIT,
        drive(&mut events, connection.terminate(), &mut log),
    );
    drop(connection);
    assert!(
        matches!(reaped, Ok(Ok(_))),
        "reaping owned test tree {name}: {reaped:?}\n{}",
        String::from_utf8_lossy(&log)
    );
    assert!(
        matches!(result, Ok(Ok(rpc::Exit { code: Some(0) }))),
        "waiting for test {name} (all peer replies/events and cleanup), limit={CASE_LIMIT:?}, elapsed={:?}: {result:?}\n{}",
        start.elapsed(),
        String::from_utf8_lossy(&log)
    );
    // The path was freshly created here, exclusively for this case. Failed
    // cases keep their full plans/journals; no previous run is ever inspected.
    std::fs::remove_dir_all(&directory).expect("remove successful case's own directory");
    true
}

/// Workers and their nested peers create only descendants of the supervising
/// case directory. It survives until all assertions and process reaping pass.
pub fn directory(prefix: &str) -> PathBuf {
    let path = std::env::current_dir().unwrap().join(format!(
        "{prefix}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&path).unwrap();
    path
}

#[track_caller]
pub fn block_on<T>(future: impl Future<Output = T>) -> T {
    if std::env::args().any(|arg| arg == WORKER) {
        eprintln!(
            "waiting at {} for {}",
            std::panic::Location::caller(),
            std::any::type_name::<T>()
        );
    }
    futures::executor::block_on(future)
}
