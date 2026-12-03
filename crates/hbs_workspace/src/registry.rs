//! The registry supply of the workspace (contract 27 row b; S2-CG plan 4.2 "registry supply",
//! 4.3 items 15 to 17; `hbs_workspace.md` 27.30).
//!
//! `Registries` finds the pack places of the open folder, loads them through
//! `hbs_files::load_registry_with_drivers`, builds the registry with
//! `hbs_catalog::Registry::build` and publishes it as a snapshot with a generation this service
//! gives. This crate holds no rule of its own about what a pack or a type is.
//!
//! The finding, reading, loading and building of one registry (`build`) blocks and runs on
//! the gpui background executor; the service places the result on the foreground.

mod drivers;

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{ErrorKind, Read};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{AppContext, Context, Entity, EventEmitter, Subscription};
use hbs_bench::Project as ProjectValue;
use hbs_catalog::{
    CommandId, CommandKind, CommandOrigin, Generation, GroupFilePart, Registry, RegistrySnapshot,
};
use hbs_files::{
    FindProjectError, PROJECT_FILE, PackPlaces, TomlError, find_project,
    load_registry_with_drivers, parse_toml, project_pack_place, registry_content_digest,
};
use hbs_schema::{Diagnostic, Digest, Name, TypeName, UnitTable};
use hbs_script::Script;
use hbs_text::TextDocument;

use crate::{DocumentEvent, Documents, IoFailure, Project, ProjectEvent, ProjectState};

/// Pack places and the read-only machine store supplied by the application.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackPlaceInputs {
    /// `<install>\packs` (`hbs_files::app_places`, `AppPlaces::product_packs`).
    pub product: Arc<Path>,
    user: Option<Arc<Path>>,
    trust_root: Option<Result<crate::StoreRoot, crate::StoreError>>,
}

impl PackPlaceInputs {
    /// The places of a load with the product place `product`.
    pub fn new(product: Arc<Path>) -> PackPlaceInputs {
        PackPlaceInputs {
            product,
            user: None,
            trust_root: None,
        }
    }
}

impl PackPlaceInputs {
    pub fn with_user(mut self, user: Arc<Path>) -> Self {
        self.user = Some(user);
        self
    }
    pub fn user(&self) -> Option<&Arc<Path>> {
        self.user.as_ref()
    }
    pub fn with_trust_root(mut self, root: Result<crate::StoreRoot, crate::StoreError>) -> Self {
        self.trust_root = Some(root);
        self
    }
    pub fn trust_root(&self) -> Option<&Result<crate::StoreRoot, crate::StoreError>> {
        self.trust_root.as_ref()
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
    /// The project file is larger than its input limit, or a line of it is longer than the
    /// line limit (`hbs_files::InputClass::Project`, `hbs_files.md` 35): the value, which the
    /// screen words in its own language (`InputLimitExceeded::message_in`). Package FU-LANG:
    /// before, the English `Display` of the value was held as the read detail of an
    /// `InputError`, which a Korean window showed as English text called the system's message.
    Limit(hbs_files::InputLimitExceeded),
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
    /// See [`RegistryReady::group_command_files`].
    group_files: Arc<[PathBuf]>,
    drivers: Arc<[crate::BenchDriverFields]>,
    /// What each of `drivers` declares in its descriptor besides its fields, in the same order
    /// (FX-WIZ2).
    declared: Arc<[drivers::Declared]>,
    trust_problem: Option<Arc<crate::StoreError>>,
    offers: Arc<[GroupOffer]>,
    group_problem: Option<hbs_plan::ReachError>,
    /// See [`RegistryReady::csv_maps`].
    csv_maps: Arc<[PackCsvMap]>,
}

/// The CSV map a pack declares (`csv-map.toml`, ADR 0038, ADR 0056), as the pack manager says it
/// (package CSVD-G): how many commands the map declares and the types its entries name that the
/// pack itself does not give, each with the selected pack that gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackCsvMap {
    pub pack: TypeName,
    pub version: String,
    pub digest: Digest,
    /// The `[[command]]` entries of the map.
    pub commands: usize,
    /// The types the entries name (`type`) that the pack does not contribute, each once in type
    /// id order, with the selected pack that contributes it; `None` when no selected pack does.
    pub outer_types: Vec<(hbs_schema::TypeId, Option<TypeName>)>,
}

