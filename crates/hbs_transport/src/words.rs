//! The words of this crate's failures in English and Korean (package UXR-L1, `ux.md` 13.1).
//!
//! `TransportError` keeps its operation name as a `&'static str` and its OS detail as a
//! `String`: other crates build and match those fields, so this module adds words beside them
//! and changes none. An operation name or a detail this crate wrote is looked up in the tables
//! below; text the operating system gave stays as given, behind the raw marker read from the
//! declaration (`hbs_schema::language::RawSource`, package UXR-FIN). The language of the words is
//! a `korean: bool`.
use hbs_schema::language::{Language, RawSource};

use crate::{
    AddressRefusal, SettingsProblem, StopBits, TransportError, TransportErrorKind, hid::ReportError,
};

/// One product text in both languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Words {
    pub english: &'static str,
    pub korean: &'static str,
}

impl Words {
    const fn new(english: &'static str, korean: &'static str) -> Self {
        Self { english, korean }
    }

    pub const fn text(self, korean: bool) -> &'static str {
        if korean { self.korean } else { self.english }
    }
}

/// Every operation name this crate gives a `TransportError`.
const OPERATIONS: &[Words] = &[
    Words::new("open", "열기"),
    Words::new("open tcp", "TCP 열기"),
    Words::new("open serial", "직렬 포트 열기"),
    Words::new("open USB", "USB 열기"),
    Words::new("open HID", "HID 열기"),
    Words::new("set TCP_NODELAY", "`TCP_NODELAY` 설정"),
    Words::new("tcp mode restore failed", "TCP 방식 복구 실패"),
    Words::new("write", "쓰기"),
    Words::new("write timeout", "쓰기 기한 설정"),
    Words::new("read", "읽기"),
    Words::new("read timeout", "읽기 기한 설정"),
    Words::new("read available", "와 있는 바이트 읽기"),
    Words::new("read exact", "정한 길이만큼 읽기"),
    Words::new("read until", "종결자까지 읽기"),
    Words::new("read report", "보고서 읽기"),
    Words::new("purge", "받은 바이트 비우기"),
    Words::new("control lines", "제어선 읽기"),
    Words::new("memory read", "메모리 읽기"),
    Words::new("memory write", "메모리 쓰기"),
    Words::new("memory purge", "메모리의 받은 바이트 비우기"),
    Words::new("memory close", "메모리 닫기"),
    Words::new("memory control lines", "메모리 제어선 읽기"),
    Words::new("memory HID read", "메모리 HID 읽기"),
    Words::new("memory HID write", "메모리 HID 쓰기"),
    Words::new("memory HID output", "메모리 HID 출력 읽기"),
    Words::new("read HID report", "HID 보고서 읽기"),
    Words::new("write HID report", "HID 보고서 쓰기"),
    Words::new("read buffered HID payload", "버퍼에 남은 HID 페이로드 읽기"),
    Words::new("purge HID", "HID의 받은 보고서 비우기"),
    Words::new("HID control lines", "HID 제어선 읽기"),
    Words::new(
        "HID input layout has no payload bytes",
        "페이로드 바이트가 없는 HID 입력 배치",
    ),
    Words::new("read HID capabilities", "HID 능력 읽기"),
    Words::new("HID transfer", "HID 전송"),
    Words::new("create HID event", "HID 사건 만들기"),
    Words::new("start HID transfer", "HID 전송 시작"),
    Words::new("cancel HID transfer", "HID 전송 취소"),
    Words::new("complete HID transfer", "HID 전송 완료 회수"),
    Words::new("wait HID transfer", "HID 전송 기다리기"),
    Words::new("serial queues", "직렬 큐 설정"),
    Words::new("serial settings", "직렬 설정 적용"),
    Words::new("serial operation", "직렬 작업"),
    Words::new("clear serial line error", "직렬 회선 오류 해제"),
    Words::new("serial timeout", "직렬 기한 설정"),
    Words::new("resolve USB address", "USB 주소 풀기"),
    Words::new("discover", "탐색"),
    Words::new("enumerate interfaces", "인터페이스 열거"),
    Words::new("enumerate_interfaces", "인터페이스 목록 만들기"),
    Words::new("enumerate_interface", "인터페이스 하나 열거"),
    Words::new("discover_interface_properties", "인터페이스 속성 탐색"),
    Words::new("read_property_size", "속성 크기 읽기"),
    Words::new("read_interface_property", "인터페이스 속성 읽기"),
    Words::new(
        "read_usb_interface_identifier",
        "USB 인터페이스 식별자 읽기",
    ),
    Words::new("read_interface_detail_size", "인터페이스 세부 크기 읽기"),
    Words::new("read_interface_detail", "인터페이스 세부 읽기"),
];

