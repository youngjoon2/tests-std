//! The names of the temporary files this crate's writers make beside their target: a document
//! save (`Documents`), a settings write (`Settings`) and a UI-state write (`UiStateStore`)
//! (`hbs_workspace.md` 27.42 item 1; package S2-RF-G).
//!
//! The three writers can write into one folder in one run (the settings file opened as a
//! document is saved beside the settings writes), and each makes its temporary file
//! exclusively. So the number in the name is counted in one place for the application: two
//! writes of one process never make the same name, whichever writer makes them, and a
//! temporary file a failed write left behind is never the name of a later write of the run.

use std::path::{Path, PathBuf};

use gpui::{App, Global};

/// The number of the last temporary file name given in this application; 0 before the first.
#[derive(Default)]
struct TemporaryNames {
    last: u64,
}

impl Global for TemporaryNames {}

/// The temporary file of a new write of `target`: beside it, `.hbs-save-<process>-<n>.tmp`
/// (ER-7), `n` the next number of the application, counted from 1 over every writer of this
/// crate.
pub(crate) fn temporary_beside(target: &Path, cx: &mut App) -> PathBuf {
    let names = cx.default_global::<TemporaryNames>();
    names.last += 1;
    target.with_file_name(format!(
        ".hbs-save-{}-{}.tmp",
        std::process::id(),
        names.last
    ))
}
