# S2 contract plan, part G: G lane (contracts 27, 28 and the first runnable app)

- Author role: planning agent, G lane, launched by the lead session. Status: draft for the lead. Nothing was built or run; every statement about cargo, the gate and gpui comes from reading the documents and sources named below.
- Read: design 00, 01, 02, 05, 6.2, 6.9, 6.10, 10, 11, 12, 13, appendix A; `docs\architecture\interfaces.md`, `quality-rules.md`, `dependencies.md`, `overview.md` (invariants); `tools\policy\layers.json`, `tools\README.md` (scope file, adding a crate); `docs\process\lead.md` 3 to 5, `workflow.md` 4; ADR 0024 to 0027; `docs\spec\ux.md`, `requirements.md` (EDT, UI, ACC-2), `zed-reference.md` (outline, 3.2, 8 to 11); `docs\interfaces\hbs_workspace.md`, `hbs_shell.md`, `hbs_ui.md` (surface, 46.15, 46.16); the stage-1 plans `packages\S1-CG\plan.md`, `packages\S1-C\plan.md` and both `decisions.md`; the present sources of `crates\hbs_ui`, `hbs_shell`, `hbs_workspace` (public surface) and the public names of `hbs_text`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_files`.
- Not opened: any GPL Zed source. `legacy\` was listed (file names only) to check appendix A.
- Marks: **[ux 4.4]** = `ux.md` section; **[Z 9.4]** = Zed reference section; **[D 12]** = design chapter; **[CG 11.1]** = `packages\S1-CG\decisions.md` section 11 item 1; **[kit]** = fixed by a merged contract (3, 4, 45, 46); **[ours]** = our own starting value where the documents are silent ([ux 0]: such a value is [출발점]).
- Every point the design, `ux.md` and the Zed reference do not decide is an open decision **OD-G-n** (section G10) with options, impact, a recommendation and the unit it blocks. The rest of the text assumes the recommendation. No value is presented as a Zed fact unless the reference states it.

## G0. Conventions

The stage-1 conventions hold unchanged: C-1 to C-7 (`S1-C\plan.md` 0) and G-1 to G-7 (`S1-CG\plan.md` 0): skeleton bodies return the part's `NotInThisStage`, a skeleton `render` draws the `Display` text of that variant, entity constructors do not fail, fixtures live in `src\fixtures\` behind the cargo feature `fixtures` and are used only from the crate's one integration target `tests\<crate>.rs`, fixed tables and strings are checked twice (copy test and evidence test), tests need no window.

Added for stage 2:

- **G-8 View crates.** A view crate (`hbs_view_*`) exposes: one `pub fn create…` per panel or document view, the view type with plain methods the assembly may call, a `frame()` record, and constants for its visible strings. It registers nothing, names no `hbs_shell` item and no other view (`layers.json`: `hbs_ui`, `@model`, `@pure_data`). It talks to other views only through the model entities of `hbs_workspace` (`interfaces.md` 4.4).
- **G-9 The assembly is glue.** `hbstudio` holds: construction order, registrations, subscriptions that map a model event to a shell call or a view method, and the small `Render` entities of status items built from kit parts only. A rule (what counts as dirty, how a match ranks, what a click opens) never lives in the assembly; it lives in the model, the shell or a view and is tested there.
- **G-10 Model entities.** Each service of `hbs_workspace` is a gpui entity that hands out immutable `Arc` snapshots and emits events. It never calls `notify` (OD-G-15). IO runs on the background executor, state changes on the foreground (PF-3). A late background result that no longer matches the current state is dropped and never applied as current (I3).
- **G-11 Derived values carry their key.** Anything derived (analysis, index, completion list) carries the revision, registry generation and context generation it was made from. "Not computed" is a value with a reason, never an empty list (AGENTS 2.6, FB-5).
- **G-12 Where the documents are silent on a Zed behaviour** and the reference has no section yet (completion, diagnostics display, outline, project panel, file finder), the contract writes a starting value marked [ours], the fixture pins it, and the lead's document package records it in `ux.md` as [출발점] and puts it on the owner's screen checklist 1. The reference sections are ordered in G11.

## G1. The stage-2 G slice

### G1.1 What exists at the end of stage 2

| Crate | New in stage 2 | Contract |
|---|---|---|
| `hbs_workspace` (widens 45) | documents: create, reload, overwrite, second save cause; `Project` (folder scan, test index); `Registries` (registry supply); `Analysis` (tokens, outline, diagnostics by layer, completion, derived plan); `Navigator` (shared selection, go to position); `WorkspaceContext` (DUT profile, bench, target); `Settings`; `UiStateStore` | 27 |
| `hbs_ui` (widens 3 and 46) | `DocumentEditor`: decorations over byte ranges (token colours, diagnostic marks), completion and quick-fix menu, diagnostic keys; theme tokens for the six token colours; `TabBar` reports an unchanged pointer selection; two gallery entries | 28 (kit share), 48 |
| `hbs_view_source` (new) | part 1: the adapter between `Documents` and the editor, background find, replace; part 2: colours, diagnostics, completion, quick fixes, outline panel | 28 (view share) |
| `hbs_shell` (widens 4 and 46) | finder overlay (file finder), window-close confirmation, notices, two keys, focus on re-press of the active tab | 48 (new number, OD-G-2) |
| `hbs_view_explorer` (new) | project tree with tests and tag filter | 49 (new number, OD-G-2) |
| `hbs_view_settings` (new) | settings window content | 49 |
| `hbstudio` (new, executable) | the assembly: first runnable app, status items, command and menu registration, session restore | 49 |

After the wave-2 assembly package merges, a GUI can be started (ADR 0024 D). Agents never start it (AGENTS 4); the owner does, with screen checklist 1 at the end of the stage.

### G1.2 Acceptance cells of design 12 (stage 2, lane G) and the tests that close them

| Cell [D 12] | ACC | Test group (target) | Uses | Package |
|---|---|---|---|---|
| wave 1: "여러 줄 선택과 들여쓰기, 여러 줄 붙여넣기의 바이트 시험" | 2.10 | **source view bytes**: for each `fixtures::view_cases()` entry: write the initial bytes to a scratch folder, open through the real `Documents`, build a `SourceView`, replay the key script (multi-line selection, `tab`, `shift-tab`, cut, copy, paste of a multi-line clipboard text with CRLF and LF, comment toggle, line move, duplicate, undo, redo), save, read the file back and compare with the hand-written bytes; the same cases with BOM, CRLF, mixed endings, no final newline, Hangul; a change made through `Documents::edit` from outside reaches the widget as `SourceChange::Replaced` and keeps the caret; typed text is in the widget's source before any background result (event order, R3) (`tests\hbs_view_source.rs`, module `part1`) | `view_cases()`, real `hbs_workspace`, `hbs_testkit::scratch_dir`, the gpui test clipboard | S2-G2 |
| | | **find in the background**: the search runs on the background executor; the bar shows `찾는 중` until the answer; an answer for an older generation changes nothing; case folding rule of G4.4; more than `FIND_MATCHES_MAX` matches give `complete: false`; replace one and replace all are one history step each and give the expected bytes | `find_cases()` | S2-G2 |
| wave 2: "앱이 뜨고 폴더와 문서를 연다(창 없는 시험)" | 2.7 | **assembly start**: `Assembly` built in `TestAppContext` over scratch app folders and a scratch copy of the fixture project: the shell frame is drawn before the registry and the scan finish and no process is started (PF-5); `open_folder` fills the explorer frame with the hand-written rows; `enter` on a file row opens a tab (`Shell::tabs()`), the source view frame shows the first rows; typing sets the tab's dirty flag and the status item shows `저장 안 됨`; `ctrl-s` shows `저장 중` then neither; the file bytes equal the expectation; a failed save keeps `저장 안 됨` and shows the cause; closing the window with dirty tabs asks once and each answer has its outcome; a restart over the same app folders restores folder, tabs and layout and no unsaved text (`tests\hbstudio.rs`) | `fixtures\s2` project (N lane) copied to scratch, `expected_explorer_rows()` | S2-G7 |
| wave 2: "파일 찾기가 폴더의 파일을 연다(창 없는 시험)" | 2.11 | **file finder**: `ctrl-p` opens the finder overlay; typing through the input handler filters and ranks by the rule of G5.3; `enter` opens the file in a tab and focuses its view; a second `ctrl-p` on an already open file activates its tab instead of opening a second one; `escape` restores focus; with no folder the command is listed disabled with its reason (shell part in `tests\hbs_shell.rs` module `finder`, joined part in `tests\hbstudio.rs`) | `finder_cases()` | S2-G4, S2-G7 |
| wave 3: "시나리오: 예제 열기, 줄 입력, 레지스트리에서 완성, 진단이 나타났다 사라짐, 저장한 바이트가 정확" | 2.7 | **editor scenario**: open the design-14 example test of the fixture project with the std pack; type `main.` character by character: the completion menu lists exactly the verbs of `supply@1` in the hand-written order; accept one: the bytes hold the inserted text; choose a role whose `uses` line is missing: one history step inserts both; type a line with a known text-layer error of the 6.9 corpus: after the analysis settles a mark with that kind name is in the frame, the diagnostics record holds it, and before it settles the previous marks are recorded as stale; correct the line: the mark is gone; a layer that did not run is recorded `쓸 수 없음(이유)`, not as zero diagnostics; apply a quick fix: the bytes equal the expectation; outline rows equal the hand-written rows and `enter` on a row moves the caret; save: file bytes equal the expected bytes (`tests\hbs_view_source.rs`, module `part2`; a short joined run in `tests\hbstudio.rs`) | `scenario_cases()`, real `hbs_workspace`, registry from the std pack files | S2-G9, S2-G10 |

Cells that design 12 does not list but the contracts need (their packages are in G9; see OD-G-1):

| Need | Test group | Package |
|---|---|---|
| contract 27, part 1 | **workspace 1**: project scan (order, kinds, truncation, unreadable folder as a visible entry), test index from saved bytes, create, reload as one history step, overwrite, `ChangedOnDisk`, second cause of a failed save, settings (read, set, reset, broken file not overwritten, unknown keys kept, invalid appearance value drawn with default and still reported), UI state round trip and a rejected file kept aside, known folders are absolute (`tests\hbs_workspace.rs`, modules `project`, `documents2`, `settings`, `ui_state`) | S2-G3 |
| contract 27, part 2 | **workspace 2**: registry supply from the std pack and a project pack (a broken manifest disables that pack only, with excerpt); analysis keyed by revision; a result for an older revision is not published; freshness function table; completion table from `completion_cases()`; navigation events (modules `registry`, `analysis`, `navigate`) | S2-G8 |
| contract 27, part 3 | **workspace 3**: derived plan and the registry and bench layers of diagnostics; a context change makes the analysis stale and then current again; a layer without its inputs is `Unavailable(reason)` (module `derived`) | S2-G11 |
| contract 28, kit share | **decorations and menu frames**: only decorations of painted rows are constructed for 50 000 spans; token colours and mark tokens recorded; stale generation refused; menu anchored below the caret inside the window; menu keys; composition blocks the menu keys; copy and evidence tests of `COMPLETION_KEYMAP` (`tests\hbs_ui.rs`, modules `decorations`, `completion`) | S2-G1 |

### G1.3 What the G lane needs from the N-lane contracts of stage 2

These are requests to the planners of contracts 22 to 26; each must appear in that contract's surface or be answered by the lead before S2-CGb row b starts.

| # | From | Needed | Used by |
|---|---|---|---|
| N-1 | 22 (`hbs_script`) | tokens with byte range and a token class from which the six colour kinds of OD-G-4 can be read without name inference; text-layer and structure-layer diagnostics as values with: layer, severity (with `unresolved` as its own severity, 6.9), fixed kind name, byte range, message, and zero or more fixes (title, patches); an outline (tests, steps, setup, teardown, groups: kind, title, `LineId`, depth); the indentation unit of a file (6.2) | `Analysis`, `hbs_view_source` |
| N-2 | 22 or 13 (`hbs_text`) | the decision on a line move that keeps `LineId`s (OD-G-9, `S1-C\decisions.md` 6 item 4) | `hbs_view_source` part 1 |
| N-3 | 23 (`hbs_files`, `hbs_bench`) | the table "file name pattern → document kind" for project files (`.hbt`, `*.dut.toml`, `*.bench.toml`, `hbstudio.toml`, `pack.toml`, type and simulation model files); TOML tree with byte ranges of keys and values (tokens, outline of tables, range patches); decode diagnostics in the same diagnostic shape as N-1 | `Project`, `Analysis`, `Settings` (OD-G-16) |
| N-4 | 26 (`hbs_catalog`) | the immutable registry snapshot with its generation id; a loader input that is a list of manifest and type file bytes (so `hbs_workspace` does the IO through `hbs_files` and the catalog stays pure); per-pack load issues as values; help text of a verb, reading, parameter ("제공 안 됨" where the pack gives none) | `Registries`, completion |
| N-5 | 25 (`hbs_plan`) | a pure completion function (OD-G-3): input = script, offset, registry, optional DUT profile; output = ordered candidates with their patches, in the order of design 5; and the registry-layer and bench-layer diagnostics with the shape of N-1 | `Analysis` |
| N-6 | the stage-2 corpus (22, 23, 24) | one fixture project folder (`fixtures\s2\…`: `hbstudio.toml`, the design-14 example test, a DUT profile, a second test file with tags, one file with a 6.9 text-layer error) that G tests copy to a scratch folder | all G acceptance tests |

If N-5 is refused, completion is computed in `hbs_workspace` (OD-G-3 option b) and S2-CGb grows by that module.

## G2. Boundaries

### G2.1 Who owns what in stage 2

| Thing | Owner | Not the owner |
|---|---|---|
| text, history, revision, file IO of documents | `hbs_workspace::Documents` [kit] | views, shell |
| which folder is open, its entries, the test index | `hbs_workspace::Project` | `hbs_view_explorer` (draws a snapshot), the assembly |
| the registry snapshot | `hbs_workspace::Registries` (IO through `hbs_files`, model through `hbs_catalog`) | views |
| parsing, tokens, outline, diagnostics, completion candidates, derived plan | pure crates compute; `hbs_workspace::Analysis` schedules them on the background executor and publishes keyed snapshots | `hbs_view_source` (no parsing in a view, PF-1), `hbs_ui` (knows no language) |
| caret, scroll, composing string, find bar state, menu state | `hbs_ui::DocumentEditor` [kit] | the workspace |
| the selection that panels share, "go to position" | `hbs_workspace::Navigator` (`overview.md`: one place in the model layer) | any view |
| colours of token kinds, how a mark and a menu are drawn | `hbs_ui` | `hbs_view_source` (gives kinds and ranges) |
| which token class maps to which colour kind, which diagnostic severity maps to which mark kind | `hbs_view_source` | `hbs_ui` |
| open tabs, their order, the active tab, overlays, window-close flow, filtering and ranking of a finder | `hbs_shell` | the assembly |
| which paths were open, recent folders (persisted) | `hbs_workspace::UiStateStore`, fed by the assembly | `hbs_shell` (its layout state stays version 1, OD-G-18) |
| settings values, their validation, the settings file | `hbs_workspace::Settings` | `hbs_view_settings` (draws and asks), `hbs_ui` (appearance is applied by the assembly) |
| every call into `hbs_shell`; mapping `TabId` to document and view | the assembly `hbstudio` [CG GD-26] | views |

### G2.2 Data flow of one keystroke (stage 2)

1. Key → `DocumentEditor` → `EditorHost::edit` (synchronous) → `SourceView`'s host calls `Documents::edit(id, base, patches, merge)` → new snapshot → returned to the widget as the next `EditorSource`. The typed character is in the widget before anything else runs [kit, GD-27].
2. `Documents` emits `Changed`. `Analysis` (subscribed) starts a background analysis for that revision; the previous analysis stays published and compares as `Stale` (G-11).
3. `SourceView` shifts its decorations by the change span (OD-G-5) and records them as stale.
4. The analysis result arrives on the foreground. If the document's revision is still the one analysed, `Analysis` publishes it and emits `Updated`; else it is dropped and the newer run continues.
5. `SourceView` maps the published tokens and diagnostics to `Decorations` and calls `set_decorations` with the widget's current generation.

Target R3: step 5 within 150 ms; before it the derived parts say `낡음` where they show a label.

## G3. Contract 27: the whole workspace service (`hbs_workspace`, widens 45)

### G3.1 What it covers

Design 11: "문서, 판, 선택, 파일 IO, 파생 계획, 레지스트리 공급, 설정". `hbs_workspace.md` section 6 lists what contract 45 left to this contract; G12 maps every row. Dependencies the layer policy already allows and this contract starts to use: `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_files`; external: `serde`, `serde_json` (UI state file), `windows` (known folders). Not used: `hbs_wire`, `hbs_record`, `hbs_debug`.

### G3.2 Public surface (sketch; names are the contract author's to fix)

Unless marked, every `Result`-returning function below is a stub that returns its error enum's `NotInThisStage` in the skeleton. Value types, constructors with their own error variants, constants and the pure functions `freshness` and `classify_path` are real in the skeleton.

```rust
// ---- documents (widens contract 45; existing functions unchanged and working) ----
pub enum SaveMode { IfUnchanged, Overwrite }                                   // OD-G-13
pub struct Leftover { pub path: Arc<Path>, pub failure: IoFailure }           // OD-G-14
pub enum SaveError { UnknownDocument, InProgress, ChangedOnDisk,
    Io { step: SaveStep, failure: IoFailure, leftover: Option<Leftover> } }    // one field added
