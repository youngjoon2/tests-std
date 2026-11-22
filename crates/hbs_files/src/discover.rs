//! Finding the packs of the product place, the user place and the project place by their
//! manifests (design 4, "위치"). The user place holds `<id>\<version>\` folders (stage 3, S3-C
//! plan OD-12 (a)); which of its packs are considered is the loader's (the project's pins). A
//! link in a place is never followed: it is a problem (S2-C decisions 55 item 2).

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

/// The places to look in, given by the caller: the product place `<install>\packs\`, the user
/// place `<local>\hbstudio\packs\` ([`AppFolders::user_packs`](crate::AppFolders)) and the
/// project place `<project>\.hbstudio\packs\` ([`project_pack_place`](crate::project_pack_place)).
/// `None` is "no such place given": nothing is looked for there and no folder is guessed. For
/// the user place it is also what the loader reports as not read (`RegistryParts::not_read`,
/// `hbs_files.md` 29.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackPlaces {
    pub product: Option<PathBuf>,
    pub user: Option<PathBuf>,
    pub project: Option<PathBuf>,
}

/// A pack folder of a place and the exact bytes of its manifest. Nothing says the pack is
/// enabled, trusted, or that its manifest decodes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundPack {
    /// `<place>\<pack id>`; in the user place `<place>\<pack id>\<version>`.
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
    /// A folder of the product place, or a version folder of the user place, without
    /// `pack.toml`: an install says so. (A folder of the project place without one is not a
    /// pack and not a problem.)
    ManifestMissing { place: PackPlace, folder: PathBuf },
    /// The place holds more than [`PLACE_PACKS_MAX`] pack folders (in the user place: version
    /// folders, all ids together).
    TooMany { place: PackPlace, limit: usize },
    /// The manifest at `path` has more than [`MANIFEST_BYTES_MAX`] bytes.
    TooLarge {
        place: PackPlace,
        path: PathBuf,
        limit: u64,
    },
    /// The entry at `path` is a link (a junction or a symbolic link, to a folder or to a file)
    /// where a pack folder would be: in a place, or in an id folder of the user place. It is not
    /// followed: it leads out of the place.
    Linked { place: PackPlace, path: PathBuf },
}

/// What was found, per place, each list in the byte order of the folder names (in the user
/// place by the id folder, then by the version folder).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Discovery {
    pub product: Vec<FoundPack>,
    pub user: Vec<FoundPack>,
    pub project: Vec<FoundPack>,
    pub problems: Vec<DiscoveryProblem>,
}

/// The file name of a pack's manifest in its folder.
const MANIFEST: &str = "pack.toml";

/// Looks for packs in the given places: `<place>\<pack id>\pack.toml`, and in the user place
/// `<place>\<pack id>\<version>\pack.toml`, read as exact bytes (`hbs_files.md` 19). No process
/// starts, nothing is written, no other place is read.
///
/// The product place is looked at first, then the user place, then the project place; each
/// place by itself, so a problem is that of the place it was met in even when two name one
/// folder. Only the folders of a place are looked at: a file in it is not a folder, and neither
/// is a `pack.toml` that is not a file. A link (junction or symbolic link) is never followed: it
/// is [`DiscoveryProblem::Linked`]. A place with more than [`PLACE_PACKS_MAX`] pack folders
/// gives [`DiscoveryProblem::TooMany`] and no pack: no part of it is chosen. A user place that
/// is not there holds no pack and is no problem (no user pack is installed on this PC). The
/// content of a manifest is not looked at (its decoder checks its `id` against the folder
/// name), and the name of a version folder is not read as a version (the manifest says it).
pub fn discover_packs(places: &PackPlaces) -> Discovery {
    let mut problems = Vec::new();
    let product = match &places.product {
        Some(place) => look_in(PackPlace::Product, place, &mut problems),
        None => Vec::new(),
    };
    let user = match &places.user {
        Some(place) => look_in(PackPlace::User, place, &mut problems),
        None => Vec::new(),
    };
    let project = match &places.project {
        Some(place) => look_in(PackPlace::Project, place, &mut problems),
        None => Vec::new(),
    };
    Discovery {
        product,
        user,
        project,
        problems,
    }
}

/// What an entry of a listed folder is, by its own file type (`DirEntry::file_type` does not
/// follow a link).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Entry {
    Folder,
    /// A junction or a symbolic link, whatever it names.
    Link,
    /// A file, or anything else that is no folder.
    Other,
}

/// The two questions [`entry_of`] asks of a file type: `std::fs::FileType` answers them, and
/// the unit tests answer them by hand.
trait Kind {
    fn is_symlink(&self) -> bool;
    fn is_dir(&self) -> bool;
}

