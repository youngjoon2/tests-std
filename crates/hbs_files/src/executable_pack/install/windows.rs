use super::*;
use crate::executable_pack::{pin, pin_parents};
use ::windows::Win32::{
    Foundation::HANDLE,
    Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, FILE_DISPOSITION_INFO, FILE_RENAME_INFO, FileDispositionInfo,
        FileRenameInfo, GetFileInformationByHandle, SetFileInformationByHandle,
    },
};
use std::{
    collections::BTreeMap,
    fs::{File, OpenOptions},
    io::Write,
    mem::{offset_of, size_of},
    os::windows::{
        ffi::OsStrExt,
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
#[derive(Clone, Copy, PartialEq, Eq)]
struct Identity(u32, u32, u32, u64);
fn identity(file: &File) -> Result<Identity, String> {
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
fn dispose(file: File) -> Result<(), String> {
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
        return Err("설치 준비 경로가 바뀜".into());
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
                None => return Err("나열하지 않은 설치 준비 파일".into()),
            }
            count += 1;
        }
    }
    if count != known.len() {
        return Err("설치 준비 파일 누락".into());
    }
    Ok(())
}
pub(super) fn publish(files: &Files, user: &Path) -> Result<PathBuf, String> {
    if !user.is_absolute()
        || user
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err("사용자 팩 자리는 절대 경로여야 함".into());
    }
    let base = user.parent().ok_or("사용자 팩 자리의 상위 경로 없음")?;
    let mut held = BTreeMap::new();
    directory(user, &mut held)?;
    let id = user.join(files.manifest.id.as_str());
    directory(&id, &mut held)?;
    let v = files.manifest.version;
    let target = id.join(format!("{}.{}.{}", v.major, v.minor, v.patch));
    match fs::symlink_metadata(&target) {
        Ok(_) => return Err("이미 설치된 팩 판과 충돌".into()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.to_string()),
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
    if let Err(reason) = prepared.and_then(|()| rename(&stage, &target)) {
        for (path, dir, id) in owned.into_iter().rev() {
            let mut ancestors = Vec::new();
            let parent = path.parent().ok_or("팩 경로 없음")?;
            let relative = parent.strip_prefix(&scratch).map_err(|e| e.to_string())?;
            let mut at = scratch.clone();
            for part in relative.components() {
                at.push(part);
                ancestors.push(pin(&at, true)?);
            }
            let child =
                guarded(&path, dir).map_err(|e| format!("{reason} · 준비 파일 정리 {e}"))?;
            if identity(&child)? != id {
                return Err(format!("{reason} · 준비 파일이 바뀜"));
            }
            dispose(child).map_err(|e| format!("{reason} · 준비 파일 정리 {e}"))?;
        }
        dispose(stage).map_err(|e| format!("{reason} · 준비 폴더 정리 {e}"))?;
        return Err(reason);
    }
    Ok(target)
}
fn rename(file: &File, target: &Path) -> Result<(), String> {
    let name: Vec<u16> = target.as_os_str().encode_wide().collect();
    let bytes = name
        .len()
        .checked_mul(2)
        .and_then(|n| n.checked_add(offset_of!(FILE_RENAME_INFO, FileName)))
        .and_then(|n| u32::try_from(n).ok())
        .ok_or("팩 설치 경로 길이 초과")?;
    let mut storage = vec![
        0usize;
        (bytes as usize)
            .max(size_of::<FILE_RENAME_INFO>())
            .div_ceil(size_of::<usize>())
    ];
    let ptr = storage.as_mut_ptr().cast::<FILE_RENAME_INFO>();
    // SAFETY: storage is pointer-aligned, zero-initialized, and contains space
    // for the fixed fields plus the entire UTF-16 name. No replacement is allowed.
    unsafe {
        (*ptr).FileNameLength = (name.len() * 2) as u32;
        std::ptr::copy_nonoverlapping(
            name.as_ptr(),
            std::ptr::addr_of_mut!((*ptr).FileName).cast::<u16>(),
            name.len(),
        );
        SetFileInformationByHandle(
            HANDLE(file.as_raw_handle()),
            FileRenameInfo,
            ptr.cast(),
            bytes,
        )
    }
    .map_err(|e| format!("팩 판 폴더 게시 · {e}"))
}
