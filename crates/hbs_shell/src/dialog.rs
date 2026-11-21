//! The registrant's dialog (contract 55; G plan 4.2, OD-11 (a)): the sixth overlay layer of
//! the shell, holding a view of the registrant in the box of the kit's `overlay_layer`. The
//! run settings screen is its first use (design 10, "모달이 실행 설정 화면이다").
//!
//! The shell knows a dialog as an id the registrant chose and an opaque focusable view. It
//! does not know what the dialog asks and never closes it by itself (G plan G-23). The rules
//! are `hbs_shell.md` 55.5.

use gpui::SharedString;
use std::fmt;

/// The id of a registrant's dialog: not blank. Opaque text.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DialogId(SharedString);

impl DialogId {
    /// `None` when `text` is empty or only white space.
    pub fn new(text: impl Into<SharedString>) -> Option<DialogId> {
        let text = text.into();
        if text.trim().is_empty() {
            None
        } else {
            Some(DialogId(text))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DialogId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
