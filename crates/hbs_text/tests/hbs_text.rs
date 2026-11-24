//! Integration tests of contract 13: the fixture builder, parsing, the accessors, edits and
//! their line ids, line moves, the history, the listed traits and the line comparison.
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_text tests build their documents with hbs_text::fixtures: run cargo with --all-features"
);

#[cfg(feature = "fixtures")]
mod buffer;
#[cfg(feature = "fixtures")]
mod compare;
#[cfg(feature = "fixtures")]
mod document;
#[cfg(feature = "fixtures")]
mod edit;
#[cfg(feature = "fixtures")]
mod fixture;
#[cfg(feature = "fixtures")]
mod history;
#[cfg(feature = "fixtures")]
mod line_move;
#[cfg(feature = "fixtures")]
mod parse;
#[cfg(feature = "fixtures")]
mod review;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
