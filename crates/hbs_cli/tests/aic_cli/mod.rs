//! Package AIC-CLI, through the real `hbs.exe`: `hbs export` of a record whose header says an AI
//! operation started the run (`started_by`, contract 59, 8) tells so on stderr in one line, the
//! results view's row after the head of the other export notes (`hbs_cli.md`, 「시작한 쪽의
//! 알림」). The bytes on stdout and the exit code stay those of the same record without the
//! member. The records are the hand record `operator.run.jsonl` of version 4 with a member of the
//! hand file `started-by.cases` in its header, where the writer puts it (after `packs`, before
//! the line's `source`). No simulator runs. Each test names the change it catches.

use crate::support::{PROGRAM, case_folder, supervised};
use hbs_testkit::{Bounded, run_bounded};
use std::{ffi::OsString, fs, path::Path};

/// The hand record of version 4 without `started_by` (package FX-ASK1), its test and the digest
/// the record names that test by.
const RECORD: &str = include_str!("../../../../fixtures/s9/operator/operator.run.jsonl");
const TEST: &[u8] = include_bytes!("../../../../fixtures/s9/operator/operator.hbt");
const TEST_DIGEST: &str = "c2f300169a58e5e9aa1369359243b52866552e66657fee3cc9a69936a1b50625";

/// The hand record of package AIC-R whose header holds the member of the case `claude`.
const AGENT_STARTED: &str =
    include_str!("../../../../fixtures/s10/control/agent-started.run.jsonl");

/// The hand members: per line the run folder's name and the member as the writer puts it in a
/// header (its key, a colon, its JSON text).
const CASES: &str = include_str!("started-by.cases");

/// The lines of `RECORD`; the last is its tail line.
const LINES: usize = 16;

/// The three formats of `hbs export`.
const FORMATS: [&str; 3] = ["junit", "csv", "csv-lines"];

/// No `--lang`, English, Korean.
const LANGS: [Option<&str>; 3] = [None, Some("en"), Some("ko")];

/// The member of the case `name` in `started-by.cases`: its key, a colon, its JSON text.
fn member(name: &str) -> &'static str {
    let mut lines = CASES.lines();
    assert_eq!(lines.next(), Some("hbs-aic-cli-started-by 1"));
    lines
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| line.split_once(' '))
        .find(|(case, _)| *case == name)
        .map(|(_, member)| member)
        .unwrap_or_else(|| panic!("no case {name} in started-by.cases"))
}

/// The JSON text of the member of the case `name`, as the record holds it.
fn member_text(name: &str) -> &'static str {
    member(name).split_once(':').unwrap().1
}

/// `RECORD` with the member of the case `name` in its header, before the header's last member
/// (the line's `source`).
fn with_started_by(name: &str) -> String {
    let (header, rest) = RECORD.split_once('\n').unwrap();
    let (head, last) = header.rsplit_once(',').unwrap();
    format!("{head},{},{last}\n{rest}", member(name))
}

/// The tail line of `RECORD`.
fn tail() -> &'static str {
    assert_eq!(RECORD.lines().count(), LINES);
    RECORD.lines().last().unwrap()
}

/// `record` without its tail line (the LF before it stays): every line whole, no tail; the last
/// line is line 15.
fn without_tail(record: &str) -> String {
    record
        .strip_suffix(&format!("{}\n", tail()))
        .unwrap()
        .to_owned()
}

/// `record` without its tail line, then the first 23 bytes of the tail as it was being written:
/// line 16 is torn.
fn torn(record: &str) -> String {
    format!("{}{}", without_tail(record), &tail()[..23])
}

/// A run folder `<cwd>/<name>` holding `record`, and in `<cwd>/inputs` the run's copy of the
/// test when `input` is true.
fn place(cwd: &Path, name: &str, record: &str, input: bool) {
    let folder = cwd.join(name);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("run.jsonl"), record).unwrap();
    if input {
        let inputs = cwd.join("inputs");
        fs::create_dir_all(&inputs).unwrap();
        fs::write(inputs.join(TEST_DIGEST), TEST).unwrap();
    }
}

/// `hbs export <folder> --format <format>` in `cwd` with the `--lang` selection.
fn export(cwd: &Path, folder: &str, format: &str, lang: Option<&str>) -> Bounded {
    let mut args = Vec::<OsString>::new();
    if let Some(code) = lang {
        args.extend(["--lang".into(), code.into()]);
    }
    args.extend(["export", folder, "--format", format].map(OsString::from));
    run_bounded(
        Path::new(env!("CARGO_BIN_EXE_hbs")),
        &args,
        cwd,
        b"",
        PROGRAM,
    )
}

fn text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap()
}

/// The line on stderr that says who started the run of `folder`, written by hand: the export
/// head and the words of the results view's row in the chosen language (English without
/// `--lang`).
fn started_note(folder: &str, (english, korean): (&str, &str), lang: Option<&str>) -> String {
    let words = if lang == Some("ko") { korean } else { english };
    format!("hbs export · {folder} · {words}\n")
}

