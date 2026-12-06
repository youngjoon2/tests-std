//! Integration tests of contract 19, store part (`hbs_run_store.md` 10): the surface, the
//! layout of `out` and the run folder, the input store, appending lines, reading a record
//! back, and the nine reference records written, read back, masked and cut; and of the store
//! part of contract 29c (`hbs_run_store.md` 14.4): the attachment files and the stage-2
//! reference records through the store. And the file a record's export is written to (FX-RES).
//! And contract change P3-C2's place of a run's artifacts, its hand files and the cases of the
//! host's measure.
//!
//! Every test writes inside a folder of `hbs_testkit::scratch_dir` (TS-12) and removes it as
//! its last step. `out` has Hangul and spaces in its path (WU-4).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

mod append;
mod artifacts;
mod attachments;
#[cfg(windows)]
mod cleanup;
#[cfg(windows)]
mod export_file;
mod folder;
mod inputs;
mod read;
mod references;
mod stage_three;
mod stage_two;
mod support;
mod surface;
