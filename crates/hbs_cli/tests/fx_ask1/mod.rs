//! Package FX-ASK1: the person lines `ask` and `operator` through the real `hbs.exe` and
//! simulator. The command line has no channel to a person, so an `ask` is 판정 불가(운영자 없음)
//! and an `operator` cuts its test: the judging line after it is 미평가(운영자 없음) and the
//! teardown runs. The record is the hand record of version 4, byte for byte outside the masked
//! members of the header, and the reports of it are the hand reports.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use hbs_record::{EventBody, OperatorAnswer};
use hbs_schema::{InconclusiveReason, Verdict};

use crate::support::{self, Simulator};

const TEST: &str = include_str!("../../../../fixtures/s9/operator/operator.hbt");
const RECORD: &str = include_str!("../../../../fixtures/s9/operator/operator.run.jsonl");
const JUNIT: &str = include_str!("../../../../fixtures/s9/operator/operator.xml");

/// The CSV report of the hand record (export version 2), by hand: the test is 판정 불가 for its
/// `ask`, the deciding line is the `ask` with its answer `none` and the person's answer as its
/// origin.
const CSV: &str = concat!(
    "export_version,kind,source,rehearsal,file,line,id,title,verdict,reason,checks,verification,dut,dut_digest,dut_model,evidence_line,expected,observed,origin\r\n",
    "2,test,simulated,false,tests/operator.hbt,3,operator,Asked and told without an operator,inconclusive,no_operator,1,,board_a,sha256:3173ba07b5c71a3332a68573292abb667b8eb144b1f5fbf1171d7dfe9e4aff6c,sha256:1446f334f5d7cd2dcb114e1ac3f5becc9f222967b345d1b337f2b92b2b0cf7a8,8,\"ask \"\"Is the LED green?\"\"\",none,operator_answer\r\n",
);

/// The line report of the hand record (line export version 1), by hand: the `ask` with its
/// answer, the person's answer as its origin and the time of its asking, then the line the
/// `operator` cut.
const LINES: &str = concat!(
    "export_version,source,rehearsal,dut,file,test_line,id,title,n,kind,part,line_file,line,text,mode,name,verdict,reason,value,unit,origin,samples,op,min,min_unit,min_from,max,max_unit,max_from,clock,from_ns,to_ns\r\n",
    "1,simulated,false,board_a,tests/operator.hbt,3,operator,Asked and told without an operator,7,verdict,body,tests/operator.hbt,8,\"ask \"\"Is the LED green?\"\"\",ask,,inconclusive,no_operator,none,,operator_answer,0,,,,,,,,virtual,0,0\r\n",
    "1,simulated,false,board_a,tests/operator.hbt,3,operator,Asked and told without an operator,9,verdict,body,tests/operator.hbt,10,expect main.output == on,expect,,not_evaluated,no_operator,,,,0,==,,,,,,,,,\r\n",
);

/// Fix round 1 (judgments C1 and C2, F2): three tests a person line without an answer cut. The
/// first only by its body's `operator`, the second by its setup's `ask`, the third by its
/// setup's `operator`.
const CUT_TEST: &str = include_str!("../../../../fixtures/s9/operator/cut.hbt");
const CUT_RECORD: &str = include_str!("../../../../fixtures/s9/operator/cut.run.jsonl");
const CUT_JUNIT: &str = include_str!("../../../../fixtures/s9/operator/cut.xml");

/// The CSV report of the second hand record, by hand: each test is 판정 불가(운영자 없음) with no
/// check; the deciding line of a test an `operator` cut is that `operator` line (C2), the one of
/// the test whose setup's `ask` cut it is that `ask`; each with the answer `none` and the
/// person's answer as its origin.
const CUT_CSV: &str = concat!(
    "export_version,kind,source,rehearsal,file,line,id,title,verdict,reason,checks,verification,dut,dut_digest,dut_model,evidence_line,expected,observed,origin\r\n",
    "2,test,simulated,false,tests/cut.hbt,3,told,Told without an operator,inconclusive,no_operator,0,,board_a,sha256:3173ba07b5c71a3332a68573292abb667b8eb144b1f5fbf1171d7dfe9e4aff6c,sha256:1446f334f5d7cd2dcb114e1ac3f5becc9f222967b345d1b337f2b92b2b0cf7a8,5,\"operator \"\"Press the reset button\"\"\",none,operator_answer\r\n",
    "2,test,simulated,false,tests/cut.hbt,8,asked,Asked before the body,inconclusive,no_operator,0,,board_a,sha256:3173ba07b5c71a3332a68573292abb667b8eb144b1f5fbf1171d7dfe9e4aff6c,sha256:1446f334f5d7cd2dcb114e1ac3f5becc9f222967b345d1b337f2b92b2b0cf7a8,11,\"ask \"\"Is the board seated?\"\"\",none,operator_answer\r\n",
    "2,test,simulated,false,tests/cut.hbt,15,prepared,Told before the body,inconclusive,no_operator,0,,board_a,sha256:3173ba07b5c71a3332a68573292abb667b8eb144b1f5fbf1171d7dfe9e4aff6c,sha256:1446f334f5d7cd2dcb114e1ac3f5becc9f222967b345d1b337f2b92b2b0cf7a8,18,\"operator \"\"Plug the cable\"\"\",none,operator_answer\r\n",
);