pub enum CreateError { NotAbsolute, Exists, AlreadyOpen(DocumentId), ParentMissing, NotInThisStage }
pub enum ReloadError { UnknownDocument, Saving, NotInThisStage }
pub enum ChangeCause { Edit, Undo, Redo, Reload }                              // Reload added
pub enum DocumentEvent { /* as contract 45 */ ReloadFailed { id: DocumentId, error: OpenError } }
impl Documents {
    pub fn find(&self, path: &Path) -> Option<DocumentId>;                     // by the one-document-per-file rule of 45
    pub fn create(&mut self, path: &Path, cx: &mut Context<Self>) -> Result<DocumentId, CreateError>;      // OD-G-12
    pub fn save_with(&mut self, id: DocumentId, mode: SaveMode, cx: &mut Context<Self>) -> Result<Revision, SaveError>;
    pub fn reload(&mut self, id: DocumentId, cx: &mut Context<Self>) -> Result<(), ReloadError>;
}

// ---- project ----
pub const PROJECT_ENTRIES_MAX: usize = 50_000;                                 // [ours], OD-G-23
pub enum DocumentKind { Test, DutProfile, Bench, SimModel, TypeFile, ProjectManifest, PackManifest, Toml, Other } // table of N-3
pub fn classify_path(relative: &Path) -> DocumentKind;                         // real; only the patterns of N-3
pub enum EntryKind { Folder, File(DocumentKind) }
pub enum EntryIssue { Unreadable(IoFailure) }                                   // a folder that could not be listed stays an entry
pub struct ProjectEntry { pub path: Arc<Path> /* relative */, pub depth: u16, pub kind: EntryKind, pub issue: Option<EntryIssue> }
pub struct TestEntry { pub key: TestKey /* (title or `id`, design 6.7) */, pub title: Arc<str>, pub tags: Arc<[Arc<str>]> }
pub enum FileIndex { NotIndexed, Tests(Arc<[TestEntry]>), Unreadable(OpenError) }   // made from the saved bytes (OD-G-30)
pub enum ScanState { Complete, Truncated { limit: usize } }
pub struct ProjectSnapshot { pub root: Arc<Path>, pub generation: u64, pub entries: Arc<[ProjectEntry]>,
    pub index: Arc<[FileIndex]> /* parallel to entries */, pub scan: ScanState }
pub enum ProjectError { NotAbsolute, NotInThisStage }
pub enum ProjectEvent { Opening { root: Arc<Path> }, OpenFailed { root: Arc<Path>, failure: IoFailure },
    Updated(Arc<ProjectSnapshot>), Closed }
impl Project {
    pub fn new(documents: Entity<Documents>, cx: &mut Context<Self>) -> Self;
    pub fn snapshot(&self) -> Option<Arc<ProjectSnapshot>>;
    pub fn open_folder(&mut self, root: &Path, cx: &mut Context<Self>) -> Result<(), ProjectError>;
    pub fn rescan(&mut self, cx: &mut Context<Self>) -> Result<(), ProjectError>;
    pub fn close(&mut self, cx: &mut Context<Self>);
}

// ---- registry supply ----
pub struct InstallLayout { pub packs: Arc<Path> }                              // `<install>\packs`, given by the assembly (hbs_catalog.md 8)
pub struct PackIssue { pub pack: Arc<Path>, pub error: /* value of N-4 with excerpt */ }
pub enum RegistryState { NoProject, Loading, Ready { registry: Arc<hbs_catalog::Registry>, issues: Arc<[PackIssue]> },
    Unavailable { failure: IoFailure } }
pub enum RegistryEvent { Changed(Arc<RegistryState>) }
impl Registries { pub fn new(install: InstallLayout, project: Entity<Project>, cx: &mut Context<Self>) -> Self;
    pub fn state(&self) -> Arc<RegistryState>; pub fn reload(&mut self, cx: &mut Context<Self>); }

// ---- context (design 2: "작업공간 상태") ----
pub enum Target { Simulation, Bench }
pub struct ContextSnapshot { pub generation: u64, pub dut: Option<Arc<Path>>, pub bench: Option<Arc<Path>>, pub target: Option<Target> }
impl WorkspaceContext { pub fn snapshot(&self) -> Arc<ContextSnapshot>;
    pub fn set(&mut self, dut: Option<Arc<Path>>, bench: Option<Arc<Path>>, target: Option<Target>, cx: &mut Context<Self>); }

// ---- analysis ----
pub struct AnalysisKey { pub document: DocumentId, pub revision: Revision,
    pub registry: Option<hbs_catalog::Generation>, pub context: u64 }
pub enum Layer { Text, Registry, Bench }                                       // design 6.10: three layers
pub enum LayerReason { NotThisKind, NoRegistry, RegistryLoading, NoDutProfile, Failed(/* value */) }
pub enum LayerState { Done, Unavailable(LayerReason) }
pub struct DocumentAnalysis { pub key: AnalysisKey, pub kind: DocumentKind,
    pub tokens: Arc<[TokenSpan]>, pub outline: Arc<[OutlineEntry]>,
    pub diagnostics: Arc<[Diagnostic /* shape of N-1 */]>, pub layers: [LayerState; 3],
    pub plan: Option<Arc<hbs_plan::Plan>> }
pub enum Freshness { Current, Stale }                                          // 현재 / 낡음
pub fn freshness(of: &AnalysisKey, document: Revision, registry: Option<hbs_catalog::Generation>, context: u64) -> Freshness;  // real
pub struct CompletionRequest(u64);
pub struct CompletionItem { pub label: Arc<str>, pub detail: Option<Arc<str>>, pub help: Option<Arc<str>>,
    pub kind: CompletionKind, pub patches: Arc<[Patch]> /* against `revision`, may include a `uses` line */ }
pub struct CompletionList { pub request: CompletionRequest, pub revision: Revision, pub replace: ByteRange,
    pub items: Arc<[CompletionItem]>, pub complete: bool }
pub const COMPLETION_ITEMS_MAX: usize = 200;                                   // [ours]
pub enum AnalysisError { UnknownDocument, StaleBase { base: Revision, current: Revision }, NotInThisStage }
pub enum AnalysisEvent { Updated { id: DocumentId, analysis: Arc<DocumentAnalysis> }, Completions(Arc<CompletionList>) }
impl Analysis {
    pub fn new(documents: Entity<Documents>, registries: Entity<Registries>, context: Entity<WorkspaceContext>, cx: &mut Context<Self>) -> Self;
    pub fn snapshot(&self, id: DocumentId) -> Option<Arc<DocumentAnalysis>>;
    pub fn complete(&mut self, id: DocumentId, base: Revision, offset: usize, cx: &mut Context<Self>) -> Result<CompletionRequest, AnalysisError>;
}

// ---- shared selection and navigation ----
pub struct ViewTag(u32);                                                        // who set the selection; opaque
pub struct SelectionSnapshot { pub document: DocumentId, pub line: LineId, pub range: Option<ByteRange>, pub revision: Revision, pub by: ViewTag }
pub enum NavTarget { Start, Line(LineId), Test(TestKey) }
pub struct NavRequest { pub path: Arc<Path>, pub target: NavTarget }
pub enum NavigatorEvent { SelectionChanged(Arc<SelectionSnapshot>), Requested(NavRequest) }
impl Navigator { pub fn selection(&self) -> Option<Arc<SelectionSnapshot>>;
    pub fn select(&mut self, selection: SelectionSnapshot, cx: &mut Context<Self>);
    pub fn go_to(&mut self, request: NavRequest, cx: &mut Context<Self>); }

// ---- settings and UI state ----
pub struct AppFolders { pub roaming: Arc<Path>, pub local: Arc<Path> }          // the `hbstudio\` folders of ST-6
pub enum FolderError { Unavailable { os_code: i32 }, NotInThisStage }
impl AppFolders { pub fn from_system() -> Result<AppFolders, FolderError>; }    // known folder API, no environment variable (ST-4)
pub const SETTINGS_FILE: &str = "settings.toml";  pub const UI_STATE_FILE: &str = "ui-state.json";   // OD-G-16
pub enum SettingKey { ClaudePath, CodexNodePath, CodexEntryPath, CopilotPath, ThemeMode, UiFontSize, ContentFontSize, CodexCliPath } // rows 2 to 9
pub const SETTING_KEYS: [(SettingKey, &str /* file key */, u8 /* row of quality-rules 2 */); 8];
pub const UI_FONT_DEFAULT: u32 = 16; pub const CONTENT_FONT_DEFAULT: u32 = 15; pub const FONT_PX_MIN: u32; pub const FONT_PX_MAX: u32; // = the kit's FontSize range
pub enum ThemeModeSetting { System, Light, Dark }
pub enum SettingValue { Mode(ThemeModeSetting), Px(u32), Path(Arc<str>) }
pub enum SettingFault { WrongType, OutOfRange { min: u32, max: u32 }, UnknownWord, NotAbsolutePath }
pub enum SettingState { Unset, Set(SettingValue), Invalid { raw: Arc<str>, fault: SettingFault } }
pub enum PathUse { Usable, Unavailable(PathReason) }   pub enum PathReason { Empty, Missing, NotAFile, Io(IoFailure), SettingError }
pub enum SettingsFile { Missing, Read, Broken { line: u32, column: u32, excerpt: Arc<str>, message: Arc<str> } }
pub struct UnknownSetting { pub key: Arc<str>, pub raw: Arc<str> }
pub struct SettingsSnapshot { pub file: SettingsFile, pub values: [SettingState; 8], pub paths: [Option<PathUse>; 8], pub unknown: Arc<[UnknownSetting]>,
    pub write_error: Option<IoFailure> }
pub enum SettingsError { FileBroken, Invalid(SettingFault), WrongKind, NotInThisStage }
pub enum SettingsEvent { Changed(Arc<SettingsSnapshot>) }
impl Settings { pub fn new(folders: AppFolders, cx: &mut Context<Self>) -> Self;  pub fn snapshot(&self) -> Arc<SettingsSnapshot>;
    pub fn reload(&mut self, cx: &mut Context<Self>);
    pub fn set(&mut self, key: SettingKey, value: SettingValue, cx: &mut Context<Self>) -> Result<(), SettingsError>;
    pub fn reset(&mut self, key: SettingKey, cx: &mut Context<Self>) -> Result<(), SettingsError>; }
