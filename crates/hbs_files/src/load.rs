//! Loading the registry parts (contract 26, `hbs_files.md` 29.1): discovery, reading the
//! listed files, digests, parsing the type files, and the mapping of the manifest model of
//! `hbs_bench` to the plain parts of `hbs_catalog` (plan OD-48 (b)). Selection, the unit table
//! and decoding are `hbs_catalog::Registry::build`.

use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path};

use hbs_bench::{
    CommandEntry, DriverBody, OutputKind, PackManifest, Project, VersionReq, decode_manifest,
};
use hbs_catalog::{
    CommandId, DriverSummary, GroupFilePart, ManifestPart, PackPart, PackPlace, PackState,
    PartProblem, PinFit, PlaceProblem, RegistryParts, TypeFilePart,
};
use hbs_schema::{Decoded, Digest, Tree, TypeId, TypeName};

use crate::codec::{TomlError, parse_toml};
use crate::digests::pack_digest;
use crate::discover::{DiscoveryProblem, FoundPack, PackPlaces, discover_packs};
use crate::input::InputFile;
use crate::limits::{InputClass, PACK_PAYLOAD_LIMITS, read_limited_exact};
use crate::product::{product_digest, product_state};

/// The manifest's own path among the listed files.
const MANIFEST_FILE: &str = "pack.toml";

/// The parts of a registry from the given places (`hbs_files.md` 29.1). `project` is the
/// decoded project file of the project the places belong to, `None` without one. `states`
/// names the state of a pack of the user or the project place by its id (the trust record of
/// this PC from stage 3 on); a pack it does not name there is `NotEnabled`, never `Enabled`.
/// A pack of the product place has the answer of the check of the product packs
/// ([`product_state`](crate::product_state): `Product` or `ProductUnverified`) whatever
/// `states` says: no trust record stands in for that check (contract change S3-CS, fix round,
/// fail-closed). The user place is read when it is given; when it is not, the parts say so
/// (`not_read`). It never fails: problems are values of the parts.
///
/// One part per pack folder discovery found, product place first, then the user place, then
/// the project place, each place in the byte order of its folder names. Of the user place only
/// the version folders of the ids the project pins with `[pack]` are found (S3-C plan OD-12
/// (a), ADR 0032 H); each other entry is a problem of discovery (`NotPinned`) and nothing of it
/// is read. A manifest is parsed and decoded with its (id) folder name as the expected id; a
/// pack whose manifest has a finding has no manifest and nothing else is read for it. The
/// files a decoded manifest lists are read once each (`pack.toml` is the manifest discovery
/// read); a listed file on whose path below the pack folder a link lies is not read
/// (`PartProblem::Linked`). Its type and group command files are those bytes. Each pinned id
/// with a user folder whose version could not be read is one `PlaceProblem::PinFitUnknown`,
/// after the problems of discovery, in the order of the id (contract change S3-CS, fix round,
/// review C4).
pub fn load_registry(
    places: &PackPlaces,
    project: Option<&Project>,
    states: &[(TypeName, PackState)],
) -> RegistryParts {
    load_registry_with_drivers(places, project, states).parts
}

/// Inspect one explicitly selected pack with the installed product declarations. This
/// is the preparation path for pack test, not a discovery fallback or an admission.
/// `id` is the id already decoded from these exact manifest bytes; the folder may be
/// a template folder rather than an installed id folder. No user/project place is searched.
pub fn load_pack_test(product: &Path, found: &FoundPack, id: &TypeName) -> crate::LoadedRegistry {
    let mut base = load_registry_with_drivers(
        &PackPlaces {
            product: Some(product.to_path_buf()),
            user: None,
            project: None,
        },
        None,
        &[],
    );
    let mut pending = crate::driver_descriptors::PendingDrivers::default();
    base.parts.packs.push(pack_part(
        PackPlace::Project,
        found,
        (id.as_str(), id.as_str()),
        None,
        &[],
        &mut pending,
        hbs_schema::language::Language::English,
    ));
    let mut loaded = crate::driver_descriptors::finish(base.parts, pending);
    loaded.drivers.extend(base.drivers);
    loaded.programs.extend(base.programs);
    loaded
}

