//! The steps view: the step cards (design 11; contract 56). The contract row S3-CGa a1 adds
//! the surface.
mod move_card;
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
