//! Hand-made test values of the source view (S2-CG plan 5.4, 8.1; G-15: cross-crate values
//! and fixed tables only). Built only with the feature `fixtures` and named only from
//! `tests\` (tools/README.md, "Fixture paths").
//!
//! - `part1` (contract row c1): the second copy of the part-1 values and texts, with the
//!   sentences that state them (plan G-3: copy test and evidence test).
//!
//! Each file is written by one contract row and never edited by a wave package (plan 8.1);
//! row c2 adds its own file (`scenario`).

pub mod part1;