pub const UI_STATE_VERSION: u32 = 1;  pub const RECENT_FOLDERS_MAX: usize = 10;  // [ours]
pub struct SessionState { pub folder: Arc<Path>, pub open: Vec<Arc<Path>>, pub active: Option<Arc<Path>> }
pub struct UiState { pub layout: Option<String /* the shell's own text, opaque here */>, pub recent_folders: Vec<Arc<Path>>, pub session: Option<SessionState> }
pub enum UiStateLoad { Missing, Loaded(UiState), Rejected { kept_as: Option<Arc<Path>>, reason: UiStateFault } }
pub enum UiStateError { Io(IoFailure), NotInThisStage }
impl UiStateStore { pub fn new(folders: AppFolders) -> Self;
    pub fn load(&self) -> Result<UiStateLoad, UiStateError>;                     // called once at start, before the window opens
    pub fn save(&self, state: UiState, cx: &mut App); }                          // background; last write wins; failure is an event
```

### G3.3 Behaviour the description document must state

**Documents (additions).**

1. `create(path)`: the path is absolute, its parent folder exists, no file exists there, no document is open for it. The result is an open document with empty text bound to that path. Nothing is written. It is `dirty` until its first successful save, because no bytes were ever read from or written to the file (the rule of [ux 3] read for a file that does not exist; the document states this reading). The first save writes the file anew (contract 45 already writes a missing file). [OD-G-12]
2. `save(id)` keeps its meaning (`IfUnchanged`). `save_with(id, Overwrite)` skips the comparison step and replaces whatever is on disk; it is called only after the user chose `덮어쓰기` (G6.4).
3. `reload(id)`: reads the file on the background executor under the open rules (size limit first, then UTF-8). On success the buffer becomes those bytes as **one history step** with cause `Reload`: the user can undo back to the text from before. The document is then not dirty. On failure `ReloadFailed` is emitted and nothing changes. Refused while a save runs. [OD-G-13]
4. A failed save that also fails to remove its temporary file reports both causes: `Io { step, failure, leftover: Some(Leftover { path, failure }) }`. `leftover` is `None` when the temporary file was removed or never created. [OD-G-14, CG 11.1]
5. Still true and restated: no file watching, no re-reading without a request, no hidden save (I9); a save writes the document's bytes unchanged.

**Project.**

6. `open_folder` replaces the open project. The scan runs on the background executor. Entries are in one fixed order: depth first, in each folder the folders first, then the files, each group ordered by name compared as lower-cased Unicode scalar values, ties by the original bytes [ours]. The order is part of the contract because the explorer fixture pins rows.
7. Which entries are listed: every folder and file under the root, except folders whose name starts with `.` and the folders named `target` and `runs` at any depth [ours, OD-G-23]. A folder that cannot be listed stays in the snapshot with `issue = Unreadable`; it is not dropped (AGENTS 2.2).
8. More than `PROJECT_ENTRIES_MAX` entries: the scan stops, `scan = Truncated { limit }`, and every consumer shows that the list is incomplete. It is never shown as the whole project.
9. `classify_path` uses only the patterns of N-3. A file that matches none is `Other`; a `.toml` file that matches no named pattern is `Toml`. Nothing is inferred from other parts of a name (AGENTS 2.1).
10. The test index is made from the **saved bytes** of each `Test` file through the parser of contract 22: title, key and `tags` of each test. A file over `DOCUMENT_MAX_BYTES` or not UTF-8 is `Unreadable(error)`. Syntax errors do not make a file unreadable; tests the parser can still name are listed. The index of a file is rebuilt when `Documents` reports `Saved` for it and on `rescan`. [OD-G-30]
11. There is no file watching (`dependencies.md` 4). A change made by another program appears after `rescan` (the command `프로젝트: 새로 고침`). The service rescans by itself after `Documents::create` and after a first save of a created document.

**Registry supply.**

12. Inputs: the product packs under `InstallLayout::packs`, the packs of the project folder, and the pins of `hbstudio.toml`, read through `hbs_files`; built by `hbs_catalog` (contract 26). No process is started and no pack code runs (PF-5).
13. A pack whose manifest or type file fails to load is reported in `issues` with file, position and excerpt (ER-2); the other packs still load. Names that only that pack provides stay unresolved lines in documents (I4). No project: `NoProject`. The registry is rebuilt on `reload` and when the project is opened or rescanned; each successful build has a new generation.

**Analysis.**

14. For each open document the service keeps at most one published `DocumentAnalysis`. It is recomputed when the document's revision, the registry generation or the context generation changes. The computation runs on the background executor from immutable inputs.
15. A result is published only if the document's revision at that moment equals `key.revision`; otherwise it is dropped. So `snapshot(id)` never holds a result for a revision newer than it claims, and `freshness` is the only way to call it current.
16. `layers[i]` says whether that layer ran. `Unavailable(reason)` means no diagnostic of that layer is in `diagnostics`; a consumer must show the reason and must not show "no problems" for it (AGENTS 2.6). Reasons in stage 2: `NotThisKind` (a TOML file has no registry layer), `NoRegistry`, `RegistryLoading`, `NoDutProfile` (the bench layer needs a DUT profile in the context; stage 2 has no picker, so in the app this layer is `Unavailable(NoDutProfile)` unless a test sets the context).
17. By kind: `Test` → contract 22 (text and structure), contract 25 (registry and bench layers, plan). TOML kinds → `hbs_files` parse and the decoder of that kind (contract 23); tokens from the tree's ranges; outline = tables. `Other` → no analysis: tokens empty, all layers `Unavailable(NotThisKind)`.
18. `complete(id, base, offset)`: `base` must be the current revision (`StaleBase` otherwise). The list arrives as `Completions` with the same `revision`; a consumer drops a list whose revision is not its current one. Order and content follow design 5 and 6.10: at a line head the keywords valid at that depth and the roles; after `role.` the commands of that type (inside a condition only readings); then missing required arguments; after `=` enum words, units of that dimension, `$` references of a matching type. Choosing a role that has no `uses` line yields patches that also insert the `uses` line; the consumer applies all patches as one history step. More than `COMPLETION_ITEMS_MAX` candidates: the first ones in order and `complete: false`.
19. `plan` is `Some` only when all three layers ran. A plan is never published for a document with an unresolved line as runnable; that distinction is contract 25's (`Plan` vs `RunnablePlan`), not repeated here.

**Shared selection and navigation.**

20. `Navigator` holds one selection for the whole workspace: document, line (by `LineId`, stable across edits, I2), optional byte range with the revision it was measured in, and the tag of the view that set it. A view that receives `SelectionChanged` with its own tag ignores it. A consumer that finds `revision` older than its text uses only the `LineId`.
21. `go_to` emits `Requested`. The assembly opens or activates the document and calls the view's reveal method (G4.3). `NavTarget::Test(key)` is resolved by the view against its current analysis, because (file, title or id) is how design 6.7 names a test and it survives unsaved edits. A target that is not in the current text is reported by the view as a visible message; the document still opens.
22. Caret after undo and redo stays as [ux 4.2] (GD-12 a): the shared selection is not stored with history steps. Named here so that the stage-1 note "can replace then" is closed: not replaced in stage 2.

**Context.**

23. `WorkspaceContext` holds the chosen DUT profile, bench and target, each optional ("not chosen" is a value, not a default). Every `set` raises the generation. Stage 2 has no screen that sets it (the pickers are stage 4, [ux 2.1]); tests set it. Derived values made under another generation compare as `Stale`.

**Settings.**

24. One text file `settings.toml` in the roaming folder [OD-G-16], one layer (defaults and the user's file, ST table). Read at start and when the settings screen opens (`reload`); never polled (PF-4).
25. `set` and `reset` change exactly the bytes of that key's value (or add or remove that one line) through the range patches of `hbs_files`; comments, order and unknown keys keep their bytes (I1). The change is applied to the snapshot at once and written on the background executor; a failed write is reported in `write_error` and the snapshot keeps the new value (the screen shows that it is not stored).
26. Broken file (TOML syntax error, duplicate key): `file = Broken { line, column, excerpt, message }`, all values `Unset`, and `set`/`reset` return `FileBroken` and write nothing until a `reload` reads a well-formed file (ST-6, ER-2, FB-9).
27. A value of the wrong type, an unknown mode word, a font size outside the range: `Invalid { raw, fault }`. For the three appearance keys the consumer draws with the default of the ST table and keeps showing raw value, reason and that the default is in use (the one written exception of FB). For a path key the state is `Unavailable(SettingError)`. An invalid value is never rewritten by the service on its own.
28. A key that is not one of the eight is kept and listed in `unknown` (shown as `이 버전이 모르는 설정`).
29. `paths[k]` for a path key: `Empty` when unset, `Missing` or `NotAFile` from one metadata query made at `reload` and after `set` (not polled), `Usable` otherwise. Nothing is searched on PATH and nothing is started (ST table). Whether the file is the right program is unknown and not claimed.

**UI state.**

30. One JSON file `ui-state.json` in the local folder with a `version` member. Holds: the shell's layout text (opaque), recent folders (most recent first, at most `RECENT_FOLDERS_MAX`, a folder once), and the session (folder, open document paths in tab order, active path). Never unsaved text ([ux 2.1.1]).
31. A file with an unknown version, duplicate keys or a wrong shape is not loaded and not overwritten in place: `load` renames it to `ui-state.rejected-<n>.json` beside it and returns `Rejected { kept_as, reason }`; if the rename fails, `kept_as` is `None` and `save` does nothing in this process (the original stays). The assembly shows this once as a message. [ours, part of OD-G-18]

### G3.4 What callers must not assume

- That an entity calls `notify`: `cx.observe` on a service never fires (OD-G-15). Subscribe to its events.
- That `Project` or `Documents` notices changes made by other programs.
- That an empty `diagnostics` means a clean document: read `layers`.
- That a `CompletionList`, an `AnalysisEvent` or a `SelectionSnapshot` is about the current revision: compare.
- That `ProjectSnapshot.entries` is the whole folder: read `scan`.
- That a `Usable` path is a working agent, or that `Unset` appearance values are errors.
- That `create` wrote a file, that `reload` discards history, that `Overwrite` compared anything.
- That the session's paths still exist at the next start.
- That `AppFolders::from_system` values may be logged or put into fixtures (they are private values, AGENTS 4).

### G3.5 Fixtures (hand-made, `crates\hbs_workspace\src\fixtures\`)

| Module | Content |
|---|---|
| `project.rs` | `PROJECT_FILES: [(&str /* relative path */, &[u8])]` for a small invented project (Hangul and a space in one folder name, a dot folder, a `target` folder, an empty folder, one non-UTF-8 file, one file of `DOCUMENT_MAX_BYTES + 1` zero bytes described by length, not stored); `expected_entries()` and `expected_index()` written by hand in the contract order; `snapshot_small()` built with constructors only |
| `settings.rs` | settings texts as byte strings: all eight keys; comments and an unknown key; invalid mode word; font size out of range; duplicate key; syntax error (with the expected line, column, excerpt); each with its hand-written `SettingsSnapshot`; `set_cases()`: (text before, key, value, text after) with the exact bytes after |
| `ui_state.rs` | three JSON texts (valid version 1, unknown version, duplicate key) and the expected `UiState` |
| `analysis.rs` | `analysis_example()`: a hand-built `DocumentAnalysis` for the stage-2 example test (tokens, outline, two diagnostics, one with a fix) using the hand-made script fixtures of contract 22; `freshness_cases()`; `completion_cases()`: (text, offset, expected labels in order, expected patches) written from design 5 and 6.10 and the `supply@1` type file, not from the function under test |
| `documents.rs` (extended) | cases for create, reload and overwrite: bytes before on disk and in the buffer, the call, bytes after, dirty flag, undo result |

Byte properties (BOM, CRLF, the non-UTF-8 file) have their own tests (TS-8). No fixture holds a real path, user name or folder of this PC.

### G3.6 Tests of the contract package

Skeleton compiles with and without `fixtures`; every real function and constant is tested (`classify_path` table, `freshness` table, `SETTING_KEYS` against the table of `quality-rules.md` 2 read with `include_str!`: eight rows, numbers 2 to 9, defaults 16 and 15); every fixture is checked for its stated properties; every stub returns `NotInThisStage` (`tests\surface\`); the stage-1 tests of contract 45 pass unchanged except the ones that match `SaveError::Io` (one field added) and `ChangeCause` exhaustively.

### G3.7 What the wave packages close

S2-G3 (part 1): documents additions, `Project`, `WorkspaceContext`, `Settings`, `UiStateStore`, `AppFolders`. S2-G8 (part 2): `Registries`, `Analysis` without the plan (tokens, outline, text and structure diagnostics, completion), `Navigator`. S2-G11 (part 3): registry and bench layers, `plan`. Each removes the stub variants of its enums; the last one leaves no marker in the crate.

## G4. Contract 28: the rest of the editor minimum (`hbs_ui`, `hbs_view_source`)

### G4.1 What it covers

[ux 4] group "언어 도움": completion, inline diagnostics with quick fixes, outline; the six token colours ([ux 4], [ux 10]); the items `hbs_ui.md` 46.15 assigns to this contract (decorations over byte ranges, the place of the completion list, outline); the view that joins the document service and the widget (stage-2 wave 1); the default line break ([ux 10], GD-7). It also carries the document unit "Zed reference: completion" (G11).

Read-only mode (46.15) has no consumer in stage 2 and is not built (OD-G-29).

### G4.2 Kit share: `hbs_ui` (sketch)

```rust
// theme: six token colours (values from the One themes, MIT; lead adds them to ux.md 9, G11)
pub enum Token { /* existing */ SyntaxKeyword, SyntaxName, SyntaxCommand, SyntaxLiteral, SyntaxText, SyntaxComment }   // OD-G-4

