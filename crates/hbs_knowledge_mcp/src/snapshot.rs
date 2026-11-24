use hbs_wire::knowledge::{SNAPSHOT_BYTES, Snapshot};
use std::{
    ffi::OsString,
    fmt,
    fs::File,
    io::{self, Read},
    path::{Path, PathBuf},
};

/// Read a single regular file once and enforce the bound even if it grows while open.
pub fn load_snapshot(path: &Path) -> io::Result<Snapshot> {
    if !path.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "snapshot path must be absolute",
        ));
    }
    let file = File::open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.len() > SNAPSHOT_BYTES as u64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "snapshot is not a regular file within the size bound",
        ));
    }
    let mut bytes = Vec::new();
    file.take(SNAPSHOT_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    Snapshot::decode(&bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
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