/// The note of a record of `folder` whose last line, 15, is not its tail (package BB-FN).
fn no_tail_note(folder: &str, lang: Option<&str>) -> String {
    let record = Path::new(folder).join("run.jsonl");
    if lang == Some("ko") {
        format!(
            "hbs export · {folder} · {}:15: 기록 미완: 기록이 꼬리 줄 없이 이 줄에서 끝났다. 모든 줄을 내보냈다\n",
            record.display()
        )
    } else {
        format!(
            "hbs export · {folder} · {}:15: incomplete record: the record ends with this line, without its tail line; all its lines are exported\n",
            record.display()
        )
    }
}

/// The note of a record of `folder` whose line 16 is torn after 23 bytes (judgment D-11).
fn torn_note(folder: &str, lang: Option<&str>) -> String {
    let record = Path::new(folder).join("run.jsonl");
    if lang == Some("ko") {
        format!(
            "hbs export · {folder} · {}:16: 기록 미완: 마지막 줄이 줄바꿈 없이 끝났다(23바이트, 내보내지 않음). 그 앞의 온전한 줄까지 내보냈다\n",
            record.display()
        )
    } else {
        format!(
            "hbs export · {folder} · {}:16: incomplete record: the last line ends without its line feed (23 bytes, not exported); the whole lines before it are exported\n",
            record.display()
        )
    }
}

/// The words of the case `claude` (`asked`).
const CLAUDE: (&str, &str) = (
    "Started · AI agent · Claude · Allowed",
    "시작 · AI 에이전트 · Claude · 허용됨",
);

/// Acceptance 1 and 2: the hand record with each agent and each approval as its `started_by`
/// is exported in the three formats with the bytes and the exit code of the same record
/// without the member (exit 0), and with one line on stderr: `hbs export · <folder> · Started ·
/// AI agent · <name> · <approval>` / `… 시작 · AI 에이전트 · <이름> · <승인>`, the approval in the
/// words of the AI operation approval axis, in the chosen language (English without `--lang`).
/// The record without the member has no line. The member stands where the hand header of AIC-R
/// has it. Catches: no line (before the change), a line in one format only, in the other
/// language, with the spelling of the agent or of the approval for its word, with another head
/// than the other export notes; a line for a record without the member (a person or the
/// command line named); a member that changes the bytes or the exit code.
#[test]
fn a_record_an_ai_operation_started_is_exported_as_without_it_and_says_so_on_stderr() {
    if supervised(
        "aic_cli::a_record_an_ai_operation_started_is_exported_as_without_it_and_says_so_on_stderr",
    ) {
        return;
    }
    let (_, last) = RECORD.lines().next().unwrap().rsplit_once(',').unwrap();
    assert!(
        AGENT_STARTED
            .lines()
            .next()
            .unwrap()
            .ends_with(&format!(",{},{last}", member("claude"))),
        "the member stands where the hand header of AIC-R has it"
    );
    let cwd = case_folder();
    place(&cwd, "source", RECORD, true);
    let agents = [
        ("claude", CLAUDE),
        (
            "codex",
            (
                "Started · AI agent · Codex · Always allowed (this conversation)",
                "시작 · AI 에이전트 · Codex · 늘 허용(이 대화)",
            ),
        ),
        (
            "copilot",
            (
                "Started · AI agent · Copilot · Proceeded without approval",
                "시작 · AI 에이전트 · Copilot · 승인 없이 진행",
            ),
        ),
    ];
    for (folder, _) in agents {
        place(&cwd, folder, &with_started_by(folder), true);
    }
    for format in FORMATS {
        for lang in LANGS {
            let source = export(&cwd, "source", format, lang);
            let context = format!("source {format} {lang:?}");
            assert_eq!(source.exit_code, Some(0), "{context}");
            assert!(!source.stdout.is_empty(), "{context}");
            assert_eq!(text(source.stderr.clone()), "", "{context}");
            for (folder, words) in agents {
                let context = format!("{folder} {format} {lang:?}");
                let output = export(&cwd, folder, format, lang);
                assert_eq!(output.exit_code, source.exit_code, "{context}");
                assert_eq!(output.stdout, source.stdout, "{context}");
                assert_eq!(
                    text(output.stderr),
                    started_note(folder, words, lang),
                    "{context}"
                );
            }
        }
    }
}

