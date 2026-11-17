use super::*;
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Path,
};

pub fn known_folders() -> SettingsLocations {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Shell::{FOLDERID_LocalAppData, FOLDERID_RoamingAppData};
        SettingsLocations {
            settings_directory: known_folder(&FOLDERID_RoamingAppData)
                .map(|path| path.join("hbstudio")),
            local_app_data: known_folder(&FOLDERID_LocalAppData),
        }
    }
    #[cfg(not(windows))]
    {
        let problem = SettingsProblem::location("Windows known folder API를 사용할 수 없음");
        SettingsLocations {
            settings_directory: Err(problem.clone()),
            local_app_data: Err(problem),
        }
    }
}
#[cfg(windows)]
fn known_folder(id: &windows::core::GUID) -> Result<PathBuf, SettingsProblem> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows::Win32::{
        System::Com::CoTaskMemFree,
        UI::Shell::{KF_FLAG_DONT_VERIFY, SHGetKnownFolderPath},
    };
    // SAFETY: API allocates a terminated UTF-16 string; copy before freeing it
    // with CoTaskMemFree. DONT_VERIFY avoids directory creation/access probing.
    // https://learn.microsoft.com/windows/win32/api/shlobj_core/nf-shlobj_core-shgetknownfolderpath
    let value = unsafe { SHGetKnownFolderPath(id, KF_FLAG_DONT_VERIFY, None) }
        .map_err(|e| SettingsProblem::location(e.to_string()))?;
    let path = unsafe { PathBuf::from(OsString::from_wide(value.as_wide())) };
    unsafe { CoTaskMemFree(Some(value.0.cast())) };
    if path.is_absolute() {
        Ok(path)
    } else {
        Err(SettingsProblem::location("known folder가 절대 경로가 아님"))
    }
}
fn io_error(operation: &str, path: &Path, error: std::io::Error) -> SettingsProblem {
    SettingsProblem::new(
        ProblemKind::Io,
        format!(
            "{operation}: {}: {error} (OS {:?})",
            path.display(),
            error.raw_os_error()
        ),
    )
}
fn check_path(path: &Path) -> Result<(), SettingsProblem> {
    if path.to_str().is_some_and(document::valid_path) {
        Ok(())
    } else {
        Err(SettingsProblem::new(
            ProblemKind::InvalidPath,
            format!("절대 경로 형식 오류: {}", path.display()),
        ))
    }
}
fn ordinary(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.is_file() && metadata.file_attributes() & 0x400 == 0
    }
    #[cfg(not(windows))]
    {
        metadata.is_file() && !metadata.file_type().is_symlink()
    }
}
fn read_open(path: &Path) -> Result<File, SettingsProblem> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // No BACKUP_SEMANTICS: ordinary ACL checks also when backup privilege is enabled.
        options.share_mode(7).custom_flags(0x00200000); // OPEN_REPARSE_POINT
    }
    options.open(path).map_err(|e| io_error("읽기", path, e))
}
pub(super) fn read(path: &Path) -> Result<Option<Vec<u8>>, SettingsProblem> {
    check_path(path)?;
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            // Windows also reports PATH_NOT_FOUND when an ancestor is a file.
            // Distinguish that error from a genuinely absent settings directory.
            for parent in path.ancestors().skip(1) {
                match fs::metadata(parent) {
                    Ok(metadata) if metadata.is_dir() => break,
                    Ok(_) => {
                        return Err(SettingsProblem::new(
                            ProblemKind::Io,
                            format!("설정 폴더의 조상이 폴더가 아님: {}", parent.display()),
                        ));
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                    Err(error) => return Err(io_error("설정 폴더 확인", parent, error)),
                }
            }
            return Ok(None);
        }
        Err(e) => return Err(io_error("파일 정보", path, e)),
    };
    if !ordinary(&metadata) {
        return Err(SettingsProblem::new(
            ProblemKind::NotFile,
            "설정 파일 자리가 일반 파일이 아님(폴더·링크 포함)",
        ));
    }
    let file = read_open(path)?;
    let actual = file
        .metadata()
        .map_err(|e| io_error("열린 파일 정보", path, e))?;
    if !ordinary(&actual) {
        return Err(SettingsProblem::new(
            ProblemKind::NotFile,
            "열린 설정 파일이 일반 파일이 아님",
        ));
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows::Win32::{
            Foundation::HANDLE,
            Storage::FileSystem::{BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle},
        };
        let mut information = BY_HANDLE_FILE_INFORMATION::default();
        // SAFETY: file owns a live handle, and the stack structure is writable.
        unsafe { GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &mut information) }
            .map_err(|e| SettingsProblem::new(ProblemKind::Io, format!("설정 파일 정보: {e}")))?;
        if information.nNumberOfLinks > 1 {
            return Err(SettingsProblem::new(
                ProblemKind::NotFile,
                "설정 파일에 hard link가 여럿 있음",
            ));
        }
    }
    if actual.len() > MAX_SETTINGS_BYTES as u64 {
        return Err(SettingsProblem::new(
            ProblemKind::TooLarge,
            "설정 파일 상한 1 MiB 초과",
        ));
    }
    let mut bytes = Vec::new();
    file.take(MAX_SETTINGS_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| io_error("읽기", path, e))?;
    if bytes.len() > MAX_SETTINGS_BYTES {
        return Err(SettingsProblem::new(
            ProblemKind::TooLarge,
            "설정 파일 상한 1 MiB 초과",
        ));
    }
    Ok(Some(bytes))
}

