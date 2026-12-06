//! ACC-7.23, the command line's part (UXR-L1; `ux.md` 13.1, glossary 7): `hbs.exe --lang ko`
//! on one refusal path of every command says it with no English prose the product wrote. Text
//! from outside the product stands after its raw marker (`원문:`), and names, paths and the
//! command line's spellings are no prose.
//!
//! Every case runs the real `hbs.exe` cargo built, in its case folder, with nothing on stdin
//! unless the case gives it. No path opens a device, a port or the network, starts an AI agent
//! or writes this PC's store: each refusal is met before any of them (a file that is not there or
//! not of its form, a pack folder that does not decode, a stated digest that differs, a usage
//! error where the command reaches nothing else without equipment). A real `hbs.exe` reads this
//! PC's user pack place, so it is held to be empty first, as every process test does.
//!
//! The detector ([`english_prose`]) is the conventions' rule written out by hand: on each line
//! it drops everything after `원문:`, the spans in backticks, double quotes, single quotes and
//! angle brackets, a user file's excerpt line (`  <n> | <line>`), and the tokens that are a path,
//! a file name or an option; then a run of two or more ASCII words (two letters or more) with two
//! or more words that are not a spelling of the command line ([`SPELLINGS`]) is English prose.

use std::ffi::OsString;
use std::fs;
use std::path::Path;

use hbs_testkit::{Bounded, run_bounded};

use crate::support::{self, PROGRAM, case_folder, supervised};

/// The words of the command line that stand in both languages as written (`ux.md` 13.1:
/// command and option spellings and their values are one form): the program, its commands,
/// the subcommands of `pack` and `permit`, and the option values a usage line shows. A run of
/// them is no prose (`hbs pack test`, `hbs permit list`, `[--require verified]`).
const SPELLINGS: &[&str] = &[
    "hbs", "run", "fmt", "check", "plan", "export", "convert", "engine", "pack", "probe", "safe",
    "permit", "help", "test", "enable", "dev", "disable", "list", "digest", "install", "verified",
    "junit", "csv",
];

/// The endings of the file names the refusals name: a token ending in one is a file, not a word.
const FILE_ENDINGS: &[&str] = &[".hbt", ".toml", ".csv", ".zip", ".jsonl", ".json", ".exe"];

/// The runs of English prose in `text` (see the module), each as its words joined by spaces.
fn english_prose(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for line in text.lines() {
        if excerpt(line) {
            continue;
        }
        // What follows a raw marker is outside text, kept as it came.
        let line = line.find("원문:").map_or(line, |at| &line[..at]);
        let kept = without_spans(line);
        let mut run: Vec<&str> = Vec::new();
        for token in kept.split_whitespace() {
            match word(token) {
                Some(word) => run.push(word),
                None => close(&mut run, &mut found),
            }
        }
        close(&mut run, &mut found);
    }
    found
}

/// Ends the run of words `run`: prose when two or more of its words are no spelling.
fn close(run: &mut Vec<&str>, found: &mut Vec<String>) {
    let prose = run.iter().filter(|w| !SPELLINGS.contains(w)).count();
    if run.len() >= 2 && prose >= 2 {
        found.push(run.join(" "));
    }
    run.clear();
}

/// A line of a user file as an excerpt shows it: spaces, its number, ` | `, the line.
fn excerpt(line: &str) -> bool {
    let rest = line.trim_start();
    let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    line.starts_with(' ') && digits > 0 && rest[digits..].starts_with(" | ")
}

/// `line` with each quoted span (backticks, double quotes, single quotes at a word's edge,
/// angle brackets) put as one token that is no word, so that it also ends a run.
fn without_spans(line: &str) -> String {
    const BREAK: &str = " \u{00A6} ";
    let chars: Vec<char> = line.chars().collect();
    let mut kept = String::new();
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        let close = match c {
            '`' | '"' => Some(c),
            '<' => Some('>'),
            // An apostrophe inside a word (`can't`) opens nothing.
            '\'' if at == 0 || !chars[at - 1].is_ascii_alphanumeric() => Some('\''),
            _ => None,
        };
        let end = close.and_then(|close| {
            chars[at + 1..]
                .iter()
                .position(|&d| d == close)
                .map(|offset| at + 1 + offset)
        });
        match end {
            Some(end) => {
                kept.push_str(BREAK);
                at = end + 1;
            }
            None => {
                kept.push(c);
                at += 1;
            }
        }
    }
    kept
}

