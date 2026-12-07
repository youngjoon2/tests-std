//! The workspace service (contracts 45 and 27).
//!
//! The description document is `docs/interfaces/hbs_workspace.md`. The entity [`Documents`]
//! opens document files, keeps each one in an `hbs_text::TextBuffer`, edits, undoes, redoes,
//! saves and closes them, hands out immutable snapshots and reports every change as an event.
//! Contract 27 adds the open folder and its scan ([`Project`]), the workspace state
//! ([`WorkspaceContext`]), the shared selection ([`Navigator`]), the app settings
//! ([`Settings`]) and the UI state kept between starts ([`UiStateStore`]). File IO runs on the
//! gpui background executor with `std::fs`; state changes happen on the foreground only.
//!
//! Contract 27 row a2 adds the file kinds, the test index and the unsaved entries of a project
//! snapshot, the settings writes, the id-keeping line move, the line-length limit of opening,
//! the excerpt of a broken settings file and the second causes of the UI state store
//! (`hbs_workspace.md` 27.14 onward). Package S2-G3b wrote their bodies and, as its contract
//! change, the places of the app passed on from `hbs_files` ([`app_places`]), the making of an
//! app folder by its writer and the second cause of a settings write (27.27).
//!
//! Contract 27 row b adds the registry supply ([`Registries`]) and the analysis of open
//! documents ([`Analysis`]): tokens, outline, findings by check layer with their fixes, the
//! completion of contract 25, and the derived plan, each keyed by what it was made from, with
//! the pure function [`freshness`] (`hbs_workspace.md` 27.28 onward). Package S2-G8 wrote the
//! registry supply and, of the analysis, the text layer, the key, the schedule, the fixes and
//! the completion without a profile (27.39); package S2-G11 the registry and bench layers, the
//! derived plan, the files read beside a document, the packs a document uses and the completion
//! with the context's profile (27.40).

mod analysis;
mod bench_document;
mod bench_pins;
mod draft;
pub use bench_pins::{
    BenchFilesError, SavedBenchFiles, saved_bench_declaration, saved_bench_devices,
    saved_bench_files, saved_bench_roles,
};
mod bench_local;
pub use bench_local::{LocalKey, LocalLayerState, LocalRow, LocalSection};
pub use hbs_bench::AddressProblem;
pub use hbs_bench::local::{DeviceLayers as BenchDeviceLayers, LayeredBench};
pub use hbs_bench::{
    Bench as BenchDeclaration, Device as DeclaredDevice, DutProfile as BenchRolesProfile,
};
pub use hbs_files::bench_layers::BenchLayerError;
mod example;
pub use example::{ExampleProject, create_welcome_example};
mod made;
mod new_project;
pub use new_project::{
    CreatedProject, NEW_PROJECT_EDITORCONFIG, NEW_PROJECT_GITIGNORE, NEW_PROJECT_TEST_FILE,
    NEW_PROJECT_TEST_TITLE, NewProject, NewProjectFiles, NewProjectLimit, NewProjectRole,
    NewProjectType, create_new_project, new_project_place, new_project_types,
};
mod dut_document;
pub use dut_document::DutDocumentReader;
mod bench_setup;
mod setup_write;
pub use bench_setup::{
    AdditionTexts, BenchAddition, BenchSetup, ExistingBench, SetupDevice, SetupDiffLine, SetupFile,
    SetupFileChange, SetupFileKind, SetupLimits, SetupPlan, SetupRail, SetupRole, SetupTexts,
    device_there, existing_bench, gitignore_lists_local_layer, line_diff, read_addition_texts,
    role_wired,
};
pub use setup_write::{SetupWrite, SetupWriteEvent};
mod templates;
pub use templates::{
    ShippedTemplate, TEMPLATE_FOLDERS_MAX, TemplateDriver, TemplateShelf, read_templates,
};
mod beside;
pub use bench_document::{
    BenchDriverFields, BenchField, BenchFieldState, BenchForm, pack_state_text,
};
mod breakpoints;
mod change;
mod completion;
// Go to declaration (package UXR-NAV, 27.50).
mod declaration;
// The project search (package UXR-NAV, 27.51).
mod context;
mod derived;
mod disk;
mod display_words;
pub mod document_words;
mod documents;
mod search;
pub use breakpoints::{
    BreakpointBasis, BreakpointChange, BreakpointError, BreakpointRow, BreakpointTarget,
    CapturedBreakpoints, KeptBreakpoint, KeptBreakpointsChanged, KeptFile, LiveLineChanged,
    MarkedSource, RunBreakpoints, SourceBreakpoints, live_source_row, resolve_source_breakpoints,
};
pub use hbs_debug::{Breakpoint, Breakpoints, NotSettable};
pub use hbs_plan::Selection as DebugSelection;
mod errors;
mod folders;
mod form;
mod ids;
mod index;
pub use index::ProjectProfile;
mod keymap;
pub use keymap::{
    Keymap, KeymapBytesError, KeymapEdit, KeymapEvent, KeymapFile, KeymapSnapshot,
    KeymapWriteError, RowId, edited_rows, keymap_from_bytes, row_action,
};
mod navigator;
mod project;
mod project_check;
mod registry;
mod run_inputs;
mod run_texts;
pub use run_texts::{RunTextSources, RunTexts};
mod scan;
pub mod scenario_file;
mod suite;
pub use suite::{
    ProjectSuite, SuiteEntryFacts, SuiteFacts, SuiteRead, SuiteScopeRead, read_suite, suite_facts,
    suite_run_digest,
};
mod schedule;
mod settings;
mod snapshot;
mod span;
mod text_layer;
mod ui_state;
mod version;

