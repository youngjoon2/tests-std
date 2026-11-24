//! Anchor every directory, open reparse points themselves, and rename the selected
//! directory atomically before unlinking the validated files. A partial cleanup is
//! outside the history and can be retried with the same selection.
use super::{CleanupError, DELETED_FOLDER, access};
use crate::{ATTACHMENTS_FOLDER, RECORD_FILE, attachment_path};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    mem::{offset_of, size_of},
    os::windows::{
        ffi::OsStrExt,
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::{Component, Path, PathBuf},
};
use windows::Win32::{
    Foundation::HANDLE,
    Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, DELETE, FILE_ATTRIBUTE_REPARSE_POINT, FILE_DISPOSITION_INFO,
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES,
        FILE_RENAME_INFO, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
        FileDispositionInfo, FileRenameInfo, GetFileInformationByHandle,
        SetFileInformationByHandle,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Identity(u32, u32, u32, u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Stamp {
    id: Identity,
    length: u64,
    modified: u64,
    directory: bool,
}

fn handle(file: &File) -> HANDLE {
    HANDLE(file.as_raw_handle())
}
fn opened(
    path: &Path,
    directory: bool,
    delete: bool,
    share: u32,
) -> Result<(File, Stamp), CleanupError> {
    let mut options = OpenOptions::new();
    let access_mask = if delete {
        FILE_READ_ATTRIBUTES.0 | DELETE.0
    } else {
        FILE_READ_ATTRIBUTES.0
    };
    // Request read-data for plain files so denying share-write detects a live record writer.
    options
        .access_mode(access_mask | u32::from(!directory))
        .share_mode(share)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0 | FILE_FLAG_OPEN_REPARSE_POINT.0);
    let file = options.open(path).map_err(|e| access(path, e))?;
    let meta = file.metadata().map_err(|e| access(path, e))?;
    if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0
        || meta.is_dir() != directory
        || (!directory && !meta.is_file())
    {
        return Err(CleanupError::UnexpectedEntry(path.into()));
    }
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: handle remains owned by file, info is writable for the whole structure.
    unsafe { GetFileInformationByHandle(handle(&file), &mut info) }
        .map_err(|e| access(path, e.into()))?;
    let stamp = Stamp {
        id: Identity(
            info.dwVolumeSerialNumber,
            info.nFileIndexHigh,
            info.nFileIndexLow,
            meta.creation_time(),
        ),
        length: if directory { 0 } else { meta.file_size() },
        modified: if directory { 0 } else { meta.last_write_time() },
        directory,
    };
    Ok((file, stamp))
}
fn anchor(path: &Path) -> Result<Vec<File>, CleanupError> {
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(CleanupError::OutsideSelection);
    }
    let mut held = Vec::new();
    let mut part = PathBuf::new();
    for c in path.components() {
        part.push(c);
        if matches!(c, Component::Normal(_)) {
            held.push(opened(&part, true, false, FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0)?.0);
        }
    }
    Ok(held)
}
#[derive(Debug)]
pub(super) struct Selected {
    root: PathBuf,
    dir: PathBuf,
    identity: Identity,
    files: BTreeMap<PathBuf, Stamp>,
}
impl Selected {
    pub(super) fn owned_bytes(&self) -> Result<u64, CleanupError> {
        self.files.values().try_fold(0u64, |n, file| {
            n.checked_add(file.length)
                .ok_or_else(|| CleanupError::Access {
                    path: self.root.join(&self.dir),
                    detail: "실행 기록 크기 범위 초과".into(),
                })
        })
    }