impl RegistryReady {
    /// A published registry of these parts. The service makes them; a test of a consumer may
    /// make one by hand.
    pub fn new(
        snapshot: RegistrySnapshot,
        project_file: ProjectFileState,
        pack_groups: Arc<[PackGroupFile]>,
    ) -> RegistryReady {
        let (offers, group_problem) = group_offers(&snapshot.registry, &pack_groups);
        RegistryReady {
            offers: offers.into(),
            group_problem,
            snapshot,
            project_file,
            pack_groups,
            group_files: Arc::from([]),
            drivers: Arc::from([]),
            declared: Arc::from([]),
            trust_problem: None,
            csv_maps: Arc::from([]),
        }
    }

    /// The CSV maps the packs declare that read, in the loader's pack order (package CSVD-G):
    /// what the pack manager says of each. A map that does not read is a registry problem, not
    /// one of these. Empty for a registry made by hand with [`RegistryReady::new`].
    pub fn csv_maps(&self) -> &Arc<[PackCsvMap]> {
        &self.csv_maps
    }

    /// The files the packs of the places declare as the files of their group commands (each
    /// manifest's `[[command]]` with a `file` that read; `<place>\<pack folder>\<file>`), of
    /// every pack found, selected or not, in the loader's order (FX-UI3): such a file is a pack's
    /// declaration, no test file of its own, and the project check leaves it out (FR judgment
    /// 96 on the FX-PRJ request 3). Empty for a registry made by hand with
    /// [`RegistryReady::new`].
    pub fn group_command_files(&self) -> &[PathBuf] {
        &self.group_files
    }

    /// The registry with the generation this service gave it.
    pub fn snapshot(&self) -> &RegistrySnapshot {
        &self.snapshot
    }

    pub fn bench_drivers(&self) -> &[crate::BenchDriverFields] {
        &self.drivers
    }

    /// The channels the descriptor of the bench driver `driver` declares (`channels = { first,
    /// count }`, `hbs_bench.md` 32.2): the numbers its channels are named by, in decimal (design
    /// 14: `channels = { first = 1, count = 8 }` and the wiring `relay1.3`). `None` when the
    /// descriptor declares no channels, and when no bench driver has the id. Of two declarations
    /// of one id, the first one's in the order of [`RegistryReady::bench_drivers`] (FX-WIZ2).
    pub fn bench_driver_channels(&self, driver: &TypeName) -> Option<Range<u32>> {
        self.declared_by(driver)?.channels.clone()
    }

    /// The identity fields the descriptor of the bench driver `driver` declares: the names its
    /// `identify` reply captures (`hbs_bench.md` 32.3), in the reply's order, each once. `None`
    /// when it declares no identity query (`identify = "none"`), and when no bench driver has the
    /// id. Of two declarations of one id, the first one's (FX-WIZ2).
    pub fn bench_driver_identity(&self, driver: &TypeName) -> Option<&[Name]> {
        self.declared_by(driver)?.identity.as_deref()
    }

    fn declared_by(&self, driver: &TypeName) -> Option<&drivers::Declared> {
        let index = self.drivers.iter().position(|d| d.driver == *driver)?;
        self.declared.get(index)
    }

    pub fn group_problem(&self) -> Option<&hbs_plan::ReachError> {
        self.group_problem.as_ref()
    }
    pub(crate) fn offers(&self) -> &[GroupOffer] {
        &self.offers
    }

