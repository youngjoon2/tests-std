//! Read a stored record and the exact content-addressed inputs required to locate test IDs.
use hbs_record::{ExportError, ExportFormat, ExportSource, RecordLines};
use hbs_run_store::{StoreError, TornLine, fold_run_to_torn, read_input};
use std::{
    io::{self, Write},
    path::Path,
};

/// What `hbs export` writes (`--format`): a report of export version 2 (`junit`, `csv`), or the
/// line report of the record's judging and measurement lines (`csv-lines`, FX-MEAS, GEN-R-17).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportKind {
    Report(ExportFormat),
    Lines,
}

impl From<ExportFormat> for ExportKind {
    fn from(format: ExportFormat) -> ExportKind {
        ExportKind::Report(format)
    }
}

fn explain(error: ExportError) -> String {
    if crate::presentation::is_english() {
        return error.to_string();
    }
    match error {
        ExportError::SourceMismatch => "기록의 원천이 일치하지 않음".into(),
        ExportError::InputUnavailable { digest, detail } => {
            format!("입력 {} · {detail}", digest.as_str())
        }
        ExportError::DigestMismatch { expected, actual } => format!(
            "입력 해시 불일치 · 기대 {} · 읽음 {}",
            expected.as_str(),
            actual.as_str()
        ),
        ExportError::MissingTest { digest, line } => {
            format!("{}의 {line}행에 테스트 없음", digest.as_str())
        }
        ExportError::AmbiguousId { digest, line } => {
            format!("{}의 {line}행에 테스트 ID가 여러 개임", digest.as_str())
        }
        ExportError::InvalidXmlCharacter(c) => format!("XML 1.0 · U+{:04X}", u32::from(c)),
    }
}

/// A store message as the cause of an export line: the line already starts with the program
/// name (`hbs export · <folder> · <cause>`, FR-FNB-23), so the message's own `hbs: ` goes.
fn cause(error: &StoreError, record: &Path) -> String {
    let message = crate::text::store(error, record);
    match message.strip_prefix("hbs: ") {
        Some(rest) => rest.to_owned(),
        None => message,
    }
}

/// Writes the export of the record in `folder` to `out`: a report of export version 2, or the
/// line report (`hbs_record::export_lines`, the lines gathered as the record is folded line by
/// line). The paths in a cause are spelled as the caller gave `folder`; the inputs are read from
/// the parent of its absolute form. A record whose last line was cut without its LF (judgment
/// D-11) is exported up to its whole lines as an incomplete run, and the answer names that torn
/// line for the caller to show.
pub fn export_record(
    folder: &Path,
    format: impl Into<ExportKind>,
    out: &mut dyn Write,
) -> io::Result<Option<TornLine>> {
    let kind = format.into();
    let record = folder.join("run.jsonl");
    let absolute = std::path::absolute(folder)?;
    let mut lines = RecordLines::new();
    let run = fold_run_to_torn(&absolute, |event| {
        if kind == ExportKind::Lines {
            lines.push(event);
        }
    })
    .map_err(|error| io::Error::other(cause(&error, &record)))?;
    let load = |digest: &hbs_schema::Digest| {
        let inputs = absolute
            .parent()
            .ok_or_else(|| ExportError::InputUnavailable {
                digest: digest.clone(),
                detail: crate::presentation::label(
                    "Run folder has no parent",
                    "실행 폴더의 상위 폴더 없음",
                )
                .into(),
            })?;
        let bytes = read_input(inputs, digest).map_err(|error| match error {
            StoreError::DigestMismatch { expected, actual } => {
                ExportError::DigestMismatch { expected, actual }
            }
            other => ExportError::InputUnavailable {
                digest: digest.clone(),
                detail: cause(&other, &record),
            },
        })?;
        let document = hbs_text::TextDocument::parse(&bytes).map_err(
            |hbs_text::TextError::InvalidUtf8 { valid_up_to, .. }| ExportError::InputUnavailable {
                digest: digest.clone(),
                detail: crate::console_format!(
                    "Invalid UTF-8 at byte {valid_up_to}",
                    "{valid_up_to} 바이트에서 올바르지 않은 UTF-8"
                ),
            },
        )?;
        Ok(ExportSource {
            digest: digest.clone(),
            document,
        })
    };
    let contents = match kind {
        ExportKind::Report(format) => hbs_record::export(&run.header, &run.result, format, load),
        ExportKind::Lines => hbs_record::export_lines(&run.header, &run.result, &lines, load),
    }
    .map_err(|error| io::Error::other(explain(error)))?;
    out.write_all(contents.as_bytes())?;
    out.flush()?;
    Ok(run.torn)
}

/// The note after an export whose record ends in a torn line (judgment D-11): the record file,
/// the line's number and its byte count; the export holds the whole lines before it.
pub fn torn_note(folder: &Path, torn: &TornLine) -> String {
    crate::console_format!(
        "hbs export · {} · {}:{}: incomplete record: the last line ends without its line feed ({} bytes, not exported); the whole lines before it are exported",
        "hbs export · {} · {}:{}: 기록 미완: 마지막 줄이 줄바꿈 없이 끝났다({}바이트, 내보내지 않음). 그 앞의 온전한 줄까지 내보냈다",
        folder.display(),
        folder.join("run.jsonl").display(),
        torn.number,
        torn.raw.len()
    )
}
