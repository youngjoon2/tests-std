//! The independent Job supervisor must reject silence and reap descendants.
#![allow(clippy::unwrap_used, clippy::expect_used)]
#[path = "support/bounded.rs"]
mod bounded;
#[path = "support/directory.rs"]
mod directory;

use std::{
    fs,
    io::{self, BufRead, Write},
    os::windows::{fs::OpenOptionsExt, process::CommandExt},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

#[test]
fn stalled_worker_deadline_reports_wait_and_reaps_tree() {
    if bounded::supervise() {
        return;
    }
    let directory = directory::new("T102-stalled-tree");
    fs::write(directory.join("intentional-stall"), []).unwrap();
    let start = Instant::now();
    let error = std::panic::catch_unwind(|| {
        bounded::run_with_limit("stalled_worker", &directory, Duration::from_secs(5));
    })
    .expect_err("a stalled worker must fail, even after successful tree reaping");
    let elapsed = start.elapsed();
    let message = error.downcast_ref::<String>().unwrap();
    assert!(message.contains("deadline_exceeded=true"), "{message}");
    assert!(message.contains("limit=5s"), "{message}");
    assert!(message.contains("owned tree reaped"), "{message}");
    assert!(
        message.contains("waiting for T102 silent peer"),
        "{message}"
    );
    // The same 5 s case + 60 s Job-reap contract as ordinary supervision,
    // with one second for recording the diagnostic and checking the files.
    assert!(elapsed < Duration::from_secs(66), "{elapsed:?}");
    assert_eq!(fs::read(directory.join("stall-ready")).unwrap(), b"ready");
    // Both workers hold exclusive file handles until killed. The Job's empty
    // event plus access to both files verifies cleanup without PID reuse/search.
    for file in ["worker-live", "descendant-live"] {
        let pid: u32 = fs::read_to_string(directory.join(file))
            .unwrap()
            .parse()
            .unwrap();
        assert_ne!(pid, 0);
    }
    eprintln!("T102 stalled double tree failed and reaped in {elapsed:?}");
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn reap_deadline_keeps_test_name_limits_and_worker_output() {
    if bounded::supervise() {
        return;
    }
    let directory = directory::new("T102-reap-diagnostics");
    let error = std::panic::catch_unwind(|| {
        // The worker has already exited normally, so this deliberately expired
        // reap budget tests failure reporting without leaving a live process.
        bounded::run_with_limits(
            "reap_diagnostic_worker",
            &directory,
            Duration::from_secs(60),
            Duration::ZERO,
        );
    })
    .expect_err("a Job-reap timeout must fail the supervisor");
    let message = error.downcast_ref::<String>().unwrap();
    for expected in [
        "reaping owned test tree reap_diagnostic_worker",
        "waiting for owned test Job to become empty",
        "deadline exceeded",
        "reap_limit=0ns",
        "reap_elapsed=",
        "case_limit=60s",
        "case_finished=true",
        "elapsed=",
        "T102 reap stdout tail",
        "T102 reap stderr tail",
    ] {
        assert!(message.contains(expected), "missing {expected}: {message}");
    }
    assert_eq!(
        fs::read(directory.join("entered")).unwrap(),
        b"reap_diagnostic_worker"
    );
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn reap_diagnostic_worker() {
    if bounded::supervise() {
        return;
    }
    println!("T102 reap stdout tail");
    eprintln!("T102 reap stderr tail");
}

fn lifetime_file(path: &str) -> fs::File {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .share_mode(0)
        .open(path)
        .unwrap();
    write!(file, "{}", std::process::id()).unwrap();
    file
}

#[test]
// Deliberately leave both processes blocked; the regression verifies that the
// independent supervisor reaps its owned Job rather than relying on this join.
#[allow(clippy::zombie_processes)]
fn stalled_worker() {
    if !std::path::Path::new("intentional-stall").is_file() {
        return; // Only the regression selects this fixture in its own directory.
    }
    if bounded::supervise() {
        return;
    }
    let _live = lifetime_file("worker-live");
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "stalled_descendant",
            "--nocapture",
            "--skip",
            "T102-stalled-descendant",
        ])
        .creation_flags(0x0800_0000)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let ready = io::BufReader::new(child.stdout.take().unwrap())
        .lines()
        .any(|line| line.unwrap() == "T102 descendant entered");
    assert!(
        ready,
        "descendant must hold its lifetime handle before the stall"
    );
    fs::write("stall-ready", b"ready").unwrap();
    eprintln!("waiting for T102 silent peer, with live descendant");
    bounded::block_on(std::future::pending::<()>());
}

#[test]
fn stalled_descendant() {
    if !std::env::args().any(|arg| arg == "T102-stalled-descendant") {
        return;
    }
    let _live = lifetime_file("descendant-live");
    writeln!(io::stdout(), "T102 descendant entered").unwrap();
    io::stdout().flush().unwrap();
    futures::executor::block_on(std::future::pending::<()>());
}
