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
