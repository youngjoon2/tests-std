//! Finding the packs of the product place, the user place and the project place by their
//! manifests (design 4, "위치"). The user place holds `<id>\<version>\` folders (stage 3, S3-C
//! plan OD-12 (a)): of it only the id folders the project pins are looked into, each found by
//! its id (ADR 0032 H), and every other entry is named once and not read. From a place's own
//! folder down, a link is never followed: it is a problem (S2-C decisions 55 item 2). Each
//! place's answer and the work done for it are bounded by [`PLACE_PACKS_MAX`].

use std::ffi::OsStr;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use hbs_catalog::PackPlace;
use hbs_schema::TypeName;

use crate::digests::digest;
use crate::input::InputFile;
use crate::limits::{InputClass, InputLimitExceeded, read_limited_exact};

/// The most entries that count (folders, links, entries that could not be read) one place
/// may hold: in the user place, among the version folders of the pinned ids, and apart from
/// them among the entries the project does not pin. More is a problem, never a silent cut.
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
    /// A folder of the product place, or a version folder of a pinned id in the user place,
    /// without `pack.toml`: an install says so. (A folder of the project place without one is
    /// not a pack and not a problem.)
    ManifestMissing { place: PackPlace, folder: PathBuf },
    /// The place holds more than [`PLACE_PACKS_MAX`] entries that count (in the user place:
    /// among the version folders of the pinned ids, all of them together). No pack of the
    /// place is given and no other problem of it.
    TooMany { place: PackPlace, limit: usize },
    /// The manifest at `path` has more than [`MANIFEST_BYTES_MAX`] bytes.
    TooLarge {
        place: PackPlace,
        path: PathBuf,
        limit: u64,
    },
    /// The entry at `path` is a link (a junction or a symbolic link, to a folder or to a file):
    /// the place's own folder, an entry of the place, an entry of an id folder of the user
    /// place, or a pack folder's `pack.toml`. It is not followed: it leads out of the place.
    Linked { place: PackPlace, path: PathBuf },
    /// A version folder `<place>\<id>\<version>` of the user place whose id the project does
    /// not pin: it is not looked into (stage 3, ADR 0032 H).
    NotPinned { place: PackPlace, path: PathBuf },
    /// The user place holds more than [`PLACE_PACKS_MAX`] entries the project does not pin:
    /// none of them is named one by one, and none is read. The pinned packs are not touched
    /// by it.
    NotPinnedTooMany { place: PackPlace, limit: usize },
}

/// What was found, per place, each list in the byte order of the folder names (in the user
/// place by the id folder, then by the version folder).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Discovery {
    pub product: Vec<FoundPack>,
    pub user: Vec<FoundPack>,
    pub project: Vec<FoundPack>,
    /// The folders of pinned ids in the user place whose version could not be read, each with
    /// the pinned id, in the order of the id and then of the path: a version folder without a
    /// readable manifest (missing, a link, too large, not readable), an entry of the id folder
    /// that is a link or could not be read, and the id folder itself when it is a link or could
    /// not be looked into (also each pinned id when the place itself is a link or holds too many
    /// version folders). Whether the pin fits them is not known (`hbs_files.md` 19).
    pub user_unknown: Vec<(TypeName, PathBuf)>,
    pub problems: Vec<DiscoveryProblem>,
}

/// The file name of a pack's manifest in its folder.
const MANIFEST: &str = "pack.toml";

