//! Regressions for the test supervisor, registered only in transport's suite.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::bounded;
use std::{
    fs,
    io::{self, Write},
    sync::{Arc, Barrier, Mutex},
};

#[test]
fn occupied_case_names_survive_concurrent_supervised_cases() {
    let root = bounded::case_directory("rpc-tests");
    // Fixed candidates force collisions without waiting for PID/clock reuse.
    // The isolated root keeps this test's occupants separate from real runs.
    let stem = "case-42-0-12345";
    let occupants = ["case-42-0", stem, "case-42-0-12345-1"];
    let bytes = b"\xef\xbb\xbfkept\r\n\0\xff\n";
    for name in occupants {
        fs::create_dir(root.join(name)).unwrap();
        fs::write(root.join(name).join("original.bin"), bytes).unwrap();
    }
    // A file occupying a candidate must also be left untouched.
    fs::write(root.join("case-42-0-12345-2"), bytes).unwrap();
    let barrier = Barrier::new(2);
    let directories = std::thread::scope(|scope| {
        let reserve = || {
            barrier.wait();
            bounded::reserve_directory(&root, stem)
        };
        let first = scope.spawn(reserve);
        let second = scope.spawn(reserve);
        [first.join().unwrap(), second.join().unwrap()]
    });
    assert_ne!(directories[0], directories[1]);
    for directory in directories {
        assert!(fs::read_dir(&directory).unwrap().next().is_none());
        // Execute a real transport case through the same launch/check/cleanup
        // path as supervise(), not just the directory allocator.
        bounded::run_case(
            "malformed_input_is_visible_and_connection_continues",
            &directory,
        );
        assert!(
            !directory.exists(),
            "successful case must clean its directory"
        );
    }
    let mut names: Vec<_> = fs::read_dir(&root)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    names.sort();
    let mut expected: Vec<_> = occupants
        .into_iter()
        .chain(["case-42-0-12345-2"])
        .map(std::ffi::OsString::from)
        .collect();
    expected.sort();
    assert_eq!(names, expected);
    for name in occupants {
        assert_eq!(
            fs::read(root.join(name).join("original.bin")).unwrap(),
            bytes
        );
        assert_eq!(fs::read_dir(root.join(name)).unwrap().count(), 1);
    }
    assert_eq!(fs::read(root.join("case-42-0-12345-2")).unwrap(), bytes);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn zero_selected_tests_fail_and_keep_the_failed_case_directory() {
    let root = bounded::case_directory("rpc-tests");
    let directory = bounded::reserve_directory(&root, "no-matching-test");
    let failure = std::panic::catch_unwind(|| {
        bounded::run_case("T040-no-such-libtest-case", &directory);
    })
    .expect_err("exit 0 with zero selected tests must fail the supervisor");
    let message = failure.downcast_ref::<String>().unwrap();
    assert!(message.contains("did not run exactly once with the expected name"));
    assert!(message.contains("code: Some(0)"));
    assert!(
        directory.is_dir(),
        "failed supervisor must keep its directory"
    );
    assert!(fs::read_dir(&directory).unwrap().next().is_none());
    // This enclosing regression passed, including its expected failure. Only
    // its own freshly created fixture tree is removed, after all assertions.
    fs::remove_dir_all(root).unwrap();
}

const BURST_WORKER: &str = "support::bounded_tests::output_burst_worker";
const FAULT_WORKER: &str = "support::bounded_tests::transport_fault_worker";
const FAILURE: &str = "T056 intentional worker assertion after output burst";

#[test]
fn slow_supervisor_preserves_success_and_failure_after_output_burst() {
    let root = bounded::case_directory("rpc-tests");
    for fail in [false, true] {
        let directory = bounded::reserve_directory(&root, if fail { "fail" } else { "pass" });
        if fail {
            fs::write(directory.join("intentional-failure"), []).unwrap();
        }
        // run_case waits for process exit without consuming any events. This
        // forces late supervision, independent of load, scheduling or sleep.
        let result = std::panic::catch_unwind(|| bounded::run_case(BURST_WORKER, &directory));
        if fail {
            let error = result.expect_err("the worker's assertion must fail the supervisor");
            let message = error.downcast_ref::<String>().unwrap();
            assert!(
                message.contains(FAILURE),
                "original assertion missing: {message}"
            );
            assert!(message.contains("code: Some(101)"), "{message}");
            assert!(message.contains("T056 stdout tail"), "{message}");
            assert!(message.contains("T056 stderr tail"), "{message}");
            for stream in ["worker-stdout.tail", "worker-stderr.tail"] {
                assert_eq!(fs::metadata(directory.join(stream)).unwrap().len(), 65544);
            }
            assert_eq!(
                fs::read(directory.join("worker-entered")).unwrap(),
                BURST_WORKER.as_bytes()
            );
            assert_eq!(fs::read(directory.join("burst-output-ok")).unwrap(), [1]);
        } else {
            result.expect("successful noisy worker must pass");
            assert!(!directory.exists());
        }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn output_burst_worker() {
    if bounded::supervise("rpc-tests") {
        return;
    }
    // 128 KiB per stream: exceeds the diagnostic tail and, for the old stdout
    // parser, guarantees >16 separate events even if all writes are coalesced.
    // Errors are checked only after writing; no fixture is alive here and no
    // double panic/abort is intentionally triggered by the old implementation.
    let mut line = [b'x'; 1024];
    line[1023] = b'\n';
    let mut stdout = io::stdout().lock();
    let mut stderr = io::stderr().lock();
    let mut output_ok = true;
    for _ in 0..128 {
        output_ok &= stdout.write_all(&line).is_ok();
        output_ok &= stderr.write_all(&line).is_ok();
    }
    output_ok &= stdout.write_all(b"T056 stdout tail\n").is_ok();
    output_ok &= stdout.flush().is_ok();
    output_ok &= stderr.write_all(b"T056 stderr tail\n").is_ok();
    drop(stdout);
    drop(stderr);
    fs::write("burst-output-ok", [u8::from(output_ok)]).unwrap();
    assert!(output_ok, "supervisor closed worker output during burst");
    assert!(
        !std::path::Path::new("intentional-failure").exists(),
        "{FAILURE}"
    );
}

#[test]
fn transport_end_reason_survives_a_full_event_batch() {
    let root = bounded::case_directory("rpc-tests");
    let directory = bounded::reserve_directory(&root, "queue-full");
    fs::write(directory.join("intentional-failure"), []).unwrap();
    let result = std::panic::catch_unwind(|| bounded::run_case(FAULT_WORKER, &directory));
    let error = result.expect_err("intentional worker failure");
    let message = error.downcast_ref::<String>().unwrap();
    assert!(message.contains(FAILURE), "{message}");
    assert!(message.contains("transport end: Some(Fault("), "{message}");
    assert!(message.contains("QueueFull"), "{message}");
    assert!(message.contains("event capacity exceeded"), "{message}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn transport_fault_worker() {
    // Inject a real transport fault in the relay's CONTROL stream, before it
    // launches the raw-output worker. The main suite invocation emits nothing.
    // No environment switch, synthetic Error value or scheduling assumption.
    if std::env::args().any(|arg| arg == "T056-output-relay") {
        let _ = io::stdout()
            .lock()
            .write_all(b"fault\n".repeat(32).as_slice());
    }
    if bounded::supervise("rpc-tests") {
        return;
    }
    assert!(
        !std::path::Path::new("intentional-failure").exists(),
        "{FAILURE}"
    );
}

#[test]
fn closed_diagnostics_preserve_values_panics_and_fixture_drop() {
    if bounded::supervise("rpc-tests") {
        return;
    }
    const CLOSED_STDERR: &str = "T056-closed-stderr-worker";
    if !std::env::args().any(|arg| arg == CLOSED_STDERR) {
        // Launch the same selected worker with a genuinely closed stderr
        // receiver. Inherit its WORKER argument so block_on takes the real
        // diagnostic path; --nocapture prevents libtest from intercepting it.
        // The child inherits the supervisor's OwnedTree and whole-case limit.
        let directory = bounded::directory("closed-stderr");
        let (reader, writer) = io::pipe().unwrap();
        drop(reader);
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args(std::env::args_os().skip(1))
            .args(["--skip", CLOSED_STDERR])
            .current_dir(&directory)
            .stdin(std::process::Stdio::null())
            // The relay drains this shared stdout into its bounded tail.
            .stdout(std::process::Stdio::inherit())
            .stderr(writer);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let status = command.spawn().unwrap().wait().unwrap();
        assert!(status.success(), "closed-stderr worker failed: {status}");
        assert_eq!(
            fs::read(directory.join("worker-entered")).unwrap(),
            std::thread::current().name().unwrap().as_bytes()
        );
        return;
    }
    // Only this isolated child changes its hook. Retain assertion diagnostics
    // in the open, drained stdout even though its real stderr is broken.
    std::panic::set_hook(Box::new(|info| {
        let _ = writeln!(io::stdout().lock(), "closed-stderr worker: {info}");
    }));
    assert_eq!(
        io::stderr().write_all(b"probe").unwrap_err().kind(),
        io::ErrorKind::BrokenPipe
    );
    struct Fixture {
        dropped: Arc<Mutex<Vec<(bool, bool)>>>,
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            // Catch inside Drop so a regression cannot deliberately cause an
            // abort/WER window while this test is already unwinding.
            let unwinding = std::thread::panicking();
            let result = std::panic::catch_unwind(|| bounded::block_on(async { 42 }));
            self.dropped
                .lock()
                .unwrap()
                .push((unwinding, matches!(result, Ok(42))));
        }
    }
    let dropped = Arc::new(Mutex::new(Vec::new()));
    let fixture = || Fixture {
        dropped: dropped.clone(),
    };
    let value = std::panic::catch_unwind(|| bounded::block_on(async { 17 }));
    drop(fixture());
    let failure = std::panic::catch_unwind(|| {
        let _fixture = fixture();
        bounded::block_on(async { panic!("T056 original future failure") })
    })
    .expect_err("future must retain its own failure");
    assert!(
        matches!(value, Ok(17)),
        "diagnostics changed the future value"
    );
    assert_eq!(
        failure.downcast_ref::<&str>(),
        Some(&"T056 original future failure")
    );
    assert_eq!(*dropped.lock().unwrap(), [(false, true), (true, true)]);
}

#[test]
fn stalled_worker_deadline_reports_wait_and_reaps_tree() {
    if bounded::supervise("rpc-tests") {
        return;
    }
    let directory = bounded::case_directory("rpc-tests");
    fs::write(directory.join("intentional-stall"), []).unwrap();
    let start = std::time::Instant::now();
    let error = std::panic::catch_unwind(|| {
        bounded::run_case_with_limit(
            "support::bounded_tests::stalled_worker",
            &directory,
            std::time::Duration::from_secs(5),
        );
    })
    .expect_err("a stalled worker must fail, even after successful tree reaping");
    let elapsed = start.elapsed();
    let message = error.downcast_ref::<String>().unwrap();
    assert!(message.contains("deadline exceeded"), "{message}");
    assert!(message.contains("limit=5s"), "{message}");
    assert!(message.contains("owned tree reaped"), "{message}");
    assert!(
        message.contains("waiting for T102 silent peer"),
        "{message}"
    );
    assert!(elapsed < std::time::Duration::from_secs(26), "{elapsed:?}");
    assert_eq!(fs::read(directory.join("stall-ready")).unwrap(), b"ready");
    // Each process holds an exclusive file handle across an endless wait.
    // Reading BOTH files after the Job reports empty proves those lifetime
    // handles were released, including the descendant's. No PID reuse/search.
    for file in ["worker-live", "descendant-live"] {
        let pid: u32 = fs::read_to_string(directory.join(file))
            .unwrap()
            .parse()
            .unwrap();
        assert_ne!(pid, 0);
    }
    eprintln!("T102 stalled RPC tree failed and reaped in {elapsed:?}");
    fs::remove_dir_all(directory).unwrap();
}

fn lifetime_file(path: &str) -> fs::File {
    use std::os::windows::fs::OpenOptionsExt;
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
// This fixture deliberately cannot join its child: the supervisor must reap
// both blocked processes through its owned Job, which the regression checks.
#[allow(clippy::zombie_processes)]
fn stalled_worker() {
    if !std::path::Path::new("intentional-stall").is_file() {
        return; // Fixture entry only; never hang the ordinary suite invocation.
    }
    if bounded::supervise("rpc-tests") {
        return;
    }
    use std::{
        io::BufRead,
        os::windows::process::CommandExt,
        process::{Command, Stdio},
    };
    let _live = lifetime_file("worker-live");
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "support::bounded_tests::stalled_descendant",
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
