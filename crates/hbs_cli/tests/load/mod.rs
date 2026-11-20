//! Steps 0 to 6 of `run` (`hbs_cli.md` 6.1) that stop it: one case per row of the table of 8.2
//! that a request can cause (the registry row cannot: the install names one type file; its
//! text is held by the crate's own tests). Each stops with the message of its row as the last
//! line of the error stream, the error, exit code 2, nothing on the output, and no folder made
//! (OD-26). The paths hold Hangul and spaces (WU-4).
//!
//! The slips these catch: a row's words, a position counted otherwise, the bytes shown, a
//! diagnostic of a file read so far left out, an error of another kind or code, and a folder or
//! record made before the inputs were read and checked.

use std::ffi::OsString;
use std::fs;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use hbs_cli::{CliError, HostLimits, InputRef, Install, run};
use hbs_files::{InputError, TomlError};
use hbs_record::ExitCode;
use hbs_schema::Digest;
use hbs_script::fixtures::digest_pass;
use hbs_testkit::scratch_dir;
use hbs_text::{ByteRange, TextError};

use crate::support::{in_repository, lines_of, project, request};

/// A folder for one case: the std pack beside a `hbs.exe` that need not exist, and a copy of
/// the scenario project.
pub struct Case {
    pub root: PathBuf,
    pub install: Install,
    pub project: PathBuf,
    pub out: PathBuf,
}

impl Case {
    pub fn new(prefix: &str) -> Case {
        let root = scratch_dir(prefix).join("실행 시험");
        let installed = root.join("설치 폴더");
        let types = installed.join("packs").join("std").join("types");
        fs::create_dir_all(&types).unwrap();
        fs::copy(
            in_repository("packs/std/types/supply.type.toml"),
            types.join("supply.type.toml"),
        )
        .unwrap();
        Case {
            install: Install::beside(&installed.join("hbs.exe")),
            project: project(&root.join("프로젝트 폴더")),
            out: root.join("기록 폴더"),
            root,
        }
    }

    pub fn test(&self, name: &str) -> PathBuf {
        self.project.join("tests").join(name)
    }

    pub fn dut(&self, name: &str) -> PathBuf {
        self.project.join("duts").join(name)
    }

    /// Runs `request`; the result, the output and the error stream.
    pub fn run(
        &self,
        request: &hbs_cli::RunRequest,
    ) -> (Result<ExitCode, CliError>, Vec<u8>, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let result = run(
            request,
            &self.install,
            &HostLimits::PRODUCT,
            "0.0.0",
            &mut out,
            &mut err,
        );
        (result, out, String::from_utf8(err).unwrap())
    }

    /// Runs `request`, which must stop with `error` and exactly the lines `said` on the error
    /// stream, with nothing else and no run folder.
    fn stops(&self, request: &hbs_cli::RunRequest, error: &CliError, said: &[String]) {
        let (result, out, err) = self.run(request);
        assert_eq!(result.as_ref(), Err(error), "{err}");
        assert_eq!(error.exit_code(), ExitCode::Errored);
        assert!(out.is_empty(), "output: {}", String::from_utf8_lossy(&out));
        assert_eq!(lines_of(err.as_bytes()), said);
        assert!(!request.out.exists(), "{} was made", request.out.display());
    }

    pub fn remove(self) {
        fs::remove_dir_all(self.root.parent().unwrap()).unwrap();
    }
}

/// `a` followed by an unpaired surrogate: not Unicode.
fn surrogate() -> OsString {
    OsString::from_wide(&[0x61, 0xD800])
}

#[test]
fn a_request_without_exactly_one_test_file_stops_at_once() {
    let case = Case::new("cli-load-count");
    let mut request = request(
        &case.test("pass.hbt"),
        &case.dut("board_a.dut.toml"),
        &case.out,
    );
    let one = request.tests[0].clone();
    request.tests.clear();
    case.stops(
        &request,
        &CliError::TestCount { count: 0 },
        &["hbs: 테스트 파일은 하나여야 한다(받은 것 0개)".to_owned()],
    );
    request.tests = vec![one.clone(), one];
    case.stops(
        &request,
        &CliError::TestCount { count: 2 },
        &["hbs: 테스트 파일은 하나여야 한다(받은 것 2개)".to_owned()],
    );
    case.remove();
}