/// Looks for packs in the given places: `<place>\<pack id>\pack.toml`, and in the user place
/// `<place>\<pinned id>\<version>\pack.toml`, read as exact bytes (`hbs_files.md` 19). No
/// process starts, nothing is written, no other place is read. `pinned` are the ids the
/// project pins with `[pack]` (none without a project file).
///
/// The product place is looked at first, then the user place, then the project place; each
/// place by itself, so a problem is that of the place it was met in even when two name one
/// folder. Only the folders of a place are looked at: a file in it is not a folder, and neither
/// is a `pack.toml` that is not a file. A link (junction or symbolic link) is never followed,
/// from the place's own folder down: it is [`DiscoveryProblem::Linked`]. A place with more than
/// [`PLACE_PACKS_MAX`] entries that count gives [`DiscoveryProblem::TooMany`] and no pack: no
/// part of it is chosen. Listing stops at the first entry over the bound.
///
/// In the user place each pinned id's folder `<place>\<id>` is looked up by the id, so no
/// number of other entries hides it; it is that id's folder only when its name on disk is the
/// id byte for byte. Its version folders are the packs; the bound counts them, all pinned ids
/// together. Every other entry of the place, and each version folder of an id the project does
/// not pin, is one [`DiscoveryProblem::NotPinned`] (or `Linked`, `Unreadable`) in path order,
/// not looked into; more of them than the bound are one [`DiscoveryProblem::NotPinnedTooMany`].
/// A user place that is not there holds no pack and is no problem (no user pack is installed
/// on this PC). The content of a manifest is not looked at (its decoder checks its `id`
/// against the folder name), and the name of a version folder is not read as a version (the
/// manifest says it).
pub fn discover_packs(places: &PackPlaces, pinned: &[TypeName]) -> Discovery {
    let mut problems = Vec::new();
    let product = match &places.product {
        Some(place) => look_in(PackPlace::Product, place, &mut problems),
        None => Vec::new(),
    };
    let (user, user_unknown) = match &places.user {
        Some(place) => look_in_user(place, pinned, &mut problems),
        None => (Vec::new(), Vec::new()),
    };
    let project = match &places.project {
        Some(place) => look_in(PackPlace::Project, place, &mut problems),
        None => Vec::new(),
    };
    Discovery {
        product,
        user,
        project,
        user_unknown,
        problems,
    }
}

/// What an entry of a listed folder is, by its own file type (`DirEntry::file_type` and
/// `fs::symlink_metadata` do not follow a link).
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

/// Whether the entry at `path` is itself a link (it is not followed to ask). An entry that
/// cannot be asked is not said to be one: the listing or the read that follows says why.
fn is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| entry_of(&meta.file_type()) == Entry::Link)
}

/// One entry of a listed folder that counts toward a bound.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Counted {
    Folder(PathBuf),
    Link(PathBuf),
    /// An entry whose kind could not be read (`path` is the entry), or an entry the listing
    /// could not give (`path` is the listed folder).
    Unreadable {
        path: PathBuf,
        detail: String,
    },
}

impl Counted {
    fn path(&self) -> &Path {
        match self {
            Counted::Folder(path) | Counted::Link(path) | Counted::Unreadable { path, .. } => path,
        }
    }
}

/// The answer of listing one folder.
enum Listing {
    /// The folder could not be listed (also when it is not there).
    Failed(io::Error),
    /// The entries that count, in path order: at most the bound.
    Entries(Vec<Counted>),
    /// More entries count than the bound: the listing stopped at the first one over.
    Over,
}

/// Lists `folder`, keeping at most `bound` entries that count; an entry `skip` names is not
/// looked at and does not count, and neither does a file.
fn list(folder: &Path, bound: usize, skip: &dyn Fn(&OsStr) -> bool) -> Listing {
    let listing = match fs::read_dir(folder) {
        Ok(listing) => listing,
        Err(error) => return Listing::Failed(error),
    };
    let counted = listing.filter_map(|entry| {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                return Some(Counted::Unreadable {
                    path: folder.to_path_buf(),
                    detail: error.to_string(),
                });
            }
        };
        if skip(&entry.file_name()) {
            return None;
        }
        match entry.file_type() {
            Ok(kind) => match entry_of(&kind) {
                Entry::Folder => Some(Counted::Folder(entry.path())),
                Entry::Link => Some(Counted::Link(entry.path())),
                Entry::Other => None,
            },
            Err(error) => Some(Counted::Unreadable {
                path: entry.path(),
                detail: error.to_string(),
            }),
        }
    });
    match bounded(counted, bound) {
        Some(entries) => Listing::Entries(entries),
        None => Listing::Over,
    }
}

/// The entries in path order (by their components' bytes), or `None` when there are more than
/// `bound`: no more than one entry past the bound is taken from `entries`.
fn bounded(entries: impl Iterator<Item = Counted>, bound: usize) -> Option<Vec<Counted>> {
    let mut kept = Vec::new();
    for entry in entries {
        if kept.len() == bound {
            return None;
        }
        kept.push(entry);
    }
    kept.sort_by(|left, right| left.path().cmp(right.path()));
    Some(kept)
}

