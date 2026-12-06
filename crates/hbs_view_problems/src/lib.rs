//! The Problems panel for the documents being analyzed (contract 57), and the project check's
//! section (package FX-PRJ).
#[cfg(test)]
mod fixtures;
mod filter;
mod labels;
mod project_labels;
mod project_rows;
mod rows;
mod view;
pub use filter::*;
pub use labels::*;
pub use project_labels::*;
pub use rows::DUT_NEXT_STEP;
pub use view::*;

#[cfg(test)]
mod dimension_literals {
    /// Catches a spacing or height this crate writes itself instead of the kit's named steps
    /// (package UXR-VIS): restoring one `scaled_px(10.)` or `px(2.)` in its sources fails it.
    /// The exceptions are named widths, heights of lists and dialogs and mark geometry, none of
    /// them a spacing or a row height.
    #[test]
    fn the_problems_writes_no_spacing_or_height_of_its_own() {
        let checked = hbs_ui::source_check::check_crate(env!("CARGO_MANIFEST_DIR"), &[]);
        assert!(checked.as_ref().is_ok_and(Vec::is_empty), "{checked:?}");
    }
}
