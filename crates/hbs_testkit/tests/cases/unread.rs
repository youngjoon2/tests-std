//! `start_unread_stdout` (package LOAD): a program whose stdout stays unread while its input goes
//! in pieces and its stderr is read line by line.
//!
//! The talking and the filling programs are this test executable, started for the gated tests at
//! the end of this file; they do nothing unless their marker argument is present.

use super::support::{LIMITS, PROGRAM_LIMITS, panic_message};
use hbs_testkit::{Limits, Role, peer, scratch_dir, start_unread_stdout, supervise};
use std::{
    ffi::OsString,
    fs,
    io::{self, BufRead, Write},
    path::{Path, PathBuf},
    time::Duration,
};

const TALKING_PROGRAM: &str = "hbs-testkit talking program";
const FILLING_PROGRAM: &str = "hbs-testkit filling program";
/// What the talking program writes to its stdout before it reads its input.
const TALKING_STDOUT: &str = "the talking program's stdout line\n";
/// What the filling program writes to its stdout in one write: far more than a pipe holds.
const FILLING_BYTES: usize = 2 * 1024 * 1024;

fn this_executable() -> PathBuf {
    std::env::current_exe().unwrap()
}

/// Arguments that make this executable run exactly `test`, gated by `marker`.
fn gated(test: &str, marker: &str) -> Vec<OsString> {
    ["--exact", test, "--nocapture", "--skip", marker]
        .map(OsString::from)
        .into()
}

#[test]
fn outside_a_worker_it_refuses_to_start_anything() {
    let message = panic_message(|| {
        start_unread_stdout(Path::new("absent.exe"), &[], Path::new("."), PROGRAM_LIMITS);
    });
    assert!(
        message.contains("start_unread_stdout(absent.exe) was called outside a supervised worker"),
        "{message}"
    );
}

