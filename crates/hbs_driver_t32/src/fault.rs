//! The driver's failures carry their words in both languages (`ux.md` 13.1) until they leave
//! the process. The wire carries one free text (`DeviceError::detail`, a safety reason's
//! `detail`, a log line, the refused `initialize`), so the two boundaries [`Fault::wire`] and
//! [`wire_text`] write the English half there, with the bytes it had before: records and other
//! crates' tests compare them. When the wire carries both languages, only these two change.
use hbs_adapter::{AdapterError, DeviceError};
use hbs_files::{ImageError, ImageFormat};
use hbs_schema::language::{LocalizedText, RawSource};
use hbs_transport::t32::ApiError;
use hbs_wire::device::ErrorKind;

/// Why a callback of this driver failed.
#[derive(Clone, Debug)]
pub enum Fault {
    /// A failure this driver words, in both languages.
    Driver {
        kind: ErrorKind,
        text: LocalizedText,
    },
    /// A failure another crate made and worded: the shared debugger checks and the output
    /// sender of `hbs_adapter`, the pack, layout and vendor DLL readers of `hbs_files`. It is
    /// passed on as that crate made it; its words are that crate's to pair.
    Passed(DeviceError),
}
impl From<DeviceError> for Fault {
    fn from(error: DeviceError) -> Self {
        Self::Passed(error)
    }
}
pub fn failure(kind: ErrorKind, text: LocalizedText) -> Fault {
    Fault::Driver { kind, text }
}
pub fn unsupported(text: LocalizedText) -> Fault {
    failure(ErrorKind::Unsupported, text)
}
impl Fault {
    /// The boundary to the wire: the English half becomes the error's one `detail`.
    pub fn wire(self) -> DeviceError {
        match self {
            Self::Driver { kind, text } => DeviceError {
                kind,
                detail: Some(text.english),
                received: None,
            },
            Self::Passed(error) => error,
        }
    }
    /// The whole failure as a text: in English the `Debug` form of its wire error, which the
    /// safety reasons and the composed open, close and initialization texts always held; in
    /// Korean in words.
    pub fn described(&self) -> LocalizedText {
        let korean = match self {
            Self::Driver { kind, text } => format!("`{}`: {}", kind.as_str(), text.korean),
            Self::Passed(error) => format!(
                "`{}`{}",
                error.kind.as_str(),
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
/// The Korean words of a failed Remote API use, for `{e:?}` of an [`ApiError`].
pub fn api_korean(error: &ApiError) -> String {
    match error {
        ApiError::RelativePath => "DLL 경로가 절대 경로가 아님".into(),
        ApiError::EmbeddedNul => "경로나 문자열에 NUL 문자가 있음".into(),
        ApiError::Load(code) => format!("DLL을 적재하지 못함 · 오류 코드 {code}"),
        ApiError::Missing(symbol) => format!("DLL에 함수 없음: `{symbol}`"),
        ApiError::Status(status) => format!("함수가 0이 아닌 상태를 돌려줌: {status}"),
        ApiError::InvalidWidth => "주소와 폭이 맞지 않음".into(),
        ApiError::Channel => "TCP 채널을 받지 못했거나 이미 받음".into(),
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
