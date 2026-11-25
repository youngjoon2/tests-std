//! Package FX-UI3 (FR judgment 96, waves 2 and 3: the screens' rest) through the assembly.
//!
//! - `review`: the change review is a tab of the center, so the conversation of the auxiliary
//!   region and the review are seen together on a first start; a layout an earlier build saved
//!   with the review in a former region opens it there (FX-AI request 1).
//! - `palette`: the breakpoint list's commands (FX-GEN-W2 request 1, FX-BRK request 2) and
//!   `문제: 프로젝트 검사` (FX-PRJ request 1) are off in the palette with the reason the list or
//!   the check gives, not run to say it.
//! - `words`: every refusal of preflight this version writes is known to the results screen
//!   (FX-CLI5 request 4).
//! - `monitor`: the monitor's guard class is the rule of the engine's guard (FX-MON request 2).
//! - `clean` (package FX-CLEAN, the FX-UI3 request 2): the project check's id is written once.

mod clean;
mod monitor;
pub(crate) mod palette;
mod review;
mod words;
