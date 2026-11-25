//! FX-SIMMON fix F3: a run's state words and the icon level beside them have one mapping, the
//! run's own (`RunView::state_words`, `RunView::state_tone`), which the run panel, its debug
//! toolbar and the monitor's head all use. Every phase and every end cause, by hand, in both
//! languages. The slips: a screen's own mapping drifting from it (the monitor once warned on an
//! end without an outcome where the run panel informed), a cause given another level, words
//! outside the fixed vocabulary of ux 3.
use std::sync::Arc;

use hbs_engine_client::{ClientError, EngineEnd, Known, NotStarted, RefusalData, Target};
use hbs_runs::{EndCause, Phase, ResultsError, RunOutcome, RunTone, RunView};
use hbs_schema::language::Language;

fn view(phase: Phase, cause: Option<EndCause>) -> RunView {
    let mut view = (*hbs_runs::fixtures::starting().current.unwrap()).clone();
    view.phase = phase;
    view.outcome = cause.map(|cause| {
        Arc::new(RunOutcome {
            cause,
            exit: None,
            results: Err(ResultsError::NoRecord),
        })
    });
    view
}

#[test]
fn every_run_state_has_its_words_and_one_icon_level() {
    let refused = EndCause::Refused(NotStarted {
        target: Known::Known(Target::Simulated),
        reason: RefusalData::Busy {
            run: "EXAMPLE0001".into(),
        },
        message: "hbs: 실행 중인 테스트가 있다".into(),
        words: None,
    });
    let cases = [
        (
            view(Phase::Starting, None),
            "Starting",
            "시작 중",
            RunTone::Info,
        ),
        (
            view(Phase::Running, None),
            "Running",
            "실행 중",
            RunTone::Info,
        ),
        (
            view(Phase::StopRequested, None),
            "Stop requested",
            "정지 요청됨",
            RunTone::Warning,
        ),
        (
            view(Phase::Ended, Some(EndCause::Finished)),
            "Finished",
            "끝남",
            RunTone::Info,
        ),
        (
            view(Phase::Ended, Some(EndCause::Stopped)),
            "Stopped",
            "정지 완료",
            RunTone::Warning,
        ),
        (
            view(
                Phase::Ended,
                Some(EndCause::ControlLost(
                    hbs_record::ControlLoss::HeartbeatExpired,
                )),
            ),
            "Finished · Control lost · heartbeat_expired",
            "끝남 · 제어 상실 · heartbeat_expired",
            RunTone::Error,
        ),
        (
            view(
                Phase::Ended,
                Some(EndCause::EngineEnded(EngineEnd::Unknown)),
            ),
            "Engine ended · Unknown",
            "엔진 종료 · 알 수 없음",
            RunTone::Error,
        ),
        (
            view(
                Phase::Ended,
                Some(EndCause::ClientError(Arc::new(ClientError::NotReady))),
            ),
            "Control error · Control channel not ready",
            "제어 오류 · 제어 통로가 준비되지 않음",
            RunTone::Error,
        ),
        (
            view(Phase::Ended, Some(refused)),
            "Run in progress · EXAMPLE0001",
            "실행 중인 테스트가 있음 · EXAMPLE0001 · 엔진 원문 · hbs: 실행 중인 테스트가 있다",
            RunTone::Error,
        ),
        (
            view(
                Phase::Ended,
                Some(EndCause::OutcomeUnknown(EngineEnd::Unknown)),
            ),
            "Outcome unknown · Unknown",
            "결과 불명 · 알 수 없음",
            RunTone::Warning,
        ),
        // An end without an outcome: its words say the outcome is unknown, and warn as that
        // cause does.
        (
            view(Phase::Ended, None),
            "Finished · Outcome unknown",
            "끝남 · 결과 불명",
            RunTone::Warning,
        ),
    ];
    for (run, english, korean, tone) in cases {
        let words = Language::ALL.map(|lang| run.state_words(lang));
        assert_eq!(
            words,
            [english, korean],
            "{:?} {:?}",
            run.phase,
            run.outcome
        );
        assert_eq!(run.state_tone(), tone, "{words:?}");
    }
}