#[test]
fn a_path_that_is_not_unicode_is_refused_not_written_as_another_text() {
    let case = Case::new("cli-load-unicode");
    let mut name = surrogate();
    name.push(".hbt");
    let test = case.project.join("tests").join(&name);
    let request_with = |test: &Path| request(test, &case.dut("board_a.dut.toml"), &case.out);
    case.stops(
        &request_with(&test),
        &CliError::NotUnicode { path: test.clone() },
        &[format!("hbs: {}: 경로가 유니코드가 아니다", test.display())],
    );
    // The install's paths too, after the request's.
    let elsewhere = case.root.join(surrogate()).join("hbs.exe");
    let install = Install::beside(&elsewhere);
    let mut out = Vec::new();
    let mut err = Vec::new();
    let result = run(
        &request_with(&case.test("pass.hbt")),
        &install,
        &HostLimits::PRODUCT,
        "0.0.0",
        &mut out,
        &mut err,
    );
    assert_eq!(
        result,
        Err(CliError::NotUnicode {
            path: install.sim_host().to_path_buf()
        })
    );
    assert_eq!(
        String::from_utf8(err).unwrap(),
        format!(
            "hbs: {}: 경로가 유니코드가 아니다\n",
            install.sim_host().display()
        )
    );
    case.remove();
}

#[test]
fn an_out_that_cannot_be_made_absolute_is_a_usage_error() {
    let case = Case::new("cli-load-out");
    let request = request(
        &case.test("pass.hbt"),
        &case.dut("board_a.dut.toml"),
        Path::new(""),
    );
    let (result, out, err) = case.run(&request);
    let Err(CliError::OutPath { path, detail }) = &result else {
        panic!("{result:?}");
    };
    assert_eq!(path, Path::new(""));
    assert_eq!(result.as_ref().unwrap_err().exit_code(), ExitCode::Errored);
    assert!(out.is_empty());
    assert_eq!(
        err,
        format!("hbs: --out : 절대 경로로 만들지 못했다: {detail}\n")
    );
    case.remove();
}

#[test]
fn an_input_that_cannot_be_read_or_has_another_digest_stops_the_run() {
    let case = Case::new("cli-load-input");
    let missing = case.test("없는 시험.hbt");
    let (result, _, err) = case.run(&request(&missing, &case.dut("board_a.dut.toml"), &case.out));
    let Err(CliError::Input(InputError::Read { path, detail })) = &result else {
        panic!("{result:?}");
    };
    assert_eq!(path, &missing);
    assert_eq!(
        err,
        format!("hbs: {}: 파일을 읽지 못했다: {detail}\n", missing.display())
    );
    assert!(!case.out.exists());

    let test = case.test("pass.hbt");
    let mut request = request(&test, &case.dut("board_a.dut.toml"), &case.out);
    let expected = Digest::new(&format!("sha256:{}", "a".repeat(64))).unwrap();
    request.tests[0] = InputRef {
        path: test.clone(),
        expected: Some(expected.clone()),
    };
    case.stops(
        &request,
        &CliError::Input(InputError::DigestMismatch {
            path: test.clone(),
            expected: expected.clone(),
            actual: digest_pass(),
        }),
        &[format!(
            "hbs: {}: 다이제스트가 다르다: 기대 {}, 읽은 바이트 {}",
            test.display(),
            expected.as_str(),
            digest_pass().as_str()
        )],
    );
    case.remove();
}

#[test]
fn a_test_file_that_is_not_utf8_names_the_place_and_the_bytes() {
    let case = Case::new("cli-load-text");
    let test = case.test("깨진 시험.hbt");
    fs::write(&test, b"uses supply main\n\xC3\x28").unwrap();
    case.stops(
        &request(&test, &case.dut("board_a.dut.toml"), &case.out),
        &CliError::Text {
            path: test.clone(),
            error: TextError::InvalidUtf8 {
                valid_up_to: 17,
                error_len: Some(1),
            },
        },
        &[format!(
            "hbs: {}:2:1: UTF-8이 아니다: \\xC3",
            test.display()
        )],
    );
    case.remove();
}

#[test]
fn the_file_name_of_a_dut_profile_gives_its_name() {
    let case = Case::new("cli-load-name");
    let dut = case.dut("board_a.toml");
    fs::copy(case.dut("board_a.dut.toml"), &dut).unwrap();
    let text = dut.to_str().unwrap().to_owned();
    case.stops(
        &request(&case.test("pass.hbt"), &dut, &case.out),
        &CliError::Input(InputError::PathForm { text: text.clone() }),
        &[format!(
            "hbs: {text}: DUT 프로필의 파일 이름은 <이름>.dut.toml이어야 한다"
        )],
    );
    case.remove();
}

/// The text of `board_a.dut.toml` with `from` replaced by `to` once.
fn board_a(from: &str, to: &str) -> String {
    let text =
        fs::read_to_string(in_repository("fixtures/s1/project/duts/board_a.dut.toml")).unwrap();
    assert_eq!(text.matches(from).count(), 1, "{from}");
    text.replacen(from, to, 1)
}

