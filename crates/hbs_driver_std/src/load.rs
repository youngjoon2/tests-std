//! Exact listed pack bytes and declared types. Descriptor semantic validation remains in
//! the host; the driver only decodes the declarations needed to spell and read values.
use hbs_bench::{
    DriverBody, DriverDecl, PackManifest,
    descriptor::{Descriptor, decode_descriptor},
};
use hbs_catalog::{
    DeviceType, ManifestPart, PackPart, PackPlace, PackState, PartProblem, PinFit, Registry,
    RegistryParts, TypeFilePart,
};
use hbs_files::{FoundPack, InputClass, InputError, InputFile};
use hbs_schema::{
    Digest, UnitTable, human_text,
    language::{Language, LocalizedText, Phrase, RawSource},
};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    sync::Arc,
};

pub struct Arguments {
    pub descriptor: String,
    pub manifest: String,
}

pub fn arguments(args: impl IntoIterator<Item = OsString>) -> Result<Arguments, LocalizedText> {
    let mut args = args.into_iter();
    let mut descriptor = None;
    let mut manifest = None;
    while let Some(option) = args.next() {
        let slot = match option.to_str() {
            Some("--descriptor") => &mut descriptor,
            Some("--manifest") => &mut manifest,
            _ => {
                return Err(human_text!(
                    "expected --descriptor and --manifest exactly once",
                    "`--descriptor`, `--manifest` 옵션이 한 번씩 필요함"
                ));
            }
        };
        if slot.is_some() {
            return Err(human_text!("repeated option", "같은 옵션이 두 번 나옴"));
        }
        let value = args
            .next()
            .ok_or_else(|| {
                human_text!("option needs a relative path", "옵션에 상대 경로가 필요함")
            })?
            .into_string()
            .map_err(|_| human_text!("path is not Unicode", "유니코드가 아닌 경로"))?;
        relative(&value)?;
        *slot = Some(value);
    }
    Ok(Arguments {
        descriptor: descriptor
            .ok_or_else(|| human_text!("missing --descriptor", "`--descriptor` 옵션 없음"))?,
        manifest: manifest
            .ok_or_else(|| human_text!("missing --manifest", "`--manifest` 옵션 없음"))?,
    })
}

fn relative(value: &str) -> Result<(), LocalizedText> {
    if value.is_empty()
        || value.contains(['\\', ':'])
        || value.split('/').any(|part| matches!(part, "" | "." | ".."))
    {
        return Err(human_text!(
            "expected a confined slash-separated relative file path",
            "팩 안에 머무는, 빗금으로 나눈 상대 파일 경로가 필요함"
        ));
    }
    Ok(())
}

pub struct Loaded {
    pub digest: Digest,
    pub driver: DriverDecl,
    pub descriptor: Descriptor,
    pub types: Vec<DeviceType>,
    pub units: UnitTable,
}

struct Pack {
    manifest: PackManifest,
    digest: Digest,
    files: Vec<(String, InputFile)>,
}

fn no_links(root: &Path, relative: &str) -> Result<PathBuf, LocalizedText> {
    let mut path = root.to_path_buf();
    for part in std::iter::once("").chain(relative.split('/')) {
        if !part.is_empty() {
            path.push(part);
        }
        let metadata = std::fs::symlink_metadata(&path).map_err(|e| LocalizedText {
            english: format!("pack metadata: {e}"),
            korean: format!(
                "팩 경로의 메타데이터를 읽지 못함 · {}",
                crate::io::korean_raw(RawSource::Os, &e.to_string())
            ),
        })?;
        if metadata.file_type().is_symlink() {
            return Err(human_text!(
                "linked pack path is not allowed",
                "링크인 팩 경로는 받지 않음"
            ));
        }
    }
    Ok(path)
}

/// The driver selects no language: its words reach the host as the refusal of `initialize`
/// and as its stderr, which a host keeps as a fault's detail. It makes both and the boundary
/// (`io::wire_text`) sends the English.
fn both(make: impl Fn(Language) -> String) -> LocalizedText {
    LocalizedText::render(make)
}

/// A file that could not be read, in words (package FU3-ENG E6): a file over its input limit
/// says the size and the limit (`InputLimitExceeded::message_in`), any other failure the
/// system's message as written, both after the path. Before, the error's `Debug` form.
fn unread(what: Phrase, error: &InputError) -> LocalizedText {
    both(|lang| format!("{}: {}", lang.text(what), error.message_in(lang)))
}

