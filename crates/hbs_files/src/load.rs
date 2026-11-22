//! Loading the registry parts (contract 26, `hbs_files.md` 29.1): discovery, reading the
//! listed files, digests, parsing the type files, and the mapping of the manifest model of
//! `hbs_bench` to the plain parts of `hbs_catalog` (plan OD-48 (b)). Selection, the unit table
//! and decoding are `hbs_catalog::Registry::build`.

use std::io::ErrorKind;
use std::path::{Component, Path};

use hbs_bench::{CommandEntry, DriverBody, PackManifest, Project, VersionReq, decode_manifest};
use hbs_catalog::{
    CommandId, DriverSummary, GroupFilePart, ManifestPart, PackPart, PackPlace, PackState,
    PartProblem, PinFit, PlaceProblem, RegistryParts, TypeFilePart,
};
use hbs_schema::{Decoded, Digest, TypeId, TypeName};

use crate::codec::{TomlError, parse_toml};
use crate::digests::pack_digest;
use crate::discover::{DiscoveryProblem, FoundPack, PackPlaces, discover_packs};
use crate::input::{InputFile, read_exact};
use crate::product::product_state;

/// The manifest's own path among the listed files.
const MANIFEST_FILE: &str = "pack.toml";

/// The parts of a registry from the given places (`hbs_files.md` 29.1). `project` is the
/// decoded project file of the project the places belong to, `None` without one. `states`
/// names the state of a pack by its id (the trust record of this PC from stage 3 on): a pack it
/// does not name is, in the product place, what the check of the product packs gives
/// ([`product_state`](crate::product_state): `Product` or `ProductUnverified`), and
/// `NotEnabled` in the user and the project place, never `Enabled`. The user place is read when
/// it is given; when it is not, the parts say so (`not_read`). It never fails: problems are
/// values of the parts.
///
/// One part per pack folder discovery found, product place first, then the user place, then
/// the project place, each place in the byte order of its folder names. Of the user place only
/// the packs whose id folder the project pins with `[pack]` are parts (S3-C plan OD-12 (a),
/// ADR 0032 H); each other one is the problem `NotPinned`, after the problems of discovery, and
/// nothing of it is read beyond the manifest discovery read. A manifest is parsed and decoded
/// with its (id) folder name as the expected id; a pack whose manifest has a finding has no
/// manifest and nothing else is read for it. The files a decoded manifest lists are read once
/// each (`pack.toml` is the manifest discovery read); its type and group command files are
/// those bytes.
pub fn load_registry(
    places: &PackPlaces,
    project: Option<&Project>,
    states: &[(TypeName, PackState)],
) -> RegistryParts {
    let discovery = discover_packs(places);
    let user_root = places.user.as_deref();
    let mut problems: Vec<PlaceProblem> = discovery
        .problems
        .iter()
        .map(|problem| place_problem(problem, user_root))
        .collect();
    let pinned = |id: &str| {
        project.is_some_and(|project| project.packs.iter().any(|pin| pin.id.as_str() == id))
    };
    let mut packs: Vec<PackPart> = Vec::new();
    for pack in &discovery.product {
        let folder = name_of(&pack.folder);
        packs.push(pack_part(
            PackPlace::Product,
            pack,
            &folder,
            &folder,
            project,
            states,
        ));
    }
    let mut not_pinned = Vec::new();
    for pack in &discovery.user {
        let id = pack
            .folder
            .parent()
            .map_or_else(|| name_of(&pack.folder), name_of);
        let folder = folder_label(PackPlace::User, &pack.folder, user_root);
        if pinned(&id) {
            packs.push(pack_part(
                PackPlace::User,
                pack,
                &folder,
                &id,
                project,
                states,
            ));
        } else {
            not_pinned.push(PlaceProblem::NotPinned {
                place: PackPlace::User,
                folder,
            });
        }
    }
    problems.extend(not_pinned);
    for pack in &discovery.project {
        let folder = name_of(&pack.folder);
        packs.push(pack_part(
            PackPlace::Project,
            pack,
            &folder,
            &folder,
            project,
            states,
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
    RegistryParts {
        packs,
        type_pins,
        unmatched_pins,
        not_read: match places.user {
            Some(_) => Vec::new(),
            None => vec![PackPlace::User],
        },
        problems,
    }
}

/// A discovery problem as a problem of the registry's place, in the place it was met in. A path
/// is its text, the parts that are not Unicode U+FFFD. A folder is its name in the place: in
/// the user place (`user_root`) its path below the place, `<id>` or `<id>\<version>`.
fn place_problem(problem: &DiscoveryProblem, user_root: Option<&Path>) -> PlaceProblem {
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
            folder: folder_label(*place, folder, user_root),
        },
        DiscoveryProblem::TooMany { place, limit } => PlaceProblem::TooMany {
            place: *place,
            limit: *limit,
        },
        DiscoveryProblem::TooLarge { place, path, limit } => PlaceProblem::TooLarge {
            place: *place,
            folder: match path.parent() {
                Some(folder) => folder_label(*place, folder, user_root),
                None => name_of(path),
            },
            limit: *limit,
        },
        DiscoveryProblem::Linked { place, path } => PlaceProblem::Linked {
            place: *place,
            folder: folder_label(*place, path, user_root),
        },
    }
}

/// The name of a folder in its place: the last component of `path`; in the user place its
/// components below `user_root` joined by `\` (`<id>\<version>`, or `<id>` for an entry of the
/// place itself). A path not below the root (never one discovery gives) is its last component.
fn folder_label(place: PackPlace, path: &Path, user_root: Option<&Path>) -> String {
    let below = match (place, user_root) {
        (PackPlace::User, Some(root)) => path.strip_prefix(root).ok(),
        _ => None,
    };
    match below {
        Some(below) => {
            let names: Vec<String> = below
                .components()
                .filter_map(|component| match component {
                    Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
                    _ => None,
                })
                .collect();
            if names.is_empty() {
                name_of(path)
            } else {
                names.join("\\")
            }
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
    folder: &str,
    id: &str,
    project: Option<&Project>,
    states: &[(TypeName, PackState)],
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
    let Some(manifest) = decoded_manifest(&found.manifest, id, &mut part.problems) else {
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
    let listed = read_listed(found, &manifest, &mut part.problems);
    if listed.len() == manifest.files.len() {
        let lines: Vec<(String, Digest)> = listed
            .iter()
            .map(|(path, file)| ((*path).to_owned(), file.digest.clone()))
            .collect();
        part.digest = Some(pack_digest(&lines));
    }
    part.state = match states.iter().find(|(named, _)| *named == manifest.id) {
        Some((_, state)) => *state,
        None if place == PackPlace::Product => {
            let version = manifest.version;
            let version = format!("{}.{}.{}", version.major, version.minor, version.patch);
            product_state(&manifest.id, &version, part.digest.as_ref())
        }
        None => place_state(place),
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
    part.manifest = Some(manifest_part(manifest));
    part
}

/// The manifest parsed and decoded with the folder name as the expected id, or `None` with the
/// problem that says why, carrying the manifest's bytes.
fn decoded_manifest(
    manifest: &InputFile,
    folder: &str,
    problems: &mut Vec<PartProblem>,
) -> Option<PackManifest> {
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
        } if diagnostics.is_empty() => Some(manifest),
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
/// that did not read is a problem instead.
fn read_listed<'m>(
    found: &FoundPack,
    manifest: &'m PackManifest,
    problems: &mut Vec<PartProblem>,
) -> Vec<(&'m str, InputFile)> {
    let mut listed = Vec::new();
    for path in &manifest.files {
        let written = path.value.as_str();
        if written == MANIFEST_FILE {
            listed.push((written, found.manifest.clone()));
            continue;
        }
        let on_disk = written
            .split('/')
            .fold(found.folder.clone(), |at, segment| at.join(segment));
        match read_exact(&on_disk) {
            Ok(file) => listed.push((written, file)),
            Err(error) if error.kind() == ErrorKind::NotFound => {
                problems.push(PartProblem::Missing {
                    file: written.to_owned(),
                });
            }
            Err(error) => problems.push(PartProblem::Unreadable {
                file: written.to_owned(),
                detail: error.to_string(),
            }),
        }
    }
    listed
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

/// The declarations of a decoded manifest the registry keeps: the descriptor drivers, and
/// whether any driver or command declares `run`.
fn manifest_part(manifest: PackManifest) -> ManifestPart {
    let has_code = manifest
        .drivers
        .iter()
        .any(|driver| matches!(driver.body, DriverBody::Run(_)))
        || manifest
            .commands
            .iter()
            .any(|command| matches!(command, CommandEntry::Code(_)));
    let version = manifest.version;
    ManifestPart {
        id: manifest.id,
        version: format!("{}.{}.{}", version.major, version.minor, version.patch),
        license: manifest.license,
        has_code,
        drivers: manifest
            .drivers
            .into_iter()
            .filter(|driver| matches!(driver.body, DriverBody::Descriptor(_)))
            .map(|driver| DriverSummary {
                id: driver.id,
                implements: driver.implements,
                groups: driver.groups,
                transports: driver.transports,
            })
            .collect(),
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
