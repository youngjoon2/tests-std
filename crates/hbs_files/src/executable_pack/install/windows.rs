use super::*;
use crate::executable_pack::{os, pin, pin_parents};
use ::windows::Win32::{
    Foundation::HANDLE,
    Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, FILE_DISPOSITION_INFO, FileDispositionInfo,
        GetFileInformationByHandle, SetFileInformationByHandle,
    },
};
use hbs_schema::{human_text, language::LocalizedText};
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

fn directory(path: &Path, held: &mut BTreeMap<PathBuf, File>) -> Result<(), LocalizedText> {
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
            Err(e) => return Err(os(e)),
        },
        Err(e) => return Err(os(e)),
    }
    pin_parents(path, held)
}
/// A file or folder's identity on its volume: the volume, the file index and the creation time.
/// The pack archive's staging ([crate::executable_pack::archive]) removes by it too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::executable_pack) struct Identity(u32, u32, u32, u64);
pub(in crate::executable_pack) fn identity(file: &File) -> Result<Identity, LocalizedText> {
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: the borrowed file stays open for the call and info accepts the complete result.
    unsafe { GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &mut info) }.map_err(os)?;
    Ok(Identity(
        info.dwVolumeSerialNumber,
        info.nFileIndexHigh,
        info.nFileIndexLow,
        file.metadata().map_err(os)?.creation_time(),
    ))
}
pub(in crate::executable_pack) fn dispose(file: File) -> Result<(), LocalizedText> {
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
    .map_err(os)
}
fn guarded(path: &Path, directory: bool) -> Result<File, LocalizedText> {
    let file = OpenOptions::new()
        .access_mode(0x10080)
        .share_mode(3)
        .custom_flags(0x02200000)
        .open(path)
        .map_err(os)?;
    let meta = file.metadata().map_err(os)?;
    if meta.file_attributes() & 0x400 != 0
        || (directory && !meta.is_dir())
        || (!directory && !meta.is_file())
    {
        return Err(human_text!(
            "the install staging path changed",
            "설치 준비 경로가 바뀌었다"
        ));
    }
    Ok(file)
}
fn inventory(scratch: &Path, known: &BTreeMap<PathBuf, bool>) -> Result<(), LocalizedText> {
    let mut pending = vec![scratch.to_path_buf()];
    let mut count = 0;
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(dir).map_err(os)? {
            let path = entry.map_err(os)?.path();
            match known.get(&path) {
                Some(true) => pending.push(path),
                Some(false) => {}
                None => {
                    return Err(human_text!(
                        "a staged install file that is not listed",
                        "설치 준비에 나열되지 않은 파일이 있다"
                    ));
                }
            }
            count += 1;
        }
    }
    if count != known.len() {
        return Err(human_text!(
            "a staged install file is missing",
            "설치 준비의 파일 하나가 없다"
        ));
    }
    Ok(())
}
/// The refusal of a cleanup that failed after `reason`: a staged file could not be removed.
fn cleaning_file(reason: &LocalizedText, error: &LocalizedText) -> LocalizedText {
    human_text!(
        |lang| "{} · cleaning up a staged file {}",
        "{} · 준비한 파일을 정리하지 못함 · {}",
        reason.text(lang),
        error.text(lang)
    )
}
/// The refusal of a pack place that is no absolute path without `..`.
fn absolute(place: &Path, refusal: LocalizedText) -> Result<(), InstallRefusal> {
    if !place.is_absolute()
        || place
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(refusal.into());
    }
    Ok(())
}
pub(super) fn publish(files: &Files, user: &Path) -> Result<PathBuf, InstallRefusal> {
    absolute(
        user,
        human_text!(
            "the user pack location must be an absolute path",
            "사용자 팩 자리는 절대 경로여야 한다"
        ),
    )?;
    let base = user.parent().ok_or_else(|| {
        human_text!(
            "the user pack location has no parent path",
            "사용자 팩 자리에 상위 경로가 없다"
        )
    })?;
    let mut held = BTreeMap::new();
    directory(user, &mut held)?;
    let id = user.join(files.manifest.id.as_str());
    directory(&id, &mut held)?;
    let v = files.manifest.version;
    let target = id.join(format!("{}.{}.{}", v.major, v.minor, v.patch));
    match fs::symlink_metadata(&target) {
        Ok(_) => return Err(InstallRefusal::Installed { folder: target }),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(os(e).into()),
    }
    stage_and_rename(files, base, &target, held)
}
/// The project pack place's publication (package UXR-W3H): `<place>\<id>`, staged beside the
/// place (in its parent, `.hbstudio`) as an install is staged beside the user pack place.
pub(super) fn place(files: &Files, place: &Path) -> Result<PathBuf, InstallRefusal> {
    absolute(
        place,
        human_text!(
            "the project pack location must be an absolute path",
            "프로젝트 팩 자리는 절대 경로여야 한다"
        ),
    )?;
    let base = place.parent().ok_or_else(|| {
        human_text!(
            "the project pack location has no parent path",
            "프로젝트 팩 자리에 상위 경로가 없다"
        )
    })?;
    let mut held = BTreeMap::new();
    directory(place, &mut held)?;
    let target = place.join(files.manifest.id.as_str());
    match fs::symlink_metadata(&target) {
        Ok(_) => return Err(InstallRefusal::Placed { folder: target }),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(os(e).into()),
    }
    stage_and_rename(files, base, &target, held)
}
/// Writes every listed file into a staging folder in `base` and renames it to `target` without
/// replacing; a failure removes what it made. `held` pins the parents of `target` until the end.
fn stage_and_rename(
    files: &Files,
    base: &Path,
    target: &Path,
    held: BTreeMap<PathBuf, File>,
) -> Result<PathBuf, InstallRefusal> {
    let scratch = base.join(format!(
        ".hbs-install-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&scratch).map_err(os)?;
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
                    fs::create_dir(&path).map_err(os)?;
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
                .map_err(os)?;
            owned.push((path.clone(), false, identity(&out)?));
            known.insert(path, false);
            out.write_all(&member.bytes)
                .and_then(|_| out.sync_all())
                .map_err(os)?;
            handles.push(out);
        }
        inventory(&scratch, &known)
    })();
    // The Windows directory rename requires its descendants to be closed.
    drop(handles);
    if let Err(reason) = prepared.and_then(|()| {
        crate::rename_handle_no_replace(&stage, target).map_err(|e| {
            human_text!(
                |lang| "publishing the pack version folder · {}",
                "팩 판 폴더를 게시하지 못함 · {}",
                hbs_schema::language::RawSource::Os.marked_in(lang, &e.to_string())
            )
        })
    }) {
        for (path, dir, id) in owned.into_iter().rev() {
            let mut ancestors = Vec::new();
            let parent = path
                .parent()
                .ok_or_else(|| human_text!("no pack path", "팩 경로 없음"))?;
            let relative = parent.strip_prefix(&scratch).map_err(|_| {
                human_text!(
                    "a staged path outside the staging folder",
                    "준비 폴더 밖의 준비 경로"
                )
            })?;
            let mut at = scratch.clone();
            for part in relative.components() {
                at.push(part);
                ancestors.push(pin(&at, true)?);
            }
            let child = guarded(&path, dir).map_err(|e| cleaning_file(&reason, &e))?;
            if identity(&child)? != id {
                return Err(human_text!(
                    |lang| "{} · a staged file changed",
                    "{} · 준비한 파일이 바뀌었다",
                    reason.text(lang)
                )
                .into());
            }
            dispose(child).map_err(|e| cleaning_file(&reason, &e))?;
        }
        dispose(stage).map_err(|e| {
            human_text!(
                |lang| "{} · cleaning up a staging folder {}",
                "{} · 준비 폴더를 정리하지 못함 · {}",
                reason.text(lang),
                e.text(lang)
            )
        })?;
        return Err(reason.into());
    }
    drop(held);
    Ok(target.to_path_buf())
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