/// A file that is not TOML: the parser's place and its message (`TomlError::message_in`).
fn not_toml(what: Phrase, error: &hbs_files::TomlError) -> LocalizedText {
    both(|lang| format!("{}: {}", lang.text(what), error.message_in(lang)))
}

/// A byte range as the words of a parse error give it (`TomlError::message_in`): ` <start>..<end>`.
fn place(start: usize, end: usize) -> String {
    format!(" {start}..{end}")
}

/// A listed file the TOML parser refused, in the words of a parse error
/// (`TomlError::message_in`): the parser's byte range `at` when it gave one (no place when it
/// gave none), and its message as written behind the parser's raw marker.
fn syntax(file: &str, at: Option<(usize, usize)>, detail: &str) -> LocalizedText {
    let at = at.map(|(start, end)| place(start, end)).unwrap_or_default();
    human_text!(
        |lang| "{file}: TOML syntax{at} · {}",
        "{file}: TOML 문법 오류{at} · {}",
        RawSource::Parser.marked_in(lang, detail)
    )
}

/// The decoder's findings in their order, each by its kind's spelling, its byte range and its
/// message (FU3-ENG F5: a person reads them, and the facts of the finding stay).
fn finding_list(lang: Language, diagnostics: &[hbs_schema::Diagnostic]) -> String {
    diagnostics
        .iter()
        .map(|diagnostic| {
            format!(
                "{}{}: {}",
                diagnostic.kind.0,
                place(diagnostic.range.start, diagnostic.range.end),
                diagnostic.message_in(lang)
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// The findings of a file named in words.
fn findings(what: Phrase, diagnostics: &[hbs_schema::Diagnostic]) -> LocalizedText {
    both(|lang| format!("{}: {}", lang.text(what), finding_list(lang, diagnostics)))
}

/// The findings of a listed file, named by its path (a spelling in both languages).
fn file_findings(file: &str, diagnostics: &[hbs_schema::Diagnostic]) -> LocalizedText {
    both(|lang| format!("{file}: {}", finding_list(lang, diagnostics)))
}

const MANIFEST: Phrase = Phrase::new("manifest", "매니페스트");
const DESCRIPTOR: Phrase = Phrase::new("descriptor", "기술 파일");

/// The listed files the pack read could not take, each by its name and why.
fn unlisted(problems: &[PartProblem]) -> LocalizedText {
    let words = problems
        .iter()
        .map(|problem| match problem {
            PartProblem::Missing { file } => human_text!("{file}: missing", "{file}: 없음"),
            // The detail is the system's message, or the words of an exceeded input limit
            // that `hbs_files` gives this reader in English only.
            PartProblem::Unreadable { file, detail } => LocalizedText {
                english: format!("{file}: {detail}"),
                korean: format!(
                    "{file}: 읽지 못함 · {}",
                    crate::io::korean_raw(RawSource::Unnamed, detail)
                ),
            },
            PartProblem::Linked { file } => human_text!(
                "{file}: a link, not followed",
                "{file}: 링크라서 따라가지 않음"
            ),
            PartProblem::NotText {
                file, valid_up_to, ..
            } => human_text!(
                "{file}: not UTF-8 after byte {valid_up_to}",
                "{file}: {valid_up_to}바이트 뒤부터 UTF-8이 아님"
            ),
            PartProblem::NotToml {
                file,
                range,
                detail,
                ..
            } => syntax(file, range.map(|range| (range.start, range.end)), detail),
            PartProblem::Manifest { diagnostics, .. } => file_findings("pack.toml", diagnostics),
            PartProblem::Findings {
                file, diagnostics, ..
            } => file_findings(file, diagnostics),
        })
        .collect::<Vec<_>>();
    let english = words
        .iter()
        .map(|words| words.english.as_str())
        .collect::<Vec<_>>()
        .join("; ");
    let korean = words
        .iter()
        .map(|words| words.korean.as_str())
        .collect::<Vec<_>>()
        .join("; ");
    LocalizedText {
        english: format!("listed pack files: {english}"),
        korean: format!("팩에 적힌 파일: {korean}"),
    }
}

fn pack(root: &Path, manifest_path: &str) -> Result<Pack, LocalizedText> {
    relative(manifest_path)?;
    let path = no_links(root, manifest_path)?;
    let source = hbs_files::read_input_limited(&path, None, InputClass::Manifest.limits())
        .map_err(|e| unread(Phrase::new("manifest read", "매니페스트를 읽지 못함"), &e))?;
    let tree = hbs_files::parse_toml(&source.bytes)
        .map_err(|e| not_toml(Phrase::new("manifest syntax", "매니페스트 문법"), &e))?;
    let decoded = hbs_bench::decode_manifest(&tree, None);
    let manifest = decoded
        .value
        .ok_or_else(|| findings(MANIFEST, &decoded.diagnostics))?;
    if manifest
        .drivers
        .iter()
        .any(|driver| matches!(driver.body, DriverBody::Run(_)))
        || manifest
            .commands
            .iter()
            .any(|command| matches!(command, hbs_bench::CommandEntry::Code(_)))
    {
        return Err(human_text!(
            "code packs are not supported by the descriptor driver",
            "기술 파일 드라이버는 코드 팩을 받지 않음"
        ));
    }
    // The manifest's files are relative to the pack folder; its own canonical listed name
    // is pack.toml. A different filename cannot impersonate that hashed entry.
    if path.file_name().and_then(|name| name.to_str()) != Some("pack.toml") {
        return Err(human_text!(
            "manifest must name pack.toml",
            "매니페스트의 이름은 `pack.toml`이어야 함"
        ));
    }
    let folder = path
        .parent()
        .ok_or_else(|| human_text!("manifest has no folder", "매니페스트의 폴더 없음"))?
        .to_path_buf();
    let files = hbs_files::read_pack_files(
        &FoundPack {
            folder,
            manifest: source,
        },
        &manifest,
    )
    .map_err(|problems| unlisted(&problems))?;
    let digest = hbs_files::pack_digest(
        &files
            .iter()
            .map(|(name, file)| (name.clone(), file.digest.clone()))
            .collect::<Vec<_>>(),
    );
    Ok(Pack {
        manifest,
        digest,
        files,
    })
}

fn part(pack: &Pack, place: PackPlace) -> Result<PackPart, LocalizedText> {
    let mut types = Vec::new();
    for declared in &pack.manifest.types {
        let file = pack
            .files
            .iter()
            .find(|(name, _)| name == &declared.value)
            .ok_or_else(|| human_text!("listed type is absent", "적힌 타입 파일이 없음"))?;
        let tree = hbs_files::parse_toml(&file.1.bytes)
            .map_err(|e| not_toml(Phrase::new("type syntax", "타입 파일 문법"), &e))?;
        types.push(TypeFilePart {
            file: declared.value.clone(),
            digest: file.1.digest.clone(),
            tree,
            text: String::from_utf8(file.1.bytes.clone()).map_err(|e| LocalizedText {
                english: format!("type text: {e}"),
                korean: format!(
                    "타입 파일이 {}바이트 뒤부터 UTF-8이 아님",
                    e.utf8_error().valid_up_to()
                ),
            })?,
        });
    }
    let version = pack.manifest.version;
    Ok(PackPart {
        place,
        folder: pack.manifest.id.as_str().into(),
        manifest: Some(ManifestPart {
            csv_map: None,
            id: pack.manifest.id.clone(),
            version: format!("{}.{}.{}", version.major, version.minor, version.patch),
            license: pack.manifest.license.clone(),
            has_program_driver: false,
            code_commands: Vec::new(),
            drivers: Vec::new(),
        }),
        state: if place == PackPlace::Product {
            PackState::Product
        } else {
            PackState::NotEnabled
        },
        digest: Some(pack.digest.clone()),
        pin: PinFit::NotPinned,
        types,
        groups: Vec::new(),
        problems: Vec::new(),
    })
}

pub fn load(args: Arguments, root: &Path, executable: &Path) -> Result<Arc<Loaded>, LocalizedText> {
    let own = pack(root, &args.manifest)?;
    let pack_root = Path::new(&args.manifest).parent().ok_or_else(|| {
        human_text!(
            "manifest has no relative parent",
            "매니페스트의 상대 경로에 부모 폴더가 없음"
        )
    })?;
    let descriptor_relative = Path::new(&args.descriptor)
        .strip_prefix(pack_root)
        .map_err(|_| human_text!("descriptor is outside its pack", "기술 파일이 팩 밖에 있음"))?
        .to_str()
        .ok_or_else(|| {
            human_text!(
                "descriptor path is not Unicode",
                "기술 파일의 경로가 유니코드가 아님"
            )
        })?;
    let candidates = own
        .manifest
        .drivers
        .iter()
        .filter(|driver| {
            matches!(&driver.body,
        DriverBody::Descriptor(path) if path.value == descriptor_relative)
        })
        .collect::<Vec<_>>();
    let [driver] = candidates.as_slice() else {
        return Err(human_text!(
            "descriptor must identify exactly one declared driver",
            "기술 파일이 선언한 드라이버 하나만 가리켜야 함"
        ));
    };
    let install = executable.parent().ok_or_else(|| {
        human_text!(
            "executable has no install directory",
            "실행 파일의 설치 폴더 없음"
        )
    })?;
    let mut parts = Vec::new();
    // The installed product pack table is the explicit second declaration source, never
    // a search path, a user place, or a replacement for a missing pack file.
    for expected in hbs_files::PRODUCT_PACK_TABLE {
        if own.manifest.id.as_str() == expected.id {
            return Err(human_text!(
                "descriptor pack shadows a product pack",
                "기술 파일의 팩이 제품 팩과 같은 id를 씀"
            ));
        }
        let product = pack(
            &install.join(hbs_files::PRODUCT_PACKS).join(expected.id),
            "pack.toml",
        )?;
        let version = product.manifest.version;
        if hbs_files::product_state(
            &product.manifest.id,
            &format!("{}.{}.{}", version.major, version.minor, version.patch),
            Some(&product.digest),
        ) != PackState::Product
        {
            return Err(human_text!(
                "installed product pack digest differs",
                "설치된 제품 팩의 다이제스트가 다름"
            ));
        }
        parts.push(part(&product, PackPlace::Product)?);
    }
    parts.push(part(&own, PackPlace::Project)?);
    let registry = Registry::build(
        RegistryParts {
            packs: parts,
            type_pins: Vec::new(),
            vendor: Vec::new(),
            unmatched_pins: Vec::new(),
            not_read: Vec::new(),
            problems: Vec::new(),
        },
        UnitTable::product(),
    );
    if !registry.problems().is_empty() {
        let count = registry.problems().len();
        return Err(LocalizedText {
            english: format!("type declarations: {:?}", registry.problems()),
            korean: format!("타입 선언의 문제 {count}개"),
        });
    }
    let types = driver
        .implements
        .iter()
        .map(|id| {
            registry.type_by_id(id).cloned().ok_or_else(|| {
                let (name, major) = (id.name.as_str(), id.major);
                human_text!(
                    "implemented type absent: {name}@{major}",
                    "구현한다는 타입이 없음: {name}@{major}"
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let descriptor_file = own
        .files
        .iter()
        .find(|(name, _)| name == descriptor_relative)
        .ok_or_else(|| human_text!("listed descriptor absent", "적힌 기술 파일이 없음"))?;
    let tree = hbs_files::parse_toml(&descriptor_file.1.bytes)
        .map_err(|e| not_toml(Phrase::new("descriptor syntax", "기술 파일 문법"), &e))?;
    let decoded = decode_descriptor(&tree, registry.units());
    let descriptor = decoded
        .value
        .ok_or_else(|| findings(DESCRIPTOR, &decoded.diagnostics))?;
    Ok(Arc::new(Loaded {
        digest: own.digest,
        driver: (*driver).clone(),
        descriptor,
        types,
        units: registry.units().clone(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FU3-ENG E6: a manifest the driver could not read is said in words, its stderr and the
    /// refusal of `initialize` being the detail a host keeps of the driver's early end. Over its
    /// input limit, the size and the limit; any other read failure, the system's message. The
    /// slips: the error's `Debug` form again (`Limit { .. }`, quoted members), the limit's words
    /// replaced by another failure's, the system's message left out.
    #[test]
    fn a_manifest_the_driver_cannot_read_is_said_in_words() {
        let root = hbs_testkit::scratch_dir("driver-manifest-read");
        let limit = InputClass::Manifest.limits().bytes;
        let over = root.join("over");
        std::fs::create_dir(&over).unwrap();
        let size = limit + 1;
        std::fs::write(
            over.join("pack.toml"),
            vec![b'#'; usize::try_from(size).unwrap()],
        )
        .unwrap();
        let Err(said) = pack(&over, "pack.toml") else {
            panic!("a manifest over its limit was read");
        };
        let said = said.english;
        assert_eq!(
            said,
            format!(
                "manifest read: {} · Unavailable (input limit): size {size} bytes, limit {limit} bytes",
                over.join("pack.toml").display()
            )
        );
        // A folder where the manifest should be: the system refuses to read it as a file.
        let folder = root.join("folder");
        std::fs::create_dir_all(folder.join("pack.toml")).unwrap();
        let Err(said) = pack(&folder, "pack.toml") else {
            panic!("a folder was read as a manifest");
        };
        // UXR-L2F: the system's words follow the operating system's raw marker as the fixed
        // vocabulary declares it (`RawSource::Os`, ADR 0070 B.2), in both halves. The slips: an
        // old marker form again (`OS message`), a Korean half with the English marker.
        let shown = folder.join("pack.toml").display().to_string();
        for (language, what, text) in [
            (Language::English, "manifest read", &said.english),
            (Language::Korean, "매니페스트를 읽지 못함", &said.korean),
        ] {
            let marker = hbs_schema::language::RawSource::Os.word().text(language);
            let start = format!("{what}: {shown} · {marker}: ");
            assert!(
                text.starts_with(&start) && text.len() > start.len(),
                "{text}"
            );
            for form in ["{", "}", "Read", "detail:", "path:", "\""] {
                assert!(!text.contains(form), "{form}: {text}");
            }
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    /// The listed files a pack could not read, each by its name and why, and a manifest that is no
    /// TOML by the parser's place and message: no `Debug` form. Every value is made by hand
    /// (TS-5, review C-F23): no parser runs here. The slips: a problem shown as its variant and
    /// members, the parser's message or its range left out, a place shown for a fault the parser
    /// gave none.
    #[test]
    fn listed_files_and_syntax_faults_are_said_in_words() {
        let paired = unlisted(&[
            PartProblem::Missing {
                file: "types/a.type.toml".into(),
            },
            PartProblem::Unreadable {
                file: "types/b.type.toml".into(),
                detail: "EXAMPLE system message".into(),
            },
            PartProblem::Linked {
                file: "fan.driver.toml".into(),
            },
        ]);
        // UXR-L1: the Korean half lists the same files in Korean words, the system's message
        // behind the raw marker. The slip: a Korean half reverted to the English listing.
        assert_eq!(
            paired.korean,
            "팩에 적힌 파일: types/a.type.toml: 없음; types/b.type.toml: 읽지 못함 · 원문: EXAMPLE system message; fan.driver.toml: 링크라서 따라가지 않음"
        );
        let said = paired.english;
        assert_eq!(
            said,
            "listed pack files: types/a.type.toml: missing; types/b.type.toml: EXAMPLE system message; fan.driver.toml: a link, not followed"
        );
        let error = hbs_files::TomlError::Syntax {
            range: None,
            detail: "EXAMPLE parser message".into(),
            excerpt: None,
        };
        let manifest_syntax = Phrase::new("manifest syntax", "매니페스트 문법");
        assert_eq!(
            not_toml(manifest_syntax, &error).english,
            "manifest syntax: TOML syntax · Parser raw text: EXAMPLE parser message"
        );
        assert_eq!(
            not_toml(
                manifest_syntax,
                &hbs_files::TomlError::InvalidUtf8 { valid_up_to: 7 }
            )
            .english,
            "manifest syntax: Invalid UTF-8 at byte 7"
        );
        // A listed file that is no TOML keeps the parser's byte range and its message, in the
        // words of a parse error (FU3-ENG F5); with no range from the parser, no place.
        let paired = syntax("types/c.type.toml", Some((3, 5)), "EXAMPLE parser message");
        assert_eq!(
            paired.english,
            "types/c.type.toml: TOML syntax 3..5 · Parser raw text: EXAMPLE parser message"
        );
        assert_eq!(
            paired.korean,
            "types/c.type.toml: TOML 문법 오류 3..5 · 해석기 원문: EXAMPLE parser message"
        );
        let said = unlisted(&[PartProblem::NotToml {
            file: "types/c.type.toml".into(),
            range: None,
            detail: "EXAMPLE parser message".into(),
            text: "id = ".into(),
        }])
        .english;
        assert_eq!(
            said,
            "listed pack files: types/c.type.toml: TOML syntax · Parser raw text: EXAMPLE parser message"
        );
    }

    /// The decoder's findings of a manifest keep each finding's facts in words (FU3-ENG F5): its
    /// kind's spelling, its byte range, its message. The slips: the findings' Debug form again,
    /// the kind or the range left out.
    #[test]
    fn a_manifest_finding_keeps_its_kind_and_its_range() {
        let root = hbs_testkit::scratch_dir("driver-manifest-finding");
        let folder = root.join("pack");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("pack.toml"), b"EXAMPLE_KEY = 1\n").unwrap();
        let Err(said) = pack(&folder, "pack.toml") else {
            panic!("a manifest with an unknown key was taken");
        };
        let said = said.english;
        // The unknown key is bytes 0..11 (`EXAMPLE_KEY`); the missing keys are found at the
        // whole table, the file's 16 bytes.
        let missing = ["id", "version", "host_api", "license", "files"]
            .map(|key| format!("; key-missing 0..16: {key}: Missing required key."))
            .concat();
        assert_eq!(
            said,
            format!(
                "manifest: key-unknown 0..11: EXAMPLE_KEY: Unknown key at this location.{missing}"
            )
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
