//! TS-11 test-only supervisor. No hbs_rpc dependency and no product timeouts.
//! A stdin barrier prevents the worker from launching peers before Job ownership.
//! Diagnostics go straight to files, never through an RPC/event queue (T056).
#![allow(clippy::expect_used)]
use super::directory;
use std::{
    fs::{self, File},
    future::Future,
    io::{Read, Seek, SeekFrom, Write},
    os::windows::{io::AsRawHandle, process::CommandExt},
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
#[path = "job_object.rs"]
mod job_object;
const MARKER: &str = "T048-worker";
// A fixed whole-case deadline, like the independent RPC supervisor. The double's
// all-scenario/five-query cases launch many more peers. Keep headroom over the
// loaded measurements (T102 r2), including the earlier 146.17 s case. Neither
// output nor progress renews either budget. Job completion is separately timed:
// the earlier 10 s reap budget was exceeded under shared two-CPU load.
const CASE_LIMIT: Duration = Duration::from_secs(360);
const REAP_LIMIT: Duration = Duration::from_secs(60);

pub fn supervise() -> bool {
    let name = std::thread::current().name().expect("test name").to_owned();
    if std::env::args().any(|arg| arg == MARKER) {
        let mut permit = [0];
        std::io::stdin()
            .read_exact(&mut permit)
            .expect("supervisor ownership barrier");
        assert_eq!(permit, [1]);
        File::create_new("entered")
            .expect("one actual test entry")
            .write_all(name.as_bytes())
            .expect("record actual test name");
        return false;
    }
    run(&name);
    true
}

fn tail(path: &Path) -> String {
    let read = || -> std::io::Result<String> {
        let mut file = File::open(path)?;
        let length = file.metadata()?.len();
        file.seek(SeekFrom::Start(length.saturating_sub(65536)))?;
        let mut bytes = Vec::new();
        file.take(65536).read_to_end(&mut bytes)?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    };
    read().unwrap_or_else(|e| format!("diagnostics unavailable: {e}"))
}

fn run(name: &str) {
    let directory = directory::new("T048-supervisor");
    run_with_limit(name, &directory, CASE_LIMIT);
}

// Also used by the supervisor regression with a shorter, test-local budget.
pub(super) fn run_with_limit(name: &str, directory: &Path, limit: Duration) {
    run_with_limits(name, directory, limit, REAP_LIMIT);
}

pub(super) fn run_with_limits(name: &str, directory: &Path, limit: Duration, reap_limit: Duration) {
    let stdout = directory.join("stdout");
    let stderr = directory.join("stderr");
    let tree = job_object::Tree::new();
    let mut child = Command::new(std::env::current_exe().expect("test executable"))
        .args([
            "--exact",
            name,
            "--nocapture",
            "--test-threads=1",
            "--skip",
            MARKER,
        ])
        .current_dir(directory)
        .creation_flags(0x0800_0000)
        .stdin(Stdio::piped())
        .stdout(File::create_new(&stdout).expect("stdout file"))
        .stderr(File::create_new(&stderr).expect("stderr file"))
        .spawn()
        .expect("launch supervised test");
    // No peer can be created before this assignment; a failed assignment kills
    // only the still-blocked worker, and never opens the barrier.
    if let Err(error) = tree.assign(child.as_raw_handle()) {
        let _ = child.kill();
        let _ = child.wait();
        panic!("assign test worker to owned Job: {error}");
    }
    let start = Instant::now();
    child
        .stdin
        .take()
        .expect("worker stdin")
        .write_all(&[1])
        .expect("release assigned worker");
    let finished = job_object::wait(
        child.as_raw_handle(),
        limit.as_millis().try_into().expect("finite test budget"),
    );
    // Kill/reap the owned Job on success too, including peers left by a panic.
    let reap_start = Instant::now();
    let reaped = tree.reap(reap_limit);
    let reap_elapsed = reap_start.elapsed();
    let diagnostics = format!("{}\n{}", tail(&stdout), tail(&stderr));
    assert!(
        reaped.is_ok(),
        "reaping owned test tree {name}: {reaped:?}; reap_limit={reap_limit:?}, reap_elapsed={reap_elapsed:?}, case_limit={limit:?}, case_finished={finished}, elapsed={:?}\n{diagnostics}",
        start.elapsed()
    );
    let status = child.wait().expect("reap worker after Job became empty");
    assert!(
        finished && status.success(),
        "waiting for {name}: all double replies/events/cleanup; owned tree reaped, limit={limit:?}, reap_elapsed={reap_elapsed:?}, deadline_exceeded={}, elapsed={:?}, status={status}\n{diagnostics}",
        !finished,
        start.elapsed()
    );
    assert_eq!(
        fs::read(directory.join("entered")).expect("supervised test must actually enter"),
        name.as_bytes(),
        "zero/wrong test must not pass"
    );
    fs::remove_dir_all(directory).expect("remove successful supervisor directory");
    eprintln!(
        "supervised test {name}: owned tree reaped, reap_elapsed={reap_elapsed:?}, elapsed={:?}",
        start.elapsed()
    );
}

// The synchronous direct-peer test uses supervise without this async helper.
#[allow(dead_code)]
#[track_caller]
pub fn block_on<T>(future: impl Future<Output = T>) -> T {
    with_diagnostics(future, std::io::stderr().lock())
}

#[track_caller]
fn with_diagnostics<T>(future: impl Future<Output = T>, mut writer: impl Write) -> T {
    let _ = writeln!(
        writer,
        "waiting at {} for {}",
        std::panic::Location::caller(),
        std::any::type_name::<T>()
    );
    drop(writer);
    futures::executor::block_on(future)
}

#[test]
fn failed_diagnostic_write_does_not_change_the_future_result() {
    struct Closed;
    impl Write for Closed {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::ErrorKind::BrokenPipe.into())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Err(std::io::ErrorKind::BrokenPipe.into())
        }
    }
    assert_eq!(with_diagnostics(std::future::ready(17), Closed), 17);
}
