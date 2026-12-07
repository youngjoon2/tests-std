//! The replay peer `hbs-peer.exe` as a real process, placed under another name in a scratch
//! layout, the way a test places it in place of the program it stands in for.

use super::support::{LIMITS, PROGRAM_LIMITS};
use hbs_testkit::{Bounded, Role, peer, run_bounded, scratch_dir, supervise};
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};

/// A scratch layout with the peer copied in as `stand-in.exe`.
struct Layout {
    folder: PathBuf,
    program: PathBuf,
}

impl Layout {
    fn new() -> Layout {
        let folder = scratch_dir("peer");
        let program = folder.join("stand-in.exe");
        fs::copy(env!("CARGO_BIN_EXE_hbs-peer"), &program).unwrap();
        Layout { folder, program }
    }

    fn script(&self, script: &[u8]) {
        fs::write(peer::script_path(&self.program), script).unwrap();
    }

    fn run(&self, args: &[&str], stdin: &[u8]) -> Bounded {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        run_bounded(&self.program, &args, &self.folder, stdin, PROGRAM_LIMITS)
    }

    fn journal(&self) -> Vec<u8> {
        fs::read(peer::journal_path(&self.program)).unwrap()
    }

    /// Clears the files of one run, so the next run starts from a fresh journal.
    fn reset(&self) {
        for path in [
            peer::script_path(&self.program),
            peer::journal_path(&self.program),
        ] {
            if path.exists() {
                fs::remove_file(path).unwrap();
            }
        }
    }

    fn remove(self) {
        fs::remove_dir_all(self.folder).unwrap();
    }
}

fn exit(code: u8) -> Option<i64> {
    Some(i64::from(code))
}

#[test]
fn file_names_are_the_program_file_name_with_a_suffix() {
    let program = Path::new("layout").join("hbs-sim.exe");
    assert_eq!(
        peer::script_path(&program),
        Path::new("layout").join("hbs-sim.exe.script")
    );
    assert_eq!(
        peer::journal_path(&program),
        Path::new("layout").join("hbs-sim.exe.journal")
    );
}