// editor::decorations
pub enum TokenKind { Keyword, Name, Command, Literal, Text, Comment }          // exactly six ([ux 4])
pub struct TokenSpan { pub range: Range<usize>, pub kind: TokenKind }
pub enum MarkKind { Error, Warning, Hint, Unresolved }
pub struct Mark { pub range: Range<usize>, pub kind: MarkKind, pub message: SharedString /* one line */, pub fixes: u8 }
pub struct Decorations { pub tokens: Arc<[TokenSpan]>, pub marks: Arc<[Mark]>, pub stale: bool }
pub const DECORATION_SPANS_MAX: usize = 1 << 20;                                // [ours]; more is an error, not a cut
pub struct MenuItem { pub label: SharedString, pub detail: Option<SharedString>, pub help: Option<SharedString> }
pub enum MenuPurpose { Completion, QuickFix }
pub struct EditorMenu { pub purpose: MenuPurpose, pub anchor: usize /* byte offset */, pub items: Arc<[MenuItem]>, pub complete: bool }
pub enum EditorAction { /* existing */ ShowCompletions, ShowQuickFixes, NextDiagnostic, PreviousDiagnostic }
pub const COMPLETION_KEYMAP: [(&str, MenuAction); N];                           // rows from the new reference section, G-3 tests
pub enum MenuAction { Next, Previous, PageDown, PageUp, Accept, Dismiss }
pub enum EditorEvent { /* existing */
    CompletionRequested { generation: u64, offset: usize, typed: bool },
    QuickFixRequested { generation: u64, mark: usize },
    MenuAccepted { generation: u64, purpose: MenuPurpose, index: usize },
    MenuDismissed }
