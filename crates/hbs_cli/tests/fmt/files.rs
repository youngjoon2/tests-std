//! What `hbs fmt` does to files (`hbs_cli.md` 19.2 to 19.4), run as `hbs.exe` under the bounded
//! supervisor. The files are written into a folder of the case folder whose name holds Hangul
//! and a space (WU-4); the expected bytes are the hand-made pairs of `FMT_CASES`
//! (`fixtures/s2/script/fmt/`) and the byte case `full_bom_crlf.hbt`.
//!
//! The slips these catch: another byte than the formatted file's, a byte order mark or a CRLF
//! lost, a refused file touched or its diagnostics missing, a write under `--check`, a path
//! line missing, doubled, ended with another byte than LF or written without `--check`, a code
//! other than the largest of the files', a failure that stops the files after it, a file
//! already in the standard form that is written anyway, a failed save that changes the file or
//! leaves its temporary file, a file given twice done once, the warning of a file that is not
//! refused written, and a refused file whose warning is left out or counted as an error.

use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::Instant;

use hbs_schema::{Layer, Severity};
use hbs_script::fixtures::{FMT_CASES, TEXT_FULL_BOM_CRLF, TEXT_S3_CYCLE};
use hbs_testkit::Bounded;
use hbs_text::TextDocument;

use super::ran;
use crate::support::{case_folder, lines_of, supervised};

/// The text of the case `name` of `FMT_CASES` and its formatted text (`None`: refused).
fn case_of(name: &str) -> (&'static str, Option<&'static str>) {
    let case = FMT_CASES
        .iter()
        .find(|case| case.name == name)
        .unwrap_or_else(|| panic!("no case {name}"));
    (case.text, case.formatted)
}

fn formatted_of(name: &str) -> &'static str {
    case_of(name).1.unwrap()
}

/// The folder of the files of a supervised test, in its case folder.
fn folder() -> PathBuf {
    let folder = case_folder().join("정리 폴더");
    fs::create_dir(&folder).unwrap();
    folder
}

/// Writes `bytes` as `name` into `folder`.
fn put(folder: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let path = folder.join(name);
    fs::write(&path, bytes).unwrap();
    path
}

/// `hbs fmt` with `--check` when `check` is set, then the files in their order.
fn fmt(check: bool, files: &[&Path]) -> Bounded {
    let mut args = vec![OsString::from("fmt")];
    if check {
        args.push(OsString::from("--check"));
    }
    args.extend(files.iter().map(|file| file.as_os_str().to_os_string()));
    ran(&args, &case_folder())
}

/// The bytes `--check` writes for `files`, the files that would change in their order: for
/// each, its `Path::display` text and LF (`hbs_cli.md` 19.2 item 3), and nothing else.
fn path_lines(files: &[&Path]) -> Vec<u8> {
    files
        .iter()
        .flat_map(|file| format!("{}\n", file.display()).into_bytes())
        .collect()
}

/// A test file that `format` does not refuse and whose script has a warning: the window of
/// its sixth line opens after the action above it (`window-not-attached`, layer `structure`,
/// severity `warning`; `hbs_script.md` 20). Its first line has spaces the standard form takes
/// out.
const WARNED: &str = "uses   supply main\nuses relay ign\n\ntest A window after an action\n  ign.close\n  within 3 s\n    expect main.output == on\n";

/// [`WARNED`] in the standard form, written by hand: one space between the tokens of its first
/// line, every other byte the same.
const WARNED_FORMATTED: &str = "uses supply main\nuses relay ign\n\ntest A window after an action\n  ign.close\n  within 3 s\n    expect main.output == on\n";

/// A test file with the warning of [`WARNED`] on its sixth line and an error on its ninth
/// (`tset`: `unknown-keyword`, layer `syntax`, severity `error`): `format` refuses it.
const WARNED_AND_REFUSED: &str = "uses supply main\nuses relay ign\n\ntest A window after an action\n  ign.close\n  within 3 s\n    expect main.output == on\n\ntset A misspelled head\n  main.set   voltage = 12 V\n";

/// The severity, layer and kind of each diagnostic of the script of `text`, in their order:
/// the precondition of a test that needs them.
fn diagnostics_of(text: &str) -> Vec<(Severity, Layer, &'static str)> {
    let document = TextDocument::parse(text.as_bytes()).unwrap();
    hbs_script::parse(&document)
        .diagnostics
        .iter()
        .map(|diagnostic| (diagnostic.severity, diagnostic.layer, diagnostic.kind.0))
        .collect()
}