/// The same single read, retaining successfully validated descriptor models for hosts.
pub fn load_registry_with_drivers(
    places: &PackPlaces,
    project: Option<&Project>,
    states: &[(TypeName, PackState)],
) -> crate::LoadedRegistry {
    load_registry_with_drivers_in(
        places,
        project,
        states,
        hbs_schema::language::Language::English,
    )
}

/// [`load_registry_with_drivers`] whose detail of a listed file over its input limit is in
/// `lang` (FR-ALL-18).
pub fn load_registry_with_drivers_in(
    places: &PackPlaces,
    project: Option<&Project>,
    states: &[(TypeName, PackState)],
    lang: hbs_schema::language::Language,
) -> crate::LoadedRegistry {
    let mut descriptors = crate::driver_descriptors::PendingDrivers::default();
    let pinned: Vec<TypeName> = project.map_or_else(Vec::new, |project| {
        project.packs.iter().map(|pin| pin.id.clone()).collect()
    });
    let discovery = discover_packs(places, &pinned);
    let mut problems: Vec<PlaceProblem> = discovery
        .problems
        .iter()
        .map(|problem| place_problem(problem, places))
        .collect();
    let mut packs: Vec<PackPart> = Vec::new();
    for pack in &discovery.product {
        let folder = folder_label(PackPlace::Product, &pack.folder, places);
        packs.push(pack_part(
            PackPlace::Product,
            pack,
            (&folder, &name_of(&pack.folder)),
            project,
            states,
            &mut descriptors,
            lang,
        ));
    }
    let mut unknown: Vec<(TypeName, String)> = discovery
        .user_unknown
        .iter()
        .map(|(id, path)| (id.clone(), folder_label(PackPlace::User, path, places)))
        .collect();
    for pack in &discovery.user {
        let id_folder = pack
            .folder
            .parent()
            .map_or_else(|| name_of(&pack.folder), name_of);
        let Some(id) = pinned.iter().find(|pin| pin.as_str() == id_folder) else {
            unreachable!(
                "hbs_files::load_registry: discovery gave the user pack {} of no pinned id",
                pack.folder.display()
            )
        };
        let folder = folder_label(PackPlace::User, &pack.folder, places);
        let part = pack_part(
            PackPlace::User,
            pack,
            (&folder, &id_folder),
            project,
            states,
            &mut descriptors,
            lang,
        );
        if part.manifest.is_none() {
            unknown.push((id.clone(), folder));
        }
        packs.push(part);
    }
    problems.extend(fit_unknown(unknown));
    for pack in &discovery.project {
        let folder = folder_label(PackPlace::Project, &pack.folder, places);
        packs.push(pack_part(
            PackPlace::Project,
            pack,
            (&folder, &name_of(&pack.folder)),
            project,
            states,
            &mut descriptors,
            lang,
        ));
    }
    let (type_pins, unmatched_pins) = match project {
        Some(project) => {
            let type_pins = project
                .types
                .iter()
                .map(|pin| (pin.name.clone(), pin.major))
                .collect();
            let unmatched = project
                .packs
                .iter()
                .filter(|pin| {
                    !packs.iter().any(|part| {
                        part.manifest
                            .as_ref()
                            .is_some_and(|manifest| manifest.id == pin.id)
                    })
                })
                .map(|pin| (pin.id.clone(), spelling(&pin.version.value)))
                .collect();
            (type_pins, unmatched)
        }
        None => (Vec::new(), Vec::new()),
    };
    let parts = RegistryParts {
        packs,
        type_pins,
        vendor: Vec::new(),
        unmatched_pins,
        not_read: match places.user {
            Some(_) => Vec::new(),
            None => vec![PackPlace::User],
        },
        problems,
    };
    crate::driver_descriptors::finish(parts, descriptors)
}