    pub fn trust_problem(&self) -> Option<&crate::StoreError> {
        self.trust_problem.as_deref()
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

/// One command file of one pack. Its group declarations share a single plan input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GroupOffer {
    pub(crate) first: usize,
    pub(crate) ids: Vec<CommandId>,
}
fn group_offers(
    registry: &Registry,
    groups: &[PackGroupFile],
) -> (Vec<GroupOffer>, Option<hbs_plan::ReachError>) {
    let origins: HashMap<_, _> = registry
        .commands()
        .iter()
        .filter_map(|command| match &command.origin {
            CommandOrigin::Pack(pack) => Some((&command.id, pack)),
            _ => None,
        })
        .collect();
    let mut offers = Vec::<GroupOffer>::new();
    let mut by_file = HashMap::new();
    let mut owners = HashMap::new();
    let mut problem = None;
    for (index, group) in groups.iter().enumerate() {
        let key = (
            origins.get(&group.id).copied(),
            group.file.as_ref(),
            &group.digest,
        );
        let file = *by_file.entry(key).or_insert_with(|| {
            offers.push(GroupOffer {
                first: index,
                ids: Vec::new(),
            });
            offers.len() - 1
        });
        if let Some(previous) = owners.insert(&group.id, file) {
            if previous != file && problem.is_none() {
                problem = Some(hbs_plan::ReachError::OfferedTwice {
                    id: group.id.clone(),
                });
            }
        } else {
            offers[file].ids.push(group.id.clone());
        }
    }
    (offers, problem)
}

/// The state of the registry supply.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryState {
    /// A load runs. `previous` is the registry published last, if any.
    Loading { previous: Option<RegistryReady> },
    /// The registry published last; no load runs.
    Ready(RegistryReady),
}

/// What the registry supply reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryEvent {
    /// The state changed; this is the new one.
    Changed(Arc<RegistryState>),
}

/// The registry supply as a gpui entity (S2-CG plan G-10).
pub struct Registries {
    places: PackPlaceInputs,
    /// The project and the documents whose events this service follows, held as long as it
    /// lives.
    _project: Entity<Project>,
    documents: Entity<Documents>,
    /// The subscriptions to their events (27.30 item 8).
    _events: [Subscription; 2],
    state: Arc<RegistryState>,
    /// The registry published last.
    published: Option<RegistryReady>,
    /// The generation given last; 0 before the first publication.
    generation: u64,
    /// The root of the open folder as the project's last state names it (`Scanning`, `Ready`,
    /// `Failed`); `None` with no folder.
    root: Option<Arc<Path>>,
    /// The generation of the project snapshot of the last `Ready` this service built for: a new
    /// snapshot of the same scan (an index, the unsaved entries) builds nothing (27.30 item 8).
    scan: Option<u64>,
    /// A build runs. There is at most one (27.30 item 7).
    running: bool,
    #[cfg(feature = "fixtures")]
    pub(crate) hold_publication: bool,
    #[cfg(feature = "fixtures")]
    held: Option<(Option<Arc<Path>>, Built)>,
    /// A build starts when the running one has ended: the requests made while it ran, merged
    /// into one.
    waiting: bool,
    /// The files whose `Saved` builds again, as canonical paths (the paths of `Documents`).
    watched: Watched,
}

/// The canonical paths the last build found: the project file and the pack places it read.
#[derive(Clone, Debug, Default)]
struct Watched {
    project_file: Option<PathBuf>,
    places: Vec<PathBuf>,
}

impl Watched {
    /// Whether `file` (a canonical path) is the project file or a file under a pack place.
    fn holds(&self, file: &Path) -> bool {
        self.project_file.as_deref() == Some(file)
            || self
                .places
                .iter()
                .any(|place| file.starts_with(place) && file != place)
    }
}

impl EventEmitter<RegistryEvent> for Registries {}

