//! A file of the open folder that no tab has open, attached to the conversation (FR-GAP-18,
//! judgment 96 wave 3 decision 3, package FX-AI). The IO layer reads it under the limits of the
//! documents a tab opens, which bound every attachment that is an open document; a file over
//! them is refused with the reason, never cut to fit.

use crate::{Caption, HostMessage};
use hbs_files::{InputLimitExceeded, InputLimits, TEXT_INPUT_BYTES_MAX, TEXT_INPUT_LINE_MAX};
use hbs_schema::Digest;
use hbs_text::{Revision, TextBuffer, TextDocument, TextError};
use std::path::Path;
use std::sync::Arc;

/// The limits of a file attached without a tab: those of a document a tab opens
/// (`hbs_workspace::DOCUMENT_MAX_BYTES` and `LINE_MAX_BYTES`, the same two numbers), so an
/// unopened file is bound as an open one is.
pub const ATTACHMENT_LIMITS: InputLimits = InputLimits {
    bytes: TEXT_INPUT_BYTES_MAX,
    line: Some(TEXT_INPUT_LINE_MAX),
};

/// The bytes of an unopened file as they were read: its text, their digest and the revision of
/// a buffer made of them (the revision means nothing outside that buffer; the host binds the
/// attachment to a document by the bytes, never by this number).
#[derive(Clone, Debug)]
pub struct UnopenedFile {
    pub text: Arc<TextDocument>,
    pub digest: Digest,
    pub revision: Revision,
}

/// Reads `path` under [`ATTACHMENT_LIMITS`]. A file over a limit is refused with the limit's
/// words (`쓸 수 없음(입력 한도): 크기 …바이트, 한도 …바이트`), a file that is not UTF-8 with
/// the byte where it stops being so, a failed read with the system's words: `파일을 읽지 못함 ·
/// {시스템의 글}`, or `시스템의 글 없음` for an error no system gave (judgment J85).
pub fn read_unopened(path: &Path) -> Result<UnopenedFile, HostMessage> {
    let file =
        hbs_files::read_limited_exact(path, ATTACHMENT_LIMITS).map_err(|failure| match failure
            .get_ref()
            .and_then(|inner| inner.downcast_ref::<InputLimitExceeded>())
            .cloned()
        {
            Some(exceeded) => HostMessage::render(move |lang| exceeded.message_in(lang)),
            None => {
                let failure = hbs_agent::IoFailure::from(failure);
                HostMessage::detail_in(
                    Caption::new("Could not read the file", "파일을 읽지 못함"),
                    move |lang| crate::host_message::io_cause_in(lang, &failure),
                )
            }
        })?;
    let text = TextDocument::parse(&file.bytes).map_err(
        |TextError::InvalidUtf8 { valid_up_to, .. }| {
            HostMessage::render(move |lang| {
                hbs_schema::human_format!(
                    lang,
                    "Invalid UTF-8 at byte {}",
                    "UTF-8이 아님: {}바이트째",
                    valid_up_to + 1
                )
            })
        },
    )?;
    let buffer = TextBuffer::new(text);
    Ok(UnopenedFile {
        text: buffer.snapshot(),
        digest: file.digest,
        revision: buffer.revision(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_schema::language::Language::{English, Korean};

    /// Judgment J85 (package BB3-FIX-TAIL N4): a file that could not be read says `파일을 읽지
    /// 못함 · {시스템의 글}` when the system refused the read (a file that is not there), the same
    /// text in both languages, and `시스템의 글 없음` in each language for an error no system gave
    /// (the standard library's refusal of a name with a NUL). Catches the standard library's
    /// English (`strings passed to WinAPI cannot contain NULs`) said as the system's text, and
    /// the fixed word in one language only.
    #[test]
    fn a_file_not_read_says_the_systems_text_or_no_system_text() {
        let said = |path: &Path| {
            let Err(refused) = read_unopened(path) else {
                panic!("{} was read", path.display());
            };
            [English, Korean].map(|lang| refused.text(lang).to_owned())
        };
        let scratch = hbs_testkit::scratch_dir("unopened-missing-EXAMPLE");
        let missing = scratch.join("missing.hbt");
        let system = std::fs::File::open(&missing).unwrap_err();
        assert!(system.raw_os_error().is_some(), "{system:?}");
        let system = system.to_string();
        assert_eq!(
            said(&missing),
            [
                format!("Could not read the file · OS raw text: {system}"),
                format!("파일을 읽지 못함 · 운영체제 원문: {system}"),
            ]
        );
        let nul = Path::new("C:\\EXAMPLE\u{0}.hbt");
        let rust = std::fs::File::open(nul).unwrap_err();
        assert!(rust.raw_os_error().is_none(), "{rust:?}");
        let rust = rust.to_string();
        let words = said(nul);
        assert_eq!(
            words,
            [
                "Could not read the file · No system text",
                "파일을 읽지 못함 · 시스템의 글 없음",
            ]
        );
        for text in words {
            assert!(!text.contains(&rust), "{text}");
        }
        std::fs::remove_dir_all(scratch).unwrap();
    }
}
