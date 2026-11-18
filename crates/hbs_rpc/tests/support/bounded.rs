//! Test-only isolation: even a blocked synchronous read/Drop is contained in
//! a worker process. The supervising libtest thread never holds that wait.
// LN-3: fixture setup and assertions intentionally fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::test_rpc as rpc;
use futures::{StreamExt, future::poll_fn};
use std::{
    future::Future,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    task::{Context, Poll, Wake, Waker},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

// A case may launch dozens of peers serially on two shared logical CPUs.
// Use a fixed whole-case deadline, as does the independent double supervisor:
// 120 s includes every read, event, thread join and fixture Drop. Progress and
// output never renew it. Setup/reaping each get another 10 s; record both
// separately so their loaded measurements can be checked against this budget.
// These are test constants, never product timeout/settings/environment knobs.
const CASE_LIMIT: Duration = Duration::from_secs(120);
const REAP_LIMIT: Duration = Duration::from_secs(10);
const WORKER: &str = "T040-bounded-test-worker";
const ENTERED: &str = "worker-entered";
static NEXT: AtomicU64 = AtomicU64::new(0);
const RELAY: &str = "T056-output-relay";
#[path = "worker_output.rs"]
mod worker_output;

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
        // checks. This is relay control output, not worker diagnostics.
        for _ in 0..rpc::EVENT_CAPACITY {
            match events.poll_next_unpin(cx) {
                Poll::Ready(Some(rpc::Event::Stderr(bytes))) => remember(log, &bytes),
                Poll::Ready(Some(rpc::Event::Fault(error))) => {
                    remember(log, error.to_string().as_bytes());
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
    if std::env::args().any(|arg| arg == RELAY) {
        let thread = std::thread::current();
        worker_output::relay(thread.name().expect("libtest relay case name"));
    }
    if enter_worker() {
        return false;
    }
    let thread = std::thread::current();
    let name = thread.name().expect("libtest case name");
    let directory = case_directory(group);
    run_case(name, &directory);
    true
}

fn enter_worker() -> bool {
    if !std::env::args().any(|arg| arg == WORKER) {
        return false;
    }
    let thread = std::thread::current();
    let name = thread.name().expect("libtest worker case name");
    // A zero-test libtest run also exits 0. Record the actual selected case at
    // entry, independently of stdout/diagnostic truncation. Exclusive creation
    // rejects a second case entering this worker's freshly reserved directory.
    std::fs::File::create_new(ENTERED)
        .expect("only one supervised test may enter this worker")
        .write_all(name.as_bytes())
        .expect("record the supervised test that actually entered");
    true
}

pub(super) fn case_directory(group: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .join(group);
    std::fs::create_dir_all(&root).unwrap();
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("case creation time after Unix epoch")
        .as_nanos();
    let stem = format!(
        "case-{}-{}-{stamp}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    reserve_directory(&root, &stem)
}

pub(super) fn reserve_directory(root: &Path, stem: &str) -> PathBuf {
    // Time/PID/counter reduce collisions but do not prove ownership (clock
    // rollback and PID reuse are possible). Only successful create_dir does.
    // On a collision, reserve another name in this same root, never reuse,
    // inspect or delete the occupant. Concurrent creators use the same rule.
    let mut suffix = 0_u64;
    loop {
        let name = if suffix == 0 {
            stem.to_owned()
        } else {
            format!("{stem}-{suffix}")
        };
        let directory = root.join(name);
        match std::fs::create_dir(&directory) {
            Ok(()) => return directory,
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                suffix = suffix.checked_add(1).expect("case suffix exhausted");
            }
            Err(error) => panic!("reserve new case directory {directory:?}: {error}"),
        }
    }
}

fn worker_args(name: &str, marker: &str) -> Vec<std::ffi::OsString> {
    [
        "--exact",
        name,
        "--nocapture",
        "--quiet",
        "--test-threads=1",
        "--skip",
        marker,
    ]
    .map(Into::into)
    .into()
}

pub(super) fn run_case(name: &str, directory: &Path) {
    run_case_with_limit(name, directory, CASE_LIMIT);
}

// The regression uses the identical launch/wait/reap path with a short budget.
// No command-line/environment setting can override ordinary cases' budget.
pub(super) fn run_case_with_limit(name: &str, directory: &Path, limit: Duration) {
    let launch = rpc::LaunchSpec {
        executable: std::env::current_exe().unwrap(),
        args: worker_args(name, RELAY),
        cwd: directory.to_path_buf(),
        environment: rpc::Environment::InheritAndOverride(Vec::new()),
        termination: rpc::Termination::OwnedTree,
    };
    let launch_start = Instant::now();
    let (mut connection, mut events) = until(REAP_LIMIT, rpc::connect(launch))
        .expect("waiting for supervised test launch")
        .expect("launch supervised test");
    let launch_elapsed = launch_start.elapsed();
    let mut log = Vec::new();
    let start = Instant::now();
    // Deliberately do not consume control events until the worker has exited.
    // Its output drains independently; supervisor scheduling cannot fill an
    // RPC queue with worker diagnostics. The relay only emits libtest prelude.
    let result = until(limit, connection.wait());
    // Reap on BOTH paths. No process-name/PID search; only the owned Job. This
    // also contains a worker panicking while its own fixture Drop is blocked.
    let reap_start = Instant::now();
    let reaped = until(
        REAP_LIMIT,
        drive(&mut events, connection.terminate(), &mut log),
    );
    let reap_elapsed = reap_start.elapsed();
    // End reason is independent of the bounded text tail and of event polling:
    // QueueFull's reserved final event can be behind a full batch of events.
    let reason = connection.end_reason();
    drop(connection);
    let mut diagnostics = format!(
        "transport end: {reason:?}\n{}",
        String::from_utf8_lossy(&log)
    );
    for stream in [worker_output::STDOUT, worker_output::STDERR] {
        let tail = match worker_output::read(&directory.join(stream)) {
            Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            Err(error) => format!("unavailable: {error}"),
        };
        diagnostics.push_str(&format!("\n{stream}:\n{tail}"));
    }
    assert!(
        matches!(reaped, Ok(Ok(_))),
        "reaping owned test tree {name}: {reaped:?}; reap_limit={REAP_LIMIT:?}, reap_elapsed={reap_elapsed:?}, case_limit={limit:?}, elapsed={:?}\n{}",
        start.elapsed(),
        diagnostics
    );
    assert!(
        matches!(result, Ok(Ok(rpc::Exit { code: Some(0) }))),
        "waiting for test {name} (all peer replies/events and cleanup), owned tree reaped, limit={limit:?}, launch_elapsed={launch_elapsed:?}, reap_elapsed={reap_elapsed:?}, elapsed={:?}: {result:?}\n{}",
        start.elapsed(),
        diagnostics
    );
    let entered = std::fs::read(directory.join(ENTERED));
    assert!(
        matches!(&entered, Ok(actual) if actual == name.as_bytes()),
        "supervised test {name} did not run exactly once with the expected name: entry={entered:?}, exit={result:?}\n{}",
        diagnostics
    );
    // The path was freshly created here, exclusively for this case. Failed
    // cases keep their full plans/journals; no previous run is ever inspected.
    std::fs::remove_dir_all(directory).expect("remove successful case's own directory");
    eprintln!(
        "supervised test {name}: owned tree reaped, launch_elapsed={launch_elapsed:?}, reap_elapsed={reap_elapsed:?}, elapsed={:?}",
        start.elapsed()
    );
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
        return block_on_with_diagnostics(future, std::io::stderr().lock());
    }
    futures::executor::block_on(future)
}

#[track_caller]
pub(super) fn block_on_with_diagnostics<T>(
    future: impl Future<Output = T>,
    mut writer: impl Write,
) -> T {
    // Diagnostic output is best effort, including while a fixture is unwinding.
    // Never turn a closed pipe into a second panic or change the future's value.
    let _ = writeln!(
        writer,
        "waiting at {} for {}",
        std::panic::Location::caller(),
        std::any::type_name::<T>()
    );
    drop(writer);
    futures::executor::block_on(future)
}
