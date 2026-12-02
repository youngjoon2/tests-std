//! S3-CX a: exercise the actual CLI entry points, not just the common reader.

use std::fs;
use std::path::{Path, PathBuf};

use hbs_cli::{
    CheckRequest, CliError, FmtCode, FmtRequest, InputRef, PlanRequest, check, fmt, plan,
};
use hbs_record::ExitCode;

use crate::load::Case;
use crate::support::request;

const TEST: &str = "test Budget\n  wait 1 ms\n";
const PROFILE: &str = "schema = 1\nname = \"board\"\n";

fn input(path: &Path) -> InputRef {
    InputRef {
        path: path.to_path_buf(),
        expected: None,
    }
}

fn setup(label: &str) -> (Case, PathBuf, PathBuf) {
    let case = Case::new(label);
    let test = case.test("budget.hbt");
    let dut = case.dut("board.dut.toml");
    fs::write(&test, TEST).unwrap();
    fs::write(&dut, PROFILE).unwrap();
    (case, test, dut)
}

fn padded(prefix: &str, length: usize) -> Vec<u8> {
    let mut bytes = prefix.as_bytes().to_vec();
    while bytes.len() < length {
        let count = (length - bytes.len()).min(4096);
        bytes.push(b'#');
        bytes.extend(std::iter::repeat_n(b' ', count.saturating_sub(2)));
        if count > 1 {
            bytes.push(b'\n');
        }
    }
    bytes
}

fn checked(case: &Case, test: &Path, dut: &Path) -> (Result<hbs_cli::CheckCode, CliError>, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let result = check(
        &CheckRequest {
            tests: vec![input(test)],
            dut: input(dut),
            selection: Default::default(),
            suite: None,
        },
        &case.install,
        &mut out,
        &mut err,
    );
    (result, String::from_utf8(err).unwrap())
}

#[test]
fn all_four_commands_reject_over_limit_test_bytes_and_lines_without_writing() {
    let (case, test, dut) = setup("cli-input-budget-entry");
    for bytes in [vec![0xff; 2_097_153], vec![b'x'; 65_537]] {
        fs::write(&test, &bytes).unwrap();
        let detail = if bytes.len() > 2_097_152 {
            "크기 2097153바이트, 한도 2097152바이트"
        } else {
            "1행 길이 65537바이트, 한도 65536바이트"
        };
        let expected = format!(
            "hbs: {}: 파일을 읽지 못했다: 쓸 수 없음(입력 한도): {detail}\n",
            test.display()
        );
        let (result, err) = checked(&case, &test, &dut);
        assert_eq!(result.unwrap_err().exit_code(), ExitCode::Errored);
        assert_eq!(err, expected);
        let mut out = Vec::new();
        let mut err = Vec::new();
        assert_eq!(
            plan(
                &PlanRequest {
                    test: input(&test),
                    dut: input(&dut),
                    selection: Default::default(),
                },
                &case.install,
                &mut out,
                &mut err
            )
            .unwrap_err()
            .exit_code(),
            ExitCode::Errored
        );
        assert_eq!(err, expected.as_bytes());
        let (result, out, err) = case.run(&request(&test, &dut, &case.out));
        assert_eq!(result.unwrap_err().exit_code(), ExitCode::Errored);
        assert!(out.is_empty());
        assert_eq!(err, expected);
        assert!(!case.out.exists());
        for check in [true, false] {
            let mut out = Vec::new();
            let mut err = Vec::new();
            assert_eq!(
                fmt(
                    &FmtRequest {
                        files: vec![test.clone()],
                        check
                    },
                    &mut out,
                    &mut err
                ),
                FmtCode::Errored
            );
            assert!(out.is_empty());
            assert_eq!(err, expected.as_bytes());
            assert_eq!(fs::read(&test).unwrap(), bytes);
        }
    }
    // The inclusive byte boundary must be read, not rejected with >=; these are valid tests.
    for bytes in [
        padded(TEST, 2_097_152),
        format!("#{padding}\n{TEST}", padding = " ".repeat(65_535)).into_bytes(),
    ] {
        fs::write(&test, &bytes).unwrap();
        let (result, err) = checked(&case, &test, &dut);
        assert!(result.is_ok(), "{err}");
        let mut out = Vec::new();
        let mut err = Vec::new();
        assert_eq!(
            fmt(
                &FmtRequest {
                    files: vec![test.clone()],
                    check: true
                },
                &mut out,
                &mut err
            ),
            FmtCode::Clean
        );
        assert!(err.is_empty());
        assert_eq!(fs::read(&test).unwrap(), bytes);
    }
    case.remove();
}

