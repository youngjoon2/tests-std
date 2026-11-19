use crate::*;
use ::windows::Win32::Foundation::HANDLE;
use ::windows::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, FILE_FLAGS_AND_ATTRIBUTES, FindClose, FindFirstFileW,
    FindNextFileW, FlushFileBuffers, GetFileInformationByHandle, REPLACE_FILE_FLAGS, ReplaceFileW,
    SetFileAttributesW, WIN32_FIND_DATAW,
};
use ::windows::Win32::System::Com::CoCreateGuid;
use ::windows::core::PCWSTR;
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::{Component, Prefix};

// File access/sharing/flags: CreateFileW (used by std OpenOptionsExt).
// https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-createfilew
const READ: u32 = 0x8000_0000;
const DELETE: u32 = 0x0001_0000;
const SHARE_ALL: u32 = 7;
const OPEN_REPARSE_POINT: u32 = 0x0020_0000;
// https://learn.microsoft.com/windows/win32/fileio/file-attribute-constants
const READONLY: u32 = 1;
const DIRECTORY: u32 = 0x10;
const REPARSE: u32 = 0x400;

macro_rules! checkpoint {
    ($stage:ident, $path:expr, $aux:expr) => {
        #[cfg(test)]
        tests::checkpoint(tests::Stage::$stage, $path, $aux);
    };
}

fn error(path: &Path, operation: &'static str, kind: FileErrorKind) -> FileError {
    FileError {
        path: path.to_path_buf(),
        operation,
        kind,
    }
}

fn io_error(path: &Path, operation: &'static str, e: io::Error) -> FileError {
    error(
        path,
        operation,
        FileErrorKind::Io {
            code: e.raw_os_error(),
            message: e.to_string(),
        },
    )
}

fn win_code(e: &::windows::core::Error) -> Option<i32> {
    // HRESULT_FROM_WIN32 uses facility 7 and the original low 16-bit error code.
    // https://learn.microsoft.com/windows/win32/api/winerror/nf-winerror-hresult_from_win32
    let value = e.code().0 as u32;
    (value & 0xffff_0000 == 0x8007_0000).then_some((value & 0xffff) as i32)
}

fn win_error(path: &Path, operation: &'static str, e: ::windows::core::Error) -> FileError {
    error(
        path,
        operation,
        FileErrorKind::Io {
            code: win_code(&e),
            message: e.message(),
        },
    )
}

fn code(e: &FileError) -> Option<i32> {
    match e.kind {
        FileErrorKind::Io { code, .. } => code,
        _ => None,
    }
}

fn wide(path: &Path) -> Result<Vec<u16>, FileError> {
    let mut value: Vec<u16> = path.as_os_str().encode_wide().collect();
    if value.contains(&0) {
        return Err(error(path, "path", FileErrorKind::InvalidPath));
    }
    value.push(0);
    Ok(value)
}

fn absolute(path: &Path) -> Result<PathBuf, FileError> {
    if path.as_os_str().is_empty() || path.as_os_str().encode_wide().any(|u| u == 0) {
        return Err(error(path, "path", FileErrorKind::InvalidPath));
    }
    // Drive-relative paths depend on Windows' per-drive current directory.
    if !path.has_root() && matches!(path.components().next(), Some(Component::Prefix(_))) {
        return Err(error(path, "path", FileErrorKind::InvalidPath));
    }
    validate_components(path)?;
    let path = std::path::absolute(path).map_err(|e| io_error(path, "absolute path", e))?;
    validate_components(&path)?;
    Ok(path)
}

fn validate_components(path: &Path) -> Result<(), FileError> {
    // File IO only: exclude devices, ADS, wildcards, ambiguous trailing spaces/dots.
    // https://learn.microsoft.com/windows/win32/fileio/naming-a-file
    for component in path.components() {
        match component {
            Component::Prefix(p)
                if matches!(
                    p.kind(),
                    Prefix::Disk(_)
                        | Prefix::VerbatimDisk(_)
                        | Prefix::UNC(_, _)
                        | Prefix::VerbatimUNC(_, _)
                ) => {}
            Component::RootDir | Component::CurDir => {}
            Component::Normal(name) if valid_component(name) => {}
            _ => return Err(error(path, "path", FileErrorKind::InvalidPath)),
        }
    }
    Ok(())
}

