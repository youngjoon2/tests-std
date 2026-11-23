//! Shared presentation of document operation failures for workspace clients.

use crate::{IoFailure, Leftover, OpenError, SaveError, SaveStep};
use hbs_text::EditError;
use std::fmt::Debug;

/// The phrase of a value this version does not know (`ux.md` 3, FB-2).
pub const UNKNOWN_VALUE: &str = "이 버전이 모르는 값";

/// The cause a system failure shows: its message without the white space around it; when
/// that is empty, `시스템 오류 {code}`; when there is no code either, the kind's spelling.
/// The message is shown as given and nobody reads meaning from it (ER-2).
pub fn io_text(failure: &IoFailure) -> String {
    let message = failure.message.trim();
    if !message.is_empty() {
        message.to_owned()
    } else if let Some(code) = failure.os_code {
        format!("시스템 오류 {code}")
    } else {
        format!("{:?}", failure.kind)
    }
}

/// `이 버전이 모르는 값 {Debug}` for a variant this version does not know (FB-2).
pub fn unknown_text(value: &impl Debug) -> String {
    format!("{UNKNOWN_VALUE} {value:?}")
}

/// Why a file could not be opened or read again: `절대 경로가 아님`, the system's cause,
/// `UTF-8이 아님: {n}바이트째`, `한도를 넘음: {bytes}바이트, 한도 {limit}바이트` (ER-6),
/// `줄이 너무 긺: {line}줄 {bytes}바이트, 한도 {limit}바이트` (GD-21, ADR 0029), and for a reload
/// the buffer refused because it has no number left `버퍼에 남은 번호가 없음` (S2-CG decisions 21
/// item 5). Another refusal of the buffer, and a variant this version does not know, keep the
/// FB-2 form.
pub fn open_error_text(error: &OpenError) -> String {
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

/// Why a save did not write (`ux.md` 1, 4.7): `디스크의 파일이 바뀜`, `저장이 이미 도는 중`,
/// `열려 있지 않은 문서`, or the step and the system's cause; a temporary file the failed save
/// could not remove is named after ` · `: `남은 임시 파일 {path}: {원인}`.
pub fn save_cause_text(error: &SaveError) -> String {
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
    }
}

/// The cause `열려 있지 않은 문서` (`ux.md` 1, "저장하지 못함").
pub const NOT_OPEN: &str = "열려 있지 않은 문서";
/// The cause `저장이 이미 도는 중` (`ux.md` 1, "저장하지 못함").
pub const SAVE_RUNNING: &str = "저장이 이미 도는 중";

/// The failed step and the system's cause, and a temporary file left behind after ` · `
/// (`ux.md` 1, "저장하지 못함"; the form of `SaveError::Io`).
pub fn step_cause_text(step: SaveStep, failure: &IoFailure, leftover: Option<&Leftover>) -> String {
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

pub fn create_failed_cause(failure: &crate::CreateFailure) -> String {
    use crate::CreateFailure;
    match failure {
        CreateFailure::Exists => "그 자리에 파일이나 폴더가 있음".to_owned(),
        CreateFailure::ParentMissing => "부모 폴더가 없음".to_owned(),
        CreateFailure::AlreadyOpen(_) => "이미 열린 문서".to_owned(),
        CreateFailure::Io(failure) => io_text(failure),
    }
}

pub fn create_refused_cause(error: &crate::CreateError) -> String {
    use crate::CreateError;
    match error {
        CreateError::NotAbsolute => "절대 경로가 아님".to_owned(),
    }
}
