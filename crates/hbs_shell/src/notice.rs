//! What the shell refused or could not draw, for the registrant to show (contract 48; S2-CG
//! plan 6.3 item 8). In stage 1 these were received and shown nowhere (`hbs_shell.md` 46.8).
//! The shell draws nothing for them; the assembly keeps them in its notice place.

use gpui::SharedString;

/// A notice of the shell. The words are the kit's own (`hbs_ui.md` 46.16): the shell passes
/// them on as given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShellNotice {
    /// The query field of the palette or of a finder refused input (a pasted line break, for
    /// example). The kit's error gives its text in either language (`InputError::message_in`),
    /// so the registrant shows it in the language of the window.
    QueryRejected(hbs_ui::InputError),
    /// The query field of the palette or of a finder could not draw its text.
    RenderFailed(SharedString),
}