fn valid_component(name: &OsStr) -> bool {
    let units: Vec<u16> = name.encode_wide().collect();
    if units.is_empty()
        || units
            .iter()
            .any(|u| *u < 32 || b"<>:\"/\\|?*".contains(&(*u as u8)) && *u < 128)
        || matches!(units.last(), Some(32 | 46))
    {
        return false;
    }
    let stem: String = units
        .iter()
        .take_while(|u| **u != 46)
        .map(|u| char::from_u32(u32::from(*u)).unwrap_or('\u{fffd}'))
        .collect::<String>()
        .to_ascii_uppercase();
    if matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) {
        return false;
    }
    !(stem.starts_with("COM") || stem.starts_with("LPT"))
        || !matches!(
            &stem[3..],
            "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
        )
}

struct Search(HANDLE);

impl Drop for Search {
    fn drop(&mut self) {
        // SAFETY: a successful FindFirstFileW uniquely owns this search handle.
        // https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-findclose
        let _ = unsafe { FindClose(self.0) };
    }
}

fn find_first(path: &Path) -> Result<(Search, WIN32_FIND_DATAW), FileError> {
    let path_w = wide(path)?;
    let mut data = WIN32_FIND_DATAW::default();
    // SAFETY: terminated UTF-16 and a valid writable output structure; no borrowed
    // pointer escapes this call. Search owns the resulting handle.
    // https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-findfirstfilew
    let handle = unsafe { FindFirstFileW(PCWSTR(path_w.as_ptr()), &mut data) }
        .map_err(|e| win_error(path, "enumerate", e))?;
    Ok((Search(handle), data))
}

fn kind(attributes: u32, tag: u32) -> EntryKind {
    if attributes & REPARSE != 0 {
        // WIN32_FIND_DATAW.dwReserved0 contains the reparse tag.
        // https://learn.microsoft.com/windows/win32/api/minwinbase/ns-minwinbase-win32_find_dataw
        match tag {
            0xa000_0003 => EntryKind::Junction,
            0xa000_000c => EntryKind::SymbolicLink,
            other => EntryKind::ReparsePoint(other),
        }
    } else if attributes & DIRECTORY != 0 {
        EntryKind::Directory
    } else if attributes & 0x40 != 0 {
        EntryKind::Other
    } else {
        EntryKind::File
    }
}

fn ticks(value: ::windows::Win32::Foundation::FILETIME) -> u64 {
    (u64::from(value.dwHighDateTime) << 32) | u64::from(value.dwLowDateTime)
}

fn entry_info(path: &Path) -> Result<Option<(EntryKind, FileFacts)>, FileError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(value) => value,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(io_error(path, "metadata", e)),
    };
    let attributes = metadata.file_attributes();
    let tag = if attributes & REPARSE != 0 {
        find_first(path)?.1.dwReserved0
    } else {
        0
    };
    Ok(Some((
        kind(attributes, tag),
        FileFacts {
            size: metadata.file_size(),
            created_ticks: metadata.creation_time(),
            modified_ticks: metadata.last_write_time(),
            attributes,
        },
    )))
}