#[test]
fn it_replays_a_script_and_journals_what_it_got() {
    if supervise(
        "cases::peer::it_replays_a_script_and_journals_what_it_got",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::new();
    layout.script(
        b"hbs-transcript 1 bundle A\n> first request\n< first reply\n> second request\n< second reply\n< third reply\n",
    );
    // The received lines differ from the script's request lines: the peer does not compare.
    let bounded = layout.run(
        &[
            "--input",
            "two words",
            "\u{d55c}\u{ae00}",
            "a\"b",
            "ends in \\",
            "\\\\\"",
            "",
        ],
        b"not the first request\nnot the second request\n",
    );
    assert_eq!(bounded.exit_code, Some(0));
    assert_eq!(bounded.stdout, b"first reply\nsecond reply\nthird reply\n");
    assert_eq!(bounded.stderr, b"");
    assert_eq!(
        layout.journal(),
        concat!(
            "# arg --input\n# arg two words\n# arg \u{d55c}\u{ae00}\n# arg a\"b\n",
            "# arg ends in \\\n# arg \\\\\"\n# arg \n",
            "not the first request\nnot the second request\n"
        )
        .as_bytes()
    );
    layout.remove();
}

#[test]
fn reply_and_request_lines_are_raw_bytes() {
    if supervise("cases::peer::reply_and_request_lines_are_raw_bytes", LIMITS) == Role::Supervisor {
        return;
    }
    let layout = Layout::new();
    // A reply with bytes that are not UTF-8 and a CR before the LF; a request line that is empty.
    layout.script(b"hbs-transcript 1\n> \n< \xff\xfe raw\r\n< \n");
    let bounded = layout.run(&[], b"\xc3\x28 also not UTF-8\r\n");
    assert_eq!(bounded.exit_code, Some(0));
    assert_eq!(bounded.stdout, b"\xff\xfe raw\r\n\n");
    assert_eq!(layout.journal(), b"\xc3\x28 also not UTF-8\r\n");
    layout.remove();
}

#[test]
fn exit_after_a_request_ends_the_process_without_answering_it() {
    if supervise(
        "cases::peer::exit_after_a_request_ends_the_process_without_answering_it",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::new();
    layout.script(b"hbs-transcript 1 bundle A\n> r1\n< a1\n> r2\n! exit 3\n");
    let bounded = layout.run(&[], b"x\ny\nz\n");
    assert_eq!(bounded.exit_code, Some(3));
    assert_eq!(bounded.stdout, b"a1\n");
    // The second request was read and journaled, never answered; the third was not read.
    assert_eq!(layout.journal(), b"x\ny\n");
    layout.remove();
}

#[test]
fn a_directive_before_any_request_applies_at_start() {
    if supervise(
        "cases::peer::a_directive_before_any_request_applies_at_start",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::new();
    layout.script(b"hbs-transcript 1 bundle A\n! exit 4\n");
    let bounded = layout.run(&["one"], b"x\n");
    assert_eq!(bounded.exit_code, Some(4));
    assert_eq!(bounded.stdout, b"");
    assert_eq!(layout.journal(), b"# arg one\n");
    layout.reset();
    layout.script(b"hbs-transcript 1 bundle A\n! hold\n");
    let bounded = layout.run(&[], b"x\ny\n");
    assert_eq!(bounded.exit_code, Some(0));
    assert_eq!(bounded.stdout, b"");
    assert_eq!(layout.journal(), b"x\ny\n");
    layout.remove();
}

#[test]
fn hold_stops_answering_and_keeps_reading_until_end_of_input() {
    if supervise(
        "cases::peer::hold_stops_answering_and_keeps_reading_until_end_of_input",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::new();
    layout.script(b"hbs-transcript 1 bundle A\n> r1\n< a1\n! hold\n");
    let bounded = layout.run(&[], b"x\ny\nz\n");
    assert_eq!(bounded.exit_code, Some(0));
    assert_eq!(bounded.stdout, b"a1\n");
    assert_eq!(layout.journal(), b"x\ny\nz\n");
    layout.remove();
}

#[test]
fn a_request_beyond_the_script_ends_it_with_a_fixed_code() {
    if supervise(
        "cases::peer::a_request_beyond_the_script_ends_it_with_a_fixed_code",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::new();
    layout.script(b"hbs-transcript 1 bundle A\n> r1\n< a1\n");
    let bounded = layout.run(&[], b"x\ny\nz\n");
    assert_eq!(bounded.exit_code, exit(peer::EXIT_BEYOND_SCRIPT));
    assert_eq!(bounded.stdout, b"a1\n");
    assert_eq!(
        bounded.stderr,
        b"replay peer: request 2 goes beyond the script's 1 request lines\n"
    );
    assert_eq!(layout.journal(), b"x\ny\n");
    layout.remove();
}

#[test]
fn end_of_input_ends_it_with_zero_and_a_last_line_without_lf_is_not_answered() {
    if supervise(
        "cases::peer::end_of_input_ends_it_with_zero_and_a_last_line_without_lf_is_not_answered",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::new();
    layout.script(b"hbs-transcript 1 bundle A\n> r1\n< a1\n> r2\n< a2\n> r3\n< a3\n");
    let bounded = layout.run(&[], b"x\ny");
    assert_eq!(bounded.exit_code, Some(0));
    assert_eq!(bounded.stdout, b"a1\n");
    assert_eq!(layout.journal(), b"x\ny");
    layout.reset();
    layout.script(b"hbs-transcript 1 bundle A\n> r1\n< a1\n> r2\n< a2\n");
    let bounded = layout.run(&[], b"");
    assert_eq!(bounded.exit_code, Some(0));
    assert_eq!(bounded.stdout, b"");
    assert_eq!(layout.journal(), b"");
    layout.remove();
}

#[test]
fn setup_failures_end_it_before_it_answers_anything() {
    if supervise(
        "cases::peer::setup_failures_end_it_before_it_answers_anything",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::new();

    // No script: the journal still shows how it was started.
    let bounded = layout.run(&["a"], b"x\n");
    assert_eq!(bounded.exit_code, exit(peer::EXIT_SETUP));
    assert_eq!(bounded.stdout, b"");
    let stderr = String::from_utf8(bounded.stderr).unwrap();
    assert!(
        stderr.starts_with("replay peer: reading the script ")
            && stderr.contains("stand-in.exe.script failed: "),
        "{stderr}"
    );
    assert_eq!(layout.journal(), b"# arg a\n");

    // An existing journal is neither overwritten nor appended to.
    fs::write(peer::journal_path(&layout.program), b"earlier run").unwrap();
    layout.script(b"hbs-transcript 1 bundle A\n> r1\n< a1\n");
    let bounded = layout.run(&[], b"x\n");
    assert_eq!(bounded.exit_code, exit(peer::EXIT_SETUP));
    assert_eq!(bounded.stdout, b"");
    let stderr = String::from_utf8(bounded.stderr).unwrap();
    assert!(stderr.contains("creating the journal "), "{stderr}");
    assert_eq!(layout.journal(), b"earlier run");

    // An argument the journal cannot hold on one line.
    layout.reset();
    layout.script(b"hbs-transcript 1 bundle A\n> r1\n< a1\n");
    let bounded = layout.run(&["fine", "two\nlines"], b"x\n");
    assert_eq!(bounded.exit_code, exit(peer::EXIT_SETUP));
    assert_eq!(bounded.stdout, b"");
    assert_eq!(
        bounded.stderr,
        b"replay peer: argument 2 holds a line break, which a journal line cannot hold\n"
    );
    layout.remove();
}

#[test]
fn a_malformed_script_is_refused_with_its_line_number() {
    if supervise(
        "cases::peer::a_malformed_script_is_refused_with_its_line_number",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::new();
    let cases: [(&[u8], &str); 10] = [
        (b"", "line 1: the format line must be `hbs-transcript 1`"),
        (b"hbs-transcript 2 bundle A\n", "line 1: the format line"),
        (b"hbs-transcript 10\n", "line 1: the format line"),
        (b"> r1\n< a1\n", "line 1: the format line"),
        (
            b"hbs-transcript 1\n< a0\n> r1\n",
            "line 2: a reply line before the first request line",
        ),
        (
            b"hbs-transcript 1\n> r1\n\n< a1\n",
            "line 3: not a `> ` or `< ` line, `! exit <code>` or `! hold`",
        ),
        (
            b"hbs-transcript 1\n> r1\n>r2\n",
            "line 3: not a `> ` or `< ` line",
        ),
        (
            b"hbs-transcript 1\n> r1\n! hold\n> r2\n",
            "line 4: nothing may follow the directive on line 3",
        ),
        (
            b"hbs-transcript 1\n> r1\n! exit 256\n",
            "line 3: `! exit` takes a decimal code from 0 to 255",
        ),
        (
            b"hbs-transcript 1\n> r1\n! exit +1\n",
            "line 3: `! exit` takes a decimal code from 0 to 255",
        ),
    ];
    for (script, expected) in cases {
        layout.reset();
        layout.script(script);
        let bounded = layout.run(&[], b"x\n");
        let stderr = String::from_utf8(bounded.stderr).unwrap();
        assert_eq!(bounded.exit_code, exit(peer::EXIT_SETUP), "{stderr}");
        assert_eq!(bounded.stdout, b"", "{stderr}");
        assert!(
            stderr.contains(expected),
            "missing {expected:?} in {stderr:?}"
        );
        // Nothing was read from stdin.
        assert_eq!(layout.journal(), b"", "{stderr}");
    }
    layout.remove();
}