/// The ASCII word `token` is, without the punctuation around it, or `None` for a token that is
/// no word: a path, a file name, an option, a number, a word with other characters.
fn word(token: &str) -> Option<&str> {
    let bare = token.trim_start_matches(['(', '[', '{']);
    if token.contains(['\\', '/']) || bare.starts_with("--") {
        return None;
    }
    let trimmed = token.trim_matches(['(', ')', '[', ']', '{', '}', ':', ';', ',', '.', '!', '?']);
    if FILE_ENDINGS
        .iter()
        .any(|ending| trimmed.to_ascii_lowercase().ends_with(ending))
    {
        return None;
    }
    (trimmed.len() >= 2 && trimmed.chars().all(|c| c.is_ascii_alphabetic())).then_some(trimmed)
}

/// The real `hbs.exe` cargo built.
fn hbs() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_hbs"))
}

fn os(text: &str) -> OsString {
    OsString::from(text)
}

fn at(path: &Path) -> OsString {
    path.as_os_str().to_os_string()
}

/// `hbs.exe --lang ko <args>` in `case` with `stdin`.
fn korean(case: &Path, args: &[OsString], stdin: &[u8]) -> Bounded {
    support::assert_user_place_holds_nothing();
    run_bounded(hbs(), &support::korean_args(args), case, stdin, PROGRAM)
}

/// `bytes` as text with the case folder written `<case>`, so that no part of this PC's path is
/// read as words.
fn text_of(case: &Path, bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec())
        .unwrap()
        .replace(&case.display().to_string(), "<case>")
}