#[test]
fn project_profile_ancestor_model_and_procedure_use_declared_budgets() {
    for kind in ["project", "profile", "ancestor", "model", "procedure"] {
        let (case, test, dut) = setup("cli-input-budget-direct");
        let (path, prefix) = match kind {
            "project" => (case.project.join("hbstudio.toml"), "schema = 1\n"),
            "profile" => (dut.clone(), PROFILE),
            "ancestor" => {
                fs::write(&dut, format!("{PROFILE}extends = \"base\"\n")).unwrap();
                (case.dut("base.dut.toml"), "schema = 1\nname = \"base\"\n")
            }
            "model" => {
                fs::write(&dut, format!("{PROFILE}sim = \"model.sim.toml\"\n")).unwrap();
                (case.dut("model.sim.toml"), "# empty model\n")
            }
            "procedure" => {
                fs::write(&dut, format!("{PROFILE}procedures = \"procedures.hbt\"\n")).unwrap();
                (case.dut("procedures.hbt"), "group go\n  wait 1 ms\n")
            }
            _ => unreachable!(),
        };
        for bytes in [
            padded(prefix, 2_097_153),
            format!("{prefix}#{}", " ".repeat(65_536)).into_bytes(),
        ] {
            fs::write(&path, &bytes).unwrap();
            let (result, err) = checked(&case, &test, &dut);
            assert_eq!(
                result.unwrap_err().exit_code(),
                ExitCode::Errored,
                "{kind}: {err}"
            );
            assert!(err.contains(&path.display().to_string()), "{kind}: {err}");
            assert!(err.contains("쓸 수 없음(입력 한도)"), "{kind}: {err}");
            assert!(
                err.contains(if bytes.len() > 2_097_152 {
                    "크기 2097153바이트, 한도 2097152바이트"
                } else {
                    "길이 65537바이트, 한도 65536바이트"
                }),
                "{kind}: {err}"
            );
            let (result, _, run_err) = case.run(&request(&test, &dut, &case.out));
            assert_eq!(
                result.unwrap_err().exit_code(),
                ExitCode::Errored,
                "{kind}: {run_err}"
            );
            assert!(!case.out.exists());
        }
        fs::write(&path, padded(prefix, 2_097_152)).unwrap();
        let (result, err) = checked(&case, &test, &dut);
        assert!(result.is_ok(), "inclusive {kind}: {err}");
        fs::write(&path, format!("{prefix}#{}", " ".repeat(65_535))).unwrap();
        let (result, err) = checked(&case, &test, &dut);
        assert!(result.is_ok(), "line inclusive {kind}: {err}");
        case.remove();
    }
}