pub(super) enum WriteResult {
    Saved,
    Conflict,
    Failed(SettingsProblem),
}
pub(super) fn write(path: &Path, expected: &Option<Vec<u8>>, bytes: &[u8]) -> WriteResult {
    match read(path) {
        Ok(current) if &current != expected => return WriteResult::Conflict,
        Err(problem) if matches!(problem.kind, ProblemKind::NotFile | ProblemKind::TooLarge) => {
            return WriteResult::Conflict;
        }
        Err(problem) => return WriteResult::Failed(problem),
        _ => {}
    }
    match write_inner(path, expected, bytes) {
        Ok(result) => result,
        Err(problem) => WriteResult::Failed(problem),
    }
}
fn write_inner(
    path: &Path,
    expected: &Option<Vec<u8>>,
    bytes: &[u8],
) -> Result<WriteResult, SettingsProblem> {
    if let Ok(metadata) = fs::symlink_metadata(path)
        && metadata.permissions().readonly()
    {
        return Err(SettingsProblem::new(
            ProblemKind::Io,
            "설정 파일이 읽기 전용임",
        ));
    }
    let Some(parent) = path.parent() else {
        return Err(SettingsProblem::new(
            ProblemKind::InvalidPath,
            "설정 폴더가 없음",
        ));
    };
    fs::create_dir_all(parent).map_err(|e| io_error("폴더 만들기", parent, e))?;
    let temp = temporary_path(parent)?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(0).custom_flags(0); // no backup intent on writes either
    }
    let mut file = options
        .open(&temp)
        .map_err(|e| io_error("임시 파일 만들기", &temp, e))?;
    let prepared = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result: Result<WriteResult, SettingsProblem> = (|| {
        prepared.map_err(|e| io_error("임시 파일 쓰기", &temp, e))?;
        if &read(path)? != expected {
            return Ok(WriteResult::Conflict);
        }
        // Same-directory rename publishes the complete file; failure leaves the
        // original target intact. No delete-then-rename and no fallback path.
        fs::rename(&temp, path).map_err(|e| io_error("설정 파일 교체", path, e))?;
        Ok(WriteResult::Saved)
    })();
    if !matches!(result, Ok(WriteResult::Saved))
        && let Err(cleanup) = fs::remove_file(&temp)
    {
        let cause = match &result {
            Err(problem) => problem.description(),
            _ => "파일이 밖에서 바뀜".into(),
        };
        return Err(SettingsProblem::new(
            ProblemKind::Io,
            format!(
                "{cause}; 임시 파일 정리 실패: {}: {cleanup}",
                temp.display()
            ),
        ));
    }
    result
}
fn temporary_path(parent: &Path) -> Result<PathBuf, SettingsProblem> {
    #[cfg(windows)]
    {
        // SAFETY: no pointer arguments; a fresh OS GUID does not access settings.
        let id = unsafe { windows::Win32::System::Com::CoCreateGuid() }
            .map_err(|e| SettingsProblem::new(ProblemKind::Io, e.to_string()))?;
        Ok(parent.join(format!(".settings-{id:?}.tmp")))
    }
    #[cfg(not(windows))]
    {
        let _ = parent;
        Err(SettingsProblem::new(
            ProblemKind::Io,
            "Windows 파일 저장만 지원함",
        ))
    }
}
pub(super) fn observe_paths(
    snapshot: &mut SettingsSnapshot,
    locations: &SettingsLocations,
    only: Option<SettingKey>,
) {
    for (i, key) in SettingKey::PATHS.into_iter().enumerate() {
        if only.is_some_and(|changed| changed != key) {
            continue;
        }
        let (path, default_location) = match snapshot.item(key) {
            ItemState::Loading => {
                snapshot.paths[i] = PathState::Checking;
                continue;
            }
            ItemState::Invalid { .. } | ItemState::FileError(_) => {
                snapshot.paths[i] = PathState::Unavailable {
                    path: None,
                    reason: "설정 오류".into(),
                };
                continue;
            }
            ItemState::Empty if key == SettingKey::Hilbench => match &locations.local_app_data {
                Ok(root) => (root.join("hilbench").join("bin").join("hilbench.exe"), true),
                Err(problem) => {
                    snapshot.paths[i] = PathState::Unavailable {
                        path: None,
                        reason: format!("기본 위치를 알 수 없음: {problem}"),
                    };
                    continue;
                }
            },
            ItemState::Value(SettingValue::Path(path)) => (PathBuf::from(path), false),
            _ => {
                snapshot.paths[i] = PathState::Unavailable {
                    path: None,
                    reason: "비어 있음".into(),
                };
                continue;
            }
        };
        let extension = if key == SettingKey::CodexEntry {
            "js"
        } else {
            "exe"
        };
        let reason = if !path
            .extension()
            .is_some_and(|value| value.eq_ignore_ascii_case(extension))
        {
            Some(format!(".{extension} 파일만 허용 · .cmd/.bat 실행 안 함"))
        } else {
            match fs::symlink_metadata(&path) {
                Ok(metadata) if ordinary(&metadata) => None,
                Ok(_) => Some("일반 파일이 아님(폴더·링크 포함)".into()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(
                    if default_location {
                        "기본 위치에 없음"
                    } else {
                        "파일 없음"
                    }
                    .into(),
                ),
                Err(e) => Some(e.to_string()),
            }
        };
        snapshot.paths[i] = match reason {
            Some(reason) => PathState::Unavailable {
                path: Some(path),
                reason,
            },
            None => PathState::FilePresent {
                path,
                default_location,
            },
        };
    }
}
