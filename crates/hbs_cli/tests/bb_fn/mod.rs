//! Package BB-FN (judgment BB-X, the command line's share), through the real `hbs.exe`: the exit
//! code of the engine mode that lost its control to a fault of the channel (BB-X-1) or met a
//! protocol it does not speak (review C-F9), and the note of `hbs export` on a record that ends
//! without its tail line (BB-X-2). Each test names the change it catches.

use crate::support::{self, PROGRAM, case_folder, supervised};
use hbs_testkit::{Bounded, run_bounded};
use hbs_wire::device::Body;
use std::{ffi::OsString, fs, path::Path};

/// The hand handshake: the client's `engine.initialize` and `engine.shutdown` lines, and the
/// engine's answers.
const HANDSHAKE: &str = include_str!("../../../../fixtures/s3/control/c_handshake.transcript");
const NOT_JSON: &str = "this line is not JSON";

/// The `n`th line of the hand handshake after `prefix` (`> ` the client's, `< ` the engine's).
fn handshake(prefix: &str, n: usize) -> &'static str {
    HANDSHAKE
        .lines()
        .filter_map(|line| line.strip_prefix(prefix))
        .nth(n)
        .unwrap()
}

/// The real `hbs.exe engine` with the `--lang` selection, given `lines` on its input (which
/// then closes), after the check of this PC's user pack place.
fn engine(lines: &[&str], lang: Option<&str>) -> Bounded {
    support::assert_user_place_holds_nothing();
    let mut args = Vec::<OsString>::new();
    if let Some(code) = lang {
        args.extend(["--lang".into(), code.into()]);
    }
    args.push("engine".into());
    let input: String = lines.iter().map(|line| format!("{line}\n")).collect();
    run_bounded(
        Path::new(env!("CARGO_BIN_EXE_hbs")),
        &args,
        &case_folder(),
        input.as_bytes(),
        PROGRAM,
    )
}

/// The engine's answers, masked as the hand transcripts are.
fn answers(stdout: &[u8]) -> Vec<String> {
    String::from_utf8(stdout.to_vec())
        .unwrap()
        .lines()
        .map(|line| hbs_wire::control::mask_transcript_line(line).unwrap())
        .collect()
}

/// BB-X-1: an engine mode whose control channel brings a line it cannot take (no JSON before
/// and after `engine.initialize`, a reply nothing asked for) loses its control, says the fault on
/// stderr in the chosen language, answers nothing more (not the `engine.shutdown` that follows)
/// and ends with 2, as `hbs_cli.md` 22.4 and the manual's 「hbs engine」 say for a control error
/// and as a protocol mismatch ends. The hand handshake (initialize, shutdown) still ends with 0
/// and both answers. Catches: an engine that ends 0 after a channel fault (before the fix), one
/// that ends 2 after a normal shutdown, one that goes on serving after the fault, and a cause
/// line that is lost or not in the chosen language.
#[test]
fn a_control_line_the_engine_cannot_take_ends_it_with_2_and_a_shutdown_with_0() {
    if supervised(
        "bb_fn::a_control_line_the_engine_cannot_take_ends_it_with_2_and_a_shutdown_with_0",
    ) {
        return;
    }
    let initialize = handshake("> ", 0);
    let shutdown = handshake("> ", 1);
    let initialized = handshake("< ", 0).to_owned();
    // The engine's own answer to the hand shutdown, given back to it: a reply to a request the
    // engine never sent (`hbs_cli.md` 22.5, a line it cannot take while its input stays open).
    let unasked_reply = handshake("< ", 1);
    let not_json = (
        "hbs: Engine control: Unavailable (Transport message: decode JSON-RPC · ".to_owned(),
        "hbs: 엔진 제어: 쓸 수 없음(통신 원문: decode JSON-RPC · ".to_owned(),
    );
    // The transport's words of the fault (`hbs_rpc`'s `Error::said`, FU3-ENG F4) end with the
    // line it could not take, its excerpt, as the app's do.
    let unasked = (
        format!(
            "hbs: Engine control: Unavailable (Transport message: match response · response has no outstanding request · {unasked_reply})\n"
        ),
        format!(
            "hbs: 엔진 제어: 쓸 수 없음(통신 원문: match response · response has no outstanding request · {unasked_reply})\n"
        ),
    );
    let faults = [
        (
            "no JSON before initialize",
            vec![NOT_JSON, initialize, shutdown],
            vec![],
            not_json.clone(),
        ),
        (
            "no JSON after initialize",
            vec![initialize, NOT_JSON, shutdown],
            vec![initialized.clone()],
            not_json,
        ),
        (
            "a reply nothing asked for",
            vec![initialize, unasked_reply, shutdown],
            vec![initialized.clone()],
            unasked,
        ),
    ];
    for (case, lines, expected, (english, korean)) in faults {
        for lang in [None, Some("en"), Some("ko")] {
            let ended = engine(&lines, lang);
            let stderr = String::from_utf8(ended.stderr).unwrap();
            assert_eq!(ended.exit_code, Some(2), "{case}, {lang:?}: {stderr}");
            assert_eq!(answers(&ended.stdout), expected, "{case}, {lang:?}");
            let cause = if lang == Some("ko") {
                &korean
            } else {
                &english
            };
            assert!(
                stderr.starts_with(cause.as_str()),
                "{case}, {lang:?}: {stderr}"
            );
            assert!(stderr.ends_with(")\n"), "{case}, {lang:?}: {stderr}");
            assert_eq!(stderr.lines().count(), 1, "{case}, {lang:?}: {stderr}");
        }
    }
    for lang in [None, Some("en"), Some("ko")] {
        let ended = engine(&[initialize, shutdown], lang);
        let stderr = String::from_utf8(ended.stderr).unwrap();
        assert_eq!(ended.exit_code, Some(0), "shutdown, {lang:?}: {stderr}");
        assert_eq!(
            answers(&ended.stdout),
            [initialized.clone(), handshake("< ", 1).to_owned()],
            "shutdown, {lang:?}"
        );
        assert!(stderr.is_empty(), "shutdown, {lang:?}: {stderr}");
    }
}

