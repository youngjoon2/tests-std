//! The explorer (contract 49; S2-CG plan 7.2, decisions 8 and 10; `hbs_view_explorer.md`):
//! the folder the user opened as a tree, with the tests of each test file and a filter by
//! their tags. A view crate (plan G-8): it registers nothing and names no shell item and no
//! other view. It draws the snapshot of `hbs_workspace::Project` and asks
//! `hbs_workspace::Navigator` to go to a file or a test; it opens nothing itself.
//!
//! - `strings`: the fixed strings, and the notes of rows whose content is not known.
//! - `rows`: the rows the tree shows, the expansion set, the tag filter and `visible_rows`.
//! - `source`: the kit tree's row source over one finished batch of rows (`hbs_ui.md` 46.18).
//! - `view`: the view entity, its services, its events and its frame record.
//!
//! Package S2-CGc1 (contract row c1) wrote the surface; package S2-G5 wrote the bodies of
//! `visible_rows` and the view and removed the stage stub (`hbs_view_explorer.md` 49.9, 49.14).

mod rows;
mod source;
mod strings;
mod view;

pub use rows::{
    ExpandedSet, ExplorerRow, ExplorerRowKind, Section, TagFilter, script_rows, visible_rows,
};
pub use source::ExplorerSource;
pub use strings::{
    EXPLORER_FILTER_PLACEHOLDER, EXPLORER_LINK, EXPLORER_NO_FOLDER, EXPLORER_NO_ROWS,
    EXPLORER_NOT_ABSOLUTE, EXPLORER_NOT_UTF8, EXPLORER_NOTE_SEPARATOR, EXPLORER_SAVED_BYTES,
    EXPLORER_SCANNING, EXPLORER_TAGS_UNKNOWN, EXPLORER_TITLE, EXPLORER_TOO_DEEP,
    EXPLORER_TOO_LARGE, EXPLORER_TRUNCATED, EXPLORER_UNAVAILABLE, EXPLORER_UNKNOWN_VALUE,
    EXPLORER_UNREADABLE, EXPLORER_UNSAVED, failure_note, issue_note, open_error_note,
};
pub use view::{
    ExplorerEvent, ExplorerFrame, ExplorerServices, ExplorerState, ExplorerView, create_explorer,
};
