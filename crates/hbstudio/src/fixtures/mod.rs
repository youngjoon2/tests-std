//! Hand-made test values of the assembly (S2-CG plan 7.4, 8.1; G-15: fixed tables and the
//! joined expectations). Built only with the feature `fixtures` and named only from
//! `tests\` (tools/README.md, "Fixture paths").
//!
//! - `part1` (contract row c1): the second copy of the commands, the menu, the status items,
//!   the fixed strings, and the first explorer rows after the project of contract 27 opens
//!   (`hbstudio.md` 49.16).
//! - `part2` (contract row c2): the second copy of the four editor commands of part 2
//!   (`hbstudio.md` 49.26).
//!
//! - `english` (S7-LANG2): the English of the command titles, the menu and the
//!   changed-on-disk answers, beside the Korean of the copies above (ACC-7.5).
//!
//! The scenario of part 2 is `hbs_view_source::fixtures::scenario` (its files and its cases),
//! which the joined run reads (plan 8.1). Each file is written by one contract row and never
//! edited by a wave package (plan 8.1).

pub mod english;
/// Package KEY-G1: the hand copy of the key tables of contract change KEY-C.
pub mod keys;
pub mod part1;
pub mod part2;
pub mod part3;
pub mod part4;