pub(super) fn list_directory(path: &Path, limit: usize) -> Result<DirectoryListing, FileError> {
    let path = absolute(path)?;
    match entry_info(&path)? {
        Some((EntryKind::Directory, _)) => {}
        Some((EntryKind::Junction | EntryKind::SymbolicLink, _)) => {
            // Only the explicitly selected root is followed; entry enumeration
            // below still reports reparse tags without traversing those entries.
            // https://doc.rust-lang.org/std/fs/fn.metadata.html
            let target = fs::metadata(&path).map_err(|e| io_error(&path, "list root target", e))?;
            if !target.is_dir() {
                return Err(error(
                    &path,
                    "list root target",
                    FileErrorKind::NotFile(kind(target.file_attributes(), 0)),
                ));
            }
        }
        Some((kind, _)) => {
            return Err(error(&path, "list directory", FileErrorKind::NotFile(kind)));
        }
        None => return Err(error(&path, "list directory", FileErrorKind::Missing)),
    }
    let mut entries = BTreeMap::new();
    let mut truncated = false;
    let (search, mut data) = match find_first(&path.join("*")) {
        Ok(found) => found,
        Err(e) if code(&e) == Some(2) => {
            return Ok(DirectoryListing {
                path,
                entries: Vec::new(),
                truncated,
            });
        }
        Err(e) => return Err(e),
    };
    loop {
        checkpoint!(Listing, &path, None);
        let name_units: Vec<_> = data
            .cFileName
            .iter()
            .copied()
            .take_while(|u| *u != 0)
            .collect();
        let entry_kind = kind(data.dwFileAttributes, data.dwReserved0);
        let is_dot = name_units == [46] || name_units == [46, 46];
        let csv = name_units.len() >= 4
            && name_units[name_units.len() - 4..]
                .iter()
                .zip([46, 99, 115, 118])
                .all(|(u, expected)| {
                    let folded = if (65..=90).contains(u) { *u + 32 } else { *u };
                    folded == expected
                });
        if !is_dot && (entry_kind != EntryKind::File || csv) {
            let entry = DirectoryEntry {
                name: OsString::from_wide(&name_units),
                kind: entry_kind,
                facts: FileFacts {
                    size: (u64::from(data.nFileSizeHigh) << 32) | u64::from(data.nFileSizeLow),
                    created_ticks: ticks(data.ftCreationTime),
                    modified_ticks: ticks(data.ftLastWriteTime),
                    attributes: data.dwFileAttributes,
                },
            };
            entries.insert(name_units, entry);
            if entries.len() > limit {
                entries.pop_last();
                truncated = true;
            }
        }
        // SAFETY: search is live and data is writable. No directory locking handle
        // is opened. https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-findnextfilew
        match unsafe { FindNextFileW(search.0, &mut data) } {
            Ok(()) => {}
            Err(e) if win_code(&e) == Some(18) => break,
            Err(e) => return Err(win_error(&path, "enumerate next", e)),
        }
    }
    Ok(DirectoryListing {
        path,
        entries: entries.into_values().collect(),
        truncated,
    })
}

fn information(file: &File, path: &Path) -> Result<BY_HANDLE_FILE_INFORMATION, FileError> {
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: borrowed live file handle and writable structure, neither retained.
    // https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getfileinformationbyhandle
    unsafe { GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &mut info) }
        .map_err(|e| win_error(path, "file information", e))?;
    Ok(info)
}

