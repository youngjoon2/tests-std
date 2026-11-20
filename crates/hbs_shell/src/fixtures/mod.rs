//! Hand-made test values of contract 46 for the shell (S1-CG plan 4.1): the key rows with
//! their evidence, the unsaved-changes confirmation as plain parts, the palette cases and
//! the fixed strings. Contract 48 (S2-CG plan 6.4) adds the window-close confirmation
//! (`close_window`), a hand-written layout text with its `LayoutState` (`layout_text`), its
//! other fixed strings and bounds (`contract48`), and the two new key rows (`keys`).
//!
//! Compiled only with the feature `fixtures`. Only the crate's `tests\` folder and this
//! folder may name them (`tools\README.md`, "Fixture paths"); product code and the
//! in-source test modules do not. Every expected value here is written by hand from the
//! rules of the plan, never produced by the code under test.

mod close_window;
mod contract48;
mod keys;
mod layout_text;
mod palette;
mod strings;

pub use close_window::{CloseWindow, expected_close_window};
pub use contract48::{Contract48Strings, expected_contract48_strings};
pub use keys::{Evidence, expected_keymap};
pub use layout_text::{LayoutText, layout_text_v1};
pub use palette::{PaletteCase, palette_cases};
pub use strings::{ShellStrings, UnsavedConfirm, expected_strings, expected_unsaved_confirm};