/// One `PinFitUnknown` per pinned id of `unknown` (the id and a user folder of it whose version
/// could not be read), in the order of the id, its folders in the order of their names.
fn fit_unknown(mut unknown: Vec<(TypeName, String)>) -> Vec<PlaceProblem> {
    unknown.sort();
    unknown.dedup();
    let mut problems: Vec<PlaceProblem> = Vec::new();
    for (id, folder) in unknown {
        if let Some(PlaceProblem::PinFitUnknown {
            id: last, folders, ..
        }) = problems.last_mut()
            && *last == id
        {
            folders.push(folder);
            continue;
        }
        problems.push(PlaceProblem::PinFitUnknown {
            place: PackPlace::User,
            id,
            folders: vec![folder],
        });
    }
    problems
}

/// A discovery problem as a problem of the registry's place, in the place it was met in. A path
/// is its text, the parts that are not Unicode U+FFFD. A folder or a link is its name in the
/// place ([`folder_label`]).
fn place_problem(problem: &DiscoveryProblem, places: &PackPlaces) -> PlaceProblem {
    match problem {
        DiscoveryProblem::Unreadable {
            place,
            path,
            detail,
        } => PlaceProblem::Unreadable {
            place: *place,
            path: path.to_string_lossy().into_owned(),
            detail: detail.clone(),
        },
        DiscoveryProblem::ManifestMissing { place, folder } => PlaceProblem::ManifestMissing {
            place: *place,
            folder: folder_label(*place, folder, places),
        },
        DiscoveryProblem::TooMany { place, limit } => PlaceProblem::TooMany {
            place: *place,
            limit: *limit,
        },
        DiscoveryProblem::TooLarge { place, path, limit } => PlaceProblem::TooLarge {
            place: *place,
            folder: match path.parent() {
                Some(folder) => folder_label(*place, folder, places),
                None => name_of(path),
            },
            limit: *limit,
        },
        DiscoveryProblem::Linked { place, path } => PlaceProblem::Linked {
            place: *place,
            folder: folder_label(*place, path, places),
        },
        DiscoveryProblem::NotPinned { place, path } => PlaceProblem::NotPinned {
            place: *place,
            folder: folder_label(*place, path, places),
        },
        DiscoveryProblem::NotPinnedTooMany { place, limit } => PlaceProblem::NotPinnedTooMany {
            place: *place,
            limit: *limit,
        },
    }
}

/// The name of `path` in its place: its components below the place's folder, joined by `\`
/// (`<id>`, `<id>\pack.toml`, in the user place `<id>\<version>`); the empty text for the
/// place's own folder. A path not below the place's folder (never one discovery gives) is its
/// last component.
fn folder_label(place: PackPlace, path: &Path, places: &PackPlaces) -> String {
    let root = match place {
        PackPlace::Product => places.product.as_deref(),
        PackPlace::User => places.user.as_deref(),
        PackPlace::Project => places.project.as_deref(),
    };
    match root.and_then(|root| path.strip_prefix(root).ok()) {
        Some(below) => {
            let names: Vec<String> = below
                .components()
                .filter_map(|component| match component {
                    Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
                    _ => None,
                })
                .collect();
            names.join("\\")
        }
        None => name_of(path),
    }
}

/// The last component of `path` as text, the parts that are not Unicode U+FFFD.
fn name_of(path: &Path) -> String {
    match path.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => path.to_string_lossy().into_owned(),
    }
}

/// The state of a pack without a manifest, and of a pack of the user or the project place the
/// states do not name. (The product place's pack with a manifest has the check's state.)
fn place_state(place: PackPlace) -> PackState {
    match place {
        PackPlace::Product => PackState::ProductUnverified,
        PackPlace::User | PackPlace::Project => PackState::NotEnabled,
    }
}

