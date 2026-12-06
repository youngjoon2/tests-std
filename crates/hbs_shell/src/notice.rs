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
    /// A key ran no command because its command cannot run now (contract change UXR-C2,
    /// `ux.md` 2.1.2 「쓸 수 없는 명령의 키는 이유를 알린다」): the command's titles in English and
    /// Korean, and the refusal with its reason. The registrant says
    /// `{명령의 제목}: 쓸 수 없음({이유})`, the form of a menu's refusal.
    KeyRefused {
        titles: [SharedString; 2],
        error: crate::ShellError,
    },
}