#[cfg(feature = "fixtures")]
pub mod fixtures;

/// Script token classes carried by the workspace analysis snapshot.
pub use hbs_script::TokenClass as ScriptTokenClass;

pub use analysis::{
    ANALYSES_RUNNING_MAX, Analysis, AnalysisError, AnalysisEvent, AnalysisInput, AnalysisKey,
    CHECK_LAYERS, CheckLayer, DocumentAnalysis, Finding, FixState, Freshness, LayerReason,
    LayerState, Now, OutlineEntry, OutlineKind, PackNote, ProcedureProblem, ProfileProblem,
    ProjectFileFault, ReviewContext, ReviewIssue, SourceToken, TokenClass, TomlTokenClass,
    freshness, layer_reason_text_in, layer_reason_with_cause_in, layer_reason_with_paths,
};
pub use change::{ChangeCause, ChangeSpan, DocumentChange, EditMerge};
pub use completion::{CompletionItem, CompletionList, CompletionRequest, ItemPack};
pub use context::{
    ContextEvent, ContextSnapshot, NotRestored, PROJECT_CHOICES_MAX, ProjectChoices,
    RememberedFile, RestoreCheck, RestoreFault, RestoreRequest, Restored, Target, WorkspaceContext,
};
pub use declaration::{
    Declaration, DeclarationAnswer, DeclarationPlace, DeclarationRequest, DeclaredCandidate,
    PlaceMissing,
};
/// The finding of a profile document whose chain cannot be resolved (FX-UI3).
pub use derived::PROFILE_CHAIN_UNRESOLVED;
pub use display_words::{
    edit_failure_text_in, plan_skip_text_in, structural_edit_text_in, value_text_in,
};
pub use documents::{DOCUMENT_MAX_BYTES, DiskComparison, Documents, LINE_MAX_BYTES};
/// The CSV draft of a test document in the app (ADR 0056, package CSVD-G).
pub use draft::{
    ReconvertAnswer, ReconvertRefusal, Reconverted, UnconvertedLine, draft_label,
    reason_label as unconverted_reason_label, reconvert_refusal_text,
};
pub use errors::{
    CloseError, CreateError, CreateFailure, EditFailure, IoFailure, Leftover, OpenError,
    ReloadError, SaveError, SaveStep,
};
pub use folders::{AppFolders, AppPlaces, FolderError, app_places};
pub use form::author::{
    AuthorChoice, AuthorField, AuthorIssue, AuthorLimit, AuthorOp, AuthorSource, AuthorValue,
};
pub use form::{DerivedState, FormAnswer, FormHelp, FormRequest};
/// Values of `hbs_files` that this crate's surface carries, passed on so that a view can name
/// them (a view does not depend on `hbs_files`, `layers.json`): the kind of a project file
/// (`ProjectSnapshot::kind`), the excerpt of a broken settings file (`BrokenFile::excerpt`)
/// and the refusal of a range patch (`WriteRefusal::Patch`), contract 27 row a2; the known
/// folder a failed call asked for (`FolderError::Unavailable`), package S2-G3b. Contract 27 row
/// b: the parser's refusal of a TOML document (`DocumentAnalysis::not_toml`,
/// `ProjectFileProblem::NotToml`), why a profile chain or the project could not be read
/// (`ProfileProblem::Chain` with its `InputError`, `ProjectFileState::SearchFailed`), and the
/// one excerpt rule, so
/// that a view can show the excerpt of a finding of `FileFindings` (`hbs_files.md` 16).
/// Package S2-G11: why a procedure file could not be used (`ProcedureProblem::Input` with its
/// `InputError`, the `Excerpt` of `ProcedureProblem::NotText`). Package FU-LANG: the exceeded
/// input limit of the project file (`ProjectFileProblem::Limit`). Package FU-LIM: that of a file
/// of a profile chain or of a procedure file (`InputError::Limit`).
pub use hbs_files::{
    ChainError, Excerpt, FileKind, FindProjectError, InputError, InputLimitExceeded, KnownFolder,
    PatchError, TomlError, excerpt, kind_of,
};
/// A file selected and checked for an operation, held at its final name (contract 59, 4.4), and
/// why a path was not held (judgment J85); the path of a place below the open project (contract
/// 59, 7; judgment J84), for the words of an AI operation and of a view that says them.
pub use hbs_files::{HeldPath, HeldPathError, relative_in};
/// The profile chain as the engine and the run settings read it (the leaf, then each file its
/// root `extends` names), passed on so that the assembly lists a profile's parents as the chain
/// read gives them (package AIC-F fix round 1, G2: `list_profiles`' `extends`).
pub use hbs_files::{ProfileChain, read_profile_chain};
pub use hbs_machine_store::read::{ChannelKey, StoreError, StoreRoot, energize_channels};
pub use hbs_plan::NameKind;
/// Why a completion list has no candidates (`CompletionList::problem`), so that a view can say
/// it (`reach_error_text_in`).
pub use hbs_plan::ReachError;
/// The words of a plan interval, made in one place (package FU3-KIT K1), for a view that does
/// not reach `hbs_plan` (the run view).
pub use hbs_plan::words as plan_words;
/// Values of `hbs_plan` that this crate's surface carries, passed on so that a view can name
/// them (contract 27 row b): the kind of a completion candidate and the one bound of a
/// completion list, which is contract 25's (no second bound here).
pub use hbs_plan::{COMPLETION_ITEMS_MAX, CandidateKind};
pub use hbs_script::UnconvertedReason;
pub use search::{
    LiteralMatches, ProjectSearch, SEARCH_FILES_MAX, SEARCH_LINES_MAX, SearchEvent, SearchFile,
    SearchLine, SearchPhase, SearchQuery, SearchRefusal, SearchReport, SearchSnapshot, SearchText,
    SkipReason, SkippedFile, literal_matches,
};