/// The names in `folder`, sorted.
fn names_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// `FILE_SHARE_READ` of Win32: other handles may read the file, but not write or delete it.
const SHARE_READ_ONLY: u32 = 0x0000_0001;

/// `target` held open by the test, shared for reading only: a process can read it and make a
/// temporary file beside it, but cannot replace it while the value lives.
fn hold(target: &Path) -> File {
    OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ_ONLY)
        .open(target)
        .unwrap()
}

/// `text` with a byte order mark and every LF turned into CRLF.
fn bom_crlf(text: &str) -> Vec<u8> {
    let mut bytes = b"\xEF\xBB\xBF".to_vec();
    bytes.extend_from_slice(text.replace('\n', "\r\n").as_bytes());
    bytes
}

/// The lines `hbs fmt` writes for the refused case at `path`: the one diagnostic of its third
/// line (`tset`: `unknown-keyword` of layer `syntax`, severity `error`, its range the first
/// token; `hbs_script.md` 20) in the line form of 7.3, and the line of 19.8. The message of the
/// diagnostic is not contract (7.3): only the part before it is held.
fn assert_refused(path: &Path, stderr: &[u8]) {
    let said = lines_of(stderr);
    let [diagnostic, refused] = said.as_slice() else {
        panic!("two lines: {said:?}");
    };
    let head = format!("{}:3:1 error[unknown-keyword] ", path.display());
    assert!(diagnostic.starts_with(&head), "{diagnostic}");
    assert_eq!(
        refused,
        &format!(
            "hbs: {}: 정리하지 않았다(문제 진단 1개, 위에 적었다)",
            path.display()
        )
    );
}

#[test]
fn every_format_case_is_left_in_its_formatted_bytes_and_is_then_standard() {
    if supervised(
        "fmt::files::every_format_case_is_left_in_its_formatted_bytes_and_is_then_standard",
    ) {
        return;
    }
    let folder = folder();
    for case in FMT_CASES {
        let path = put(
            &folder,
            &format!("{} 사례.hbt", case.name),
            case.text.as_bytes(),
        );
        let ran = fmt(false, &[&path]);
        assert!(ran.stdout.is_empty(), "{}: {:?}", case.name, ran.stdout);
        match case.formatted {
            Some(formatted) => {
                assert_eq!(ran.exit_code, Some(0), "{}", case.name);
                assert!(ran.stderr.is_empty(), "{}: {:?}", case.name, ran.stderr);
                assert_eq!(
                    fs::read_to_string(&path).unwrap(),
                    formatted,
                    "{}",
                    case.name
                );
                // 19.4 item 3: the written file needs nothing more.
                let again = fmt(true, &[&path]);
                assert_eq!(again.exit_code, Some(0), "{}", case.name);
                assert!(again.stdout.is_empty() && again.stderr.is_empty());
            }
            None => {
                assert_eq!(ran.exit_code, Some(2), "{}", case.name);
                assert_refused(&path, &ran.stderr);
                assert_eq!(
                    fs::read_to_string(&path).unwrap(),
                    case.text,
                    "{}",
                    case.name
                );
            }
        }
    }
    // Every save left no temporary file.
    let mut expected: Vec<String> = FMT_CASES
        .iter()
        .map(|case| format!("{} 사례.hbt", case.name))
        .collect();
    expected.sort();
    assert_eq!(names_in(&folder), expected);
}

#[test]
fn check_writes_nothing_and_names_each_file_that_would_change() {
    if supervised("fmt::files::check_writes_nothing_and_names_each_file_that_would_change") {
        return;
    }
    let folder = folder();
    for case in FMT_CASES {
        let path = put(&folder, &format!("{}.hbt", case.name), case.text.as_bytes());
        let ran = fmt(true, &[&path]);
        let changes = case
            .formatted
            .is_some_and(|formatted| formatted != case.text);
        match case.formatted {
            Some(_) if changes => {
                assert_eq!(ran.exit_code, Some(1), "{}", case.name);
                assert_eq!(ran.stdout, path_lines(&[&path]), "{}", case.name);
                assert!(ran.stderr.is_empty(), "{}: {:?}", case.name, ran.stderr);
            }
            Some(_) => {
                assert_eq!(ran.exit_code, Some(0), "{}", case.name);
                assert!(
                    ran.stdout.is_empty() && ran.stderr.is_empty(),
                    "{}",
                    case.name
                );
            }
            None => {
                assert_eq!(ran.exit_code, Some(2), "{}", case.name);
                assert!(ran.stdout.is_empty(), "{}", case.name);
                assert_refused(&path, &ran.stderr);
            }
        }
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            case.text,
            "{}",
            case.name
        );
    }
    // `standard` is the one case already in the standard form.
    assert_eq!(case_of("standard").1, Some(case_of("standard").0));
}

