//! Package SUITE-N2 (ADR 0058; `hbs_cli.md` 「P2-C · 실행 묶음」의 「명령줄」): `suite_command`
//! makes of a suite's request the command its file names, in this process, on suite files
//! written in scratch folders with Hangul and spaces. Only the suite file is read: the test and
//! profile files named here do not exist. Each case names the slip it catches.

use std::path::{Path, PathBuf};

use hbs_cli::{
    BenchRunRequest, CheckRequest, CliError, Command, EachProfile, InputRef, RunRequest,
    SuiteBench, SuiteForm, SuitePlanRequest, SuiteRequest, SuiteRun, SuiteStop, UsageError,
    suite_command,
};
use hbs_engine::RunTarget;
use hbs_schema::Name;
use hbs_testkit::scratch_dir;

/// A suite of two entries that declares two profiles.
const DECLARING: &str = "schema = 1\nname = \"night\"\nduts = [\"../duts/a.dut.toml\", \"../duts/b.dut.toml\"]\n\n[[entry]]\nfile = \"../tests/a b.hbt\"\ntags = [\"smoke\"]\n\n[[entry]]\nfile = \"../tests/c.hbt\"\n";

/// A suite of one entry that declares no profile.
const PLAIN: &str = "schema = 1\nname = \"plain\"\n\n[[entry]]\nfile = \"../tests/a b.hbt\"\n";

/// The suite file `name` with `text` in `suites` of a new scratch folder.
fn written(prefix: &str, name: &str, text: &str) -> PathBuf {
    let suites = scratch_dir(prefix).join("묶음 시험").join("suites");
    std::fs::create_dir_all(&suites).unwrap();
    let path = suites.join(name);
    std::fs::write(&path, text).unwrap();
    path
}

/// A path the suite file names, resolved from its folder.
fn beside(suite: &Path, segments: &[&str]) -> InputRef {
    let mut path = suite.parent().unwrap().to_path_buf();
    for segment in segments {
        path.push(segment);
    }
    InputRef {
        path,
        expected: None,
    }
}

fn request(suite: &Path, duts: &[&Path], form: SuiteForm) -> SuiteRequest {
    SuiteRequest {
        suite: suite.to_path_buf(),
        duts: duts
            .iter()
            .map(|dut| InputRef {
                path: dut.to_path_buf(),
                expected: None,
            })
            .collect(),
        form,
    }
}

fn simulated() -> SuiteForm {
    SuiteForm::Run(SuiteRun {
        target: RunTarget::Simulated,
        out: PathBuf::from("runs"),
        images: Vec::new(),
        require: None,
        bench: None,
    })
}

fn bench() -> SuiteForm {
    SuiteForm::Run(SuiteRun {
        target: RunTarget::Bench,
        out: PathBuf::from("runs"),
        images: Vec::new(),
        require: None,
        bench: Some(SuiteBench {
            bench: PathBuf::from("desk.bench.toml"),
            permit: Name::new("night").unwrap(),
        }),
    })
}

/// What `suite_command` answered and wrote.
fn made(request: &SuiteRequest) -> (Result<Command, SuiteStop>, String) {
    assert_eq!(
        hbs_cli::presentation::select(hbs_schema::language::Language::Korean),
        Ok(()),
        "Korean library transcript"
    );
    let mut err = Vec::new();
    let answer = suite_command(request, &mut err);
    (answer, String::from_utf8(err).unwrap())
}

/// A suite that declares its profiles runs and checks each of them, one after another, in its
/// order, as several `--dut` do: the entries' files resolved from its folder in entry order, no
/// selection (the entries select), and the suite file with the digest of the bytes read. Catches
/// the entries in another order or resolved from the working folder, the suite's digest left
/// out (a changed file would go unseen by the load), a selection made of an entry's tags, and
/// the profiles run as one.
#[test]
fn a_suite_that_declares_its_profiles_runs_and_checks_each() {
    let file = written("suite-run", "night.suite.toml", DECLARING);
    let suite = InputRef {
        path: file.clone(),
        expected: Some(hbs_files::digest(DECLARING.as_bytes())),
    };
    let tests = vec![
        beside(&file, &["..", "tests", "a b.hbt"]),
        beside(&file, &["..", "tests", "c.hbt"]),
    ];
    let duts = vec![
        beside(&file, &["..", "duts", "a.dut.toml"]),
        beside(&file, &["..", "duts", "b.dut.toml"]),
    ];
    let (answer, err) = made(&request(&file, &[], simulated()));
    assert_eq!(
        answer,
        Ok(Command::RunProfiles(EachProfile {
            request: RunRequest {
                tests: tests.clone(),
                dut: duts[0].clone(),
                target: RunTarget::Simulated,
                out: PathBuf::from("runs"),
                selection: Default::default(),
                images: Vec::new(),
                require: None,
                expected: None,
                suite: Some(suite.clone()),
            },
            duts: duts.clone(),
        }))
    );
    assert_eq!(err, "");
    let (answer, _) = made(&request(&file, &[], SuiteForm::Check));
    assert_eq!(
        answer,
        Ok(Command::CheckProfiles(EachProfile {
            request: CheckRequest {
                tests,
                dut: duts[0].clone(),
                selection: Default::default(),
                suite: Some(suite),
            },
            duts,
        }))
    );
}

