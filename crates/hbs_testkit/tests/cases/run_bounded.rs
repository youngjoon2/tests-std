//! `run_bounded`: one program from a supervised worker, its tree ended before the call returns.
//!
//! The programs are this test executable, started for one of the gated tests at the end of this
//! file; those tests do nothing unless their marker argument is present.

use super::support::{
    LIMITS, PROGRAM_LIMITS, assert_holds, ended_process, lifetime_file, panic_message,
};
use hbs_testkit::{Limits, Role, peer, run_bounded, run_closed_stdout, scratch_dir, supervise};
use std::{
    ffi::OsString,
    fs,
    io::{self, BufRead, Write},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::Duration,
};

const PARKED_PROGRAM: &str = "hbs-testkit parked program";
const LEAVING_PROGRAM: &str = "hbs-testkit leaving program";
const PARKED_DESCENDANT: &str = "hbs-testkit parked descendant";
const DESCENDANT_READY: &str = "descendant holds its lifetime file";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn this_executable() -> PathBuf {
    std::env::current_exe().unwrap()
}

/// Arguments that make this executable run exactly `test`, gated by `marker`.
fn gated(test: &str, marker: &str) -> Vec<OsString> {
    ["--exact", test, "--nocapture", "--skip", marker]
        .map(OsString::from)
        .into()
}

fn has_marker(marker: &str) -> bool {
    std::env::args().any(|arg| arg == marker)
}

#[test]
fn outside_a_worker_it_refuses_to_start_anything() {
    // A program that does not exist: had the call gone on, starting it would have failed.
    let program = Path::new(env!("CARGO_MANIFEST_DIR")).join("no-such-program.exe");
    let message = panic_message(|| {
        run_bounded(&program, &[], Path::new("."), b"", PROGRAM_LIMITS);
    });
    assert_holds(
        &message,
        &["was called outside a supervised worker; call supervise first"],
    );
}

