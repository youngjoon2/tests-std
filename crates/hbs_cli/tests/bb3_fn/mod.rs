//! Package BB3-FIX-FN (the third black-box review, FN-F2, FN-F6, FN-F7, FN-F9 and judgment J96),
//! through the real `hbs.exe`: the end code of the engine mode whose last answer cannot be
//! written, the end of the input after a start refused before its run folder and after a last
//! line cut by that end, the engine's line of a control line that is not UTF-8, `hbs help` with an
//! argument, and the paths of a failed `hbs export`. Each test names the change it catches.

use crate::support::{self, PROGRAM, Simulator, case_folder, supervised};
use hbs_testkit::{Bounded, run_bounded, run_closed_stdout};
use hbs_wire::{control as c, device::Body};
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};

/// The hand handshake: the client's `engine.initialize` and `engine.shutdown` lines, and the
/// engine's answers.
const HANDSHAKE: &str = include_str!("../../../../fixtures/s3/control/c_handshake.transcript");
/// The hand transcript whose second client line is a start.
const STOP: &str = include_str!("../../../../fixtures/s3/control/c_stop.transcript");
/// The three language selections: none (English), English, Korean.
const LANGS: [Option<&str>; 3] = [None, Some("en"), Some("ko")];

/// The `n`th line of `transcript` after `prefix` (`> ` the client's, `< ` the engine's).
fn line(transcript: &'static str, prefix: &str, n: usize) -> &'static str {
    transcript
        .lines()
        .filter_map(|line| line.strip_prefix(prefix))
        .nth(n)
        .unwrap()
}

/// The arguments of `hbs.exe` with the `--lang` selection and then `args`.
fn with_lang(lang: Option<&str>, args: &[&str]) -> Vec<OsString> {
    let mut all = Vec::<OsString>::new();
    if let Some(code) = lang {
        all.extend(["--lang".into(), code.into()]);
    }
    all.extend(args.iter().map(OsString::from));
    all
}

/// The words of `english` without a selection and with `en`, of `korean` with `ko`.
fn pick(lang: Option<&str>, english: String, korean: String) -> String {
    if lang == Some("ko") { korean } else { english }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// The engine's answers, masked as the hand transcripts are.
fn answers(stdout: &[u8]) -> Vec<String> {
    text(stdout)
        .lines()
        .map(|line| c::mask_transcript_line(line).unwrap())
        .collect()
}

/// The real `hbs.exe engine` (cargo's) with `input` on its input, which then closes.
fn engine(input: &[u8], lang: Option<&str>) -> Bounded {
    support::assert_user_place_holds_nothing();
    run_bounded(
        Path::new(env!("CARGO_BIN_EXE_hbs")),
        &with_lang(lang, &["engine"]),
        &case_folder(),
        input,
        PROGRAM,
    )
}

/// FN-F2 (`hbs_cli.md` 22.5: the control output that cannot be written is 2, J73): the read end
/// of the engine's stdout is gone before its input comes, so its answer to the hand
/// `engine.initialize` cannot be written; the input then ends with nothing held. The engine says
/// the write's fault on stderr in the chosen language and ends with 2, whichever comes first to
/// it: the fault of the write, or the end of its input with the fault left in the last answer's
/// receipt. Catches the receipt's failure dropped (before the fix: 0 and no line when the end of
/// the input came first, the usual order), and a cause line lost or in the other language.
#[test]
fn the_last_answer_the_engine_cannot_write_ends_it_with_2() {
    if supervised("bb3_fn::the_last_answer_the_engine_cannot_write_ends_it_with_2") {
        return;
    }
    let initialize = format!("{}\n", line(HANDSHAKE, "> ", 0));
    for lang in LANGS {
        support::assert_user_place_holds_nothing();
        let ended = run_closed_stdout(
            Path::new(env!("CARGO_BIN_EXE_hbs")),
            &with_lang(lang, &["engine"]),
            &case_folder(),
            initialize.as_bytes(),
            PROGRAM,
        );
        let stderr = text(&ended.stderr);
        assert_eq!(ended.exit_code, Some(2), "{lang:?}: {stderr}");
        let cause = pick(
            lang,
            "hbs: Engine control: Unavailable (Engine raw text: stdout · ".into(),
            "hbs: 엔진 제어: 쓸 수 없음(엔진 원문: stdout · ".into(),
        );
        assert!(stderr.starts_with(&cause), "{lang:?}: {stderr}");
        // One fault, said once: the write's. Its excerpt is the answer it could not write, the
        // hand handshake's answer (the frame as written, its LF included).
        assert_eq!(stderr.matches(&cause).count(), 1, "{lang:?}: {stderr}");
        let start = stderr
            .find('{')
            .unwrap_or_else(|| panic!("{lang:?}: {stderr}"));
        let end = start + stderr[start..].find('\n').unwrap();
        assert_eq!(
            c::mask_transcript_line(&stderr[start..end]).unwrap(),
            line(HANDSHAKE, "< ", 0),
            "{lang:?}: {stderr}"
        );
    }
}

/// J96 2 (J73): a start the run worker refuses before its run folder holds nothing, so the end
/// of the input right after it ends the engine with 0, however the end and the refusal meet. The
/// client sends the hand handshake and a start of a test file that is not there, and closes its
/// input at once. The engine answers both (the start with `not_started`, `load`), makes no run
/// folder and ends with 0 and nothing on stderr but the run's own line for the missing file.
/// Catches the pending start taken as a held run (before the fix: 2 when the end of the input
/// came before the refusal, the usual order), and a refused start whose answer is lost.
#[test]
fn a_start_refused_before_its_folder_holds_nothing_at_the_end_of_the_input() {
    if supervised("bb3_fn::a_start_refused_before_its_folder_holds_nothing_at_the_end_of_the_input")
    {
        return;
    }
    support::assert_user_place_holds_nothing();
    let case = case_folder();
    let executable = support::frozen_install(&case.join("install"), Simulator::Real);
    let project = support::project(&case.join("project"));
    let output = case.join("runs");
    let original = hbs_rpc::Message::parse(line(STOP, "> ", 1).as_bytes()).unwrap();
    let params = original.field("params").unwrap();
    let mut start = c::Start::decode(params).unwrap().value;
    start.tests[0].path = "tests/없는 테스트.hbt".into();
    start.profile_chain[0].path = "duts/board_a.dut.toml".into();
    start.output_parent = output.to_str().unwrap().into();
    let request = original
        .raw()
        .replace(params.get(), start.encode().unwrap().get());
    let input = format!("{}\n{request}\n", line(STOP, "> ", 0));
    let gone = fs::read(project.join("tests/없는 테스트.hbt"))
        .unwrap_err()
        .to_string();
    for lang in LANGS {
        let ended = run_bounded(
            &executable,
            &with_lang(lang, &["engine"]),
            &project,
            input.as_bytes(),
            PROGRAM,
        );
        let stderr = text(&ended.stderr);
        assert_eq!(ended.exit_code, Some(0), "{lang:?}: {stderr}");
        assert_eq!(
            stderr,
            pick(
                lang,
                format!("hbs: tests/없는 테스트.hbt: could not read file: OS raw text: {gone}\n"),
                format!("hbs: tests/없는 테스트.hbt: 파일을 읽지 못했다: 운영체제 원문: {gone}\n"),
            ),
            "{lang:?}"
        );
        let stdout = text(&ended.stdout);
        let lines: Vec<&str> = stdout.lines().collect();
        assert_eq!(lines.len(), 2, "{lang:?}: {stdout}");
        assert_eq!(
            c::mask_transcript_line(lines[0]).unwrap(),
            line(STOP, "< ", 0),
            "{lang:?}"
        );
        let answer = hbs_rpc::Message::parse(lines[1].as_bytes()).unwrap();
        let reply = c::StartReply::decode(answer.field("result").unwrap())
            .unwrap()
            .value;
        assert!(
            matches!(
                &reply,
                c::StartReply::NotStarted(c::NotStarted {
                    reason: c::RefusalData::Load { .. },
                    ..
                })
            ),
            "{lang:?}: {stdout}"
        );
        assert!(!output.exists(), "{lang:?}");
    }
}

/// J96 1 (`hbs_cli.md` 22.5): an input that ends inside its last line while the engine holds
/// nothing is the control side's end: the engine says the cut line on stderr (the transport's
/// words, the line as its excerpt) and ends with 0, after answering the hand handshake. Catches
/// the cut line taken as a fault of the channel (2), the line not said, and a cut line answered
/// as a request.
#[test]
fn a_last_line_cut_by_the_end_of_the_input_is_said_and_ends_with_0() {
    if supervised("bb3_fn::a_last_line_cut_by_the_end_of_the_input_is_said_and_ends_with_0") {
        return;
    }
    // The first half of the hand `engine.shutdown` line, without its LF.
    let shutdown = line(HANDSHAKE, "> ", 1);
    let cut = &shutdown[..shutdown.len() / 2];
    let input = format!("{}\n{cut}", line(HANDSHAKE, "> ", 0));
    for lang in LANGS {
        let ended = engine(input.as_bytes(), lang);
        let stderr = text(&ended.stderr);
        assert_eq!(ended.exit_code, Some(0), "{lang:?}: {stderr}");
        assert_eq!(
            answers(&ended.stdout),
            [line(HANDSHAKE, "< ", 0)],
            "{lang:?}"
        );
        assert_eq!(
            stderr,
            pick(
                lang,
                format!(
                    "hbs: Engine control: Unavailable (Engine raw text: stdin · EOF before LF · {cut})\n"
                ),
                format!("hbs: 엔진 제어: 쓸 수 없음(엔진 원문: stdin · EOF before LF · {cut})\n"),
            ),
            "{lang:?}"
        );
    }
}

/// FN-F9 (J96 5, the manual's 「hbs engine」 and `hbs_cli.md` 22.5): a control line that is not
/// UTF-8 is said with its bytes in hex after the separator ` · ` the other parts have, and ends
/// the engine with 2. Catches the hex written straight after the detail (before the fix).
#[test]
fn a_control_line_that_is_not_utf8_is_said_in_hex_after_its_separator() {
    if supervised("bb3_fn::a_control_line_that_is_not_utf8_is_said_in_hex_after_its_separator") {
        return;
    }
    let mut input = format!("{}\n", line(HANDSHAKE, "> ", 0)).into_bytes();
    input.extend_from_slice(&[0xff, 0xfe, 0x41, b'\n']);
    for lang in LANGS {
        let ended = engine(&input, lang);
        let stderr = text(&ended.stderr);
        assert_eq!(ended.exit_code, Some(2), "{lang:?}: {stderr}");
        let head = pick(
            lang,
            "hbs: Engine control: Unavailable (Engine raw text: decode JSON-RPC · ".into(),
            "hbs: 엔진 제어: 쓸 수 없음(엔진 원문: decode JSON-RPC · ".into(),
        );
        assert!(stderr.starts_with(&head), "{lang:?}: {stderr}");
        assert!(stderr.ends_with(" · ff fe 41)\n"), "{lang:?}: {stderr}");
        assert_eq!(stderr.lines().count(), 1, "{lang:?}: {stderr}");
    }
}

/// The usage line of `run` (`hbs_cli.md` 3.1), the line after a usage error of a command without
/// its own (the manual's 「사용법 오류」).
fn run_usage(lang: Option<&str>) -> String {
    pick(
        lang,
        "Usage: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated | --bench <file> --arm <permit id>) --out <folder> [--test <id or title>]... [--tag <tag>]... [--image <name>=<path>]... [--require verified] | --suite <suite file> [--dut <file.dut.toml>]... (--simulated | --bench <file> --arm <permit id>) --out <folder> [--image <name>=<path>]... [--require verified]".into(),
        "사용법: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated | --bench <파일> --arm <허가 id>) --out <폴더> [--test <id 또는 제목>]... [--tag <태그>]... [--image <이름>=<경로>]... [--require verified] | --suite <묶음 파일> [--dut <file.dut.toml>]... (--simulated | --bench <파일> --arm <허가 id>) --out <폴더> [--image <이름>=<경로>]... [--require verified]".into(),
    )
}

/// FN-F6 (the manual's 「사용법 오류」: `{인자}` is the argument not taken): `hbs help extra` and
/// `hbs --help extra` are usage errors that name `extra`, with the usage line of `run`, nothing
/// on stdout and code 2. Catches the command `help` named as the argument (before the fix), and
/// an argument after `help` that is taken.
#[test]
fn help_with_an_argument_names_that_argument() {
    if supervised("bb3_fn::help_with_an_argument_names_that_argument") {
        return;
    }
    for lang in LANGS {
        for word in ["help", "--help"] {
            let ran = run_bounded(
                Path::new(env!("CARGO_BIN_EXE_hbs")),
                &with_lang(lang, &[word, "extra"]),
                &case_folder(),
                b"",
                PROGRAM,
            );
            assert_eq!(ran.exit_code, Some(2), "{lang:?} {word}");
            assert!(ran.stdout.is_empty(), "{lang:?} {word}");
            assert_eq!(
                text(&ran.stderr),
                format!(
                    "{}\n{}\n",
                    pick(
                        lang,
                        "hbs: unknown argument: extra".into(),
                        "hbs: 알 수 없는 인자: extra".into()
                    ),
                    run_usage(lang)
                ),
                "{lang:?} {word}"
            );
        }
    }
}

/// `hbs export <folder> --format csv` in `cwd` with the `--lang` selection.
fn export(cwd: &Path, folder: &str, lang: Option<&str>) -> Bounded {
    run_bounded(
        Path::new(env!("CARGO_BIN_EXE_hbs")),
        &with_lang(lang, &["export", folder, "--format", "csv"]),
        cwd,
        b"",
        PROGRAM,
    )
}

/// FN-F7 (the manual's 「hbs export」: the paths in `{원인}` are spelled as the command gave them):
/// a folder without its record names the record as `<folder>\run.jsonl`, and a record whose test
/// file has no copy names the copy as `<parent of the folder>\inputs\<hex>`, both relative as
/// given, in either language, with code 2. Catches the absolute paths of before the fix.
#[test]
fn an_export_that_cannot_read_names_its_paths_as_given() {
    if supervised("bb3_fn::an_export_that_cannot_read_names_its_paths_as_given") {
        return;
    }
    let cwd = case_folder();
    let hex = "f58db699d50e4b9772a7039229f28206b4c6e326d81ffbf209bfc9053270b755";
    let folder: PathBuf = cwd.join("runs").join("r");
    fs::create_dir_all(&folder).unwrap();
    fs::copy(
        support::in_repository("fixtures/s1/runs/no_verdict.run.jsonl"),
        folder.join("run.jsonl"),
    )
    .unwrap();
    let missing = fs::File::open(cwd.join(r"runs\nothere\run.jsonl"))
        .unwrap_err()
        .to_string();
    let no_copy = fs::File::open(cwd.join(r"runs\inputs").join(hex))
        .unwrap_err()
        .to_string();
    for lang in LANGS {
        let ran = export(&cwd, r"runs\nothere", lang);
        assert_eq!(ran.exit_code, Some(2), "{lang:?}");
        assert!(ran.stdout.is_empty(), "{lang:?}");
        assert_eq!(
            text(&ran.stderr),
            pick(
                lang,
                format!(
                    "hbs export · runs\\nothere · runs\\nothere\\run.jsonl: could not read: Engine raw text: {missing}\n"
                ),
                format!(
                    "hbs export · runs\\nothere · runs\\nothere\\run.jsonl: 읽지 못했다: 엔진 원문: {missing}\n"
                ),
            ),
            "{lang:?}"
        );
        let ran = export(&cwd, r"runs\r", lang);
        assert_eq!(ran.exit_code, Some(2), "{lang:?}");
        assert_eq!(
            text(&ran.stderr),
            pick(
                lang,
                format!(
                    "hbs export · runs\\r · Input sha256:{hex}: runs\\inputs\\{hex}: could not read: Engine raw text: {no_copy}\n"
                ),
                format!(
                    "hbs export · runs\\r · 입력 sha256:{hex} · runs\\inputs\\{hex}: 읽지 못했다: 엔진 원문: {no_copy}\n"
                ),
            ),
            "{lang:?}"
        );
    }
}
