//! The source view (contract 28, view share; S2-CG plan 5.3): the view of one document in
//! the kit's document editor over the workspace's `Documents`, and from part 2 the outline
//! panel. A view crate (plan G-8): it registers nothing and names no shell item and no other
//! view.
//!
//! The description document is `docs/interfaces/hbs_view_source.md`. Part 1:
//! [`SourceServices`], [`SourceView`] with its frame record, the notices and errors with their
//! text, and the three editor options the view gives the widget (surface: contract row c1;
//! bodies: package S2-G2). Part 2 (surface: contract row c2; bodies: package S2-G9):
//! [`SourceServices::with_analysis`], the tables from the analysis to the widget
//! (`tables`), the diagnostics strip and its words (`strip`), the outline panel
//! [`OutlineView`] (`outline`), and the part-2 records of the frame.
mod csv_grid;
mod host;
mod language;
mod marker;
mod notice;
mod outline;
mod services;
mod source;
mod strip;
mod tables;
mod test_format;
pub use test_format::{TestFormatEvent, TestFormatView};
mod view;

#[cfg(feature = "fixtures")]
pub mod fixtures;

use hbs_ui::editor::LineBreak;

pub use marker::{MarkerAction, MarkerJudgment, MarkerJudgments, RunMarkerAction};
pub use notice::{
    CompletionUnavailable, ConvertAgainFailure, ERROR_UNKNOWN_DOCUMENT, NOTICE_TARGET_GONE,
    SourceNotice, SourceViewError, SourceViewEvent,
};
pub use outline::{
    OUTLINE_EMPTY, OUTLINE_NO_ANALYSIS, OUTLINE_NO_DOCUMENT, OUTLINE_PENDING, OUTLINE_STALE,
    OUTLINE_TITLE, OutlineEvent, OutlineFrame, OutlineRow, OutlineState, OutlineView,
    outline_rows_in,
};
pub use services::SourceServices;
pub use strip::{
    ITEM_PACK_UNKNOWN, LAYER_NAMES, NO_ANALYSIS, SAVED_BYTES, STRIP_PENDING, StripItem, StripKind,
    UNKNOWN_VALUE, count_text_in, item_note_in, layer_name_in, layer_reason_text_in,
    pack_note_text_in, pack_state_word_in, stale_text_in, strip_items_in, unavailable_text_in,
    unsaved_inputs_text_in,
};
pub use tables::{
    CHOOSE_DECLARED, CONTEXT_BREAKPOINT_OFF, CONTEXT_BREAKPOINT_ON, CONTEXT_EDIT_STRUCTURE,
    CONTEXT_NOT_A_TEST_FILE, HELP_NOT_GIVEN, QUICK_FIX_TITLES, SEVERITY_LABELS,
    completion_menu_item_in, finding_mark_in, mark_style, offers_fix, quick_fix_menu_item_in,
    quick_fix_title_in, severity_label_in, token_kind,
};
pub use view::{AuthorLine, ChooseDeclaredName, SourceView, SourceViewFrame, ViewPlace};

/// The indent width the view gives the widget until the first analysis of its document, and
/// for an analysis without an indent unit (TOML files, files without an indented line): design
/// 6.2, "도구는 2칸을 쓴다" (`ux.md` 4.8, "들여쓰기 폭"; plan OD-11).
pub const SOURCE_INDENT_DEFAULT: u8 = 2;

/// The line-comment prefix of `.hbt` files (design 6.2) and of TOML files.
pub const SOURCE_COMMENT_PREFIX: &str = "#";

/// The line break the widget inserts into a text that has none (`ux.md` 4.2; plan OD-10).
pub const SOURCE_DEFAULT_LINE_BREAK: LineBreak = LineBreak::Lf;

fn model_language(lang: hbs_ui::UiLanguage) -> hbs_workspace::Language {
    match lang {
        hbs_ui::UiLanguage::English => hbs_workspace::Language::English,
        hbs_ui::UiLanguage::Korean => hbs_workspace::Language::Korean,
    }
}

#[cfg(test)]
mod dimension_literals {
    /// Catches a spacing or height this crate writes itself instead of the kit's named steps
    /// (package UXR-VIS): restoring one `scaled_px(10.)` or `px(2.)` in its sources fails it.
    /// The exceptions are named widths, heights of lists and dialogs and mark geometry, none of
    /// them a spacing or a row height.
    #[test]
    fn the_source_writes_no_spacing_or_height_of_its_own() {
        let checked = hbs_ui::source_check::check_crate(
            env!("CARGO_MANIFEST_DIR"),
            &[
                // the refusal note's width
                "NOTE_BASIS_REM",
                // text measures of the tool bar and the document group (J86, UXR-RUN2)
                "PATH_LEAST_REM",
                "SCOPE_LEAST_REM",
                "INITIAL_REM",
                "PACK_NAME_MOST_REM",
                "INDICATOR_MOST_REM",
                "PATH_LINE_REM",
            ],
        );
        assert!(checked.as_ref().is_ok_and(Vec::is_empty), "{checked:?}");
    }
}
