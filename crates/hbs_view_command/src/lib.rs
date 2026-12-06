//! The command view: the argument form and the command help (design 11; contract 56). The
//! contract row S3-CGa a1 adds the surface.
mod author;
pub use author::{AuthorClosed, AuthorDialog};
mod display;
mod editing;
mod interaction;
mod rows;
mod state;
mod view;
pub use view::*;

fn model_language(lang: hbs_ui::UiLanguage) -> hbs_workspace::Language {
    match lang {
        hbs_ui::UiLanguage::English => hbs_workspace::Language::English,
        hbs_ui::UiLanguage::Korean => hbs_workspace::Language::Korean,
    }
}

/// A text in both languages, `make` in each (review I9): the view keeps the pair and shows the
/// half of the window's language of the moment.
fn said(make: impl Fn(hbs_ui::UiLanguage) -> String) -> hbs_schema::language::LocalizedText {
    hbs_schema::language::LocalizedText::render(|language| {
        make(match language {
            hbs_schema::language::Language::English => hbs_ui::UiLanguage::English,
            hbs_schema::language::Language::Korean => hbs_ui::UiLanguage::Korean,
        })
    })
}

#[cfg(test)]
mod dimension_literals {
    /// Catches a spacing or height this crate writes itself instead of the kit's named steps
    /// (package UXR-VIS): restoring one `scaled_px(10.)` or `px(2.)` in its sources fails it.
    /// The exceptions are named widths, heights of lists and dialogs and mark geometry, none of
    /// them a spacing or a row height.
    #[test]
    fn the_command_writes_no_spacing_or_height_of_its_own() {
        let checked = hbs_ui::source_check::check_crate(env!("CARGO_MANIFEST_DIR"), &[]);
        assert!(checked.as_ref().is_ok_and(Vec::is_empty), "{checked:?}");
    }
}