/// The part of one found pack: `folder` is its name in the place, `id` the id its manifest
/// must have (the name of its (id) folder).
fn pack_part(
    place: PackPlace,
    found: &FoundPack,
    (folder, id): (&str, &str),
    project: Option<&Project>,
    states: &[(TypeName, PackState)],
    descriptors: &mut crate::driver_descriptors::PendingDrivers,
    lang: hbs_schema::language::Language,
) -> PackPart {
    let mut part = PackPart {
        place,
        folder: folder.to_owned(),
        manifest: None,
        state: place_state(place),
        digest: None,
        pin: PinFit::NotPinned,
        types: Vec::new(),
        groups: Vec::new(),
        problems: Vec::new(),
    };
    let Some((manifest, manifest_tree)) = decoded_manifest(&found.manifest, id, &mut part.problems)
    else {
        return part;
    };
    if let Some(pin) =
        project.and_then(|project| project.packs.iter().find(|pin| pin.id == manifest.id))
    {
        part.pin = if pin.version.value.matches(&manifest.version) {
            PinFit::Fits
        } else {
            PinFit::Unfit {
                wanted: spelling(&pin.version.value),
            }
        };
    }
    let listed = read_listed(found, &manifest, &mut part.problems, lang, &mut Vec::new());
    let lines: Option<Vec<(String, Digest)>> = (listed.len() == manifest.files.len()).then(|| {
        listed
            .iter()
            .map(|(path, file)| ((*path).to_owned(), file.digest.clone()))
            .collect()
    });
    part.digest = lines.as_deref().map(pack_digest);
    // The product place has the check's answer and nothing else: the states (a trust record)
    // never stand in for it (contract change S3-CS, fix round, `hbs_files.md` 33). A pack with a
    // program of the build is checked by its declarations (package CALC-N2).
    part.state = match place {
        PackPlace::Product => {
            let version = manifest.version;
            let version = format!("{}.{}.{}", version.major, version.minor, version.patch);
            let checked = lines
                .as_deref()
                .and_then(|lines| product_digest(&manifest.id, lines));
            product_state(&manifest.id, &version, checked.as_ref())
        }
        PackPlace::User | PackPlace::Project => states
            .iter()
            .find(|(named, _)| *named == manifest.id)
            .map_or(place_state(place), |(_, state)| *state),
    };
    let bytes_of = |path: &str| {
        listed
            .iter()
            .find(|(listed_path, _)| *listed_path == path)
            .map(|(_, file)| file)
    };
    for declared in &manifest.types {
        if let Some(file) = bytes_of(&declared.value) {
            type_file(&declared.value, file, &mut part);
        }
    }
    for entry in &manifest.commands {
        let CommandEntry::Group { id, file: declared } = entry else {
            continue;
        };
        if let Some(file) = bytes_of(&declared.value) {
            group_file(&id.value, &declared.value, file, &mut part);
        }
    }
    crate::driver_descriptors::gather(
        &mut part,
        &manifest,
        &manifest_tree,
        &found.manifest,
        &listed,
        descriptors,
    );
    let csv_map = bytes_of("csv-map.toml").map(|file| {
        let decoded = match parse_toml(&file.bytes) {
            Ok(tree) => hbs_catalog::decode_csv_map(&tree),
            Err(TomlError::InvalidUtf8 { valid_up_to }) => Err(hbs_catalog::csv_diagnostic(
                hbs_text::ByteRange {
                    start: valid_up_to,
                    end: valid_up_to,
                },
                hbs_schema::human_text!(
                    "Invalid UTF-8 at byte {valid_up_to}",
                    "{valid_up_to}바이트째 UTF-8 오류"
                ),
            )),
            Err(TomlError::Syntax { range, detail, .. }) => Err(hbs_catalog::csv_diagnostic(
                range.unwrap_or(hbs_text::ByteRange { start: 0, end: 0 }),
                hbs_schema::human_text!(
                    |lang| "TOML syntax · {}",
                    "TOML 문법 오류 · {}",
                    hbs_schema::language::RawSource::Parser.marked_in(lang, &detail)
                ),
            )),
        };
        if let Err(diagnostic) = &decoded {
            part.problems.push(PartProblem::Findings {
                file: "csv-map.toml".into(),
                diagnostics: vec![diagnostic.as_ref().clone()],
                text: String::from_utf8_lossy(&file.bytes).into_owned(),
            });
        }
        hbs_catalog::CsvMapFile {
            declarations: decoded,
            text: String::from_utf8_lossy(&file.bytes).into_owned(),
        }
    });
    let mut declaration = manifest_part(manifest, &found.manifest.bytes);
    declaration.csv_map = csv_map;
    part.manifest = Some(declaration);
    part
}

