//! Integration tests of `hbs_view_source` (contract 28, view share; S2-CG plan 1.2, 5.4,
//! 5.5; `hbs_view_source.md` 8).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`:
//! a second `.rs` file directly under `tests\` would be a second target.
//!
//! - `support`: the windowless harness over the public API, with its own tests (contract rows
//!   c1 and c2; wave packages do not change it).
//! - `surface`: one test per function and value the contract delivers working, asserting
//!   only what holds at the end of the stage (plan G-16).
//! - `fixture`: the copy tests and the evidence tests of the values and texts of both parts
//!   (plan G-3), and the properties of the scenario fixture.
//! - `part1`: part 1 of the view, written by package S2-G2.
//! - `part2`: part 2 of the view and the outline panel (package S2-G9). Until then it holds the
//!   tests that see the stage stubs (S2-CG decisions 9 and 13).
//!
//! A wave package writes only the part module of its contract (`hbs_view_source.md` 8, 9.12).

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_view_source tests use hbs_view_source::fixtures: run cargo with --all-features"
);

#[cfg(feature = "fixtures")]
mod fixture;
#[cfg(feature = "fixtures")]
mod highlight;
#[cfg(feature = "fixtures")]
mod part1;
#[cfg(feature = "fixtures")]
mod part2;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
