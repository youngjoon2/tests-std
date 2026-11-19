use gpui::SharedString;
use hbs_project::{run::RunId, run_control::*};

pub(crate) const ABSENT: &str = "제공 안 됨";
pub(crate) const CONNECTION_HELP: &str = "상태 표시줄의 hilbench 항목에서 연결";
pub(crate) const FORGET_HELP: &str = "기록에서 지움(원격 취소 아님)";

#[derive(Clone)]
pub(crate) struct AvailabilityText {
    pub enabled: bool,
    pub text: SharedString,
    pub connection_help: bool,
}
impl AvailabilityText {
    pub fn new(value: &Availability) -> Self {
        Self {
            enabled: value.is_ok(),
            text: value.as_ref().err().map_or_else(
                || "사용 가능".into(),
                |error| error.description.clone().into(),
            ),
            connection_help: value.as_ref().err().is_some_and(|error| {
                matches!(
                    error.kind,
                    UnavailableKind::NotConnected | UnavailableKind::ConnectionBusy
                )
            }),
        }
    }
}

#[derive(Clone)]
pub(crate) struct Record {
    pub id: RunId,
    pub title: SharedString,
    pub lines: Vec<(&'static str, SharedString)>,
    pub actions: [AvailabilityText; 4],
}

pub(crate) struct Prepared {
    pub start: AvailabilityText,
    pub records: Vec<Record>,
    pub operations: Vec<SharedString>,
    pub schedule: &'static str,
    pub failure: SharedString,
    pub integration_notice: &'static str,
    pub result_notice: &'static str,
}

fn value(value: &Option<String>) -> SharedString {
    value
        .as_ref()
        .map_or_else(|| ABSENT.into(), |s| s.clone().into())
}

pub(crate) fn prepare(snapshot: &ControlSnapshot) -> Prepared {
    // Reverse the model's insertion order once, outside rendering. Never interpret
    // result internals or infer completion from status/progress text.
    let records = snapshot
        .records
        .iter()
        .rev()
        .map(|r| Record {
            id: r.id,
            title: format!("기록 {} · {} · {}", r.id.0, r.start_text, r.job_text).into(),
            lines: vec![
                ("시작", r.start_text.clone().into()),
                ("job", r.job_text.clone().into()),
                ("job status 원문", value(&r.job_status)),
                ("관찰", r.observation_text.clone().into()),
                ("조회", r.query_text.clone().into()),
                (
                    "마지막 조회 경과(게시 때)",
                    r.last_query_elapsed.map_or_else(
                        || ABSENT.into(),
                        |elapsed| format!("{} ms", elapsed.as_millis()).into(),
                    ),
                ),
                ("취소", r.cancel_text.clone().into()),
                ("요약", r.summary_text.clone().into()),
                ("progress 원문", value(&r.progress.progress)),
                ("phase 원문", value(&r.progress.phase)),
                ("current_tc 원문", value(&r.progress.current_tc)),
                ("current_sequence 원문", value(&r.progress.current_sequence)),
            ],
            actions: [
                &r.actions.cancel,
                &r.actions.resume,
                &r.actions.stop,
                &r.actions.forget,
            ]
            .map(AvailabilityText::new),
        })
        .collect();
    Prepared {
        start: AvailabilityText::new(&snapshot.start),
        records,
        operations: snapshot
            .operations
            .iter()
            .map(|op| op.description.clone().into())
            .collect(),
        schedule: if snapshot.next_query_at.is_some() {
            "다음 조회 예약 있음"
        } else {
            "다음 조회 예약 없음"
        },
        failure: snapshot.failure.as_ref().map_or_else(
            || "마지막 오류 없음".into(),
            |error| error.description.clone().into(),
        ),
        integration_notice: snapshot.integration_notice,
        result_notice: snapshot.result_notice,
    }
}