/// Runs each refusal and gathers what is wrong with it: an exit code of 0 or none, nothing said
/// on either stream, or English prose in what it said.
fn refusals(case: &Path, cases: &[(&str, Vec<OsString>)]) {
    let mut faults = Vec::new();
    for (command, args) in cases {
        let ran = korean(case, args, b"");
        let said = format!(
            "{}{}",
            text_of(case, &ran.stdout),
            text_of(case, &ran.stderr)
        );
        if matches!(ran.exit_code, None | Some(0)) {
            faults.push(format!("{command}: exit {:?}: {said}", ran.exit_code));
        }
        if said.trim().is_empty() {
            faults.push(format!("{command}: said nothing"));
        }
        for prose in english_prose(&said) {
            faults.push(format!("{command}: English prose {prose:?} in:\n{said}"));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

/// The detector itself. Catches a detector that passes a product sentence (`could not read
/// file`, a pack refusal in English, an OS text without its marker) or that flags a path, the
/// text after a raw marker, a backticked spelling, a usage line's command spellings, an option
/// or a user file's excerpt line.
#[test]
fn the_detector_finds_english_prose_and_passes_spellings_paths_and_raw_text() {
    for prose in [
        "hbs: x: could not read file",
        "hbs: 팩 C:\\p\\pack.toml: 쓸 수 없음(pack manifest: missing file)",
        "hbs: C:\\x\\y.hbt: 파일을 읽지 못했다: The system cannot find the file specified.",
        "hbs: C:\\x\\y.hbt: 파일을 읽지 못했다: 지정된 파일을 찾을 수 없습니다. (os error 2)",
        "hbs: Engine control: Unavailable (x)",
        "[정적 검사] No DUT profiles checked",
    ] {
        assert!(!english_prose(prose).is_empty(), "{prose}");
    }
    for clean in [
        "파일을 읽지 못했다: C:\\x\\y.hbt",
        "hbs: C:\\x\\y.hbt: 파일을 읽지 못했다 · 운영체제 원문: Access is denied. (os error 5)",
        "`pack test`",
        "사용법: hbs pack test <폴더> | enable <폴더> [--interpreter <절대 경로>] | disable <팩 id>",
        "사용법: hbs run <test.hbt>... (--simulated | --bench <파일> --arm <허가 id>) [--require verified]",
        "hbs: --format의 값이 올바르지 않다: json",
        "  3 | color is not here",
        "hbs export · <case> · C:\\r\\run.jsonl: 기록이 아니다: 머리가 없다",
        "hbs: 엔진 제어: 쓸 수 없음({\"example\":\"unknown line\"})",
        "C:\\s\\bad.suite.toml:3:1 error[key-unknown] color: 이 자리의 스키마가 모르는 키다",
        "hbs: 'Some Name' 테스트 없음",
    ] {
        assert_eq!(english_prose(clean), Vec::<String>::new(), "{clean}");
    }
}

/// The run and file commands (`run` simulated, on a bench and of a suite; `check` of tests, of a
/// bench and of a suite; `plan` and `plan --suite`; `fmt`, `export`, `convert`) on one refusal
/// each. Catches a Korean template of any of these refusals reverted to its English sentence
/// (the read error of 8.2, a bench file's name or read, the suite's refusals and decode, the
/// record that is not one, the file that is already there), the system's text of a failed read
/// shown without its raw marker, and a diagnostic of the suite decoder shown in English.
#[test]
fn every_run_and_file_command_refuses_in_korean() {
    if supervised("lang_ko::every_run_and_file_command_refuses_in_korean") {
        return;
    }
    let case = case_folder();
    let missing_test = case.join("없는테스트.hbt");
    let missing_dut = case.join("없는보드.dut.toml");
    let out = case.join("기록");
    // Bytes that are not UTF-8: `check` and `fmt` read them as no text.
    let not_text = case.join("bad.hbt");
    fs::write(&not_text, b"\xFF\n").unwrap();
    // A suite that does not decode (a key its schema does not take), a suite file whose name is
    // no suite file's, and a suite of two profiles for a command that takes one.
    let undecoded = case.join("bad.suite.toml");
    fs::write(
        &undecoded,
        "schema = 1\nname = \"bad\"\ncolor = 1\n\n[[entry]]\nfile = \"t.hbt\"\n",
    )
    .unwrap();
    let misnamed = case.join("nightly.toml");
    fs::write(
        &misnamed,
        "schema = 1\nname = \"nightly\"\n\n[[entry]]\nfile = \"t.hbt\"\n",
    )
    .unwrap();
    let two = case.join("two.suite.toml");
    fs::write(
        &two,
        "schema = 1\nname = \"two\"\nduts = [\"a.dut.toml\", \"b.dut.toml\"]\n\n[[entry]]\nfile = \"t.hbt\"\n",
    )
    .unwrap();
    // A run folder whose record is empty: no header.
    let run = case.join("runs").join("run1");
    fs::create_dir_all(&run).unwrap();
    fs::write(run.join("run.jsonl"), b"").unwrap();
    // The new file of `convert` is there already.
    let existing = case.join("new.hbt");
    fs::write(&existing, b"").unwrap();
    let cases: Vec<(&str, Vec<OsString>)> = vec![
        (
            "run --simulated (test file not there)",
            vec![
                os("run"),
                at(&missing_test),
                os("--dut"),
                at(&missing_dut),
                os("--simulated"),
                os("--out"),
                at(&out),
            ],
        ),
        (
            "run --bench (bench file not there)",
            vec![
                os("run"),
                at(&missing_test),
                os("--dut"),
                at(&missing_dut),
                os("--bench"),
                at(&case.join("없는벤치.bench.toml")),
                os("--arm"),
                os("permit_a"),
                os("--out"),
                at(&out),
            ],
        ),
        (
            "run --suite (suite does not decode)",
            vec![
                os("run"),
                os("--suite"),
                at(&undecoded),
                os("--simulated"),
                os("--out"),
                at(&out),
            ],
        ),
        (
            "check (test file not UTF-8)",
            vec![os("check"), at(&not_text), os("--dut"), at(&missing_dut)],
        ),
        (
            "check --bench (not a bench file name)",
            vec![os("check"), os("--bench"), at(&case.join("desk.toml"))],
        ),
        (
            "check --suite (not a suite file name)",
            vec![os("check"), os("--suite"), at(&misnamed)],
        ),
        (
            "plan (test file not there)",
            vec![os("plan"), at(&missing_test), os("--dut"), at(&missing_dut)],
        ),
        (
            "plan --suite (two profiles)",
            vec![os("plan"), os("--suite"), at(&two)],
        ),
        ("fmt (file not UTF-8)", vec![os("fmt"), at(&not_text)]),
        (
            "export (record without its header)",
            vec![os("export"), at(&run), os("--format"), os("csv")],
        ),
        (
            "convert (new file already there)",
            vec![os("convert"), at(&case.join("t.csv")), at(&existing)],
        ),
    ];
    refusals(&case, &cases);
    assert!(!out.exists(), "a refusal made {}", out.display());
}

/// The pack commands (`hbs_cli.md` 22.2, ADR 0060) on one refusal each, none of which reaches
/// this PC's store: `test` of a manifest that does not decode, `enable` of a folder without its
/// manifest, `dev` of a manifest that is not UTF-8, `list` of a folder that is not there,
/// `digest` of a folder that is not there, `install` with another stated digest, and `disable`
/// of an id that is no name (a usage error: every other path of `disable` opens the store).
/// Catches a pack refusal in one language (UXR review I2: the refusals carried as one text,
/// the words of `hbs_files`' executable pack), the system's text without its raw marker, and a
/// manifest finding in English.
#[test]
fn every_pack_command_refuses_in_korean() {
    if supervised("lang_ko::every_pack_command_refuses_in_korean") {
        return;
    }
    let case = case_folder();
    let undecoded = case.join("undecoded");
    fs::create_dir_all(&undecoded).unwrap();
    fs::write(undecoded.join("pack.toml"), b"color = 1\n").unwrap();
    let empty = case.join("empty");
    fs::create_dir_all(&empty).unwrap();
    let not_text = case.join("not_text");
    fs::create_dir_all(&not_text).unwrap();
    fs::write(not_text.join("pack.toml"), b"\xFF\n").unwrap();
    let example = case.join("example");
    fs::create_dir_all(&example).unwrap();
    fs::write(
        example.join("pack.toml"),
        hbs_files::fixtures::zip::manifest(&["notes.bin"]),
    )
    .unwrap();
    fs::write(example.join("notes.bin"), b"listed").unwrap();
    let other = hbs_files::digest(b"EXAMPLE");
    let missing = case.join("없는팩");
    let cases: Vec<(&str, Vec<OsString>)> = vec![
        (
            "pack test (manifest does not decode)",
            vec![os("pack"), os("test"), at(&undecoded)],
        ),
        (
            "pack enable (no manifest)",
            vec![os("pack"), os("enable"), at(&empty)],
        ),
        (
            "pack dev (manifest not UTF-8)",
            vec![os("pack"), os("dev"), at(&not_text)],
        ),
        (
            "pack list (folder not there)",
            vec![os("pack"), os("list"), at(&missing)],
        ),
        (
            "pack digest (folder not there)",
            vec![os("pack"), os("digest"), at(&missing)],
        ),
        (
            "pack install (another digest)",
            vec![
                os("pack"),
                os("install"),
                at(&example),
                os("--expect"),
                os(other.as_str()),
            ],
        ),
        (
            "pack disable (id is no name)",
            vec![os("pack"), os("disable"), os("Bad!")],
        ),
    ];
    refusals(&case, &cases);
}

/// The bench commands, `permit`, the top-level refusals and `help`: `probe` of a bench whose
/// local layer cannot be read, `safe` of a bench file that is not there, `permit list` with a
/// format it does not take (its one other path lists this PC's permits), no command, an unknown
/// command and `help` with an argument; then `help` itself, a success, says the commands in
/// Korean; then `engine`, whose refusal of a message it does not take is its stderr line (its
/// stdout is the control protocol's, no human text). Catches the Korean template of any of these
/// reverted to English, the local layer's read error without the system's raw marker, the help
/// or a usage line written in English under `--lang ko`, and the engine control line in English.
#[test]
fn the_bench_permit_engine_and_top_level_commands_refuse_in_korean() {
    if supervised("lang_ko::the_bench_permit_engine_and_top_level_commands_refuse_in_korean") {
        return;
    }
    let case = case_folder();
    let bench = case.join("desk.bench.toml");
    fs::write(&bench, b"schema = 1\n").unwrap();
    // The local layer's place is a folder: it is there and cannot be read as a file.
    fs::create_dir_all(case.join("desk.bench.local.toml")).unwrap();
    let cases: Vec<(&str, Vec<OsString>)> = vec![
        (
            "probe (local layer unreadable)",
            vec![os("probe"), os("--bench"), at(&bench)],
        ),
        (
            "safe (bench file not there)",
            vec![
                os("safe"),
                os("--bench"),
                at(&case.join("없는벤치.bench.toml")),
            ],
        ),
        (
            "permit list (format not taken)",
            vec![os("permit"), os("list"), os("--format"), os("json")],
        ),
        ("no command", Vec::new()),
        ("unknown command", vec![os("go")]),
        ("help with an argument", vec![os("help"), os("extra")]),
    ];
    refusals(&case, &cases);

    let help = korean(&case, &[os("help")], b"");
    assert_eq!(help.exit_code, Some(0));
    assert!(help.stderr.is_empty(), "{}", text_of(&case, &help.stderr));
    let said = text_of(&case, &help.stdout);
    assert!(
        said.starts_with("사용법: hbs [--lang en|ko] <명령>\n"),
        "{said}"
    );
    assert_eq!(english_prose(&said), Vec::<String>::new(), "{said}");

    // The hand input of the language fixture: an `engine.initialize`, a notification of a
    // method the engine does not take, an `engine.shutdown`.
    let input = include_str!("../../../../fixtures/s7/control/language.input.jsonl");
    let engine = korean(&case, &[os("engine")], input.as_bytes());
    assert_eq!(engine.exit_code, Some(0));
    let said = text_of(&case, &engine.stderr);
    assert!(said.starts_with("hbs: 엔진 제어: "), "{said}");
    assert_eq!(english_prose(&said), Vec::<String>::new(), "{said}");
}