#[test]
fn a_byte_order_mark_and_crlf_line_ends_stay() {
    if supervised("fmt::files::a_byte_order_mark_and_crlf_line_ends_stay") {
        return;
    }
    let folder = folder();
    let (spacing, _) = case_of("spacing");
    let path = put(&folder, "bom crlf.hbt", &bom_crlf(spacing));
    let ran = fmt(false, &[&path]);
    assert_eq!(ran.exit_code, Some(0));
    assert!(ran.stdout.is_empty() && ran.stderr.is_empty());
    assert_eq!(fs::read(&path).unwrap(), bom_crlf(formatted_of("spacing")));
    // The byte case of contract 15 is in the standard form: it is neither named nor written.
    let full = put(&folder, "full_bom_crlf.hbt", TEXT_FULL_BOM_CRLF.as_bytes());
    assert!(TEXT_FULL_BOM_CRLF.starts_with('\u{FEFF}'));
    assert!(TEXT_FULL_BOM_CRLF.contains("\r\n"));
    for check in [true, false] {
        let ran = fmt(check, &[&full]);
        assert_eq!(ran.exit_code, Some(0), "check {check}");
        assert!(
            ran.stdout.is_empty() && ran.stderr.is_empty(),
            "check {check}"
        );
        assert_eq!(fs::read(&full).unwrap(), TEXT_FULL_BOM_CRLF.as_bytes());
    }
}

#[test]
fn a_file_already_in_the_standard_form_is_not_written() {
    if supervised("fmt::files::a_file_already_in_the_standard_form_is_not_written") {
        return;
    }
    let folder = folder();
    let (standard, _) = case_of("standard");
    let path = put(&folder, "standard.hbt", standard.as_bytes());
    // Held so that a replace would fail: the command ends with 0 and says nothing, so it did
    // not try (the next test shows the same hold failing a file that changes).
    let held = hold(&path);
    let ran = fmt(false, &[&path]);
    drop(held);
    assert_eq!(ran.exit_code, Some(0));
    assert!(
        ran.stdout.is_empty() && ran.stderr.is_empty(),
        "{:?}",
        ran.stderr
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), standard);
}

#[test]
fn a_failed_save_keeps_the_old_bytes_and_names_the_file_and_the_step() {
    if supervised("fmt::files::a_failed_save_keeps_the_old_bytes_and_names_the_file_and_the_step") {
        return;
    }
    let folder = folder();
    let (spacing, _) = case_of("spacing");
    let (indent4, _) = case_of("indent4");
    let held_path = put(&folder, "잡힌 파일.hbt", spacing.as_bytes());
    let next = put(&folder, "다음 파일.hbt", indent4.as_bytes());
    let held = hold(&held_path);
    let ran = fmt(false, &[&held_path, &next]);
    drop(held);
    assert_eq!(ran.exit_code, Some(2));
    assert!(ran.stdout.is_empty());
    let said = lines_of(&ran.stderr);
    let [line] = said.as_slice() else {
        panic!("one line: {said:?}");
    };
    // The save holds the name from its comparison on (judgment D-18): a reader that does not
    // share deletion stops it there.
    let head = format!("hbs: {}: 저장하지 못했다(비교): ", held_path.display());
    assert!(line.starts_with(&head), "{line}");
    assert!(line.len() > head.len(), "the system's text follows: {line}");
    assert_eq!(fs::read_to_string(&held_path).unwrap(), spacing);
    // The next file is still saved, and the temporary file of the failed save is gone.
    assert_eq!(fs::read_to_string(&next).unwrap(), formatted_of("indent4"));
    assert_eq!(names_in(&folder), ["다음 파일.hbt", "잡힌 파일.hbt"]);
}

