//! What the loader hands the pure builder (contract 26): per found pack the place, the
//! manifest's declarations, the read and parsed type files with their digests and the text of
//! its group command files. Nothing here is decoded; [`Registry::build`](crate::Registry::build)
//! selects, merges the units and decodes.
//!
//! The loader is `hbs_files::load_registry` (IO). This crate never sees a manifest type: the
//! mapping from `hbs_bench::PackManifest` is the loader's (plan OD-48 (b)).

use hbs_schema::{Diagnostic, Digest, Tree, TypeName};
use hbs_text::ByteRange;

use crate::command::CommandId;
use crate::pack::{DriverSummary, PackPlace, PackState};

/// Everything the loader found and read, as plain data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistryParts {
    /// One part per pack folder found, in the order product place, project place, and inside a
    /// place by the bytes of the folder name.
    pub packs: Vec<PackPart>,
    /// `[type]` of the project file: the type name and the major it pins, in file order.
    pub type_pins: Vec<(TypeName, u32)>,
    /// `[pack]` pins of the project file that name no found pack: the id and the requirement
    /// as written, in file order.
    pub unmatched_pins: Vec<(TypeName, String)>,
    /// The places that were not read, each once (in stage 2 the user place, plan OD-62 (a)).
    pub not_read: Vec<PackPlace>,
    /// Problems of a place, not of one pack.
    pub problems: Vec<PlaceProblem>,
}

/// One pack folder as the loader found and read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackPart {
    pub place: PackPlace,
    /// The name of the pack folder as found.
    pub folder: String,
    /// The manifest's declarations. `None` when the manifest did not read or decode; its
    /// problems are in `problems`.
    pub manifest: Option<ManifestPart>,
    /// The state the loader gives the pack.
    pub state: PackState,
    /// The pack digest over the listed files. `None` when a listed file could not be read.
    pub digest: Option<Digest>,
    /// How the project's `[pack]` pin for this id, if any, fits the manifest's version.
    pub pin: PinFit,
    /// The `[[type]]` files that read and parsed, in manifest order.
    pub types: Vec<TypeFilePart>,
    /// The group `[[command]]` entries whose file read, in manifest order.
    pub groups: Vec<GroupFilePart>,
    /// What the loader found wrong with this pack, in the order it found it.
    pub problems: Vec<PartProblem>,
}

/// What a decoded manifest declares, besides its type and command files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestPart {
    pub id: TypeName,
    /// `major.minor.patch`.
    pub version: String,
    pub license: String,
    /// Some entry of the manifest declares `run` (a driver or a code command). Such a pack
    /// contributes nothing in stage 2 (plan OD-4 (b)).
    pub has_code: bool,
    /// The descriptor drivers, in manifest order. Drivers that declare `run` are not listed;
    /// `has_code` says they exist.
    pub drivers: Vec<DriverSummary>,
}

/// How the project file's `[pack]` pin of this pack's id fits its version. The loader
/// compares with `hbs_bench::VersionReq::matches`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PinFit {
    /// No pin names this id, or there is no project file.
    NotPinned,
    Fits,
    /// The requirement as written.
    Unfit {
        wanted: String,
    },
}

/// One type file of a pack, read and parsed, not decoded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeFilePart {
    /// The path as the manifest writes it.
    pub file: String,
    pub digest: Digest,
    pub tree: Tree,
}

/// One group command of a pack: its id from the manifest and the text of its command file,
/// not parsed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupFilePart {
    pub id: CommandId,
    /// The path as the manifest writes it.
    pub file: String,
    pub digest: Digest,
    pub text: String,
}

/// What is wrong with one pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PartProblem {
    /// `pack.toml` did not decode: the findings of the manifest decoder, ranges in its bytes.
    Manifest { diagnostics: Vec<Diagnostic> },
    /// The manifest or a type file is not TOML: the parser's range and text.
    NotToml {
        file: String,
        range: Option<ByteRange>,
        detail: String,
    },
    /// A command file whose bytes are not UTF-8.
    NotText { file: String },
    /// A listed file, or a file a `[[type]]` or `[[command]]` names, is not there.
    Missing { file: String },
    /// A file is there but could not be read, or is larger than the loader's bound.
    Unreadable { file: String, detail: String },
    /// A file a `[[type]]` or `[[command]]` names that `files` does not list. It is not read.
    NotListed { file: String },
    /// Findings of decoding a type file or of parsing a command file. Made by `build`.
    Findings {
        file: String,
        diagnostics: Vec<Diagnostic>,
    },
}

/// What is wrong with a place, as discovery found it (`hbs_files::discover_packs`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlaceProblem {
    /// The place or a folder in it could not be listed. `path` is the path the loader looked
    /// at; parts that are not Unicode are U+FFFD.
    Unreadable {
        place: PackPlace,
        path: String,
        detail: String,
    },
    /// A folder of the product place without `pack.toml`.
    ManifestMissing { place: PackPlace, folder: String },
    /// The manifest's `id` is not the folder's name.
    FolderName {
        place: PackPlace,
        folder: String,
        id: String,
    },
    /// The place holds more pack folders than the loader's bound. Nothing is cut silently.
    TooMany { place: PackPlace, limit: usize },
    /// A manifest larger than the loader's bound.
    TooLarge {
        place: PackPlace,
        folder: String,
        limit: u64,
    },
    /// The loader's stage stub (plan C-1): nothing was looked at. The wave package of
    /// `hbs_files` (S2-N8) removes it.
    NotInThisStage,
}
