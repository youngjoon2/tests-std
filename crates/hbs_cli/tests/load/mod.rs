//! Steps 0 to 6 of `run` (`hbs_cli.md` 6.1, the loader of 20.4 from S2-N16b on) that stop it:
//! one case per row of the table of 8.2 that a request can cause, and the load error of a role
//! of the profile whose type the registry does not give (20.9, S2-C decisions 51 C3). Each stops
//! with the message of its row as the last line of the error stream, the error, exit code 2,
//! nothing on the output, and no folder made (OD-26). The paths hold Hangul and spaces (WU-4).
//! A load that stops after the registry was loaded (A3) writes the registry's problem lines
//! before its message (20.17 item 9): the line of the user place that a stage-2 run does not
//! read is one.
//!
//! One case here does not stop the load: a type file of the product place that does not decode
//! is a registry problem since S2-N16b (20.14), so that run makes its folder and records the
//! plan's refusal (`a_type_file_of_the_product_place_that_does_not_decode_is_a_registry_problem`,
//! exit code 2 with a record).
//!
//! The slips these catch: a row's words, a position counted otherwise, the bytes shown, a
//! diagnostic of a file read so far left out, an error of another kind or code, and a folder or
//! record made before the inputs were read and checked.

use std::ffi::OsString;
use std::fs;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use hbs_cli::{CliError, HostLimits, InputRef, Install, run};
use hbs_files::{ChainError, Excerpt, InputError, TomlError};
use hbs_record::ExitCode;
use hbs_schema::Digest;
use hbs_script::fixtures::digest_pass;
use hbs_testkit::scratch_dir;
use hbs_text::{ByteRange, TextError};

use crate::support::{frozen_packs, in_repository, lines_of, project, request, run_folder};

/// The start of every registry problem line about a pack place (`hbs_cli.md` 20.9). A case's
/// install has none: its user place is a scratch folder that holds nothing (contract change
/// S3-CS; the stage-2 line of the unread user place is gone).
pub const PLACE_LINE: &str = "hbs: 팩 자리";

/// A folder for one case: the product pack place beside a `hbs.exe` that need not exist, the
/// user pack place given as a scratch folder that is not there, and a copy of the scenario
/// project.
pub struct Case {
    pub root: PathBuf,
    pub install: Install,
    pub project: PathBuf,
    pub out: PathBuf,
}

impl Case {
    pub fn new(prefix: &str) -> Case {
        assert_eq!(
            hbs_cli::presentation::select(hbs_schema::language::Language::Korean),
            Ok(()),
            "Korean loader transcript"
        );
        let root = scratch_dir(prefix).join("실행 시험");
        let installed = root.join("설치 폴더");
        frozen_packs(&installed);
        Case {
            install: Install::beside(&installed.join("hbs.exe"))
                .with_user_packs(root.join("사용자 자리").join("packs")),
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

/// Handed over to S2-N16b (`hbs_cli.md` 20.3, 20.14): `run` takes one or more test files, so
/// `TestCount` is a request without one, with the words of 20.9; two test files are one run.
/// Slips: the stage-1 words, a request of two files refused, a folder for the empty request.
#[test]
fn a_request_without_a_test_file_stops_at_once() {
    let case = Case::new("cli-load-count");
    let mut request = request(
        &case.test("nothing.hbt"),
        &case.dut("board_a.dut.toml"),
        &case.out,
    );
    let one = request.tests[0].clone();
    request.tests.clear();
    case.stops(
        &request,
        &CliError::TestCount { count: 0 },
        &["hbs: 테스트 파일이 없다".to_owned()],
    );
    request.tests = vec![one.clone(), one];
    let (result, _, err) = case.run(&request);
    assert_eq!(result, Ok(ExitCode::NothingRan), "{err}");
    let header = crate::scenarios::real::header(&run_folder(&case.out));
    let tests: Vec<_> = header
        .inputs
        .iter()
        .filter(|input| input.kind == hbs_record::InputKind::Test)
        .collect();
    assert_eq!(tests.len(), 2, "{:?}", header.inputs);
    case.remove();
}

/// Handed over to S2-N16b for the install's paths (`hbs_cli.md` 20.14): A0 looks at the product
/// pack place before the simulator host, so the first path of an install in a folder whose
/// name is not Unicode is `packs()`. Slips: a path of the install looked at before the
/// request's, the simulator host before the product place.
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
            path: install.packs().to_path_buf()
        })
    );
    assert_eq!(
        String::from_utf8(err).unwrap(),
        format!(
            "hbs: {}: 경로가 유니코드가 아니다\n",
            install.packs().display()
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
        format!("hbs: --out : 절대 경로로 만들지 못했다: 운영체제 원문: {detail}\n")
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
        format!(
            "hbs: {}: 파일을 읽지 못했다: 운영체제 원문: {detail}\n",
            missing.display()
        )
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

// The registry is loaded (A3) before the profile (A4): a line of the registry would come before
// the message (20.17 item 9); the case's registry has none. Not on the handover list of 20.14;
// the request to the lead is in the report of S2-N16b (row r1).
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
        // After the registry's lines, none here (A3 before A5, 20.17 item 9; not on the
        // handover list).
        &[format!(
            "hbs: {}:3:7: 쓸 수 없는 모델 경로 {value}: 이 파일의 폴더에서 /로 나눈 상대 경로여야 한다",
            dut.display()
        )],
    );
    case.remove();
}

