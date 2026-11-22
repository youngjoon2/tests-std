//! No job this crate makes allows breakaway (contract 47 widening, `hbs_testkit.md` section 12):
//! a start that asks Windows to leave the job is refused, so nothing a supervised test starts,
//! the children of `hbs_rpc`'s `SafeOnEof` policy included, outlives the test.
//!
//! The start that asks to leave runs this test executable for no test at all: had it left the
//! job, it would end at once by itself, and the helper waits for it.

use super::support::{LIMITS, PROGRAM_LIMITS};
use hbs_testkit::{Role, run_bounded, scratch_dir, supervise};
use std::{
    ffi::OsString,
    fs, io,
    os::windows::process::CommandExt,
    process::{Command, Stdio},
};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// `CREATE_BREAKAWAY_FROM_JOB`: the child is not associated with the jobs of its creator, which
/// Windows allows only when the job sets a breakaway limit.
const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
/// `ERROR_ACCESS_DENIED`, the answer to a breakaway start from a job without a breakaway limit.
const ERROR_ACCESS_DENIED: i32 = 5;
const BREAKAWAY_PROGRAM: &str = "hbs-testkit breakaway program";

/// Starts this executable for a test name no test has, asking to leave every job of this
/// process. `Ok` means the child left the job (it is waited for); `Err` is the refusal.
fn start_outside_the_job() -> io::Result<()> {
    let started = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "hbs-testkit no test has this name"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW | CREATE_BREAKAWAY_FROM_JOB)
        .spawn();
    let mut child = started?;
    child.wait().unwrap();
    Ok(())
}

#[test]
fn a_worker_cannot_start_a_process_outside_the_supervisor_s_job() {
    if supervise(
        "cases::breakaway::a_worker_cannot_start_a_process_outside_the_supervisor_s_job",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    match start_outside_the_job() {
        Ok(()) => panic!("a start left the supervisor's job"),
        Err(error) => assert_eq!(error.raw_os_error(), Some(ERROR_ACCESS_DENIED), "{error}"),
    }
}

#[test]
fn a_program_run_bounded_starts_cannot_start_a_process_outside_its_job() {
    if supervise(
        "cases::breakaway::a_program_run_bounded_starts_cannot_start_a_process_outside_its_job",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let folder = scratch_dir("breakaway");
    // The program stands in its own job inside the worker's: the job of `run_bounded` refuses.
    let args: Vec<OsString> = [
        "--exact",
        "cases::breakaway::breakaway_program",
        "--nocapture",
        "--skip",
        BREAKAWAY_PROGRAM,
    ]
    .map(OsString::from)
    .into();
    let bounded = run_bounded(
        &std::env::current_exe().unwrap(),
        &args,
        &folder,
        b"",
        PROGRAM_LIMITS,
    );
    let stdout = String::from_utf8_lossy(&bounded.stdout);
    assert_eq!(bounded.exit_code, Some(0), "{stdout}");
    assert!(
        stdout.contains(&format!(
            "breakaway refused with os error {ERROR_ACCESS_DENIED}\n"
        )),
        "{stdout}"
    );
    fs::remove_dir_all(folder).unwrap();
}

/// Gated: run by the test above inside `run_bounded`; does nothing without its marker.
#[test]
fn breakaway_program() {
    if !std::env::args().any(|arg| arg == BREAKAWAY_PROGRAM) {
        return;
    }
    match start_outside_the_job() {
        Ok(()) => println!("breakaway allowed"),
        Err(error) => match error.raw_os_error() {
            Some(code) => println!("breakaway refused with os error {code}"),
            None => println!("breakaway refused without an os error: {error}"),
        },
    }
}