/// The manifest parsed and decoded with the folder name as the expected id, or `None` with the
/// problem that says why, carrying the manifest's bytes.
fn decoded_manifest(
    manifest: &InputFile,
    folder: &str,
    problems: &mut Vec<PartProblem>,
) -> Option<(PackManifest, Tree)> {
    let bytes = &manifest.bytes;
    let tree = match parse_toml(bytes) {
        Ok(tree) => tree,
        Err(TomlError::InvalidUtf8 { valid_up_to }) => {
            problems.push(PartProblem::NotText {
                file: MANIFEST_FILE.to_owned(),
                valid_up_to,
                bytes: bytes.clone(),
            });
            return None;
        }
        Err(TomlError::Syntax { range, detail, .. }) => {
            problems.push(PartProblem::NotToml {
                file: MANIFEST_FILE.to_owned(),
                range,
                detail,
                text: text_of(bytes),
            });
            return None;
        }
    };
    match decode_manifest(&tree, Some(folder)) {
        Decoded {
            value: Some(manifest),
            diagnostics,
        } if diagnostics.is_empty() => Some((manifest, tree)),
        Decoded { diagnostics, .. } => {
            problems.push(PartProblem::Manifest {
                diagnostics,
                text: text_of(bytes),
            });
            None
        }
    }
}

/// The text of bytes that parsed as TOML (or that the parser read as UTF-8 and refused).
fn text_of(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// The listed files that read, in the manifest's order, each with its path as listed; a file
/// that did not read is a problem instead. `unreadable` gets the detail of each
/// [`PartProblem::Unreadable`] pushed, in their order, in both languages (package UXR-L1).
fn read_listed<'m>(
    found: &FoundPack,
    manifest: &'m PackManifest,
    problems: &mut Vec<PartProblem>,
    lang: hbs_schema::language::Language,
    unreadable: &mut Vec<hbs_schema::language::LocalizedText>,
) -> Vec<(&'m str, InputFile)> {
    let mut listed = Vec::new();
    for path in &manifest.files {
        let written = path.value.as_str();
        if written == MANIFEST_FILE {
            listed.push((written, found.manifest.clone()));
            continue;
        }
        let is_link = |path: &Path| {
            fs::symlink_metadata(path)
                .ok()
                .map(|meta| meta.file_type().is_symlink())
        };
        if passes_link(&found.folder, written, &is_link) {
            problems.push(PartProblem::Linked {
                file: written.to_owned(),
            });
            continue;
        }
        let on_disk = written
            .split('/')
            .fold(found.folder.clone(), |at, segment| at.join(segment));
        let limits = if manifest.types.iter().any(|file| file.value == written) {
            InputClass::TypeFile.limits()
        } else if manifest
            .commands
            .iter()
            .any(|entry| matches!(entry, CommandEntry::Group { file, .. } if file.value == written))
        {
            InputClass::CommandFile.limits()
        } else if manifest.drivers.iter().any(
            |driver| matches!(&driver.body, DriverBody::Descriptor(file) if file.value == written),
        ) {
            InputClass::DriverDescriptor.limits()
        } else {
            PACK_PAYLOAD_LIMITS
        };
        match read_limited_exact(&on_disk, limits) {
            Ok(file) => listed.push((written, file)),
            Err(error) if error.kind() == ErrorKind::NotFound => {
                problems.push(PartProblem::Missing {
                    file: written.to_owned(),
                });
            }
            Err(error) => {
                unreadable.push(crate::limits::read_detail_paired(&error));
                problems.push(PartProblem::Unreadable {
                    file: written.to_owned(),
                    detail: crate::limits::read_detail(&error, lang),
                });
            }
        }
    }
    listed
}

