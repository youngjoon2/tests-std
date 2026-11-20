//! `hbs.exe`: the command line `hbs run … --simulated`, the host of the engine and the run
//! output (contract 21, command-line part).
//!
//! The description document is `docs/interfaces/hbs_cli.md`. This is the contract skeleton:
//! the request types, the install layout, the host limits and the exit code of an error are
//! real; [`parse_args`] and [`run`] answer with the stage stub until the implementation
//! package S1-15 fills them. The user-visible texts (usage, load, decode and store errors,
//! the result lines) are fixed by the tables of the description document; nothing in the
//! crates below this one prints an error value to a user.

mod command;
mod error;
mod install;
mod limits;
mod link;
mod run;

pub use command::{Command, InputRef, RunRequest, UsageError, parse_args};
pub use error::CliError;
pub use install::Install;
pub use limits::{CALL_DEADLINE_MS, HostLimits};
pub use run::run;
