//! A run that preflight refuses (`hbs_cli.md` 20.7 step 8, 20.9; S2-C decisions 40 item 3 as
//! decisions 51 C5 fixed it), a plan the checks of another file than the first refuse (20.19
//! item 6; decisions 51 F7), and the selection written as given (20.8), without a simulator.
//! In the first, the plan passes its checks, so preflight looks at it before anything is
//! launched. A refusal is a run: the record holds the header, the `refused` line of the stage
//! `preflight` with no diagnostic and one item per refusal (its kind's spelling, its subject,
//! and the place of its line when it names one), and the tail; the exit code is 2 (OD-8); the
//! error stream has one line per refusal, `hbs: [사전 점검] <종류>: <subject>`, the kind its word
//! of ux 3 and its spelling when ux 3 has a word for it (FX-CLI5), else its spelling.
//!
//! The slips these catch: a refused plan run anyway, a refusal recorded as a diagnostic (with a
//! layer or a severity), a place made up for a refusal about the profile's image, a place of
//! another line, another kind's spelling, a line in the form of 7.3, the detail of an unreadable
//! image dropped, a hash in the header of an image that was not present, an exit code other than
//! 2, the diagnostics of a second test file left out of the `refused` line (or held with the
//! first file's digest or place), and a selection dropped from the header or written otherwise
//! than given.

use std::fs;
use std::path::{Path, PathBuf};

use hbs_cli::{HostLimits, InputRef, Install, run};
use hbs_files::fixtures::example_project;
use hbs_record::{EventBody, ExitCode, PreflightRefusal, RefusalStage, Refused, RefusedPlace};
use hbs_schema::{Name, UnitTable};
use hbs_testkit::scratch_dir;
use hbs_text::{ByteRange, Position};
use hbs_wire::record::decode_line;

use crate::support::{
    copy_tree, lines_of, product_packs, project, record_lines, request, run_folder,
};

/// A case: the example project copied into a folder with Hangul and a space, an install with
/// the product pack place and no simulator.
struct Case {
    root: PathBuf,
    install: Install,
    project: PathBuf,
}

impl Case {
    fn new(prefix: &str) -> Case {
        let root = scratch_dir(prefix).join("점검 시험");
        let installed = root.join("설치 폴더");
        product_packs(&installed);
        let project = root.join("프로젝트 폴더");
        copy_tree(&example_project(), &project);
        Case {
            install: Install::beside(&installed.join("hbs.exe")),
            project,
            root,
        }
    }

    /// Runs `test` of the project on `ecu_a`: the exit code, the lines of the output and of the
    /// error stream, and the record's lines after its header.
    fn run(&self, test: &Path) -> (ExitCode, Vec<String>, Vec<String>, Vec<EventBody>) {
        let out = self.root.join("기록 폴더");
        let given = request(
            test,
            &self.project.join("duts").join("ecu_a.dut.toml"),
            &out,
        );
        let (mut said, mut err) = (Vec::new(), Vec::new());
        let result = run(
            &given,
            &self.install,
            &HostLimits::PRODUCT,
            "0.0.0",
            &mut said,
            &mut err,
        );
        let err = lines_of(&err);
        let Ok(code) = result else {
            panic!("{result:?}: {err:?}");
        };
        let lines = record_lines(&run_folder(&out));
        // The example project's packs declare no unit: the product table reads its lines.
        let events = lines[1..]
            .iter()
            .map(|line| decode_line(line, &UnitTable::product()).unwrap().value.body)
            .collect();
        (code, lines_of(&said), err, events)
    }

    fn remove(self) {
        fs::remove_dir_all(self.root.parent().unwrap()).unwrap();
    }
}

/// The image of `ecu_a` is not there: `image-missing` about the image `app`, without a place
/// (the refusal is about the profile, `hbs_plan.md` 6.3), and the header holds no hash of it.
#[test]
fn a_missing_image_refuses_the_run_without_a_place() {
    let case = Case::new("cli-refusal-image");
    fs::remove_file(case.project.join("build").join("ecu_a").join("app.elf")).unwrap();
    let test = case.project.join("tests").join("s2_flash.hbt");
    let (code, out, err, events) = case.run(&test);
    assert_eq!(code, ExitCode::Errored);
    // The profile line, then the folder line (FX-STOP: the profile is shown once a run).
    assert_eq!(
        out.len(),
        2,
        "only the profile and the folder line: {out:?}"
    );
    assert_eq!(out[0], crate::support::profile_line("ecu_a"));
    assert_eq!(
        events,
        [
            EventBody::Refused(Refused {
                session: None,
                stage: RefusalStage::Preflight,
                diagnostics: Vec::new(),
                preflight: vec![PreflightRefusal {
                    kind: "image-missing".to_owned(),
                    subject: "app".to_owned(),
                    place: None,
                }],
            }),
            EventBody::Tail,
        ]
    );
    assert_eq!(
        err.last().map(String::as_str),
        Some("hbs: [사전 점검] image-missing: app"),
        "{err:?}"
    );
    let header = crate::scenarios::real::header(&run_folder(&case.root.join("기록 폴더")));
    assert!(header.images.is_empty(), "{:?}", header.images);
    case.remove();
}

