//! `hbs_cli::fmt` called in this process, for what a run of `hbs.exe` cannot show: a temporary
//! name that is taken (its name holds the number of the process that saves, here this one's,
//! `hbs_cli.md` 19.2 item 2), an output that fails (19.2 item 3), and `run` beside `fmt`
//! (19.4 item 6).
//!
//! The slips these catch: a failed save that changes the file, takes over or removes a file it
//! did not make, or names another step; a failure that stops the files after it; a failed
//! output that changes the code or is said more than once; and a run that formats its test
//! file.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use hbs_cli::{FmtCode, FmtRequest, fmt};
use hbs_record::ExitCode;
use hbs_script::fixtures::FMT_CASES;
use hbs_testkit::scratch_dir;

use crate::load::Case;
use crate::support::{lines_of, request};

/// The text of the case `name` of `FMT_CASES` and its formatted text.
fn case_of(name: &str) -> (&'static str, &'static str) {
    let case = FMT_CASES.iter().find(|case| case.name == name).unwrap();
    (case.text, case.formatted.unwrap())
}

/// The temporary file of the `number`-th prepared save in this process, beside `target`, as
/// 19.2 item 2 names it.
fn temporary_of(target: &Path, number: u64) -> PathBuf {
    target.with_file_name(format!(".hbs-save-{}-{number}.tmp", std::process::id()))
}

/// Calls `fmt`; the code, the output and the error stream.
fn called(files: &[&Path], check: bool, out: &mut dyn io::Write) -> (FmtCode, String) {
    let request = FmtRequest {
        files: files.iter().map(|file| file.to_path_buf()).collect(),
        check,
    };
    let mut err = Vec::new();
    let code = fmt(&request, out, &mut err);
    (code, String::from_utf8(err).unwrap())
}

/// An output that takes nothing.
struct Broken;

impl io::Write for Broken {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::new(
            io::ErrorKind::BrokenPipe,
            "the reader is gone",
        ))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_save_whose_temporary_name_is_taken_fails_its_first_step_and_the_next_file_is_saved() {
    // A worker has its own process counter, independent of concurrent fmt tests.
    if crate::support::supervised(
        "fmt::calls::a_save_whose_temporary_name_is_taken_fails_its_first_step_and_the_next_file_is_saved",
    ) {
        return;
    }
    let root = scratch_dir("cli-fmt-taken");
    let folder = root.join("정리 폴더");
    fs::create_dir(&folder).unwrap();
    let (spacing, spacing_formatted) = case_of("spacing");
    let (indent4, indent4_formatted) = case_of("indent4");
    let first = folder.join("a b.hbt");
    let second = folder.join("c.hbt");
    fs::write(&first, spacing).unwrap();
    fs::write(&second, indent4).unwrap();
    // The first save of this worker process would make number 1: it is taken.
    let taken = temporary_of(&first, 1);
    fs::write(&taken, b"not this call's").unwrap();
    let mut out = Vec::new();
    let (code, err) = called(&[&first, &second], false, &mut out);
    assert_eq!(code, FmtCode::Errored);
    assert!(out.is_empty());
    let said = lines_of(err.as_bytes());
    let [line] = said.as_slice() else {
        panic!("one line: {said:?}");
    };
    let head = format!(
        "hbs: {}: 저장하지 못했다(임시 파일 쓰기): ",
        first.display()
    );
    assert!(line.starts_with(&head), "{line}");
    assert!(line.len() > head.len(), "the system's text follows: {line}");
    assert_eq!(fs::read_to_string(&first).unwrap(), spacing);
    assert_eq!(fs::read(&taken).unwrap(), b"not this call's");
    // The second file is saved, through the next number.
    assert_eq!(fs::read_to_string(&second).unwrap(), indent4_formatted);
    assert!(!temporary_of(&second, 2).exists());
    // A later fmt call must not restart at 1 and collide with the untouched old name.
    let (code, err) = called(&[&first], false, &mut out);
    assert_eq!(code, FmtCode::Clean, "{err}");
    assert_eq!(fs::read_to_string(&first).unwrap(), spacing_formatted);
    assert_eq!(fs::read(&taken).unwrap(), b"not this call's");
    assert!(!temporary_of(&first, 3).exists());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn an_output_that_fails_is_said_once_and_the_code_stays() {
    let folder = scratch_dir("cli-fmt-output");
    let (spacing, _) = case_of("spacing");
    let files: Vec<PathBuf> = ["a.hbt", "b.hbt"]
        .iter()
        .map(|name| folder.join(name))
        .collect();
    for file in &files {
        fs::write(file, spacing).unwrap();
    }
    let paths: Vec<&Path> = files.iter().map(PathBuf::as_path).collect();
    let (code, err) = called(&paths, true, &mut Broken);
    assert_eq!(code, FmtCode::WouldChange);
    assert_eq!(
        err,
        "hbs: 결과를 쓰지 못했다: 운영체제 원문: the reader is gone\n"
    );
    for file in &files {
        assert_eq!(fs::read_to_string(file).unwrap(), spacing);
    }
    fs::remove_dir_all(&folder).unwrap();
}

/// 19.4 item 6: `run` reads its test file and never formats it. The test file of the scenario
/// `nothing`, written with spaces `fmt` would take out, is run (it has no test, so no simulator
/// starts); its bytes are the same after.
#[test]
fn a_run_does_not_format_its_test_file() {
    let case = Case::new("cli-fmt-run");
    let test = case.test("nothing.hbt");
    let spaced = b"uses   supply   main\n# This file has no test.\n";
    fs::write(&test, spaced).unwrap();
    // The precondition: `fmt` would change the file.
    let mut out = Vec::new();
    let (code, err) = called(&[&test], true, &mut out);
    assert_eq!(code, FmtCode::WouldChange, "{err}");
    assert_eq!(fs::read(&test).unwrap(), spaced);
    let (result, _, said) = case.run(&request(&test, &case.dut("board_a.dut.toml"), &case.out));
    assert_eq!(result, Ok(ExitCode::NothingRan), "{said}");
    assert_eq!(fs::read(&test).unwrap(), spaced);
    case.remove();
}
