use super::*;
use crate::executable_pack::{pin, pin_parents};
use ::windows::Win32::{
    Foundation::HANDLE,
    Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, FILE_DISPOSITION_INFO, FileDispositionInfo,
        GetFileInformationByHandle, SetFileInformationByHandle,
    },
};
use std::{
    collections::BTreeMap,
    fs::{File, OpenOptions},
    io::Write,
    mem::size_of,
    os::windows::{
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(1);

fn directory(path: &Path, held: &mut BTreeMap<PathBuf, File>) -> Result<(), String> {
    if held.contains_key(path) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        directory(parent, held)?;
    }
    match fs::symlink_metadata(path) {
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => match fs::create_dir(path) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.to_string()),
        },
        Err(e) => return Err(e.to_string()),
    }
    pin_parents(path, held)
}
/// A file or folder's identity on its volume: the volume, the file index and the creation time.
/// The pack archive's staging ([crate::executable_pack::archive]) removes by it too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::executable_pack) struct Identity(u32, u32, u32, u64);
pub(in crate::executable_pack) fn identity(file: &File) -> Result<Identity, String> {
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: the borrowed file stays open for the call and info accepts the complete result.
    unsafe { GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &mut info) }
        .map_err(|e| e.to_string())?;
    Ok(Identity(
        info.dwVolumeSerialNumber,
        info.nFileIndexHigh,
        info.nFileIndexLow,
        file.metadata().map_err(|e| e.to_string())?.creation_time(),
    ))
}
pub(in crate::executable_pack) fn dispose(file: File) -> Result<(), String> {
    let info = FILE_DISPOSITION_INFO { DeleteFile: true };
    // SAFETY: every caller owns a DELETE handle and supplies the matching structure and length.
    unsafe {
        SetFileInformationByHandle(
            HANDLE(file.as_raw_handle()),
            FileDispositionInfo,
            std::ptr::from_ref(&info).cast(),
            size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    }
    .map_err(|e| e.to_string())
}
fn guarded(path: &Path, directory: bool) -> Result<File, String> {
    let file = OpenOptions::new()
        .access_mode(0x10080)
        .share_mode(3)
        .custom_flags(0x02200000)
        .open(path)
        .map_err(|e| e.to_string())?;
    let meta = file.metadata().map_err(|e| e.to_string())?;
    if meta.file_attributes() & 0x400 != 0
        || (directory && !meta.is_dir())
        || (!directory && !meta.is_file())
    {
        return Err("the install staging path changed".into());
    }
    Ok(file)
}
fn inventory(scratch: &Path, known: &BTreeMap<PathBuf, bool>) -> Result<(), String> {
    let mut pending = vec![scratch.to_path_buf()];
    let mut count = 0;
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
            let path = entry.map_err(|e| e.to_string())?.path();
            match known.get(&path) {
                Some(true) => pending.push(path),
                Some(false) => {}
                None => return Err("a staged install file that is not listed".into()),
            }
            count += 1;
        }
    }
    if count != known.len() {
        return Err("a staged install file is missing".into());
    }
    Ok(())
}
pub(super) fn publish(files: &Files, user: &Path) -> Result<PathBuf, InstallRefusal> {
    if !user.is_absolute()
        || user
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err("the user pack location must be an absolute path".into());
    }
    let base = user
        .parent()
        .ok_or("the user pack location has no parent path")?;
    let mut held = BTreeMap::new();
    directory(user, &mut held)?;
    let id = user.join(files.manifest.id.as_str());
    directory(&id, &mut held)?;
    let v = files.manifest.version;
    let target = id.join(format!("{}.{}.{}", v.major, v.minor, v.patch));
    match fs::symlink_metadata(&target) {
        Ok(_) => return Err(InstallRefusal::Installed { folder: target }),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.to_string().into()),
    }
    let scratch = base.join(format!(
        ".hbs-install-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&scratch).map_err(|e| e.to_string())?;
    let stage = guarded(&scratch, true)?;
    let mut owned = Vec::new();
    let mut known = BTreeMap::new();
    let mut handles = Vec::new();
    let prepared = (|| {
        for (name, member) in files.members() {
            let mut path = scratch.clone();
            let mut parts = name.split('/').peekable();
            while let Some(part) = parts.next() {
                path.push(part);
                if parts.peek().is_some() && !known.contains_key(&path) {
                    fs::create_dir(&path).map_err(|e| e.to_string())?;
                    let dir = guarded(&path, true)?;
                    owned.push((path.clone(), true, identity(&dir)?));
                    known.insert(path.clone(), true);
                    handles.push(dir);
                }
            }
            let mut out = OpenOptions::new()
                .write(true)
                .read(true)
                .share_mode(1)
                .create_new(true)
                .open(&path)
                .map_err(|e| e.to_string())?;
            owned.push((path.clone(), false, identity(&out)?));
            known.insert(path, false);
            out.write_all(&member.bytes)
                .and_then(|_| out.sync_all())
                .map_err(|e| e.to_string())?;
            handles.push(out);
        }
        inventory(&scratch, &known)
    })();
    // The Windows directory rename requires its descendants to be closed.
    drop(handles);
    if let Err(reason) = prepared.and_then(|()| {
        crate::rename_handle_no_replace(&stage, &target)
            .map_err(|e| format!("publishing the pack version folder · {e}"))
    }) {
        for (path, dir, id) in owned.into_iter().rev() {
            let mut ancestors = Vec::new();
            let parent = path.parent().ok_or("no pack path")?;
            let relative = parent.strip_prefix(&scratch).map_err(|e| e.to_string())?;
            let mut at = scratch.clone();
            for part in relative.components() {
                at.push(part);
                ancestors.push(pin(&at, true)?);
            }
            let child = guarded(&path, dir)
                .map_err(|e| format!("{reason} · cleaning up a staged file {e}"))?;
            if identity(&child)? != id {
                return Err(format!("{reason} · a staged file changed").into());
            }
            dispose(child).map_err(|e| format!("{reason} · cleaning up a staged file {e}"))?;
        }
        dispose(stage).map_err(|e| format!("{reason} · cleaning up a staging folder {e}"))?;
        return Err(reason.into());
    }
    Ok(target)
}

#[cfg(test)]
mod parent_pin_tests {
    use super::*;
    #[test]
    fn empty_pack_id_directory_denies_delete_access_until_publication() {
        let root = hbs_testkit::scratch_dir("empty-parent");
        let folder = root.join("example.fan");
        let mut guard = BTreeMap::new();
        directory(&folder, &mut guard).unwrap();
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
