use crate::support::{PROGRAM, case_folder, supervised};
use hbs_testkit::run_bounded;
use std::{ffi::OsString, fs, path::Path};
#[test]
fn export_uses_only_the_named_record_and_writes_exact_bytes_to_stdout() {
    if supervised("export::export_uses_only_the_named_record_and_writes_exact_bytes_to_stdout") {
        return;
    }
    let exe = Path::new(env!("CARGO_BIN_EXE_hbs"));
    let root = case_folder();
    let records = root.join("records");
    let cwd = root.join("caller");
    for dir in [&records, &cwd] {
        fs::create_dir(dir).unwrap();
    }
    let other = records.join("zz-other-run");
    fs::create_dir(&other).unwrap();
    fs::write(
        other.join("run.jsonl"),
        include_bytes!("../../../../fixtures/s7/export/bench-end.run.jsonl"),
    )
    .unwrap();
    let folder = records.join("실행 폴더");
    fs::create_dir(&folder).unwrap();
    fs::write(
        folder.join("run.jsonl"),
        include_bytes!("../../../../fixtures/s1/runs/no_verdict.run.jsonl"),
    )
    .unwrap();
    let inputs = records.join("inputs");
    fs::create_dir(&inputs).unwrap();
    let input = inputs.join("f58db699d50e4b9772a7039229f28206b4c6e326d81ffbf209bfc9053270b755");
    fs::write(
        &input,
        include_bytes!("../../../../fixtures/s1/project/tests/no_verdict.hbt"),
    )
    .unwrap();
    for (format, expected) in [
        (
            "csv",
            hbs_record::fixtures::export_v3_of_v2(include_str!(
                "../../../../fixtures/s7/export/no-verdict.csv"
            ))
            .into_bytes(),
        ),
        (
            "junit",
            hbs_record::fixtures::export_v3_of_v2(include_str!(
                "../../../../fixtures/s7/export/no-verdict.xml"
            ))
            .into_bytes(),
        ),
    ] {
        for selection in [None, Some("en"), Some("ko")] {
            let mut args = Vec::<OsString>::new();
            if let Some(code) = selection {
                args.extend(["--lang".into(), code.into()]);
            }
            args.extend([
                OsString::from("export"),
                folder.as_os_str().into(),
                "--format".into(),
                format.into(),
            ]);
            let output = run_bounded(exe, &args, &cwd, b"", PROGRAM);
            assert_eq!(output.exit_code, Some(0), "{:?}", output.stderr);
            assert_eq!(output.stdout, expected);
            assert!(output.stderr.is_empty());
        }
    }
    for missing in [false, true] {
        if missing {
            fs::remove_file(&input).unwrap();
        } else {
            fs::write(&input, b"wrong bytes").unwrap();
        }
        let args = [
            OsString::from("export"),
            folder.as_os_str().into(),
            "--format".into(),
            "csv".into(),
        ];
        let result = run_bounded(exe, &args, &cwd, b"", PROGRAM);
        assert_eq!(result.exit_code, Some(2));
        assert!(result.stdout.is_empty());
        let message = String::from_utf8(result.stderr).unwrap();
        assert!(message.contains("f58db699"), "{message}");
        if !missing {
            assert!(message.contains("digest mismatch"), "{message}");
        }
    }
    for (dir, format) in [("missing", "csv"), ("실행 폴더", "xml")] {
        let args = ["export", dir, "--format", format].map(OsString::from);
        let output = run_bounded(exe, &args, &cwd, b"", PROGRAM);
        assert_eq!(output.exit_code, Some(2));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn bench_record_arm_and_unconfirmed_end_survive_export_to_both_formats() {
    if supervised("export::bench_record_arm_and_unconfirmed_end_survive_export_to_both_formats") {
        return;
    }
    let exe = Path::new(env!("CARGO_BIN_EXE_hbs"));
    let cwd = case_folder();
    let folder = cwd.join("bench-end");
    let inputs = cwd.join("inputs");
    fs::create_dir_all(&folder).unwrap();
    fs::create_dir_all(&inputs).unwrap();
    fs::write(
        inputs.join("80c27d6ecd6855ae41d9b1844966159bcb1d7b2c4abef4d0c68ea29b744db130"),
        include_bytes!("../../../../fixtures/s7/export/bench-end.hbt"),
    )
    .unwrap();
    fs::write(
        folder.join("run.jsonl"),
        include_bytes!("../../../../fixtures/s7/export/bench-end.run.jsonl"),
    )
    .unwrap();
    for (format, expected) in [
        (
            "junit",
            hbs_record::fixtures::export_v3_of_v2(include_str!(
                "../../../../fixtures/s7/export/bench-end.xml"
            ))
            .into_bytes(),
        ),
        (
            "csv",
            hbs_record::fixtures::export_v3_of_v2(include_str!(
                "../../../../fixtures/s7/export/bench-end.csv"
            ))
            .into_bytes(),
        ),
    ] {
        let args = ["export", "bench-end", "--format", format].map(OsString::from);
        let output = run_bounded(exe, &args, &cwd, b"", PROGRAM);
        assert_eq!(
            output.exit_code,
            Some(0),
            "{:?}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&expected)
        );
        assert_eq!(output.stdout, expected);
    }
}

/// The export of a record folder at `folder` (relative to `cwd`) with the `--lang` selection
/// (`None`: no selection).
fn export_in(cwd: &Path, folder: &str, lang: Option<&str>) -> hbs_testkit::Bounded {
    let exe = Path::new(env!("CARGO_BIN_EXE_hbs"));
    let mut args = Vec::<OsString>::new();
    if let Some(code) = lang {
        args.extend(["--lang".into(), code.into()]);
    }
    args.extend(["export", folder, "--format", "csv"].map(OsString::from));
    run_bounded(exe, &args, cwd, b"", PROGRAM)
}

/// FR-FNB-7, FR-VER-12 (judgment D-11): the no-verdict record without its tail and with a
/// last line cut while it was written. The export holds the whole lines as an incomplete run
/// (hand bytes `torn-tail.csv`, export version 2: the profile, its digest and the model of the
/// header on both rows, no evidence for a test without a verdict line), ends with 0 and names
/// the torn line on stderr in the chosen language (English without `--lang`). Before the fix
/// the export ended with 2 and wrote nothing.
#[test]
fn a_record_with_a_torn_last_line_exports_its_whole_lines_as_incomplete() {
    if supervised("export::a_record_with_a_torn_last_line_exports_its_whole_lines_as_incomplete") {
        return;
    }
    let cwd = case_folder();
    let folder = cwd.join("torn");
    let inputs = cwd.join("inputs");
    fs::create_dir_all(&folder).unwrap();
    fs::create_dir_all(&inputs).unwrap();
    fs::write(
        inputs.join("f58db699d50e4b9772a7039229f28206b4c6e326d81ffbf209bfc9053270b755"),
        include_bytes!("../../../../fixtures/s1/project/tests/no_verdict.hbt"),
    )
    .unwrap();
    let whole = include_str!("../../../../fixtures/s1/runs/no_verdict.run.jsonl");
    // Every line but the tail, then the first 23 bytes of the tail as it was being written.
    let tail = whole.lines().last().unwrap();
    let without_tail = whole.strip_suffix(&format!("{tail}\n")).unwrap();
    fs::write(
        folder.join("run.jsonl"),
        format!("{without_tail}{}", &tail[..23]),
    )
    .unwrap();
    let record = Path::new("torn").join("run.jsonl");
    for (lang, note) in [
        (
            None,
            format!(
                "hbs export · torn · {}:13: incomplete record: the last line ends without its line feed (23 bytes, not exported); the whole lines before it are exported\n",
                record.display()
            ),
        ),
        (
            Some("en"),
            format!(
                "hbs export · torn · {}:13: incomplete record: the last line ends without its line feed (23 bytes, not exported); the whole lines before it are exported\n",
                record.display()
            ),
        ),
        (
            Some("ko"),
            format!(
                "hbs export · torn · {}:13: 기록 미완: 마지막 줄이 줄바꿈 없이 끝났다(23바이트, 내보내지 않음). 그 앞의 온전한 줄까지 내보냈다\n",
                record.display()
            ),
        ),
    ] {
        let output = export_in(&cwd, "torn", lang);
        assert_eq!(output.exit_code, Some(0), "{lang:?}");
        assert_eq!(
            output.stdout,
            hbs_record::fixtures::export_v3_of_v2(include_str!(
                "../../../../fixtures/s7/export/torn-tail.csv"
            ))
            .into_bytes()
        );
        assert_eq!(String::from_utf8(output.stderr).unwrap(), note, "{lang:?}");
    }
}

/// FR-FNB-23, FR-VER-7: an export that fails says `hbs export · <folder> · <cause>` once,
/// with the folder and the record path as the caller spelled them: no second `hbs: ` and no
/// `\?\` prefix of a canonical path, in either language. Before the fix the cause was
/// `hbs: \?\<drive>\...\run.jsonl: ...`.
#[test]
fn an_export_failure_names_the_record_as_given_after_one_program_name() {
    if supervised("export::an_export_failure_names_the_record_as_given_after_one_program_name") {
        return;
    }
    let cwd = case_folder();
    let folder = cwd.join("broken");
    fs::create_dir_all(&folder).unwrap();
    let header = include_str!("../../../../fixtures/s1/runs/no_verdict.run.jsonl")
        .lines()
        .next()
        .unwrap();
    fs::write(folder.join("run.jsonl"), format!("{header}\nnot json\n")).unwrap();
    let record = Path::new("broken").join("run.jsonl");
    for lang in [None, Some("en"), Some("ko")] {
        let output = export_in(&cwd, "broken", lang);
        assert_eq!(output.exit_code, Some(2), "{lang:?}");
        assert!(output.stdout.is_empty());
        let message = String::from_utf8(output.stderr).unwrap();
        let head = format!("hbs export · broken · {}:2", record.display());
        assert!(message.starts_with(&head), "{lang:?}: {message}");
        assert_eq!(message.matches("hbs").count(), 1, "{lang:?}: {message}");
        assert!(!message.contains(r"\\?\"), "{lang:?}: {message}");
        assert_eq!(message.lines().count(), 1, "{lang:?}: {message}");
    }
}
