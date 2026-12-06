//! The driver's failures carry their words in both languages (`ux.md` 13.1) until they leave
//! the process. The wire carries one free text (`DeviceError::detail`, a safety reason's
//! `detail`, a log line, the refused `initialize`), so the two boundaries [`Fault::wire`] and
//! [`wire_text`] write the English half there, with the bytes it had before: records and other
//! crates' tests compare them. When the wire carries both languages, only these two change.
use hbs_adapter::{AdapterError, DeviceError};
use hbs_driver_gdb::{
    FrameError,
    session::{Error, Stopped},
};
use hbs_files::{ImageError, ImageFormat};
use hbs_schema::language::{LocalizedText, RawSource};
use hbs_transport::{TransportError, TransportErrorKind};
use hbs_wire::device::ErrorKind;

/// Why a callback of this driver failed.
#[derive(Clone, Debug)]
pub enum Fault {
    /// A failure this driver words, in both languages, with the bytes the device sent when the
    /// request reached it.
    Driver {
        kind: ErrorKind,
        text: LocalizedText,
        received: Option<Vec<u8>>,
    },
    /// A failure another crate made and worded: the shared debugger checks and the output
    /// sender of `hbs_adapter`, the pack and layout readers of `hbs_files`. It is passed on as
    /// that crate made it; its words are that crate's to pair.
    Passed(DeviceError),
}
impl From<DeviceError> for Fault {
    fn from(error: DeviceError) -> Self {
        Self::Passed(error)
    }
}
pub fn failure(kind: ErrorKind, text: LocalizedText) -> Fault {
    Fault::Driver {
        kind,
        text,
        received: None,
    }
}
pub fn unsupported(text: LocalizedText) -> Fault {
    failure(ErrorKind::Unsupported, text)
}
impl Fault {
    pub fn kind(&self) -> ErrorKind {
        match self {
            Self::Driver { kind, .. } => *kind,
            Self::Passed(error) => error.kind,
        }
    }
    /// The boundary to the wire: the English half becomes the error's one `detail`.
    pub fn wire(self) -> DeviceError {
        match self {
            Self::Driver {
                kind,
                text,
                received,
            } => DeviceError {
                kind,
                detail: Some(text.english),
                received,
            },
            Self::Passed(error) => error,
        }
    }
    /// The whole failure as a text: in English the `Debug` form of its wire error, which the
    /// safety reasons and the composed TRACE32 and RSP texts always held; in Korean in words.
    pub fn described(&self) -> LocalizedText {
        let korean = match self {
            Self::Driver {
                kind,
                text,
                received,
            } => format!(
                "`{}`: {}{}",
                kind.as_str(),
                text.korean,
                received_korean(received.as_deref())
            ),
            Self::Passed(error) => format!(
                "`{}`{}{}",
                error.kind.as_str(),
                received_korean(error.received.as_deref()),
                error
                    .detail
                    .as_ref()
                    .map(|detail| format!(" · {}", korean_raw(RawSource::Engine, detail)))
                    .unwrap_or_default()
            ),
        };
        kept_debug(format!("{:?}", self.clone().wire()), korean)
    }
}
/// `text` after the raw marker of `source` in Korean (`ux.md` 13.1), the marker read from its
/// declaration: for a Korean half whose English half keeps the bytes records hold.
fn korean_raw(source: RawSource, text: &str) -> String {
    source.marked_in(hbs_schema::language::Language::Korean, text)
}
/// The boundary for a text the wire carries alone (a log line, a safety reason, the refused
/// `initialize`): its English half.
pub fn wire_text(text: LocalizedText) -> String {
    text.english
}
/// A text whose English is the Rust `Debug` form it always had (its bytes are kept: records
/// and tests compare them) and whose Korean says the same in words (`ux.md` 13.2). Every such
/// text of this driver is made here.
pub fn kept_debug(english: String, korean: String) -> LocalizedText {
    LocalizedText { english, korean }
}
fn received_korean(bytes: Option<&[u8]>) -> String {
    bytes
        .map(|bytes| format!(" · 받은 바이트 {}", hex(bytes)))
        .unwrap_or_default()
}
/// Bytes in lower-case hexadecimal, as `received_hex` writes them.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
/// The Korean words of an RSP session failure, for `RSP: {error:?}`.
pub fn session_korean(error: &Error) -> String {
    match error {
        Error::Transport(error) => format!("통신 실패 · {}", transport_korean(error)),
        Error::Frame(error) => format!("패킷 틀 오류 · {}", frame_korean(error)),
        Error::Received(bytes) => format!("해석하지 못한 응답 · 받은 바이트 {}", hex(bytes)),
        Error::Partial { bytes, cause } => format!(
            "응답이 중간에 끊김 · 받은 바이트 {} · 원인: {}",
            hex(bytes),
            session_korean(cause)
        ),
        Error::Rejected(bytes) => format!("스텁이 요청을 거절함 · 받은 바이트 {}", hex(bytes)),
        Error::Answered(bytes) => {
            format!("스텁이 오류 응답으로 답함 · 받은 바이트 {}", hex(bytes))
        }
        Error::CancelledUnsent => "요청을 쓰기 전에 취소됨".into(),
        Error::Unsupported => "스텁이 지원하지 않는 요청(빈 응답)".into(),
        Error::Unknown => "응답 대응을 잃어 결과를 모름".into(),
        Error::Disconnected => "상대와 연결이 끊김".into(),
        Error::Width => "지원하지 않는 폭".into(),
        Error::Address => "주소 범위를 넘음".into(),
        Error::State => "지금의 타깃 상태에서는 할 수 없는 요청".into(),
        Error::Cancelled => "답을 기다리는 중에 취소됨".into(),
    }
}
fn frame_korean(error: &FrameError) -> String {
    match error {
        FrameError::TooLarge => "패킷이 한도보다 큼".into(),
        FrameError::Incomplete => "패킷이 완전하지 않음".into(),
        FrameError::InvalidChecksum => "체크섬이 맞지 않음".into(),
        FrameError::UnexpectedByte(byte) => format!("예상하지 못한 바이트 {byte:02x}"),
        FrameError::UnsupportedRunLength => "지원하지 않는 RLE 압축".into(),
    }
}
/// The Korean words of a transport failure. The text a failed system call gave stays as it
/// came, after the raw marker; its source is not told apart here (the system's words on the
/// TCP route, the adapter's on the conformance tunnel).
pub fn transport_korean(error: &TransportError) -> String {
    let (what, raw) = match &error.kind {
        TransportErrorKind::AddressUnavailable { detail, .. } => {
            ("주소를 쓸 수 없음".to_owned(), Some(detail))
        }
        TransportErrorKind::Busy { detail, .. } => ("다른 쪽이 쓰고 있음".to_owned(), Some(detail)),
        TransportErrorKind::Timeout => ("기한 안에 답 없음".to_owned(), None),
        TransportErrorKind::Closed => ("상대가 연결을 닫음".to_owned(), None),
        TransportErrorKind::Io { detail, .. } => ("입출력 실패".to_owned(), Some(detail)),
        TransportErrorKind::Settings(_) => ("전송 설정을 쓸 수 없음".to_owned(), None),
        TransportErrorKind::Address(_) => ("전송 주소를 쓸 수 없음".to_owned(), None),
        TransportErrorKind::Limit { limit } => (format!("한도 {limit}바이트를 넘음"), None),
        TransportErrorKind::EmptyTerminator => ("빈 종결 바이트".to_owned(), None),
        TransportErrorKind::Report(_)
        | TransportErrorKind::InterruptedReport { .. }
        | TransportErrorKind::InvalidReport { .. } => ("HID 보고서 오류".to_owned(), None),
        TransportErrorKind::AmbiguousAddress { matches } => {
            (format!("주소에 맞는 장치 {matches}개"), None)
        }
        TransportErrorKind::Unsupported => ("전송이 지원하지 않는 동작".to_owned(), None),
        TransportErrorKind::Poisoned => ("전송 잠금이 깨짐".to_owned(), None),
    };
    let mut text = format!(
        "{what} · 작업 `{}` · 옮긴 바이트 {}",
        error.operation, error.transferred
    );
    if error.header_sent {
        text.push_str(" · 머리를 보냄");
    }
    if let Some(raw) = raw {
        text.push_str(&format!(" · {}", korean_raw(RawSource::Unnamed, raw)));
    }
    text
}
/// The Korean words of a stop that is not a halt, for `target exited: {observed:?}`.
pub fn stopped_korean(stop: &Stopped) -> String {
    match stop {
        Stopped::Signal(signal) => format!("멈춘 신호 {signal}"),
        Stopped::Exited(code) => format!("종료 코드 {code}"),
        Stopped::Terminated(signal) => format!("끝낸 신호 {signal}"),
    }
}
/// The Korean words of a refused ELF file. The detail of a malformed file is `hbs_files`'
/// English and is not repeated here; the byte offset is.
pub fn image_korean(error: &ImageError) -> String {
    fn word(format: &ImageFormat) -> &'static str {
        match format {
            ImageFormat::Elf => "ELF",
            ImageFormat::IntelHex => "Intel HEX",
            ImageFormat::Binary => "이진",
        }
    }
    match error {
        ImageError::Empty => "빈 파일".into(),
        ImageError::Malformed { format, at, .. } => {
            format!("{} 형식이 깨짐(바이트 {at})", word(format))
        }
        ImageError::BaseMissing => "이진 파일에 기준 주소 없음".into(),
        ImageError::TooLarge { limit } => format!("{limit}바이트보다 큼"),
        ImageError::FormatUnknown => "형식을 알 수 없음".into(),
        ImageError::FormatMismatch { declared, found } => format!(
            "선언한 형식과 내용이 다름(선언: {}, 내용: {})",
            word(declared),
            found.as_ref().map_or("ELF도 Intel HEX도 아님", word)
        ),
    }
}
/// The Korean words of a failed adapter clock reading, for `adapter clock: {e:?}`.
pub fn clock_korean(error: &AdapterError) -> String {
    match error {
        AdapterError::Clock { detail, .. } => {
            format!(
                "어댑터 시계를 읽지 못함 · {}",
                korean_raw(RawSource::Os, detail)
            )
        }
        _ => "어댑터 시계를 읽지 못함".into(),
    }
}

/// The test of `ux.md` 13.1 for a Korean text: after the raw marker, backticked and quoted
/// spans and the proper names in `NAMES` are left out, no two ASCII words of two letters or
/// more stand side by side. Returns the text when they do.
#[cfg(test)]
pub fn english_prose(korean: &str) -> Option<&str> {
    const NAMES: [&str; 2] = ["Intel HEX", "Remote API"];
    let before_raw = korean.split("원문:").next().unwrap_or_default();
    let mut kept = String::new();
    let mut inside = None;
    for c in before_raw.chars() {
        match inside {
            Some(close) if c == close => inside = None,
            Some(_) => {}
            None if matches!(c, '`' | '"' | '\'') => inside = Some(c),
            None => kept.push(c),
        }
    }
    for name in NAMES {
        kept = kept.replace(name, " ");
    }
    let words: Vec<bool> = kept
        .split_whitespace()
        .map(|token| {
            let token = token.trim_matches(|c: char| !c.is_ascii_alphanumeric());
            token.len() >= 2 && token.chars().all(|c| c.is_ascii_alphabetic())
        })
        .collect();
    words.windows(2).any(|w| w[0] && w[1]).then_some(korean)
}