/// Read exactly the files of an already decoded manifest, retaining the manifest bytes
/// that the caller read. The same link checks and purpose-specific limits as registry
/// loading apply. An unreadable member makes the whole result an explicit failure.
pub fn read_pack_files(
    found: &FoundPack,
    manifest: &PackManifest,
) -> Result<Vec<(String, InputFile)>, Vec<PartProblem>> {
    read_pack_files_in(found, manifest, hbs_schema::language::Language::English)
}

/// [`read_pack_files`] whose detail of a file over its input limit is in `lang` (FR-ALL-18).
pub fn read_pack_files_in(
    found: &FoundPack,
    manifest: &PackManifest,
    lang: hbs_schema::language::Language,
) -> Result<Vec<(String, InputFile)>, Vec<PartProblem>> {
    read_pack_files_paired(found, manifest, lang).map_err(|(problems, _)| problems)
}

/// The problems of a pack's listed files, and the detail of each unreadable one in both
/// languages ([`read_pack_files_paired`]).
pub(crate) type UnreadFiles = (Vec<PartProblem>, Vec<hbs_schema::language::LocalizedText>);

/// [`read_pack_files_in`] whose failure also has the detail of each unreadable file
/// ([`PartProblem::Unreadable`], in their order) in both languages: the words of an exceeded
/// limit, or the system's words after the raw marker (package UXR-L1).
pub(crate) fn read_pack_files_paired(
    found: &FoundPack,
    manifest: &PackManifest,
    lang: hbs_schema::language::Language,
) -> Result<Vec<(String, InputFile)>, UnreadFiles> {
    let mut problems = Vec::new();
    let mut unreadable = Vec::new();
    let files = read_listed(found, manifest, &mut problems, lang, &mut unreadable);
    if problems.is_empty() {
        Ok(files
            .into_iter()
            .map(|(name, file)| (name.to_owned(), file))
            .collect())
    } else {
        Err((problems, unreadable))
    }
}

/// Whether a link lies on the path of the listed file `written` (segments joined by `/`) below
/// the pack folder `folder`: each segment's path is asked in turn, from the first folder to the
/// file itself. `is_link` answers for one path without following it; `None` when it cannot say
/// (not there, not readable), and then no later segment is asked: the read that follows reports
/// why (`Missing`, `Unreadable`).
fn passes_link(folder: &Path, written: &str, is_link: &dyn Fn(&Path) -> Option<bool>) -> bool {
    let mut at = folder.to_path_buf();
    for segment in written.split('/') {
        at.push(segment);
        match is_link(&at) {
            Some(true) => return true,
            Some(false) => {}
            None => return false,
        }
    }
    false
}

/// One `[[type]]` file: parsed into its part, or the problem that says why not.
fn type_file(written: &str, file: &InputFile, part: &mut PackPart) {
    match parse_toml(&file.bytes) {
        Ok(tree) => part.types.push(TypeFilePart {
            file: written.to_owned(),
            digest: file.digest.clone(),
            tree,
            text: text_of(&file.bytes),
        }),
        Err(TomlError::InvalidUtf8 { valid_up_to }) => part.problems.push(PartProblem::NotText {
            file: written.to_owned(),
            valid_up_to,
            bytes: file.bytes.clone(),
        }),
        Err(TomlError::Syntax { range, detail, .. }) => {
            part.problems.push(PartProblem::NotToml {
                file: written.to_owned(),
                range,
                detail,
                text: text_of(&file.bytes),
            });
        }
    }
}

/// One group `[[command]]` file: its text into its part, or the problem that it is not UTF-8.
fn group_file(id: &str, written: &str, file: &InputFile, part: &mut PackPart) {
    let text = match std::str::from_utf8(&file.bytes) {
        Ok(text) => text.to_owned(),
        Err(error) => {
            part.problems.push(PartProblem::NotText {
                file: written.to_owned(),
                valid_up_to: error.valid_up_to(),
                bytes: file.bytes.clone(),
            });
            return;
        }
    };
    // The manifest decoder reads a command id only as a type id (`hbs_bench.md` 30, 19).
    let Some(TypeId { name, major }) = TypeId::parse(id) else {
        unreachable!("hbs_files::load_registry: the decoded command id `{id}` is not a type id")
    };
    part.groups.push(GroupFilePart {
        id: CommandId {
            name,
            major: Some(major),
        },
        file: written.to_owned(),
        digest: file.digest.clone(),
        text,
    });
}

