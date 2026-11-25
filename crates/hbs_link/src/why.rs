//! Why the simulator was lost or why a fault of the host happened: the detail a record line
//! holds (`hbs_record.md` 5.4) and `<까닭>` of the fault lines (`hbs_cli.md` 8.5).
//!
//! One value of [`Why`] gives both, so the record and the message never say different
//! things. The first six variants are the words of "포트를 잃은 이유" for the end reasons of
//! `hbs_rpc` (`EndReason` is closed, so the mapping leaves none out), the next four the words the
//! host gives, then the two of the intake of bundle B (`hbs_cli.md` 21.6), and the last four the
//! details of faults that are not the end of the connection (`hbs_cli.md` 18, 9).

use std::time::Duration;

use hbs_engine::UnknownCause;
use hbs_rpc::EndReason;
use hbs_schema::Detail;
use hbs_wire::WireError;
use hbs_wire::device::ErrorKind;

use crate::text::millis;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// The simulator's stdout reached its end.
    StdoutClosed,
    /// Reading the pipe failed: the text of the error.
    PipeReadFailed(String),
    /// Writing the pipe failed: the text of the error.
    PipeWriteFailed(String),
    /// Another fault ended the connection (a line over the limit, a line without its end, a
    /// full receive queue): the text of the error.
    ConnectionFault(String),
    /// The host let go of the connection.
    OwnerDropped,
    /// The receiving side's input ended.
    InputClosed,
    /// No reply within the host's limit `sim_reply`.
    Deadline,
    /// A reply the run cannot go on with: the received `result` or `error` member as it came.
    NotUnderstood(String),
    /// `hbs_rpc` refused the request before writing it while the connection was alive: the
    /// text of the error.
    Transport(String),
    /// `hbs_wire` refused to encode an argument: the text of the refusal.
    Unencodable(String),
    /// A `device.event` of a subscription the connection's table does not hold (B9,
    /// `hbs_cli.md` 21.3 item 2): the subscription as received.
    SubscriptionUnknown(String),
    /// A `device.event` of a subscription with no credit left (B9, 21.3 item 3): the
    /// subscription. This host gives each credit back before it reads the next message, so it
    /// does not meet one (21.3 item 3).
    CreditExceeded(String),
    /// The simulator could not be launched: the text of the `hbs_rpc` error.
    Launch(String),
    /// The `initialize` reply names another protocol: the number received.
    Protocol(String),
    /// The `initialize` reply names another registry digest: the text received.
    Manifest(String),
    /// An error reply of a kind this version knows, with its `detail`.
    Answered {
        kind: ErrorKind,
        text: Option<String>,
    },
}

impl Why {
    /// The word of the end reason of a connection (`hbs_record.md` 5.4).
    pub fn ended(reason: &EndReason) -> Why {
        match reason {
            EndReason::StdoutClosed => Why::StdoutClosed,
            EndReason::OwnerDropped => Why::OwnerDropped,
            EndReason::InputClosed => Why::InputClosed,
            EndReason::Fault(error) => match error.kind {
                hbs_rpc::ErrorKind::Read => Why::PipeReadFailed(error.to_string()),
                hbs_rpc::ErrorKind::Write => Why::PipeWriteFailed(error.to_string()),
                _ => Why::ConnectionFault(error.to_string()),
            },
        }
    }

    /// A request `hbs_wire` refused to encode, with the text of the refusal. Only an argument
    /// value can be refused in stage 1 (`value_to_wire`); the other answers of the codec name
    /// what they found.
    pub fn unencodable(error: &WireError) -> Why {
        Why::Unencodable(match error {
            WireError::Unencodable { detail } => detail.clone(),
            WireError::NotObject => "not one JSON object".to_owned(),
            WireError::DuplicateKey { key } => format!("a member {key} twice"),
            WireError::Missing { field } => format!("no member {field}"),
            WireError::WrongType { field } => format!("a member {field} of the wrong type"),
        })
    }

