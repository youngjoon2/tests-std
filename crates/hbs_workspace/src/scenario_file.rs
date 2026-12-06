//! IO boundary for test document interchange. The caller schedules these
//! operations on its background executor.
use hbs_catalog::Registry;
pub use hbs_catalog::RegistrySnapshot;
/// The draft of a CSV test file (ADR 0056): its `.hbt` text, the rows that converted and the
/// `unconverted` lines by reason (package CSVD-G).
pub use hbs_plan::scenario_csv::Draft;
/// The converter's CSV table (`Format::csv_table`) by name, for a view that draws its rows and
/// does not reach `hbs_plan` (package FU3-KIT K2).
pub use hbs_plan::scenario_csv::{CsvRow, CsvTable, Format, Reason, Refusal, convert};
use hbs_text::TextDocument;
use std::path::Path;

#[derive(Debug)]
pub enum FileError {
    Registry,
    Limit(hbs_files::InputLimitExceeded),
    Format,
    /// The name ends in `.hbt` or `.csv` in other letter case (`TC.CSV`): file kinds match
    /// their suffix exactly, so it is no test file (FR-UXA-48). `found` is the name's suffix
    /// as written.
    LetterCase {
        found: String,
    },
    Read(hbs_files::InputError),
    Text(hbs_text::TextError),
    Conversion(Vec<Refusal>),
    Write(crate::SaveError),
}
impl FileError {
    pub fn message(&self, lang: crate::Language) -> String {
        self.message_with_paths(lang, &|path| path.display().to_string())
    }

