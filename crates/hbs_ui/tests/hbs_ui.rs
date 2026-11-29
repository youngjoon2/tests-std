//! Integration tests of contract 46 in `hbs_ui` (S1-CG plan 1.3, 4.3) and of contract 28's
//! kit share (S2-CG plan 1.2, 5.5).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`:
//! a second `.rs` file directly under `tests\` would be a second target.
//!
//! - `support`: the windowless harness over the public API, with its own tests.
//! - `surface`: one test per function the contract delivers working (`surface\editor.rs`
//!   for the editor, `surface\kit.rs` for the other parts, `surface\contract28.rs` for
//!   contract 28 with the probes of S2-CG plan 9, checks 4 and 7).
//! - `fixture`: one test per property of a fixture, and the key-table tests of plan G-3
//!   (`fixture\editor.rs`, `fixture\kit.rs`, `fixture\contract28.rs`).
//! - one module per part: `editor`, `picker`, `table`, `tree`, `modal`, `tabs`, and for
//!   contract 28 `decorations` and `completion`. A wave package writes only its own part
//!   modules. Package AIC-TGL adds `toggle` (and the tree's `switches`).
//! - `corners`: the square corners of every part's boxes (package UI-CORNER, ADR 0046) but a
//!   toggle's switch, slightly rounded (package TGL-SOFT, ADR 0050; its check is `toggle`'s
//!   `Switch`).

// Assertions and harness setup may panic in test code (LN-3).
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[cfg(not(feature = "fixtures"))]
compile_error!("the hbs_ui tests use hbs_ui::fixtures: run cargo with --all-features");

#[cfg(feature = "fixtures")]
mod completion;
#[cfg(feature = "fixtures")]
mod corners;
#[cfg(feature = "fixtures")]
mod decorations;
#[cfg(feature = "fixtures")]
mod editor;
#[cfg(feature = "fixtures")]
mod fixture;
#[cfg(feature = "fixtures")]
mod modal;
#[cfg(feature = "fixtures")]
mod picker;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
#[cfg(feature = "fixtures")]
mod table;
#[cfg(feature = "fixtures")]
mod tabs;
#[cfg(feature = "fixtures")]
mod toggle;
#[cfg(feature = "fixtures")]
mod tree;
