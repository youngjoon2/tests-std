//! The server's arguments and the ticket file it reads (contract 59, 6.1 and 6.2).

use hbs_wire::operate::Ticket;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Why the server's arguments are not one `--ticket <absolute path>` pair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArgsError {
    /// The argument reading of this contract is not written yet (package M).
    NotInThisStage,
    /// No `--ticket` pair.
    Missing,
    /// An argument the server does not take, as received.
    Unexpected(String),
    /// The ticket path is not absolute.
    NotAbsolute(PathBuf),
}

impl std::fmt::Display for ArgsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArgsError::NotInThisStage => f.write_str("not in this stage"),
            ArgsError::Missing => f.write_str("expected --ticket <absolute path>"),
            ArgsError::Unexpected(argument) => write!(f, "unexpected argument {argument}"),
            ArgsError::NotAbsolute(path) => {
                write!(f, "the ticket path is not absolute: {}", path.display())
            }
        }
    }
}

impl std::error::Error for ArgsError {}

/// Why the ticket could not be read. The MCP handshake fails with this cause
/// (`ticket_unavailable`, 6.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TicketError {
    /// The ticket reading of this contract is not written yet (package M).
    NotInThisStage,
    /// The file could not be read: the system's text.
    Io(String),
    /// The bytes are not a ticket of this version (`hbs_wire::operate::Ticket::decode`).
    Form(String),
}

impl std::fmt::Display for TicketError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TicketError::NotInThisStage => f.write_str("not in this stage"),
            TicketError::Io(text) | TicketError::Form(text) => f.write_str(text),
        }
    }
}

impl std::error::Error for TicketError {}

/// The ticket's absolute path from the server's arguments (without the program name).
pub fn parse_server_args(_args: impl IntoIterator<Item = OsString>) -> Result<PathBuf, ArgsError> {
    Err(ArgsError::NotInThisStage)
}

/// Reads the ticket file once.
pub fn load_ticket(_path: &Path) -> Result<Ticket, TicketError> {
    Err(TicketError::NotInThisStage)
}
