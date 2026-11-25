//! The result lines and exit codes of `hbs_cli.md` 10 for the nine scenarios of plan 1.3,
//! written by hand, agree with the hand-made folds of contract 19 (`result_<id>()`,
//! `exit_<id>()`), and the input files, reference records and transcripts the scenarios run
//! with are in the repository. The modules below run them: `real` the seven simulator
//! scenarios with the real `hbs-sim.exe` (ACC-1.6), `peer` the replay peer in its place.
//!
//! From S2-N16b on `run` loads with the loader of contract 50 and the stage-2 std pack, so the
//! scenarios give the stage-2 re-issues of their references, `a_<id>` (`fixtures/s2/runs/`,
//! `fixtures/s2/transcripts/`, package S2-C3 row j3, plan W-5, `hbs_cli.md` 20.14): the same
//! project files, the header of 20.8 (the registry content digest, the packs, the stage-2
//! supply type) and the open reply of the stage-2 twin. The stage-1 references stay where
//! they are, as frozen stage-1 references for the crates that still read them (S2-CX deleted
//! none of them: `fixtures/README.md` addendum 5, S2-C decisions 52).
//!
//! The word table below is the table of `hbs_cli.md` 7.2, written again by hand: it is the
//! expectation the implementation is held to, not the implementation.

mod peer;
pub mod real;

use hbs_record::fixtures::{
    exit_fail_current, exit_fail_teardown, exit_foreign_setpoint, exit_limit_static,
    exit_no_verdict, exit_nothing, exit_pass, exit_peer_faults, exit_sim_lost, result_fail_current,
    result_fail_teardown, result_foreign_setpoint, result_limit_static, result_no_verdict,
    result_nothing, result_pass, result_peer_faults, result_sim_lost_cut,
};
use hbs_record::{EndState, ExitCode, RunResult, TestResult};
use hbs_schema::{InconclusiveReason, NotEvaluatedReason, SkipReason, Source, Verdict};

use crate::support::in_repository;

pub struct Scenario {
    pub id: &'static str,
    pub test_file: &'static str,
    pub dut: &'static str,
    /// Whether `hbs.exe` launches a child (a transcript exists).
    pub child: bool,
    pub exit: ExitCode,
    /// The result lines before the folder line, in order (`hbs_cli.md` 10).
    pub lines: &'static [&'static str],
    result: fn() -> RunResult,
    folded_exit: fn() -> ExitCode,
    /// The reference record, the stage-2 re-issue (`fixtures/s2/runs/a_<id>.run.jsonl`); for
    /// `sim_lost` its record of version 3 with the lines the lost port cut
    /// (`fixtures/s7/ports/a_sim_lost.run.jsonl`, FX-PORT).
    pub record: &'static str,
}

// The re-issued reference records `a_<id>` (package S2-C3 row j3).
pub const RUN_PASS: &str = include_str!("../../../../fixtures/s2/runs/a_pass.run.jsonl");
pub const RUN_FAIL_CURRENT: &str =
    include_str!("../../../../fixtures/s2/runs/a_fail_current.run.jsonl");
pub const RUN_FAIL_TEARDOWN: &str =
    include_str!("../../../../fixtures/s2/runs/a_fail_teardown.run.jsonl");
pub const RUN_LIMIT_STATIC: &str =
    include_str!("../../../../fixtures/s3/runs/s3_limit_static.run.jsonl");
pub const RUN_FOREIGN_SETPOINT: &str =
    include_str!("../../../../fixtures/s2/runs/a_foreign_setpoint.run.jsonl");
pub const RUN_NOTHING: &str = include_str!("../../../../fixtures/s2/runs/a_nothing.run.jsonl");
pub const RUN_NO_VERDICT: &str =
    include_str!("../../../../fixtures/s2/runs/a_no_verdict.run.jsonl");
pub const RUN_PEER_FAULTS: &str =
    include_str!("../../../../fixtures/s2/runs/a_peer_faults.run.jsonl");
