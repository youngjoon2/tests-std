//! Finding the packs of the product place and the project place by their manifests (design
//! 4, "위치"). The user place is not read in stage 2 (S2-C plan OD-62 (a)).

use std::path::PathBuf;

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

/// A problem met while looking; a value of the result, never a skipped pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiscoveryProblem {
    /// A place, a folder or a manifest could not be read. `detail` is the system's message.
    Unreadable { path: PathBuf, detail: String },
    /// A folder of the product place without `pack.toml`: an installed product says so. (A
    /// folder of the project place without one is not a pack and not a problem.)
    ManifestMissing { folder: PathBuf },
    /// The manifest's `id` is not the folder's name.
    FolderName { folder: PathBuf, id: String },
    /// The place holds more than [`PLACE_PACKS_MAX`] folders.
    TooMany { place: PathBuf, limit: usize },
    /// A manifest has more than [`MANIFEST_BYTES_MAX`] bytes.
    TooLarge { path: PathBuf, limit: u64 },
    /// Not in this stage's skeleton: nothing was looked at. The wave package of `hbs_files`
    /// removes it.
    NotInThisStage,
}

/// What was found, per place, each list in the byte order of the folder names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Discovery {
    pub product: Vec<FoundPack>,
    pub project: Vec<FoundPack>,
    pub problems: Vec<DiscoveryProblem>,
}

/// Looks for packs in the given places: `<place>\<pack id>\pack.toml`, read as exact bytes
/// (`hbs_files.md`, discovery). No process starts, nothing is written, no other place is read.
///
/// Stage stub: nothing found, one problem `NotInThisStage`.
pub fn discover_packs(places: &PackPlaces) -> Discovery {
    let _ = places;
    Discovery {
        product: Vec::new(),
        project: Vec::new(),
        problems: vec![DiscoveryProblem::NotInThisStage],
    }
}
