//! What the loader hands the pure builder (contract 26): per found pack the place, the
//! manifest's declarations, the read and parsed type files with their digests and text and the
//! text of its group command files. Nothing here is decoded;
//! [`Registry::build`](crate::Registry::build) selects, merges the units and decodes. A problem
//! about a file's content carries the file's bytes (contract change S2-C4).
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
    /// One part per pack folder found, in the order product place, user place, project place,
    /// and inside a place by the bytes of the folder name (in the user place `<id>\<version>`:
    /// by the bytes of the id folder, then of the version folder). The user place gives a part
    /// only for an id the project pins with `[pack]` (S3-C plan OD-12 (a), ADR 0032 H); the
    /// loader names each other pack of it in `problems` (`PlaceProblem::NotPinned`).
    pub packs: Vec<PackPart>,
    /// `[type]` of the project file: the type name and the major it pins, in file order.
    pub type_pins: Vec<(TypeName, u32)>,
    /// `[pack]` pins of the project file that name no found pack: the id and the requirement
    /// as written, in file order.
    pub unmatched_pins: Vec<(TypeName, String)>,
    /// The places that were not read, each once: the user place when the caller gave none (the
    /// app before S3-GW2, S3-C decisions 6.3; stage 2 never read it, plan OD-62 (a)).
    pub not_read: Vec<PackPlace>,
    /// Problems of a place, not of one pack.
    pub problems: Vec<PlaceProblem>,
}

/// One pack folder as the loader found and read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackPart {
    pub place: PackPlace,
    /// The name of the pack folder as found; in the user place the two folders
    /// `<id>\<version>`.
    pub folder: String,
    /// The manifest's declarations. `None` when the manifest did not read or decode; its
    /// problems are in `problems`.
    pub manifest: Option<ManifestPart>,
    /// The state the loader gives the pack.
    pub state: PackState,
    /// The pack digest over the listed files. `None` when a listed file could not be read:
    /// such a part is never selected and has no entry in `Registry::packs` (`hbs_catalog.md`
    /// 23.4, step 3); its problems say which file.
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
    /// The file's bytes as read; they parsed, so they are UTF-8. The ranges of `tree` and of
    /// the findings of decoding it are ranges in this text, so `build` hands it on with them
    /// (`PartProblem::Findings`) and a caller can show their excerpt (`hbs_files::excerpt`).
    pub text: String,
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
///
/// A problem about the content of a file carries that file's bytes, so that the problem, also
/// inside `RegistryProblem::Pack`, names its file, the place in it and the bytes the excerpt of
/// that place is made from (`hbs_files.md` 16.1). This crate does not make the excerpt: the
/// excerpt is `hbs_files`' type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PartProblem {
    /// `pack.toml` did not decode: the findings of the manifest decoder, ranges in `text`,
    /// the manifest as read.
    Manifest {
        diagnostics: Vec<Diagnostic>,
        text: String,
    },
    /// The manifest or a type file is UTF-8 but not TOML: the parser's range in `text`, the
    /// file as read, and the parser's text.
    NotToml {
        file: String,
        range: Option<ByteRange>,
        detail: String,
        text: String,
    },
    /// The manifest, a type file or a command file whose bytes are not UTF-8: the length of
    /// the longest UTF-8 prefix of `bytes`, the file as read.
    NotText {
        file: String,
        valid_up_to: usize,
        bytes: Vec<u8>,
    },
    /// A listed file is not there. Every file a `[[type]]` or `[[command]]` of a decoded
    /// manifest names is listed: the manifest decoder refuses another (`file-not-listed`).
    Missing { file: String },
    /// A listed file is there but could not be read. `detail` is the system's message.
    Unreadable { file: String, detail: String },
    /// Findings of decoding a type file or of parsing a command file, ranges in `text`, the
    /// file as read. Made by `build`.
    Findings {
        file: String,
        diagnostics: Vec<Diagnostic>,
        text: String,
    },
}

/// What is wrong with a place, as discovery found it (`hbs_files::discover_packs`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlaceProblem {
    /// The place or a folder in it could not be listed, or a manifest could not be read. `path`
    /// is the path the loader looked at; parts that are not Unicode are U+FFFD.
    Unreadable {
        place: PackPlace,
        path: String,
        detail: String,
    },
    /// A folder of the product place, or a version folder of the user place, without
    /// `pack.toml`.
    ManifestMissing { place: PackPlace, folder: String },
    /// The place holds more pack folders than the loader's bound. Nothing is cut silently.
    TooMany { place: PackPlace, limit: usize },
    /// A manifest larger than the loader's bound.
    TooLarge {
        place: PackPlace,
        folder: String,
        limit: u64,
    },
    /// An entry of the place that is a link (a junction or a symbolic link), where a pack
    /// folder would be: not followed, since it leads out of the place (S2-C decisions 55 item
    /// 2, contract change S3-CS). `folder` is its name in the place (in the user place also
    /// `<id>\<version>`).
    Linked { place: PackPlace, folder: String },
    /// A pack of the user place (`<id>\<version>`) whose id the project does not pin with
    /// `[pack]`: it is not considered and is not a part (S3-C plan OD-12 (a), ADR 0032 H).
    NotPinned { place: PackPlace, folder: String },
}
