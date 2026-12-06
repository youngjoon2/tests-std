//! Process-wide presentation choice for the command-line host. Worker threads and the
//! main thread share one immutable choice. Record and RPC writers have no use for this module.
pub use hbs_link::text::{language, select};
use hbs_schema::language::Language;
pub fn label(english: &'static str, korean: &'static str) -> &'static str {
    language().text(hbs_schema::language::Phrase::new(english, korean))
}
#[macro_export]
macro_rules! console_format {
    ($english:literal,$korean:literal $($arguments:tt)*) => {
        if $crate::presentation::is_english(){format!($english $($arguments)*)}else{format!($korean $($arguments)*)}
    };
}
pub fn is_english() -> bool {
    language() == Language::English
}

#[macro_export]
macro_rules! console_write {
    ($stream:expr,$english:literal,$korean:literal $($arguments:tt)*) => {
        if $crate::presentation::is_english(){write!($stream,$english $($arguments)*)}else{write!($stream,$korean $($arguments)*)}
    };
}

#[macro_export]
macro_rules! console_writeln {
    ($stream:expr,$english:literal,$korean:literal $($arguments:tt)*) => {
        if $crate::presentation::is_english(){writeln!($stream,$english $($arguments)*)}else{writeln!($stream,$korean $($arguments)*)}
    };
}

#[cfg(test)]
pub(crate) fn korean_transcript() {
    assert_eq!(
        select(Language::Korean),
        Ok(()),
        "Korean hand-written console transcript"
    );
}

/// Who sent a text from outside the product that a product sentence shows unchanged (`ux.md`
/// 13.1, the raw marker's sources).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Raw {
    /// The operating system: an `std::io::Error`'s text and a system call's.
    Os,
    /// The engine side of the named limit (`hbs_engine`, `hbs_rpc`, `hbs_link`, `hbs_wire`,
    /// `hbs_record`, `hbs_run_store`, `hbs_adapter`): its prose is still one English text.
    Engine,
    /// A device's reply.
    Device,
    /// A third-party parser.
    Parser,
}
impl Raw {
    /// The marker in `lang`, as it stands before `: <text>`.
    pub(crate) fn marker(self, lang: Language) -> &'static str {
        match self {
            Raw::Os => lang.label("OS raw text", "운영체제 원문"),
            Raw::Engine => lang.label("Engine raw text", "엔진 원문"),
            Raw::Device => lang.label("Device raw text", "장비 원문"),
            Raw::Parser => lang.label("Parser raw text", "해석기 원문"),
        }
    }
}
/// `<marker>: <text>` in `lang`: the text from outside unchanged after its marker.
pub(crate) fn raw_in(lang: Language, source: Raw, text: &str) -> String {
    format!("{}: {text}", source.marker(lang))
}
/// `<marker>: <text>` in both languages (`raw_in`).
pub(crate) fn raw(
    source: Raw,
    text: impl std::fmt::Display,
) -> hbs_schema::language::LocalizedText {
    let text = text.to_string();
    hbs_schema::language::LocalizedText::render(|lang| raw_in(lang, source, &text))
}
/// The system's words of a failed call in `lang` (`ux.md` 1 and 13.1): its text after the OS raw
/// marker; a failure without an operating system error code is not the system's, and no
/// standard-library English stands in for it: its place is `No system text`.
pub(crate) fn os_error_in(lang: Language, error: &std::io::Error) -> String {
    match error.raw_os_error() {
        Some(_) => raw_in(lang, Raw::Os, error.to_string().trim()),
        None => lang
            .text(hbs_schema::language::Phrase::new(
                "No system text",
                "시스템의 글 없음",
            ))
            .to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::{Raw, os_error_in, raw_in};
    use hbs_schema::language::Language;

    /// The one marker of `ux.md` 13.1 per source, in each language. Catches a marker reverted to
    /// an old form (`Transport message`, `통신 원문`, `parser message`) or a source given the
    /// marker of another.
    #[test]
    fn each_source_has_the_one_raw_marker_in_each_language() {
        let cases = [
            (Raw::Os, "OS raw text: x", "운영체제 원문: x"),
            (Raw::Engine, "Engine raw text: x", "엔진 원문: x"),
            (Raw::Device, "Device raw text: x", "장비 원문: x"),
            (Raw::Parser, "Parser raw text: x", "해석기 원문: x"),
        ];
        for (source, english, korean) in cases {
            assert_eq!(raw_in(Language::English, source, "x"), english);
            assert_eq!(raw_in(Language::Korean, source, "x"), korean);
        }
    }

    /// A failure with an operating system code shows the system's words after the marker; one
    /// without is not the system's, and the standard library's English does not stand in for
    /// it. Catches the library's text shown as the system's, and the system's text shown bare.
    #[test]
    fn only_an_operating_system_error_is_shown_as_the_system_s_words() {
        let system = std::io::Error::from_raw_os_error(5);
        let said = os_error_in(Language::Korean, &system);
        assert!(said.starts_with("운영체제 원문: "), "{said}");
        assert!(said.len() > "운영체제 원문: ".len(), "{said}");
        let library = std::io::Error::new(std::io::ErrorKind::InvalidInput, "EXAMPLE library");
        assert_eq!(os_error_in(Language::Korean, &library), "시스템의 글 없음");
        assert_eq!(os_error_in(Language::English, &library), "No system text");
    }
}
