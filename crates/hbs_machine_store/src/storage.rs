//! Bounded reads and one serialized read/modify/atomic-save transaction per storage file.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read};
use std::path::Path;

use hbs_files::{
    InputClass, SaveBaseline, check_input_limits, excerpt_at, prepare_save, save_file,
};

use crate::codec::{self, Data, DecodeError};
use crate::format::FileKind;
use crate::read::{StoreDetail, StoreError, StoreRoot};
use hbs_schema::{
    human_text,
    language::{LocalizedText, Phrase},
};

fn io_error(file: &Path, operation: &'static str, error: io::Error) -> StoreError {
    StoreError::Io {
        file: file.to_path_buf(),
        operation,
        detail: error.to_string(),
        os_code: error.raw_os_error(),
    }
}

fn decoded(file: &Path, kind: FileKind, bytes: &[u8]) -> Result<Data, StoreError> {
    codec::decode(kind, bytes).map_err(|error| match error {
        DecodeError::Format { detail, offset } => StoreError::Malformed {
            file: file.to_path_buf(),
            detail: StoreDetail::new(detail),
            excerpt: excerpt_at(bytes, offset),
        },
        DecodeError::Version { found, offset } => StoreError::VersionUnknown {
            file: file.to_path_buf(),
            found,
            excerpt: excerpt_at(bytes, offset),
        },
    })
}

pub(crate) fn load(root: &StoreRoot, kind: FileKind) -> Result<Data, StoreError> {
    let path = root.as_path().join(kind.filename());
    let file = match File::open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Data::empty(kind)),
        Err(error) => return Err(io_error(&path, "open", error)),
    };
    let limit = InputClass::MachineStore.limits();
    let size = file
        .metadata()
        .map_err(|error| io_error(&path, "metadata", error))?
        .len();
    if size > limit.bytes {
        let limit = limit.bytes;
        return Err(StoreError::Malformed {
            file: path,
            detail: StoreDetail::new(human_text!(
                "storage size {size} exceeds {limit} bytes",
                "저장 파일 크기 {size}바이트가 한도 {limit}바이트를 넘는다"
            )),
            excerpt: None,
        });
    }
    let mut bytes = Vec::new();
    file.take(limit.bytes + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| io_error(&path, "read", error))?;
    check_input_limits(&bytes, limit).map_err(|error| StoreError::Malformed {
        file: path.clone(),
        detail: limit_detail(&error),
        excerpt: excerpt_at(&bytes, 0),
    })?;
    decoded(&path, kind, &bytes)
}

pub(crate) fn transaction<T, E: From<StoreError>>(
    root: &StoreRoot,
    kind: FileKind,
    change: impl FnOnce(&mut Data) -> Result<T, E>,
) -> Result<T, E> {
    fs::create_dir_all(root.as_path())
        .map_err(|error| E::from(io_error(root.as_path(), "create_directory", error)))?;
    let path = root.as_path().join(kind.filename());
    // This persistent empty sidecar is never renamed or deleted: its file identity covers
    // both reading the previous data file and replacing it. Drop releases only this short
    // transaction lock, never durable device ownership.
    let lock_path = root
        .as_path()
        .join(format!("{}.write-lock", kind.filename()));
    let guard = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)
        .map_err(|error| E::from(io_error(&lock_path, "open_write_lock", error)))?;
    match guard.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            return Err(StoreError::WriteBusy {
                file: path,
                detail: StoreDetail::new(human_text!(
                    "another file transaction holds the write lock",
                    "다른 파일 거래가 쓰기 잠금을 쥐고 있다"
                )),
            }
            .into());
        }
        Err(TryLockError::Error(error)) => {
            return Err(io_error(&lock_path, "try_write_lock", error).into());
        }
    }
    let mut data = load(root, kind).map_err(E::from)?;
    let result = change(&mut data)?;
    let bytes = codec::encode(&data).map_err(|detail| {
        E::from(StoreError::Malformed {
            file: path.clone(),
            detail: StoreDetail::new(detail),
            excerpt: None,
        })
    })?;
    check_input_limits(&bytes, InputClass::MachineStore.limits()).map_err(|error| {
        E::from(StoreError::Malformed {
            file: path.clone(),
            detail: limit_detail(&error),
            excerpt: excerpt_at(&bytes, 0),
        })
    })?;
    // The same closed grammar also validates caller-supplied semantic keys and paths before
    // any content replacement. This is not a baseline generated for a test.
    decoded(&path, kind, &bytes).map_err(E::from)?;
    let target = prepare_save(&path).map_err(|failure| {
        E::from(StoreError::Save {
            file: path.clone(),
            failure: Box::new(failure),
        })
    })?;
    save_file(target, &bytes, SaveBaseline::Replace).map_err(|failure| {
        E::from(StoreError::Save {
            file: path,
            failure: Box::new(failure),
        })
    })?;
    drop(guard);
    Ok(result)
}

pub(crate) fn wrong_kind(root: &StoreRoot, kind: FileKind) -> StoreError {
    StoreError::Conflict {
        file: root.as_path().join(kind.filename()),
        detail: StoreDetail::new(human_text!(
            "internal storage kind mismatch",
            "내부의 저장 파일 종류가 맞지 않는다"
        )),
    }
}

pub(crate) fn conflict(root: &StoreRoot, kind: FileKind, detail: Phrase) -> StoreError {
    StoreError::Conflict {
        file: root.as_path().join(kind.filename()),
        detail: StoreDetail::new(LocalizedText::render(|lang| lang.text(detail).to_owned())),
    }
}

/// The words of an exceeded input limit in both languages.
fn limit_detail(exceeded: &hbs_files::InputLimitExceeded) -> StoreDetail {
    StoreDetail::new(LocalizedText::render(|lang| exceeded.message_in(lang)))
}
