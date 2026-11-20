//! Hand-made test values of contract 46 for the shell (S1-CG plan 4.1): the key rows with
//! their evidence, the unsaved-changes confirmation as plain parts, the palette cases and
//! the fixed strings. Contract 48 (S2-CG plan 6.4) adds the window-close confirmation
//! (`close_window`) and a hand-written layout text with its `LayoutState` (`layout_text`).
//!
//! Compiled only with the feature `fixtures`. Only the crate's `tests\` folder and this
//! folder may name them (`tools\README.md`, "Fixture paths"); product code and the
//! in-source test modules do not. Every expected value here is written by hand from the
//! rules of the plan, never produced by the code under test.

mod close_window;
mod keys;
mod layout_text;
mod palette;
mod strings;

pub use keys::{Evidence, expected_keymap};
pub use palette::{PaletteCase, palette_cases};
pub use strings::{ShellStrings, UnsavedConfirm, expected_strings, expected_unsaved_confirm};