pub const RUN_SIM_LOST: &str = include_str!("../../../../fixtures/s2/runs/a_sim_lost.run.jsonl");
// FX-PORT: the record a run that lost its port writes since the engine writes the judging lines
// the loss cut (record version 3, `not_evaluated(port_lost)`): `a_sim_lost` of version 3 with
// those lines. `RUN_SIM_LOST` stays the reference of its header (`headers`).
pub const RUN_SIM_LOST_CUT: &str =
    include_str!("../../../../fixtures/s7/ports/a_sim_lost.run.jsonl");

const PEER_FAULTS_LINES: &[&str] = &[
    "[시뮬레이션 실행] 판정 없음: Output is switched on and left on",
    "[시뮬레이션 실행] 오류: Device rejects a setting",
    "[시뮬레이션 실행] 오류: Device fails a setting",
    "[시뮬레이션 실행] 오류: Request is not sent",
    "[시뮬레이션 실행] 오류: Adapter rejects a request",
    "[시뮬레이션 실행] 오류: Outcome of switching off is not known",
    "[시뮬레이션 실행] 오류: Connection fails while switching off",
    "[시뮬레이션 실행] 오류: Reading has an origin this version does not know",
    "[시뮬레이션 실행] 오류: Reading has a value outside its type",
    "[시뮬레이션 실행] 통과: Reading has no earlier time bound",
    "[시뮬레이션 실행] 끝 상태 main 채널 1: 실패",
];

/// Plan 1.3 and ACC-1.6: exit codes 0, 1, 1, 2, 2, 3, 0 for the simulator scenarios and 2, 2
/// for the replay-peer scenarios.
pub static SCENARIOS: [Scenario; 9] = [
    Scenario {
        id: "pass",
        test_file: "pass",
        dut: "board_a",
        child: true,
        exit: ExitCode::Clean,
        lines: &["[시뮬레이션 실행] 통과: Power on draws nominal current"],
        result: result_pass,
        folded_exit: exit_pass,
        record: RUN_PASS,
    },
    Scenario {
        id: "fail_current",
        test_file: "fail_current",
        dut: "board_a",
        child: true,
        exit: ExitCode::Failed,
        lines: &["[시뮬레이션 실행] 실패: Power on draws high current"],
        result: result_fail_current,
        folded_exit: exit_fail_current,
        record: RUN_FAIL_CURRENT,
    },
    Scenario {
        id: "fail_teardown",
        test_file: "fail_teardown",
        dut: "board_a",
        child: true,
        exit: ExitCode::Failed,
        lines: &[
            "[시뮬레이션 실행] 실패: Current is in range from the first sample",
            "[시뮬레이션 실행] 통과: Power on draws nominal current after a failed test",
        ],
        result: result_fail_teardown,
        folded_exit: exit_fail_teardown,
        record: RUN_FAIL_TEARDOWN,
    },
    Scenario {
        id: "limit_static",
        test_file: "limit_static",
        dut: "board_a",
        child: false,
        exit: ExitCode::Errored,
        lines: &[],
        result: result_limit_static,
        folded_exit: exit_limit_static,
        record: RUN_LIMIT_STATIC,
    },
    Scenario {
        id: "foreign_setpoint",
        test_file: "foreign_setpoint",
        dut: "board_a_foreign",
        child: true,
        exit: ExitCode::Errored,
        lines: &["[시뮬레이션 실행] 오류: Output stays off when the setpoint is foreign"],
        result: result_foreign_setpoint,
        folded_exit: exit_foreign_setpoint,
        record: RUN_FOREIGN_SETPOINT,
    },
    Scenario {
        id: "nothing",
        test_file: "nothing",
        dut: "board_a",
        child: false,
        exit: ExitCode::NothingRan,
        lines: &[],
        result: result_nothing,
        folded_exit: exit_nothing,
        record: RUN_NOTHING,
    },
    Scenario {
        id: "no_verdict",
        test_file: "no_verdict",
        dut: "board_a",
        child: true,
        exit: ExitCode::Clean,
        lines: &["[시뮬레이션 실행] 판정 없음: Output switches without a check"],
        result: result_no_verdict,
        folded_exit: exit_no_verdict,
        record: RUN_NO_VERDICT,
    },
    Scenario {
        id: "peer_faults",
        test_file: "peer_faults",
        dut: "board_a",
        child: true,
        exit: ExitCode::Errored,
        lines: PEER_FAULTS_LINES,
        result: result_peer_faults,
        folded_exit: exit_peer_faults,
        record: RUN_PEER_FAULTS,
    },
    Scenario {
        id: "sim_lost",
        test_file: "pass",
        dut: "board_a",
        child: true,
        exit: ExitCode::Errored,
        lines: &[
            "[시뮬레이션 실행] 오류: Power on draws nominal current",
            "[시뮬레이션 실행] 끝 상태 main 채널 1: 알 수 없음",
        ],
        result: result_sim_lost_cut,
        folded_exit: exit_sim_lost,
        record: RUN_SIM_LOST_CUT,
    },
];

