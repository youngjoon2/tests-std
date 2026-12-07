//! The words of this crate's values for a person (package FU3-ENG F4): the one place their text
//! is made, so that a screen (`hbs_engine_client`), a console (`hbs_cli`) and a conformance
//! failure (`hbs_link`) say the same fact in the same words. What the operating system or the
//! peer said stays as written. The words this crate gives a fact are a pair, English and Korean,
//! and the caller chooses one with its language's selector (`hbs_schema`'s `Language::labels`);
//! this crate selects no language. No value is shown in its `Debug` form.

use crate::{DropCount, EndReason, Error, Event, Exit, Reaped, RequestError, StderrLoss};

/// Chooses one word of the pair `(English, Korean)`: the caller's language.
pub type Labels = fn(&'static str, &'static str) -> &'static str;

impl Error {
    /// `<operation> · <detail>`, then ` · <path>` and ` · <excerpt>` when the error has them: the
    /// same in every language, since the words are the operation's and the system's. An excerpt
    /// that is not UTF-8 is its bytes in hex after the same ` · `, the bytes apart by a space
    /// (`… · ff fe 41`; package BB3-FIX-FN, J96 5: before, the hex came straight after the part
    /// before it). The kind is a spelling for callers, not words, and is not shown.
    pub fn said(&self) -> String {
        self.said_with_paths(&|path| path.display().to_string())
    }

    /// [`Error::said`] with its path (the program a launch started, or the folder it started it
    /// in) named as `show` names it: an AI operation names it by its place (contract 59, 7).
    pub fn said_with_paths(&self, show: &dyn Fn(&std::path::Path) -> String) -> String {
        let mut text = format!("{} · {}", self.operation, self.detail);
        if let Some(path) = &self.path {
            text.push_str(&format!(" · {}", show(path)));
        }
        if !self.excerpt.is_empty() {
            match std::str::from_utf8(&self.excerpt) {
                Ok(raw) => text.push_str(&format!(" · {raw}")),
                Err(_) => {
                    let hex: Vec<String> = self
                        .excerpt
                        .iter()
                        .map(|byte| format!("{byte:02x}"))
                        .collect();
                    text.push_str(&format!(" · {}", hex.join(" ")));
                }
            }
        }
        text
    }
}

impl EndReason {
    /// Why the connection ended, in the words `labels` chooses; a fault by its own words.
    pub fn said(&self, labels: Labels) -> String {
        match self {
            EndReason::StdoutClosed => labels("Standard output closed", "표준 출력이 닫힘").into(),
            EndReason::OwnerDropped => {
                labels("Connection owner closed", "연결 소유자가 닫힘").into()
            }
            EndReason::InputClosed => labels("Standard input closed", "표준 입력이 닫힘").into(),
            EndReason::Fault(error) => error.said(),
        }
    }
}

impl RequestError {
    /// A request that ended without its answer: `No response: <the connection's end>`.
    pub fn said(&self, labels: Labels) -> String {
        let RequestError::NoResponse(reason) = self;
        format!(
            "{}: {}",
            labels("No response", "응답 없음"),
            reason.said(labels)
        )
    }
}

impl Reaped {
    /// What a bounded wait for the process's exit found.
    pub fn said(&self, labels: Labels) -> String {
        match self {
            Reaped::Exited(exit) => exit_said(*exit, labels),
            Reaped::Unsettled { exit, failure } => format!(
                "{} · {}",
                exit_said(*exit, labels),
                match failure {
                    Some(error) => error.said(),
                    None => labels(
                        "End of remaining processes and output unconfirmed after the limit",
                        "한도가 지나도 남은 프로세스와 출력의 끝 확인 못 함",
                    )
                    .into(),
                }
            ),
            Reaped::StillRunning => {
                labels("Still running after the limit", "한도가 지나도 실행 중").into()
            }
            Reaped::Failed(error) => error.said(),
        }
    }
}

fn exit_said(exit: Exit, labels: Labels) -> String {
    match exit.code {
        Some(code) => format!("{} {code}", labels("Exit code", "종료 코드")),
        None => labels("Exit code unknown", "종료 코드 알 수 없음").into(),
    }
}

/// ` or more` when a count stopped at its bound and is a lower bound.
fn bound(overflowed: bool, labels: Labels) -> &'static str {
    if overflowed {
        labels(" or more", " 이상")
    } else {
        ""
    }
}

impl StderrLoss {
    /// `Discarded stderr bytes: <n>`, a lower bound said as such.
    pub fn said(&self, labels: Labels) -> String {
        format!(
            "{}: {}{}",
            labels("Discarded stderr bytes", "버린 표준 오류 바이트"),
            self.bytes,
            bound(self.overflowed, labels)
        )
    }
}

impl DropCount {
    /// `Discarded messages / faults: <messages> / <faults>`, a lower bound said as such.
    pub fn said(&self, labels: Labels) -> String {
        format!(
            "{}: {} / {}{}",
            labels("Discarded messages / faults", "버린 메시지 / 형식 위반"),
            self.messages,
            self.faults,
            bound(self.overflowed, labels)
        )
    }
}

impl Event {
    /// An event for a person: a message as received, stderr bytes as UTF-8 (a byte that is not
    /// shown as U+FFFD), and the other events in their words.
    pub fn said(&self, labels: Labels) -> String {
        match self {
            Event::Message(message) => message.raw().to_owned(),
            Event::Stderr(bytes) => String::from_utf8_lossy(bytes).into_owned(),
            Event::StderrDropped(loss) => loss.said(labels),
            Event::Fault(error) => error.said(),
            Event::Ended(reason) => reason.said(labels),
            Event::Dropped(count) => count.said(labels),
        }
    }
}

