//! The words of another crate's values where a person reads them: a conformance failure, a
//! code command's fault on a console (package FU3-ENG E4). What the transport and the operating
//! system said stays as they wrote it; what the host says is in the language asked for. No
//! value of another crate is shown in its `Debug` form.

use hbs_rpc::{EndReason, Error, Event, Reaped, RequestError};
use hbs_schema::language::Language;

/// An error of `hbs_rpc`: its operation and the system's text, then the path and the excerpt
/// when it has them (`<operation> · <text>[ · <path>][ · <excerpt>]`). The same in every
/// language: the words are the transport's and the system's. The excerpt is its UTF-8 text, or
/// its bytes in hex when it is not UTF-8. The kind is the transport's spelling, not words, and
/// is left out, as the app's client does (`hbs_engine_client`).
pub fn rpc_error(error: &Error) -> String {
    let mut text = format!("{} · {}", error.operation, error.detail);
    if let Some(path) = &error.path {
        text.push_str(&format!(" · {}", path.display()));
    }
    if !error.excerpt.is_empty() {
        match std::str::from_utf8(&error.excerpt) {
            Ok(raw) => text.push_str(&format!(" · {raw}")),
            Err(_) => {
                text.push_str(" ·");
                for byte in &error.excerpt {
                    text.push_str(&format!(" {byte:02x}"));
                }
            }
        }
    }
    text
}

/// Why a connection of `hbs_rpc` ended, in `lang`; a fault's own words ([`rpc_error`]).
pub fn end_reason_in(reason: &EndReason, lang: Language) -> String {
    match reason {
        EndReason::StdoutClosed => lang
            .label("Standard output closed", "표준 출력이 닫힘")
            .to_owned(),
        EndReason::OwnerDropped => lang
            .label("Connection owner closed", "연결 소유자가 닫힘")
            .to_owned(),
        EndReason::InputClosed => lang
            .label("Standard input closed", "표준 입력이 닫힘")
            .to_owned(),
        EndReason::Fault(error) => rpc_error(error),
    }
}

/// A request that ended without its answer, in `lang`: the end of its connection.
pub fn request_error_in(error: &RequestError, lang: Language) -> String {
    let RequestError::NoResponse(reason) = error;
    hbs_schema::human_format!(
        lang,
        "No response: {}",
        "응답 없음: {}",
        end_reason_in(reason, lang)
    )
}

/// What a bounded wait for a process's exit found, in `lang`.
pub fn reaped_in(reaped: &Reaped, lang: Language) -> String {
    match reaped {
        Reaped::Exited(exit) => match exit.code {
            Some(code) => hbs_schema::human_format!(lang, "Exit code {code}", "종료 코드 {code}"),
            None => lang
                .label("Exit code unknown", "종료 코드 알 수 없음")
                .to_owned(),
        },
        Reaped::StillRunning => lang
            .label("Still running after the limit", "한도가 지나도 실행 중")
            .to_owned(),
        Reaped::Failed(error) => rpc_error(error),
    }
}

/// An event of a connection, in `lang`: a message as received, the bytes of stderr as UTF-8
/// (a byte that is not shown as U+FFFD), a fault or an end in its words, a count of what was
/// dropped.
pub fn event_in(event: &Event, lang: Language) -> String {
    match event {
        Event::Message(message) => message.raw().to_owned(),
        Event::Stderr(bytes) => String::from_utf8_lossy(bytes).into_owned(),
        Event::StderrDropped(loss) => hbs_schema::human_format!(
            lang,
            "Discarded stderr bytes: {}",
            "버린 표준 오류 바이트: {}",
            loss.bytes
        ),
        Event::Fault(error) => rpc_error(error),
        Event::Ended(reason) => end_reason_in(reason, lang),
        Event::Dropped(count) => hbs_schema::human_format!(
            lang,
            "Discarded messages / faults: {} / {}",
            "버린 메시지 / 형식 위반: {} / {}",
            count.messages,
            count.faults
        ),
    }
}

/// A wire value that does not read as its declared type, in `lang`, with what was received.
pub fn value_fault_in(fault: &hbs_wire::device::ValueFault, lang: Language) -> String {
    use hbs_wire::device::ValueFault;
    match fault {
        ValueFault::NotOfType { raw } => hbs_schema::human_format!(
            lang,
            "not of the declared type: {raw}",
            "선언한 타입이 아니다: {raw}"
        ),
        ValueFault::UnitUnknown { symbol } => {
            hbs_schema::human_format!(lang, "unknown unit: {symbol}", "모르는 단위: {symbol}")
        }
        ValueFault::UnitMissing => lang
            .label("a quantity without its unit", "단위 없는 양")
            .to_owned(),
    }
}

