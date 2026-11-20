//! The surface of contract 27 row a2 that works in the skeleton (`hbs_workspace.md` 27.25):
//! the file kinds and the test index of a project snapshot (`index`), the line-length limit,
//! the two new open errors and the call of the line move (`documents`), the settings writes'
//! types and calls, and the excerpt of a broken settings file with its equality (`settings`),
//! and the second causes of the UI state store (`ui_state`).
//!
//! Every test here asserts what holds for good (S2-CG plan G-16). The tests that see a stage
//! stub of row a2 are in the folders of package S2-G3b (`index`, `settings_write`,
//! `lines`; S2-CG decisions 9).

mod documents;
mod index;
mod settings;
mod ui_state;

use std::fmt::Debug;

pub fn value<T: Clone + Debug + PartialEq + Eq>() {}
pub fn copied<T: Copy>() {}
pub fn shared_between_threads<T: Send + Sync>() {}
