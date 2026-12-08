//! Anchor every directory, open reparse points themselves, and rename the selected
//! directory atomically before unlinking the validated files. A partial cleanup is
//! outside the history and can be retried with the same selection.
use super::{CleanupError, DELETED_FOLDER, access};
use crate::{ATTACHMENTS_FOLDER, RECORD_FILE, artifacts::ARTIFACTS_DIR, attachment_path};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    mem::size_of,
    os::windows::{
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::{Component, Path, PathBuf},
};
use windows::Win32::{
    Foundation::HANDLE,
    Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, DELETE, FILE_ATTRIBUTE_REPARSE_POINT, FILE_DISPOSITION_INFO,
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_LIST_DIRECTORY,
        FILE_READ_ATTRIBUTES, FILE_READ_DATA, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
        FileDispositionInfo, GetFileInformationByHandle, SetFileInformationByHandle,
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
    // Data/list access participates in Windows share-delete checks even for an empty directory.
    let read_access = if directory {
        FILE_LIST_DIRECTORY.0
    } else {
        FILE_READ_DATA.0
    };
    options
        .access_mode(access_mask | read_access)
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
                    detail: "the record size is out of range".into(),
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
        let folder = match fs::symlink_metadata(&target) {
            Ok(_) => {
                let (folder, stamp) = opened(&target, true, true, FILE_SHARE_READ.0)?;
                if stamp.id != self.identity {
                    return Err(access(
                        &target,
                        std::io::Error::from(std::io::ErrorKind::AlreadyExists),
                    ));
                }
                folder
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let (folder, stamp) = opened(&original, true, true, FILE_SHARE_READ.0)?;
                if stamp.id != self.identity || contents(&original)? != self.files {
                    return Err(CleanupError::IdentityChanged(original));
                }
                hbs_files::rename_handle_no_replace(&folder, &target)
                    .map_err(|e| access(&target, e))?;
                folder
            }
            Err(e) => return Err(access(&target, e)),
        };
        self.remove_remaining(folder, &target)
            .map_err(|cause| CleanupError::Pending {
                folder: target,
                cause: Box::new(cause),
            })
    }

    fn remove_remaining(&self, folder: File, target: &Path) -> Result<(), CleanupError> {
        let remaining = contents(target)?;
        if remaining.iter().any(|(p, s)| self.files.get(p) != Some(s)) {
            return Err(CleanupError::IdentityChanged(target.into()));
        }
        // Open every member for delete before changing any. All path components are
        // held without share-delete; the exact handle validated is the one unlinked.
        let mut leaves = Vec::new();
        let mut folders = Vec::new();
        for (name, stamp) in &remaining {
            let path = target.join(name);
            let (file, found) = opened(&path, stamp.directory, true, FILE_SHARE_READ.0)?;
            if found != *stamp {
                return Err(CleanupError::IdentityChanged(path));
            }
            if stamp.directory {
                folders.push((file, path));
            } else {
                leaves.push((file, path));
            }
        }
        // A folder comes before what it holds in the map: the deepest is unlinked first.
        for (file, path) in leaves.into_iter().chain(folders.into_iter().rev()) {
            dispose(file, &path)?;
        }
        dispose(folder, target)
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
        } else if name == Path::new(ARTIFACTS_DIR) {
            artifacts(path, name, &mut entries)?;
        } else {
            return Err(CleanupError::UnexpectedEntry(child));
        }
    }
    Ok(entries)
}
/// Everything below the artifacts folder is the run's: a call's folder holds what its pack wrote,
/// whatever its name. A link or a reparse point is refused, as everywhere in a run.
fn artifacts(
    run: &Path,
    folder: PathBuf,
    entries: &mut BTreeMap<PathBuf, Stamp>,
) -> Result<(), CleanupError> {
    // Every folder listed stays pinned until all are, so that none is moved away under a listing.
    let mut pins = Vec::new();
    let mut folders = vec![folder];
    while let Some(folder) = folders.pop() {
        let path = run.join(&folder);
        let (pin, stamp) = opened(&path, true, false, FILE_SHARE_READ.0)?;
        pins.push(pin);
        for entry in fs::read_dir(&path).map_err(|e| access(&path, e))? {
            let entry = entry.map_err(|e| access(&path, e))?;
            let name = folder.join(entry.file_name());
            let child = entry.path();
            if entry.file_type().map_err(|e| access(&child, e))?.is_dir() {
                folders.push(name);
            } else {
                let (_, stamp) = opened(
                    &child,
                    false,
                    false,
                    FILE_SHARE_READ.0 | FILE_SHARE_DELETE.0,
                )?;
                entries.insert(name, stamp);
            }
        }
        entries.insert(folder, stamp);
    }
    Ok(())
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
mod parent_pin_tests {
    use super::*;
    #[test]
    fn empty_quarantine_directory_denies_delete_access_until_the_move_finishes() {
        let root = hbs_testkit::scratch_dir("empty-parent");
        let folder = root.join(DELETED_FOLDER);
        fs::create_dir(&folder).unwrap();
        let (guard, _) =
            opened(&folder, true, false, FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0).unwrap();
        let deleting = || {
            OpenOptions::new()
                .access_mode(0x10000)
                .share_mode(7)
                .custom_flags(0x02000000)
                .open(&folder)
        };
        assert_eq!(deleting().unwrap_err().raw_os_error(), Some(32));
        drop(guard);
        drop(deleting().unwrap());
    }
}