fn identity(info: &BY_HANDLE_FILE_INFORMATION) -> FileIdentity {
    FileIdentity {
        volume: info.dwVolumeSerialNumber,
        index: (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
    }
}

fn read_handle(path: &Path, follow: bool) -> Result<File, FileError> {
    // T051 decision 1: content reads need no DELETE access or delete sharing
    // from other handles. Our sharing allows their reads, writes and deletes.
    // https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-createfilew
    // No BACKUP_SEMANTICS for any content read, regardless of token privileges.
    OpenOptions::new()
        .access_mode(READ)
        .share_mode(SHARE_ALL)
        .custom_flags(if follow { 0 } else { OPEN_REPARSE_POINT })
        .open(path)
        .map_err(|e| io_error(path, "open for reading", e))
}

fn read_contents(path: &Path, follow: bool) -> Result<FileContents, FileError> {
    let file = read_handle(path, follow)?;
    let info = information(&file, path)?;
    if info.dwFileAttributes & DIRECTORY != 0 {
        return Err(error(
            path,
            "read",
            FileErrorKind::NotFile(EntryKind::Directory),
        ));
    }
    if !follow && info.dwFileAttributes & REPARSE != 0 {
        return Err(error(path, "read", FileErrorKind::LinkNotWritable));
    }
    let size = (u64::from(info.nFileSizeHigh) << 32) | u64::from(info.nFileSizeLow);
    if size > MAX_FILE_BYTES {
        return Err(error(
            path,
            "read",
            FileErrorKind::TooLarge {
                size,
                limit: MAX_FILE_BYTES,
            },
        ));
    }
    checkpoint!(Reading, path, None);
    let mut bytes = Vec::new();
    (&file)
        .take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| io_error(path, "read", e))?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(error(
            path,
            "read",
            FileErrorKind::TooLarge {
                size: bytes.len() as u64,
                limit: MAX_FILE_BYTES,
            },
        ));
    }
    let after = information(&file, path)?;
    Ok(FileContents {
        facts: FileFacts {
            size: bytes.len() as u64,
            created_ticks: ticks(after.ftCreationTime),
            modified_ticks: ticks(after.ftLastWriteTime),
            attributes: after.dwFileAttributes,
        },
        bytes: bytes.into(),
        identity: identity(&after),
        hard_links: after.nNumberOfLinks,
    })
}

fn observe(path: &Path, previous_kind: Option<EntryKind>) -> Result<DiskSnapshot, FileError> {
    let state = match entry_info(path)? {
        None => DiskState::Missing,
        Some((kind, facts))
            if (previous_kind.is_some() && previous_kind != Some(kind))
                || facts.attributes & DIRECTORY != 0
                || kind == EntryKind::Other =>
        {
            DiskState::Other { kind, facts }
        }
        Some((kind, _)) => DiskState::File {
            kind,
            contents: read_contents(path, kind != EntryKind::File)?,
        },
    };
    Ok(DiskSnapshot {
        path: path.to_path_buf(),
        state,
    })
}

pub(super) fn open_file(path: &Path) -> Result<OpenedFile, FileError> {
    let path = absolute(path)?;
    let disk = observe(&path, None)?;
    let contents = match &disk.state {
        DiskState::File { contents, .. } => contents,
        DiskState::Missing => return Err(error(&path, "open", FileErrorKind::Missing)),
        DiskState::Other { kind, .. } => {
            return Err(error(&path, "open", FileErrorKind::NotFile(*kind)));
        }
    };
    let document = Document::parse(&contents.bytes)
        .map_err(|e| error(&path, "parse", FileErrorKind::InvalidUtf8(e)))?;
    Ok(OpenedFile { document, disk })
}

pub(super) fn observe_file(path: &Path) -> Result<DiskSnapshot, FileError> {
    observe(&absolute(path)?, Some(EntryKind::File))
}

pub(super) fn create_file(path: &Path, bytes: &[u8]) -> Result<Saved, SaveError> {
    let path = absolute(path).map_err(crate::save_failure)?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(failed(
            error(
                &path,
                "create",
                FileErrorKind::TooLarge {
                    size: bytes.len() as u64,
                    limit: MAX_FILE_BYTES,
                },
            ),
            &path,
        ));
    }
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .share_mode(SHARE_ALL)
        .open(&path)
        .map_err(|e| {
            let cause = if e.kind() == io::ErrorKind::AlreadyExists {
                error(&path, "create", FileErrorKind::NameOccupied)
            } else {
                io_error(&path, "create", e)
            };
            failed(cause, &path)
        })?;
    let owned = match information(&file, &path) {
        Ok(info) => identity(&info),
        Err(cause) => {
            // Same documented create/identity-query limitation as temporary creation.
            drop(file);
            let mut result = failed(cause, &path);
            if let Err(e) = fs::remove_file(&path)
                && let SaveError::Failed { cleanup_errors, .. } = &mut result
            {
                cleanup_errors.push(io_error(&path, "remove newly created file", e));
            }
            return Err(result);
        }
    };
    let written = (|| {
        file.write_all(bytes)
            .map_err(|e| io_error(&path, "write new file", e))?;
        // SAFETY: the owned handle is a live writable regular file.
        // https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-flushfilebuffers
        unsafe { FlushFileBuffers(HANDLE(file.as_raw_handle())) }
            .map_err(|e| win_error(&path, "flush new file", e))?;
        Ok::<(), FileError>(())
    })();
    drop(file);
    checkpoint!(NewFileFlushed, &path, None);
    let result = written.and_then(|()| {
        let disk = observe(&path, Some(EntryKind::File))?;
        if !matches!(&disk.state, DiskState::File { kind: EntryKind::File, contents }
            if contents.identity == owned && contents.bytes.as_ref() == bytes)
        {
            return Err(error(
                &path,
                "verify new file",
                FileErrorKind::VerificationMismatch,
            ));
        }
        Ok(Saved {
            disk,
            remaining_backup: None,
        })
    });
    result.map_err(|cause| {
        let mut failure = failed(cause, &path);
        if let Err(error) = remove_owned(&path, &owned)
            && let SaveError::Failed { cleanup_errors, .. } = &mut failure
        {
            cleanup_errors.push(error);
        }
        failure
    })
}