/// The words of `error` in `lang` (FR-UXA-28): which group two supplied command files declare.
pub fn reach_error_text_in(error: &ReachError, lang: Language) -> String {
    match error {
        ReachError::OfferedTwice { id } => hbs_schema::human_format!(
            lang,
            "Two command files declare {}",
            "명령 파일 두 개가 선언한 이름: {}",
            id.name.as_str()
        ),
    }
}
/// Why a document was not put into the standard form (`standard_form`).
pub use hbs_script::FormatRefusal;
pub use ids::{CreateRequest, DocumentId, OpenRequest};

/// The patches that put `text` into the standard form of design 6.3, what `hbs fmt` writes
/// (`hbs_script::format` over the parse of `text`); a document with a syntax or structure
/// error is refused whole. The editor's `문서 정리` applies them as one step (FR-GAP-11).
/// Blocking: the caller runs it on its background executor.
pub fn standard_form(text: &hbs_text::TextDocument) -> Result<Vec<hbs_text::Patch>, FormatRefusal> {
    hbs_script::format(text, &hbs_script::parse(text))
}

/// The title of the test a new test file starts with, in each language (package FX-AUTH,
/// FR-UXA-58): `New test`, `새 테스트`. A placeholder the user replaces; no value of the bench.
pub const NEW_TEST_TITLE: (&str, &str) = ("New test", "새 테스트");