impl Registries {
    /// The supply over the product place of `places` and the folder `project` has open. It
    /// follows the events of `project` (a folder opened, closed or rescanned) and of `documents`
    /// (a `Saved` of `hbstudio.toml` or of a file under a pack place), and starts the first
    /// build at once: the state is `Loading { previous: None }` until it ends.
    pub fn new(
        places: PackPlaceInputs,
        project: Entity<Project>,
        documents: Entity<Documents>,
        cx: &mut Context<Self>,
    ) -> Self {
        let events = [
            cx.subscribe(&project, |registries, _, event: &ProjectEvent, cx| {
                registries.project_event(event, cx);
            }),
            cx.subscribe(&documents, |registries, _, event: &DocumentEvent, cx| {
                registries.document_event(event, cx);
            }),
        ];
        let state = project.read(cx).state();
        let mut registries = Registries {
            places,
            _project: project,
            documents,
            _events: events,
            state: Arc::new(RegistryState::Loading { previous: None }),
            published: None,
            generation: 0,
            root: root_of(&state),
            scan: match &*state {
                ProjectState::Ready(snapshot) => Some(snapshot.generation()),
                ProjectState::NoFolder
                | ProjectState::Scanning { .. }
                | ProjectState::Failed { .. } => None,
            },
            running: false,
            #[cfg(feature = "fixtures")]
            hold_publication: false,
            #[cfg(feature = "fixtures")]
            held: None,
            waiting: false,
            watched: Watched::default(),
        };
        registries.start(cx);
        registries
    }

    /// The folder of `pack` in the place `place`, formed from the places this service was given
    /// and the published project file: `None` when the registry holds no copy of the pack
    /// there, when this run has no user place, or when the project file was not read. No
    /// directory is enumerated on the UI thread.
    pub fn pack_folder(
        &self,
        pack: &hbs_catalog::PackEntry,
        place: hbs_catalog::PackPlace,
    ) -> Option<PathBuf> {
        use hbs_catalog::PackPlace;
        if !pack.places.contains(&place) {
            return None;
        }
        let id = pack.id.as_str();
        match place {
            PackPlace::Product => Some(self.places.product.join(id)),
            PackPlace::User => Some(self.places.user()?.join(id).join(&pack.version)),
            PackPlace::Project => match self.published.as_ref()?.project_file() {
                ProjectFileState::Read(file) => {
                    Some(project_pack_place(file.path.parent()?).join(id))
                }
                _ => None,
            },
        }
    }
    /// The current state; the same `Arc` until the next `RegistryEvent::Changed`.
    pub fn state(&self) -> Arc<RegistryState> {
        Arc::clone(&self.state)
    }