/// The scenario `id`.
pub fn scenario(id: &str) -> &'static Scenario {
    SCENARIOS
        .iter()
        .find(|scenario| scenario.id == id)
        .unwrap_or_else(|| panic!("no scenario {id}"))
}

fn stage_label(source: Source) -> &'static str {
    match source {
        Source::Simulated => "시뮬레이션 실행",
        Source::Bench => "벤치 실행",
    }
}

fn inconclusive(reason: InconclusiveReason) -> &'static str {
    match reason {
        InconclusiveReason::PausedInWindow => "창 안에서 일시 정지",
        InconclusiveReason::NoSample => "표본 없음",
        InconclusiveReason::EdgeStraddle => "가장자리에 걸침",
        InconclusiveReason::ObservationGap => "관측 공백",
        InconclusiveReason::TooFewSamples => "표본 부족",
        InconclusiveReason::WeakOrigin => "약한 근거",
        other => panic!("hbs_cli.md 7.2 has no word for {other:?}"),
    }
}

fn not_evaluated(reason: NotEvaluatedReason) -> &'static str {
    match reason {
        NotEvaluatedReason::EarlierFailure => "앞의 실패",
        NotEvaluatedReason::EarlierError => "앞의 오류",
        other => panic!("hbs_cli.md 7.2 has no word for {other:?}"),
    }
}

fn skipped(reason: SkipReason) -> &'static str {
    match reason {
        SkipReason::NotApplicable => "해당 없음",
        SkipReason::FeatureMissing => "필요한 기능 없음",
        other => panic!("hbs_cli.md 7.2 has no word for {other:?}"),
    }
}

fn verdict_word(verdict: Verdict) -> String {
    match verdict {
        Verdict::Pass => "통과".to_owned(),
        Verdict::Fail => "실패".to_owned(),
        Verdict::Inconclusive(reason) => format!("판정 불가({})", inconclusive(reason)),
        Verdict::NotEvaluated(reason) => format!("미평가({})", not_evaluated(reason)),
        Verdict::Error => "오류".to_owned(),
        Verdict::Skipped(reason) => format!("건너뜀({})", skipped(reason)),
        Verdict::Aborted => "중단".to_owned(),
        Verdict::NoVerdict => "판정 없음".to_owned(),
    }
}

fn test_line(source: Source, test: &TestResult) -> String {
    let mut words = verdict_word(test.verdict);
    if test.file_setup_failed {
        words.push_str(", 파일 준비 실패");
    }
    if test.setup_failed {
        words.push_str(", 준비 실패");
    }
    if test.cleanup_failed {
        words.push_str(", 정리 실패");
    }
    format!("[{}] {words}: {}", stage_label(source), test.title)
}