/// Acceptance 3: a `started_by` this version does not read (another agent, another `by`, another
/// approval, a name outside ASCII, a name with an escape) is exported as the record without the
/// member, and its line is `… · Started · Value unknown to this version <the member's text>` /
/// `… · 시작 · 이 버전이 모르는 값 <원문>`, the text as the record holds it (FB-2). Catches: a
/// member this version does not read that is dropped or shown as a known agent, a line without
/// its text or with the text decoded or re-spelled, the word of the unknown value in the other
/// language.
#[test]
fn a_started_by_this_version_does_not_read_is_its_text_after_the_word_of_an_unknown_value() {
    if supervised(
        "aic_cli::a_started_by_this_version_does_not_read_is_its_text_after_the_word_of_an_unknown_value",
    ) {
        return;
    }
    let cwd = case_folder();
    place(&cwd, "source", RECORD, true);
    let unknown = ["gemini", "person", "always", "hangul", "escape"];
    for folder in unknown {
        place(&cwd, folder, &with_started_by(folder), true);
    }
    for format in FORMATS {
        for lang in LANGS {
            let source = export(&cwd, "source", format, lang);
            assert_eq!(source.exit_code, Some(0), "source {format} {lang:?}");
            for folder in unknown {
                let context = format!("{folder} {format} {lang:?}");
                let output = export(&cwd, folder, format, lang);
                assert_eq!(output.exit_code, source.exit_code, "{context}");
                assert_eq!(output.stdout, source.stdout, "{context}");
                let raw = member_text(folder);
                let words = (
                    format!("Started · Value unknown to this version {raw}"),
                    format!("시작 · 이 버전이 모르는 값 {raw}"),
                );
                assert_eq!(
                    text(output.stderr),
                    started_note(folder, (&words.0, &words.1), lang),
                    "{context}"
                );
            }
        }
    }
}

/// Acceptance 4 (judgment 3, the order): a record with the member that ends without its tail
/// line, or whose last line is torn, is exported as the same record without the member (exit 0,
/// the same bytes) with two lines on stderr: who started the run first (its header), then the
/// note of the incomplete record (where it ends), in the chosen language. Catches: the two
/// notes in the other order, one of them lost when the other is there, a note of the record's
/// end that the member changes, and bytes or an exit code the member changes.
#[test]
fn who_started_the_run_comes_before_the_note_of_an_incomplete_record() {
    if supervised("aic_cli::who_started_the_run_comes_before_the_note_of_an_incomplete_record") {
        return;
    }
    let cwd = case_folder();
    place(&cwd, "no-tail-source", &without_tail(RECORD), true);
    place(
        &cwd,
        "no-tail",
        &without_tail(&with_started_by("claude")),
        true,
    );
    place(&cwd, "torn-source", &torn(RECORD), true);
    place(&cwd, "torn", &torn(&with_started_by("claude")), true);
    for format in FORMATS {
        for lang in LANGS {
            let ends: [(&str, &str, String, String); 2] = [
                (
                    "no-tail",
                    "no-tail-source",
                    no_tail_note("no-tail", lang),
                    no_tail_note("no-tail-source", lang),
                ),
                (
                    "torn",
                    "torn-source",
                    torn_note("torn", lang),
                    torn_note("torn-source", lang),
                ),
            ];
            for (folder, source_folder, end, source_end) in ends {
                let context = format!("{folder} {format} {lang:?}");
                let source = export(&cwd, source_folder, format, lang);
                assert_eq!(source.exit_code, Some(0), "{context}");
                assert_eq!(text(source.stderr.clone()), source_end, "{context}");
                let output = export(&cwd, folder, format, lang);
                assert_eq!(output.exit_code, source.exit_code, "{context}");
                assert_eq!(output.stdout, source.stdout, "{context}");
                assert_eq!(
                    text(output.stderr),
                    format!("{}{end}", started_note(folder, CLAUDE, lang)),
                    "{context}"
                );
            }
        }
    }
}

/// Judgment 3, the path that already ends with an error: a record with the member whose test
/// copy is missing fails as the same record without the member does (exit 2, nothing on
/// stdout) with the one cause line and no line of who started the run. Catches: a note of who
/// started the run beside a failed export, and a failure the member changes.
#[test]
fn a_failed_export_of_a_record_an_ai_operation_started_says_only_its_cause() {
    if supervised(
        "aic_cli::a_failed_export_of_a_record_an_ai_operation_started_says_only_its_cause",
    ) {
        return;
    }
    let cwd = case_folder();
    place(&cwd, "source", RECORD, false);
    place(&cwd, "agent", &with_started_by("claude"), false);
    for format in FORMATS {
        for lang in LANGS {
            let context = format!("{format} {lang:?}");
            let source = export(&cwd, "source", format, lang);
            let output = export(&cwd, "agent", format, lang);
            assert_eq!(source.exit_code, Some(2), "{context}");
            assert_eq!(output.exit_code, Some(2), "{context}");
            assert!(output.stdout.is_empty(), "{context}");
            let source = text(source.stderr);
            let cause = text(output.stderr);
            assert_eq!(cause.lines().count(), 1, "{context}: {cause}");
            let (Some(cause), Some(source)) = (
                cause.strip_prefix("hbs export · agent · "),
                source.strip_prefix("hbs export · source · "),
            ) else {
                panic!("{context}: {cause}");
            };
            assert_eq!(cause, source, "{context}");
        }
    }
}
