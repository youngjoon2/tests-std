use hbs_catalog::Catalog;
use serde_json::{Value, json};
use std::{
    ffi::OsString,
    fmt,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

pub const FORMAT_VERSION: u64 = 1;
// ST-3: one conversation's knowledge is deliberately bounded to 64 KiB.
// Even double JSON escaping in MCP text leaves room in I10's 256 KiB frame.
pub const MAX_SNAPSHOT_BYTES: usize = 64 * 1024;

/// Independently supplied provenance; absence is not proof of a real runner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Surrogate {
    NotDeclared,
    Declared { scenario: String },
}

#[derive(Clone, Debug)]
pub struct Snapshot {
    pub catalog: Catalog,
    pub surrogate: Surrogate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapshotErrorKind {
    Missing,
    ReadFailed,
    TooLarge,
    InvalidUtf8,
    UnsupportedVersion,
    Shape,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotError {
    pub kind: SnapshotErrorKind,
    pub detail: String,
    /// First 256 bytes, including invalid UTF-8. Never a replacement value.
    pub excerpt: Vec<u8>,
}

impl SnapshotError {
    pub(crate) fn new(kind: SnapshotErrorKind, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: detail.into(),
            excerpt: Vec::new(),
        }
    }

    pub(crate) fn wire(&self) -> Value {
        let kind = match self.kind {
            SnapshotErrorKind::Missing => "missing",
            SnapshotErrorKind::ReadFailed => "read_failed",
            SnapshotErrorKind::TooLarge => "too_large",
            SnapshotErrorKind::InvalidUtf8 => "invalid_utf8",
            SnapshotErrorKind::UnsupportedVersion => "unsupported_version",
            SnapshotErrorKind::Shape => "shape",
        };
        json!({"kind":kind,"detail":self.detail,"excerpt":self.excerpt})
    }
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.kind, self.detail)
    }
}
impl std::error::Error for SnapshotError {}

/// Serialize to bytes only. The caller owns file creation and location.
pub fn encode_snapshot(snapshot: &Snapshot) -> Result<Vec<u8>, SnapshotError> {
    let bytes = crate::codec::encode(snapshot).to_string().into_bytes();
    if bytes.len() > MAX_SNAPSHOT_BYTES {
        return Err(SnapshotError::new(
            SnapshotErrorKind::TooLarge,
            format!("snapshot exceeds {MAX_SNAPSHOT_BYTES} bytes"),
        ));
    }
    Ok(bytes)
}

pub fn decode_snapshot(bytes: &[u8]) -> Result<Snapshot, SnapshotError> {
    let result = if bytes.len() > MAX_SNAPSHOT_BYTES {
        Err(SnapshotError::new(
            SnapshotErrorKind::TooLarge,
            format!("snapshot exceeds {MAX_SNAPSHOT_BYTES} bytes"),
        ))
    } else {
        std::str::from_utf8(bytes)
            .map_err(|e| SnapshotError::new(SnapshotErrorKind::InvalidUtf8, e.to_string()))
            .and_then(crate::codec::decode)
    };
    result.map_err(|mut error| {
        error.excerpt = bytes[..bytes.len().min(256)].to_vec();
        error
    })
}

/// Read just the supplied regular file once; no discovery, retry or fallback.
pub fn load_snapshot(path: &Path) -> Result<Snapshot, SnapshotError> {
    let read_error = |e: std::io::Error| {
        SnapshotError::new(
            if e.kind() == std::io::ErrorKind::NotFound {
                SnapshotErrorKind::Missing
            } else {
                SnapshotErrorKind::ReadFailed
            },
            e.to_string(),
        )
    };
    let file = File::open(path).map_err(read_error)?;
    let metadata = file.metadata().map_err(read_error)?;
    if !metadata.is_file() {
        return Err(SnapshotError::new(
            SnapshotErrorKind::ReadFailed,
            "snapshot is not a regular file",
        ));
    }
    if metadata.len() > MAX_SNAPSHOT_BYTES as u64 {
        return Err(SnapshotError::new(
            SnapshotErrorKind::TooLarge,
            format!("snapshot exceeds {MAX_SNAPSHOT_BYTES} bytes"),
        ));
    }
    let mut bytes = Vec::new();
    file.take(MAX_SNAPSHOT_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(read_error)?;
    decode_snapshot(&bytes)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchArgsError {
    Shape,
    AbsolutePathRequired,
}
impl fmt::Display for LaunchArgsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Shape => "expected exactly: --snapshot <absolute-path>",
            Self::AbsolutePathRequired => "snapshot path must be absolute",
        })
    }
}
impl std::error::Error for LaunchArgsError {}

pub fn server_args(path: &Path) -> Result<Vec<OsString>, LaunchArgsError> {
    if !path.is_absolute() {
        return Err(LaunchArgsError::AbsolutePathRequired);
    }
    Ok(vec!["--snapshot".into(), path.as_os_str().to_owned()])
}

/// Arguments excluding argv[0]; the executable location is the caller's job.
pub fn parse_server_args(
    args: impl IntoIterator<Item = OsString>,
) -> Result<PathBuf, LaunchArgsError> {
    let mut args = args.into_iter();
    let flag = args.next();
    let path = args.next().ok_or(LaunchArgsError::Shape)?;
    if flag.as_deref() != Some(std::ffi::OsStr::new("--snapshot")) || args.next().is_some() {
        return Err(LaunchArgsError::Shape);
    }
    let path = PathBuf::from(path);
    server_args(&path)?;
    Ok(path)
}
