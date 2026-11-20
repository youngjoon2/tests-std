//! Integration tests of the contract-21 skeleton (command-line part): the real parts of the
//! surface (install layout, host limits, exit code of an error), the stage stub of the
//! command line and of the run, the confinement of the link, and the agreement of the result
//! lines of `hbs_cli.md` with the hand-made folds of contract 19.
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

mod exit;
mod install;
mod limits;
mod link;
mod scenarios;
mod skeleton;
mod support;
mod surface;
