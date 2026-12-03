//! FX-ENG4 (FR judgment 96, the request 1 of FX-ENG2, the request 2 of FX-STOP): `hbs run` of
//! two tests (`fixtures/s7/stop/two.hbt` on `board_a`) whose simulator, the replay peer, ends
//! while the first test's `main.on` is outstanding. The port is lost: the first test is an
//! error, the second is unrun for the lost port. What a person sees is held against what is
//! written by hand: the result lines, the exit code, the record's `not_run` line and its fold,
//! and the JUnit and CSV reports of `hbs export`. Before FX-ENG4 the second test was in none of
//! them. The other ends ("make safe", a control loss, an expired limit, a suspend, an unstored
//! safe plan, an identity mismatch, an error of the run) are run against the engine's twins in
//! `hbs_engine`'s `stage_three::fx_eng4`; their words are `src/output.rs`'s.

use crate::support;
use hbs_record::{EventBody, ExitCode, NotRunReason, exit_code};
use std::{ffi::OsString, fs};

const SCRIPT: &str = include_str!("../../../../fixtures/s7/ends/port-lost.script");
const TWO: &str = include_str!("../../../../fixtures/s7/stop/two.hbt");

/// The port lost at `main.on`: exit 2, the result lines (the cut test an error, the second unrun
/// for the lost port, the unknown end state), the record's one `not_run` line after the fault,
/// and the reports. Catches: the second test missing from the lines, the record or the reports
/// (the old engine wrote nothing of it), another word or spelling of the reason.
#[test]
fn a_lost_port_of_hbs_run_leaves_the_next_test_unrun_shown_folded_and_exported() {
    if support::supervised(
        "fx_eng4::a_lost_port_of_hbs_run_leaves_the_next_test_unrun_shown_folded_and_exported",
    ) {
        return;
    }
    support::assert_user_place_holds_nothing();
    let folder = support::case_folder();
    let hbs = support::frozen_install(&folder.join("install"), support::Simulator::Peer(SCRIPT));
    let project = support::project(&folder.join("project"));
    let test = project.join("tests").join("two.hbt");
    fs::write(&test, TWO).unwrap();
    let dut = project.join("duts").join("board_a.dut.toml");
    let out = folder.join("runs");
    let args = support::arguments(&test, &dut, &out);
    let ran = support::run_hbs(&hbs, &args, &folder);
    let stderr = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.exit_code, Some(2), "{stderr}");
    let run = support::run_folder(&out);
    let shown = String::from_utf8(ran.stdout).unwrap();
    assert_eq!(
        support::lf_lines(&shown),
        support::result_lines(
            "board_a",
            &[
                "[시뮬레이션 실행] 오류: Power on draws nominal current",
                "[시뮬레이션 실행] 미평가(포트 상실): Output is off between tests",
                "[시뮬레이션 실행] 끝 상태 main 채널 1: 알 수 없음",
            ],
            &run
        ),
        "{stderr}"
    );
    let record = hbs_run_store::read_run(&run).unwrap();
    let fault = record
        .events
        .iter()
        .position(|event| matches!(&event.body, EventBody::Fault(_)));
    let unrun: Vec<_> = record
        .events
        .iter()
        .enumerate()
        .filter_map(|(at, event)| match &event.body {
            EventBody::NotRun(test) => Some((at, test.step.line, test.reason)),
            _ => None,
        })
        .collect();
    let [(at, 14, NotRunReason::PortLost)] = unrun[..] else {
        panic!("{unrun:?}");
    };
    assert!(fault.is_some_and(|fault| fault < at));
    let result = hbs_run_store::fold_run(&run).unwrap().result;
    assert_eq!(result.not_run.len(), 1);
    assert_eq!(exit_code(&result), ExitCode::Errored);
    for (format, expected) in [
        (
            "csv",
            hbs_record::fixtures::export_v3_of_v2(include_str!(
                "../../../../fixtures/s7/ends/port-lost.csv"
            )),
        ),
        (
            "junit",
            hbs_record::fixtures::export_v3_of_v2(include_str!(
                "../../../../fixtures/s7/ends/port-lost.xml"
            )),
        ),
    ] {
        let args = [
            OsString::from("export"),
            run.as_os_str().into(),
            "--format".into(),
            format.into(),
        ];
        let output = hbs_testkit::run_bounded(&hbs, &args, &folder, b"", support::PROGRAM);
        assert_eq!(output.exit_code, Some(0), "{:?}", output.stderr);
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            expected,
            "{format}"
        );
    }
}
