//! Prepare the selected version from the pinned, bounded input. Only a complete
//! staging directory is published and an existing destination is never replaced.
use super::{Files, PackManifest, Path, PathBuf};
use std::{collections::BTreeSet, fs, io};
pub const INSTALL_MEMBERS_MAX: usize = 4096;
pub const INSTALL_BYTES_MAX: u64 = 256 * 1024 * 1024;

/// Why [`Files::install_to`] published nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstallRefusal {
    /// Something is at the path of this version in the user place already (`<user>\<id>\<version>`,
    /// `folder`): it is never replaced. The caller can name that folder (package REV-HINT).
    Installed { folder: PathBuf },
    /// Every other cause, in its words.
    Other(String),
}

impl std::fmt::Display for InstallRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Installed { .. } => {
                f.write_str("conflicts with an installed version of the pack")
            }
            Self::Other(why) => f.write_str(why),
        }
    }
}

impl From<String> for InstallRefusal {
    fn from(why: String) -> Self {
        Self::Other(why)
    }
}

impl From<&str> for InstallRefusal {
    fn from(why: &str) -> Self {
        Self::Other(why.to_owned())
    }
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
pub(super) fn validate_manifest(manifest: &PackManifest) -> Result<(), String> {
    if manifest.files.len() > INSTALL_MEMBERS_MAX || !component(manifest.id.as_str()) {
        return Err("the pack install list exceeds its limit or has an invalid id".into());
    }
    let mut names = BTreeSet::new();
    for entry in &manifest.files {
        let name = &entry.value;
        if !name.split('/').all(component) || !names.insert(name.to_lowercase()) {
            return Err(format!("file path that cannot be installed · {name}"));
        }
    }
    Ok(())
}
#[cfg(windows)]
pub(super) mod windows;
impl Files {
    /// The caller may publish only a folder which was opened with the install bounds.
    pub fn install_to(&self, user: &Path) -> Result<PathBuf, InstallRefusal> {
        validate_manifest(&self.manifest)?;
        self.members.iter().try_fold(0u64, |n, (_, f)| {
            n.checked_add(f.bytes.len() as u64)
                .filter(|n| *n <= INSTALL_BYTES_MAX)
                .ok_or("the pack install exceeds its total byte limit")
        })?;
        #[cfg(windows)]
        {
            windows::publish(self, user)
        }
        #[cfg(not(windows))]
        {
            let _ = user;
            Err("installing a pack needs Windows handles".into())
        }
    }
}