fn same_state(a: &DiskState, b: &DiskState) -> bool {
    match (a, b) {
        (DiskState::Missing, DiskState::Missing) => true,
        (
            DiskState::File {
                kind: ak,
                contents: a,
            },
            DiskState::File {
                kind: bk,
                contents: b,
            },
        ) => ak == bk && a.bytes == b.bytes,
        (DiskState::Other { kind: ak, .. }, DiskState::Other { kind: bk, .. }) => ak == bk,
        _ => false,
    }
}

pub(super) fn detect_change(expected: &DiskSnapshot) -> Detection {
    match observe(&expected.path, expected.state.kind()) {
        Err(e) => Detection::Unreadable(e),
        Ok(now) if same_state(&expected.state, &now.state) => Detection::Unchanged(now),
        Ok(now) if matches!(now.state, DiskState::Missing) => Detection::Deleted(now),
        Ok(now) if now.state.kind() != expected.state.kind() => Detection::KindChanged(now),
        Ok(now) => Detection::Changed(now),
    }
}

fn failed(cause: FileError, original_path: &Path) -> SaveError {
    SaveError::Failed {
        cause: Box::new(cause),
        original_path: original_path.to_path_buf(),
        cleanup_errors: Vec::new(),
    }
}

fn check_expected(expected: &DiskSnapshot) -> Result<DiskSnapshot, SaveError> {
    match detect_change(expected) {
        Detection::Unchanged(now) => Ok(now),
        Detection::Unreadable(e) => Err(failed(e, &expected.path)),
        Detection::Changed(observed)
        | Detection::Deleted(observed)
        | Detection::KindChanged(observed) => Err(SaveError::Conflict {
            observed: Box::new(observed),
            cleanup_errors: Vec::new(),
        }),
    }
}

fn writable(snapshot: &DiskSnapshot) -> Result<&FileContents, FileError> {
    match &snapshot.state {
        DiskState::File {
            kind: EntryKind::File,
            contents,
        } => {
            if contents.hard_links != 1 {
                return Err(error(
                    &snapshot.path,
                    "save",
                    FileErrorKind::MultipleHardLinks(contents.hard_links),
                ));
            }
            if contents.facts.attributes & READONLY != 0 {
                return Err(error(&snapshot.path, "save", FileErrorKind::ReadOnly));
            }
            // T051 decision 1: keep replacement access checks separate from
            // observation, including the final verification read after replacing.
            // ReplaceFileW opens the target for READ | DELETE | SYNCHRONIZE.
            // Check READ | DELETE here and close immediately: this is a
            // preflight check, not a reservation against later changes.
            // https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-replacefilew
            OpenOptions::new()
                .access_mode(READ | DELETE)
                .share_mode(SHARE_ALL)
                .custom_flags(OPEN_REPARSE_POINT)
                .open(&snapshot.path)
                .map_err(|e| io_error(&snapshot.path, "check replacement access", e))?;
            Ok(contents)
        }
        DiskState::Missing => Err(error(&snapshot.path, "save", FileErrorKind::Missing)),
        DiskState::File { .. } => Err(error(
            &snapshot.path,
            "save",
            FileErrorKind::LinkNotWritable,
        )),
        DiskState::Other { kind, .. } => {
            Err(error(&snapshot.path, "save", FileErrorKind::NotFile(*kind)))
        }
    }
}