/// A calculation with quantities that has no result, in `lang`.
pub fn quantity_fault_in(fault: &hbs_schema::QuantityError, lang: Language) -> String {
    use hbs_schema::QuantityError;
    match fault {
        QuantityError::DimensionMismatch { .. } => lang
            .label(
                "the units measure different dimensions",
                "단위가 재는 차원이 다르다",
            )
            .to_owned(),
        QuantityError::Number(_) => lang
            .label("the number has no result", "수의 계산에 결과가 없다")
            .to_owned(),
        QuantityError::TemperatureScales { left, right } => hbs_schema::human_format!(
            lang,
            "temperatures in {left} and {right} are not converted",
            "{left}와 {right}의 온도는 서로 바꾸지 않는다"
        ),
        QuantityError::ToleranceBelowZero => lang
            .label("a tolerance below zero", "0보다 작은 허용 오차")
            .to_owned(),
        QuantityError::RatioOfTemperature => lang
            .label(
                "a ratio tolerance around a temperature",
                "온도 둘레의 비율 허용 오차",
            )
            .to_owned(),
    }
}

#[cfg(test)]
mod tests {
    //! The words of each value: the slips are a `Debug` form again (a variant's name, braces,
    //! quoted members), a language swapped, and the system's text changed.
    use super::*;
    use hbs_schema::language::Language::{English, Korean};

    fn error(excerpt: &[u8]) -> Error {
        Error {
            kind: hbs_rpc::ErrorKind::Write,
            operation: "stdin".into(),
            detail: "EXAMPLE system text".into(),
            path: Some("EXAMPLE.exe".into()),
            excerpt: excerpt.to_vec(),
        }
    }

    #[test]
    fn the_transports_values_are_said_in_words() {
        assert_eq!(
            rpc_error(&error(b"")),
            "stdin · EXAMPLE system text · EXAMPLE.exe"
        );
        assert_eq!(
            rpc_error(&error(b"{}")),
            "stdin · EXAMPLE system text · EXAMPLE.exe · {}"
        );
        assert_eq!(
            rpc_error(&error(&[0xff, 0x01])),
            "stdin · EXAMPLE system text · EXAMPLE.exe · ff 01"
        );
        let gone = RequestError::NoResponse(EndReason::StdoutClosed);
        assert_eq!(
            request_error_in(&gone, English),
            "No response: Standard output closed"
        );
        assert_eq!(
            request_error_in(&gone, Korean),
            "응답 없음: 표준 출력이 닫힘"
        );
        let faulted = EndReason::Fault(error(b""));
        assert_eq!(
            end_reason_in(&faulted, Korean),
            "stdin · EXAMPLE system text · EXAMPLE.exe"
        );
        for (reaped, english, korean) in [
            (
                Reaped::Exited(hbs_rpc::Exit { code: Some(3) }),
                "Exit code 3",
                "종료 코드 3",
            ),
            (
                Reaped::Exited(hbs_rpc::Exit { code: None }),
                "Exit code unknown",
                "종료 코드 알 수 없음",
            ),
            (
                Reaped::StillRunning,
                "Still running after the limit",
                "한도가 지나도 실행 중",
            ),
        ] {
            assert_eq!(reaped_in(&reaped, English), english);
            assert_eq!(reaped_in(&reaped, Korean), korean);
        }
        let dropped = Event::Dropped(hbs_rpc::DropCount {
            messages: 2,
            faults: 1,
            overflowed: false,
        });
        assert_eq!(
            event_in(&dropped, English),
            "Discarded messages / faults: 2 / 1"
        );
        assert_eq!(
            event_in(&Event::Ended(EndReason::InputClosed), Korean),
            "표준 입력이 닫힘"
        );
        for words in [
            event_in(&dropped, English),
            reaped_in(&Reaped::StillRunning, English),
            request_error_in(&gone, English),
        ] {
            for form in ["{", "Dropped", "StillRunning", "NoResponse", "StdoutClosed"] {
                assert!(!words.contains(form), "{form}: {words}");
            }
        }
    }
}
