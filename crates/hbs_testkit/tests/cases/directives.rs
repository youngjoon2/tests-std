//! The stage 3 directives of the replay peer (contract 47 widening, `hbs_testkit.md` section 12):
//! their spellings, and the answer a script that uses one gets until the fault-device package
//! (S3-F1) carries them out. Each script below is written in the widened grammar, the directive
//! in its own place (head, request or end); the peer refuses it as a script error naming the
//! directive's line, before it reads or answers anything.

use super::support::{LIMITS, PROGRAM_LIMITS};
use hbs_testkit::{Role, peer, run_bounded, scratch_dir, supervise};
use std::{ffi::OsString, fs, path::PathBuf};

/// Input whose every line a widened peer would treat differently from a stage 1 peer: a line
/// with the head prefix used below, then two requests.
const INPUT: &[u8] = b"ping 1\nr1\nr2\n";

/// The answer of the stage 1 grammar to a `!` line it does not know.
const UNKNOWN_LINE: &str = "not a `> ` or `< ` line, `! exit <code>` or `! hold`";

#[test]
fn the_stage_3_directive_spellings_are_the_contract_s() {
    let spellings = [
        (peer::DIRECTIVE_STALL, "! stall"),
        (peer::DIRECTIVE_LINGER, "! linger"),
        (peer::DIRECTIVE_LATE, "! late"),
        (peer::DIRECTIVE_CUT, "! cut"),
        (peer::DIRECTIVE_ASIDE, "! aside"),
        (peer::DIRECTIVE_GRIP_FILE, "! grip file"),
        (peer::DIRECTIVE_GRIP_PORT, "! grip port"),
    ];
    for (constant, written) in spellings {
        assert_eq!(constant, written);
    }
    // Together with the two stage 1 directives no spelling starts another, so the words before
    // an operand name one directive.
    let mut all: Vec<&str> = spellings.iter().map(|(constant, _)| *constant).collect();
    all.extend(["! exit", "! hold"]);
    for (index, one) in all.iter().enumerate() {
        for other in &all[index + 1..] {
            assert!(
                !one.starts_with(other) && !other.starts_with(one),
                "{one:?} and {other:?}"
            );
        }
    }
}

/// Places the peer as `stand-in.exe` in a new scratch folder with `script` beside it, starts it
/// with one argument and [`INPUT`], and checks the stage answer: a setup failure that names
/// `line` of the script, nothing on stdout, and a journal that holds the argument line only (no
/// byte of stdin was read). Returns the folder.
fn refused_on_line(prefix: &str, script: &str, line: usize) -> PathBuf {
    let folder = scratch_dir(prefix);
    let program = folder.join("stand-in.exe");
    fs::copy(env!("CARGO_BIN_EXE_hbs-peer"), &program).unwrap();
    fs::write(peer::script_path(&program), script).unwrap();
    let bounded = run_bounded(
        &program,
        &[OsString::from("--one")],
        &folder,
        INPUT,
        PROGRAM_LIMITS,
    );
    let stderr = String::from_utf8(bounded.stderr).unwrap();
    assert_eq!(
        bounded.exit_code,
        Some(i64::from(peer::EXIT_SETUP)),
        "{stderr}"
    );
    assert_eq!(bounded.stdout, b"", "{stderr}");
    let expected = format!("stand-in.exe.script: line {line}: {UNKNOWN_LINE}\n");
    assert!(
        stderr.starts_with("replay peer: script ") && stderr.ends_with(&expected),
        "missing {expected:?} in {stderr:?}"
    );
    assert_eq!(
        fs::read(peer::journal_path(&program)).unwrap(),
        b"# arg --one\n"
    );
    folder
}

#[test]
fn a_stall_end_directive_is_a_script_error_on_its_line() {
    if supervise(
        "cases::directives::a_stall_end_directive_is_a_script_error_on_its_line",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let script = format!(
        "hbs-transcript 1 stage 3\n> r1\n< a1\n{}\n",
        peer::DIRECTIVE_STALL
    );
    let folder = refused_on_line("stall", &script, 4);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_linger_end_directive_is_a_script_error_on_its_line() {
    if supervise(
        "cases::directives::a_linger_end_directive_is_a_script_error_on_its_line",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let script = format!(
        "hbs-transcript 1 stage 3\n> r1\n< a1\n{}\n",
        peer::DIRECTIVE_LINGER
    );
    let folder = refused_on_line("linger", &script, 4);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_late_request_directive_is_a_script_error_on_its_line() {
    if supervise(
        "cases::directives::a_late_request_directive_is_a_script_error_on_its_line",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let script = format!(
        "hbs-transcript 1 stage 3\n> r1\n< a1\n{}\n> r2\n< a2\n",
        peer::DIRECTIVE_LATE
    );
    let folder = refused_on_line("late", &script, 4);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_cut_end_directive_is_a_script_error_on_its_line() {
    if supervise(
        "cases::directives::a_cut_end_directive_is_a_script_error_on_its_line",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    // The last reply line is the one a widened peer writes without its LF.
    let script = format!(
        "hbs-transcript 1 stage 3\n> r1\n< a1\n< half a li\n{} 3\n",
        peer::DIRECTIVE_CUT
    );
    let folder = refused_on_line("cut", &script, 5);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn an_aside_head_directive_is_a_script_error_on_its_line() {
    if supervise(
        "cases::directives::an_aside_head_directive_is_a_script_error_on_its_line",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let script = format!(
        "hbs-transcript 1 stage 3\n{} ping \n> r1\n< a1\n> r2\n< a2\n",
        peer::DIRECTIVE_ASIDE
    );
    let folder = refused_on_line("aside", &script, 2);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_grip_file_head_directive_is_a_script_error_on_its_line() {
    if supervise(
        "cases::directives::a_grip_file_head_directive_is_a_script_error_on_its_line",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    // The orphan that holds a port: grip a file, answer, then ignore the end of stdin.
    let script = format!(
        "hbs-transcript 1 stage 3\n{} held.port\n> r1\n< a1\n{}\n",
        peer::DIRECTIVE_GRIP_FILE,
        peer::DIRECTIVE_LINGER
    );
    let folder = refused_on_line("grip-file", &script, 2);
    // Nothing was gripped: the file was never created.
    assert!(!folder.join("held.port").exists());
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_grip_port_head_directive_is_a_script_error_on_its_line() {
    if supervise(
        "cases::directives::a_grip_port_head_directive_is_a_script_error_on_its_line",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    // The journal holds no port line (checked by the helper): nothing was bound.
    let script = format!(
        "hbs-transcript 1 stage 3\n{}\n> r1\n< a1\n{}\n",
        peer::DIRECTIVE_GRIP_PORT,
        peer::DIRECTIVE_LINGER
    );
    let folder = refused_on_line("grip-port", &script, 2);
    fs::remove_dir_all(folder).unwrap();
}
