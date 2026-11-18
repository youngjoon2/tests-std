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
    assert!(elapsed < Duration::from_secs(16), "{elapsed:?}");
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