fn end_state_word(state: EndState) -> Option<&'static str> {
    match state {
        EndState::Confirmed => None,
        EndState::Commanded => Some("지령됨(확인 불가)"),
        EndState::Failed => Some("실패"),
        EndState::Unknown => Some("알 수 없음"),
    }
}

/// The lines of `hbs_cli.md` 7.1 that come from the fold, without the folder line. No
/// scenario runs without a model, so no line `DUT 모델 없음` is expected. No scenario has a file
/// scope whose setup or cleanup went wrong either, so no file line (7.1 row 3) is expected: the
/// path of such a line comes from the header, and the runs that have one write it by hand
/// (`streams::example`).
pub fn lines_of(result: &RunResult) -> Vec<String> {
    assert!(
        result
            .files
            .iter()
            .all(|file| !file.setup_failed && !file.cleanup_failed),
        "a scenario with a file scope that went wrong: write its lines by hand: {result:?}"
    );
    let label = stage_label(result.source);
    let tests = result
        .tests
        .iter()
        .map(|test| test_line(result.source, test));
    let ends = result.end_states.iter().filter_map(|end| {
        end_state_word(end.state).map(|word| {
            format!(
                "[{label}] 끝 상태 {} 채널 {}: {word}",
                end.role.as_str(),
                end.channel
            )
        })
    });
    tests.chain(ends).collect()
}

#[test]
fn the_hand_written_result_lines_agree_with_the_hand_made_folds() {
    for scenario in &SCENARIOS {
        let expected: Vec<String> = scenario
            .lines
            .iter()
            .map(|line| (*line).to_owned())
            .collect();
        assert_eq!(lines_of(&(scenario.result)()), expected, "{}", scenario.id);
    }
}

#[test]
fn the_exit_codes_of_the_plan_agree_with_the_hand_made_folds() {
    for scenario in &SCENARIOS {
        assert_eq!((scenario.folded_exit)(), scenario.exit, "{}", scenario.id);
    }
}

#[test]
fn no_result_line_calls_a_test_without_a_verdict_passed() {
    // ER-8: 판정 없음 is never shown as 통과.
    let no_verdict = result_no_verdict();
    for line in lines_of(&no_verdict) {
        assert!(!line.contains("통과"), "{line}");
    }
    assert_eq!(no_verdict.tests[0].verdict, Verdict::NoVerdict);
}

#[test]
fn the_words_of_a_failed_setup_and_a_failed_cleanup_follow_the_verdict() {
    let mut test = result_pass().tests[0].clone();
    test.cleanup_failed = true;
    assert_eq!(
        test_line(Source::Simulated, &test),
        "[시뮬레이션 실행] 통과, 정리 실패: Power on draws nominal current"
    );
    test.verdict = Verdict::Error;
    test.setup_failed = true;
    assert_eq!(
        test_line(Source::Simulated, &test),
        "[시뮬레이션 실행] 오류, 준비 실패, 정리 실패: Power on draws nominal current"
    );
}

#[test]
fn every_scenario_has_its_inputs_and_its_references_in_the_repository() {
    for scenario in &SCENARIOS {
        let mut files = vec![
            format!("fixtures/s1/project/tests/{}.hbt", scenario.test_file),
            format!("fixtures/s1/project/duts/{}.dut.toml", scenario.dut),
            format!("fixtures/s1/project/duts/{}.sim.toml", scenario.dut),
            format!("fixtures/s2/runs/a_{}.run.jsonl", scenario.id),
        ];
        let transcript = format!("fixtures/s2/transcripts/a_{}.transcript", scenario.id);
        let has_transcript = in_repository(&transcript).is_file();
        assert_eq!(has_transcript, scenario.child, "{transcript}");
        if scenario.child {
            files.push(transcript);
        }
        for file in files {
            assert!(
                in_repository(&file).is_file(),
                "{}: {file} is missing",
                scenario.id
            );
        }
    }
}