/// The problem an entry that is not a folder is in `place`: a link, or an entry that could not
/// be read. `None` for a folder.
fn entry_problem(place: PackPlace, entry: &Counted) -> Option<DiscoveryProblem> {
    match entry {
        Counted::Folder(_) => None,
        Counted::Link(path) => Some(DiscoveryProblem::Linked {
            place,
            path: path.clone(),
        }),
        Counted::Unreadable { path, detail } => Some(DiscoveryProblem::Unreadable {
            place,
            path: path.clone(),
            detail: detail.clone(),
        }),
    }
}

/// The problem of a folder that could not be listed.
fn unlisted(place: PackPlace, folder: &Path, error: &io::Error) -> DiscoveryProblem {
    DiscoveryProblem::Unreadable {
        place,
        path: folder.to_path_buf(),
        detail: error.to_string(),
    }
}

/// The packs of the product or the project place, in the byte order of their folder names;
/// each entry that is a link or could not be read is a problem in that order.
fn look_in(
    place: PackPlace,
    folder: &Path,
    problems: &mut Vec<DiscoveryProblem>,
) -> Vec<FoundPack> {
    if is_link(folder) {
        problems.push(DiscoveryProblem::Linked {
            place,
            path: folder.to_path_buf(),
        });
        return Vec::new();
    }
    let entries = match list(folder, PLACE_PACKS_MAX, &|_| false) {
        Listing::Failed(error) => {
            problems.push(unlisted(place, folder, &error));
            return Vec::new();
        }
        Listing::Over => {
            problems.push(DiscoveryProblem::TooMany {
                place,
                limit: PLACE_PACKS_MAX,
            });
            return Vec::new();
        }
        Listing::Entries(entries) => entries,
    };
    let mut found = Vec::new();
    for entry in entries {
        match entry {
            Counted::Folder(pack) => {
                if let Some(pack) = manifest_of(place, pack, problems) {
                    found.push(pack);
                }
            }
            other => problems.extend(entry_problem(place, &other)),
        }
    }
    found
}

/// What the folder of a pinned id is.
enum IdFolder {
    /// Not there, not a folder, or a folder whose name on disk is not the id byte for byte
    /// (the place's listing names that one as not pinned).
    Absent,
    Link,
    Folder,
    /// It could not be asked: the system's message.
    Unreadable(String),
}

/// The folder `<place>\<id>` of a pinned id, looked up by the id. On a system whose names do
/// not tell letter case apart the lookup also finds another spelling: the folder is the id's
/// only when the system's own path of it (`fs::canonicalize`, the folder is no link) ends in
/// the id byte for byte.
fn id_folder(folder: &Path, id: &TypeName) -> IdFolder {
    let meta = match fs::symlink_metadata(folder) {
        Ok(meta) => meta,
        Err(error) if error.kind() == ErrorKind::NotFound => return IdFolder::Absent,
        Err(error) => return IdFolder::Unreadable(error.to_string()),
    };
    match entry_of(&meta.file_type()) {
        Entry::Link => IdFolder::Link,
        Entry::Other => IdFolder::Absent,
        Entry::Folder => match fs::canonicalize(folder) {
            Ok(real)
                if real
                    .file_name()
                    .is_some_and(|name| name.as_encoded_bytes() == id.as_str().as_bytes()) =>
            {
                IdFolder::Folder
            }
            Ok(_) => IdFolder::Absent,
            Err(error) => IdFolder::Unreadable(error.to_string()),
        },
    }
}