/// The text a new test file starts with (package FX-AUTH, FR-UXA-58; `hbs_workspace.md`
/// 27.3.1): the smallest test of design 6.2, one `test` line with the title
/// [`NEW_TEST_TITLE`] in `language` and a line feed, and nothing else: no role, no device, no
/// value is guessed. It is in the standard form ([`standard_form`] makes no patch) and the
/// static check finds nothing in it.
pub fn new_test_skeleton(language: Language) -> hbs_text::TextDocument {
    let title = language.label(NEW_TEST_TITLE.0, NEW_TEST_TITLE.1);
    let text = format!("test {title}\n");
    match hbs_text::TextDocument::parse(text.as_bytes()) {
        Ok(document) => document,
        Err(error) => unreachable!("one short line of UTF-8 is a text: {error:?}"),
    }
}
pub use navigator::{
    NavLineEvent, NavRequest, NavRequestId, NavTarget, Navigator, NavigatorEvent,
    SelectionSnapshot, ViewTag,
};
pub use project::{
    EntryIssue, EntryKind, FileIndex, FileListItem, Project, ProjectEntry, ProjectError,
    ProjectEvent, ProjectSnapshot, ProjectState, ScanLimits, ScanState, SnapshotError, Tags,
    TestEntry, TestKey,
};
pub use project_check::{
    CheckedFile, CheckedText, FileCheck, LeftOut, NotOnItsOwn, PROJECT_CHECK_FILES_MAX,
    ProjectCheck, ProjectCheckEvent, ProjectCheckKey, ProjectCheckPhase, ProjectCheckRefusal,
    ProjectCheckReport, ProjectCheckSnapshot,
};
pub use registry::{
    FileFindings, PackGroupFile, PackPlaceInputs, ProjectFileProblem, ProjectFileState, Registries,
    RegistryEvent, RegistryReady, RegistryState,
};
pub use run_inputs::{
    InputCause, InputProblem, RunInputs, RunInputsReason, RunInputsState, run_folder,
};
pub use settings::{
    BrokenFile, ButtonDepthSetting, CONTENT_FONT_DEFAULT, FONT_PX_MAX, FONT_PX_MIN, FontZoom,
    Language, PathReason, PathUse, SETTING_KEYS, SETTINGS_FILE, SETTINGS_MAX_BYTES, SettingFault,
    SettingKey, SettingState, SettingValue, Settings, SettingsError, SettingsEvent, SettingsFile,
    SettingsSnapshot, SettingsWriteFailure, Stored, THEME_MODE_DEFAULT, THEME_MODE_WORDS,
    ThemeModeSetting, UI_FONT_DEFAULT, UnknownSetting, WriteRefusal,
};
pub use snapshot::{DocumentEvent, DocumentSnapshot};
pub use ui_state::{
    AgentChoices, BREAKPOINT_FOLDERS_MAX, BREAKPOINT_TEXT_MAX, COLUMN_WIDTH_MAX, ColumnWidths,
    ConversationChoices, DocumentPlace, EXPANDED_ROWS_MAX, EXPANSION_FOLDERS_MAX,
    FOLDER_BREAKPOINTS_MAX, FileBreakpoints, FolderBreakpoints, RECENT_FOLDERS_MAX,
    SESSION_TABS_MAX, SessionState, TreeExpansion, UI_STATE_FILE, UI_STATE_MAX_BYTES,
    UI_STATE_VERSION, UiState, UiStateEvent, UiStateFault, UiStateLoad, UiStateSaveFailure,
    UiStateStore, UiStateTextError, UiStateWriteFailure, ui_state_from_text, ui_state_to_text,
};
pub use version::{DiskVersion, SaveMode};

mod unresolved_lines;
pub use unresolved_lines::unresolved_plan_lines;
