//! Wording of document operations at the run view's edge (workspace contract 27).
use hbs_text::EditError;
use hbs_workspace::{IoFailure, Leftover, OpenError, SaveError, SaveStep};
const NOT_OPEN: &str = "열려 있지 않은 문서";
const SAVE_RUNNING: &str = "저장이 이미 도는 중";
fn unknown_text(reason: &impl std::fmt::Debug) -> String {
    format!("이 버전이 모르는 값 {reason:?}")
}
fn io_text(failure: &IoFailure) -> String {
    let message = failure.message.trim();
    if !message.is_empty() {
        message.to_owned()
    } else if let Some(code) = failure.os_code {
        format!("시스템 오류 {code}")
    } else {
        format!("{:?}", failure.kind)
    }
}
pub(super) fn open_error_text(error: &OpenError) -> String {
    match error {
        OpenError::NotAbsolute => "절대 경로가 아님".to_owned(),
        OpenError::Io(failure) => io_text(failure),
        OpenError::InvalidUtf8 { valid_up_to, .. } => {
            format!("UTF-8이 아님: {}바이트째", valid_up_to + 1)
        }
        OpenError::TooLarge { bytes, limit } => {
            format!("한도를 넘음: {bytes}바이트, 한도 {limit}바이트")
        }
        OpenError::LineTooLong { line, bytes, limit } => {
            format!("줄이 너무 긺: {line}줄 {bytes}바이트, 한도 {limit}바이트")
        }
        OpenError::Buffer(EditError::Exhausted) => "버퍼에 남은 번호가 없음".to_owned(),
        other => unknown_text(other),
    }
}
pub(super) fn save_cause_text(error: &SaveError) -> String {
    match error {
        SaveError::UnknownDocument => NOT_OPEN.to_owned(),
        SaveError::InProgress => SAVE_RUNNING.to_owned(),
        SaveError::ChangedOnDisk { .. } => "디스크의 파일이 바뀜".to_owned(),
        SaveError::Io {
            step,
            failure,
            leftover,
            ..
        } => step_cause_text(*step, failure, leftover.as_ref()),
        other => unknown_text(other),
    }
}
fn step_cause_text(step: SaveStep, failure: &IoFailure, leftover: Option<&Leftover>) -> String {
    let step = match step {
        SaveStep::Compare => "파일을 견주지 못함",
        SaveStep::WriteTemporary => "임시 파일을 쓰지 못함",
        SaveStep::Replace => "파일을 바꾸지 못함",
    };
    let mut text = format!("{step}: {}", io_text(failure));
    if let Some(leftover) = leftover {
        text.push_str(&format!(
            " · 남은 임시 파일 {}: {}",
            leftover.path.display(),
            io_text(&leftover.failure)
        ));
    }
    text
}