    /// Loads the registry again. While a build runs, it starts when that one has ended, and
    /// requests made meanwhile are one.
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.request(cx);
    }

    /// A folder opened, closed or scanned builds again (27.30 item 8): a state `NoFolder`, a
    /// `Failed`, or a `Ready` of another scan than the one built for. `Scanning` builds
    /// nothing; it names the root, which the result of a running build is checked against.
    fn project_event(&mut self, event: &ProjectEvent, cx: &mut Context<Self>) {
        let ProjectEvent::Changed(state) = event else {
            return;
        };
        self.root = root_of(state);
        let build = match &**state {
            ProjectState::Ready(snapshot) => {
                let other = self.scan != Some(snapshot.generation());
                self.scan = Some(snapshot.generation());
                other
            }
            ProjectState::NoFolder | ProjectState::Failed { .. } => {
                self.scan = None;
                true
            }
            ProjectState::Scanning { .. } => false,
        };
        if build {
            self.request(cx);
        }
    }

    /// A `Saved` of the project file or of a file under a pack place builds again (27.30 item
    /// 8). The file is compared by its canonical path.
    fn document_event(&mut self, event: &DocumentEvent, cx: &mut Context<Self>) {
        let DocumentEvent::Saved { id, .. } = event else {
            return;
        };
        let watched = self
            .documents
            .read(cx)
            .file(*id)
            .is_some_and(|file| self.watched.holds(file));
        if watched {
            self.request(cx);
        }
    }

    fn request(&mut self, cx: &mut Context<Self>) {
        if self.running {
            self.waiting = true;
        } else {
            self.start(cx);
        }
    }

    /// Starts a build of the open folder on the background executor. The state becomes
    /// `Loading` with the registry published last, unless it is `Loading` already (a build
    /// whose result was not placed published nothing).
    fn start(&mut self, cx: &mut Context<Self>) {
        self.running = true;
        if !matches!(*self.state, RegistryState::Loading { .. }) {
            self.set_state(
                RegistryState::Loading {
                    previous: self.published.clone(),
                },
                cx,
            );
        }
        let root = self.root.clone();
        let places = self.places.clone();
        // Only a build publishes, and one runs at a time: what is published now is what its
        // result is compared with when it ends. The comparison reads the project file's text,
        // so it is made on the background executor too.
        let published = self.published.clone();
        let building = cx.background_spawn({
            let root = root.clone();
            async move { build(root.as_deref(), &places, published.as_ref()) }
        });
        // `update` answers `None` when the service was released before the build ended.
        cx.spawn(async move |this, cx| -> Option<()> {
            let built = building.await;
            this.update(cx, |registries, cx| registries.finish(root, built, cx))
                .ok()
        })
        .detach();
    }

    /// Places what a build of `root` gave (27.30 items 6, 7). When the folder changed while it
    /// ran, nothing is placed (G-10): the state stays `Loading` and the build of the new folder
    /// follows. A content, a project file and problems equal to the published ones give no new
    /// generation and no new value: the state is `Ready` with the published registry again.
    fn finish(&mut self, root: Option<Arc<Path>>, built: Built, cx: &mut Context<Self>) {
        #[cfg(feature = "fixtures")]
        if self.hold_publication {
            self.held = Some((root, built));
            return;
        }
        self.running = false;
        if root == self.root {
            self.watched = built.watched;
            let unchanged = self.published.as_ref().filter(|_| built.unchanged);
            let ready = match unchanged {
                Some(published) => published.clone(),
                None => {
                    self.generation += 1;
                    RegistryReady {
                        snapshot: RegistrySnapshot {
                            generation: Generation(self.generation),
                            content: built.content,
                            registry: Arc::new(built.registry),
                        },
                        project_file: built.project_file,
                        pack_groups: built.pack_groups.into(),
                        group_files: built.declared_group_files.into(),
                        drivers: built.drivers.into(),
                        declared: built.declared.into(),
                        trust_problem: built.trust_problem,
                        offers: built.offers.into(),
                        group_problem: built.group_problem,
                        csv_maps: built.csv_maps.into(),
                    }
                }
            };
            self.published = Some(ready.clone());
            self.set_state(RegistryState::Ready(ready), cx);
        }
        if std::mem::take(&mut self.waiting) {
            self.start(cx);
        }
    }

    #[cfg(feature = "fixtures")]
    pub(crate) fn release_publication(&mut self, cx: &mut Context<Self>) {
        self.hold_publication = false;
        if let Some((root, built)) = self.held.take() {
            self.finish(root, built, cx);
        }
    }

    fn set_state(&mut self, state: RegistryState, cx: &mut Context<Self>) {
        self.state = Arc::new(state);
        cx.emit(RegistryEvent::Changed(Arc::clone(&self.state)));
    }
}

/// The root of the open folder a project state names.
fn root_of(state: &ProjectState) -> Option<Arc<Path>> {
    match state {
        ProjectState::NoFolder => None,
        ProjectState::Scanning { root, .. } | ProjectState::Failed { root, .. } => {
            Some(Arc::clone(root))
        }
        ProjectState::Ready(snapshot) => Some(Arc::clone(snapshot.root())),
    }
}

/// What one build gave.
struct Built {
    offers: Vec<GroupOffer>,
    group_problem: Option<hbs_plan::ReachError>,
    trust_problem: Option<Arc<crate::StoreError>>,
    project_file: ProjectFileState,
    registry: Registry,
    content: Digest,
    pack_groups: Vec<PackGroupFile>,
    declared_group_files: Vec<PathBuf>,
    drivers: Vec<crate::BenchDriverFields>,
    declared: Vec<drivers::Declared>,
    watched: Watched,
    csv_maps: Vec<PackCsvMap>,
    /// The content, the project file and the registry's problems are those of the registry
    /// published when the build started (27.30 item 6).
    unchanged: bool,
}