/// Every detail this crate writes itself into `Io`, `Busy` or `AddressUnavailable`. Any other
/// detail is the operating system's text (or, from another crate, text this crate did not
/// write) and is shown as given.
const DETAILS: &[Words] = &[
    Words::new(
        "prior byte read consumed part of a report",
        "앞선 바이트 읽기가 보고서의 일부를 이미 읽음",
    ),
    Words::new(
        "no present interface has the selected identity or location",
        "고른 신원이나 위치를 가진 인터페이스가 지금 없음",
    ),
    Words::new(
        "interface_identity_unconfirmed",
        "인터페이스의 신원을 확인하지 못함",
    ),
    Words::new("interface_identity_unavailable", "인터페이스의 신원 없음"),
    Words::new("property_exceeds_byte_limit", "속성이 바이트 한도를 넘음"),
    Words::new(
        "unexpected_property_type_or_length",
        "속성의 타입이나 길이가 예상과 다름",
    ),
    Words::new("unterminated_property", "끝나지 않은 속성"),
    Words::new("unterminated_property_list", "끝나지 않은 속성 목록"),
    Words::new(
        "multiple_values_in_a_string_property",
        "글 속성 하나에 값이 여럿",
    ),
    Words::new("empty_interior_property", "목록 안의 빈 속성"),
    Words::new("invalid_utf_16_property", "UTF-16이 아닌 속성"),
    Words::new(
        "unexpected_usb_identifier_type_or_length",
        "USB 식별자의 타입이나 길이가 예상과 다름",
    ),
    Words::new(
        "interface_detail_length_outside_bounds",
        "인터페이스 세부의 길이가 범위 밖",
    ),
    Words::new(
        "invalid_returned_path_length",
        "돌려받은 경로의 길이가 맞지 않음",
    ),
    Words::new("unterminated_interface_path", "끝나지 않은 인터페이스 경로"),
    Words::new("empty_interface_path", "빈 인터페이스 경로"),
    Words::new("HidP_GetCaps", "`HidP_GetCaps` 호출 실패"),
];

/// The words of an operation name this crate wrote. `None` for a name another crate gave a
/// `TransportError` it built itself.
pub fn operation(name: &str) -> Option<Words> {
    OPERATIONS
        .iter()
        .copied()
        .find(|words| words.english == name)
}

/// The words of a detail this crate wrote. `None` for the operating system's text.
pub fn detail(text: &str) -> Option<Words> {
    DETAILS.iter().copied().find(|words| words.english == text)
}

fn pick(korean: bool, english: String, korean_text: String) -> String {
    if korean { korean_text } else { english }
}