pub enum EditorError { /* existing */ InvalidSpan { index: usize }, TooManySpans, MenuAnchor, NotInThisStage }
impl DocumentEditor {
    pub fn set_decorations(&mut self, generation: u64, decorations: Decorations, cx: &mut Context<Self>) -> Result<bool, EditorError>;
    pub fn set_menu(&mut self, generation: u64, menu: Option<EditorMenu>, window: &mut Window, cx: &mut Context<Self>) -> Result<bool, EditorError>;
    pub fn menu(&self) -> Option<&EditorMenu>;
}
// EditorFrame gains: tokens: Vec<(Range<usize>, Token)> (painted rows only), marks: Vec<EditorMarkFrame>, decorations_stale: bool,
//                    menu: Option<EditorMenuFrame { bounds, rows, active, help: Option<Bounds> }>, mark_message: Option<Bounds>
```

Behaviour the document (`hbs_ui.md`, new section "계약 28") must state:

1. **Decorations are the owner's.** The widget draws what it was given for its current generation and never derives a colour or a mark from the text. `Ok(false)` and no change for another generation (the rule of find answers [kit]). Token spans: ascending, not overlapping, not empty, on scalar boundaries, inside the text; marks: ascending by start, may overlap; a violation is `InvalidSpan { index }` and nothing changes.
2. **Cost.** One frame constructs decorations for the painted rows only (binary search by row range); 50 000 spans cost the same per frame as 50 (PF-2). Decorations use the widget's existing range-decoration path (46.15: "더하기").
3. **Drawing.** A token span colours the text with its theme token; text outside spans is `editor.foreground`. A mark is an underline in the status token of its kind (`error`, `warning`, `hint`; `Unresolved` uses `warning` with its own frame kind so that a test can tell them apart); colour is never the only signal: the message of the mark under the caret is shown as text in a one-line strip at the bottom of the widget with icon and words (kit `StatusLabel`), and `frame().mark_message` records it. [OD-G-6]
4. **Stale decorations.** With `stale: true` marks are underlined in `text.muted` and `frame().decorations_stale` is true; token colours are drawn as given. The widget does not decide staleness; the owner sets it. [OD-G-5]
5. **After an edit of its own** the widget keeps the decorations it holds, shifted by the edit (spans that the edit touches are cut to the untouched part or dropped), marks them stale and waits for the owner's next `set_decorations`. A new source through `set_source(Reset)` drops them.
6. **Menu.** `set_menu(Some)` shows a list anchored at the caret place `anchor` (below the row, above it when there is no room, always inside the window; `MenuAnchor` when `anchor` is not a caret place). While it is shown the keys of `COMPLETION_KEYMAP` go to the menu before `EDITOR_KEYMAP`; every other key acts as without a menu. Typing does not accept an item ("글자를 치는 것만으로 항목을 고르지 않는다" [kit]). `Accept` emits `MenuAccepted` and closes the menu; the owner makes the edit with `DocumentEditor::edit` (one request, so a `uses` line and the insertion are one history step). The help text of the active item is drawn beside the list ("완성 메뉴와 옆 도움말", [D 10]). The list is virtualized; at most `COMPLETION_ITEMS_MAX` rows are given; `complete: false` shows a last line `더 있음` that cannot be chosen.
7. **When the widget asks.** `CompletionRequested { typed: true }` after an accepted typing request whose inserted text is one scalar of the trigger set (name characters, `.`, `=`, `$`) [ours, OD-G-8]; `typed: false` for `ShowCompletions`. A composing string never triggers; keys the input method consumes reach neither menu nor key table (WU-6, [ux 4]). Any selection change that is not typing, any edit of another kind, blur, and `Dismiss` close the menu and emit `MenuDismissed`.
8. **Diagnostic keys.** `NextDiagnostic` and `PreviousDiagnostic` move the caret to the start of the next or previous mark and wrap; with no marks nothing happens. `ShowQuickFixes` emits `QuickFixRequested` for the first mark under the caret that has `fixes > 0`; with none it emits `Rejected` with a reason. The keys come from the reference section (G11); until it exists they are not bound (the actions work through `perform`).
9. **Must not assume:** that the widget filters or orders menu items; that a mark's `message` is checked for meaning; that decorations survive `Reset`; that `MenuAccepted` changed the text.

`TabBar` (contract 48 uses it, defined here because it is the same crate package): a pointer press on the already selected tab emits `TabSelected` with `cause: Pointer` and a new field `changed: false` [CG 12.1]. Keyboard, paging and program selection keep emitting only on a change.

Gallery: two new entries `decorations.rs` (coloured text with marks, toggled stale) and `completion.rs` (a menu over invented items); `main.rs` gains the two pages (contract unit).

### G4.3 View share: `hbs_view_source` (new crate, sketch)

```rust
pub const SOURCE_INDENT_DEFAULT: u8 = 2;                 // design 6.2: "도구는 2칸을 쓴다"
pub const SOURCE_COMMENT_PREFIX: &str = "#";             // `.hbt` (6.2) and TOML
pub const SOURCE_DEFAULT_LINE_BREAK: LineBreak = LineBreak::Lf;   // OD-G-10
pub struct SourceServices { pub documents: Entity<Documents>, pub analysis: Entity<Analysis>, pub navigator: Entity<Navigator> }
pub enum SourceViewError { UnknownDocument, Editor(EditorError), NotInThisStage }
pub enum SourceNotice { Rejected(EditorError), TargetGone, CompletionUnavailable(/* reason */), /* one-line texts as constants */ }
pub enum SourceViewEvent { Notice(SourceNotice) }
impl SourceView {                                         // Render + Focusable + EventEmitter<SourceViewEvent>
    pub fn new(services: SourceServices, id: DocumentId, appearance: Entity<UiAppearance>, tab_index: isize, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn document(&self) -> DocumentId;
    pub fn perform(&mut self, action: EditorAction, window: &mut Window, cx: &mut Context<Self>) -> Result<(), SourceViewError>;
    pub fn reveal(&mut self, target: &NavTarget, window: &mut Window, cx: &mut Context<Self>) -> Result<(), SourceViewError>;
    pub fn frame(&self, cx: &App) -> SourceViewFrame;    // the editor's frame plus: layers, diagnostic count by kind, freshness
}
pub fn token_kind(class: /* token class of contract 22 or TOML */) -> Option<TokenKind>;   // real, table
pub fn mark_kind(severity: /* contract 22 */) -> MarkKind;                                   // real, table
impl OutlineView {                                        // a panel: Render + Focusable
    pub fn new(services: SourceServices, active: /* which document: follows Navigator's selection */, appearance: Entity<UiAppearance>, tab_index: isize, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn frame(&self, cx: &App) -> OutlineFrame;
}
pub const OUTLINE_TITLE: &str = "개요";  pub const OUTLINE_EMPTY: &str = "개요 없음";  pub const OUTLINE_NO_DOCUMENT: &str = "열린 문서 없음";
```

Behaviour the document (`hbs_view_source.md`, new) must state.

**Part 1 (wave 1).**

1. The view owns no text. Its `EditorSource` is a thin wrapper over `Arc<TextDocument>`; `line_at` does not scan (binary search over the line table). Its `EditorHost` turns a request into `Documents::edit(id, base, patches, merge)` with `merge = WithPrevious` exactly when the request has `continues` [kit, GD-11]; a refusal of the service is a refusal to the widget; `history` maps to `undo`/`redo` and `HistoryReply.changed` is `DocumentChange.span.new`.
2. A `DocumentEvent::Changed` whose revision the view did not produce itself (a form edit, a reload, a completion made elsewhere) is given to the widget as `set_source(Replaced { old, new })` from `ChangeSpan`; a reload with a span that covers the whole text is `Reset`.
3. Options given to the widget: indent width = the indentation unit of the file from the analysis when it has one, else `SOURCE_INDENT_DEFAULT` (design 6.2: the first indented line decides; tools use 2); TOML files use `SOURCE_INDENT_DEFAULT` [ours, OD-G-11]; comment prefix `#`; line break for a text without any = `SOURCE_DEFAULT_LINE_BREAK` [OD-G-10].
4. Find: on `FindRequested` the search runs on the background executor over the snapshot of that generation and answers with `set_find_matches`. Matching is by Unicode scalar values (WU-7): case-insensitive search compares each scalar after single-scalar lower-casing (a scalar whose lower case is more than one scalar compares as itself) [ours]; matches do not overlap and are found left to right; at most `FIND_MATCHES_MAX`, else `complete: false`. On `ReplaceRequested` the view builds one edit request (`Replace` or `ReplaceAll`) for the generation of the request; a stale one is refused by the widget [kit].
5. Refusals (`EditorEvent::Rejected`, `RenderFailed`) are re-emitted as `SourceViewEvent::Notice`; the assembly shows them in the message status item (G6.5). Nothing is swallowed (ER-4).
6. Line move and ids: OD-G-9 decides whether `MoveLines` requests go through an id-keeping call of contract 13.

**Part 2 (wave 3).**

7. On `AnalysisEvent::Updated` for its document the view maps tokens and diagnostics to `Decorations` (tables `token_kind`, `mark_kind`) and calls `set_decorations` with `stale = (freshness == Stale)`. It does no parsing and no sorting in `render` (PF-1).
8. The view shows, in a strip above the mark message, the count of diagnostics by kind and for each layer that did not run its reason, as `쓸 수 없음(이유)` with icon and words; while the analysis is stale the strip carries the label `낡음` ([ux 3] vocabulary: 신선도, 가용성). Zero counts are shown only for layers that ran.
9. Completion: `CompletionRequested` → `Analysis::complete`; the answer for the widget's current revision becomes `set_menu`; `MenuAccepted` → one `edit` with the item's patches (`EditKind::Program`) and the caret after the inserted text. A late or stale list is dropped. If the registry is not `Ready`, an explicit `ShowCompletions` produces the notice `CompletionUnavailable(reason)`; typed triggers stay silent.
10. Quick fixes: `QuickFixRequested` → menu of the fixes' titles of that diagnostic → `MenuAccepted` → one `edit` with the fix's patches. A fix made for an older revision is not applied.
11. Outline panel: rows from `DocumentAnalysis.outline` of the document the shared selection names (kit `Tree`, virtualized); `enter` or a double press calls `Navigator::go_to(Line(id))`; the row that holds the caret's line is marked. No document: `OUTLINE_NO_DOCUMENT`; a kind without outline: `OUTLINE_EMPTY`; stale outline: label `낡음`. [OD-G-7]
12. `reveal(target)`: `Start`, `Line(id)` (caret to the first non-blank column of that line, revealed), `Test(key)` (resolved in the current analysis). A target not found: notice `TargetGone`, caret unchanged.
13. The view reports the caret's line to `Navigator::select` with its own `ViewTag` when the caret moves to another line (not on every column change).

Must not assume: that `SourceView` saves or closes anything (the assembly does, through `Documents`); that a notice is shown by the view; that the outline follows the tab (it follows the shared selection).

### G4.4 Fixtures (hand-made)

| Crate | Module | Content |
|---|---|---|
| `hbs_ui` | `fixtures::decorations` | `decoration_cases()`: text, spans, marks, expected painted tokens for a given viewport; invalid span cases with the expected error index; `expected_completion_keymap()` with evidence rows (reference section and row, or `Ours`) |
| `hbs_ui` | `fixtures::menu` | `menu_cases()`: items, key script, expected active index and events; composition case |
| `hbs_view_source` | `fixtures::cases` | `view_cases()` (G1.2 wave 1): initial bytes, key script, clipboard text, expected bytes; `find_cases()`: text, query, case option, expected ranges, written by hand including Hangul, `İ` and a surrogate-pair character |
| `hbs_view_source` | `fixtures::scenario` | `scenario_cases()` (G1.2 wave 3): steps and expected labels, marks (kind names of 6.9), outline rows, final bytes; `expected_token_table()` and `expected_mark_table()` as second copies of the two mapping tables |

### G4.5 Tests of the contract package and what the wave packages close

Contract package: skeleton compiles; the new theme tokens equal the table of `ux.md` 9 (the existing theme test, after the lead added the rows); copy and evidence tests of `COMPLETION_KEYMAP` (the evidence test reads the new reference section); `token_kind` and `mark_kind` equal their fixture copies and `token_kind` has exactly six kinds in its image; span validation is real and tested; stubs return `NotInThisStage`; gallery pages draw at three font sizes in both themes.

S2-G1 closes the kit share (frames, keys, menu, tab change) and removes `EditorError::NotInThisStage`. S2-G2 closes part 1, S2-G9 part 2 (removes `SourceViewError::NotInThisStage` and the outline stub render).

## G5. Contract 48 (proposed number): the shell side of the first app (`hbs_shell`, widens 4 and 46)

### G5.1 What it covers

Design 12 wave 2 names "셸 쪽" without a contract number; `hbs_shell.md` 46.13 lists what stage 2 owes: the file finder, the confirmation when a window with dirty tabs closes, a visible place for the palette's failures, focus on a re-press of the active tab, the keys for file finder and settings, and the decision on the Zed keys not taken in stage 1. Adding a key to the fixed keymap is a contract change (`interfaces.md` 4.4), so this must be a contract (OD-G-2).

### G5.2 Public surface (sketch)

```rust
// keymap: twelve rows. New: ("ctrl-p", ToggleFileFinder), ("ctrl-,", OpenSettings)     // OD-G-27
pub enum ShellAction { /* existing */ ToggleFileFinder, OpenSettings }
pub const KEYMAP: [(&str, ShellAction); 12];

// finder: a picker overlay whose items the registrant gives and the shell filters and ranks
pub struct FinderId(SharedString);
pub struct FinderItem { pub id: SharedString, pub label: SharedString /* matched first */, pub detail: SharedString /* matched second, may be empty */ }
pub struct FinderSpec { pub id: FinderId, pub placeholder: OneLine, pub empty: OneLine,
    pub items: Arc<[FinderItem]>, pub incomplete: Option<OneLine> /* shown as a last line when the registrant's list is cut */ }
pub const FINDER_FOREGROUND_MAX: usize = 2_000;     // more items: the filter runs on the background executor [ours]
pub const FILE_FINDER: &str = "shell.finder.file";
pub enum ShellOverlay { Palette, UnsavedConfirm { tab: TabId }, Finder { id: FinderId }, CloseWindowConfirm, Prompt { id: SharedString } }
pub enum FinderEvent { Confirmed { finder: FinderId, item: SharedString }, Dismissed { finder: FinderId } }
impl Shell {
    pub fn open_finder(&mut self, spec: FinderSpec, window: &mut Window, cx: &mut Context<Self>) -> Result<(), ShellError>;
    pub fn finder(&self) -> Option<Entity<Picker>>;
    // a registrant's own three-answer question on the overlay layer (changed-on-disk, G6.4)
    pub fn open_prompt(&mut self, id: impl Into<SharedString>, spec: ModalSpec, window: &mut Window, cx: &mut Context<Self>) -> Result<(), ShellError>;
}
pub enum PromptEvent { Answered { id: SharedString, choice: usize } }

// window close
pub const CLOSE_WINDOW_TITLE: &str = "저장 안 된 변경";
pub const CLOSE_WINDOW_CHOICES: [&str; 3] = ["모두 저장", "저장 안 함", "취소"];   pub const CLOSE_WINDOW_CANCEL: usize = 2;
pub const CLOSE_WINDOW_NAMES_MAX: usize = 8;        // titles listed; the rest as "외 {n}개" [ours]
pub fn close_window_message(titles: &[&str]) -> String;                           // real
pub enum WindowEvent { CloseRequested, CloseConfirmed, CloseCancelled { reason: CloseCancel } }
pub enum CloseCancel { Answered, SaveFailed { tab: TabId } }
impl Shell {
    pub fn request_close_window(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<(), ShellError>;
    pub fn report_save_failed(&mut self, id: &TabId, cx: &mut Context<Self>) -> Result<(), TabError>;   // the registrant's duty during a pending close
}

// notices: what the shell refused or could not draw, for the registrant to show
pub enum ShellNotice { QueryRejected(SharedString), RenderFailed(SharedString) }
impl EventEmitter<ShellNotice> for Shell {}  impl EventEmitter<FinderEvent> for Shell {}
impl EventEmitter<WindowEvent> for Shell {}  impl EventEmitter<PromptEvent> for Shell {}
pub enum ShellError { /* existing */ NotInThisStage }
pub fn layout_to_text(state: &LayoutState) -> String;  pub fn layout_from_text(text: &str) -> Result<LayoutState, RejectedState>;   // OD-G-18
```

### G5.3 Behaviour the document must state

1. **Finder.** One overlay at a time [kit 46.6]; the finder uses the kit `Picker` and the overlay rules of the palette (opens over the content, focus in the query, `escape`, the opening key and a press outside close it, focus returns by the rule of [ux 2.1.1] "층이 닫힐 때의 포커스"). The shell knows labelled items, not files (`interfaces.md` 4.4: no domain type).
2. **Ranking** [ours, OD-G-22]: the four grades of `match_label` [ux 2.1.2] applied to `label`; an item whose label does not match is tried against `detail` and ranks after every label match. Order: grade, where the first match starts, label length, the registrant's order. An empty query lists the items in the registrant's order. The first enabled item is active after every new list; typing alone confirms nothing.
3. **Cost.** Up to `FINDER_FOREGROUND_MAX` items are filtered in the query handler; above it the filter runs on the background executor and the picker shows `찾는 중` until the batch for the current query arrives; a batch for an older query is dropped (the picker's late-batch rule [kit 46.16]). The list is virtualized.
4. **Confirm.** `enter` or a press on an item closes the finder, returns focus, then emits `Confirmed` (deferred, G-6), so the registrant may call the shell.
5. **File finder key.** `ctrl-p` with no overlay emits `ShellAction::ToggleFileFinder` to the registrant as the command `FILE_FINDER` would; the registrant (assembly) answers by calling `open_finder` with the project's files. With the finder open, `ctrl-p` closes it. The command `파일: 파일 찾기` is registered by the assembly and is `쓸 수 없음(열린 폴더 없음)` without a project.
6. **Window close.** The shell registers the window's should-close callback. With no dirty tab the close is confirmed at once (`CloseConfirmed`). With dirty tabs the close is refused for now and the overlay `CloseWindowConfirm` opens: title `저장 안 된 변경`, a text that lists up to `CLOSE_WINDOW_NAMES_MAX` titles of dirty tabs in strip order and "외 {n}개" for the rest, answers `모두 저장` / `저장 안 함` / `취소`, initial focus and `escape` on `취소` (the same reasons as GD-3). [OD-G-21]
   - `저장 안 함`: `CloseConfirmed`; the tabs are not removed by the shell (the window goes away); the registrant closes the documents.
   - `모두 저장`: the shell emits `SaveRequested { id, then_close: false }` for every dirty tab and enters "close pending". When no tab is dirty any more it emits `CloseConfirmed`. When the registrant calls `report_save_failed(id)` or any tab becomes dirty again by an edit, the pending close ends with `CloseCancelled { SaveFailed { tab } }` and the window stays; the failure itself is shown by the registrant's status item (ER-7).
   - `취소`: `CloseCancelled { Answered }`.
   - The registrant closes the window after `CloseConfirmed` (it first saves the UI state). The menu entry `종료` runs the same flow. While a close is pending no second confirmation opens.
   - Stage 4 adds the question for a connected real bench ([ux 1]: "안전 상태로 만들고 닫기 / 취소"); the document says that this flow is where it will hook in, and defines nothing for it.
7. **Prompt.** `open_prompt` shows a kit `Modal` from a validated `ModalSpec` on the overlay layer and reports the answer with the registrant's id. It exists so that a registrant's question obeys the one-overlay rule and never blocks a root-level key binding [kit 46.6].
8. **Notices.** A refused palette or finder query and a render failure of an overlay are emitted as `ShellNotice` (they were unobservable in stage 1, [CG 12.3]). The shell draws nothing for them.
9. **Re-press of the active tab.** With the kit change of G4.2 a pointer press on the active document tab moves focus to its view [CG 12.1].
10. **Settings key.** `ctrl-,` runs the registrant's command `설정: 설정 열기` (id constant `shell.settings.open`, registered by the assembly). The shell owns the key, not the screen.
11. **Layout text.** `layout_to_text` and `layout_from_text` give the version-1 `LayoutState` a text form (JSON with the `version` member) so that the registrant can persist it without knowing its fields; `layout_from_text` rejects with the same `RejectedState` values as `PreparedLayout::prepare`. `LayoutState` stays version 1 and still holds no document tab [OD-G-18].
12. **Zed keys not taken** (to be written as differences in [ux 2.1.1] by the lead, OD-G-27): save as, save all, save without format (moot: a save never formats), close window, quit, the second file finder key `ctrl-e`, open (`ctrl-o`, `ctrl-k ctrl-o`), new file (`ctrl-n`). Each of these functions that exists in stage 2 is a palette command and a menu entry without a key.
13. Stage-1 limits kept as they are and named: with a restored state that points at a missing panel id, `탭: 다음 탭` and `탭: 이전 탭` look available and do nothing (46.13). Recommendation: S2-G4 fixes it inside the existing surface (availability counts activatable items); it needs no contract text beyond one sentence.

Must not assume: that the shell opens files, knows which finder item is a file, saves anything, or closes the window itself; that `CloseConfirmed` follows every `CloseRequested`.

### G5.4 Fixtures and tests

`hbs_shell::fixtures`: `expected_keymap()` with twelve rows and evidence (`ctrl-p`: reference 9.9 `file_finder::Toggle`; `ctrl-,`: reference 3.2 key table; the evidence reader is widened to that table); `finder_cases()`: items, query, expected order and active item, written from rule 2; `expected_close_window()`: the strings and the message for one, eight and eleven titles; `layout_text_v1()`: a hand-written JSON text and its `LayoutState`, plus rejected texts. Contract tests: copy and evidence tests, `close_window_message`, layout text round trip against the hand-written text (not against its own output), stubs. The existing test that asserts ten keymap rows becomes twelve.

S2-G4 closes it: module `finder`, `window`, `prompt` of `tests\hbs_shell.rs`; existing shell tests pass unchanged apart from the row count.

## G6. Contract 49 (proposed number): the first runnable app (`hbs_view_explorer`, `hbs_view_settings`, `hbstudio`)

### G6.1 What it covers

The three crates design 12 wave 2 builds and no listed contract introduces (crates enter only through a contract commit, `interfaces.md` 3.2). One description document per crate: `hbs_view_explorer.md`, `hbs_view_settings.md`, `hbstudio.md`.

### G6.2 `hbs_view_explorer` (sketch and behaviour)

```rust
pub const EXPLORER_TITLE: &str = "탐색";  pub const EXPLORER_NO_FOLDER: &str = "열린 폴더 없음";
pub const EXPLORER_TRUNCATED: &str = "항목이 너무 많아 일부만 보입니다";   pub const EXPLORER_FILTER_PLACEHOLDER: &str = "태그로 거르기";
pub struct ExplorerServices { pub project: Entity<Project>, pub navigator: Entity<Navigator> }
pub enum ExplorerRowKind { Folder { expanded: bool }, File(DocumentKind), Test, Issue }
pub struct ExplorerRowFrame { pub depth: u16, pub label: SharedString, pub kind: ExplorerRowKind, pub note: Option<SharedString> }
impl ExplorerView { pub fn new(services: ExplorerServices, appearance: Entity<UiAppearance>, tab_index: isize, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn set_tag_filter(&mut self, tags: &str, cx: &mut Context<Self>);   pub fn frame(&self, cx: &App) -> ExplorerFrame; }
pub fn visible_rows(snapshot: &ProjectSnapshot, expanded: &ExpandedSet, filter: &TagFilter) -> Vec<ExplorerRow>;   // real, pure, tested by table
```

1. Model: the Zed project panel tree ([D 10], [ux 2.1]); difference stated by the design: filtering by the tests' `tags`. Further differences this contract writes (OD-G-23): no file operations (new, rename, delete, cut, copy, paste, drag), no preview tab, no git or diagnostics decoration, no automatic refresh (no file watching), no "reveal active file".
2. Rows: folders and files of the snapshot in its order; a `Test` file can be expanded to its tests (title, tags as a note). A folder with `EntryIssue` and a file with `FileIndex::Unreadable` show `쓸 수 없음(이유)` with icon and words and stay in the tree. `ScanState::Truncated` shows `EXPLORER_TRUNCATED` as a first row.
3. Keys and pointer are the kit `Tree` rules ([ux 2.1] [출발점]): press selects, the chevron toggles, `enter` or a double press activates. Activation: folder → toggle; file → `Navigator::go_to { path, Start }`; test → `go_to { path, Test(key) }`. The view opens nothing itself.
4. Tag filter (EDT-7): a kit `TextInput`; names separated by spaces; a test matches when it carries **all** named tags [ours]; with a non-empty filter the tree shows only matching tests, their files and ancestor folders, expanded. Unreadable test files stay visible under a filter (their tags are unknown, not absent). Tag names are compared exactly (design 6.2: names are case-sensitive).
5. `visible_rows` is computed when the snapshot, the expansion or the filter changes, never in `render`; the tree is virtualized (PF-1, PF-2). Expansion state is not persisted (ST-1 does not list it).
6. Fixtures: `expected_rows()` for the project fixture of contract 27 under three expansion sets and two filters, written by hand. Tests of the wave package: frame rows, activation events on a recording `Navigator`, filter, truncated and unreadable rows, 50 000 entries construct only visible rows.

### G6.3 `hbs_view_settings` (sketch and behaviour)

```rust
pub struct SettingsServices { pub settings: Entity<Settings> }
impl SettingsView { pub fn new(services: SettingsServices, appearance: Entity<UiAppearance>, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn frame(&self, cx: &App) -> SettingsFrame; }   // categories, items, each item's control kind, state words, banner
pub enum SettingsViewEvent { CloseRequested, OpenFileRequested }
pub const SETTINGS_CATEGORIES: [&str; 2] = ["모양", "에이전트"];   pub const SETTINGS_ITEMS: [(SettingKey, &str /* label */, &str /* note */); 8];
pub const SETTINGS_SEARCH_KEYMAP: [(&str, SettingsAction); 3];   // ctrl-f search, escape and ctrl-w close (reference 3.2)
```

1. [ux 11] is the specification; the contract adds only what it leaves open. The view is the content of a second window that the assembly opens (reading R-1 in OD-G-17: [ux 11] "설정 창", reference 3.2 "별도 창", appendix A "둘째 창의 틀").
2. Left: the two categories; right: the items of the chosen category; a search field (`ctrl-f`) that filters items by `match_label` on label and note. Controls: theme mode = kit combo box with three words; font sizes = a numeric `TextInput` with minus and plus buttons; paths = `TextInput`. Each item has `기본값으로`.
3. A change calls `Settings::set` at once; there is no save button (ST-6). The view never applies appearance itself; it draws the snapshot it gets back. A typed value the model refuses stays in the field with the reason beside it and nothing is stored.
4. Path items show: the path in use, its `PathUse` as `쓸 수 없음(이유)` or nothing when usable, what happens when empty, and the note `다음에 띄우는 에이전트부터 적용` (ST table). In stage 2 no agent exists; the note stays true.
5. Broken file: a banner with line, column, excerpt and message, every control disabled with `쓸 수 없음(설정 파일 오류)`, and a button `설정 파일 열기` that emits `OpenFileRequested` (the assembly opens `settings.toml` as a document in the main window, where it can be repaired; after that document is saved the assembly calls `Settings::reload`). Invalid appearance value: raw value, reason and "기본값으로 그리는 중" at the item until fixed. Unknown keys: a list `이 버전이 모르는 설정` with key and raw value.
6. Not followed (written differences, [ux 11]): user and project file switch, keymap editor, font pickers, theme picker.
7. Tests of the wave package: frame for each fixture snapshot of contract 27 (`settings.rs`), key cases, a `set` reaches a real `Settings` over a scratch folder and the file bytes equal the fixture's "after" text, the broken-file frame, search.

### G6.4 `hbstudio`: the assembly (sketch and behaviour)

```rust
// crates\hbstudio: src\main.rs (a few lines: Application, AppFolders::from_system, InstallLayout from the executable's folder, run) and src\lib.rs
pub struct AppInputs { pub folders: AppFolders, pub install: InstallLayout }
pub enum StartError { Folders(FolderError), UiState(UiStateError), Layout(/* shell error */), NotInThisStage }
pub struct Assembly { /* handles to the model entities, the shell and its window */ }
impl Assembly {
    pub fn start(inputs: AppInputs, cx: &mut App) -> Result<Assembly, StartError>;      // opens the main window
    pub fn shell(&self) -> Entity<Shell>;   pub fn models(&self) -> &Models;              // for tests
    pub fn open_folder(&self, root: &Path, cx: &mut App) -> Result<(), ProjectError>;
    pub fn open_document(&self, path: &Path, target: NavTarget, cx: &mut App);
}
pub const COMMANDS: [(&str /* id */, &str /* title */); N];   pub const MENU: [&str; M];   pub const STATUS_ITEMS: [&str; 2];
pub const STATUS_DOCUMENT: &str = "hbstudio.status.document";  pub const STATUS_MESSAGE: &str = "hbstudio.status.message";
```

Registrant duties (from `hbs_shell.md` 46.10 and `S1-CG\plan.md` 2.1, 2.5, 7.2; this list is the contract text of `hbstudio.md`):

1. **Order.** `install_keymap`, then `install_text_input_keymap`; registry (panels: `탐색` left, `개요` left, [OD-G-7]; status items; commands; menu); `UiStateStore::load`; `PreparedLayout`; window; `Shell::new`; then session restore (rule 9). The window is shown before the scan, the registry and any document finish loading, and no process is started (PF-5, R4).
2. **Tabs.** `TabId` = the document's path as given at open (one document per file is the service's rule [kit 45]). On `NavigatorEvent::Requested`: `Documents::find` or `open`; on `Opened` create a `SourceView`, `open_tab` with title = file name and tooltip = full path, then `reveal`; if a tab exists, `activate_tab` then `reveal`. `OpenFailed` is shown as a message with path and cause (ER-2, ER-6: `TooLarge` names size and limit) and opens no tab.
3. **Dirty and title.** On every `DocumentEvent::Changed`, `Saved`, `SaveFailed` for a document with a tab: `set_tab_dirty(id, snapshot.dirty)`.
4. **Save.** `TabEvent::SaveRequested { id, then_close }` → `Documents::save`. `Saved` and `then_close` → `request_close_tab` again [kit 46.10]. `SaveFailed { ChangedOnDisk }` → `Shell::open_prompt` with the changed-on-disk question (strings below) → `다시 읽기`: `Documents::reload`; `덮어쓰기`: `save_with(Overwrite)`; `취소`: nothing. Any other `SaveFailed` → `report_save_failed` and the cause in the status item. [OD-G-13]
5. **Close.** `TabEvent::Closed { id }` → `Documents::close`, also while a write runs [kit 46.10].
6. **Window.** `WindowEvent::CloseConfirmed` → save the UI state (layout text, recent folders, session), close documents, close the window, quit when it was the last. The settings window is closed with the main window.
7. **Status items** (G-9: `Render` entities in `hbstudio` built from kit `StatusLabel` and `TruncatedLabel` only) [OD-G-24]:
   - `STATUS_DOCUMENT` for the active document tab: `저장 안 됨` when `dirty`, `저장 중` when `saving` is `Some`, both when both, nothing when neither or when no document tab is active; each with icon and words ([ux 3]; this is the item that carries the named exception of the tab strip, ADR 0025 B7). When `save_error` is `Some`: additionally the message `저장하지 못함: {원인}` (a message, not a state label), full text in the tooltip, with `leftover` named when present.
   - `STATUS_MESSAGE`: the most recent notice (shell notices [CG 12.3], source view notices, open failures, a rejected UI-state file, settings write errors) as one line with the error or warning icon, full text in the tooltip; it stays until the next notice or until the user activates the item (which clears it). A notice is never only logged (ER-4).
   - Place: registered in this order, document first; they follow the shell's own buttons in the status row [ours; [ux 10] "자리" is closed by this].
   - `SettingsSnapshot` with an invalid appearance value or a broken file: a third state shown in `STATUS_MESSAGE` permanently until fixed ([ux 11]: "오류가 풀릴 때까지 설정 화면과 상태 표시줄에 보인다").
8. **Appearance.** On `SettingsEvent::Changed`: `UiAppearance::set_mode` and `set_fonts` on every window, with the defaults of the ST table for `Unset` and `Invalid` values. A test in `tests\hbstudio.rs` asserts that the model's `FONT_PX_MIN/MAX` and defaults equal the kit's `FontSize` range and defaults (two crates, one fact).
9. **Session restore** [OD-G-19]: at start, if the UI state has a session: `open_folder(folder)`, then open its documents in order and activate the stored one. A folder or file that fails is shown in `STATUS_MESSAGE` with its path and cause and is left out; unsaved text is never restored. No session: no folder, explorer shows `열린 폴더 없음`, center shows `패널 없음` (the welcome page is stage 4).
10. **Commands** (only functions that exist; a command that cannot run now is listed disabled with its reason [ux 2.1.2]): `프로젝트: 폴더 열기`, `프로젝트: 새로 고침`, `파일: 파일 찾기`, `파일: 새 문서`, `설정: 설정 열기`, `설정: 설정 파일 열기`, `편집기: 완성 보이기`, `편집기: 빠른 수정`, `편집기: 다음 진단`, `편집기: 이전 진단`, `편집기: 찾기`, `편집기: 바꾸기`, `창: 닫기`. Editor commands call `SourceView::perform` on the active tab's view and are `쓸 수 없음(열린 문서 탭 없음)` otherwise [GD-26]. The four part-2 editor commands are registered by S2-G10, not before.
11. **Menu** [OD-G-26]: a flat list of working entries: `폴더 열기`, `새 문서`, `저장`, `설정`, `종료`.
12. **Folder and new-file paths** come from the system path dialog of gpui (`prompt_for_paths`, `prompt_for_new_path`) [OD-G-20]; the functions behind them (`open_folder`, `Documents::create`) are what tests call.
13. **Title.** `Shell::set_title(folder name, active file name)`.

Strings of the changed-on-disk question (constants in `hbstudio`, copied in its fixture): title `디스크의 파일이 바뀌었습니다`; text `'{title}'이(가) 다른 프로그램에서 바뀌었습니다.`; detail `다시 읽으면 지금 편집을 되돌리기로 되찾을 수 있습니다. 덮어쓰면 디스크의 변경이 사라집니다.`; answers `다시 읽기` / `덮어쓰기` / `취소`, initial focus and `escape` on `취소`.

Must not assume (for later stages that extend the assembly): that a view may be reached except through the tab map; that the assembly holds rules; that `hbstudio.exe` reads a command line or an environment variable (ST-4): it has neither.

Fixtures (`crates\hbstudio\src\fixtures\`): `expected_commands()`, `expected_menu()`, the changed-on-disk strings, `expected_status_document()` (the four combinations of dirty and saving with their words), `expected_explorer_after_open()`. Tests of the contract package: copy tests of those tables; `Assembly::start` is a stub. S2-G7 closes G1.2 wave 2; S2-G10 adds the part-2 wiring and the joined scenario.

## G7. Test means shared by the G packages

- `TestAppContext` and the harness shapes of `crates\hbs_ui\tests\support` and `crates\hbs_shell\tests\support` (public surface only, `hbs_ui.md` 46.21); each new crate gets its own `tests\support\` written by the contract unit.
- Files: `hbs_testkit::scratch_dir` under the worktree's `target\`; folders are removed on success (TS-12). App folders in tests are scratch folders; no test calls `AppFolders::from_system` except one that checks both results are absolute paths and prints nothing.
- The fixture project is copied byte for byte from `fixtures\s2\…` (N-6) or, for `hbs_workspace` part 1, written from `fixtures::project::PROJECT_FILES`.
- The system path dialog and the real window are not covered by tests; they go to the owner's screen checklist (G11).
- No sleep: tests advance with `run_until_parked` and assert event order (TS-6, TS-14).

## G8. Manifest and policy changes

| File | Change | Unit |
|---|---|---|
| root `Cargo.toml` | `members`: add `crates/hbs_view_source`, `crates/hbs_view_explorer`, `crates/hbs_view_settings`, `crates/hbstudio`. `[workspace.dependencies]`: add those four and `hbs_ui`, `hbs_shell` (path entries), and `windows = "=0.62.2"` if the lead wants the version in one place (today `hbs_rpc` declares it itself) | S2-CGc |
| `Cargo.lock` | package entries of the four crates (S2-CGc); the new edges of `hbs_workspace` (S2-CGb). Method of the stage-1 scaffold: `cargo metadata` without `--locked`, no `update`. S2-CGa must leave it unchanged except for the `serde` edge of `hbs_shell`, if OD-G-18 is accepted as recommended; if cargo changes more, stop and report | S2-CGa, b, c |
| `crates\hbs_workspace\Cargo.toml` | dependencies: `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_files`, `serde`, `serde_json` (workspace entries); `[target.'cfg(windows)'.dependencies] windows = { version = "=0.62.2", features = ["Win32_Foundation", "Win32_UI_Shell", "Win32_System_Com"] }`; `fixtures` forwards to the `fixtures` features of the pure crates it builds values from | S2-CGb |
| `crates\hbs_shell\Cargo.toml` | `serde.workspace = true`, `serde_json.workspace = true` for the layout text (OD-G-18) | S2-CGa |
| `crates\hbs_ui\Cargo.toml` | none | - |
| `crates\hbs_view_source\Cargo.toml` (new) | deps: `gpui`, `hbs_ui`, `hbs_workspace`, `hbs_text`, `hbs_script`, `hbs_catalog`; dev: `gpui` test-support, `hbs_workspace` and `hbs_ui` with `fixtures`, `hbs_testkit`; `[features] fixtures`; one integration target; `[lints] workspace = true` | S2-CGc |
| `crates\hbs_view_explorer\Cargo.toml`, `crates\hbs_view_settings\Cargo.toml` (new) | deps: `gpui`, `hbs_ui`, `hbs_workspace` (explorer also `hbs_text` if it names `LineId`); dev as above | S2-CGc |
| `crates\hbstudio\Cargo.toml` (new) | `[lib]` and `[[bin]] name = "hbstudio"`; deps: `gpui`, `gpui_platform`, `hbs_ui`, `hbs_shell`, `hbs_workspace`, the three views, `hbs_text`; dev: test-support, fixtures features, `hbs_testkit` | S2-CGc |
| `tools\policy\layers.json` | none expected: the four crates, their layers, deps and gpui kinds are listed; `sets.views` holds the three views; `hbstudio` may depend on `@pure_data`, `@model`, `@ui`. To verify in S2-CGc: `hbstudio` has `gpui: all` and needs `gpui_platform` as a normal dependency; `integrationTests.max = 1` holds for all | S2-CGc (verify) |
| `clippy.toml` copies | none (no crate is pure or a spawner) | - |
| dependency ledger (lead) | no new external crate. New users: `gpui` (four crates), `gpui_platform` (`hbstudio` normal dependency), `serde`/`serde_json` (`hbs_workspace`, `hbs_shell`), `windows` (`hbs_workspace`, three features, known folders: the use the ledger already foresees) | lead |
| `crates\hbs_ui\NOTICE.md` | One theme syntax colour values (MIT) if not already covered; a line per file adapted from a gpui example | S2-CGa, S2-G1 |

To verify (read, not run), and who verifies: (1) `gpui_platform` as a normal dependency of a `layer: exe, gpui: all` crate passes the `layers` stage: S2-CGc; (2) the test platform runs `std::fs` scans given to the background executor at `run_until_parked` (holds for contract 45): S2-CGb; (3) a second window can be opened and driven in `TestAppContext`: S2-CGc with a probe test; if not, OD-G-17 falls back to option (b); (4) gpui's window should-close callback can be answered "no" and the window closed later by the app: S2-CGa with a probe test; (5) the test platform's clipboard carries multi-line text: S2-G2 at its start; (6) the kit `Scrollbar` and overlay layer can host the menu inside the editor without a change to `modal.rs`: S2-G1 at its start. If one does not hold, the unit stops and reports.

## G9. The work cut

### G9.1 Contract packages

| Package | Contracts | Base needs | Touches | Rows |
|---|---|---|---|---|
| S2-CGa | 28 kit share, 48 | main after stage 1; the lead's answers to OD-G-2, 4, 5, 6, 8, 18, 21, 22, 27; the reference sections of G11 items 1 and 2 on main; the `ux.md` 7.1 and 9 rows on main | `crates/hbs_ui/src/**`, `tests/**`, `examples/**`, `NOTICE.md`; `crates/hbs_shell/src/**`, `tests/**`; `docs/interfaces/hbs_ui.md`, `hbs_shell.md`; `protected crates/hbs_shell/Cargo.toml`, `protected Cargo.lock` | 0 scaffold (modules, fixture files, test modules, gallery pages); 1 editor additions and tab change with fixtures and document; 2 shell additions with fixtures and document |
| S2-CGb | 27 | row a: main after stage 1 and answers to OD-G-12 to 16, 18, 23, 30. Row b: the N-lane contracts 22, 23, 25, 26 merged (G1.3) and the answer to OD-G-3 | `crates/hbs_workspace/src/**`, `tests/**`; `docs/interfaces/hbs_workspace.md`; `protected crates/hbs_workspace/Cargo.toml`, `protected Cargo.lock` | a: documents additions, project, context, settings, UI state, folders; b: registries, analysis, navigator |
| S2-CGc | 28 view share, 49 | S2-CGa and S2-CGb (both rows) merged; answers to OD-G-7, 9, 10, 11, 17, 19, 20, 24, 26 | the four new crate folders; `docs/interfaces/hbs_view_source.md`, `hbs_view_explorer.md`, `hbs_view_settings.md`, `hbstudio.md`; `protected Cargo.toml`, `Cargo.lock`, the four new `Cargo.toml` | one row per crate |

Only one package that edits the root manifest or the lock file runs at a time, across both lanes (`lead.md` 4): S2-CGa (lock, if `serde` joins `hbs_shell`), S2-CGb and S2-CGc must be sequenced with the N-lane contract package. To let wave 1 start early, S2-CGb row a can merge before row b (ADR 0026: merged rows before the package ends), and S2-CGc can merge its `hbs_view_source` row first.

Acceptance of each: the skeleton compiles; every real function and every fixture has its test; tables pass the G-3 tests; documents state guarantees, "must not assume", caller duties and sources; no later scope needs a manifest, lock, policy, fixture, harness or document edit; the full gate passes.

### G9.2 Wave packages

Common (as stage 1): `base` = the main commit with the contract; no protected entry; no entry for `src/fixtures/**`, `tests/support/**`, `tests/surface/**`, `tests/fixture/**`, `tests/<crate>.rs`, `examples/gallery/main.rs`, `docs/**`. Reviews: none of these crates is on the ADR 0026 list, so core gate plus the lead's intake check.

| Id | Wave | Crate, content | Scope globs | Extra `crate` | Reads | Acceptance |
|---|---|---|---|---|---|---|
| S2-G1 | 1 | `hbs_ui`: decorations, menu, diagnostic actions, tab re-press | `crates/hbs_ui/src/editor/**`, `crates/hbs_ui/src/tabs.rs`, `crates/hbs_ui/src/theme.rs`, `crates/hbs_ui/tests/decorations/**`, `tests/completion/**`, `tests/tabs/**`, `examples/gallery/decorations.rs`, `examples/gallery/completion.rs`, `crates/hbs_ui/NOTICE.md` | `hbs_shell` | `hbs_ui.md` (46.3 to 46.15, section 28), reference completion section, [ux 4], [ux 9] | G1.2 "contract 28, kit share"; the stage-1 editor and tab tests pass unchanged; stub variant removed |
| S2-G2 | 1 | `hbs_view_source` part 1 | `crates/hbs_view_source/src/*.rs`, `crates/hbs_view_source/tests/part1/**` | none | `hbs_view_source.md` part 1, `hbs_workspace.md`, `hbs_ui.md` 46.3 to 46.13, [ux 4.2 to 4.7] | G1.2 wave 1 (ACC-2.10) |
| S2-G3 | 1 | `hbs_workspace` part 1 | `crates/hbs_workspace/src/*.rs`, `crates/hbs_workspace/tests/project/**`, `tests/documents2/**`, `tests/settings/**`, `tests/ui_state/**` | none (no other G crate uses it yet) | `hbs_workspace.md`, `hbs_files.md`, `quality-rules.md` 2 | G1.2 "contract 27, part 1"; the stage-1 document tests pass |
| S2-G4 | 2 | `hbs_shell`: finder, window close, prompt, notices, keys | `crates/hbs_shell/src/*.rs`, `crates/hbs_shell/tests/finder/**`, `tests/window/**`, `tests/prompt/**` | none | `hbs_shell.md`, `hbs_ui.md` (picker, modal, tabs), reference 9, 10 and the file finder section | G5.4; needs S2-G1 merged (tab change) |
| S2-G5 | 2 | `hbs_view_explorer` | `crates/hbs_view_explorer/src/*.rs`, `crates/hbs_view_explorer/tests/explorer/**` | none | `hbs_view_explorer.md`, `hbs_workspace.md` (project, navigator), `hbs_ui.md` 46.18, reference project panel section | G6.2 item 6; needs S2-G3 |
| S2-G6 | 2 | `hbs_view_settings` | `crates/hbs_view_settings/src/*.rs`, `crates/hbs_view_settings/tests/settings/**` | none | `hbs_view_settings.md`, `hbs_workspace.md` (settings), [ux 11], reference 3.2, 3.5 | G6.3 item 7; needs S2-G3 |
| S2-G7 | 2 (last) | `hbstudio`: assembly part 1 | `crates/hbstudio/src/*.rs`, `crates/hbstudio/tests/start/**`, `tests/finder/**` | none | `hbstudio.md`, `hbs_shell.md` 46.10 and section 48, the three view documents | G1.2 wave 2 (ACC-2.7 first half, ACC-2.11); needs S2-G2 to S2-G6. After its merge a GUI can be started (ADR 0024 D) |
| S2-G8 | 3 (first) | `hbs_workspace` part 2 | `crates/hbs_workspace/src/*.rs`, `crates/hbs_workspace/tests/registry/**`, `tests/analysis/**`, `tests/navigate/**` | the three views, `hbstudio` | `hbs_workspace.md`, `hbs_script.md`, `hbs_catalog.md`, `hbs_plan.md` (completion), design 5, 6.9, 6.10 | G1.2 "contract 27, part 2"; needs N wave 1 (`hbs_script`), N wave 2 (`hbs_catalog`, `hbs_bench`, `hbs_files`) and the completion function of N-5 merged |
| S2-G9 | 3 | `hbs_view_source` part 2 | `crates/hbs_view_source/src/*.rs`, `crates/hbs_view_source/tests/part2/**` | `hbstudio` | `hbs_view_source.md` part 2, `hbs_ui.md` section 28, design 5, 6.9, 6.10 | G1.2 wave 3 (ACC-2.7 second half); needs S2-G1 and S2-G8 |
| S2-G10 | 3 (last) | `hbstudio`: assembly part 2 (outline panel, four editor commands, joined scenario) | `crates/hbstudio/src/*.rs`, `crates/hbstudio/tests/scenario/**` | none | `hbstudio.md` | the joined run of G1.2 wave 3; no stub marker left in `hbstudio` |
| S2-G11 | 4 | `hbs_workspace` part 3 (plan, registry and bench layers) | `crates/hbs_workspace/src/*.rs`, `crates/hbs_workspace/tests/derived/**` | `hbs_view_source`, `hbstudio` | `hbs_workspace.md`, `hbs_plan.md` | G1.2 "contract 27, part 3"; needs N wave 3 (`hbs_plan`); the last stub marker of the crate removed |
| S2-GM | after S2-G2 | measurement example (not an acceptance by time) | `crates/hbs_view_source/examples/measure/**` (the `[[example]]` entry is written by S2-CGc) | none | `quality-rules.md` 1, [ux 4.6], [ux 4.7] | the example runs without a window under the build token, prints build, sample count, median, p95, p99, maximum for: one typed character, one frame of scrolling, in a 10 000-line document and in a document of `DOCUMENT_MAX_BYTES` (with one very long line variant); its windowless test only checks that it produces numbers. The report states that the test platform's text system is not the Windows one. The lead decides GD-15 and GD-21 from it (OD-G-25) |

S2-G3 and S2-G8 and S2-G11 share `crates/hbs_workspace/src/*.rs` and run in different waves; S2-G7 and S2-G10 likewise. Within wave 2, S2-G5 and S2-G6 touch different crates and can run together.

### G9.3 Order with two G worktrees

| Step | Worktree A | Worktree B | Condition |
|---|---|---|---|
| 1 | S2-CGa | S2-CGb row a | answers and reference sections on main; root-manifest lock held by one at a time |
| 2 | S2-G1 | S2-G3 | S2-CGa merged; S2-CGb row a merged |
| 3 | S2-CGb row b, then S2-CGc | S2-G4 (after S2-G1) | N-lane contracts 22, 23, 25, 26 merged |
| 4 | S2-G2 | S2-G5, then S2-G6 | S2-CGc merged; S2-G3 merged |
| 5 | S2-G7 | S2-GM, then S2-G8 | S2-G2, 4, 5, 6 merged; N waves 1 and 2 merged for S2-G8 |
| 6 | S2-G9 | - | S2-G1, S2-G8 merged |
| 7 | S2-G10 | S2-G11 | S2-G9 merged; N wave 3 merged for S2-G11 |

The table moves `hbs_view_source` part 1 behind its contract package S2-CGc, which waits for the N-lane contracts through S2-CGb row b. If the lead wants wave 1 earlier, S2-CGc can scaffold `hbs_view_source` part 1 on S2-CGb row a alone (part 1 needs only `Documents`), and add part 2's surface in a later row. Each merge is followed by the full gate; the last G merge of the stage leaves no stub marker in the seven crates and the gallery.

## G10. Open decisions

"Blocks" names the unit that cannot write its skeleton, fixture or document without an answer; "can build" = a constant, string or table row that a small contract change can replace.

| # | Question | Options and impact | Recommendation | Blocks |
|---|---|---|---|---|
| OD-G-1 | Design 12's stage-2 table has no package that implements contract 27 in `hbs_workspace` and none for the `hbs_ui` share of contract 28, though `interfaces.md` 3.3 lists both crates | (a) add S2-G1, S2-G3, S2-G8, S2-G11 (and S2-G10) to the table as in G9.2: wave 3 gets an inner order (workspace part 2 before source view part 2), G gets a wave-4 package; (b) put the work into the view packages: breaks "one crate directory per package" and the kit boundary (`interfaces.md` 4.3) | (a). Design 12 change by the lead with an ADR line | the cut (G9) |
| OD-G-2 | No contract number covers the shell's stage-2 additions and the three new crates | (a) two new numbers, 48 (`hbs_shell` stage 2) and 49 (first runnable app), as ADR 0024 E did with 43 to 47; (b) fold the shell into 28 and the crates into 27: one document then describes unrelated crates | (a); the lead assigns the numbers (other parts may ask for numbers too) | S2-CGa row 2, S2-CGc |
| OD-G-3 | Where completion candidates are computed (design 5 names the source, no crate) | (a) a pure function in `hbs_plan` (contract 25): the binder already knows missing arguments, dimensions and `$dut` types; no duplicate logic; cost: G wave 3 waits for that function, so contract 25 should scope it as its own module that can merge with or right after N wave 2; (b) a module of `hbs_workspace`: no cross-lane wait, but language logic in a model crate and a second place that reads argument schemas; (c) in the view: breaks PF-1 and G-8 | (a), with (b) as the fallback if contract 25 refuses | S2-CGb row b, S2-G8 |
| OD-G-4 | The six token colours ([ux 4] says six, [ux 10] leaves them open) | (a) keyword, name (role, argument name, handle), command (`role.command`, group name), literal (numbers with unit, enum words, booleans), text (titles, quoted text, paths), comment; everything else in `editor.foreground`; colours from the One syntax values (keyword, variable, function, number, string, comment); TOML: table header → keyword, key → name, values → literal or text; (b) another six | (a) [ours]. Needs six theme tokens in `ux.md` 9 and the reference (G11) | S2-CGa row 1, the `ux.md` 9 rows |
| OD-G-5 | What is drawn between an edit and the next analysis | (a) keep decorations shifted by the edit, marks drawn muted and recorded stale; (b) drop all at once (as find matches): the text flickers to one colour on every key; (c) keep and draw as current: shows a stale diagnostic as current (breaks I3) | (a). Token colour is presentation and claims nothing; a mark is a claim, so it is marked stale | S2-CGa row 1 |
| OD-G-6 | How an inline diagnostic is shown, and the keys for next/previous diagnostic and quick fix. The reference has no section | (a) underline plus the message of the mark under the caret in a strip of the widget (keyboard-reachable, icon and words); keys from the reference section once written; (b) message at the end of the row; (c) hover popover only: pointer-only, fails UI-10 | (a) [ours] until the reference section exists; on the checklist | S2-CGa row 1 (keys: can build) |
| OD-G-7 | Where the outline is (design 10: "outline 패널"; contract 28 puts it in `hbs_view_source`) | (a) a panel `개요` in the left region, exported by `hbs_view_source` as a second view (one crate, two views: a stated exception to "패널 하나에 뷰 크레이트 하나", forced by the contract list); (b) a finder overlay over the outline rows (Zed also has such a picker); (c) both | (a); (b) can be added later through `open_finder` at no contract cost | S2-CGc, [ux 1] list |
| OD-G-8 | What triggers completion and which keys accept | (a) triggers: name characters, `.`, `=`, `$`, and the explicit key; accept and menu keys from the reference section; (b) explicit key only | (a) [ours]; the key rows wait for the reference section | S2-CGa row 1 (can build) |
| OD-G-9 | Does a line move keep the `LineId`s of the moved lines (`S1-C\decisions.md` 6 item 4 deferred this to contract 28 as a widening of 13) | (a) contract 13 gains an id-keeping move and `Documents` passes it on; the source view sends `MoveLines` requests through it; I2 then holds for moves, and stage-3 selection and stage-5 breakpoints follow a moved line; (b) no: moved lines get new ids; simpler, but a selected or broken-on line is lost by `alt-up` | (a); the unit that writes it is in the N-lane contract package (hbs_text), requested here | S2-CGb row a (surface), S2-G2 |
| OD-G-10 | Line break for a text without any (GD-7, [ux 10]) | (a) LF; (b) CRLF (what Zed uses on Windows, [Z 8.11]) | (a) [ours]: the format's examples and tools write LF and git does not convert; on the checklist | S2-CGc (a constant) |
| OD-G-11 | Indent width for TOML files | (a) 2, as the tools' width for `.hbt` (6.2); (b) 4 | (a) [ours] | can build |
| OD-G-12 | New document and "save as" ([ux 2.1.1] puts file open and new document in the stage-2 assembly; save as was left to this contract) | (a) untitled documents and save as: `DocumentSnapshot.path` becomes optional (breaks the stage-1 surface and its fixtures), needs a path dialog at save; (b) a new document is created with its path chosen first (`Documents::create`), dirty until first saved; save as is not taken and is a written difference; (c) neither in stage 2 ([ux 2.1.1] amended) | (b): no acceptance needs more, the surface of 45 stays | S2-CGb row a |
| OD-G-13 | Saving over a file changed on disk (GD-14 left reload and overwrite here) | (a) a three-answer question `다시 읽기` / `덮어쓰기` / `취소`; reload is one undoable history step; (b) reload clears history: the user's edits are gone for good; (c) keep refusing only | (a) | S2-CGb row a, S2-CGc (`hbstudio` strings) |
| OD-G-14 | Second cause of a failed save [CG 11.1] | (a) `SaveError::Io` carries `leftover`; (b) keep the stage-1 shape | (a): a hidden leftover file is a swallowed error (ER-4) | S2-CGb row a |
| OD-G-15 | `notify` and `cx.observe` on model entities [CG 11.3] | (a) events only, in every service; (b) events and `notify` | (a): one way to learn of a change, and the event says which thing changed | S2-CGb |
| OD-G-16 | Settings file format and names | (a) TOML `settings.toml`, edited by range patches of `hbs_files` (comments and unknown keys keep their bytes; duplicate keys already refused), UI state as JSON `ui-state.json`; (b) JSON for both (Zed's format): no comments, rewriting moves bytes, needs a duplicate-key-refusing reader in this layer | (a). To verify in S2-CGb: the stage-1 `hbs_files` tree gives value ranges; if not, the settings write waits for contract 23 | S2-CGb row a |
| OD-G-17 | Where the settings screen lives | (a) a second window (reading R-1 of [ux 11] and reference 3.2); (b) a tab in the center strip: `escape` as a close key then conflicts with tab rules | (a), if G8 check 3 holds | S2-CGc |
| OD-G-18 | Saving the layout with the open tabs (GD-18) | (a) `LayoutState` stays version 1; the shell gains a text form; open paths and recent folders live in the workspace's UI state; a rejected UI-state file is kept aside under another name; (b) `LayoutState` version 2 with tab ids: the shell would persist the registrant's ids and a saved state could name tabs the next start cannot open | (a) | S2-CGa row 2, S2-CGb row a |
| OD-G-19 | Start behaviour | (a) reopen the last folder and its tabs (never unsaved text); (b) start empty with a recent list only | (a): [ux 1] lists open tabs as auto-saved UI state | S2-CGc |
| OD-G-20 | How a folder and a new file path are chosen | (a) the system path dialog (gpui); not driven by tests; it takes the window's keys while open, which is harmless before stage 4 and must be revisited by the stage-4 contract (a connected real bench, [ux 2.2]); (b) an in-app path picker now: no system dialog ever, at the cost of a new screen | (a) for stages 2 and 3, with the stage-4 note | S2-CGc |
| OD-G-21 | The confirmation when a window with dirty tabs closes (GD-20) | (a) one question listing the titles, answers `모두 저장` / `저장 안 함` / `취소`, flow of G5.3 item 6; (b) one question per tab | (a) | S2-CGa row 2 |
| OD-G-22 | Ranking in the file finder (no reference section yet) | (a) rule of G5.3 item 2 (file name first, then relative path); (b) match on the whole relative path only | (a) [ours]; on the checklist | S2-CGa row 2 (can build) |
| OD-G-23 | Explorer rules without a reference section: what is listed, what a press opens, file operations, refresh | (a) as G3.3 items 6 to 8 and G6.2: dot folders, `target` and `runs` not listed; kit tree activation; tests as children; no file operations; manual refresh; (b) list everything; (c) file operations now | (a) [ours]; each line a written difference in [ux 2.1] | S2-CGb row a, S2-CGc |
| OD-G-24 | Where the status item views live and what they show | (a) in `hbstudio`, kit parts only (G6.4 item 7), plus a message item; (b) the shell draws the document state from `set_tab_dirty` and a new `set_tab_saving` (contradicts `hbs_shell.md` 46.10 "셸은 그 항목을 만들지 않는다"); (c) a view crate | (a). Icons from the kit's present set; if none fits, the package reports and the lead orders the asset | S2-CGc |
| OD-G-25 | How the stage-2 measurement runs (GD-15, GD-21) | (a) a windowless example run by the lead (CPU-side time, test platform text system, labelled as such) and, optionally, the same example with a real window run by the owner; (b) owner-run only | (a) | S2-GM |
| OD-G-26 | App menu content ([ux 10]) | (a) a flat list of the five working entries; groups when there are more; (b) the four groups now | (a) | S2-CGc (can build) |
| OD-G-27 | Keys added to the shell's fixed keymap | (a) `ctrl-p` and `ctrl-,` (both already in [ux 7.1]); everything else of [Z 9.9] not taken (G5.3 item 12); (b) also `ctrl-n`, `ctrl-o`, `ctrl-shift-w`, `ctrl-q` | (a) | S2-CGa row 2, the `ux.md` 2.1.1 differences |
| OD-G-28 | Hard links as one document, and keeping attributes on save (GD-14 d) | (a) not in stage 2 (no user file needs it yet); they stay open and named in `hbs_workspace.md`; (b) now, with Win32 calls | (a) | nothing |
| OD-G-29 | Read-only mode of the editor (46.15) | (a) not in stage 2; the stage that first needs it (run in progress, armed DUT profile) widens the kit; (b) now, without a consumer | (a) | nothing |
| OD-G-30 | The explorer's test index: saved bytes or the open buffer | (a) saved bytes, rebuilt on save and rescan (matches I9: what would run); (b) the buffer when the file is open | (a) | S2-CGb row a |

## G11. Follow-ups for the lead

Documents the contract authors do not edit, in the order they are needed.

1. **Zed reference (document package before S2-CGa, like S1-Z1).** New sections, from behaviour and public documents only: (i) completion: menu, aside documentation, what triggers it, accept and dismiss keys, the "Windows 기본 키" table; (ii) diagnostics in the editor: underline, inline text, popover, next/previous and code-action keys; (iii) outline: panel and picker, default dock; (iv) project panel tree: what a press, double press, `enter` and `space` do, what is hidden by default, file operations and their keys; (v) file finder: matching, order with an empty query, keys; (vi) what the documents say on restoring a session and on system versus in-app path prompts. Items (iv) and (v) are due before wave 2 ([ux 12] last list). Every "확인하지 못함" stays one.
2. **`ux.md`** (package after the answers): 7.1 (nothing new if OD-G-27 a; the note that `ctrl-p` and `ctrl-,` are now shell keys); 9 (six syntax tokens, OD-G-4); 2.1 and 2.1.1 (differences of OD-G-12, 20, 21, 23, 27; window close; restore); 2.1.2 (finder rules); 4 and 4.1 (completion, diagnostics, outline rules as [출발점]; stale marks); 10 (close the rows: token colours, default line break, window-close confirmation, open tabs, status item place, menu); 11 (second window, broken-file button); 1 (the panels `개요` and the two status items); 3 (no new state word is needed: `낡음`, `쓸 수 없음(이유)`, `저장 안 됨`, `저장 중` are all in the vocabulary).
3. **Design 12**: the stage-2 table gains the packages of OD-G-1; the sentence on reference sections moves project panel and file finder before stage 2 wave 2 (as [ux 12] already says) and adds diagnostics and outline. **Design 10**: the same timing sentence. An ADR (stage-2 screen decisions) records the answers.
4. **`interfaces.md`**: numbers and rows for OD-G-2; 4.3 and 4.4 gain the stage-2 guarantees after the merges (keymap twelve rows; finder; window close).
5. **Dependency ledger**: the new users of G8.
6. **Cross-lane requests** N-1 to N-6 (G1.3) to the N-lane contract plan; OD-G-9 needs a unit in the N-lane contract package.
7. **Owner's screen checklist 1** (end of stage 2) gains: completion menu place and help text; marks and the message strip; stale look; the six colours in both themes; outline; explorer rows, tag filter, truncated and unreadable rows; file finder order; window-close question; changed-on-disk question; settings window (controls, banner); the system path dialog; session restore; status items; the items already listed in [ux 12].
8. **Needs the owner:** nothing blocks. O1 to O9 are untouched by this part (O7 Korean UI is assumed for every string above). The Hangul font decision stays after checklist 1 (a bundled font's licence may fall outside the allowed list: owner). The owner starts the app; agents do not.

## G12. Ledger of deferred stage-1 items

| Item (source) | Lands in |
|---|---|
| Registrant duties of the assembly (`S1-CG\plan.md` 7.2, `hbs_shell.md` 46.10) | 49, G6.4 |
| Default line break (GD-7) | 28, OD-G-10 |
| Closing the window with dirty tabs (GD-20) | 48, OD-G-21 |
| Layout with open tabs (GD-18) | 27 and 48, OD-G-18 |
| Measurement at `DOCUMENT_MAX_BYTES`, long-line limit (GD-15, GD-21) | S2-GM, OD-G-25; the limits stay as they are until the lead decides from the numbers |
| Status item for the active document (GD-19, ADR 0025 B7) | 49, G6.4 item 7 |
| Press on the active tab does not focus its view [CG 12.1] | 28 kit share and 48, G4.2, G5.3 item 9 |
| Palette `Rejected` and `RenderFailed` have no visible place [CG 12.3] | 48 `ShellNotice`, 49 message item |
| Second cause of a failed save [CG 11.1] | 27, OD-G-14 |
| `notify` and `observe` [CG 11.3] | 27, OD-G-15 |
| Caret after undo, selection with history (GD-12) | 27, G3.3 item 22: not changed |
| Reload and overwrite (GD-14) | 27, OD-G-13 |
| Attributes on save (GD-14 d), hard links (`hbs_workspace.md` 6) | still open, OD-G-28 |
| What a press opens in tree and picker (GD-22) | 49 explorer and 48 finder, OD-G-22, OD-G-23 |
| Decorations, completion place, outline (`hbs_ui.md` 46.15) | 28 |
| Read-only mode (46.15) | still open, OD-G-29 |
| Triple press, dragging a selection (46.15) | no contract; unchanged |
| Line move that keeps ids (`S1-C\decisions.md` 6 item 4) | 28 with a widening of 13, OD-G-9 |
| Derived script, plan, checks; registry supply; selection; workspace state; settings; folder scan (`hbs_workspace.md` 6) | 27, G3 |
| New document, save as (`hbs_workspace.md` 6, `hbs_shell.md` 46.13) | 27 and 49, OD-G-12 |
| User-visible error texts (`hbs_workspace.md` 6) | 49: the assembly's message strings; the model keeps giving values without `Display` |
| File open, file finder, restore of tabs, the Zed keys not taken (`hbs_shell.md` 46.13) | 48 and 49, OD-G-19, OD-G-27 |
| Stage-1 limits of the shell (46.13 last item) | G5.3 item 13 |
| [출발점] rules accepted in stage 1 (GD-9, 16, 17, 24, 25) and S1-G1b item 10 | owner's screen checklist 1, G11 item 7 |
| Six token colours, status item place, menu, icons of state labels ([ux 10]) | OD-G-4, G6.4 item 7, OD-G-26; icons: the first package that draws a label picks from the kit set and reports (OD-G-24) |
| Font (Hangul glyphs, control pictures) ([ux 10]) | after checklist 1; owner if a licence outside the list is needed |