fn side_names(path: &Path) -> Result<(PathBuf, PathBuf), FileError> {
    // SAFETY: CoCreateGuid takes no pointers in the binding, requires no COM
    // initialization, and returns a fresh value or HRESULT, with no process launch.
    // https://learn.microsoft.com/windows/win32/api/combaseapi/nf-combaseapi-cocreateguid
    let guid = unsafe { CoCreateGuid() }.map_err(|e| win_error(path, "temporary name", e))?;
    let name = path
        .file_name()
        .ok_or_else(|| error(path, "temporary name", FileErrorKind::InvalidPath))?;
    // Keep a recognizable prefix while leaving room under the component limit.
    let prefix: Vec<u16> = name.encode_wide().take(80).collect();
    let mut stem = OsString::from_wide(&prefix);
    stem.push(format!(".hbstudio-{guid:?}"));
    let mut temporary = stem.clone();
    temporary.push(".tmp");
    stem.push(".bak");
    Ok((path.with_file_name(temporary), path.with_file_name(stem)))
}

fn absent(path: &Path) -> Result<(), FileError> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io_error(path, "check side name", e)),
        Ok(_) => Err(error(path, "check side name", FileErrorKind::NameOccupied)),
    }
}

fn set_basic_attributes(path: &Path, attributes: u32) -> Result<(), FileError> {
    let value = attributes & (2 | 4); // preserve hidden/system explicitly
    let value = if value == 0 { 0x80 } else { value };
    let path_w = wide(path)?;
    // SAFETY: live terminated path, documented ordinary attribute bits only.
    // https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-setfileattributesw
    unsafe { SetFileAttributesW(PCWSTR(path_w.as_ptr()), FILE_FLAGS_AND_ATTRIBUTES(value)) }
        .map_err(|e| win_error(path, "set temporary attributes", e))
}

fn remove_owned(path: &Path, expected: &FileIdentity) -> Result<(), FileError> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(io_error(path, "check cleanup entry", e)),
        Ok(_) => {}
    }
    let file = read_handle(path, false)?;
    let info = information(&file, path)?;
    if info.dwFileAttributes & REPARSE != 0 || identity(&info) != *expected {
        return Err(error(path, "cleanup", FileErrorKind::TemporaryChanged));
    }
    drop(file);
    fs::remove_file(path).map_err(|e| io_error(path, "remove side file", e))
}

pub(super) fn save_bytes(expected: &DiskSnapshot, bytes: &[u8]) -> Result<Saved, SaveError> {
    let path = &expected.path;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(failed(
            error(
                path,
                "save",
                FileErrorKind::TooLarge {
                    size: bytes.len() as u64,
                    limit: MAX_FILE_BYTES,
                },
            ),
            path,
        ));
    }
    let current = check_expected(expected)?;
    let contents = writable(&current).map_err(|e| failed(e, path))?;
    let (temporary, backup) = side_names(path).map_err(|e| failed(e, path))?;
    checkpoint!(NamesChosen, &temporary, Some(&backup));
    absent(&backup).map_err(|e| failed(e, path))?;
    // CREATE_NEW, no retry: existing names (including links) are never overwritten.
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .share_mode(SHARE_ALL)
        .open(&temporary)
        .map_err(|e| failed(io_error(&temporary, "create temporary", e), path))?;
    let info = match information(&file, &temporary) {
        Ok(info) => info,
        Err(cause) => {
            drop(file);
            let mut failure = failed(cause, path);
            if let Err(e) = fs::remove_file(&temporary)
                && let SaveError::Failed { cleanup_errors, .. } = &mut failure
            {
                cleanup_errors.push(io_error(&temporary, "remove temporary", e));
            }
            return Err(failure);
        }
    };
    let temp_id = identity(&info);
    let mut result = replace(
        expected, bytes, contents, &temporary, &backup, file, &temp_id,
    );
    if result.is_err()
        && let Err(cleanup) = remove_owned(&temporary, &temp_id)
    {
        match &mut result {
            Err(
                SaveError::Failed { cleanup_errors, .. }
                | SaveError::Conflict { cleanup_errors, .. },
            ) => cleanup_errors.push(cleanup),
            Ok(_) => {}
        }
    }
    result
}