fn word(text: &str) -> OsString {
    OsString::from(text)
}

fn text(bytes: &[u8]) -> String {
    match String::from_utf8(bytes.to_vec()) {
        Ok(text) => text,
        Err(error) => panic!("the output is UTF-8: {error}"),
    }
}

/// What a run of a hand test left: the install that ran it, its project and its run folder,
/// and what it printed.
struct Ran {
    hbs: PathBuf,
    project: PathBuf,
    run: PathBuf,
    stdout: String,
}

fn fail<T>(error: std::io::Error) -> T {
    panic!("{error}")
}

/// `hbs run --simulated` of `test` as `tests/<file>` in a project of the s1 `board_a`
/// profiles, by the real `hbs.exe` and simulator. The run exits 1 (판정 불가).
fn run_without_an_operator(file: &str, test: &str) -> Ran {
    let case = support::case_folder();
    let hbs = support::frozen_install(&case.join("install"), Simulator::Real);
    let project = case.join("project");
    fs::create_dir_all(project.join("tests")).unwrap_or_else(fail);
    fs::write(project.join("tests").join(file), test).unwrap_or_else(fail);
    let duts = project.join("duts");
    fs::create_dir_all(&duts).unwrap_or_else(fail);
    for name in ["board_a.dut.toml", "board_a.sim.toml"] {
        fs::copy(
            support::in_repository(&format!("fixtures/s1/project/duts/{name}")),
            duts.join(name),
        )
        .unwrap_or_else(fail);
    }
    let ran = support::run_hbs(
        &hbs,
        &[
            word("run"),
            word(&format!("tests/{file}")),
            word("--dut"),
            word("duts/board_a.dut.toml"),
            word("--simulated"),
            word("--out"),
            word("runs"),
        ],
        &project,
    );
    assert_eq!(ran.exit_code, Some(1), "{}", text(&ran.stderr));
    let run = support::run_folder(&project.join("runs"));
    Ran {
        hbs,
        project,
        run,
        stdout: text(&ran.stdout),
    }
}

/// Each report of the run is its hand report, byte for byte.
fn assert_reports(ran: &Ran, reports: &[(&str, &str)]) {
    for (format, expected) in reports {
        let output = support::run_hbs(
            &ran.hbs,
            &[
                word("export"),
                ran.run.clone().into_os_string(),
                word("--format"),
                word(format),
            ],
            &ran.project,
        );
        assert_eq!(output.exit_code, Some(0), "{}", text(&output.stderr));
        // The hand reports are of export version 2 and line report version 1: this version adds
        // its columns (SLOT-N2; none of these lines has a note or a warning).
        let expected = match *format {
            "csv-lines" => hbs_record::fixtures::line_export_v2_of_v1(expected, &[]),
            _ => hbs_record::fixtures::export_v3_of_v2(expected),
        };
        assert_eq!(text(&output.stdout), expected, "{format}");
    }
}