/// Handed over to S2-N16b (`hbs_cli.md` 20.14): the profile is read by `read_profile_chain`
/// (A4), so a profile that is not UTF-8 is `Chain(NotText)` with the excerpt it carries, the
/// excerpt row of 20.9, after the line of the registry read before it (A3). Slips: the stage-1
/// row (`Toml` and four bytes), the excerpt line left out or placed otherwise, the byte not
/// shown as `\xNN`.
#[test]
fn a_toml_file_that_is_not_utf8_names_the_place_and_up_to_four_bytes() {
    let case = Case::new("cli-load-toml-utf8");
    let dut = case.dut("board_a.dut.toml");
    fs::write(&dut, b"name = \"\xFF\"\n").unwrap();
    case.stops(
        &request(&case.test("pass.hbt"), &dut, &case.out),
        &CliError::Chain(ChainError::NotText {
            path: dut.clone(),
            valid_up_to: 8,
            excerpt: Some(Box::new(Excerpt {
                line: 1,
                column: 9,
                text: "name = \"\\xFF\"".to_owned(),
                cut_head: false,
                cut_tail: false,
            })),
        }),
        &[
            format!("hbs: {}:1:9: UTF-8이 아니다", dut.display()),
            "  1 | name = \"\\xFF\"".to_owned(),
        ],
    );
    case.remove();
}

/// Handed over to S2-N16b (`hbs_cli.md` 20.14): the profile chain's TOML error is
/// `Chain(Toml)`, shown with the 8.2 row and the excerpt the error carries (20.9), after the
/// line of the registry read before it. Slips: the stage-1 error, another place, the excerpt
/// line missing or made of other bytes.
#[test]
fn a_file_that_is_not_toml_names_the_place_and_shows_the_line() {
    let case = Case::new("cli-load-toml-syntax");
    let dut = case.dut("board_a.dut.toml");
    // A key twice: the parser's range is the second `a` (`hbs_files.md` 3.4).
    fs::write(&dut, "a = 1\nb = 2\na = 3\n").unwrap();
    let request = request(&case.test("nothing.hbt"), &dut, &case.out);
    let (result, out, err) = case.run(&request);
    let Err(CliError::Chain(ChainError::Toml {
        path,
        error: TomlError::Syntax { range, detail, .. },
    })) = &result
    else {
        panic!("{result:?}");
    };
    assert_eq!(path, &dut);
    assert_eq!(*range, Some(ByteRange { start: 12, end: 13 }));
    assert!(out.is_empty());
    assert_eq!(
        err,
        format!(
            "hbs: {}:3:1: TOML이 아니다: 해석기 원문: {detail}\n  3 | a = 3\n",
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
    let request = request(&case.test("nothing.hbt"), &dut, &case.out);
    let (result, out, err) = case.run(&request);
    assert_eq!(result, Err(CliError::Decode { path: dut.clone() }));
    assert!(out.is_empty());
    let lines = lines_of(err.as_bytes());
    let (message, above) = lines.split_last().unwrap();
    // The registry's lines would come after the diagnostics of the files read, before the
    // message (A3 before A4, 20.17 item 9; not on the handover list); the case has none.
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
            "hbs: {}: 내용을 쓸 수 없다(문제 진단 {errors}개, 위에 적었다)",
            dut.display()
        )
    );
    assert!(!case.out.exists());
    case.remove();
}

