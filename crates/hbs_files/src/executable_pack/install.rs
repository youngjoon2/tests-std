//! Prepare the selected version from the pinned, bounded input. Only a complete
//! staging directory is published and an existing destination is never replaced.
use super::{Files, PackManifest, Path, PathBuf};
use std::{collections::BTreeSet, fs, io};
pub const INSTALL_MEMBERS_MAX: usize = 4096;
pub const INSTALL_BYTES_MAX: u64 = 256 * 1024 * 1024;

fn component(name: &str) -> bool {
    let base = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    !(name.is_empty()
        || name.ends_with(['.', ' '])
        || name
            .chars()
            .any(|c| c.is_control() || "<>:\"/\\|?*".contains(c))
        || matches!(
            base.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        )
        || ["COM", "LPT"].iter().any(|prefix| {
            base.strip_prefix(prefix).is_some_and(|n| {
                matches!(
                    n,
                    "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        }))
}
pub(super) fn validate_manifest(manifest: &PackManifest) -> Result<(), String> {
    if manifest.files.len() > INSTALL_MEMBERS_MAX || !component(manifest.id.as_str()) {
        return Err("팩 설치 목록 상한 또는 id 오류".into());
    }
    let mut names = BTreeSet::new();
    for entry in &manifest.files {
        let name = &entry.value;
        if !name.split('/').all(component) || !names.insert(name.to_lowercase()) {
            return Err(format!("설치할 수 없는 파일 경로 · {name}"));
        }
    }
    Ok(())
}
#[cfg(windows)]
mod windows;
impl Files {
    /// The caller may publish only a folder which was opened with the install bounds.
    pub fn install_to(&self, user: &Path) -> Result<PathBuf, String> {
        validate_manifest(&self.manifest)?;
        self.members.iter().try_fold(0u64, |n, (_, f)| {
            n.checked_add(f.bytes.len() as u64)
                .filter(|n| *n <= INSTALL_BYTES_MAX)
                .ok_or("팩 설치 전체 바이트 상한 초과")
        })?;
        #[cfg(windows)]
        {
            windows::publish(self, user)
        }
        #[cfg(not(windows))]
        {
            let _ = user;
            Err("팩 설치에는 Windows 핸들이 필요함".into())
        }
    }
}
