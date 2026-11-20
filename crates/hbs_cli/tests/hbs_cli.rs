//! Integration tests of `hbs_cli` (contract 21, command-line part, and the `fmt` section of
//! contract 50): the command line, the executable, the loading of a run's inputs, the
//! scenarios of plan 1.3 run with the real simulator and with the replay peer, the results of
//! runs without a simulator, the install layout, the host limits, the exit code of an error,
//! the confinement of the link, `hbs fmt`, and the stage stubs of the rest of contract 50.
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

#![expect(
    clippy::unwrap_used,
    reason = "test setup and assertions fail loudly on purpose, also in helpers outside #[test] functions"
)]

mod args;
mod binary;
mod exit;
mod fmt;
mod install;
mod limits;
mod link;
mod load;
mod results;
mod scenarios;
mod stage_two;
mod support;
mod surface;