/// `1 byte`, `2 bytes`, `0 bytes` / `{n}바이트`.
fn bytes(count: usize, korean: bool) -> String {
    match (korean, count) {
        (true, _) => format!("{count}바이트"),
        (false, 1) => "1 byte".into(),
        (false, _) => format!("{count} bytes"),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The code and the detail of an OS-facing kind. A detail this crate wrote is said in words;
/// any other is raw text: the operating system's when the failure has an OS code, else of an
/// unnamed source (a caller-built error such as a tunnel fault).
fn os_part(code: Option<i32>, text: &str, korean: bool) -> String {
    let mut parts = Vec::new();
    if let Some(code) = code {
        parts.push(pick(korean, format!("code {code}"), format!("코드 {code}")));
    }
    if let Some(words) = detail(text) {
        parts.push(words.text(korean).to_owned());
    } else if !text.is_empty() {
        let source = if code.is_some() {
            RawSource::Os
        } else {
            RawSource::Unnamed
        };
        let language = if korean {
            Language::Korean
        } else {
            Language::English
        };
        parts.push(source.marked_in(language, text));
    }
    parts.join(" · ")
}

/// `1 data bit`, `8 data bits`.
fn data_bits_english(count: u8) -> String {
    match count {
        1 => "1 data bit".into(),
        count => format!("{count} data bits"),
    }
}

/// `1 stop bit`, `2 stop bits` / the number alone.
fn stop_bits(stop: StopBits) -> Words {
    match stop {
        StopBits::One => Words::new("1 stop bit", "1"),
        StopBits::OneAndHalf => Words::new("1.5 stop bits", "1.5"),
        StopBits::Two => Words::new("2 stop bits", "2"),
    }
}

impl SettingsProblem {
    pub fn description_in(&self, korean: bool) -> String {
        match *self {
            Self::Baud { value } => pick(
                korean,
                format!("unsupported baud rate {value}"),
                format!("지원하지 않는 보레이트 {value}"),
            ),
            Self::DataBits { value } => pick(
                korean,
                format!("unsupported data bits {value}"),
                format!("지원하지 않는 데이터 비트 {value}"),
            ),
            Self::StopCombination {
                data_bits,
                stop_bits: stop,
            } => {
                let stop = stop_bits(stop);
                pick(
                    korean,
                    format!(
                        "{} cannot take {}",
                        data_bits_english(data_bits),
                        stop.english
                    ),
                    format!(
                        "함께 쓸 수 없는 데이터 비트와 정지 비트: {data_bits}, {}",
                        stop.korean
                    ),
                )
            }
            Self::TransportMismatch => pick(
                korean,
                "the address and the settings are for different transports".into(),
                "주소와 설정의 전송 종류가 다름".into(),
            ),
        }
    }
}

impl AddressRefusal {
    pub fn description_in(&self, korean: bool) -> &'static str {
        let words = match self {
            Self::Unspecified => {
                Words::new("unspecified address 0.0.0.0", "지정되지 않은 주소 0.0.0.0")
            }
            Self::Broadcast => Words::new("broadcast address", "브로드캐스트 주소"),
            Self::Multicast => Words::new("multicast address", "멀티캐스트 주소"),
            Self::PortRange => Words::new("port 0", "포트 0"),
            Self::ComRange => {
                Words::new("COM number outside 1..4096", "범위 1..4096 밖의 COM 번호")
            }
        };
        words.text(korean)
    }
}

impl ReportError {
    pub fn description_in(&self, korean: bool) -> String {
        match *self {
            Self::Length { expected, actual } => pick(
                korean,
                format!(
                    "report length differs: expected {}, actual {}",
                    bytes(expected, false),
                    bytes(actual, false)
                ),
                format!(
                    "보고서 길이 다름: 기대 {}, 실제 {}",
                    bytes(expected, true),
                    bytes(actual, true)
                ),
            ),
            Self::Id { expected, actual } => pick(
                korean,
                format!("report ID differs: expected {expected}, actual {actual}"),
                format!("보고서 ID 다름: 기대 {expected}, 실제 {actual}"),
            ),
        }
    }
}

impl TransportErrorKind {
    /// What went wrong, without the operation. OS text stays as given, behind the raw marker.
    pub fn description_in(&self, korean: bool) -> String {
        let with = |english: &str, korean_text: &str, code: Option<i32>, text: &str| {
            let head = if korean { korean_text } else { english };
            let tail = os_part(code, text, korean);
            if tail.is_empty() {
                head.to_owned()
            } else {
                format!("{head} · {tail}")
            }
        };
        match self {
            Self::AddressUnavailable { code, detail } => with(
                "address unavailable",
                "주소에 닿지 못함",
                *code,
                detail.as_str(),
            ),
            Self::Busy { code, detail } => with(
                "device in use by another process",
                "다른 프로세스가 쓰는 장치",
                *code,
                detail.as_str(),
            ),
            Self::Io { code, detail } => with(
                "input/output failure",
                "입출력 실패",
                *code,
                detail.as_str(),
            ),
            Self::Timeout => pick(korean, "deadline elapsed".into(), "기한 지남".into()),
            Self::Closed => pick(korean, "channel closed".into(), "채널이 닫힘".into()),
            Self::Settings(problem) => pick(
                korean,
                format!("settings refused: {}", problem.description_in(false)),
                format!("설정 거부: {}", problem.description_in(true)),
            ),
            Self::Address(refusal) => pick(
                korean,
                format!("address refused: {}", refusal.description_in(false)),
                format!("주소 거부: {}", refusal.description_in(true)),
            ),
            Self::Limit { limit } => pick(
                korean,
                format!("over the limit of {}", bytes(*limit, false)),
                format!("한도 {limit}바이트를 넘음"),
            ),
            Self::EmptyTerminator => pick(korean, "empty terminator".into(), "빈 종결자".into()),
            Self::Report(fault) => fault.description_in(korean),
            Self::InterruptedReport { cause, bytes: got } => pick(
                korean,
                format!(
                    "report interrupted after {} ({}): {}",
                    bytes(got.len(), false),
                    hex(got),
                    cause.description_in(false)
                ),
                format!(
                    "보고서가 {} 뒤에 끊김({}): {}",
                    bytes(got.len(), true),
                    hex(got),
                    cause.description_in(true)
                ),
            ),
            Self::InvalidReport { fault, bytes: got } => pick(
                korean,
                format!(
                    "invalid report {}: {}",
                    hex(got),
                    fault.description_in(false)
                ),
                format!(
                    "맞지 않는 보고서 {}: {}",
                    hex(got),
                    fault.description_in(true)
                ),
            ),
            Self::AmbiguousAddress { matches } => pick(
                korean,
                if *matches == 1 {
                    "1 interface matches the address".into()
                } else {
                    format!("{matches} interfaces match the address")
                },
                format!("주소에 맞는 인터페이스 {matches}개"),
            ),
            Self::Unsupported => pick(korean, "not supported".into(), "지원하지 않음".into()),
            Self::Poisoned => pick(
                korean,
                "memory queue poisoned".into(),
                "메모리 큐가 훼손됨".into(),
            ),
        }
    }
}

impl TransportError {
    /// The words of the operation, when this crate named it.
    pub fn operation_words(&self) -> Option<Words> {
        operation(self.operation)
    }

    /// The whole failure in one language: the operation, what went wrong, and the progress
    /// that was already made. An operation name another crate gave is shown as a spelling.
    pub fn description_in(&self, korean: bool) -> String {
        let operation = match self.operation_words() {
            Some(words) => words.text(korean).to_owned(),
            None => format!("`{}`", self.operation),
        };
        let mut text = format!("{operation}: {}", self.kind.description_in(korean));
        if self.transferred > 0 {
            text.push_str(&pick(
                korean,
                format!(" · {} already transferred", bytes(self.transferred, false)),
                format!(" · 이미 옮긴 바이트 {}", bytes(self.transferred, true)),
            ));
        }
        if self.header_sent {
            text.push_str(&pick(
                korean,
                " · protocol header sent".into(),
                " · 프로토콜 머리를 보냄".into(),
            ));
        }
        text
    }
}

#[cfg(windows)]
impl crate::t32::ApiError {
    pub fn description_in(&self, korean: bool) -> String {
        use crate::t32::ApiError;
        match self {
            ApiError::RelativePath => pick(
                korean,
                "library path is not absolute".into(),
                "라이브러리 경로가 절대 경로가 아님".into(),
            ),
            ApiError::EmbeddedNul => pick(
                korean,
                "text holds a NUL byte".into(),
                "글에 NUL 바이트가 있음".into(),
            ),
            ApiError::Load(code) => pick(
                korean,
                format!("library not loaded, code {code}"),
                format!("라이브러리를 적재하지 못함: 코드 {code}"),
            ),
            ApiError::Missing(name) => pick(
                korean,
                format!("entry point missing: {name}"),
                format!("진입점 없음: `{name}`"),
            ),
            ApiError::Status(value) => pick(
                korean,
                format!("call returned status {value}"),
                format!("돌려받은 상태 값 {value}"),
            ),
            ApiError::InvalidWidth => pick(
                korean,
                "invalid access width".into(),
                "맞지 않는 접근 폭".into(),
            ),
            ApiError::Channel => pick(
                korean,
                "channel unavailable".into(),
                "채널을 쓸 수 없음".into(),
            ),
        }
    }
}

#[cfg(test)]
#[path = "../tests/words/unit.rs"]
mod unit_tests;
