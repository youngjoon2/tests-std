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
            include_bytes!("../../../../fixtures/s7/export/no-verdict.csv").as_slice(),
        ),
        (
            "junit",
            include_bytes!("../../../../fixtures/s7/export/no-verdict.xml").as_slice(),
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
            include_bytes!("../../../../fixtures/s7/export/bench-end.xml").as_slice(),
        ),
        (
            "csv",
            include_bytes!("../../../../fixtures/s7/export/bench-end.csv").as_slice(),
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
            String::from_utf8_lossy(expected)
        );
        assert_eq!(output.stdout, expected);
    }
}
