//! Hand-made fixtures of contracts 45 (plan S1-CG 4.1) and 27 (plan S2-CG 4.5), behind the
//! feature `fixtures`. No product path calls them.
//!
//! - Byte documents: the bytes of document files, written as literals in this code. No file
//!   with special bytes is in the repository; tests write these bytes into scratch folders
//!   (TS-3, TS-8).
//! - Edit cases: one edit of a byte document each, with the bytes and spans after the edit and
//!   after undo written by hand.
//! - A snapshot of an LF-only text that no service holds, for tests of views without a file.
//! - Relative file names with Hangul and spaces (WU-4).
//! - Contract 27 row a: a small invented project and the snapshot its scan gives
//!   (`project.rs`), settings texts with the snapshot each read gives (`settings.rs`). Other
//!   crates read them (S2-CG plan G-15).
//! - Contract 27 row a2: the settings writes with the bytes after each, and the excerpts of the
//!   two broken settings texts (`settings_write.rs`). The workspace tests and the settings
//!   view read them.
//! - Contract 27 row b: hand-built analyses of one small test in the variants a view draws
//!   (`analysis.rs`). The workspace tests and the source view read them.

mod analysis;
mod cases;
mod documents;
mod project;
pub mod projection;
mod settings;
mod settings_write;
mod snapshot;

pub use analysis::{ANALYSIS_TEXT, AnalysisExample, analysis_example};
pub use cases::{EditCase, edit_cases};
pub use documents::{
    DOC_CRLF_BOM, DOC_LF, DOC_MIXED_NO_FINAL_NEWLINE, DOC_ODDITIES, FILE_NAMES, NOT_UTF8,
    NOT_UTF8_ERROR, OVER_LIMIT_ERROR, doc_at_limit, doc_over_limit,
};
pub use project::{PROJECT_EMPTY_FOLDERS, PROJECT_FILES, PROJECT_ROOT, snapshot_small};
pub use settings::{
    SETTINGS_ALL_KEYS, SETTINGS_COMMENTS_UNKNOWN, SETTINGS_DUPLICATE_KEY,
    SETTINGS_FONT_OUT_OF_RANGE, SETTINGS_INVALID_MODE, SETTINGS_SYNTAX_ERROR, SETTINGS_WRONG_TYPES,
    SettingsCase, settings_cases, snapshot_not_read,
};
pub use settings_write::{BrokenCase, SetCase, SetChange, broken_cases, set_cases};
pub use snapshot::snapshot_lf;

pub fn hold_registry(_registries: &mut crate::Registries) -> Result<(), crate::AnalysisError> {
    Err(crate::AnalysisError::NotInThisStage)
}
pub fn release_registry(
    _registries: &mut crate::Registries,
    _cx: &mut gpui::Context<crate::Registries>,
) -> Result<(), crate::AnalysisError> {
    Err(crate::AnalysisError::NotInThisStage)
}

/// Installation and project inputs of the assembled application scenario.
pub use hbs_files::fixtures::{example_project, product_place};