    /// The detail a record line holds.
    pub fn detail(&self) -> Detail {
        let (kind, text) = match self {
            Why::StdoutClosed => ("stdout_closed", None),
            Why::PipeReadFailed(text) => ("pipe_read_failed", Some(text)),
            Why::PipeWriteFailed(text) => ("pipe_write_failed", Some(text)),
            Why::ConnectionFault(text) => ("connection_fault", Some(text)),
            Why::OwnerDropped => ("owner_dropped", None),
            Why::InputClosed => ("input_closed", None),
            Why::Deadline => (UnknownCause::Deadline.as_str(), None),
            Why::NotUnderstood(text) => (UnknownCause::NotUnderstood.as_str(), Some(text)),
            Why::Transport(text) => ("transport", Some(text)),
            Why::Unencodable(text) => ("unencodable", Some(text)),
            Why::SubscriptionUnknown(text) => ("subscription_unknown", Some(text)),
            Why::CreditExceeded(text) => ("credit_exceeded", Some(text)),
            Why::Launch(text) => ("launch", Some(text)),
            Why::Protocol(text) => ("protocol", Some(text)),
            Why::Manifest(text) => ("manifest", Some(text)),
            Why::Answered { kind, text } => (kind.as_str(), text.as_ref()),
        };
        Detail {
            kind: kind.to_owned(),
            text: text.cloned(),
        }
    }

