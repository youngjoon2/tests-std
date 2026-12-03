//! The exact manifest, script and payload files used for a native or interpreter launch.
//! On Windows guards deny replacement while an admitted process can use these paths.
use crate::{
    FoundPack, InputClass, InputError, InputFile, pack_digest, parse_toml, read_input_limited,
    read_pack_files,
};
use hbs_bench::{DriverBody, DriverDecl, PackManifest, RunSpec, decode_manifest};
use hbs_schema::Digest;
use std::{
    collections::BTreeMap,
    fs::File,
    path::{Component, Path, PathBuf},
};

#[derive(Debug)]
pub struct Files {
    folder: PathBuf,
    pub manifest: PackManifest,
    pub digest: Digest,
    members: Vec<(String, InputFile)>,
    _guards: BTreeMap<PathBuf, File>,
}
pub mod archive;
mod install;
pub use install::{INSTALL_BYTES_MAX, INSTALL_MEMBERS_MAX, InstallRefusal};
impl Files {
    pub fn read(folder: &Path) -> Result<Self, String> {
        Self::read_inner(folder, false)
    }
    /// A pack folder read with the install bounds. A `.zip` file is not a folder: an archive is
    /// read by [`archive::stage`], with its expected digest, into a folder this reads.
    pub fn for_install(folder: &Path) -> Result<Self, String> {
        if archive::is_archive(folder) {
            return Err(
                "a zip archive is not a pack folder · an archive installs with its expected digest"
                    .into(),
            );
        }
        Self::read_inner(folder, true)
    }
    pub fn members(&self) -> &[(String, InputFile)] {
        &self.members
    }
    fn read_inner(folder: &Path, installing: bool) -> Result<Self, String> {
        let mut guards = BTreeMap::new();
        pin_parents(folder, &mut guards)?;
        let manifest_path = folder.join("pack.toml");
        guards.insert(manifest_path.clone(), pin(&manifest_path, false)?);
        let source = read_input_limited(&manifest_path, None, InputClass::Manifest.limits())
            .map_err(|e| format!("pack manifest: {}", recorded(e)))?;
        let tree = parse_toml(&source.bytes).map_err(|e| format!("pack manifest syntax: {e:?}"))?;
        let decoded = decode_manifest(&tree, None);
        let manifest = decoded
            .value
            .ok_or_else(|| format!("pack declaration: {:?}", decoded.diagnostics))?;
        if installing {
            install::validate_manifest(&manifest)?;
        }
        let mut total = 0u64;
        for entry in &manifest.files {
            let member = relative(&entry.value)?;
            let absolute = folder.join(member);
            if let Some(parent) = absolute.parent() {
                pin_parents(parent, &mut guards)?;
            }
            let file = match guards.entry(absolute.clone()) {
                std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::btree_map::Entry::Vacant(entry) => {
                    entry.insert(pin(&absolute, false)?)
                }
            };
            if installing {
                total = total
                    .checked_add(file.metadata().map_err(|e| e.to_string())?.len())
                    .filter(|n| *n <= INSTALL_BYTES_MAX)
                    .ok_or("the pack install exceeds its total byte limit")?;
            }
        }
        let members = read_pack_files(
            &FoundPack {
                folder: folder.to_owned(),
                manifest: source,
            },
            &manifest,
        )
        .map_err(|errors| format!("listed pack files: {errors:?}"))?;
        let digest = pack_digest(
            &members
                .iter()
                .map(|(n, f)| (n.clone(), f.digest.clone()))
                .collect::<Vec<_>>(),
        );
        Ok(Self {
            folder: folder.to_owned(),
            manifest,
            digest,
            members,
            _guards: guards,
        })
    }
    pub fn member(&self, relative: &str) -> Result<&InputFile, String> {
        self.members
            .iter()
            .find(|(n, _)| n == relative)
            .map(|(_, f)| f)
            .ok_or_else(|| format!("file is not listed by this pack: {relative}"))
    }
    pub fn native_driver(&self, exe: &Path) -> Result<&DriverDecl, String> {
        let actual = exe.canonicalize().map_err(|e| e.to_string())?;
        let mut found = None;
        for driver in &self.manifest.drivers {
            if let DriverBody::Run(RunSpec::Program { program }) = &driver.body {
                let listed = self.member(program)?;
                if listed.path.canonicalize().map_err(|e| e.to_string())? == actual
                    && found.replace(driver).is_some()
                {
                    return Err("the running executable is declared by more than one driver".into());
                }
            }
        }
        found.ok_or("the running executable is not a listed driver of this pack".into())
    }
    pub fn folder(&self) -> &Path {
        &self.folder
    }
}
/// A trusted interpreter is outside the pack and is selected by its absolute path.
#[derive(Debug)]
pub struct Interpreter {
    _guards: BTreeMap<PathBuf, File>,
}
impl Interpreter {
    pub fn pin(exe: &Path) -> Result<Self, String> {
        if !exe
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.eq_ignore_ascii_case("exe"))
        {
            return Err("interpreter needs a native executable".into());
        }
        let parent = exe.parent().ok_or("interpreter has no directory")?;
        let mut guards = BTreeMap::new();
        pin_parents(parent, &mut guards)?;
        guards.insert(exe.to_owned(), pin(exe, false)?);
        Ok(Self { _guards: guards })
    }
}
/// Hold a vendor library and its path by handle, then verify the bytes against
/// the digest declared in the admitted driver pack. Never search a DLL path.
pub struct VendorLibrary {
    path: PathBuf,
    _guards: BTreeMap<PathBuf, File>,
}
impl VendorLibrary {
    pub fn pin(path: &Path, expected: &Digest) -> Result<Self, String> {
        if !path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.eq_ignore_ascii_case("dll"))
        {
            return Err("expected an absolute DLL path".into());
        }
        let mut guards = BTreeMap::new();
        pin_parents(path.parent().ok_or("library has no parent")?, &mut guards)?;
        guards.insert(path.to_owned(), pin(path, false)?);
        read_input_limited(path, Some(expected), crate::PACK_PAYLOAD_LIMITS)
            .map_err(|e| format!("vendor DLL identity: {}", recorded(e)))?;
        Ok(Self {
            path: path.to_owned(),
            _guards: guards,
        })
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
}
/// The form a failed read has in these English words (`pack manifest: …`, `vendor DLL
/// identity: …`): the error's `Debug` form as it was before package FU-LIM made an exceeded
/// limit a value, so a limit is the `detail` of a `Read` with its English words. The words reach
/// a run's record (a code command's `code-host-unavailable` subject, what a driver says of its
/// failed start), whose bytes FU-LIM keeps (its judgment 1).
fn recorded(error: InputError) -> String {
    let error = match error {
        InputError::Limit { path, exceeded } => InputError::Read {
            path,
            detail: exceeded.to_string(),
        },
        error => error,
    };
    format!("{error:?}")
}
fn relative(text: &str) -> Result<&Path, String> {
    if text.is_empty()
        || text.contains(['\\', ':'])
        || text.split('/').any(|p| matches!(p, "" | "." | ".."))
    {
        return Err("pack file needs a confined, relative path".into());
    }
    Ok(Path::new(text))
}
fn pin_parents(folder: &Path, guards: &mut BTreeMap<PathBuf, File>) -> Result<(), String> {
    if !folder.is_absolute()
        || folder
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::CurDir))
    {
        return Err("pack location must be absolute and contain no relative components".into());
    }
    for parent in folder.ancestors().collect::<Vec<_>>().into_iter().rev() {
        if !guards.contains_key(parent) {
            guards.insert(parent.to_owned(), pin(parent, true)?);
        }
    }
    Ok(())
}
#[cfg(windows)]
fn pin(path: &Path, directory: bool) -> Result<File, String> {
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    // FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES, FILE_SHARE_READ/WRITE, FILE_FLAG_OPEN_REPARSE_POINT
    // and FILE_FLAG_BACKUP_SEMANTICS. Files retain read access and deny writers.
    let file = std::fs::OpenOptions::new()
        .access_mode(if directory { 0x81 } else { 0x8000_0000 })
        .share_mode(if directory { 3 } else { 1 })
        .custom_flags(0x0020_0000 | 0x0200_0000)
        .open(path)
        .map_err(|e| format!("pin pack path: {e}"))?;
    let meta = file.metadata().map_err(|e| e.to_string())?;
    if meta.file_attributes() & 0x400 != 0
        || (directory && !meta.is_dir())
        || (!directory && !meta.is_file())
    {
        return Err("linked or unexpected pack path kind".into());
    }
    Ok(file)
}
#[cfg(not(windows))]
fn pin(_: &Path, _: bool) -> Result<File, String> {
    Err("pinned native pack launch needs Windows file sharing".into())
}