/// Builds the registry of the open folder `root` (`None`: no folder) over the product place
/// `product` (27.30 items 1 to 6, 9), and compares it with the registry `published` last.
/// Blocking: it reads the disk.
fn build(
    root: Option<&Path>,
    supply: &PackPlaceInputs,
    published: Option<&RegistryReady>,
) -> Built {
    let product = supply.product.as_ref();
    // `find_project` looks from the folder of the path it is given upwards; a path inside the
    // root makes the root the first folder it looks at (27.30 item 1: the root or an
    // ancestor).
    let (project_file, project, folder) =
        match root.map(|root| find_project(&root.join(PROJECT_FILE))) {
            None => (ProjectFileState::NoFolder, None, None),
            Some(Ok(None)) => (ProjectFileState::NotFound, None, None),
            Some(Err(error)) => (ProjectFileState::SearchFailed(error), None, None),
            Some(Ok(Some(folder))) => {
                let (state, project) = read_project_file(&folder.join(PROJECT_FILE));
                (state, project, Some(folder))
            }
        };
    // The project place is given only for a project file that can be used, and only when that
    // folder is there (27.30 items 2, 3).
    let project_place = match (&project, &folder) {
        (Some(_), Some(folder)) => {
            let place = project_pack_place(folder);
            match fs::metadata(&place) {
                Err(error) if error.kind() == ErrorKind::NotFound => None,
                // Another failure, or an entry that is no folder, is the loader's to report:
                // the place is given and its problem is in the registry.
                Ok(_) | Err(_) => Some(place),
            }
        }
        _ => None,
    };
    let places = PackPlaces {
        product: Some(product.to_path_buf()),
        user: supply.user().map(|p| p.to_path_buf()),
        project: project_place.clone(),
    };
    let loaded = load_registry_with_drivers(&places, project.as_ref(), &[]);
    let mut parts = loaded.parts;
    // The group command files every pack declares, by its place and folder (FX-UI3).
    let declared_group_files: Vec<PathBuf> = parts
        .packs
        .iter()
        .filter_map(|pack| {
            let place = match pack.place {
                hbs_catalog::PackPlace::Product => places.product.as_deref(),
                hbs_catalog::PackPlace::User => places.user.as_deref(),
                hbs_catalog::PackPlace::Project => places.project.as_deref(),
            }?;
            Some((place.join(&pack.folder), &pack.groups))
        })
        .flat_map(|(folder, groups)| groups.iter().map(move |group| folder.join(&group.file)))
        .collect();
    let trust_problem = supply
        .trust_root()
        .and_then(|root| apply_trust(&mut parts, root, project_place.as_deref()).err())
        .map(Arc::new);
    // The command files of the pack groups, kept before the parts are built (27.30 item 9).
    let group_files: Vec<_> = parts
        .packs
        .iter()
        .filter_map(|pack| {
            let manifest = pack.manifest.as_ref()?;
            Some((
                (
                    manifest.id.clone(),
                    manifest.version.clone(),
                    pack.digest.clone()?,
                ),
                pack.groups.clone(),
            ))
        })
        .collect();
    // The CSV maps that read, kept before the parts are built (package CSVD-G).
    let maps: Vec<_> = parts
        .packs
        .iter()
        .filter_map(|pack| {
            let manifest = pack.manifest.as_ref()?;
            let entries = manifest.csv_map.as_ref()?.declarations.as_ref().ok()?;
            Some((
                manifest.id.clone(),
                manifest.version.clone(),
                pack.digest.clone()?,
                entries.len(),
                entries
                    .iter()
                    .filter_map(|entry| entry.device.clone())
                    .collect::<Vec<_>>(),
            ))
        })
        .collect();
    let registry = Registry::build(parts, UnitTable::product());
    let csv_maps = csv_maps(&registry, maps);
    let (drivers, declared): (Vec<_>, Vec<_>) = loaded
        .drivers
        .into_iter()
        .filter_map(|d| {
            let pack = registry.packs().iter().find(|p| {
                p.selected
                    && p.id == d.pack
                    && p.drivers.iter().any(|driver| driver.id == d.driver.id)
            })?;
            // Read before the descriptor's schemas move into the fields (FX-WIZ2).
            let declared = drivers::Declared::of(&d.descriptor);
            Some((
                crate::BenchDriverFields {
                    pack: d.pack,
                    state: pack.state,
                    unverified_template: d.descriptor.unverified_template,
                    driver: d.driver.id,
                    implements: d.driver.implements,
                    groups: d.driver.groups,
                    transports: d.driver.transports,
                    settings: d.descriptor.settings,
                    target: d.descriptor.target,
                },
                declared,
            ))
        })
        .unzip();
    let selected: Vec<(TypeName, String, Digest)> = registry
        .packs()
        .iter()
        .filter(|pack| pack.selected)
        .map(|pack| (pack.id.clone(), pack.version.clone(), pack.digest.clone()))
        .collect();
    let content = registry_content_digest(&selected, registry.pins());
    let selected_keys: HashSet<_> = selected.iter().collect();
    let selected_files: HashMap<_, _> = group_files
        .into_iter()
        .filter(|(identity, _)| selected_keys.contains(identity))
        .flat_map(|((pack, _, _), parts)| {
            parts
                .into_iter()
                .map(move |part| ((pack.clone(), part.id.clone()), part))
        })
        .collect();
    let pack_groups: Vec<_> = registry
        .commands()
        .iter()
        .filter(|command| {
            matches!(command.kind, CommandKind::Group)
                && matches!(command.origin, CommandOrigin::Pack(_))
        })
        .filter_map(|command| {
            let CommandOrigin::Pack(owner) = &command.origin else {
                return None;
            };
            let part = selected_files.get(&(owner.clone(), command.id.clone()))?;
            pack_group_file(part)
        })
        .collect();
    // A path that cannot be made canonical is no file a document is bound to, so no `Saved`
    // could match it.
    let canonical = |path: &Path| fs::canonicalize(path).ok();
    let watched = Watched {
        project_file: folder
            .as_deref()
            .and_then(|folder| canonical(&folder.join(PROJECT_FILE))),
        places: std::iter::once(product)
            .chain(supply.user().map(AsRef::as_ref))
            .chain(project_place.as_deref())
            .filter_map(canonical)
            .collect(),
    };
    // A build whose problems differ is a new value too (S2-CG decisions 28 item 1, the contract
    // change of package S2-G11): a pack's manifest broken in a new way shows its new problem.
    let unchanged = published.is_some_and(|published| {
        published.snapshot.content == content
            && published.project_file == project_file
            && published.trust_problem == trust_problem
            && published.snapshot.registry.packs() == registry.packs()
            && published.snapshot.registry.problems() == registry.problems()
    });
    let (offers, group_problem) = group_offers(&registry, &pack_groups);
    Built {
        offers,
        group_problem,
        trust_problem,
        project_file,
        registry,
        content,
        pack_groups,
        declared_group_files,
        drivers,
        declared,
        watched,
        csv_maps,
        unchanged,
    }
}