    /// `<까닭>` of a fault line (`hbs_cli.md` 8.5) in the console language the host selected
    /// ([`crate::text::select`], English when none was selected; FR-FNB-15). `sim_reply` is the
    /// limit a deadline names.
    pub fn reason(&self, sim_reply: Duration) -> String {
        self.reason_in(sim_reply, crate::text::language())
    }
    pub fn reason_in(&self, sim_reply: Duration, lang: hbs_schema::language::Language) -> String {
        match self {
            Why::StdoutClosed => lang.label("Output closed", "출력이 닫혔다").to_owned(),
            Why::PipeReadFailed(text) => hbs_schema::human_format!(
                lang,
                "Could not read output: {text}",
                "출력을 읽지 못했다: {text}"
            ),
            Why::PipeWriteFailed(text) => hbs_schema::human_format!(
                lang,
                "Could not write input: {text}",
                "입력에 쓰지 못했다: {text}"
            ),
            Why::ConnectionFault(text) => hbs_schema::human_format!(
                lang,
                "Connection failed: {text}",
                "연결이 고장으로 끝났다: {text}"
            ),
            Why::OwnerDropped => lang
                .label("Host released the connection", "호스트가 연결을 놓았다")
                .to_owned(),
            Why::InputClosed => lang.label("Input closed", "입력이 닫혔다").to_owned(),
            Why::Deadline => hbs_schema::human_format!(
                lang,
                "No response within {}",
                "{} 안에 답이 없다",
                millis(sim_reply)
            ),
            Why::NotUnderstood(text) => hbs_schema::human_format!(
                lang,
                "Unrecognized response: {text}",
                "알아듣지 못한 답: {text}"
            ),
            Why::Transport(text) => hbs_schema::human_format!(
                lang,
                "Could not send request: {text}",
                "요청을 보내지 못했다: {text}"
            ),
            Why::Unencodable(text) => hbs_schema::human_format!(
                lang,
                "Unencodable argument: {text}",
                "보낼 수 없는 인자: {text}"
            ),
            Why::SubscriptionUnknown(text) => hbs_schema::human_format!(
                lang,
                "Message for unknown subscription: {text}",
                "모르는 구독의 메시지: {text}"
            ),
            Why::CreditExceeded(text) => hbs_schema::human_format!(
                lang,
                "Message sent without credit: {text}",
                "credit 없이 보낸 메시지: {text}"
            ),
            Why::Launch(text) => text.clone(),
            Why::Protocol(text) => {
                hbs_schema::human_format!(lang, "Different protocol {text}", "다른 프로토콜 {text}")
            }
            Why::Manifest(text) => hbs_schema::human_format!(
                lang,
                "Different type manifest digest {text}",
                "다른 타입 목록 다이제스트 {text}"
            ),
            Why::Answered {
                kind,
                text: Some(text),
            } => hbs_schema::human_format!(
                lang,
                "Error response {} {text}",
                "오류 답 {} {text}",
                kind.as_str()
            ),
            Why::Answered { kind, text: None } => {
                hbs_schema::human_format!(lang, "Error response {}", "오류 답 {}", kind.as_str())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    //! The reason table of `hbs_cli.md` 8.5 and the words of `hbs_record.md` 5.4, row by row.
    //! The slip each row catches: another word in the record, or another text in the message,
    //! for that reason.

    use std::time::Duration;

    use hbs_rpc::{EndReason, Error};
    use hbs_schema::Detail;
    use hbs_wire::device::ErrorKind;

    use super::Why;

    fn detail(kind: &str, text: Option<&str>) -> Detail {
        Detail {
            kind: kind.to_owned(),
            text: text.map(str::to_owned),
        }
    }

    #[test]
    fn every_reason_has_its_word_and_its_text() {
        crate::text::select(hbs_schema::language::Language::Korean).unwrap();
        let limit = Duration::from_millis(250);
        let rows = [
            (
                Why::StdoutClosed,
                detail("stdout_closed", None),
                "출력이 닫혔다",
            ),
            (
                Why::PipeReadFailed("r".to_owned()),
                detail("pipe_read_failed", Some("r")),
                "출력을 읽지 못했다: r",
            ),
            (
                Why::PipeWriteFailed("w".to_owned()),
                detail("pipe_write_failed", Some("w")),
                "입력에 쓰지 못했다: w",
            ),
            (
                Why::ConnectionFault("f".to_owned()),
                detail("connection_fault", Some("f")),
                "연결이 고장으로 끝났다: f",
            ),
            (
                Why::OwnerDropped,
                detail("owner_dropped", None),
                "호스트가 연결을 놓았다",
            ),
            (
                Why::InputClosed,
                detail("input_closed", None),
                "입력이 닫혔다",
            ),
            (
                Why::Deadline,
                detail("deadline", None),
                "250 ms 안에 답이 없다",
            ),
            (
                Why::NotUnderstood("{}".to_owned()),
                detail("not_understood", Some("{}")),
                "알아듣지 못한 답: {}",
            ),
            (
                Why::Transport("t".to_owned()),
                detail("transport", Some("t")),
                "요청을 보내지 못했다: t",
            ),
            (
                Why::Unencodable("u".to_owned()),
                detail("unencodable", Some("u")),
                "보낼 수 없는 인자: u",
            ),
            (
                Why::SubscriptionUnknown("u3".to_owned()),
                detail("subscription_unknown", Some("u3")),
                "모르는 구독의 메시지: u3",
            ),
            (
                Why::CreditExceeded("u1".to_owned()),
                detail("credit_exceeded", Some("u1")),
                "credit 없이 보낸 메시지: u1",
            ),
            (
                Why::Launch("not found".to_owned()),
                detail("launch", Some("not found")),
                "not found",
            ),
            (
                Why::Protocol("2".to_owned()),
                detail("protocol", Some("2")),
                "다른 프로토콜 2",
            ),
            (
                Why::Manifest("22".to_owned()),
                detail("manifest", Some("22")),
                "다른 타입 목록 다이제스트 22",
            ),
            (
                Why::Answered {
                    kind: ErrorKind::Rejected,
                    text: Some("no such device".to_owned()),
                },
                detail("rejected", Some("no such device")),
                "오류 답 rejected no such device",
            ),
            (
                Why::Answered {
                    kind: ErrorKind::Unsupported,
                    text: None,
                },
                detail("unsupported", None),
                "오류 답 unsupported",
            ),
        ];
        for (why, word, reason) in rows {
            assert_eq!(why.detail(), word, "{why:?}");
            assert_eq!(why.reason(limit), reason, "{why:?}");
        }
    }

    fn fault(kind: hbs_rpc::ErrorKind) -> Error {
        Error {
            kind,
            operation: "stdout".to_owned(),
            detail: "gone".to_owned(),
            path: None,
            excerpt: Vec::new(),
        }
    }

    #[test]
    fn every_end_reason_of_the_connection_has_its_own_word() {
        let read = fault(hbs_rpc::ErrorKind::Read);
        let write = fault(hbs_rpc::ErrorKind::Write);
        let limit = fault(hbs_rpc::ErrorKind::LineLimit);
        let cases = [
            (EndReason::StdoutClosed, Why::StdoutClosed),
            (EndReason::OwnerDropped, Why::OwnerDropped),
            (EndReason::InputClosed, Why::InputClosed),
            (
                EndReason::Fault(read.clone()),
                Why::PipeReadFailed(read.to_string()),
            ),
            (
                EndReason::Fault(write.clone()),
                Why::PipeWriteFailed(write.to_string()),
            ),
            (
                EndReason::Fault(limit.clone()),
                Why::ConnectionFault(limit.to_string()),
            ),
        ];
        for (reason, why) in cases {
            assert_eq!(Why::ended(&reason), why, "{reason:?}");
        }
    }
}
