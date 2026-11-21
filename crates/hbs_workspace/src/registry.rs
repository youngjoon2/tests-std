//! The registry supply of the workspace (contract 27 row b; S2-CG plan 4.2 "registry supply",
//! 4.3 items 15 to 17; `hbs_workspace.md` 27.30).
//!
//! `Registries` finds the pack places of the open folder, loads them through
//! `hbs_files::load_registry`, builds the registry with `hbs_catalog::Registry::build` and
//! publishes it as a snapshot with a generation this service gives. This crate holds no rule
//! of its own about what a pack or a type is.

use std::path::Path;
use std::sync::Arc;

use gpui::{Context, Entity, EventEmitter};
use hbs_catalog::{CommandId, RegistrySnapshot};
use hbs_files::{FindProjectError, TomlError};
use hbs_schema::{Diagnostic, Digest};
use hbs_script::Script;
use hbs_text::TextDocument;

use crate::{Documents, IoFailure, Project};

/// The pack places the app knows without a folder. Stage 2 reads the product place only: the
/// user place is not read (S2-C plan OD-62 (a)) and the registry says so with its problem
/// `PlaceNotRead { User }`. The project place comes from the open folder.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackPlaceInputs {
    /// `<install>\packs` (`hbs_files::app_places`, `AppPlaces::product_packs`).
    pub product: Arc<Path>,
}

impl PackPlaceInputs {
    /// The places of a load with the product place `product`.
    pub fn new(product: Arc<Path>) -> PackPlaceInputs {
        PackPlaceInputs { product }
    }
}

/// The findings of a decoder about one file, with the file's text so that a consumer can show
/// the excerpt of each (`hbs_workspace::excerpt`, `hbs_files.md` 16).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileFindings {
    pub path: Arc<Path>,
    /// In the decoder's order. Their ranges are ranges of `text`.
    pub diagnostics: Arc<[Diagnostic]>,
    pub text: Arc<str>,
}

/// Why the project file `hbstudio.toml` that was found cannot be used.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectFileProblem {
    /// The file is there and could not be read.
    Unreadable(IoFailure),
    /// The bytes are no TOML document (`hbs_files::parse_toml`, with its excerpt).
    NotToml(TomlError),
    /// The decoder of contract 23 (`hbs_bench::decode_project`) gave findings with an error.
    Decode(FileFindings),
}

/// What was found of the project file for the open folder.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectFileState {
    /// No folder is open: the registry holds the product place only.
    NoFolder,
    /// No folder from the open folder up to the root holds `hbstudio.toml`
    /// (`hbs_files::find_project` answered `None`): a value, not an error. No project place, no
    /// pins.
    NotFound,
    /// `hbs_files::find_project` could not look: the answer is not known.
    SearchFailed(FindProjectError),
    /// `hbstudio.toml` was read and decoded. The findings are the decoder's that are no error
    /// (none is a value); `path` is the file's.
    Read(FileFindings),
    /// `hbstudio.toml` at `path` is there and cannot be used.
    Problem {
        path: Arc<Path>,
        problem: ProjectFileProblem,
    },
}

/// The command file of one group command of a selected pack, parsed: the lines contract 25
/// expands for a `call` of that command (`hbs_plan::PlanInput::pack_groups`, S2-C decisions
/// 29 item 2). The registry holds the command's definition only; the file stays the one source
/// of its lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackGroupFile {
    /// The command's id, as the registry holds it.
    pub id: CommandId,
    /// The file as the manifest lists it.
    pub file: Arc<str>,
    pub document: Arc<TextDocument>,
    pub script: Arc<Script>,
    pub digest: Digest,
}

/// One published registry: the snapshot, what was found of the project file, and the command
/// files of the pack groups it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistryReady {
    snapshot: RegistrySnapshot,
    project_file: ProjectFileState,
    pack_groups: Arc<[PackGroupFile]>,
}

impl RegistryReady {
    /// A published registry of these parts. The service makes them; a test of a consumer may
    /// make one by hand.
    pub fn new(
        snapshot: RegistrySnapshot,
        project_file: ProjectFileState,
        pack_groups: Arc<[PackGroupFile]>,
    ) -> RegistryReady {
        RegistryReady {
            snapshot,
            project_file,
            pack_groups,
        }
    }

    /// The registry with the generation this service gave it.
    pub fn snapshot(&self) -> &RegistrySnapshot {
        &self.snapshot
    }

    pub fn project_file(&self) -> &ProjectFileState {
        &self.project_file
    }

    /// The command files of the group commands of selected packs, in the registry's command
    /// order.
    pub fn pack_groups(&self) -> &Arc<[PackGroupFile]> {
        &self.pack_groups
    }
}

/// The state of the registry supply.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryState {
    /// A load runs. `previous` is the registry published last, if any.
    Loading { previous: Option<RegistryReady> },
    /// The registry published last; no load runs.
    Ready(RegistryReady),
    /// The registry supply is not in this stage yet (S2-CG plan G-1): package S2-G8 writes it
    /// and removes this variant.
    NotInThisStage,
}

/// What the registry supply reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryEvent {
    /// The state changed; this is the new one.
    Changed(Arc<RegistryState>),
}

/// The registry supply as a gpui entity (S2-CG plan G-10).
pub struct Registries {
    _places: PackPlaceInputs,
    _project: Entity<Project>,
    _documents: Entity<Documents>,
    state: Arc<RegistryState>,
}

impl EventEmitter<RegistryEvent> for Registries {}

impl Registries {
    /// The supply over the product place of `places` and the folder `project` has open. It
    /// follows the events of `project` (a folder opened, closed or rescanned) and of `documents`
    /// (a `Saved` of `hbstudio.toml` or of a file under a pack place).
    ///
    /// Not in this stage yet: the state is [`RegistryState::NotInThisStage`] and nothing is
    /// loaded (package S2-G8).
    pub fn new(
        places: PackPlaceInputs,
        project: Entity<Project>,
        documents: Entity<Documents>,
        _cx: &mut Context<Self>,
    ) -> Self {
        Registries {
            _places: places,
            _project: project,
            _documents: documents,
            state: Arc::new(RegistryState::NotInThisStage),
        }
    }

    /// The current state; the same `Arc` until the next `RegistryEvent::Changed`.
    pub fn state(&self) -> Arc<RegistryState> {
        Arc::clone(&self.state)
    }

    /// Loads the registry again.
    ///
    /// Not in this stage yet: nothing is loaded and no event is emitted (package S2-G8).
    pub fn reload(&mut self, _cx: &mut Context<Self>) {}
}
