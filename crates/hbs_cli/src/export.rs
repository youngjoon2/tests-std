//! Read a stored record and the exact content-addressed inputs required to locate test IDs.
use hbs_record::{ExportError, ExportFormat, ExportSource};
use hbs_run_store::{StoreError, fold_run, read_input};
use std::{
    io::{self, Write},
    path::Path,
};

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
pub fn export_record(folder: &Path, format: ExportFormat, out: &mut dyn Write) -> io::Result<()> {
    let folder = folder.canonicalize()?;
    let record = folder.join("run.jsonl");
    let run =
        fold_run(&folder).map_err(|error| io::Error::other(crate::text::store(&error, &record)))?;
    let contents = hbs_record::export(&run.header, &run.result, format, |digest| {
        let inputs = folder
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
                detail: crate::text::store(&other, &record),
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
    })
    .map_err(|error| io::Error::other(explain(error)))?;
    out.write_all(contents.as_bytes())?;
    out.flush()
}