/// `hbs_cli.md` 22.5: an `engine.initialize` of a protocol the engine does not speak is answered
/// `protocol_mismatch`, and the engine ends with 2 and nothing on stderr, answering nothing more
/// (not the `engine.shutdown` that follows). The protocol is the hand handshake's with another
/// number. Catches (review C-F9): the mismatch taken as a closed session (0, the judgment not
/// told of it), an engine that goes on serving after it, another answer, a line on stderr.
#[test]
fn a_protocol_mismatch_ends_the_engine_with_2_and_answers_nothing_more() {
    if supervised("bb_fn::a_protocol_mismatch_ends_the_engine_with_2_and_answers_nothing_more") {
        return;
    }
    // The hand handshake's `engine.initialize` with its params encoded by the wire again, of a
    // protocol number the engine does not speak.
    let initialize = hbs_rpc::Message::parse(handshake("> ", 0).as_bytes()).unwrap();
    let params = initialize.field("params").unwrap();
    let mut body = hbs_wire::control::Initialize::decode(params).unwrap().value;
    assert_eq!(body.protocol, hbs_wire::control::CONTROL_PROTOCOL);
    body.protocol = 999;
    let other = initialize
        .raw()
        .replace(params.get(), body.encode().unwrap().get());
    assert_ne!(other, initialize.raw());
    let shutdown = handshake("> ", 1);
    for lang in [None, Some("en"), Some("ko")] {
        let ended = engine(&[&other, shutdown], lang);
        let stderr = String::from_utf8(ended.stderr).unwrap();
        assert_eq!(ended.exit_code, Some(2), "{lang:?}: {stderr}");
        assert!(stderr.is_empty(), "{lang:?}: {stderr}");
        let stdout = String::from_utf8(ended.stdout).unwrap();
        let lines: Vec<&str> = stdout.lines().collect();
        assert_eq!(lines.len(), 1, "{lang:?}: {stdout}");
        let answer = hbs_rpc::Message::parse(lines[0].as_bytes()).unwrap();
        assert!(
            matches!(&answer.kind, hbs_rpc::MessageKind::Response { id: hbs_rpc::Id::String(id), is_error: true } if id == "rpc:1"),
            "{lang:?}: {stdout}"
        );
        let error = hbs_wire::control::ErrorObject::decode(answer.field("error").unwrap())
            .unwrap()
            .value;
        assert_eq!(
            error.data.kind,
            hbs_wire::Known::Known(hbs_wire::control::ErrorKind::ProtocolMismatch),
            "{lang:?}: {stdout}"
        );
    }
}

