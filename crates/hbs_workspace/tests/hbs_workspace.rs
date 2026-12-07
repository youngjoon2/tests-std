//! Integration tests of contracts 45 and 27: the surface, the fixtures, the services, and the
//! means the tests share (`hbs_workspace.md` 8, 27.10 and 27.24).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.
//!
//! - `support`, `surface`, `fixture`: the means, one test per working function and constant,
//!   one test per fixture property; `surface/contract27` and `fixture/contract27.rs` for
//!   contract 27 row a, with the probes of S2-CG plan 9 (checks 2, 6, 9 and 10);
//!   `surface/contract27a2` and `fixture/contract27a2.rs` for row a2, `surface/contract27b`
//!   and `fixture/contract27b.rs` for row b.
//! - `documents`: the documents service of contract 45 (package S1-G3).
//! - `documents2`, `project`, `settings`, `ui_state`, `navigate`: part 1 of contract 27, the
//!   behaviour package S2-G3 wrote.
//! - `index`, `settings_write`, `lines`: part 1b of contract 27, the behaviour package S2-G3b
//!   wrote; `places`: the places of the app and the app folders made by their writers, the
//!   contract change of that package (`hbs_workspace.md` 27.27).
//! - `registry`, `analysis`: part 2 of contract 27 (row b), the behaviour package S2-G8 writes
//!   (`hbs_workspace.md` 27.36); until then each holds the one test that sees its stage stub.
//! - `derived`: part 3 of contract 27, the behaviour package S2-G11 writes (27.36); empty until
//!   then.
//! - `temporary`: the one sequence of temporary file names of the three writers (package
//!   S2-RF-G, `hbs_workspace.md` 27.42 item 1).
//!
//! A wave package writes only the part modules of its contract.

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_workspace tests use hbs_workspace::fixtures: run cargo with --all-features"
);

#[cfg(feature = "fixtures")]
mod analysis;
// Package UXR-W3H: the bench setup wizard's two layers and additions (ADR 0072 decision 1).
#[cfg(feature = "fixtures")]
mod bench_wizard;
// Package CSVD-G: the CSV draft import in the app (ADR 0056).
#[cfg(feature = "fixtures")]
mod csv_draft;
#[cfg(feature = "fixtures")]
mod derived;
#[cfg(feature = "fixtures")]
mod documents;
#[cfg(feature = "fixtures")]
mod documents2;
#[cfg(feature = "fixtures")]
mod fixture;
#[cfg(feature = "fixtures")]
mod fx_auth;
#[cfg(feature = "fixtures")]
mod index;
// Package KEY-G1: the key file's model (contract change KEY-C).
#[cfg(feature = "fixtures")]
mod keymap;
#[cfg(feature = "fixtures")]
mod lines;
#[cfg(feature = "fixtures")]
mod navigate;
// Package FX-NEWPRJ: a new project that starts in simulation (`hbs_workspace.md` 27.3.2).
#[cfg(feature = "fixtures")]
mod new_project;
#[cfg(feature = "fixtures")]
mod places;
#[cfg(feature = "fixtures")]
mod project;
// Package SUITE-G: the run suite files of a project (ADR 0058).
#[cfg(feature = "fixtures")]
mod suites;
// Package FX-PRJ: the project check (`hbs_workspace.md` 27.32.1).
#[cfg(feature = "fixtures")]
mod project_check;
#[cfg(feature = "fixtures")]
mod projection;
#[cfg(feature = "fixtures")]
mod registry;
#[cfg(feature = "fixtures")]
mod search;
#[cfg(feature = "fixtures")]
mod settings;
#[cfg(feature = "fixtures")]
mod settings_write;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
#[cfg(feature = "fixtures")]
mod temporary;
#[cfg(feature = "fixtures")]
mod ui_state;

#[cfg(feature = "fixtures")]
mod run_inputs;

#[cfg(feature = "fixtures")]
mod adopt;
#[cfg(feature = "fixtures")]
mod seam;
#[cfg(feature = "fixtures")]
mod trust;

mod scenario_state;
