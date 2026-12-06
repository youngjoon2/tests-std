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
//! - `marks`: the last verdict of each test row the assembly gives, and the actions of the test
//!   rows (package UXR-TEST).
//!
//! Package S2-CGc1 (contract row c1) wrote the surface; package S2-G5 wrote the bodies of
//! `visible_rows` and the view and removed the stage stub (`hbs_view_explorer.md` 49.9, 49.14).

mod marks;
mod rows;
// The 「찾기」 panel (package UXR-NAV; judgment UXR-C2 4).
mod search;
mod source;
mod strings;
mod view;

pub use marks::{RowAction, RowTarget, StartJudge, StartReason, TestMark, TestMarks};
pub use rows::{
    ExpandedSet, ExplorerRow, ExplorerRowKind, Section, TagFilter, script_rows, visible_rows,
};
pub use search::{
    SEARCH_LINE_LABEL_MAX, SearchFrame, SearchServices, SearchTarget, SearchView, SearchViewEvent,
    create_search,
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

#[cfg(test)]
mod dimension_literals {
    /// Catches a spacing or height this crate writes itself instead of the kit's named steps
    /// (package UXR-VIS): restoring one `scaled_px(10.)` or `px(2.)` in its sources fails it.
    /// The exceptions are named widths, heights of lists and dialogs and mark geometry, none of
    /// them a spacing or a row height.
    #[test]
    fn the_explorer_writes_no_spacing_or_height_of_its_own() {
        let checked = hbs_ui::source_check::check_crate(env!("CARGO_MANIFEST_DIR"), &[]);
        assert!(checked.as_ref().is_ok_and(Vec::is_empty), "{checked:?}");
    }
}
