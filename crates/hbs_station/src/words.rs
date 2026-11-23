//! Contract 38 status words. Unknown protocol spellings remain visible to the user.
use super::{BenchPhase, ChannelOutcome, DeviceIdentity, DevicePhase, Known};
use std::borrow::Cow;

pub trait StatusWord {
    fn word(&self) -> &'static str;
}
pub fn status_text<T: StatusWord>(state: &Known<T>) -> Cow<'static, str> {
    match state {
        Known::Known(v) => Cow::Borrowed(v.word()),
        Known::Unrecognized(raw) => Cow::Owned(format!("이 버전이 모르는 값 · {raw}")),
    }
}

impl StatusWord for BenchPhase {
    fn word(&self) -> &'static str {
        match self {
            Self::Disarmed => "무장 안 됨",
            Self::Armed => "무장됨",
            Self::Running => "실행 중",
            Self::Paused => "일시 정지",
            Self::MakingSafe => "안전화 중",
            Self::SafeConfirmed => "안전(확인됨)",
            Self::SafeCommanded => "안전 지령됨(확인 불가)",
            Self::SafeUnconfirmed => "안전 미확인",
        }
    }
}

impl StatusWord for DevicePhase {
    fn word(&self) -> &'static str {
        match self {
            Self::Disconnected => "연결 안 됨",
            Self::Connecting => "연결 중",
            Self::Connected => "연결됨",
            Self::Mismatch => "신원 불일치",
            Self::Unverified => "신원 확인 불가",
            Self::NoResponse => "응답 없음",
            Self::Unknown => "상태 알 수 없음",
        }
    }
}

impl StatusWord for DeviceIdentity {
    fn word(&self) -> &'static str {
        match self {
            Self::Matched => "일치",
            Self::Undeclared => "선언 없음",
            Self::Unverifiable => "확인할 수 없음",
            Self::Mismatched => "불일치",
        }
    }
}

impl StatusWord for ChannelOutcome {
    fn word(&self) -> &'static str {
        match self {
            Self::Confirmed => "확인됨",
            Self::Commanded => "지령됨(확인 불가)",
            Self::Failed => "실패",
            Self::Unknown => "알 수 없음",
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
        assert_eq!(
            status_text(&value),
            "이 버전이 모르는 값 · example-new-phase"
        );
    }
}