/// The image of `ecu_a` is an empty file: `image-unreadable` about `app`, and its line says what
/// the fact of the image says (20.9: `빈 파일`).
#[test]
fn an_unreadable_image_is_said_with_what_its_fact_says() {
    let case = Case::new("cli-refusal-unreadable");
    fs::write(
        case.project.join("build").join("ecu_a").join("app.elf"),
        b"",
    )
    .unwrap();
    let test = case.project.join("tests").join("s2_flash.hbt");
    let (code, _, err, events) = case.run(&test);
    assert_eq!(code, ExitCode::Errored);
    let [EventBody::Refused(refused), EventBody::Tail] = events.as_slice() else {
        panic!("{events:?}");
    };
    assert_eq!(
        refused.preflight,
        [PreflightRefusal {
            kind: "image-unreadable".to_owned(),
            subject: "app".to_owned(),
            place: None,
        }]
    );
    assert_eq!(
        err.last().map(String::as_str),
        Some("hbs: [사전 점검] image-unreadable: app (빈 파일)"),
        "{err:?}"
    );
    case.remove();
}

/// A line that calls a member the role's twin has no entry for (`debugger.step`):
/// `cannot-simulate` about `probe.step`, at the place of that line, in the test file's digest.
#[test]
fn a_member_the_twin_cannot_simulate_refuses_the_run_at_its_line() {
    let case = Case::new("cli-refusal-simulate");
    let text = "uses debugger probe\n\ntest Step once\n  probe.step\n";
    let test = case.project.join("tests").join("한 걸음 시험.hbt");
    fs::write(&test, text).unwrap();
    let (code, _, err, events) = case.run(&test);
    assert_eq!(code, ExitCode::Errored);
    let start = text.find("probe.step").unwrap();
    assert_eq!(
        events,
        [
            EventBody::Refused(Refused {
                session: None,
                stage: RefusalStage::Preflight,
                diagnostics: Vec::new(),
                preflight: vec![PreflightRefusal {
                    kind: "cannot-simulate".to_owned(),
                    subject: "probe.step".to_owned(),
                    place: Some(RefusedPlace {
                        input: hbs_files::digest(text.as_bytes()),
                        position: Position { line: 4, column: 3 },
                        range: ByteRange {
                            start,
                            end: start + "probe.step".len(),
                        },
                    }),
                }],
            }),
            EventBody::Tail,
        ]
    );
    // The place is the record's; the line names the kind and the member (20.9).
    assert_eq!(
        err.last().map(String::as_str),
        Some("hbs: [사전 점검] 시뮬레이션할 수 없음 · cannot-simulate: probe.step"),
        "{err:?}"
    );
    case.remove();
}

/// F7 (S2-C decisions 51; `hbs_cli.md` 20.19 item 6): two test files, the first clean and the
/// second calling a member its role's type does not declare. The plan's checks refuse it for the
/// second file alone: the `refused` line holds that file's diagnostic, with the second file's
/// digest and the place in its text, and the error stream counts it. Slips: only the first
/// file's diagnostics taken (the line would hold none and the count would be 0), the first
/// file's digest, a place counted in another text.
#[test]
fn a_plan_the_checks_of_its_second_file_refuse_holds_that_file_s_diagnostic() {
    let case = Case::new("cli-refusal-second");
    let first = case.project.join("tests").join("s1_boot.hbt");
    let text = "uses supply main\n\ntest Second file\n  main.nosuch\n";
    let second = case.project.join("tests").join("둘째 파일.hbt");
    fs::write(&second, text).unwrap();
    let out = case.root.join("기록 폴더");
    let mut given = request(
        &first,
        &case.project.join("duts").join("ecu_a.dut.toml"),
        &out,
    );
    given.tests.push(InputRef {
        path: second.clone(),
        expected: None,
    });
    let (mut said, mut err) = (Vec::new(), Vec::new());
    let result = run(
        &given,
        &case.install,
        &HostLimits::PRODUCT,
        "0.0.0",
        &mut said,
        &mut err,
    );
    let err = lines_of(&err);
    assert_eq!(result, Ok(ExitCode::Errored), "{err:?}");
    let lines = record_lines(&run_folder(&out));
    let events: Vec<EventBody> = lines[1..]
        .iter()
        .map(|line| decode_line(line, &UnitTable::product()).unwrap().value.body)
        .collect();
    let [EventBody::Refused(refused), EventBody::Tail] = events.as_slice() else {
        panic!("{events:?}");
    };
    assert_eq!(refused.stage, RefusalStage::StaticCheck);
    assert!(refused.preflight.is_empty(), "{refused:?}");
    let [diagnostic] = refused.diagnostics.as_slice() else {
        panic!("one diagnostic of the second file: {refused:?}");
    };
    assert_eq!(diagnostic.input, hbs_files::digest(text.as_bytes()));
    let document = hbs_text::TextDocument::parse(text.as_bytes()).unwrap();
    assert_eq!(
        diagnostic.position,
        document.position(diagnostic.range.start).unwrap()
    );
    assert_eq!(diagnostic.position.line, 4, "{diagnostic:?}");
    // The diagnostic's line at the second file's path, then the count of the `refused` line.
    let at = format!("{}:4:", second.display());
    assert!(err.iter().any(|line| line.starts_with(&at)), "{err:?}");
    assert_eq!(
        err.last().map(String::as_str),
        Some("hbs: 정적 검사가 계획을 거부했다(진단 1개). 테스트를 돌리지 않았다"),
        "{err:?}"
    );
    case.remove();
}