/// Each line the talking program says on its stderr answers one line of its input; the test
/// writes the next input only after that line, as the engine's tests pace their control input.
///
/// Catches: input that does not reach the program in pieces and in order, stderr lines that are
/// not given one by one before the program ends (or not at all), the end of stderr not given as
/// `None`, bytes after the last LF given as a line, stderr lines missing from `finish` once they
/// were given, the program's own exit code lost, and its stdout not given back after its exit.
#[test]
fn stderr_lines_pace_the_input_and_finish_returns_every_byte_and_the_code() {
    if supervise(
        "cases::unread::stderr_lines_pace_the_input_and_finish_returns_every_byte_and_the_code",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let folder = scratch_dir("unread");
    let mut program = start_unread_stdout(
        &this_executable(),
        &gated("cases::unread::talking_program", TALKING_PROGRAM),
        &folder,
        PROGRAM_LIMITS,
    );
    program.write(b"one\n");
    assert_eq!(program.stderr_line().as_deref(), Some(&b"got one\n"[..]));
    program.write(b"two\n");
    program.write(b"three\n");
    assert_eq!(program.stderr_line().as_deref(), Some(&b"got two\n"[..]));
    assert_eq!(program.stderr_line().as_deref(), Some(&b"got three\n"[..]));
    program.write(b"exit 5\n");
    assert_eq!(program.stderr_line(), None);
    let ended = program.finish();
    assert_eq!(ended.exit_code, Some(5));
    assert_eq!(
        String::from_utf8_lossy(&ended.stderr),
        "got one\ngot two\ngot three\nbye"
    );
    let stdout = String::from_utf8_lossy(&ended.stdout);
    assert!(stdout.contains(TALKING_STDOUT), "{stdout}");
    fs::remove_dir_all(folder).unwrap();
}

/// The filling program says it starts on stderr, then writes more than a pipe holds to its stdout
/// in one write, and exits once that write is done. Unread, its stdout never takes it all: the
/// program does not exit, and the case limit ends the wait for its exit, its tree reaped first.
///
/// Catches a stdout that is read while the program runs (the write ends, the program exits by
/// itself and `finish` returns), and stderr that is not read while the stdout is blocked.
#[test]
fn a_program_whose_stdout_is_full_does_not_end_its_write_while_it_runs() {
    if supervise(
        "cases::unread::a_program_whose_stdout_is_full_does_not_end_its_write_while_it_runs",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let folder = scratch_dir("unread-full");
    let mut program = start_unread_stdout(
        &this_executable(),
        &gated("cases::unread::filling_program", FILLING_PROGRAM),
        &folder,
        Limits {
            case: Duration::from_secs(5),
            reap: PROGRAM_LIMITS.reap,
        },
    );
    assert_eq!(program.stderr_line().as_deref(), Some(&b"filling\n"[..]));
    let message = panic_message(|| {
        program.finish();
    });
    assert!(
        message.contains("the case limit passed before the program exited"),
        "{message}"
    );
    assert!(!message.contains("filled"), "{message}");
    fs::remove_dir_all(folder).unwrap();
}

/// A wait for a stderr line and a wait for the exit end at the case limit, the tree reaped first:
/// the replay peer holds a file and never writes to stderr or exits by itself.
#[test]
fn the_case_limit_ends_a_stderr_wait_and_an_exit_wait_after_reaping_the_tree() {
    if supervise(
        "cases::unread::the_case_limit_ends_a_stderr_wait_and_an_exit_wait_after_reaping_the_tree",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let limits = Limits {
        case: Duration::ZERO,
        reap: PROGRAM_LIMITS.reap,
    };
    for wait in ["stderr", "exit"] {
        let folder = scratch_dir("unread-limit");
        let program = folder.join("stand-in.exe");
        fs::copy(env!("CARGO_BIN_EXE_hbs-peer"), &program).unwrap();
        fs::write(
            peer::script_path(&program),
            "hbs-transcript 1\n! grip file held.port\n> r1\n< a1\n! hold\n",
        )
        .unwrap();
        let mut started = start_unread_stdout(&program, &[], &folder, limits);
        let message = panic_message(|| {
            if wait == "stderr" {
                started.stderr_line();
            } else {
                started.finish();
            }
        });
        assert!(message.starts_with("start_unread_stdout("), "{message}");
        assert!(
            message.contains(if wait == "stderr" {
                "the case limit passed before the next stderr line"
            } else {
                "the case limit passed before the program exited"
            }),
            "{message}"
        );
        // The peer held this file while it ran; the tree was reaped before the panic.
        if folder.join("held.port").exists() {
            fs::File::open(folder.join("held.port")).unwrap();
        }
        fs::remove_dir_all(folder).unwrap();
    }
}

/// Writes its stdout line, then says each line of its input on stderr until `exit <code>`, which
/// it ends with `bye` and no LF.
#[test]
fn talking_program() {
    if !std::env::args().any(|arg| arg == TALKING_PROGRAM) {
        return;
    }
    let mut stdout = io::stdout().lock();
    stdout.write_all(TALKING_STDOUT.as_bytes()).unwrap();
    stdout.flush().unwrap();
    drop(stdout);
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        if let Some(code) = line.strip_prefix("exit ") {
            let mut stderr = io::stderr().lock();
            stderr.write_all(b"bye").unwrap();
            stderr.flush().unwrap();
            std::process::exit(code.parse().unwrap());
        }
        eprintln!("got {line}");
    }
}

/// Says `filling` on stderr, writes [`FILLING_BYTES`] to its stdout in one write, says `filled`
/// and exits with 0.
#[test]
fn filling_program() {
    if !std::env::args().any(|arg| arg == FILLING_PROGRAM) {
        return;
    }
    eprintln!("filling");
    let mut stdout = io::stdout().lock();
    stdout.write_all(&vec![b'o'; FILLING_BYTES]).unwrap();
    stdout.flush().unwrap();
    eprintln!("filled");
    std::process::exit(0);
}