/// The packs of the user place and its folders of unknown version (`Discovery::user_unknown`).
/// The pinned ids' folders are looked up by their id, in the byte order of the id; their
/// problems come first, then those of the entries the project does not pin (`not_pinned`).
fn look_in_user(
    place: &Path,
    pinned: &[TypeName],
    problems: &mut Vec<DiscoveryProblem>,
) -> (Vec<FoundPack>, Vec<(TypeName, PathBuf)>) {
    let user = PackPlace::User;
    let mut ids: Vec<&TypeName> = pinned.iter().collect();
    ids.sort();
    ids.dedup();
    let every_id = || -> Vec<(TypeName, PathBuf)> {
        ids.iter()
            .map(|id| ((*id).clone(), place.join(id.as_str())))
            .collect()
    };
    if is_link(place) {
        problems.push(DiscoveryProblem::Linked {
            place: user,
            path: place.to_path_buf(),
        });
        return (Vec::new(), every_id());
    }
    let mut own = Vec::new();
    let mut found = Vec::new();
    let mut unknown = Vec::new();
    let mut left = PLACE_PACKS_MAX;
    for id in &ids {
        let folder = place.join(id.as_str());
        match id_folder(&folder, id) {
            IdFolder::Absent => continue,
            IdFolder::Link => {
                own.push(DiscoveryProblem::Linked {
                    place: user,
                    path: folder.clone(),
                });
                unknown.push(((*id).clone(), folder));
                continue;
            }
            IdFolder::Unreadable(detail) => {
                own.push(DiscoveryProblem::Unreadable {
                    place: user,
                    path: folder.clone(),
                    detail,
                });
                unknown.push(((*id).clone(), folder));
                continue;
            }
            IdFolder::Folder => {}
        }
        let entries = match list(&folder, left, &|_| false) {
            Listing::Failed(error) => {
                own.push(unlisted(user, &folder, &error));
                unknown.push(((*id).clone(), folder));
                continue;
            }
            Listing::Over => {
                problems.push(DiscoveryProblem::TooMany {
                    place: user,
                    limit: PLACE_PACKS_MAX,
                });
                return (Vec::new(), every_id());
            }
            Listing::Entries(entries) => entries,
        };
        left -= entries.len();
        for entry in entries {
            match entry {
                Counted::Folder(version) => match manifest_of(user, version.clone(), &mut own) {
                    Some(pack) => found.push(pack),
                    None => unknown.push(((*id).clone(), version)),
                },
                other => {
                    unknown.push(((*id).clone(), other.path().to_path_buf()));
                    own.extend(entry_problem(user, &other));
                }
            }
        }
    }
    problems.extend(own);
    problems.extend(not_pinned(place, &ids));
    (found, unknown)
}

/// The entries of the user place the project does not pin, each once, in path order: a
/// version folder of an id folder whose name is no pinned id is `NotPinned`, a link `Linked`,
/// an entry or a folder that could not be read `Unreadable`. Nothing of them is read. More than
/// [`PLACE_PACKS_MAX`] entries counted (the id folders and their entries together) are one
/// `NotPinnedTooMany` instead, the listing stopped at the first one over. A user place that is
/// not there has none.
fn not_pinned(place: &Path, pinned: &[&TypeName]) -> Vec<DiscoveryProblem> {
    let user = PackPlace::User;
    let over = || {
        vec![DiscoveryProblem::NotPinnedTooMany {
            place: user,
            limit: PLACE_PACKS_MAX,
        }]
    };
    let is_pinned = |name: &OsStr| {
        pinned
            .iter()
            .any(|id| name.as_encoded_bytes() == id.as_str().as_bytes())
    };
    let top = match list(place, PLACE_PACKS_MAX, &is_pinned) {
        Listing::Failed(error) if error.kind() == ErrorKind::NotFound => return Vec::new(),
        Listing::Failed(error) => return vec![unlisted(user, place, &error)],
        Listing::Over => return over(),
        Listing::Entries(entries) => entries,
    };
    let mut left = PLACE_PACKS_MAX - top.len();
    let mut lines = Vec::new();
    for entry in top {
        let Counted::Folder(id_folder) = entry else {
            lines.extend(entry_problem(user, &entry));
            continue;
        };
        match list(&id_folder, left, &|_| false) {
            Listing::Failed(error) => lines.push(unlisted(user, &id_folder, &error)),
            Listing::Over => return over(),
            Listing::Entries(versions) => {
                left -= versions.len();
                for version in versions {
                    match version {
                        Counted::Folder(path) => {
                            lines.push(DiscoveryProblem::NotPinned { place: user, path });
                        }
                        other => lines.extend(entry_problem(user, &other)),
                    }
                }
            }
        }
    }
    lines
}

