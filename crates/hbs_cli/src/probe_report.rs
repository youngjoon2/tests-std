//! Shareable probe facts. Only finite labels and the device ordinal can be formatted.
use hbs_bench::{IdentityState, ReportedIdentity};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdentityResult {
    Matched,
    Mismatched,
    Undeclared,
    Unverifiable,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdentityReply {
    Fields,
    Unreadable,
    Missing,
    NoQuery,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RedactedDevice {
    pub ordinal: usize,
    pub result: IdentityResult,
    pub reply: IdentityReply,
}
impl RedactedDevice {
    pub fn from_identity(ordinal: usize, state: &IdentityState, reply: &ReportedIdentity) -> Self {
        let result = match state {
            IdentityState::Matched => IdentityResult::Matched,
            IdentityState::Mismatched { .. } => IdentityResult::Mismatched,
            IdentityState::NotDeclared => IdentityResult::Undeclared,
            IdentityState::Unverifiable => IdentityResult::Unverifiable,
        };
        let reply = match reply {
            ReportedIdentity::Fields(_) => IdentityReply::Fields,
            ReportedIdentity::Unreadable { .. } => IdentityReply::Unreadable,
            ReportedIdentity::Absent => IdentityReply::Missing,
            ReportedIdentity::NoQuery => IdentityReply::NoQuery,
        };
        Self {
            ordinal,
            result,
            reply,
        }
    }
}
impl fmt::Display for RedactedDevice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = match self.result {
            IdentityResult::Matched => crate::presentation::label("Match", "일치"),
            IdentityResult::Mismatched => crate::presentation::label("Mismatch", "불일치"),
            IdentityResult::Undeclared => crate::presentation::label("No declaration", "선언 없음"),
            IdentityResult::Unverifiable => {
                crate::presentation::label("Cannot verify", "확인할 수 없음")
            }
        };
        let reply = match self.reply {
            IdentityReply::Fields => crate::presentation::label("Fields received", "필드 수신"),
            IdentityReply::Unreadable => crate::presentation::label("Unreadable", "읽을 수 없음"),
            IdentityReply::Missing => crate::presentation::label("Not provided", "제공 안 됨"),
            IdentityReply::NoQuery => crate::presentation::label("No query", "질의 없음"),
        };
        crate::console_write!(
            f,
            "Device {} · Identity {state} · Reply {reply} · Raw data redacted",
            "장비 {} · 신원 {state} · 응답 {reply} · 원문 가림",
            self.ordinal
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unreadable_raw_text_and_identity_fields_cannot_enter_the_report() {
        let state = IdentityState::Mismatched { gaps: vec![] };
        for (reply, expected) in [
            (
                ReportedIdentity::Unreadable {
                    raw: "EXAMPLE0001".into(),
                },
                "읽을 수 없음",
            ),
            (
                ReportedIdentity::Fields(vec![("serial".into(), "EXAMPLE0001".into())]),
                "필드 수신",
            ),
            (ReportedIdentity::Absent, "제공 안 됨"),
            (ReportedIdentity::NoQuery, "질의 없음"),
        ] {
            assert_eq!(
                RedactedDevice::from_identity(2, &state, &reply).to_string(),
                format!("장비 2 · 신원 불일치 · 응답 {expected} · 원문 가림")
            );
        }
    }
}
