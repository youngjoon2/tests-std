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
use hbs_schema::{Digest, UnitTable, language::Language};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    sync::Arc,
};

pub struct Arguments {
    pub descriptor: String,
    pub manifest: String,
}

pub fn arguments(args: impl IntoIterator<Item = OsString>) -> Result<Arguments, String> {
    let mut args = args.into_iter();
    let mut descriptor = None;
    let mut manifest = None;
    while let Some(option) = args.next() {
        let slot = match option.to_str() {
            Some("--descriptor") => &mut descriptor,
            Some("--manifest") => &mut manifest,
            _ => return Err("expected --descriptor and --manifest exactly once".into()),
        };
        if slot.is_some() {
            return Err("repeated option".into());
        }
        let value = args
            .next()
            .ok_or("option needs a relative path")?
            .into_string()
            .map_err(|_| "path is not Unicode")?;
        relative(&value)?;
        *slot = Some(value);
    }
    Ok(Arguments {
        descriptor: descriptor.ok_or("missing --descriptor")?,
        manifest: manifest.ok_or("missing --manifest")?,
    })
}

fn relative(value: &str) -> Result<(), String> {
    if value.is_empty()
        || value.contains(['\\', ':'])
        || value.split('/').any(|part| matches!(part, "" | "." | ".."))
    {
        return Err("expected a confined slash-separated relative file path".into());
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

fn no_links(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let mut path = root.to_path_buf();
    for part in std::iter::once("").chain(relative.split('/')) {
        if !part.is_empty() {
            path.push(part);
        }
        let metadata =
            std::fs::symlink_metadata(&path).map_err(|e| format!("pack metadata: {e}"))?;
        if metadata.file_type().is_symlink() {
            return Err("linked pack path is not allowed".into());
        }
    }
    Ok(path)
}

/// The driver's one language: it selects none, and its words reach the host as the refusal of
/// `initialize` and as its stderr, which a host keeps as a fault's detail.
const WORDS: Language = Language::English;

/// A file that could not be read, in words (package FU3-ENG E6): a file over its input limit
/// says the size and the limit (`InputLimitExceeded::message_in`), any other failure the
/// system's message as written, both after the path. Before, the error's `Debug` form.
fn unread(what: &str, error: &InputError) -> String {
    format!("{what}: {}", error.message_in(WORDS))
}

/// A file that is not TOML: the parser's place and its message (`TomlError::message_in`).
fn not_toml(what: &str, error: &hbs_files::TomlError) -> String {
    format!("{what}: {}", error.message_in(WORDS))
}

/// A byte range as the words of a parse error give it (`TomlError::message_in`): ` <start>..<end>`.
fn place(start: usize, end: usize) -> String {
    format!(" {start}..{end}")
}

/// A listed file the TOML parser refused, in the words of a parse error
/// (`TomlError::message_in`): the parser's byte range `at` when it gave one (no place when it
/// gave none), and its message as written.
fn syntax(file: &str, at: Option<(usize, usize)>, detail: &str) -> String {
    let at = at.map(|(start, end)| place(start, end)).unwrap_or_default();
    format!("{file}: TOML syntax{at} · parser message: {detail}")
}

/// The decoder's findings in their order, each by its kind's spelling, its byte range and its
/// message (FU3-ENG F5: a person reads them, and the facts of the finding stay).
fn findings(what: &str, diagnostics: &[hbs_schema::Diagnostic]) -> String {
    let messages = diagnostics
        .iter()
        .map(|diagnostic| {
            format!(
                "{}{}: {}",
                diagnostic.kind.0,
                place(diagnostic.range.start, diagnostic.range.end),
                diagnostic.message_in(WORDS)
            )
        })
        .collect::<Vec<_>>();
    format!("{what}: {}", messages.join("; "))
}

/// The listed files the pack read could not take, each by its name and why.
fn unlisted(problems: &[PartProblem]) -> String {
    let words = problems
        .iter()
        .map(|problem| match problem {
            PartProblem::Missing { file } => format!("{file}: missing"),
            PartProblem::Unreadable { file, detail } => format!("{file}: {detail}"),
            PartProblem::Linked { file } => format!("{file}: a link, not followed"),
            PartProblem::NotText {
                file, valid_up_to, ..
            } => {
                format!("{file}: not UTF-8 after byte {valid_up_to}")
            }
            PartProblem::NotToml {
                file,
                range,
                detail,
                ..
            } => syntax(file, range.map(|range| (range.start, range.end)), detail),
            PartProblem::Manifest { diagnostics, .. } => findings("pack.toml", diagnostics),
            PartProblem::Findings {
                file, diagnostics, ..
            } => findings(file, diagnostics),
        })
        .collect::<Vec<_>>();
    format!("listed pack files: {}", words.join("; "))
}

fn pack(root: &Path, manifest_path: &str) -> Result<Pack, String> {
    relative(manifest_path)?;
    let path = no_links(root, manifest_path)?;
    let source = hbs_files::read_input_limited(&path, None, InputClass::Manifest.limits())
        .map_err(|e| unread("manifest read", &e))?;
    let tree = hbs_files::parse_toml(&source.bytes).map_err(|e| not_toml("manifest syntax", &e))?;
    let decoded = hbs_bench::decode_manifest(&tree, None);
    let manifest = decoded
        .value
        .ok_or_else(|| findings("manifest", &decoded.diagnostics))?;
    if manifest
        .drivers
        .iter()
        .any(|driver| matches!(driver.body, DriverBody::Run(_)))
        || manifest
            .commands
            .iter()
            .any(|command| matches!(command, hbs_bench::CommandEntry::Code(_)))
    {
        return Err("code packs are not supported by the descriptor driver".into());
    }
    // The manifest's files are relative to the pack folder; its own canonical listed name
    // is pack.toml. A different filename cannot impersonate that hashed entry.
    if path.file_name().and_then(|name| name.to_str()) != Some("pack.toml") {
        return Err("manifest must name pack.toml".into());
    }
    let folder = path.parent().ok_or("manifest has no folder")?.to_path_buf();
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

fn part(pack: &Pack, place: PackPlace) -> Result<PackPart, String> {
    let mut types = Vec::new();
    for declared in &pack.manifest.types {
        let file = pack
            .files
            .iter()
            .find(|(name, _)| name == &declared.value)
            .ok_or("listed type is absent")?;
        let tree = hbs_files::parse_toml(&file.1.bytes).map_err(|e| not_toml("type syntax", &e))?;
        types.push(TypeFilePart {
            file: declared.value.clone(),
            digest: file.1.digest.clone(),
            tree,
            text: String::from_utf8(file.1.bytes.clone()).map_err(|e| format!("type text: {e}"))?,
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

pub fn load(args: Arguments, root: &Path, executable: &Path) -> Result<Arc<Loaded>, String> {
    let own = pack(root, &args.manifest)?;
    let pack_root = Path::new(&args.manifest)
        .parent()
        .ok_or("manifest has no relative parent")?;
    let descriptor_relative = Path::new(&args.descriptor)
        .strip_prefix(pack_root)
        .map_err(|_| "descriptor is outside its pack")?
        .to_str()
        .ok_or("descriptor path is not Unicode")?;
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
        return Err("descriptor must identify exactly one declared driver".into());
    };
    let install = executable
        .parent()
        .ok_or("executable has no install directory")?;
    let mut parts = Vec::new();
    // The installed product pack table is the explicit second declaration source, never
    // a search path, a user place, or a replacement for a missing pack file.
    for expected in hbs_files::PRODUCT_PACK_TABLE {
        if own.manifest.id.as_str() == expected.id {
            return Err("descriptor pack shadows a product pack".into());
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
            return Err("installed product pack digest differs".into());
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
        return Err(format!("type declarations: {:?}", registry.problems()));
    }
    let types = driver
        .implements
        .iter()
        .map(|id| {
            registry.type_by_id(id).cloned().ok_or_else(|| {
                format!("implemented type absent: {}@{}", id.name.as_str(), id.major)
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let descriptor_file = own
        .files
        .iter()
        .find(|(name, _)| name == descriptor_relative)
        .ok_or("listed descriptor absent")?;
    let tree = hbs_files::parse_toml(&descriptor_file.1.bytes)
        .map_err(|e| not_toml("descriptor syntax", &e))?;
    let decoded = decode_descriptor(&tree, registry.units());
    let descriptor = decoded
        .value
        .ok_or_else(|| findings("descriptor", &decoded.diagnostics))?;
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
        let start = format!(
            "manifest read: {} · OS message: ",
            folder.join("pack.toml").display()
        );
        assert!(
            said.starts_with(&start) && said.len() > start.len(),
            "{said}"
        );
        for form in ["{", "}", "Read", "detail:", "path:", "\""] {
            assert!(!said.contains(form), "{form}: {said}");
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
        let said = unlisted(&[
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
        assert_eq!(
            said,
            "listed pack files: types/a.type.toml: missing; types/b.type.toml: EXAMPLE system message; fan.driver.toml: a link, not followed"
        );
        let error = hbs_files::TomlError::Syntax {
            range: None,
            detail: "EXAMPLE parser message".into(),
            excerpt: None,
        };
        assert_eq!(
            not_toml("manifest syntax", &error),
            "manifest syntax: TOML syntax · parser message: EXAMPLE parser message"
        );
        assert_eq!(
            not_toml(
                "manifest syntax",
                &hbs_files::TomlError::InvalidUtf8 { valid_up_to: 7 }
            ),
            "manifest syntax: Invalid UTF-8 at byte 7"
        );
        // A listed file that is no TOML keeps the parser's byte range and its message, in the
        // words of a parse error (FU3-ENG F5); with no range from the parser, no place.
        assert_eq!(
            syntax("types/c.type.toml", Some((3, 5)), "EXAMPLE parser message"),
            "types/c.type.toml: TOML syntax 3..5 · parser message: EXAMPLE parser message"
        );
        let said = unlisted(&[PartProblem::NotToml {
            file: "types/c.type.toml".into(),
            range: None,
            detail: "EXAMPLE parser message".into(),
            text: "id = ".into(),
        }]);
        assert_eq!(
            said,
            "listed pack files: types/c.type.toml: TOML syntax · parser message: EXAMPLE parser message"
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