#[test]
fn a_program_that_would_need_a_search_or_a_shell_is_refused() {
    if supervise(
        "cases::run_bounded::a_program_that_would_need_a_search_or_a_shell_is_refused",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let folder = scratch_dir("refused");
    for program in [
        PathBuf::from("hbs-peer.exe"),
        folder.join("tool.cmd"),
        folder.join("tool.bat"),
        folder.join("tool"),
    ] {
        let message = panic_message(|| {
            run_bounded(&program, &[], &folder, b"", PROGRAM_LIMITS);
        });
        assert_holds(
            &message,
            &[
                "run_bounded takes the absolute path of a .exe file (no PATH search, no .cmd or .bat)",
            ],
        );
    }
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn it_feeds_stdin_and_returns_the_exit_code_and_the_output() {
    if supervise(
        "cases::run_bounded::it_feeds_stdin_and_returns_the_exit_code_and_the_output",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let folder = scratch_dir("fed");
    let program = folder.join("stand-in.exe");
    fs::copy(env!("CARGO_BIN_EXE_hbs-peer"), &program).unwrap();
    fs::write(
        peer::script_path(&program),
        "hbs-transcript 1 test\n> one\n< reply one\n< reply two\n> two\n< reply three\n! exit 7\n",
    )
    .unwrap();
    let bounded = run_bounded(&program, &[], &folder, b"a\nb\nc\n", PROGRAM_LIMITS);
    assert_eq!(bounded.exit_code, Some(7));
    assert_eq!(bounded.stdout, b"reply one\nreply two\nreply three\n");
    assert_eq!(bounded.stderr, b"");
    // The peer read two lines before its exit directive; they arrived through stdin.
    assert_eq!(fs::read(peer::journal_path(&program)).unwrap(), b"a\nb\n");
    // Its stderr is captured too.
    fs::remove_file(peer::journal_path(&program)).unwrap();
    fs::remove_file(peer::script_path(&program)).unwrap();
    let bounded = run_bounded(&program, &[], &folder, b"", PROGRAM_LIMITS);
    assert_eq!(bounded.exit_code, Some(i64::from(peer::EXIT_SETUP)));
    assert_eq!(bounded.stdout, b"");
    let stderr = String::from_utf8(bounded.stderr).unwrap();
    assert!(
        stderr.starts_with("replay peer: reading the script "),
        "{stderr}"
    );
    fs::remove_dir_all(folder).unwrap();
}

/// `run_closed_stdout`: the read end of stdout is gone before the program is given its input, so
/// its first write fails; stdin is still fed and stderr collected. The peer reads its line, its
/// reply cannot be written, and it ends with its I/O code and the cause on stderr. Catches a
/// stdout that is still read (the reply would arrive and the code be 7), one closed only after
/// the input (a race the peer could win), and stderr or stdin lost on the way.
#[test]
fn a_closed_stdout_fails_the_programs_first_write() {
    if supervise(
        "cases::run_bounded::a_closed_stdout_fails_the_programs_first_write",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let folder = scratch_dir("closed");
    let program = folder.join("stand-in.exe");
    fs::copy(env!("CARGO_BIN_EXE_hbs-peer"), &program).unwrap();
    fs::write(
        peer::script_path(&program),
        "hbs-transcript 1 test\n> one\n< reply one\n! exit 7\n",
    )
    .unwrap();
    let bounded = run_closed_stdout(&program, &[], &folder, b"a\n", PROGRAM_LIMITS);
    assert_eq!(bounded.exit_code, Some(i64::from(peer::EXIT_IO)));
    assert_eq!(bounded.stdout, b"");
    assert!(!bounded.stderr.is_empty());
    // The line reached the peer through stdin before its reply failed.
    assert_eq!(fs::read(peer::journal_path(&program)).unwrap(), b"a\n");
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn input_the_program_does_not_read_is_not_an_error() {
    if supervise(
        "cases::run_bounded::input_the_program_does_not_read_is_not_an_error",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let folder = scratch_dir("unread");
    let program = folder.join("stand-in.exe");
    fs::copy(env!("CARGO_BIN_EXE_hbs-peer"), &program).unwrap();
    // The directive applies at start: the peer exits without reading anything.
    fs::write(
        peer::script_path(&program),
        "hbs-transcript 1 test\n! exit 0\n",
    )
    .unwrap();
    // Far more than a pipe holds, so the writer is still writing when the peer exits.
    let input = b"unread line\n".repeat(200_000);
    let bounded = run_bounded(&program, &[], &folder, &input, PROGRAM_LIMITS);
    assert_eq!(bounded.exit_code, Some(0));
    assert_eq!(fs::read(peer::journal_path(&program)).unwrap(), b"");
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn processes_the_program_leaves_running_are_ended_before_it_returns() {
    if supervise(
        "cases::run_bounded::processes_the_program_leaves_running_are_ended_before_it_returns",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let folder = scratch_dir("leaving");
    let bounded = run_bounded(
        &this_executable(),
        &gated("cases::run_bounded::leaving_program", LEAVING_PROGRAM),
        &folder,
        b"",
        PROGRAM_LIMITS,
    );
    // The descendant shares the program's stderr; the call could return only after it ended.
    let stderr = String::from_utf8_lossy(&bounded.stderr);
    assert!(
        stderr.contains("the leaving program exits while its descendant runs"),
        "{stderr}"
    );
    // process::exit(-2): Windows reports the code as the unsigned 32-bit value 0xFFFF_FFFE.
    assert_eq!(bounded.exit_code, Some(0xFFFF_FFFE));
    ended_process(&folder.join("descendant-live"));
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn the_case_limit_ends_the_program_and_its_descendants_before_it_panics() {
    if supervise(
        "cases::run_bounded::the_case_limit_ends_the_program_and_its_descendants_before_it_panics",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let folder = scratch_dir("parked");
    let program = this_executable();
    let limits = Limits {
        case: Duration::from_secs(10),
        reap: Duration::from_secs(30),
    };
    let message = panic_message(|| {
        run_bounded(
            &program,
            &gated("cases::run_bounded::parked_program", PARKED_PROGRAM),
            &folder,
            b"",
            limits,
        );
    });
    assert_holds(
        &message,
        &[
            "the case limit passed before the program exited",
            "within the case limit 10s",
            "case: the program was still running at the case limit",
            "reap: the program's tree was reaped",
            "the parked program waits for an answer that never comes",
        ],
    );
    ended_process(&folder.join("program-live"));
    ended_process(&folder.join("descendant-live"));
    fs::remove_dir_all(folder).unwrap();
}

/// Starts the parked descendant with stderr inherited and waits until it holds its file.
fn start_descendant() -> Child {
    let mut child = Command::new(this_executable())
        .args(gated(
            "cases::run_bounded::parked_descendant",
            PARKED_DESCENDANT,
        ))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .unwrap();
    let ready = io::BufReader::new(child.stdout.take().unwrap())
        .lines()
        .any(|line| line.unwrap().ends_with(DESCENDANT_READY));
    assert!(ready, "the descendant must hold its file first");
    child
}

#[test]
#[allow(
    clippy::zombie_processes,
    reason = "the descendant must stay alive; run_bounded under test reaps it"
)]
fn parked_program() {
    if !has_marker(PARKED_PROGRAM) {
        return;
    }
    let _live = lifetime_file(Path::new("program-live"));
    let _descendant = start_descendant();
    eprintln!("the parked program waits for an answer that never comes");
    loop {
        std::thread::park();
    }
}

#[test]
fn leaving_program() {
    if !has_marker(LEAVING_PROGRAM) {
        return;
    }
    let descendant = start_descendant();
    // Closing the handle neither waits for the descendant nor ends it.
    drop(descendant);
    eprintln!("the leaving program exits while its descendant runs");
    std::process::exit(-2);
}

#[test]
fn parked_descendant() {
    if !has_marker(PARKED_DESCENDANT) {
        return;
    }
    let _live = lifetime_file(Path::new("descendant-live"));
    println!("{DESCENDANT_READY}");
    io::stdout().flush().unwrap();
    loop {
        std::thread::park();
    }
}
