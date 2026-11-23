//! Hand-made test values of the source view (S2-CG plan 5.4, 8.1; G-15: cross-crate values
//! and fixed tables only). Built only with the feature `fixtures` and named only from
//! `tests\` (tools/README.md, "Fixture paths").
//!
//! - `part1` (contract row c1): the second copy of the part-1 values and texts, with the
//!   sentences that state them (plan G-3: copy test and evidence test).
//! - `scenario` (contract row c2): the files, the cases and the steps of the editor scenario of
//!   stage 2, read by this crate's tests and by `hbstudio`'s joined run, and the second copies
//!   of the four tables of part 2 (plan 1.2 wave 3, 5.4).
//! - `widget` (contract row c2): the test seam that names a view's widget for the harness's
//!   input-method helpers (S2-CG decisions 15).
//!
//! Each file is written by one contract row and never edited by a wave package (plan 8.1).

pub mod part1;
pub mod refused;
pub mod scenario;
pub mod widget;
