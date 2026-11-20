//! The surface of contract 27 row a that works in the skeleton (`hbs_workspace.md` 27.11):
//! the value types and their traits, the constants and tables with their copy and evidence
//! tests, `DiskVersion`, `ProjectSnapshot::new`, `Documents::writes_running`, the context,
//! the navigator, `Settings::new`, the UI state text, and the probes of S2-CG plan 9.
//!
//! Every test here asserts what holds for good (S2-CG plan G-16). The tests that see a stage
//! stub are in the folders of package S2-G3 (S2-CG decisions 9).

mod context;
mod documents;
mod probes;
mod project;
mod settings;
mod ui_state;

use std::fmt::Debug;
use std::hash::Hash;

pub fn value<T: Clone + Debug + PartialEq + Eq>() {}
pub fn copied<T: Copy>() {}
pub fn hashed<T: Hash>() {}
pub fn shared_between_threads<T: Send + Sync>() {}
