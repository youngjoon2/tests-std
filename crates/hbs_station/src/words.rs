//! Contract 38 status words. Unknown protocol spellings remain visible to the user.
use super::{BenchPhase, ChannelOutcome, DeviceIdentity, DevicePhase, Known};
use std::borrow::Cow;

pub trait StatusWord {
    fn word(&self) -> &'static str {
        self.word_in(|_, ko| ko)
    }
    fn word_in(&self, lang: hbs_engine_client::BenchLabels) -> &'static str;
}
pub fn status_text<T: StatusWord>(state: &Known<T>) -> Cow<'static, str> {
    status_text_in(|_, ko| ko, state)
}
pub fn status_text_in<T: StatusWord>(
    lang: hbs_engine_client::BenchLabels,
    state: &Known<T>,
) -> Cow<'static, str> {
    match state {
        Known::Known(v) => Cow::Borrowed(v.word_in(lang)),
        Known::Unrecognized(raw) => Cow::Owned(format!(
            "{} {raw}",
            lang("Value unknown to this version ·", "이 버전이 모르는 값")
        )),
    }
}

impl StatusWord for BenchPhase {
    fn word_in(&self, lang: hbs_engine_client::BenchLabels) -> &'static str {
        match self {
            Self::Disarmed => lang("Disarmed", "무장 안 됨"),
            Self::Armed => lang("Armed", "무장됨"),
            Self::Running => lang("Running", "실행 중"),
            Self::Paused => lang("Paused", "일시 정지"),
            Self::MakingSafe => lang("Making safe", "안전화 중"),
            Self::SafeConfirmed => lang("Safe (confirmed)", "안전(확인됨)"),
            Self::SafeCommanded => lang(
                "Safe state commanded (unverifiable)",
                "안전 지령됨(확인 불가)",
            ),
            Self::SafeUnconfirmed => lang("Safety unconfirmed", "안전 미확인"),
        }
    }
}

impl StatusWord for DevicePhase {
    fn word_in(&self, lang: hbs_engine_client::BenchLabels) -> &'static str {
        match self {
            Self::Disconnected => lang("Disconnected", "연결 안 됨"),
            Self::Connecting => lang("Connecting", "연결 중"),
            Self::Connected => lang("Connected", "연결됨"),
            Self::Mismatch => lang("Identity mismatch", "신원 불일치"),
            Self::Unverified => lang("Identity unverifiable", "신원 확인 불가"),
            Self::NoResponse => lang("No response", "응답 없음"),
            Self::Unknown => lang("State unknown", "상태 알 수 없음"),
        }
    }
}

impl StatusWord for DeviceIdentity {
    fn word_in(&self, lang: hbs_engine_client::BenchLabels) -> &'static str {
        match self {
            Self::Matched => lang("Match", "일치"),
            Self::Undeclared => lang("No declaration", "선언 없음"),
            Self::Unverifiable => lang("Cannot verify", "확인할 수 없음"),
            Self::Mismatched => lang("Mismatch", "불일치"),
        }
    }
}

impl StatusWord for ChannelOutcome {
    fn word_in(&self, lang: hbs_engine_client::BenchLabels) -> &'static str {
        match self {
            Self::Confirmed => lang("Confirmed", "확인됨"),
            Self::Commanded => lang("Commanded (unverifiable)", "지령됨(확인 불가)"),
            Self::Failed => lang("Failed", "실패"),
            Self::Unknown => lang("Unknown", "알 수 없음"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_axes_match_the_independent_display_vocabulary_and_preserve_unknown_values() {
        let fixture = include_str!("../../../fixtures/s4/bench/status-words.txt");
        let expected = [
            ("bench", BenchPhase::ALL.map(|v| v.word()).to_vec()),
            ("device", DevicePhase::ALL.map(|v| v.word()).to_vec()),
            ("identity", DeviceIdentity::ALL.map(|v| v.word()).to_vec()),
            ("channel", ChannelOutcome::ALL.map(|v| v.word()).to_vec()),
        ];
        let mut lines = fixture.lines();
        assert_eq!(lines.next(), Some("hbs-bench-status 1"));
        for (axis, words) in expected {
            let mut fields = lines.next().unwrap().split('|');
            assert_eq!(fields.next(), Some(axis));
            assert_eq!(fields.collect::<Vec<_>>(), words);
        }
        assert_eq!(lines.next(), None);
        let value: Known<DevicePhase> = Known::Unrecognized("example-new-phase".into());
        assert_eq!(status_text(&value), "이 버전이 모르는 값 example-new-phase");
    }
}
