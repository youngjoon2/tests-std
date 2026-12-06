//! The exact manifest, script and payload files used for a native or interpreter launch.
//! On Windows guards deny replacement while an admitted process can use these paths.
//!
//! Every refusal is in both languages (`ux.md` 13.1, package UXR-L1): the `_paired` functions
//! give the pair, and the functions of before give its English words, whose bytes are as before
//! where the words reach a run's record (a driver's words of its failed start, a code command's
//! `code-host-unavailable` subject). The system's words of a failed call stand after the raw
//! marker (the private `os`).
use crate::{
    FoundPack, InputClass, InputError, InputFile, pack_digest, parse_toml, read_input_limited,
};
use hbs_bench::{DriverBody, DriverDecl, PackManifest, RunSpec, decode_manifest};
use hbs_catalog::PartProblem;
use hbs_schema::{
    Digest, human_text,
    language::{Language, LocalizedText},
};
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
        Self::read_paired(folder).map_err(english)
    }
    /// [`Files::read`] with the refusal in both languages.
    pub fn read_paired(folder: &Path) -> Result<Self, LocalizedText> {
        Self::read_inner(folder, false)
    }
    /// A pack folder read with the install bounds. A `.zip` file is not a folder: an archive is
    /// read by [`archive::stage`], with its expected digest, into a folder this reads.
    pub fn for_install(folder: &Path) -> Result<Self, String> {
        Self::for_install_paired(folder).map_err(english)
    }
    /// [`Files::for_install`] with the refusal in both languages.
    pub fn for_install_paired(folder: &Path) -> Result<Self, LocalizedText> {
        if archive::is_archive(folder) {
            return Err(human_text!(
                "a zip archive is not a pack folder · an archive installs with its expected digest",
                "zip 아카이브는 팩 폴더가 아니다 · 아카이브는 기대 다이제스트와 함께 설치한다"
            ));
        }
        Self::read_inner(folder, true)
    }
    pub fn members(&self) -> &[(String, InputFile)] {
        &self.members
    }
    fn read_inner(folder: &Path, installing: bool) -> Result<Self, LocalizedText> {
        let mut guards = BTreeMap::new();
        pin_parents(folder, &mut guards)?;
        let manifest_path = folder.join("pack.toml");
        guards.insert(manifest_path.clone(), pin(&manifest_path, false)?);
        let source = read_input_limited(&manifest_path, None, InputClass::Manifest.limits())
            .map_err(|e| {
                let korean = e.message_in(Language::Korean);
                LocalizedText {
                    english: format!("pack manifest: {}", recorded(e)),
                    korean: format!("팩 매니페스트: {korean}"),
                }
            })?;
        let tree = parse_toml(&source.bytes).map_err(|e| LocalizedText {
            // The English keeps its bytes of before (the error's `Debug` form).
            english: format!("pack manifest syntax: {e:?}"),
            korean: format!(
                "팩 매니페스트 문법 오류: {}",
                e.message_in(Language::Korean)
            ),
        })?;
        let decoded = decode_manifest(&tree, None);
        let manifest = decoded.value.ok_or_else(|| LocalizedText {
            // The English keeps its bytes of before (the findings' `Debug` form).
            english: format!("pack declaration: {:?}", decoded.diagnostics),
            korean: format!(
                "팩 선언: {}",
                decoded
                    .diagnostics
                    .iter()
                    .map(|d| format!(
                        "{}[{}] {}",
                        d.severity.as_str(),
                        d.kind.0,
                        d.message_in(Language::Korean)
                    ))
                    .collect::<Vec<_>>()
                    .join("; ")
            ),
        })?;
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
                    .checked_add(file.metadata().map_err(os)?.len())
                    .filter(|n| *n <= INSTALL_BYTES_MAX)
                    .ok_or_else(install::over_total)?;
            }
        }
        let members = crate::load::read_pack_files_paired(
            &FoundPack {
                folder: folder.to_owned(),
                manifest: source,
            },
            &manifest,
            Language::English,
        )
        .map_err(|(problems, unreadable)| LocalizedText {
            // The English keeps its bytes of before (the problems' `Debug` form).
            english: format!("listed pack files: {problems:?}"),
            korean: format!(
                "나열된 팩 파일: {}",
                listed_problems_korean(&problems, &unreadable)
            ),
        })?;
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
        self.member_paired(relative).map_err(english)
    }
    /// [`Files::member`] with the refusal in both languages.
    pub fn member_paired(&self, relative: &str) -> Result<&InputFile, LocalizedText> {
        self.members
            .iter()
            .find(|(n, _)| n == relative)
            .map(|(_, f)| f)
            .ok_or_else(|| {
                human_text!(
                    "file is not listed by this pack: {relative}",
                    "이 팩이 나열하지 않은 파일: {relative}"
                )
            })
    }
    pub fn native_driver(&self, exe: &Path) -> Result<&DriverDecl, String> {
        self.native_driver_paired(exe).map_err(english)
    }
    /// [`Files::native_driver`] with the refusal in both languages.
    pub fn native_driver_paired(&self, exe: &Path) -> Result<&DriverDecl, LocalizedText> {
        let actual = exe.canonicalize().map_err(os)?;
        let mut found = None;
        for driver in &self.manifest.drivers {
            if let DriverBody::Run(RunSpec::Program { program }) = &driver.body {
                let listed = self.member_paired(program)?;
                if listed.path.canonicalize().map_err(os)? == actual
                    && found.replace(driver).is_some()
                {
                    return Err(human_text!(
                        "the running executable is declared by more than one driver",
                        "실행 중인 실행 파일을 드라이버 둘 이상이 선언한다"
                    ));
                }
            }
        }
        found.ok_or_else(|| {
            human_text!(
                "the running executable is not a listed driver of this pack",
                "실행 중인 실행 파일은 이 팩이 나열한 드라이버가 아니다"
            )
        })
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
        Self::pin_paired(exe).map_err(english)
    }
    /// [`Interpreter::pin`] with the refusal in both languages.
    pub fn pin_paired(exe: &Path) -> Result<Self, LocalizedText> {
        if !exe
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.eq_ignore_ascii_case("exe"))
        {
            return Err(human_text!(
                "interpreter needs a native executable",
                "인터프리터는 네이티브 실행 파일이어야 한다"
            ));
        }
        let parent = exe.parent().ok_or_else(|| {
            human_text!("interpreter has no directory", "인터프리터에 폴더가 없다")
        })?;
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
        Self::pin_paired(path, expected).map_err(english)
    }
    /// [`VendorLibrary::pin`] with the refusal in both languages.
    pub fn pin_paired(path: &Path, expected: &Digest) -> Result<Self, LocalizedText> {
        if !path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.eq_ignore_ascii_case("dll"))
        {
            return Err(human_text!(
                "expected an absolute DLL path",
                "DLL의 절대 경로가 필요하다"
            ));
        }
        let mut guards = BTreeMap::new();
        let parent = path
            .parent()
            .ok_or_else(|| human_text!("library has no parent", "라이브러리에 상위 폴더가 없다"))?;
        pin_parents(parent, &mut guards)?;
        guards.insert(path.to_owned(), pin(path, false)?);
        read_input_limited(path, Some(expected), crate::PACK_PAYLOAD_LIMITS).map_err(|e| {
            let korean = e.message_in(Language::Korean);
            LocalizedText {
                english: format!("vendor DLL identity: {}", recorded(e)),
                korean: format!("벤더 DLL 신원: {korean}"),
            }
        })?;
        Ok(Self {
            path: path.to_owned(),
            _guards: guards,
        })
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
}
/// The English words of a pair, for the functions that answer in English (`String`).
fn english(text: LocalizedText) -> String {
    text.english
}
/// The system's words of a failed call, after the raw marker (`ux.md` 13.1): `OS raw text: …` /
/// `운영체제 원문: …`. The words themselves are as the system gave them.
pub(crate) fn os(error: impl std::fmt::Display) -> LocalizedText {
    LocalizedText::raw_marked(hbs_schema::language::RawSource::Os, &error.to_string())
}
/// The form a failed read has in these English words (`pack manifest: …`, `vendor DLL
/// identity: …`): the error's `Debug` form as it was before package FU-LIM made an exceeded
/// limit a value, so a limit is the `detail` of a `Read` with its English words. The words reach
/// a run's record (a code command's `code-host-unavailable` subject, what a driver says of its
/// failed start), whose bytes FU-LIM keeps (its judgment 1). The Korean words of the same error
/// are its [`InputError::message_in`].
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
/// The Korean words of the problems of a pack's listed files: each file with why, the detail
/// of an unreadable one from `unreadable` (in their order).
fn listed_problems_korean(problems: &[PartProblem], unreadable: &[LocalizedText]) -> String {
    let mut details = unreadable.iter();
    problems
        .iter()
        .map(|problem| match problem {
            PartProblem::Missing { file } => format!("{file}: 없음"),
            PartProblem::Linked { file } => format!("{file}: 링크라서 따라가지 않음"),
            PartProblem::Unreadable { file, detail } => match details.next() {
                Some(paired) => format!("{file}: 읽지 못함 · {}", paired.korean),
                // Each unreadable problem has its pair; this is never taken.
                None => format!(
                    "{file}: 읽지 못함 · {}",
                    hbs_schema::language::RawSource::Os
                        .marked_in(hbs_schema::language::Language::Korean, detail)
                ),
            },
            PartProblem::NotText {
                file, valid_up_to, ..
            } => format!("{file}: {valid_up_to}바이트 뒤가 UTF-8이 아님"),
            PartProblem::NotToml { file, detail, .. } => {
                format!(
                    "{file}: TOML 문법 오류 · {}",
                    hbs_schema::language::RawSource::Parser
                        .marked_in(hbs_schema::language::Language::Korean, detail)
                )
            }
            PartProblem::Manifest { diagnostics, .. } => {
                format!("pack.toml: 진단 {}개", diagnostics.len())
            }
            PartProblem::Findings {
                file, diagnostics, ..
            } => format!("{file}: 진단 {}개", diagnostics.len()),
        })
        .collect::<Vec<_>>()
        .join("; ")
}
fn relative(text: &str) -> Result<&Path, LocalizedText> {
    if text.is_empty()
        || text.contains(['\\', ':'])
        || text.split('/').any(|p| matches!(p, "" | "." | ".."))
    {
        return Err(human_text!(
            "pack file needs a confined, relative path",
            "팩 파일에는 팩 폴더 안의 상대 경로가 필요하다"
        ));
    }
    Ok(Path::new(text))
}
fn pin_parents(folder: &Path, guards: &mut BTreeMap<PathBuf, File>) -> Result<(), LocalizedText> {
    if !folder.is_absolute()
        || folder
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::CurDir))
    {
        return Err(human_text!(
            "pack location must be absolute and contain no relative components",
            "팩 자리는 절대 경로여야 하고 상대 성분이 없어야 한다"
        ));
    }
    for parent in folder.ancestors().collect::<Vec<_>>().into_iter().rev() {
        if !guards.contains_key(parent) {
            guards.insert(parent.to_owned(), pin(parent, true)?);
        }
    }
    Ok(())
}
#[cfg(windows)]
fn pin(path: &Path, directory: bool) -> Result<File, LocalizedText> {
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    // FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES, FILE_SHARE_READ/WRITE, FILE_FLAG_OPEN_REPARSE_POINT
    // and FILE_FLAG_BACKUP_SEMANTICS. Files retain read access and deny writers.
    let file = std::fs::OpenOptions::new()
        .access_mode(if directory { 0x81 } else { 0x8000_0000 })
        .share_mode(if directory { 3 } else { 1 })
        .custom_flags(0x0020_0000 | 0x0200_0000)
        .open(path)
        .map_err(|e| {
            human_text!(
                |lang| "pin pack path · {}",
                "팩 경로를 고정하지 못함 · {}",
                hbs_schema::language::RawSource::Os.marked_in(lang, &e.to_string())
            )
        })?;
    let meta = file.metadata().map_err(os)?;
    if meta.file_attributes() & 0x400 != 0
        || (directory && !meta.is_dir())
        || (!directory && !meta.is_file())
    {
        return Err(human_text!(
            "linked or unexpected pack path kind",
            "팩 경로가 링크이거나 뜻밖의 종류다"
        ));
    }
    Ok(file)
}
#[cfg(not(windows))]
fn pin(_: &Path, _: bool) -> Result<File, LocalizedText> {
    Err(human_text!(
        "pinned native pack launch needs Windows file sharing",
        "고정한 네이티브 팩 실행에는 Windows의 파일 공유가 필요하다"
    ))
}