/// Each map's summary: the types its entries name that its pack does not contribute, with the
/// selected pack that contributes each (`Registry::pack_of_type`).
fn csv_maps(
    registry: &Registry,
    maps: Vec<(TypeName, String, Digest, usize, Vec<hbs_schema::TypeId>)>,
) -> Vec<PackCsvMap> {
    maps.into_iter()
        .map(|(pack, version, digest, commands, mut named)| {
            let own = registry
                .packs()
                .iter()
                .find(|entry| {
                    entry.id == pack && entry.version == version && entry.digest == digest
                })
                .map(|entry| entry.types.as_slice())
                .unwrap_or_default();
            named.sort();
            named.dedup();
            let outer_types = named
                .into_iter()
                .filter(|id| !own.contains(id))
                .map(|id| {
                    let provider = registry.pack_of_type(&id).map(|entry| entry.id.clone());
                    (id, provider)
                })
                .collect();
            PackCsvMap {
                pack,
                version,
                digest,
                commands,
                outer_types,
            }
        })
        .collect()
}

/// Preserve the OS cause from the file handle. The shared Project table and UTF-8/line
/// checker supply the same bounds as the engine, including for a file that grows during IO.
/// An exceeded limit is kept as its value (`ProjectFileProblem::Limit`), not as words.
fn project_bytes(path: &Path) -> Result<Vec<u8>, ProjectFileProblem> {
    let limits = hbs_files::InputClass::Project.limits();
    let io = |e: std::io::Error| ProjectFileProblem::Unreadable(crate::disk::io_failure(&e));
    let file = fs::File::open(path).map_err(io)?;
    let size = file.metadata().map_err(io)?.len();
    if size > limits.bytes {
        return Err(ProjectFileProblem::Limit(
            hbs_files::InputLimitExceeded::Bytes {
                size,
                limit: limits.bytes,
            },
        ));
    }
    let mut bytes = Vec::with_capacity(size as usize);
    file.take(limits.bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(io)?;
    hbs_files::check_input_limits(&bytes, limits).map_err(ProjectFileProblem::Limit)?;
    Ok(bytes)
}

/// What the project file at `path` is (27.30 item 3), and its value when it can be used.
fn read_project_file(path: &Path) -> (ProjectFileState, Option<ProjectValue>) {
    let at: Arc<Path> = Arc::from(path);
    let problem = |problem: ProjectFileProblem| ProjectFileState::Problem {
        path: Arc::clone(&at),
        problem,
    };
    let bytes = match project_bytes(path) {
        Ok(bytes) => bytes,
        Err(error) => return (problem(error), None),
    };
    let tree = match parse_toml(&bytes) {
        Ok(tree) => tree,
        Err(error) => return (problem(ProjectFileProblem::NotToml(error)), None),
    };
    // `parse_toml` took the bytes as UTF-8, so the text is all of them.
    let text: Arc<str> = Arc::from(String::from_utf8_lossy(&bytes).as_ref());
    let decoded = hbs_bench::decode_project(&tree);
    let findings = FileFindings {
        path: Arc::clone(&at),
        diagnostics: decoded.diagnostics.into(),
        text,
    };
    match decoded.value {
        Some(project) => (ProjectFileState::Read(findings), Some(project)),
        None => (problem(ProjectFileProblem::Decode(findings)), None),
    }
}

/// The command file of a pack group, parsed (27.30 item 9). Its text is a `String`, so it is
/// UTF-8 and the document is always made.
fn pack_group_file(part: &GroupFilePart) -> Option<PackGroupFile> {
    let document = TextDocument::parse(part.text.as_bytes()).ok()?;
    let script = hbs_script::parse(&document);
    Some(PackGroupFile {
        id: part.id.clone(),
        file: Arc::from(part.file.as_str()),
        document: Arc::new(document),
        script: Arc::new(script),
        digest: part.digest.clone(),
    })
}

fn apply_trust(
    parts: &mut hbs_catalog::RegistryParts,
    root: &Result<crate::StoreRoot, crate::StoreError>,
    project_place: Option<&Path>,
) -> Result<(), crate::StoreError> {
    use hbs_machine_store::read::{PackCandidate, TrustReader, pack_states_in_project};
    let root = root.as_ref().map_err(Clone::clone)?;
    let record = TrustReader::open(root.clone())?.read_trust()?;
    let mut indexes = Vec::new();
    let mut candidates = Vec::new();
    for (index, part) in parts.packs.iter().enumerate() {
        let (Some(manifest), Some(digest)) = (&part.manifest, &part.digest) else {
            continue;
        };
        if part.place == hbs_catalog::PackPlace::Product {
            continue;
        }
        let version = hbs_bench::Version::parse(&manifest.version).ok_or_else(|| {
            crate::StoreError::Format {
                file: root.as_path().to_path_buf(),
                // The values as the pack wrote them, like the other format details.
                detail: format!("{}: {}", manifest.id.as_str(), manifest.version),
                excerpt: None,
            }
        })?;
        indexes.push(index);
        candidates.push(PackCandidate {
            pack: manifest.id.clone(),
            version,
            place: part.place,
            digest: digest.clone(),
        });
    }
    for (index, state) in
        indexes
            .into_iter()
            .zip(pack_states_in_project(&record, &candidates, project_place)?)
    {
        parts.packs[index].state = state.state;
    }
    Ok(())
}
