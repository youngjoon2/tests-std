//! A file selected for an operation, and the directory handles keeping its final name stable.
use std::fs::File;
use std::io::{self, Seek};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

#[derive(Debug)]
pub struct HeldPath {
    path: PathBuf,
    file: Option<Mutex<File>>,
    regular_file: bool,
    parent_exists: bool,
    _parents: Vec<File>,
}

impl HeldPath {
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Borrow the validated handle at byte zero. More than one worker may read the selection.
    pub fn reader(&self) -> io::Result<MutexGuard<'_, File>> {
        let file = self.file.as_ref().ok_or(io::ErrorKind::NotFound)?;
        let mut reader = file
            .lock()
            .map_err(|_| io::Error::other("file reader interrupted"))?;
        reader.rewind()?;
        Ok(reader)
    }

    /// Whether the selected handle belongs to a regular file, as observed when opened.
    pub fn is_file(&self) -> bool {
        self.regular_file
    }

    pub fn parent_exists(&self) -> bool {
        self.parent_exists
    }

    pub fn existing(&self) -> bool {
        self.file.is_some()
    }

    /// Follow the supplied name once. A comparing save also needs DELETE access to rename
    /// the selected file. No caller reads a byte until it has checked the returned location.
    #[cfg(windows)]
    pub fn open(path: &Path, for_save: bool) -> io::Result<Self> {
        use std::fs::OpenOptions;
        use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
        use windows::Win32::Storage::FileSystem::{
            DELETE, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS,
            FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES, FILE_SHARE_READ,
        };
        let open = |path: &Path, access: u32, flags: u32| {
            OpenOptions::new()
                .access_mode(access)
                .share_mode(FILE_SHARE_READ.0)
                .custom_flags(flags | FILE_FLAG_BACKUP_SEMANTICS.0)
                .open(path)
        };
        let file = match open(path, 0x8000_0000 | if for_save { DELETE.0 } else { 0 }, 0) {
            Ok(file) => Some(file),
            Err(e)
                if e.kind() == io::ErrorKind::NotFound
                    && std::fs::symlink_metadata(path)
                        .is_err_and(|e| e.kind() == io::ErrorKind::NotFound) =>
            {
                None
            }
            Err(e) => return Err(e),
        };
        // A missing file can be published only into an existing directory.
        let parent = match &file {
            Some(file) => final_name(file)?.parent().map(Path::to_owned),
            None => path.parent().map(Path::to_owned),
        }
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
        let mut at = parent.as_path();
        let mut missing = Vec::new();
        let directory = loop {
            match open(at, FILE_READ_ATTRIBUTES.0, 0) {
                Ok(dir) => break dir,
                Err(e)
                    if e.kind() == io::ErrorKind::NotFound
                        && file.is_none()
                        && std::fs::symlink_metadata(at)
                            .is_err_and(|e| e.kind() == io::ErrorKind::NotFound) =>
                {
                    missing.push(at.file_name().ok_or(io::ErrorKind::InvalidInput)?);
                    at = at.parent().ok_or(io::ErrorKind::InvalidInput)?;
                }
                Err(e) => return Err(e),
            }
        };
        let physical = final_name(&directory)?;
        let mut parents = Vec::new();
        for part in physical.ancestors().collect::<Vec<_>>().into_iter().rev() {
            let held = open(part, FILE_READ_ATTRIBUTES.0, FILE_FLAG_OPEN_REPARSE_POINT.0)?;
            let meta = held.metadata()?;
            if !meta.is_dir() || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
                return Err(io::Error::from(io::ErrorKind::InvalidInput));
            }
            parents.push(held);
        }
        if final_name(&directory)? != physical {
            return Err(io::Error::from(io::ErrorKind::InvalidInput));
        }
        let path = match &file {
            Some(file) => {
                let location = final_name(file)?;
                if location.parent() != Some(physical.as_path()) {
                    return Err(io::Error::from(io::ErrorKind::InvalidInput));
                }
                location
            }
            None => {
                let mut dest = physical;
                dest.extend(missing.iter().rev());
                dest.join(path.file_name().ok_or(io::ErrorKind::InvalidInput)?)
            }
        };
        Ok(Self {
            path,
            regular_file: file
                .as_ref()
                .map(File::metadata)
                .transpose()?
                .is_some_and(|m| m.is_file()),
            file: file.map(Mutex::new),
            parent_exists: missing.is_empty(),
            _parents: parents,
        })
    }

    #[cfg(not(windows))]
    pub fn open(_: &Path, _: bool) -> io::Result<Self> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

#[cfg(windows)]
fn final_name(file: &File) -> io::Result<PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::{ffi::OsStringExt, io::AsRawHandle};
    use windows::Win32::{
        Foundation::HANDLE,
        Storage::FileSystem::{FILE_NAME_NORMALIZED, GetFinalPathNameByHandleW},
    };
    let mut buffer = vec![0u16; 260];
    loop {
        // SAFETY: file owns the handle for this call and buffer is a writable UTF-16 slice.
        let count = unsafe {
            GetFinalPathNameByHandleW(
                HANDLE(file.as_raw_handle()),
                &mut buffer,
                FILE_NAME_NORMALIZED,
            )
        } as usize;
        if count == 0 {
            return Err(io::Error::last_os_error());
        }
        if count < buffer.len() {
            return Ok(OsString::from_wide(&buffer[..count]).into());
        }
        buffer.resize(count + 1, 0);
    }
}