#[cfg(test)]
mod tests {
    //! The words of each value, by hand. The slips: a value's `Debug` form again (a variant's
    //! name, braces), the two languages swapped, the system's text changed, a lower bound said
    //! as an exact count.
    use super::*;
    use crate::ErrorKind;

    const ENGLISH: Labels = |english, _| english;
    const KOREAN: Labels = |_, korean| korean;

    fn error(excerpt: &[u8]) -> Error {
        Error {
            kind: ErrorKind::Write,
            operation: "stdin".into(),
            detail: "EXAMPLE system text".into(),
            path: Some("EXAMPLE.exe".into()),
            excerpt: excerpt.to_vec(),
        }
    }

    #[test]
    fn the_values_of_the_transport_are_said_in_words() {
        assert_eq!(
            error(b"").said(),
            "stdin · EXAMPLE system text · EXAMPLE.exe"
        );
        // Review FU3 (fix round 2, N3): the path is named as the caller names it and the rest of
        // the words stay. Catches the path written by itself in an AI operation's words.
        assert_eq!(
            error(b"{}").said_with_paths(&|path| format!("<{}>", path.display())),
            "stdin · EXAMPLE system text · <EXAMPLE.exe> · {}"
        );
        assert_eq!(
            error(b"{}").said(),
            "stdin · EXAMPLE system text · EXAMPLE.exe · {}"
        );
        // BB3-FIX-FN (J96 5): the hex of an excerpt that is not UTF-8 comes after the separator
        // the other parts have. Catches the hex written straight after the path (before).
        assert_eq!(
            error(&[0xff, 0x01]).said(),
            "stdin · EXAMPLE system text · EXAMPLE.exe · ff 01"
        );
        let mut pathless = error(&[0xff, 0xfe, 0x41]);
        pathless.path = None;
        assert_eq!(pathless.said(), "stdin · EXAMPLE system text · ff fe 41");
        for (reason, english, korean) in [
            (
                EndReason::StdoutClosed,
                "Standard output closed",
                "표준 출력이 닫힘",
            ),
            (
                EndReason::OwnerDropped,
                "Connection owner closed",
                "연결 소유자가 닫힘",
            ),
            (
                EndReason::InputClosed,
                "Standard input closed",
                "표준 입력이 닫힘",
            ),
        ] {
            assert_eq!(reason.said(ENGLISH), english);
            assert_eq!(reason.said(KOREAN), korean);
            assert_eq!(Event::Ended(reason.clone()).said(KOREAN), korean);
        }
        assert_eq!(
            EndReason::Fault(error(b"")).said(KOREAN),
            "stdin · EXAMPLE system text · EXAMPLE.exe"
        );
        let gone = RequestError::NoResponse(EndReason::StdoutClosed);
        assert_eq!(gone.said(ENGLISH), "No response: Standard output closed");
        assert_eq!(gone.said(KOREAN), "응답 없음: 표준 출력이 닫힘");
        for (reaped, english, korean) in [
            (
                Reaped::Exited(Exit { code: Some(3) }),
                "Exit code 3",
                "종료 코드 3",
            ),
            (
                Reaped::Exited(Exit { code: None }),
                "Exit code unknown",
                "종료 코드 알 수 없음",
            ),
            // SIM-REAP: an exited process is not said to run.
            (
                Reaped::Unsettled {
                    exit: Exit { code: Some(3) },
                    failure: None,
                },
                "Exit code 3 · End of remaining processes and output unconfirmed after the limit",
                "종료 코드 3 · 한도가 지나도 남은 프로세스와 출력의 끝 확인 못 함",
            ),
            (
                Reaped::Unsettled {
                    exit: Exit { code: None },
                    failure: Some(error(b"")),
                },
                "Exit code unknown · stdin · EXAMPLE system text · EXAMPLE.exe",
                "종료 코드 알 수 없음 · stdin · EXAMPLE system text · EXAMPLE.exe",
            ),
            (
                Reaped::StillRunning,
                "Still running after the limit",
                "한도가 지나도 실행 중",
            ),
        ] {
            assert_eq!(reaped.said(ENGLISH), english);
            assert_eq!(reaped.said(KOREAN), korean);
        }
        let dropped = DropCount {
            messages: 2,
            faults: 1,
            overflowed: false,
        };
        assert_eq!(dropped.said(ENGLISH), "Discarded messages / faults: 2 / 1");
        assert_eq!(dropped.said(KOREAN), "버린 메시지 / 형식 위반: 2 / 1");
        let bounded = DropCount {
            overflowed: true,
            ..dropped
        };
        assert_eq!(
            Event::Dropped(bounded).said(ENGLISH),
            "Discarded messages / faults: 2 / 1 or more"
        );
        let lost = StderrLoss {
            bytes: 7,
            overflowed: false,
        };
        assert_eq!(lost.said(ENGLISH), "Discarded stderr bytes: 7");
        assert_eq!(
            Event::StderrDropped(StderrLoss {
                overflowed: true,
                ..lost
            })
            .said(KOREAN),
            "버린 표준 오류 바이트: 7 이상"
        );
        assert_eq!(
            Event::Stderr(b"EXAMPLE line".to_vec()).said(ENGLISH),
            "EXAMPLE line"
        );
    }
}