/// The selection is written as given, in command-line order, also when the run runs nothing
/// (a plan without a test): `--test` texts as written, `--tag` names. Slips: the selection
/// dropped, reordered or merged; a selection written when none was given.
#[test]
fn the_selection_is_written_as_given() {
    let root = scratch_dir("cli-refusal-selection").join("선택 시험");
    let installed = root.join("설치 폴더");
    product_packs(&installed);
    let install = Install::beside(&installed.join("hbs.exe"));
    let project = project(&root.join("프로젝트 폴더"));
    let out = root.join("기록 폴더");
    let nothing = project.join("tests").join("nothing.hbt");
    let mut given = request(
        &nothing,
        &project.join("duts").join("board_a.dut.toml"),
        &out,
    );
    given.tests.push(InputRef {
        path: nothing.clone(),
        expected: None,
    });
    given.selection.tests = vec!["b 시험".to_owned(), "-a".to_owned(), "b 시험".to_owned()];
    given.selection.tags = vec![Name::new("slow").unwrap(), Name::new("fast").unwrap()];
    let (mut said, mut err) = (Vec::new(), Vec::new());
    let result = run(
        &given,
        &install,
        &HostLimits::PRODUCT,
        "0.0.0",
        &mut said,
        &mut err,
    );
    assert_eq!(result, Ok(ExitCode::NothingRan));
    let header = crate::scenarios::real::header(&run_folder(&out));
    assert_eq!(header.selection.tests, given.selection.tests);
    assert_eq!(header.selection.tags, given.selection.tags);
    let tests = header
        .inputs
        .iter()
        .filter(|input| input.kind == hbs_record::InputKind::Test)
        .count();
    assert_eq!(tests, 2);
    fs::remove_dir_all(root.parent().unwrap()).unwrap();
}

/// E2e-1 of the stage-wide review (`hbs_plan.md` 6.2, `hbs_engine.md` 16.11 "조건의 묶음"):
/// `ecu_a`'s `[identify]` condition with a parameter `read32` does not declare (`adr`), and
/// `s2_flash`'s `destructive` load. Preflight binds the condition by the engine's rule and
/// refuses the run before anything is launched (the install has no simulator):
/// `identify-unbound` about the condition's place, without a place in a test file, exit 2, the
/// line of 20.9. Slips: the run launched and stopped by the engine as an internal fault (exit
/// 4), another kind or subject, a place made up.
#[test]
fn an_identify_condition_that_does_not_bind_refuses_the_run_before_the_simulator() {
    let case = Case::new("cli-refusal-identify");
    let dut = case.project.join("duts").join("ecu_a.dut.toml");
    let text = fs::read_to_string(&dut).unwrap();
    assert_eq!(text.matches("probe.read32 addr=").count(), 1);
    fs::write(
        &dut,
        text.replace("probe.read32 addr=", "probe.read32 adr="),
    )
    .unwrap();
    let test = case.project.join("tests").join("s2_flash.hbt");
    let (code, out, err, events) = case.run(&test);
    assert_eq!(code, ExitCode::Errored, "{err:?}");
    // The profile line, then the folder line (FX-STOP: the profile is shown once a run).
    assert_eq!(
        out.len(),
        2,
        "only the profile and the folder line: {out:?}"
    );
    assert_eq!(out[0], crate::support::profile_line("ecu_a"));
    assert_eq!(
        events,
        [
            EventBody::Refused(Refused {
                session: None,
                stage: RefusalStage::Preflight,
                diagnostics: Vec::new(),
                preflight: vec![PreflightRefusal {
                    kind: "identify-unbound".to_owned(),
                    subject: "identify.check[1]".to_owned(),
                    place: None,
                }],
            }),
            EventBody::Tail,
        ]
    );
    assert_eq!(
        err.last().map(String::as_str),
        Some("hbs: [사전 점검] identify-unbound: identify.check[1]"),
        "{err:?}"
    );
    case.remove();
}
