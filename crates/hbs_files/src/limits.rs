//! One input budget table (S3-CX a). Callers supply the declared use, never infer it from
//! a path. Size is checked before reading the body; line length only after valid UTF-8.

use std::fmt;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use hbs_schema::Digest;

use crate::input::{InputError, InputFile, check_digest};
use crate::{IMAGE_BYTES_MAX, MANIFEST_BYTES_MAX, digest};

pub const TEXT_INPUT_BYTES_MAX: u64 = 2_097_152;
pub const TEXT_INPUT_LINE_MAX: usize = 65_536;
/// Undeclared listed pack payloads are opaque, bounded bytes, not inferred text or images.
pub const PACK_PAYLOAD_LIMITS: InputLimits = InputLimits {
    bytes: 67_108_864,
    line: None,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputClass {
    Test,
    Import,
    Procedure,
    DutLayer,
    SimModel,
    Bench,
    /// The local layer of a bench, `<name>.bench.local.toml` (ADR 0057): the text limits of
    /// [`InputClass::Bench`].
    BenchLocal,
    /// A run suite file, `<name>.suite.toml` (ADR 0058): the text limits of
    /// [`InputClass::Bench`]. Its scope file is read as a test file ([`InputClass::Test`]).
    Suite,
    Project,
    Manifest,
    TypeFile,
    CommandFile,
    Image,
    MachineStore,
    DriverDescriptor,
    ConformanceVector,
    DriverTemplate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputLimits {
    pub bytes: u64,
    /// Content bytes, excluding the newline and the first line's UTF-8 BOM.
    /// `None` means opaque bytes: no text or line interpretation.
    pub line: Option<usize>,
}

const TEXT: InputLimits = InputLimits {
    bytes: TEXT_INPUT_BYTES_MAX,
    line: Some(TEXT_INPUT_LINE_MAX),
};

pub const INPUT_LIMITS: [(InputClass, InputLimits); 17] = [
    (InputClass::Test, TEXT),
    (InputClass::Import, TEXT),
    (InputClass::Procedure, TEXT),
    (InputClass::DutLayer, TEXT),
    (InputClass::SimModel, TEXT),
    (InputClass::Bench, TEXT),
    (InputClass::BenchLocal, TEXT),
    (InputClass::Suite, TEXT),
    (InputClass::Project, TEXT),
    (
        InputClass::Manifest,
        InputLimits {
            bytes: MANIFEST_BYTES_MAX,
            line: Some(1_048_576),
        },
    ),
    (InputClass::TypeFile, TEXT),
    (InputClass::CommandFile, TEXT),
    (
        InputClass::Image,
        InputLimits {
            bytes: IMAGE_BYTES_MAX,
            line: None,
        },
    ),
    (InputClass::MachineStore, TEXT),
    (InputClass::DriverDescriptor, TEXT),
    (InputClass::ConformanceVector, TEXT),
    (InputClass::DriverTemplate, TEXT),
];

impl InputClass {
    pub fn limits(self) -> InputLimits {
        for (class, limits) in INPUT_LIMITS {
            if class == self {
                return limits;
            }
        }
        unreachable!("each InputClass has one budget in INPUT_LIMITS")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputLimitExceeded {
    Bytes {
        size: u64,
        limit: u64,
    },
    Line {
        line: usize,
        size: usize,
        limit: usize,
    },
}

/// The message in the product's default language, English (ADR 0037). A caller that shows
/// another language holds the value ([`InputError::Limit`] of [`read_input_limited`], the error
/// of [`read_limited_exact`]) and calls [`InputLimitExceeded::message_in`].
impl fmt::Display for InputLimitExceeded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message_in(hbs_schema::language::Language::English))
    }
}

/// The exceeded limit a failed limited read ([`read_limited_exact`]) carries, when that is why
/// it failed.
fn exceeded_of(error: &io::Error) -> Option<&InputLimitExceeded> {
    error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<InputLimitExceeded>())
}

/// The detail of a failed limited read in `lang`, for the answers that carry words and not an
/// [`InputError`] (an import's `ImportRead::Unreadable`, a listed pack file's problem): the
/// words of an exceeded limit in that language, else the system's message as written.
pub(crate) fn read_detail(error: &io::Error, lang: hbs_schema::language::Language) -> String {
    match exceeded_of(error) {
        Some(exceeded) => exceeded.message_in(lang),
        None => error.to_string(),
    }
}

