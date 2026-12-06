//! The static plan of one open test document (contract 57).
mod drawing;
mod layout;
mod state;
mod timeline;
mod view;
pub use timeline::*;
pub use view::*;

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
    fn the_diagram_writes_no_spacing_or_height_of_its_own() {
        let checked = hbs_ui::source_check::check_crate(
            env!("CARGO_MANIFEST_DIR"),
            &[
                // an unknown length's dash
                "DASH",
                // its pitch
                "DASH_PITCH",
                // the tick at its end
                "END_TICK",
                // the legend's wrapping width
                "LEGEND_BASIS",
                // a legend sample's width
                "SAMPLE_WIDTH",
                // a legend sample's height
                "SAMPLE_HEIGHT",
                // a window bar's height
                "WINDOW_BAR",
                // the chain's detail column
                "DETAIL_WIDTH_REM",
                // an information section's wrapping width
                "SECTION_BASIS",
            ],
        );
        assert!(checked.as_ref().is_ok_and(Vec::is_empty), "{checked:?}");
    }
}