    pub(super) fn inspect(
        root: &Path,
        folder: &Path,
        entry: &crate::RunEntry,
    ) -> Result<Self, CleanupError> {
        let root = std::path::absolute(root).map_err(|e| access(root, e))?;
        let _anchors = anchor(&root)?;
        let dir = folder.file_name().ok_or(CleanupError::OutsideSelection)?;
        let path = root.join(dir);
        let (_guard, stamp) = opened(&path, true, false, FILE_SHARE_READ.0)?;
        let (_record, _) = opened(&path.join(RECORD_FILE), false, false, FILE_SHARE_READ.0)?;
        super::check_header(&path, entry)?;
        let files = contents(&path)?;
        Ok(Self {
            root,
            dir: dir.into(),
            identity: stamp.id,
            files,
        })
    }
    pub(super) fn remove(&self) -> Result<(), CleanupError> {
        let _anchors = anchor(&self.root)?;
        let original = self.root.join(&self.dir);
        let bin = self.root.join(DELETED_FOLDER);
        match fs::create_dir(&bin) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(access(&bin, e)),
        }
        let (_bin, _) = opened(&bin, true, false, FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0)?;
        let target = bin.join(&self.dir);
        let (folder, stamp) = match fs::symlink_metadata(&original) {
            Ok(_) => {
                let (folder, stamp) = opened(&original, true, true, FILE_SHARE_READ.0)?;
                if stamp.id != self.identity || contents(&original)? != self.files {
                    return Err(CleanupError::IdentityChanged(original));
                }
                rename(&folder, &target)?;
                (folder, stamp)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                opened(&target, true, true, FILE_SHARE_READ.0)?
            }
            Err(e) => return Err(access(&original, e)),
        };
        if stamp.id != self.identity {
            return Err(CleanupError::IdentityChanged(target));
        }
        let remaining = contents(&target)?;
        if remaining.iter().any(|(p, s)| self.files.get(p) != Some(s)) {
            return Err(CleanupError::IdentityChanged(target));
        }
        // Open every member for delete before changing any. All path components are
        // held without share-delete; the exact handle validated is the one unlinked.
        let mut leaves = Vec::new();
        let mut attachments = None;
        for (name, stamp) in &remaining {
            let path = target.join(name);
            let (file, found) = opened(&path, stamp.directory, true, FILE_SHARE_READ.0)?;
            if found != *stamp {
                return Err(CleanupError::IdentityChanged(path));
            }
            if stamp.directory {
                attachments = Some((file, path));
            } else {
                leaves.push((file, path));
            }
        }
        for (file, path) in leaves.into_iter().chain(attachments) {
            dispose(file, &path)?;
        }
        dispose(folder, &target)
    }
}
fn contents(path: &Path) -> Result<BTreeMap<PathBuf, Stamp>, CleanupError> {
    let mut entries = BTreeMap::new();
    for entry in fs::read_dir(path).map_err(|e| access(path, e))? {
        let entry = entry.map_err(|e| access(path, e))?;
        let name = PathBuf::from(entry.file_name());
        let child = entry.path();
        if name == Path::new(RECORD_FILE) {
            let (_pin, stamp) = opened(
                &child,
                false,
                false,
                FILE_SHARE_READ.0 | FILE_SHARE_DELETE.0,
            )?;
            entries.insert(name, stamp);
        } else if name == Path::new(ATTACHMENTS_FOLDER) {
            let (_pin, stamp) = opened(&child, true, false, FILE_SHARE_READ.0)?;
            entries.insert(name.clone(), stamp);
            for a in fs::read_dir(&child).map_err(|e| access(&child, e))? {
                let a = a.map_err(|e| access(&child, e))?;
                let p = a.path();
                let valid = p
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .and_then(hbs_schema::Name::new)
                    .and_then(|id| attachment_path(path, &id).ok())
                    .as_ref()
                    == Some(&p);
                if !valid {
                    return Err(CleanupError::UnexpectedEntry(p));
                }
                let (_, stamp) = opened(&p, false, false, FILE_SHARE_READ.0 | FILE_SHARE_DELETE.0)?;
                entries.insert(name.join(a.file_name()), stamp);
            }
        } else {
            return Err(CleanupError::UnexpectedEntry(child));
        }
    }
    Ok(entries)
}
fn rename_info(target: &Path) -> Result<(Vec<usize>, u32), CleanupError> {
    let name: Vec<u16> = target.as_os_str().encode_wide().collect();
    let name_bytes = name
        .len()
        .checked_mul(size_of::<u16>())
        .and_then(|n| u32::try_from(n).ok())
        .ok_or(CleanupError::OutsideSelection)?;
    let bytes = offset_of!(FILE_RENAME_INFO, FileName)
        .checked_add(name_bytes as usize)
        .and_then(|n| n.checked_add(size_of::<u16>()))
        .and_then(|n| u32::try_from(n.max(size_of::<FILE_RENAME_INFO>())).ok())
        .ok_or(CleanupError::OutsideSelection)?;
    let mut storage = vec![0usize; (bytes as usize).div_ceil(size_of::<usize>())];
    let ptr = storage.as_mut_ptr().cast::<FILE_RENAME_INFO>();
    // SAFETY: storage is pointer-aligned, zero-initialized, and contains space
    // for the fixed fields, the UTF-16 name and its trailing NUL. FileNameLength
    // excludes the terminator. The replace and root-directory fields stay zero.
    unsafe {
        (*ptr).FileNameLength = name_bytes;
        std::ptr::copy_nonoverlapping(
            name.as_ptr(),
            std::ptr::addr_of_mut!((*ptr).FileName).cast::<u16>(),
            name.len(),
        );
    }
    Ok((storage, bytes))
}
fn rename(file: &File, target: &Path) -> Result<(), CleanupError> {
    let (storage, bytes) = rename_info(target)?;
    // SAFETY: storage owns an aligned FILE_RENAME_INFO for the call and file owns the handle.
    unsafe {
        SetFileInformationByHandle(handle(file), FileRenameInfo, storage.as_ptr().cast(), bytes)
    }
    .map_err(|e| access(target, e.into()))
}
fn dispose(file: File, path: &Path) -> Result<(), CleanupError> {
    let info = FILE_DISPOSITION_INFO { DeleteFile: true };
    // SAFETY: the handle was opened for DELETE and the borrowed structure matches the class.
    unsafe {
        SetFileInformationByHandle(
            handle(&file),
            FileDispositionInfo,
            std::ptr::from_ref(&info).cast(),
            size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    }
    .map_err(|e| access(path, e.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rename_buffer_owns_its_utf16_terminator_at_every_alignment() {
        // The failed merge-gate target had 106 UTF-16 units. Its end was exactly
        // on an allocation word boundary on x64. No filesystem timing is involved.
        let prefix = "C:/example/기록🧪/";
        for units in 106..110 {
            let target = format!(
                "{prefix}{}",
                "x".repeat(units - prefix.encode_utf16().count())
            );
            let (words, supplied) = rename_info(Path::new(&target)).unwrap();
            let bytes: Vec<_> = words.iter().flat_map(|w| w.to_ne_bytes()).collect();
            let start = offset_of!(FILE_RENAME_INFO, FileName);
            let name: Vec<_> = target.encode_utf16().flat_map(u16::to_ne_bytes).collect();
            let end = start + name.len();
            assert_eq!(
                bytes.get(end..end + 2),
                Some([0, 0].as_slice()),
                "missing terminator in allocation for {units} UTF-16 units"
            );
            let supplied = &bytes[..supplied as usize];
            assert_eq!(
                supplied.get(end..end + 2),
                Some([0, 0].as_slice()),
                "terminator outside supplied buffer"
            );
            assert_eq!(&supplied[start..end], name);
            let n = offset_of!(FILE_RENAME_INFO, FileNameLength);
            assert!(
                supplied[..n].iter().all(|&b| b == 0),
                "must not replace an existing destination"
            );
            assert_eq!(&supplied[n..n + 4], (name.len() as u32).to_ne_bytes());
        }
    }
}
