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
