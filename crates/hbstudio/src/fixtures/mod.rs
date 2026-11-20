//! Hand-made test values of the assembly (S2-CG plan 7.4, 8.1; G-15: fixed tables and the
//! joined expectations). Built only with the feature `fixtures` and named only from
//! `tests\` (tools/README.md, "Fixture paths").
//!
//! - `part1` (contract row c1): the second copy of the commands, the menu, the status items,
//!   the fixed strings, and the first explorer rows after the project of contract 27 opens
//!   (`hbstudio.md` 49.16).
//!
//! Each file is written by one contract row and never edited by a wave package (plan 8.1);
//! row c2 adds its own file (`expected_commands_part2()`).

pub mod part1;
