//! Prepare the selected version from the pinned, bounded input. Only a complete
//! staging directory is published and an existing destination is never replaced.
use super::{Files, PackManifest, Path, PathBuf};
use hbs_schema::{human_text, language::LocalizedText};
use std::{collections::BTreeSet, fs, io};
pub const INSTALL_MEMBERS_MAX: usize = 4096;
pub const INSTALL_BYTES_MAX: u64 = 256 * 1024 * 1024;

/// Why [`Files::install_to`] published nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstallRefusal {
    /// Something is at the path of this version in the user place already (`<user>\<id>\<version>`,
    /// `folder`): it is never replaced. The caller can name that folder (package REV-HINT).
    Installed { folder: PathBuf },
    /// Something is at the place of the pack in a project's pack place already
    /// (`<project>\.hbstudio\packs\<id>`, `folder`, [`Files::place_in_project`]): it is never
    /// replaced (package UXR-W3H).
    Placed { folder: PathBuf },
    /// Every other cause, in its words in both languages (package UXR-L1).
    Other(LocalizedText),
}

impl InstallRefusal {
    /// The refusal in both languages (`ux.md` 13.1). Its English is the `Display`.
    pub fn text(&self) -> LocalizedText {
        match self {
            Self::Installed { .. } => human_text!(
                "conflicts with an installed version of the pack",
                "설치된 팩 판과 충돌함"
            ),
            Self::Placed { .. } => human_text!(
                "already in the project pack location",
                "프로젝트 팩 자리에 이미 있음"
            ),
            Self::Other(why) => why.clone(),
        }
    }
}

/// The English words of the refusal, as before.
impl std::fmt::Display for InstallRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text().english)
    }
}

impl From<LocalizedText> for InstallRefusal {
    fn from(why: LocalizedText) -> Self {
        Self::Other(why)
    }
}

/// The refusal of an install over [`INSTALL_BYTES_MAX`] in all.
pub(super) fn over_total() -> LocalizedText {
    human_text!(
        "the pack install exceeds its total byte limit",
        "팩 설치가 바이트 합계 한도를 넘는다"
    )
}

/// One name of an installed path: not empty, no trailing dot or space, no control character, no
/// character Windows refuses in a name, no device name (`CON`, `COM1`, ...). The archive reader
/// checks each name of an entry with the same rule ([`super::archive`]).
pub(super) fn component(name: &str) -> bool {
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
pub(super) fn validate_manifest(manifest: &PackManifest) -> Result<(), LocalizedText> {
    if manifest.files.len() > INSTALL_MEMBERS_MAX || !component(manifest.id.as_str()) {
        return Err(human_text!(
            "the pack install list exceeds its limit or has an invalid id",
            "팩 설치 목록이 한도를 넘거나 팩 id 값이 잘못되었다"
        ));
    }
    let mut names = BTreeSet::new();
    for entry in &manifest.files {
        let name = &entry.value;
        if !name.split('/').all(component) || !names.insert(name.to_lowercase()) {
            return Err(human_text!(
                "file path that cannot be installed · {name}",
                "설치할 수 없는 파일 경로 · {name}"
            ));
        }
    }
    Ok(())
}
#[cfg(windows)]
pub(super) mod windows;
impl Files {
    /// The caller may publish only a folder which was opened with the install bounds.
    pub fn install_to(&self, user: &Path) -> Result<PathBuf, InstallRefusal> {
        self.bounded()?;
        #[cfg(windows)]
        {
            windows::publish(self, user)
        }
        #[cfg(not(windows))]
        {
            let _ = user;
            Err(no_handles())
        }
    }
    /// Places the pack in the project pack place `place` (`project_pack_place`) as
    /// `<place>\<id>`, with the checks and the publication of [`Files::install_to`]: the same
    /// install list, the same byte total, a staging folder renamed without replacing, nothing
    /// left of a failure. Something at `<place>\<id>` already is [`InstallRefusal::Placed`] and
    /// nothing is written (package UXR-W3H: a shipped template placed in a project). Placing is
    /// no permission.
    pub fn place_in_project(&self, place: &Path) -> Result<PathBuf, InstallRefusal> {
        self.bounded()?;
        #[cfg(windows)]
        {
            windows::place(self, place)
        }
        #[cfg(not(windows))]
        {
            let _ = place;
            Err(no_handles())
        }
    }
    /// The install list and the byte total of [`Files::install_to`].
    fn bounded(&self) -> Result<(), InstallRefusal> {
        validate_manifest(&self.manifest)?;
        self.members.iter().try_fold(0u64, |n, (_, f)| {
            n.checked_add(f.bytes.len() as u64)
                .filter(|n| *n <= INSTALL_BYTES_MAX)
                .ok_or_else(over_total)
        })?;
        Ok(())
    }
}
#[cfg(not(windows))]
fn no_handles() -> InstallRefusal {
    InstallRefusal::Other(human_text!(
        "installing a pack needs Windows handles",
        "팩 설치에는 Windows의 핸들이 필요하다"
    ))
}