#[test]
fn the_code_of_several_files_is_the_largest_and_every_file_is_done() {
    if supervised("fmt::files::the_code_of_several_files_is_the_largest_and_every_file_is_done") {
        return;
    }
    let folder = folder();
    let put_case = |name: &str| put(&folder, &format!("{name}.hbt"), case_of(name).0.as_bytes());
    let standard = put_case("standard");
    let spacing = put_case("spacing");
    let refused = put_case("refused");
    let indent4 = put_case("indent4");
    let missing = folder.join("없는 파일.hbt");

    // 0 and 1 under `--check`: 1, and only the file that would change is named.
    let ran = fmt(true, &[&standard, &spacing]);
    assert_eq!(ran.exit_code, Some(1));
    assert_eq!(ran.stdout, path_lines(&[&spacing]));
    assert!(ran.stderr.is_empty());

    // 1 and 2 under `--check`: 2, the path line still written, every file as it was.
    let ran = fmt(true, &[&spacing, &refused]);
    assert_eq!(ran.exit_code, Some(2));
    assert_eq!(ran.stdout, path_lines(&[&spacing]));
    assert_refused(&refused, &ran.stderr);
    assert_eq!(fs::read_to_string(&spacing).unwrap(), case_of("spacing").0);

    // A file that cannot be read and a refused one between files that change: 2, the messages
    // in the order of the files, and the files after each failure still written.
    let ran = fmt(false, &[&spacing, &missing, &refused, &indent4]);
    assert_eq!(ran.exit_code, Some(2));
    assert!(ran.stdout.is_empty());
    let said = lines_of(&ran.stderr);
    let [unread, rest @ ..] = said.as_slice() else {
        panic!("lines: {said:?}");
    };
    let head = format!("hbs: {}: 파일을 읽지 못했다: ", missing.display());
    assert!(unread.starts_with(&head), "{unread}");
    let rest: Vec<u8> = rest
        .iter()
        .flat_map(|line| format!("{line}\n").into_bytes())
        .collect();
    assert_refused(&refused, &rest);
    assert_eq!(
        fs::read_to_string(&spacing).unwrap(),
        formatted_of("spacing")
    );
    assert_eq!(
        fs::read_to_string(&indent4).unwrap(),
        formatted_of("indent4")
    );
    assert_eq!(fs::read_to_string(&refused).unwrap(), case_of("refused").0);
    assert!(!missing.exists());

    // Everything in the standard form: 0.
    let ran = fmt(false, &[&standard, &spacing, &indent4]);
    assert_eq!(ran.exit_code, Some(0));
    assert!(ran.stdout.is_empty() && ran.stderr.is_empty());
}

