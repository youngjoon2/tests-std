//! Finding the packs of the product place and the project place by their manifests (design
//! 4, "위치"). The user place is not read in stage 2 (S2-C plan OD-62 (a)).

use std::fs;
use std::io::{self, ErrorKind, Read as _};
use std::path::{Path, PathBuf};

use hbs_catalog::PackPlace;

use crate::digests::digest;
use crate::input::InputFile;

/// The most pack folders one place may hold. More is a problem, never a silent cut.
pub const PLACE_PACKS_MAX: usize = 256;

/// The most bytes a manifest may have.
pub const MANIFEST_BYTES_MAX: u64 = 1 << 20;

/// The places to look in, given by the caller: the product place `<install>\packs\` and the
/// project place `<project>\.hbstudio\packs\` ([`project_pack_place`](crate::project_pack_place)).
/// `None` is "no such place given": nothing is looked for there and no folder is guessed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackPlaces {
    pub product: Option<PathBuf>,
    pub project: Option<PathBuf>,
}

/// A pack folder of a place and the exact bytes of its manifest. Nothing says the pack is
/// enabled, trusted, or that its manifest decodes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundPack {
    /// `<place>\<pack id>`.
    pub folder: PathBuf,
    /// `<folder>\pack.toml`.
    pub manifest: InputFile,
}

/// A problem met while looking; a value of the result, never a skipped pack. Each names the
/// place it was met in, so the loader moves it to the registry without looking at its path.
/// None is about the content of a manifest: the manifest's own findings (its `id` against the
/// folder name among them) are its decoder's (`hbs_bench::decode_manifest`), called by the
/// loader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiscoveryProblem {
    /// The place, a folder of it or a manifest could not be read. `path` is what was read;
    /// `detail` is the system's message.
    Unreadable {
        place: PackPlace,
        path: PathBuf,
        detail: String,
    },
    /// A folder of the product place without `pack.toml`: an installed product says so. (A
    /// folder of the project place without one is not a pack and not a problem.)
    ManifestMissing { place: PackPlace, folder: PathBuf },
    /// The place holds more than [`PLACE_PACKS_MAX`] folders.
    TooMany { place: PackPlace, limit: usize },
    /// The manifest at `path` has more than [`MANIFEST_BYTES_MAX`] bytes.
    TooLarge {
        place: PackPlace,
        path: PathBuf,
        limit: u64,
    },
}

/// What was found, per place, each list in the byte order of the folder names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Discovery {
    pub product: Vec<FoundPack>,
    pub project: Vec<FoundPack>,
    pub problems: Vec<DiscoveryProblem>,
}

/// The file name of a pack's manifest in its folder.
const MANIFEST: &str = "pack.toml";

/// Looks for packs in the given places: `<place>\<pack id>\pack.toml`, read as exact bytes
/// (`hbs_files.md`, discovery). No process starts, nothing is written, no other place is read.
///
/// The product place is looked at first, then the project place; each place by itself, so a
/// problem is that of the place it was met in even when both name one folder. Only the folders
/// of a place are looked at: a file or a link in it is not a folder (a link would lead out of the
/// place), and neither is a `pack.toml` that is not a file. A place with more than
/// [`PLACE_PACKS_MAX`] folders gives [`DiscoveryProblem::TooMany`] and no pack: no part of it is
/// chosen. The content of a manifest is not looked at (its decoder checks its `id` against the
/// folder name).
pub fn discover_packs(places: &PackPlaces) -> Discovery {
    let mut problems = Vec::new();
    let product = match &places.product {
        Some(place) => look_in(PackPlace::Product, place, &mut problems),
        None => Vec::new(),
    };
    let project = match &places.project {
        Some(place) => look_in(PackPlace::Project, place, &mut problems),
        None => Vec::new(),
    };
    Discovery {
        product,
        project,
        problems,
    }
}

/// The packs of one place, in the byte order of their folder names.
fn look_in(
    place: PackPlace,
    folder: &Path,
    problems: &mut Vec<DiscoveryProblem>,
) -> Vec<FoundPack> {
    let unreadable = |path: &Path, error: io::Error| DiscoveryProblem::Unreadable {
        place,
        path: path.to_path_buf(),
        detail: error.to_string(),
    };
    let listing = match fs::read_dir(folder) {
        Ok(listing) => listing,
        Err(error) => {
            problems.push(unreadable(folder, error));
            return Vec::new();
        }
    };
    let mut folders: Vec<PathBuf> = Vec::new();
    for entry in listing {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                problems.push(unreadable(folder, error));
                continue;
            }
        };
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => {}
            Ok(_) => continue,
            Err(error) => {
                problems.push(unreadable(&entry.path(), error));
                continue;
            }
        }
        if folders.len() == PLACE_PACKS_MAX {
            problems.push(DiscoveryProblem::TooMany {
                place,
                limit: PLACE_PACKS_MAX,
            });
            return Vec::new();
        }
        folders.push(entry.path());
    }
    folders.sort_by(|a, b| name_bytes(a).cmp(name_bytes(b)));
    let mut found = Vec::new();
    for folder in folders {
        let manifest = folder.join(MANIFEST);
        match fs::symlink_metadata(&manifest) {
            Ok(meta) if meta.is_file() => {}
            Ok(_) => {
                missing(place, folder, problems);
                continue;
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {
                missing(place, folder, problems);
                continue;
            }
            Err(error) => {
                problems.push(unreadable(&manifest, error));
                continue;
            }
        }
        let bytes = match read_bounded(&manifest) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => {
                problems.push(DiscoveryProblem::TooLarge {
                    place,
                    path: manifest,
                    limit: MANIFEST_BYTES_MAX,
                });
                continue;
            }
            Err(error) => {
                problems.push(unreadable(&manifest, error));
                continue;
            }
        };
        found.push(FoundPack {
            folder,
            manifest: InputFile {
                path: manifest,
                digest: digest(&bytes),
                bytes,
            },
        });
    }
    found
}

/// A folder without a manifest: a problem in the product place (an installed product says so),
/// not a pack and not a problem in the project place.
fn missing(place: PackPlace, folder: PathBuf, problems: &mut Vec<DiscoveryProblem>) {
    if place == PackPlace::Product {
        problems.push(DiscoveryProblem::ManifestMissing { place, folder });
    }
}

/// The exact bytes of the manifest at `path`, or `None` when it has more than
/// [`MANIFEST_BYTES_MAX`] bytes. At most one byte more than the bound is read.
fn read_bounded(path: &Path) -> io::Result<Option<Vec<u8>>> {
    let file = fs::File::open(path)?;
    let mut bytes = Vec::new();
    file.take(MANIFEST_BYTES_MAX + 1).read_to_end(&mut bytes)?;
    let over = u64::try_from(bytes.len()).map_or(true, |length| length > MANIFEST_BYTES_MAX);
    Ok((!over).then_some(bytes))
}

/// The bytes of the last component of `path`, the folder name, as the system encodes it.
fn name_bytes(path: &Path) -> &[u8] {
    path.file_name()
        .map_or(&[][..], |name| name.as_encoded_bytes())
}
