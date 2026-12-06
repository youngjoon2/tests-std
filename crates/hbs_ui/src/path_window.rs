//! The words the app gives the system's open window (ADR 0070 B.5, `ux.md` 13.2). The pinned
//! gpui shows `PathPromptOptions::prompt` as the label of the window's confirm button on Windows
//! (`file_open_dialog` hands it to `SetOkButtonLabel`), so the words are a short label in the
//! window's language and every open window of the app is made here.

use crate::{UiLanguage, UiPhrase};

/// What the system's open window chooses: one file or one folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathChoice {
    File,
    Folder,
}

impl PathChoice {
    /// The confirm button's words: `파일 선택` / `Select file`, `폴더 선택` / `Select folder`.
    pub const fn words(self) -> UiPhrase {
        match self {
            Self::File => UiPhrase::new("Select file", "파일 선택"),
            Self::Folder => UiPhrase::new("Select folder", "폴더 선택"),
        }
    }
}

/// The options of a system open window that chooses one `choice`, with its confirm button's
/// words in `lang`.
pub fn open_one(lang: UiLanguage, choice: PathChoice) -> gpui::PathPromptOptions {
    gpui::PathPromptOptions {
        files: choice == PathChoice::File,
        directories: choice == PathChoice::Folder,
        multiple: false,
        prompt: Some(choice.words().text(lang).into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Catches a window that asks without words, or with the other language's or a sentence
    /// that does not fit a button.
    #[test]
    fn each_choice_gives_its_short_words_in_the_window_language() {
        for (choice, files, english, korean) in [
            (PathChoice::File, true, "Select file", "파일 선택"),
            (PathChoice::Folder, false, "Select folder", "폴더 선택"),
        ] {
            for (lang, words) in [(UiLanguage::English, english), (UiLanguage::Korean, korean)] {
                let options = open_one(lang, choice);
                assert_eq!(options.prompt.as_ref().map(|p| p.as_ref()), Some(words));
                assert_eq!((options.files, options.directories), (files, !files));
                assert!(!options.multiple);
            }
        }
    }
}
