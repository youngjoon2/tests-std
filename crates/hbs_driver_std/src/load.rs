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

/// The decoder's findings by their messages, in their order.
fn findings(what: &str, diagnostics: &[hbs_schema::Diagnostic]) -> String {
    let messages = diagnostics
        .iter()
        .map(|diagnostic| diagnostic.message_in(WORDS))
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
            PartProblem::NotToml { file, detail, .. } => format!("{file}: not TOML: {detail}"),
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
    /// TOML by the parser's place and message: no `Debug` form. The slip: a problem shown as its
    /// variant and members.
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
        let Err(error) = hbs_files::parse_toml(b"id = ") else {
            panic!("an unfinished value parsed");
        };
        let said = not_toml("manifest syntax", &error);
        assert!(
            said.starts_with("manifest syntax: TOML syntax") && !said.contains("Syntax {"),
            "{said}"
        );
    }
}
