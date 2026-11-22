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

pub const INPUT_LIMITS: [(InputClass, InputLimits); 15] = [
    (InputClass::Test, TEXT),
    (InputClass::Import, TEXT),
    (InputClass::Procedure, TEXT),
    (InputClass::DutLayer, TEXT),
    (InputClass::SimModel, TEXT),
    (InputClass::Bench, TEXT),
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

impl fmt::Display for InputLimitExceeded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bytes { size, limit } => {
                write!(
                    f,
                    "쓸 수 없음(입력 한도): 크기 {size}바이트, 한도 {limit}바이트"
                )
            }
            Self::Line { line, size, limit } => write!(
                f,
                "쓸 수 없음(입력 한도): {line}행 길이 {size}바이트, 한도 {limit}바이트"
            ),
        }
    }
}

impl std::error::Error for InputLimitExceeded {}

/// Checks size first. Invalid UTF-8 is left to the existing decoder so it retains its
/// byte offset and excerpt. For valid UTF-8, CRLF, CR and LF each end one physical line.
pub fn check_input_limits(bytes: &[u8], limits: InputLimits) -> Result<(), InputLimitExceeded> {
    check_size(bytes.len() as u64, limits.bytes)?;
    let Some(limit) = limits.line else {
        return Ok(());
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Ok(());
    };
    let content = text.strip_prefix('\u{feff}').unwrap_or(text).as_bytes();
    let mut start = 0;
    let mut line = 1;
    let mut at = 0;
    while at < content.len() {
        if matches!(content[at], b'\r' | b'\n') {
            check_line(line, at - start, limit)?;
            if content[at] == b'\r' && content.get(at + 1) == Some(&b'\n') {
                at += 1;
            }
            start = at + 1;
            line += 1;
        }
        at += 1;
    }
    check_line(line, content.len() - start, limit)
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
pub fn read_input_limited(
    path: &Path,
    expected: Option<&Digest>,
    limits: InputLimits,
) -> Result<InputFile, InputError> {
    let file = read_limited_exact(path, limits).map_err(|error| InputError::Read {
        path: path.to_path_buf(),
        detail: error.to_string(),
    })?;
    check_digest(file, expected)
}

pub(crate) fn read_limited_exact(path: &Path, limits: InputLimits) -> io::Result<InputFile> {
    let file = File::open(path)?;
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