/// [`read_detail`] in both languages (package UXR-L1): the words of an exceeded limit, or the
/// system's words after the raw marker (`ux.md` 13.1).
pub(crate) fn read_detail_paired(error: &io::Error) -> hbs_schema::language::LocalizedText {
    match exceeded_of(error) {
        Some(exceeded) => {
            hbs_schema::language::LocalizedText::render(|lang| exceeded.message_in(lang))
        }
        None => hbs_schema::language::LocalizedText::raw_marked(
            hbs_schema::language::RawSource::Os,
            &error.to_string(),
        ),
    }
}

impl std::error::Error for InputLimitExceeded {}

/// Checks size first. Invalid UTF-8 is left to the existing decoder so it retains its
/// byte offset and excerpt. For valid UTF-8, LF and CRLF end physical lines. A lone CR is content.
pub fn check_input_limits(bytes: &[u8], limits: InputLimits) -> Result<(), InputLimitExceeded> {
    check_size(bytes.len() as u64, limits.bytes)?;
    let Some(limit) = limits.line else {
        return Ok(());
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Ok(());
    };
    let content = text.strip_prefix('\u{feff}').unwrap_or(text).as_bytes();
    for (index, physical) in content.split_inclusive(|byte| *byte == b'\n').enumerate() {
        let body = match physical.strip_suffix(b"\n") {
            Some(before_lf) => before_lf.strip_suffix(b"\r").unwrap_or(before_lf),
            None => physical,
        };
        check_line(index + 1, body.len(), limit)?;
    }
    Ok(())
}

fn check_size(size: u64, limit: u64) -> Result<(), InputLimitExceeded> {
    if size > limit {
        Err(InputLimitExceeded::Bytes { size, limit })
    } else {
        Ok(())
    }
}

fn check_line(line: usize, size: usize, limit: usize) -> Result<(), InputLimitExceeded> {
    if size > limit {
        Err(InputLimitExceeded::Line { line, size, limit })
    } else {
        Ok(())
    }
}

/// Reads at most `limits.bytes + 1`, preserving all accepted bytes. Oversized metadata is
/// refused before allocating a body. A growing file is also refused, never truncated into
/// a successful input. The observed length of that bounded read is reported on growth.
///
/// An exceeded limit is [`InputError::Limit`] with the value; any other failure to read is
/// [`InputError::Read`] with the system's message (package FU-LIM).
pub fn read_input_limited(
    path: &Path,
    expected: Option<&Digest>,
    limits: InputLimits,
) -> Result<InputFile, InputError> {
    let file = read_limited_exact(path, limits).map_err(|error| input_error(path, &error))?;
    check_digest(file, expected)
}

/// The [`InputError`] of a failed limited read of `path` ([`read_limited_exact`]): the exceeded
/// limit as a value, any other failure with the system's message.
pub(crate) fn input_error(path: &Path, error: &io::Error) -> InputError {
    match exceeded_of(error) {
        Some(exceeded) => InputError::Limit {
            path: path.to_path_buf(),
            exceeded: exceeded.clone(),
        },
        None => InputError::Read {
            path: path.to_path_buf(),
            detail: error.to_string(),
        },
    }
}

pub fn read_limited_exact(path: &Path, limits: InputLimits) -> io::Result<InputFile> {
    read_limited_file(path, &File::open(path)?, limits)
}

/// Read the selected file under the same limits as a path-based input.
pub fn read_limited_file(path: &Path, file: &File, limits: InputLimits) -> io::Result<InputFile> {
    check_size(file.metadata()?.len(), limits.bytes).map_err(io::Error::other)?;
    let mut bytes = Vec::new();
    file.take(limits.bytes.saturating_add(1))
        .read_to_end(&mut bytes)?;
    check_input_limits(&bytes, limits).map_err(io::Error::other)?;
    Ok(InputFile {
        path: path.to_path_buf(),
        digest: digest(&bytes),
        bytes,
    })
}

impl InputLimitExceeded {
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        match self {
            Self::Bytes { size, limit } => hbs_schema::human_format!(
                lang,
                "Unavailable (input limit): size {size} bytes, limit {limit} bytes",
                "쓸 수 없음(입력 한도): 크기 {size}바이트, 한도 {limit}바이트"
            ),
            Self::Line { line, size, limit } => hbs_schema::human_format!(
                lang,
                "Unavailable (input limit): line {line} is {size} bytes, limit {limit} bytes",
                "쓸 수 없음(입력 한도): {line}행 길이 {size}바이트, 한도 {limit}바이트"
            ),
        }
    }
}
