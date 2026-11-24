//! IO boundary for test document interchange. The caller schedules these
//! operations on its background executor.
use hbs_catalog::Registry;
pub use hbs_catalog::RegistrySnapshot;
use hbs_plan::scenario_csv::Refusal;
pub use hbs_plan::scenario_csv::{Format, convert};
use hbs_text::TextDocument;
use std::path::Path;

#[derive(Debug)]
pub enum FileError {
    Registry,
    Limit(hbs_files::InputLimitExceeded),
    Format,
    Read(hbs_files::InputError),
    Text(hbs_text::TextError),
    Conversion(Vec<Refusal>),
    Write(crate::SaveError),
}
impl FileError {
    pub fn message(&self, lang: crate::Language) -> String {
        match self {
            Self::Limit(e) => e.message_in(lang),
            Self::Registry => lang
                .label(
                    "Unavailable (registry not ready)",
                    "쓸 수 없음(레지스트리 준비 중)",
                )
                .into(),
            Self::Format => lang
                .label(
                    "Choose a .hbt or CSV test file",
                    "테스트 .hbt 또는 CSV 파일을 고르세요",
                )
                .into(),
            Self::Read(e) => e.message_in(lang),
            Self::Text(hbs_text::TextError::InvalidUtf8 { valid_up_to, .. }) => {
                hbs_schema::human_format!(
                    lang,
                    "Invalid UTF-8 at byte {valid_up_to}",
                    "{valid_up_to} 바이트에서 올바르지 않은 UTF-8"
                )
            }
            Self::Conversion(errors) => errors
                .iter()
                .map(|e| e.label(lang))
                .collect::<Vec<_>>()
                .join("\n"),
            Self::Write(
                crate::SaveError::ChangedOnDisk { .. }
                | crate::SaveError::Io {
                    step: hbs_files::SaveStep::Replace,
                    failure:
                        crate::IoFailure {
                            kind: std::io::ErrorKind::AlreadyExists,
                            ..
                        },
                    leftover: None,
                },
            ) => lang
                .label("Destination already exists", "대상 파일이 이미 있음")
                .into(),
            Self::Write(e) => crate::document_words::save_cause_text_in(lang, e),
        }
    }
}
pub fn format(path: &Path) -> Option<Format> {
    match hbs_files::kind_of(path) {
        hbs_files::FileKind::Test => Some(Format::Hbt),
        hbs_files::FileKind::TestCsv => Some(Format::Csv),
        _ => None,
    }
}
pub fn read(
    path: &Path,
    to: Format,
    registry: Option<&Registry>,
) -> Result<(Vec<u8>, bool), FileError> {
    let from = format(path).ok_or(FileError::Format)?;
    let input =
        hbs_files::read_limited_exact(path, hbs_files::InputClass::Test.limits()).map_err(|e| {
            match e
                .get_ref()
                .and_then(|cause| cause.downcast_ref::<hbs_files::InputLimitExceeded>())
            {
                Some(limit) => FileError::Limit(limit.clone()),
                None => FileError::Read(hbs_files::InputError::Read {
                    path: path.to_owned(),
                    detail: e.to_string(),
                }),
            }
        })?;
    if from == to {
        return Ok((input.bytes, false));
    }
    let document = TextDocument::parse(&input.bytes).map_err(FileError::Text)?;
    prepare(from, &document, to, registry)
}
pub fn prepare(
    from: Format,
    document: &TextDocument,
    to: Format,
    registry: Option<&Registry>,
) -> Result<(Vec<u8>, bool), FileError> {
    if from == to {
        return Ok((document.as_bytes().to_vec(), false));
    }
    let registry = registry.ok_or(FileError::Registry)?;
    convert(document, from, registry)
        .map(|text| (text.into_bytes(), true))
        .map_err(FileError::Conversion)
}
pub fn publish(path: &Path, to: Format, input: &[u8]) -> Result<(), FileError> {
    if format(path) != Some(to) {
        return Err(FileError::Format);
    }
    hbs_files::check_input_limits(input, hbs_files::InputClass::Test.limits())
        .map_err(FileError::Limit)?;
    let save =
        hbs_files::prepare_save(path).map_err(|e| FileError::Write(crate::disk::save_error(e)))?;
    hbs_files::save_file(save, input, hbs_files::SaveBaseline::Absent)
        .map_err(|e| FileError::Write(crate::disk::save_error(e)))
}
