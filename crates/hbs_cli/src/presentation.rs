//! Process-wide presentation choice for the command-line host. Worker threads and the
//! main thread share one immutable choice. Record and RPC writers have no use for this module.
use hbs_schema::language::Language;
use std::sync::OnceLock;

static LANGUAGE: OnceLock<Language> = OnceLock::new();

/// Select the language once before dispatching a console command.
pub fn select(language: Language) -> Result<(), Language> {
    let selected = LANGUAGE.get_or_init(|| language);
    if *selected == language {
        Ok(())
    } else {
        Err(*selected)
    }
}
pub fn language() -> Language {
    LANGUAGE.get().copied().unwrap_or_default()
}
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