/// The pack of the pack folder `folder`: the exact bytes of its manifest. `None`, with the
/// problem pushed, when it has none to read: a `pack.toml` that is a link (`Linked`), that is
/// not there or not a file (`ManifestMissing`, but no problem in the project place), too large
/// or not readable.
fn manifest_of(
    place: PackPlace,
    folder: PathBuf,
    problems: &mut Vec<DiscoveryProblem>,
) -> Option<FoundPack> {
    let manifest = folder.join(MANIFEST);
    let unreadable = |path: PathBuf, error: io::Error| DiscoveryProblem::Unreadable {
        place,
        path,
        detail: error.to_string(),
    };
    match fs::symlink_metadata(&manifest) {
        Ok(meta) if entry_of(&meta.file_type()) == Entry::Link => {
            problems.push(DiscoveryProblem::Linked {
                place,
                path: manifest,
            });
            return None;
        }
        Ok(meta) if meta.is_file() => {}
        Ok(_) => {
            missing(place, folder, problems);
            return None;
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {
            missing(place, folder, problems);
            return None;
        }
        Err(error) => {
            problems.push(unreadable(manifest, error));
            return None;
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
            return None;
        }
        Err(error) => {
            problems.push(unreadable(manifest, error));
            return None;
        }
    };
    Some(FoundPack {
        folder,
        manifest: InputFile {
            path: manifest,
            digest: digest(&bytes),
            bytes,
        },
    })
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
    match read_limited_exact(path, InputClass::Manifest.limits()) {
        Ok(file) => Ok(Some(file.bytes)),
        Err(error)
            if matches!(
                error
                    .get_ref()
                    .and_then(|error| error.downcast_ref::<InputLimitExceeded>()),
                Some(InputLimitExceeded::Bytes { .. })
            ) =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use hbs_catalog::PackPlace;

    use super::{Counted, DiscoveryProblem, Entry, Kind, bounded, entry_of, entry_problem};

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

    fn at(name: &str) -> PathBuf {
        PathBuf::from("자리").join(name)
    }

    /// The bound counts links and entries that could not be read as it counts folders, and
    /// takes no more than one entry past it; what it keeps is in path order. Mutations caught
    /// (review F4): a link not counted (a place of many links giving a line per link past the
    /// bound), the whole listing collected before the bound is looked at, an order of the
    /// listing kept (the system's).
    #[test]
    fn the_bound_counts_links_and_unreadable_entries_and_stops_past_it() {
        let link = |name: &str| Counted::Link(at(name));
        let entries = vec![
            link("c"),
            Counted::Folder(at("b")),
            Counted::Unreadable {
                path: at("a"),
                detail: "x".to_owned(),
            },
        ];
        assert_eq!(
            bounded(entries.clone().into_iter(), 3),
            Some(vec![
                entries[2].clone(),
                entries[1].clone(),
                entries[0].clone()
            ])
        );
        assert_eq!(bounded(entries.clone().into_iter(), 2), None);
        let links_only = vec![link("a"), link("b"), link("c")];
        assert_eq!(bounded(links_only.into_iter(), 2), None);
        let mut taken = 0;
        let endless = std::iter::repeat_with(|| {
            taken += 1;
            link("x")
        });
        assert_eq!(bounded(endless, 4), None);
        assert_eq!(taken, 5);
    }

    /// A link in a listing is `Linked` with its path and the place, an entry that could not be
    /// read `Unreadable`, a folder no problem. Mutations caught (review: the `Linked` branch
    /// passed by no test): a link dropped silently, a link said for another place.
    #[test]
    fn a_link_in_a_listing_is_linked_in_its_place() {
        assert_eq!(
            entry_problem(PackPlace::User, &Counted::Link(at("demo"))),
            Some(DiscoveryProblem::Linked {
                place: PackPlace::User,
                path: at("demo"),
            })
        );
        assert_eq!(
            entry_problem(
                PackPlace::Project,
                &Counted::Unreadable {
                    path: at("x"),
                    detail: "denied".to_owned(),
                }
            ),
            Some(DiscoveryProblem::Unreadable {
                place: PackPlace::Project,
                path: at("x"),
                detail: "denied".to_owned(),
            })
        );
        assert_eq!(
            entry_problem(PackPlace::Product, &Counted::Folder(at("std"))),
            None
        );
    }
}