/// The declarations of a decoded manifest the registry keeps: all drivers, and
/// whether any driver or command declares `run`.
fn manifest_part(manifest: PackManifest, bytes: &[u8]) -> ManifestPart {
    let has_program_driver = manifest
        .drivers
        .iter()
        .any(|driver| matches!(driver.body, DriverBody::Run(_)));
    let version = manifest.version;
    ManifestPart {
        csv_map: None,
        id: manifest.id,
        version: format!("{}.{}.{}", version.major, version.minor, version.patch),
        license: manifest.license,
        has_program_driver,
        code_commands: {
            let mut source: Option<std::sync::Arc<str>> = None;
            manifest
                .commands
                .into_iter()
                .filter_map(|item| match item {
                    CommandEntry::Group { .. } => None,
                    CommandEntry::Code(code) => Some(hbs_catalog::CodeDeclaration {
                        id: code.id,
                        roles: code.roles,
                        effects: code.effects,
                        host_only: code.sim_host_only,
                        params: code
                            .params
                            .into_iter()
                            .map(|p| hbs_catalog::CodeParameter {
                                name: p.name,
                                declared: p.type_word,
                                range: p.range,
                                default: p.default,
                            })
                            .collect(),
                        outputs: code
                            .outputs
                            .into_iter()
                            .map(|p| hbs_catalog::CodeOutput {
                                name: p.name,
                                kind: p.kind.map(output_kind),
                                origin: p.origin,
                                class: p.class,
                            })
                            .collect(),
                        source: source
                            .get_or_insert_with(|| {
                                String::from_utf8_lossy(bytes).into_owned().into()
                            })
                            .clone(),
                    }),
                })
                .collect()
        },
        drivers: manifest
            .drivers
            .into_iter()
            .map(|driver| DriverSummary {
                id: driver.id,
                implements: driver.implements,
                groups: driver.groups,
                transports: driver.transports,
            })
            .collect(),
    }
}

/// The kind of a code command's output as the registry takes it (ADR 0059): the key and its value as
/// the manifest wrote them.
fn output_kind(kind: OutputKind) -> hbs_catalog::CodeOutputKind {
    match kind {
        OutputKind::Unit(symbol) => hbs_catalog::CodeOutputKind::Unit(symbol),
        OutputKind::Type(word) => hbs_catalog::CodeOutputKind::Type(word),
        OutputKind::Like(name) => hbs_catalog::CodeOutputKind::Like(name),
        OutputKind::LikeUnit(name) => hbs_catalog::CodeOutputKind::LikeUnit(name),
    }
}