impl Kind for fs::FileType {
    fn is_symlink(&self) -> bool {
        fs::FileType::is_symlink(self)
    }

    fn is_dir(&self) -> bool {
        fs::FileType::is_dir(self)
    }
}

/// The kind of an entry from its own file type. On Windows `std` reports a junction and a
/// symbolic link alike as a link (a name-surrogate reparse point) and never as a folder; the
/// link is asked first all the same, so that no system's answer makes a link a folder.
fn entry_of(kind: &dyn Kind) -> Entry {
    if kind.is_symlink() {
        Entry::Link
    } else if kind.is_dir() {
        Entry::Folder
    } else {
        Entry::Other
    }
}

/// The folders of `folder` in the byte order of their names; a link among the entries is a
/// problem and is not listed. `None` when `folder` could not be listed (the problem is pushed);
/// with `absent_is_empty`, a `folder` that is not there lists no folder and is no problem.
fn folders_of(
    place: PackPlace,
    folder: &Path,
    absent_is_empty: bool,
    problems: &mut Vec<DiscoveryProblem>,
) -> Option<Vec<PathBuf>> {
    let unreadable = |path: &Path, error: io::Error| DiscoveryProblem::Unreadable {
        place,
        path: path.to_path_buf(),
        detail: error.to_string(),
    };
    let listing = match fs::read_dir(folder) {
        Ok(listing) => listing,
        Err(error) if absent_is_empty && error.kind() == ErrorKind::NotFound => {
            return Some(Vec::new());
        }
        Err(error) => {
            problems.push(unreadable(folder, error));
            return None;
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
            Ok(kind) => match entry_of(&kind) {
                Entry::Folder => folders.push(entry.path()),
                Entry::Link => problems.push(DiscoveryProblem::Linked {
                    place,
                    path: entry.path(),
                }),
                Entry::Other => {}
            },
            Err(error) => problems.push(unreadable(&entry.path(), error)),
        }
    }
    folders.sort_by(|a, b| name_bytes(a).cmp(name_bytes(b)));
    Some(folders)
}

/// The packs of one place, in the byte order of their folder names (in the user place of the
/// id folder, then of the version folder).
fn look_in(
    place: PackPlace,
    folder: &Path,
    problems: &mut Vec<DiscoveryProblem>,
) -> Vec<FoundPack> {
    let user = place == PackPlace::User;
    let Some(top) = folders_of(place, folder, user, problems) else {
        return Vec::new();
    };
    let mut folders: Vec<PathBuf> = Vec::new();
    for id_folder in top {
        let packs = if user {
            match folders_of(place, &id_folder, false, problems) {
                Some(versions) => versions,
                None => continue,
            }
        } else {
            vec![id_folder]
        };
        for pack in packs {
            if folders.len() == PLACE_PACKS_MAX {
                problems.push(DiscoveryProblem::TooMany {
                    place,
                    limit: PLACE_PACKS_MAX,
                });
                return Vec::new();
            }
            folders.push(pack);
        }
    }
    let unreadable = |path: &Path, error: io::Error| DiscoveryProblem::Unreadable {
        place,
        path: path.to_path_buf(),
        detail: error.to_string(),
    };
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

/// A folder without a manifest: a problem in the product place and in the user place (an
/// install says so), not a pack and not a problem in the project place.
fn missing(place: PackPlace, folder: PathBuf, problems: &mut Vec<DiscoveryProblem>) {
    if place != PackPlace::Project {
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

#[cfg(test)]
mod tests {
    use super::{Entry, Kind, entry_of};

    /// A file type answered by hand.
    struct Seen {
        symlink: bool,
        dir: bool,
    }

    impl Kind for Seen {
        fn is_symlink(&self) -> bool {
            self.symlink
        }

        fn is_dir(&self) -> bool {
            self.dir
        }
    }

    /// A link is a link whether or not it carries the folder attribute (a junction and a
    /// directory symbolic link do); only a plain folder is a folder. Mutations caught: a link
    /// to a folder taken as a folder (followed), a link to a file dropped as a file.
    #[test]
    fn a_link_is_a_link_and_only_a_plain_folder_is_a_folder() {
        let kind = |symlink, dir| entry_of(&Seen { symlink, dir });
        assert_eq!(kind(true, true), Entry::Link);
        assert_eq!(kind(true, false), Entry::Link);
        assert_eq!(kind(false, true), Entry::Folder);
        assert_eq!(kind(false, false), Entry::Other);
    }
}
