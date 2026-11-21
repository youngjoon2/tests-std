//! `hbs.exe`: the command line `hbs run … --simulated`, the host of the engine and the run
//! output (contract 21, command-line part).
//!
//! The description document is `docs/interfaces/hbs_cli.md`. [`parse_args`] reads the
//! command line; [`run`] reads the saved inputs itself, digests them, builds the plan, writes
//! the run folder and its record, drives the engine against `hbs-sim.exe`, reads the record
//! back and shows its fold, and returns the exit code of that fold. [`fmt`] puts test files
//! into the standard form of `hbs_script` (`hbs fmt`, contract 50, section 19). [`check`] and
//! [`plan`] are the stage stubs of the rest of contract 50 (sections 20 and 21: `hbs check`,
//! `hbs plan`, the selection and the several test files of `hbs run`, the loader of stage 2,
//! the stream host of unit 29f); S2-N16a and S2-N16b write their bodies. The loader of stage 2
//! that `check`, `plan` and later `run` share (section 20.4, S2-N16a row r1) is the module
//! `loader`, its words (20.9) the module `load_text`. The
//! user-visible texts (usage, load, decode and store errors, the result lines) are fixed by the
//! tables of the description document; nothing in the crates below this one prints an error
//! value to a user.

mod check;
mod command;
mod diagnostic;
mod error;
mod fmt;
mod install;
mod limits;
mod link;
mod load;
mod load_text;
mod loader;
#[cfg(test)]
mod loader_cases;
mod output;
#[cfg(test)]
mod peer;
mod reply;
mod run;
mod save;
mod session;
mod text;
mod utc;
mod why;

pub use check::{CheckCode, check, plan};
pub use command::{
    CheckRequest, Command, FmtRequest, InputRef, PlanRequest, RunRequest, UsageError, parse_args,
};
pub use error::CliError;
pub use fmt::{FmtCode, fmt};
pub use install::Install;
pub use limits::{
    CALL_DEADLINE_MS, HostLimits, LOG_LINES_MAX, STREAM_BUDGET, STREAM_CREDIT, TYPE_INPUTS_MAX,
};
pub use run::run;