/// The one spelling of a version requirement (`hbs_bench.md` 23): `=x.y.z`, `^x`, `^x.y`,
/// `^x.y.z`.
fn spelling(requirement: &VersionReq) -> String {
    match *requirement {
        VersionReq::Exact(version) => {
            format!("={}.{}.{}", version.major, version.minor, version.patch)
        }
        VersionReq::Caret {
            major, minor: None, ..
        } => format!("^{major}"),
        VersionReq::Caret {
            major,
            minor: Some(minor),
            patch: None,
        } => format!("^{major}.{minor}"),
        VersionReq::Caret {
            major,
            minor: Some(minor),
            patch: Some(patch),
        } => format!("^{major}.{minor}.{patch}"),
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use hbs_catalog::{PackPlace, PlaceProblem};

    use super::{folder_label, passes_link, place_problem};
    use crate::discover::{DiscoveryProblem, PackPlaces};

    fn root(name: &str) -> PathBuf {
        PathBuf::from("드라이브").join(name)
    }

    fn places() -> PackPlaces {
        PackPlaces {
            product: Some(root("제품")),
            user: Some(root("사용자")),
            project: Some(root("프로젝트")),
        }
    }

    /// A link met in a place is `Linked` with its name below that place: `<id>` in the product
    /// place, `<id>\<version>` and `<id>\<version>\pack.toml` in the user place, `<id>\pack.toml`
    /// in the project place, the empty text for the place's own folder; a version folder the
    /// project does not pin is `NotPinned` with `<id>\<version>`. Mutations caught (review: the
    /// `Linked` branch and its user-place label passed by no test): a link moved to another
    /// place, its label cut to the last component, the place's own folder named by its last
    /// component (`packs`) as if it were an entry of it.
    #[test]
    fn a_link_and_an_unpinned_folder_are_named_below_their_place() {
        let places = places();
        let linked = |place: PackPlace, path: PathBuf| {
            place_problem(&DiscoveryProblem::Linked { place, path }, &places)
        };
        let cases = [
            (PackPlace::Product, root("제품").join("std"), "std"),
            (
                PackPlace::User,
                root("사용자").join("demo").join("0.1.0"),
                "demo\\0.1.0",
            ),
            (
                PackPlace::User,
                root("사용자").join("demo").join("0.1.0").join("pack.toml"),
                "demo\\0.1.0\\pack.toml",
            ),
            (
                PackPlace::Project,
                root("프로젝트").join("acme").join("pack.toml"),
                "acme\\pack.toml",
            ),
            (PackPlace::User, root("사용자"), ""),
        ];
        for (place, path, folder) in cases {
            assert_eq!(
                linked(place, path.clone()),
                PlaceProblem::Linked {
                    place,
                    folder: folder.to_owned()
                },
                "{}",
                path.display()
            );
        }
        assert_eq!(
            place_problem(
                &DiscoveryProblem::NotPinned {
                    place: PackPlace::User,
                    path: root("사용자").join("gamma").join("2.0.0"),
                },
                &places
            ),
            PlaceProblem::NotPinned {
                place: PackPlace::User,
                folder: "gamma\\2.0.0".to_owned()
            }
        );
        assert_eq!(
            place_problem(
                &DiscoveryProblem::NotPinnedTooMany {
                    place: PackPlace::User,
                    limit: 256,
                },
                &places
            ),
            PlaceProblem::NotPinnedTooMany {
                place: PackPlace::User,
                limit: 256
            }
        );
        // A path of another place's folder is not named below this one.
        assert_eq!(
            folder_label(PackPlace::Product, &root("사용자").join("x"), &places),
            "x"
        );
    }

    /// Every segment of a listed path is asked, from the first folder to the file, and a link at
    /// any of them is found; a segment that cannot be asked stops the asking (the read reports
    /// why). Mutations caught (review F2): only the file asked (a linked folder on its path
    /// followed), only the first folder asked, a link after an unanswerable segment reported.
    #[test]
    fn a_link_anywhere_on_a_listed_path_is_found() {
        let folder = root("팩");
        let asked = std::cell::RefCell::new(Vec::new());
        let links = |linked: &'static [&'static str]| {
            let folder = folder.clone();
            let asked = &asked;
            move |path: &Path| {
                asked.borrow_mut().push(path.to_path_buf());
                let below = path.strip_prefix(&folder).ok()?;
                let text = below.to_string_lossy().replace('\\', "/");
                if text == "gone" {
                    return None;
                }
                Some(linked.contains(&text.as_str()))
            }
        };
        assert!(!passes_link(&folder, "types/x.type.toml", &links(&[])));
        assert_eq!(
            asked.take(),
            [
                folder.join("types"),
                folder.join("types").join("x.type.toml")
            ]
        );
        assert!(passes_link(
            &folder,
            "types/x.type.toml",
            &links(&["types"])
        ));
        assert!(passes_link(
            &folder,
            "types/x.type.toml",
            &links(&["types/x.type.toml"])
        ));
        assert!(passes_link(&folder, "a/b/c.hbt", &links(&["a/b"])));
        assert!(!passes_link(&folder, "gone/x", &links(&["gone/x"])));
    }
}