#[test]
fn a_file_that_is_not_utf8_is_left_and_named_at_its_first_bad_byte() {
    if supervised("fmt::files::a_file_that_is_not_utf8_is_left_and_named_at_its_first_bad_byte") {
        return;
    }
    let folder = folder();
    let bytes = b"uses   supply main\n\xC3\x28\n";
    let path = put(&folder, "글 아님.hbt", bytes);
    for check in [true, false] {
        let ran = fmt(check, &[&path]);
        assert_eq!(ran.exit_code, Some(2), "check {check}");
        assert!(ran.stdout.is_empty(), "check {check}");
        assert_eq!(
            String::from_utf8(ran.stderr).unwrap(),
            format!("hbs: {}:2:1: UTF-8이 아니다: \\xC3\n", path.display()),
            "check {check}"
        );
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
}

#[test]
fn a_file_given_twice_is_done_twice_in_order() {
    if supervised("fmt::files::a_file_given_twice_is_done_twice_in_order") {
        return;
    }
    let folder = folder();
    let (spacing, _) = case_of("spacing");
    let path = put(&folder, "두 번.hbt", spacing.as_bytes());
    // Under `--check` it is named twice and stays.
    let ran = fmt(true, &[&path, &path]);
    assert_eq!(ran.exit_code, Some(1));
    assert_eq!(ran.stdout, path_lines(&[&path, &path]));
    assert!(ran.stderr.is_empty());
    assert_eq!(fs::read_to_string(&path).unwrap(), spacing);
    // Without it, the first time writes the file and the second finds nothing to change.
    let ran = fmt(false, &[&path, &path]);
    assert_eq!(ran.exit_code, Some(0));
    assert!(ran.stdout.is_empty() && ran.stderr.is_empty());
    assert_eq!(fs::read_to_string(&path).unwrap(), formatted_of("spacing"));
    assert_eq!(names_in(&folder), ["두 번.hbt"]);
}

/// ACC-2.1 and `part-lang.md` 3.7 item 7: the test of S3 (its lines 12 to 31) five hundred
/// times with numbered titles is a document of ten thousand lines; written with its
/// indentation doubled, every indented line would change. `hbs fmt --check` runs on it within
/// the supervisor's bound and names it. The time is printed, never asserted (TS-14).
#[test]
fn a_document_of_ten_thousand_lines_is_checked_within_the_bound() {
    if supervised("fmt::files::a_document_of_ten_thousand_lines_is_checked_within_the_bound") {
        return;
    }
    const COPIES: usize = 500;
    let lines: Vec<&str> = TEXT_S3_CYCLE.lines().collect();
    let block = &lines[11..31];
    assert_eq!(block[0], "test Power-cycle regression");
    let doubled = |line: &str| {
        let content = line.trim_start_matches(' ');
        format!(
            "{}{content}\n",
            " ".repeat(2 * (line.len() - content.len()))
        )
    };
    let mut text = String::new();
    for copy in 1..=COPIES {
        text.push_str(&format!("{} {copy}\n", block[0]));
        for line in &block[1..] {
            text.push_str(&doubled(line));
        }
    }
    assert_eq!(text.lines().count(), 10_000);
    let folder = folder();
    let path = put(&folder, "만 줄.hbt", text.as_bytes());
    let started = Instant::now();
    let ran = fmt(true, &[&path]);
    let took = started.elapsed();
    println!("hbs fmt --check of 10000 lines: {} ms", took.as_millis());
    assert_eq!(
        ran.exit_code,
        Some(1),
        "{:?}",
        String::from_utf8_lossy(&ran.stderr)
    );
    assert_eq!(ran.stdout, path_lines(&[&path]));
    assert!(ran.stderr.is_empty());
    assert_eq!(fs::read_to_string(&path).unwrap(), text);
}

/// 19.2 item 7 (decision 20, item 7): the warning of a file that is not refused is not
/// written, under `--check` or not, and the formatted file, which keeps it (19.5), is quiet too.
#[test]
fn the_warning_of_a_file_that_is_not_refused_is_not_written() {
    if supervised("fmt::files::the_warning_of_a_file_that_is_not_refused_is_not_written") {
        return;
    }
    let warning = (Severity::Warning, Layer::Structure, "window-not-attached");
    assert_eq!(diagnostics_of(WARNED), [warning]);
    assert_eq!(diagnostics_of(WARNED_FORMATTED), [warning]);
    let folder = folder();
    let path = put(&folder, "경고 파일.hbt", WARNED.as_bytes());
    let ran = fmt(true, &[&path]);
    assert_eq!(ran.exit_code, Some(1));
    assert_eq!(ran.stdout, path_lines(&[&path]));
    assert!(
        ran.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), WARNED);
    let ran = fmt(false, &[&path]);
    assert_eq!(ran.exit_code, Some(0));
    assert!(ran.stdout.is_empty());
    assert!(
        ran.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), WARNED_FORMATTED);
    for check in [true, false] {
        let ran = fmt(check, &[&path]);
        assert_eq!(ran.exit_code, Some(0), "check {check}");
        assert!(
            ran.stdout.is_empty() && ran.stderr.is_empty(),
            "check {check}"
        );
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), WARNED_FORMATTED);
}

/// 19.2 item 5 and the refusal line of 19.8: a refused file says every diagnostic of the
/// layers `syntax` and `structure`, the warning too, in the order of the list, and the count
/// of the refusal line is that of its errors alone.
#[test]
fn a_refused_file_says_its_warning_and_its_error_and_counts_the_error() {
    if supervised("fmt::files::a_refused_file_says_its_warning_and_its_error_and_counts_the_error")
    {
        return;
    }
    assert_eq!(
        diagnostics_of(WARNED_AND_REFUSED),
        [
            (Severity::Warning, Layer::Structure, "window-not-attached"),
            (Severity::Error, Layer::Syntax, "unknown-keyword"),
        ]
    );
    let folder = folder();
    let path = put(&folder, "경고와 오류.hbt", WARNED_AND_REFUSED.as_bytes());
    for check in [true, false] {
        let ran = fmt(check, &[&path]);
        assert_eq!(ran.exit_code, Some(2), "check {check}");
        assert!(ran.stdout.is_empty(), "check {check}");
        let said = lines_of(&ran.stderr);
        let [warning, error, refused] = said.as_slice() else {
            panic!("three lines: {said:?}");
        };
        // The message of a diagnostic is not contract (7.3): only the part before it is held.
        let warning_head = format!("{}:6:3 warning[window-not-attached] ", path.display());
        assert!(warning.starts_with(&warning_head), "{warning}");
        let error_head = format!("{}:9:1 error[unknown-keyword] ", path.display());
        assert!(error.starts_with(&error_head), "{error}");
        assert_eq!(
            refused,
            &format!(
                "hbs: {}: 정리하지 않았다(문제 진단 1개, 위에 적었다)",
                path.display()
            )
        );
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            WARNED_AND_REFUSED,
            "check {check}"
        );
    }
}