fn replace(
    expected: &DiskSnapshot,
    bytes: &[u8],
    original: &FileContents,
    temporary: &Path,
    backup: &Path,
    mut file: File,
    temp_id: &FileIdentity,
) -> Result<Saved, SaveError> {
    let path = &expected.path;
    file.write_all(bytes)
        .map_err(|e| failed(io_error(temporary, "write temporary", e), path))?;
    set_basic_attributes(temporary, original.facts.attributes).map_err(|e| failed(e, path))?;
    // SAFETY: file is a live writable regular file, no directory/backup-intent handle.
    // https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-flushfilebuffers
    unsafe { FlushFileBuffers(HANDLE(file.as_raw_handle())) }
        .map_err(|e| failed(win_error(temporary, "flush temporary", e), path))?;
    checkpoint!(TemporaryFlushed, path, Some(temporary));
    drop(file); // ReplaceFileW opens the replacement with no sharing.
    let now = check_expected(expected)?;
    let original = writable(&now).map_err(|e| failed(e, path))?;
    let temp = read_contents(temporary, false).map_err(|e| failed(e, path))?;
    if temp.identity != *temp_id || temp.bytes.as_ref() != bytes {
        return Err(failed(
            error(
                temporary,
                "check temporary",
                FileErrorKind::TemporaryChanged,
            ),
            path,
        ));
    }
    let path_w = wide(path).map_err(|e| failed(e, path))?;
    let temporary_w = wide(temporary).map_err(|e| failed(e, path))?;
    let backup_w = wide(backup).map_err(|e| failed(e, path))?;
    absent(backup).map_err(|e| failed(e, path))?;
    checkpoint!(BeforeReplace, path, Some(temporary));
    // SAFETY: all three terminated paths remain alive; same-directory side names;
    // mandatory backup, flags zero, reserved pointers null. No ignored ACL/merge errors.
    // https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-replacefilew
    if let Err(e) = unsafe {
        ReplaceFileW(
            PCWSTR(path_w.as_ptr()),
            PCWSTR(temporary_w.as_ptr()),
            PCWSTR(backup_w.as_ptr()),
            REPLACE_FILE_FLAGS(0),
            None,
            None,
        )
    } {
        let cause = win_error(path, "replace", e);
        let original_path = if code(&cause) == Some(1177) {
            backup
        } else {
            path
        };
        return Err(failed(cause, original_path));
    }
    checkpoint!(AfterReplace, path, Some(backup));
    // r2 decision 2: never delete the original until destination bytes are verified.
    let disk = observe(path, Some(EntryKind::File)).map_err(|e| failed(e, backup))?;
    let matches = matches!(&disk.state, DiskState::File { kind: EntryKind::File, contents }
        if contents.bytes.as_ref() == bytes);
    if !matches {
        return Err(failed(
            error(
                path,
                "verify saved bytes",
                FileErrorKind::VerificationMismatch,
            ),
            backup,
        ));
    }
    checkpoint!(BeforeBackupCleanup, path, Some(backup));
    let remaining_backup = remove_owned(backup, &original.identity).err();
    Ok(Saved {
        disk,
        remaining_backup,
    })
}

#[cfg(test)]
mod tests;