/// Acceptance 2 and 4 (the reports): `hbs run --simulated` of a test with an `ask` and an
/// `operator` writes the hand record of version 4 and exits 1 (판정 불가); its result line says
/// 판정 불가(운영자 없음); its JUnit, CSV and line reports are the hand reports. Catches: a host
/// that waits for an answer or gives another one, an `ask` judged without a person, an
/// `operator` that does not cut its test or skips the teardown, a cut line with another reason,
/// virtual time that runs while a person is asked, a record version other than 4, and a report
/// that does not read version 4 or loses the person's answer.
#[test]
fn a_run_without_an_operator_is_indeterminate_and_cuts_at_the_operator_line() {
    if support::supervised(
        "fx_ask1::a_run_without_an_operator_is_indeterminate_and_cuts_at_the_operator_line",
    ) {
        return;
    }
    let ran = run_without_an_operator("operator.hbt", TEST);
    assert!(
        support::lf_lines(&ran.stdout).contains(
            &"[시뮬레이션 실행] 판정 불가(운영자 없음): Asked and told without an operator"
        ),
        "{}",
        ran.stdout
    );
    support::assert_record(&ran.run, RECORD, "fx_ask1");
    let record = hbs_run_store::read_run(&ran.run).unwrap();
    let answers: Vec<OperatorAnswer> = record
        .events
        .iter()
        .filter_map(|event| match &event.body {
            EventBody::Ask(line) | EventBody::Operator(line) => Some(line.answer),
            _ => None,
        })
        .collect();
    assert_eq!(
        answers,
        [OperatorAnswer::NoOperator, OperatorAnswer::NoOperator]
    );
    let result = hbs_run_store::fold_run(&ran.run).unwrap().result;
    assert_eq!(
        result.tests[0].verdict,
        Verdict::Inconclusive(InconclusiveReason::NoOperator)
    );
    assert_reports(
        &ran,
        &[("junit", JUNIT), ("csv", CSV), ("csv-lines", LINES)],
    );
}

/// Fix round 1 (judgments C1, C2; F2): `hbs run --simulated` of three tests a person line
/// without an answer cut writes the second hand record and exits 1. Each test is
/// 판정 불가(운영자 없음), none a setup failure (준비 실패), and the lines after the cut are
/// 미평가(운영자 없음). The JUnit and CSV reports name the cutting `operator` line as the
/// deciding line of a test it cut, with its answer `none` and the person's answer as its
/// origin, and the setup's `ask` of the test it cut. Catches: a setup's `ask` without an answer
/// that fails the setup or does not cut it, a setup's `operator` folded as a setup failure, a
/// report whose deciding line of an `operator`'s cut is empty or another line.
#[test]
fn the_tests_a_person_line_without_an_answer_cut_are_indeterminate_and_name_that_line() {
    if support::supervised(
        "fx_ask1::the_tests_a_person_line_without_an_answer_cut_are_indeterminate_and_name_that_line",
    ) {
        return;
    }
    let ran = run_without_an_operator("cut.hbt", CUT_TEST);
    let shown = support::lf_lines(&ran.stdout);
    for title in [
        "Told without an operator",
        "Asked before the body",
        "Told before the body",
    ] {
        let line = format!("[시뮬레이션 실행] 판정 불가(운영자 없음): {title}");
        assert!(shown.contains(&line.as_str()), "{}", ran.stdout);
    }
    support::assert_record(&ran.run, CUT_RECORD, "fx_ask1 cut");
    let result = hbs_run_store::fold_run(&ran.run).unwrap().result;
    assert_eq!(result.tests.len(), 3, "{:#?}", result.tests);
    for test in &result.tests {
        assert_eq!(
            test.verdict,
            Verdict::Inconclusive(InconclusiveReason::NoOperator),
            "{}",
            test.title
        );
        assert!(!test.setup_failed, "{}", test.title);
    }
    assert_reports(&ran, &[("junit", CUT_JUNIT), ("csv", CUT_CSV)]);
}

/// The hand records hold their test's copy by the digest their header names (the reports read
/// the copy, `hbs_record.md`): the test file's bytes hash to it. Catches a hand record whose
/// digest names another file.
#[test]
fn the_hand_record_names_the_test_file_by_its_digest() {
    for (record, test, file) in [
        (RECORD, TEST, "fixtures/s9/operator/operator.hbt"),
        (CUT_RECORD, CUT_TEST, "fixtures/s9/operator/cut.hbt"),
    ] {
        let first = record.lines().next().unwrap();
        let read = hbs_wire::record::decode_line(first, &hbs_schema::UnitTable::product()).unwrap();
        let EventBody::Header(header) = read.value.body else {
            panic!("no header: {first}");
        };
        let digest = hbs_files::digest(test.as_bytes());
        let tests: Vec<&hbs_schema::Digest> = header
            .inputs
            .iter()
            .filter(|input| input.kind == hbs_record::InputKind::Test)
            .map(|input| &input.input)
            .collect();
        assert_eq!(tests, [&digest], "{file}");
        assert!(Path::new(&support::in_repository(file)).is_file());
    }
}