    /// [`FileError::message`] with each location it names (the file read, a temporary file a
    /// failed write left) as `show` names it: an AI operation names the file it was given by the
    /// path it was given, and any other place by its role (contract 59, 7).
    pub fn message_with_paths(
        &self,
        lang: crate::Language,
        show: &dyn Fn(&Path) -> String,
    ) -> String {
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
            Self::LetterCase { found } => hbs_schema::human_format!(
                lang,
                "Not a test file: the extension {found} is not lowercase .hbt or .csv",
                "테스트 파일이 아님: 소문자 .hbt나 .csv가 아닌 확장자 {found}"
            ),
            Self::Read(e) => e.message_with_paths(lang, show),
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
            Self::Write(e) => crate::document_words::save_cause_text_with(
                lang,
                e,
                show,
                crate::document_words::system_text_in,
            ),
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

/// The test format of `path`, or why it has none: a name whose suffix is `.hbt` or `.csv` in
/// other letter case is `LetterCase` (the kinds match exactly, `hbs_files::kind_of`), any other
/// name `Format` (FR-UXA-48).
pub fn format_of(path: &Path) -> Result<Format, FileError> {
    if let Some(format) = format(path) {
        return Ok(format);
    }
    match letter_case_suffix(path) {
        Some(found) => Err(FileError::LetterCase { found }),
        None => Err(FileError::Format),
    }
}

/// The suffix of a file name that is `.hbt` or `.csv` but for its letter case (`.CSV`,
/// `.Hbt`), as written; `None` for any other name, an exact one included.
pub fn letter_case_suffix(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    let dot = name.rfind('.').filter(|&dot| dot > 0)?;
    let suffix = &name[dot..];
    let lower = suffix.to_ascii_lowercase();
    (suffix != lower && (lower == ".hbt" || lower == ".csv")).then(|| suffix.to_owned())
}
pub fn read(
    path: &Path,
    to: Format,
    registry: Option<&Registry>,
) -> Result<(Vec<u8>, bool), FileError> {
    read_file(
        path,
        || hbs_files::read_limited_exact(path, hbs_files::InputClass::Test.limits()),
        to,
        registry,
    )
}

pub fn read_held(
    held: &hbs_files::HeldPath,
    to: Format,
    registry: Option<&Registry>,
) -> Result<(Vec<u8>, bool), FileError> {
    read_file(
        held.path(),
        || {
            let file = held.reader()?;
            hbs_files::read_limited_file(held.path(), &file, hbs_files::InputClass::Test.limits())
        },
        to,
        registry,
    )
}

/// The draft `.hbt` of the CSV test file at `path` (ADR 0056 decision 1, package CSVD-G):
/// the slots that convert as the strict conversion writes them, every other row an
/// `unconverted` line with its original. A file that is no CSV test file is `Format`; a CSV
/// that has no draft is `Conversion` with the refusals the strict conversion gives
/// (`hbs_plan::scenario_csv::draft`). The draft of a CSV the strict conversion converts is its
/// bytes.
pub fn read_draft(path: &Path, registry: Option<&Registry>) -> Result<Draft, FileError> {
    if format_of(path)? != Format::Csv {
        return Err(FileError::Format);
    }
    let imported = import(path, true, registry)?;
    match imported.draft {
        // The bytes are the draft's text, taken out of it by `import`.
        Some(mut draft) => {
            draft.text = String::from_utf8_lossy(&imported.bytes).into_owned();
            Ok(draft)
        }
        // A CSV imported as a draft always has one.
        None => Err(FileError::Format),
    }
}

/// What an import of a test file into a new `.hbt` makes (package CSVD-G): the bytes to write,
/// whether they were converted, the draft of a CSV imported as one, and whether the CSV names its
/// time column `Timeout` (read as `WindowTime`, ADR 0066), which the screen says as
/// `hbs convert` does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Imported {
    pub bytes: Vec<u8>,
    pub converted: bool,
    pub draft: Option<Draft>,
    pub timeout_header: bool,
}

/// The import of the test file at `path` into a new `.hbt`, its source read once: a `.hbt` as
/// its bytes, a CSV converted strictly, or with `draft` as its draft
/// (`hbs_plan::scenario_csv::draft`). The refusals are those of [`read`] and [`read_draft`].
pub fn import(
    path: &Path,
    draft: bool,
    registry: Option<&Registry>,
) -> Result<Imported, FileError> {
    let from = format_of(path)?;
    let input = read_input(path, || {
        hbs_files::read_limited_exact(path, hbs_files::InputClass::Test.limits())
    })?;
    if from == Format::Hbt {
        return Ok(Imported {
            bytes: input.bytes,
            converted: false,
            draft: None,
            timeout_header: false,
        });
    }
    let document = TextDocument::parse(&input.bytes).map_err(FileError::Text)?;
    let timeout_header = hbs_plan::scenario_csv::time_header(&document)
        == Some(hbs_plan::scenario_csv::TimeHeader::Timeout);
    if !draft {
        let (bytes, converted) = prepare(from, &document, Format::Hbt, registry)?;
        return Ok(Imported {
            bytes,
            converted,
            draft: None,
            timeout_header,
        });
    }
    let registry = registry.ok_or(FileError::Registry)?;
    let mut made =
        hbs_plan::scenario_csv::draft(&document, registry).map_err(FileError::Conversion)?;
    let bytes = std::mem::take(&mut made.text).into_bytes();
    Ok(Imported {
        bytes,
        converted: true,
        draft: Some(made),
        timeout_header,
    })
}

/// `<CSV 파일> · 머리 Timeout을 WindowTime으로 읽음` / `<CSV file> · header Timeout read as
/// WindowTime`: the line `hbs convert` writes for a CSV whose time column is named `Timeout`
/// (ADR 0066, `hbs_cli.md` 23.3).
pub fn timeout_header_text(source: &Path, lang: crate::Language) -> String {
    hbs_schema::human_format!(
        lang,
        "{} · header Timeout read as WindowTime",
        "{} · 머리 Timeout을 WindowTime으로 읽음",
        source.display()
    )
}

/// What a draft made, in `lang`: `초안(변환 안 된 줄 <m>) · <새 파일> · 바뀐 행 <n> · <이유> <수>, …`
/// / `Draft (<m> unconverted lines) · <new file> · rows converted <n> · <reason> <count>, …`,
/// the words `hbs convert --draft` writes (`hbs_cli.md` 23). Each reason is the line's word of
/// `ux.md` 3 with its count, in the order of `UnconvertedReason::ALL`; a draft with no
/// `unconverted` line names none.
pub fn draft_summary(draft: &Draft, path: &Path, lang: crate::Language) -> String {
    let reasons: Vec<String> = draft
        .unconverted
        .iter()
        .map(|(reason, count)| {
            format!(
                "{} {count}",
                hbs_plan::scenario_csv::unconverted_label(*reason, lang)
            )
        })
        .collect();
    let head = crate::draft_label(draft.unconverted_lines(), lang);
    let reasons = if reasons.is_empty() {
        String::new()
    } else {
        format!(" · {}", reasons.join(", "))
    };
    hbs_schema::human_format!(
        lang,
        "{head} · {} · rows converted {}{reasons}",
        "{head} · {} · 바뀐 행 {}{reasons}",
        path.display(),
        draft.converted
    )
}

/// The bytes of the test file at `path` as `read` gives them, a refusal of its limits as
/// `Limit` and any other failure as `Read`.
fn read_input(
    path: &Path,
    read: impl FnOnce() -> std::io::Result<hbs_files::InputFile>,
) -> Result<hbs_files::InputFile, FileError> {
    read().map_err(|e| {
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
    })
}

fn read_file(
    path: &Path,
    read: impl FnOnce() -> std::io::Result<hbs_files::InputFile>,
    to: Format,
    registry: Option<&Registry>,
) -> Result<(Vec<u8>, bool), FileError> {
    let from = format_of(path)?;
    let input = read_input(path, read)?;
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