#[test]
fn a_model_path_that_leaves_the_rule_names_its_place_in_the_profile() {
    let case = Case::new("cli-load-model");
    let dut = case.dut("board_a.dut.toml");
    // `sim = "sub\\board_a.sim.toml"`: a backslash is no part of a model path (`/` only).
    fs::write(
        &dut,
        board_a("\"board_a.sim.toml\"", "\"sub\\\\board_a.sim.toml\""),
    )
    .unwrap();
    let value = r"sub\board_a.sim.toml";
    case.stops(
        &request(&case.test("pass.hbt"), &dut, &case.out),
        &CliError::Input(InputError::PathForm {
            text: value.to_owned(),
        }),
        &[format!(
            "hbs: {}:3:7: 모델 경로 {value}를 쓸 수 없다: 이 파일의 폴더에서 /로 나눈 상대 경로여야 한다",
            dut.display()
        )],
    );
    case.remove();
}

#[test]
fn a_toml_file_that_is_not_utf8_names_the_place_and_up_to_four_bytes() {
    let case = Case::new("cli-load-toml-utf8");
    let dut = case.dut("board_a.dut.toml");
    fs::write(&dut, b"name = \"\xFF\"\n").unwrap();
    case.stops(
        &request(&case.test("pass.hbt"), &dut, &case.out),
        &CliError::Toml {
            path: dut.clone(),
            error: TomlError::InvalidUtf8 { valid_up_to: 8 },
        },
        &[format!(
            "hbs: {}:1:9: UTF-8이 아니다: \\xFF\\x22\\x0A",
            dut.display()
        )],
    );
    case.remove();
}

#[test]
fn a_file_that_is_not_toml_names_the_place_and_shows_the_line() {
    let case = Case::new("cli-load-toml-syntax");
    let dut = case.dut("board_a.dut.toml");
    // A key twice: the parser's range is the second `a` (`hbs_files.md` 3.4).
    fs::write(&dut, "a = 1\nb = 2\na = 3\n").unwrap();
    let request = request(&case.test("pass.hbt"), &dut, &case.out);
    let (result, out, err) = case.run(&request);
    let Err(CliError::Toml {
        path,
        error: TomlError::Syntax { range, detail, .. },
    }) = &result
    else {
        panic!("{result:?}");
    };
    assert_eq!(path, &dut);
    assert_eq!(*range, Some(ByteRange { start: 12, end: 13 }));
    assert!(out.is_empty());
    assert_eq!(
        err,
        format!(
            "hbs: {}:3:1: TOML이 아니다: {detail}\n  3 | a = 3\n",
            dut.display()
        )
    );
    assert!(!case.out.exists());
    case.remove();
}

#[test]
fn a_profile_that_does_not_decode_follows_its_diagnostics() {
    let case = Case::new("cli-load-decode");
    let dut = case.dut("board_a.dut.toml");
    fs::write(&dut, board_a("name = \"board_a\"\n", "")).unwrap();
    let request = request(&case.test("pass.hbt"), &dut, &case.out);
    let (result, out, err) = case.run(&request);
    assert_eq!(result, Err(CliError::Decode { path: dut.clone() }));
    assert!(out.is_empty());
    let lines = lines_of(err.as_bytes());
    let (message, above) = lines.split_last().unwrap();
    let start = format!("{}:", dut.display());
    assert!(!above.is_empty(), "the profile's diagnostics come first");
    assert!(
        above.iter().all(|line| line.starts_with(&start)),
        "{above:?}"
    );
    let errors = above.iter().filter(|line| line.contains(" error[")).count();
    assert!(errors > 0, "{above:?}");
    assert_eq!(
        *message,
        format!(
            "hbs: {}: 내용을 쓸 수 없다(오류 진단 {errors}개, 위에 적었다)",
            dut.display()
        )
    );
    assert!(!case.out.exists());
    case.remove();
}

#[test]
fn a_type_file_of_the_install_that_does_not_decode_stops_the_run() {
    let case = Case::new("cli-load-type");
    let type_file = case.install.type_files()[0].clone();
    fs::write(&type_file, "schema = 1\n").unwrap();
    let request = request(
        &case.test("pass.hbt"),
        &case.dut("board_a.dut.toml"),
        &case.out,
    );
    let (result, out, err) = case.run(&request);
    assert_eq!(
        result,
        Err(CliError::Decode {
            path: type_file.clone()
        })
    );
    assert!(out.is_empty());
    let lines = lines_of(err.as_bytes());
    let (message, above) = lines.split_last().unwrap();
    let start = format!("{}:", type_file.display());
    let errors = above
        .iter()
        .filter(|line| line.starts_with(&start) && line.contains(" error["))
        .count();
    assert!(errors > 0, "{above:?}");
    assert_eq!(
        *message,
        format!(
            "hbs: {}: 내용을 쓸 수 없다(오류 진단 {errors}개, 위에 적었다)",
            type_file.display()
        )
    );
    assert!(!case.out.exists());
    case.remove();
}
