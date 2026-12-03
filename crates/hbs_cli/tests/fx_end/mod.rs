//! FX-END (FR judgment 96 on the FX-ENG4 request 1): `hbs run` of the example's `s2_flash.hbt`
//! on a copy of `ecu_a` whose `[identify]` the simulator's model does not meet
//! (`fixtures/s7/ends/ecu_a.dut.toml`: `0xEC0A0002`, the model puts `0xEC0A0001`), with the real
//! `hbs-sim.exe`. The identity read before the load refuses the load, and the mismatch ends the
//! run inside its only test: an end without a line of its own that cut the last test and left
//! none unrun. What a person sees is held against what is written by hand: the result lines (the
//! test 중단(신원 불일치) and the end's own line with where it found the run), the exit code, the
//! record's `run_end` line and its fold, and the JUnit and CSV reports of `hbs export`. Before
//! FX-END the result line said `오류` of the refused load and no line said the run ended there;
//! the reports had no end as the test's reason. The other ends are run against the engine's twins
//! in `hbs_engine`'s `stage_three::fx_end`; their words are `src/output.rs`'s. Since FX-ENG5 the
//! check the mismatch cut (line 19) is in the record, `not_evaluated(identity_mismatch)`; the
//! result lines and the reports are the same (a cut line is no check and blocks nothing).

use crate::support;
use hbs_record::{EventBody, ExitCode, NotRunReason, exit_code};
use hbs_schema::{NotEvaluatedReason, ScopeSeg, Verdict};
use std::{ffi::OsString, fs};

const PROFILE: &str = include_str!("../../../../fixtures/s7/ends/ecu_a.dut.toml");

/// The mismatch at the load (line 14, in the step of line 13): exit 2; the result lines; one
/// `run_end` line there, before the test is left, and no `not_run`; the fold; the reports.
/// Catches: the cut test shown as an error with no reason, the end's line missing from the
/// console or the record, another word or spelling of the end, a report without the end.
#[test]
fn an_identity_mismatch_that_cut_the_last_test_is_shown_folded_and_exported() {
    if support::supervised(
        "fx_end::an_identity_mismatch_that_cut_the_last_test_is_shown_folded_and_exported",
    ) {
        return;
    }
    support::assert_user_place_holds_nothing();
    let folder = support::case_folder();
    let hbs = support::frozen_install(&folder.join("install"), support::Simulator::Real);
    let project = folder.join("example");
    support::copy_tree(&support::in_repository("fixtures/s2/example"), &project);
    let dut = project.join("duts").join("ecu_a.dut.toml");
    fs::write(&dut, PROFILE).unwrap();
    let test = project.join("tests").join("s2_flash.hbt");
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
            "ecu_a",
            &[
                "[시뮬레이션 실행] 중단(신원 불일치): Flash and run",
                "[시뮬레이션 실행] 신원 불일치: tests/s2_flash.hbt:14 [file/test:1/step:1]",
            ],
            &run
        ),
        "{stderr}"
    );
    let record = hbs_run_store::read_run(&run).unwrap();
    let ends: Vec<_> = record
        .events
        .iter()
        .enumerate()
        .filter_map(|(at, event)| match &event.body {
            EventBody::RunEnd(end) => Some((at, end.reason, end.step.as_ref().map(|s| s.line))),
            _ => None,
        })
        .collect();
    let [(at, NotRunReason::IdentityMismatch, Some(14))] = ends[..] else {
        panic!("{ends:?}");
    };
    let left = record
        .events
        .iter()
        .position(|event| matches!(&event.body, EventBody::Leave(_)));
    assert!(left.is_some_and(|left| at < left));
    // FX-ENG5 (FR judgment 96 on the FX-END request 3b): the check of the step the mismatch left
    // unentered (line 19, `step:2`) is `not_evaluated(identity_mismatch)`, after the end's line
    // and before the test is left. Before FX-ENG5 the record had no line of it.
    let cut = Verdict::NotEvaluated(NotEvaluatedReason::IdentityMismatch);
    let cut_at: Vec<_> = record
        .events
        .iter()
        .enumerate()
        .filter_map(|(at, event)| match &event.body {
            EventBody::Verdict(verdict) if verdict.verdict == cut => Some((
                at,
                verdict.step.line,
                verdict.step.path.clone(),
                verdict.samples,
            )),
            _ => None,
        })
        .collect();
    let [(cut_at, 19, ref path, 0)] = cut_at[..] else {
        panic!("{cut_at:?}");
    };
    assert_eq!(
        path,
        &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Step(2)]
    );
    let test_left = record.events.iter().position(|event| {
        matches!(&event.body, EventBody::Leave(leave) if leave.scope == hbs_record::ScopeKind::Test)
    });
    assert!(at < cut_at && test_left.is_some_and(|left| cut_at < left));
    assert!(
        !record
            .events
            .iter()
            .any(|event| matches!(&event.body, EventBody::NotRun(_)))
    );
    let result = hbs_run_store::fold_run(&run).unwrap().result;
    assert_eq!(
        result
            .tests
            .iter()
            .map(|test| (test.verdict, test.cut_by))
            .collect::<Vec<_>>(),
        [(Verdict::Aborted, Some(NotRunReason::IdentityMismatch))]
    );
    assert!(
        result.tests[0]
            .lines
            .iter()
            .any(|line| line.step.line == 19 && line.verdict == cut),
        "{:#?}",
        result.tests[0].lines
    );
    assert_eq!(exit_code(&result), ExitCode::Errored);
    for (format, expected) in [
        (
            "csv",
            hbs_record::fixtures::export_v3_of_v2(include_str!(
                "../../../../fixtures/s7/ends/identity-mismatch.csv"
            )),
        ),
        (
            "junit",
            hbs_record::fixtures::export_v3_of_v2(include_str!(
                "../../../../fixtures/s7/ends/identity-mismatch.xml"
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