/// A run folder `<cwd>/<name>` holding `record` without its last line (the tail; the LF before
/// it stays), and in `<cwd>/inputs` the run's copy of `test` named by its digest `hex`.
fn without_tail(cwd: &Path, name: &str, record: &str, test: &str, hex: &str) {
    let folder = cwd.join(name);
    let inputs = cwd.join("inputs");
    fs::create_dir_all(&folder).unwrap();
    fs::create_dir_all(&inputs).unwrap();
    fs::copy(support::in_repository(test), inputs.join(hex)).unwrap();
    let whole = fs::read_to_string(support::in_repository(record)).unwrap();
    let tail = whole.lines().last().unwrap();
    let cut = whole.strip_suffix(&format!("{tail}\n")).unwrap();
    assert!(cut.ends_with('\n'));
    // The line taken is the tail: the whole record folds complete, the cut one incomplete.
    fs::write(folder.join("run.jsonl"), &whole).unwrap();
    assert!(
        hbs_run_store::fold_run(&folder).unwrap().result.complete,
        "{record}"
    );
    fs::write(folder.join("run.jsonl"), cut).unwrap();
    assert!(
        !hbs_run_store::fold_run(&folder).unwrap().result.complete,
        "{record}"
    );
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

/// The note on stderr for the record of `folder` whose last line, `last`, is not its tail.
fn no_tail_note(folder: &str, last: u64, lang: Option<&str>) -> String {
    let record = Path::new(folder).join("run.jsonl");
    if lang == Some("ko") {
        format!(
            "hbs export · {folder} · {}:{last}: 기록 미완: 기록이 꼬리 줄 없이 이 줄에서 끝났다. 모든 줄을 내보냈다\n",
            record.display()
        )
    } else {
        format!(
            "hbs export · {folder} · {}:{last}: incomplete record: the record ends with this line, without its tail line; all its lines are exported\n",
            record.display()
        )
    }
}

/// BB-X-2: a record whose lines are all whole but whose tail line is missing (the writer
/// stopped between two lines) is exported, in each of the three formats and either language,
/// with the same exit code 0 and the same bytes as before, and now with a note on stderr like
/// the torn line's (`torn_note`): the record, its last line, `incomplete record` / `기록 미완`.
/// The bytes are hand references: the no-verdict record's export of an incomplete run
/// (`torn-tail.csv` of the torn-line test, the JUnit `no-tail.xml` written here, the line
/// report's header row alone), and the line report of `rails` (`LINES_RAILS`), whose rows are
/// those of the complete record: the line report carries no run row, so before the fix nothing
/// at all said that this run is incomplete. Catches: no note (before the fix), a note in one
/// format only, a note in the wrong language or naming another line, another exit code, and
/// bytes that change with the note.
#[test]
fn a_record_without_its_tail_is_exported_with_a_note_that_it_is_incomplete() {
    if supervised("bb_fn::a_record_without_its_tail_is_exported_with_a_note_that_it_is_incomplete")
    {
        return;
    }
    let cwd = case_folder();
    without_tail(
        &cwd,
        "no-tail",
        "fixtures/s1/runs/no_verdict.run.jsonl",
        "fixtures/s1/project/tests/no_verdict.hbt",
        "f58db699d50e4b9772a7039229f28206b4c6e326d81ffbf209bfc9053270b755",
    );
    without_tail(
        &cwd,
        "rails",
        "fixtures/s9/measurements/rails.run.jsonl",
        "fixtures/s9/measurements/rails.hbt",
        "e2f088cbd2776c5e3929951ea3876f1b7d37fe6f42d5a4b60690e20ec0d1bb26",
    );
    // The hand references are of export version 2 and line report version 1: this version adds
    // its columns (SLOT-N2: no warning and no note here).
    let v3 = hbs_record::fixtures::export_v3_of_v2;
    let lines_v2 = |v1| hbs_record::fixtures::line_export_v2_of_v1(v1, &[]);
    let cases: [(&str, u64, &str, String); 4] = [
        (
            "no-tail",
            12,
            "csv",
            v3(include_str!("../../../../fixtures/s7/export/torn-tail.csv")),
        ),
        ("no-tail", 12, "junit", v3(include_str!("no-tail.xml"))),
        (
            "no-tail",
            12,
            "csv-lines",
            lines_v2(hbs_record::fixtures::LINES_NONE),
        ),
        (
            "rails",
            31,
            "csv-lines",
            lines_v2(hbs_record::fixtures::LINES_RAILS),
        ),
    ];
    for (folder, last, format, expected) in cases {
        for lang in [None, Some("en"), Some("ko")] {
            let context = format!("{folder} {format} {lang:?}");
            let output = export(&cwd, folder, format, lang);
            let stderr = String::from_utf8(output.stderr).unwrap();
            assert_eq!(output.exit_code, Some(0), "{context}: {stderr}");
            assert_eq!(
                String::from_utf8(output.stdout).unwrap(),
                expected,
                "{context}"
            );
            assert_eq!(stderr, no_tail_note(folder, last, lang), "{context}");
        }
    }
}