/// Handed over to S2-N16b (`hbs_cli.md` 20.14): the install has no list of type files any
/// more, and a type file of the product place that does not decode is a registry problem that
/// does not stop the run (A3, the `Pack { problem: Findings }` row of 20.9): its diagnostics are
/// lines at its path in the pack folder, and the plan that needs the type it would have
/// declared is refused (6.1 step 8: the record holds the refusal, exit code 2). No simulator is
/// launched. Slips: the load stopped on the type file, its findings unsaid or at another path,
/// a run of a plan whose type is missing, the missing type given to the simulator.
#[test]
fn a_type_file_of_the_product_place_that_does_not_decode_is_a_registry_problem() {
    let case = Case::new("cli-load-type");
    let type_file = case
        .install
        .packs()
        .join("std")
        .join("types")
        .join("supply.type.toml");
    fs::write(&type_file, "schema = 1\n").unwrap();
    let request = request(
        &case.test("pass.hbt"),
        &case.dut("board_a.dut.toml"),
        &case.out,
    );
    let (result, out, err) = case.run(&request);
    assert_eq!(result, Ok(ExitCode::Errored), "{err}");
    let folder = run_folder(&case.out);
    assert_eq!(
        lines_of(&out).last(),
        Some(&format!("기록: {}", folder.display()))
    );
    let lines = lines_of(err.as_bytes());
    let start = format!("{}:", type_file.display());
    let errors = lines
        .iter()
        .filter(|line| line.starts_with(&start) && line.contains(" error["))
        .count();
    assert!(errors > 0, "{lines:?}");
    assert!(
        lines.iter().all(|line| !line.starts_with(PLACE_LINE)),
        "{lines:?}"
    );
    let refused = lines.last().unwrap();
    assert!(
        refused.starts_with("hbs: 정적 검사가 계획을 거부했다(진단 "),
        "{lines:?}"
    );
    let header = crate::scenarios::real::header(&folder);
    assert!(
        header
            .inputs
            .iter()
            .all(|input| input.kind != hbs_record::InputKind::Type),
        "{:?}",
        header.inputs
    );
    case.remove();
}

/// S2-C decisions 51 C3 (`hbs_cli.md` 20.9, 20.19 item 2): a role of the profile that no `uses`
/// line names and whose type no usable pack gives stops the load before a run folder is made,
/// naming the role and the type; the simulator, which takes every role's type, is not launched.
/// The plan itself passes its checks (`nothing.hbt` uses `main` only and holds no test). Slips:
/// the role left out of the simulator's types and the run going on (the simulator would refuse
/// to start, its reason only on its stderr), another role or type named, a folder or record
/// made, another code.
#[test]
fn a_role_no_line_names_whose_type_no_pack_gives_stops_the_load() {
    let case = Case::new("cli-load-role-type");
    let dut = case.dut("board_a.dut.toml");
    let text = fs::read_to_string(&dut).unwrap();
    fs::write(&dut, format!("{text}\n[role.spare]\ntype = \"nosuch\"\n")).unwrap();
    let request = request(&case.test("nothing.hbt"), &dut, &case.out);
    case.stops(
        &request,
        &CliError::RoleTypeMissing {
            role: hbs_schema::Name::new("spare").unwrap(),
            type_name: hbs_schema::TypeName::new("nosuch").unwrap(),
        },
        &["hbs: 프로필의 역할 spare의 타입 nosuch: 쓸 수 있는 팩 가운데 주는 것이 없다. 시뮬레이터를 띄우지 않았다"
            .to_owned()],
    );
    case.remove();
}