/// A suite that declares its profiles takes no `--dut` (`SuiteDeclaresDuts`), and its two
/// profiles are no plan's and no bench run's (`SuiteProfiles`): each says so in its words and
/// makes no command. Catches the given `--dut` or the suite's first profile chosen silently, and
/// a refusal without its line.
#[test]
fn a_suites_profiles_are_its_own_and_one_for_a_plan_or_a_bench() {
    let file = written("suite-duts", "night.suite.toml", DECLARING);
    let given = Path::new("duts/a.dut.toml");
    let (answer, err) = made(&request(&file, &[given], simulated()));
    assert_eq!(
        answer,
        Err(SuiteStop::Error(CliError::SuiteDeclaresDuts {
            path: file.clone()
        }))
    );
    assert_eq!(
        err,
        format!(
            "hbs: 묶음 {}이 DUT 프로필을 선언했다. --dut를 함께 쓰지 않는다\n",
            file.display()
        )
    );
    for form in [SuiteForm::Plan, bench()] {
        let (answer, err) = made(&request(&file, &[], form));
        assert_eq!(
            answer,
            Err(SuiteStop::Error(CliError::SuiteProfiles {
                path: file.clone(),
                count: 2,
            }))
        );
        assert_eq!(
            err,
            format!(
                "hbs: 묶음 {}이 DUT 프로필 2개를 선언했다. 이 명령은 프로필 하나를 받는다\n",
                file.display()
            )
        );
    }
}

/// A suite that declares no profile needs `--dut` (the usage error of a missing `--dut`,
/// written by the caller with its usage line), and with one is a run, a bench run or a plan of
/// that profile. Catches a run without a profile, the usage error written twice, and the bench
/// or the plan losing the suite.
#[test]
fn a_suite_without_profiles_takes_the_given_one() {
    let file = written("suite-plain", "plain.suite.toml", PLAIN);
    let (answer, err) = made(&request(&file, &[], SuiteForm::Check));
    assert_eq!(
        answer,
        Err(SuiteStop::Usage(UsageError::Missing { option: "--dut" }))
    );
    assert_eq!(err, "");
    let dut = Path::new("duts/a.dut.toml");
    let suite = InputRef {
        path: file.clone(),
        expected: Some(hbs_files::digest(PLAIN.as_bytes())),
    };
    let tests = vec![beside(&file, &["..", "tests", "a b.hbt"])];
    let given = InputRef {
        path: dut.to_path_buf(),
        expected: None,
    };
    let run = RunRequest {
        tests: tests.clone(),
        dut: given.clone(),
        target: RunTarget::Bench,
        out: PathBuf::from("runs"),
        selection: Default::default(),
        images: Vec::new(),
        require: None,
        expected: None,
        suite: Some(suite.clone()),
    };
    assert_eq!(
        made(&request(&file, &[dut], bench())).0,
        Ok(Command::BenchRun(BenchRunRequest {
            run: run.clone(),
            bench: PathBuf::from("desk.bench.toml"),
            permit: Name::new("night").unwrap(),
        }))
    );
    assert_eq!(
        made(&request(&file, &[dut], simulated())).0,
        Ok(Command::Run(RunRequest {
            target: RunTarget::Simulated,
            ..run
        }))
    );
    assert_eq!(
        made(&request(&file, &[dut], SuiteForm::Plan)).0,
        Ok(Command::PlanSuite(SuitePlanRequest {
            suite,
            tests,
            dut: given,
        }))
    );
}

/// The suite file is read as a load reads its inputs: a file whose name is not
/// `<name>.suite.toml` is the engine's `suite_invalid` refusal in its words, a missing file is
/// the read line of 8.2, and a suite that does not decode writes its diagnostic and then the
/// `Decode` line of 8.2. Nothing else is read. Catches a misnamed suite run under another name,
/// a decode error without its diagnostic, and a refusal that is not a load error (exit 2).
#[test]
fn a_suite_file_that_cannot_be_used_is_a_load_error() {
    let misnamed = written("suite-name", "nightly.toml", PLAIN);
    let (answer, err) = made(&request(&misnamed, &[], SuiteForm::Check));
    match answer {
        Err(SuiteStop::Error(error @ CliError::Suite { .. })) => {
            assert_eq!(error.exit_code(), hbs_record::ExitCode::Errored);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        err,
        "hbs: 실행 묶음: 쓸 수 없음(묶음 파일의 이름은 .suite.toml로 끝난다)\n"
    );
    let missing = misnamed.with_file_name("없음.suite.toml");
    let (answer, err) = made(&request(&missing, &[], SuiteForm::Check));
    assert!(
        matches!(answer, Err(SuiteStop::Error(CliError::Input(_)))),
        "{answer:?}"
    );
    assert!(
        err.starts_with(&format!("hbs: {}: 파일을 읽지 못했다: ", missing.display())),
        "{err}"
    );
    let broken = written(
        "suite-decode",
        "broken.suite.toml",
        "schema = 1\nname = \"broken\"\nstop_on = [\"later\"]\n\n[[entry]]\nfile = \"a.hbt\"\n",
    );
    let (answer, err) = made(&request(&broken, &[], SuiteForm::Check));
    assert_eq!(
        answer,
        Err(SuiteStop::Error(CliError::Decode {
            path: broken.clone()
        }))
    );
    let lines: Vec<&str> = err.lines().collect();
    assert_eq!(lines.len(), 2, "{err}");
    assert!(
        lines[0].starts_with(&format!("{}:3:12 error[word-unknown] ", broken.display())),
        "{err}"
    );
    assert_eq!(
        lines[1],
        format!(
            "hbs: {}: 내용을 쓸 수 없다(문제 진단 1개, 위에 적었다)",
            broken.display()
        )
    );
}
