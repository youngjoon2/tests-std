//! A registrant's own question on the overlay layer (contract 48; S2-CG plan 6.2, 6.3 item 7).
//! The question is a kit `ModalSpec`; the shell shows it as one overlay among the others and
//! reports the answer with the registrant's id.

use gpui::SharedString;

/// The answer of a question opened with `Shell::open_prompt`. It comes after the question
/// closed and focus went back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PromptEvent {
    /// `choice` is the index of the chosen answer in the spec's choices; `escape` chooses the
    /// spec's cancel answer. `id` is the one given to `open_prompt`.
    Answered { id: SharedString, choice: usize },
}
