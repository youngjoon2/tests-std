//! The program as a process: its input written whole and closed, its answers and its exit code
//! read once it has ended. The expected bytes are the hand transcripts of `fixtures/s11/calc/`:
//! `calc.transcript` (the contract's) and `program.transcript` (written by hand for this
//! package from `hbs_wire.md` "P2-C" and `hbs_catalog.md` "계산 코드 명령 팩 `calc`").

use std::path::Path;
use std::time::Duration;

use hbs_testkit::{Bounded, Limits, Role, run_bounded, supervise};

const CALC: &str = include_str!("../../../../fixtures/s11/calc/calc.transcript");
const PROGRAM: &str = include_str!("../../../../fixtures/s11/calc/program.transcript");

/// Test constants: they bound a broken case only; nothing asserts on time.
const LIMITS: Limits = Limits {
    case: Duration::from_secs(60),
    reap: Duration::from_secs(10),
};

/// The pack digest the host greets with in these cases (any 64 hexadecimal digits: the program
/// echoes it and reads no file of its pack).
const HASH: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// The lines of a hand transcript after its format line that start with `prefix` (`> ` the
/// requests, `< ` the answers), with the digest of these cases in place of `@HASH@`.
fn lines(transcript: &str, prefix: &str) -> Vec<String> {
    let mut lines = transcript.lines();
    assert!(lines.next().unwrap().starts_with("hbs-transcript 1 "));
    lines
        .filter_map(|line| line.strip_prefix(prefix))
        .map(|line| line.replace("@HASH@", HASH))
        .collect()
}

/// Runs the program with `requests` as its whole input, then closes it.
fn run(requests: &[String]) -> Bounded {
    let input: String = requests.iter().map(|line| format!("{line}\n")).collect();
    let cwd = std::env::current_dir().unwrap();
    run_bounded(
        Path::new(env!("CARGO_BIN_EXE_hbs-cmd-calc")),
        &[],
        &cwd,
        input.as_bytes(),
        LIMITS,
    )
}

/// The answers the program wrote, one per line, the versions masked as the transcripts mask
/// them.
fn answers(ran: &Bounded) -> Vec<String> {
    String::from_utf8(ran.stdout.clone())
        .unwrap()
        .lines()
        .map(|line| hbs_wire::device::mask_transcript_line(line).unwrap())
        .collect()
}

/// Acceptance 3, the transcript: the greeting, the computed difference (`0.1 V`, origin
/// `computed`, no time) and the ratio by zero (`failed`, `division_by_zero`) are answered as the
/// hand transcript writes them, byte for byte; the program then ends with 0 and says nothing on
/// stderr. Catches: a result with a device time or another origin, `0.10` for `0.1`, a failure
/// answered as an error or as a zero, an answer out of order.
#[test]
fn the_hand_transcript_is_answered_byte_for_byte() {
    if supervise(
        "process::the_hand_transcript_is_answered_byte_for_byte",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let ran = run(&lines(CALC, "> "));
    assert_eq!(ran.exit_code, Some(0), "{ran:?}");
    assert_eq!(answers(&ran), lines(CALC, "< "));
    assert_eq!(String::from_utf8_lossy(&ran.stderr), "");
}

/// Acceptance 4: the end of stdin ends the program by itself with exit code 0, with nothing
/// written when nothing was asked, and after the answer to what was asked. Catches: a program
/// that waits for a `shutdown` (the case limit would end it, and the test fail), an exit code
/// other than 0 at the end of its input, an answer lost at the end.
#[test]
fn the_end_of_stdin_ends_the_program_with_zero() {
    if supervise(
        "process::the_end_of_stdin_ends_the_program_with_zero",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let silent = run(&[]);
    assert_eq!(silent.exit_code, Some(0), "{silent:?}");
    assert!(silent.stdout.is_empty(), "{silent:?}");
    let greeted = run(&lines(CALC, "> ")[..1]);
    assert_eq!(greeted.exit_code, Some(0), "{greeted:?}");
    assert_eq!(answers(&greeted), lines(CALC, "< ")[..1]);
}

/// Acceptance 2 through the wire, and the refusals: on one connection a run before `initialize`
/// is refused; overflow, division by zero, no capture and an invalid pattern each come back as
/// `failed` with its own `detail` word and no output; a computation after them is done; a method
/// of no command program, a command not of the pack, an argument of another dimension and a
/// second `initialize` get error answers that say why. Every request has its answer, in order,
/// and the program ends with 0. Catches: a zero or an empty text in place of a failed value, one
/// word for two reasons, a refused request answered as a result (a made-up value) or not at all
/// (the host would wait), the connection ended by a failure or a refusal.
#[test]
fn each_failure_has_its_word_and_each_refusal_its_reason() {
    if supervise(
        "process::each_failure_has_its_word_and_each_refusal_its_reason",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let ran = run(&lines(PROGRAM, "> "));
    assert_eq!(ran.exit_code, Some(0), "{ran:?}");
    assert_eq!(answers(&ran), lines(PROGRAM, "< "));
    assert_eq!(String::from_utf8_lossy(&ran.stderr), "");
}