#[test]
fn import_and_listed_profile_keep_refusals_in_plan_findings() {
    for imported in [true, false] {
        let (case, test, dut) = setup("cli-input-budget-plan");
        let (path, prefix) = if imported {
            fs::write(&test, format!("import 'commands.hbt'\n{TEST}")).unwrap();
            (case.test("commands.hbt"), "group go\n  wait 1 ms\n")
        } else {
            fs::write(&test, "test Listed\n  duts other\n  wait 1 ms\n").unwrap();
            (case.dut("other.dut.toml"), "schema = 1\nname = \"other\"\n")
        };
        for bytes in [
            padded(prefix, 2_097_153),
            format!("{prefix}#{}", " ".repeat(65_536)).into_bytes(),
        ] {
            fs::write(&path, bytes).unwrap();
            let (result, err) = checked(&case, &test, &dut);
            // A listed profile over its limit is unreadable: a warning (judgment D-21). An
            // import over its limit stays an error of the test file.
            let code = if imported {
                hbs_cli::CheckCode::Findings
            } else {
                hbs_cli::CheckCode::Clean
            };
            assert_eq!(result, Ok(code), "{err}");
            assert!(err.contains("쓸 수 없음(입력 한도)"), "{err}");
            let named = if imported {
                "commands.hbt".to_owned()
            } else {
                path.display().to_string()
            };
            assert!(err.contains(&named), "{err}");
        }
        fs::write(&path, padded(prefix, 2_097_152)).unwrap();
        let (result, err) = checked(&case, &test, &dut);
        assert!(result.is_ok(), "{err}");
        assert!(!err.contains("입력 한도"), "{err}");
        case.remove();
    }
}

#[test]
fn declared_pack_files_are_text_bounded_and_other_listed_bytes_are_opaque() {
    let (case, test, dut) = setup("cli-input-budget-pack");
    let folder = case.install.packs().join("acme");
    fs::create_dir_all(&folder).unwrap();
    let manifest = "id = \"acme\"\nversion = \"1.0.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [\"pack.toml\", \"type.data\", \"command.data\", \"payload.hbt\"]\n[[type]]\nfile = \"type.data\"\n[[command]]\nid = \"acme.go@1\"\nfile = \"command.data\"\n";
    fs::write(folder.join("pack.toml"), manifest).unwrap();
    fs::write(folder.join("type.data"), "type = \"acme.x@1\"\n").unwrap();
    fs::write(folder.join("command.data"), "group go\n  wait 1 ms\n").unwrap();
    // A suffix alone does not declare text. This listed payload is opaque.
    fs::write(folder.join("payload.hbt"), vec![0xff; 65_537]).unwrap();
    for (file, prefix) in [
        ("type.data", "type = \"acme.x@1\"\n"),
        ("command.data", "group go\n  wait 1 ms\n"),
    ] {
        let path = folder.join(file);
        for bytes in [
            padded(prefix, 2_097_153),
            format!("{prefix}#{}", " ".repeat(65_536)).into_bytes(),
        ] {
            fs::write(&path, bytes).unwrap();
            let (result, err) = checked(&case, &test, &dut);
            assert!(result.is_ok(), "{err}");
            assert!(
                err.contains(&format!(
                    "{}: 파일을 읽지 못했다: 쓸 수 없음(입력 한도)",
                    path.display()
                )),
                "{err}"
            );
        }
        fs::write(&path, padded(prefix, 2_097_152)).unwrap();
        let (_, err) = checked(&case, &test, &dut);
        assert!(!err.contains("입력 한도"), "{err}");
        fs::write(&path, prefix).unwrap();
    }
    let path = folder.join("payload.hbt");
    let file = fs::OpenOptions::new().write(true).open(&path).unwrap();
    file.set_len(67_108_865).unwrap();
    drop(file);
    let (_, err) = checked(&case, &test, &dut);
    assert!(err.contains(&path.display().to_string()), "{err}");
    assert!(
        err.contains("크기 67108865바이트, 한도 67108864바이트"),
        "{err}"
    );
    fs::write(&path, b"opaque").unwrap();
    fs::write(folder.join("pack.toml"), padded(manifest, 1_048_576)).unwrap();
    let (_, err) = checked(&case, &test, &dut);
    assert!(!err.contains("pack.toml이"), "{err}");
    fs::write(folder.join("pack.toml"), padded(manifest, 1_048_577)).unwrap();
    let (_, err) = checked(&case, &test, &dut);
    assert!(
        err.contains("acme: pack.toml이 1048576바이트보다 크다"),
        "{err}"
    );
    case.remove();
}
