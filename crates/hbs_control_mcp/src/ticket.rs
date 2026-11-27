//! The server's arguments and the ticket file it reads (contract 59, 6.1 and 6.2).

use hbs_wire::operate::{TICKET_ARG, Ticket};
use std::ffi::OsString;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

/// The longest ticket file the server reads. A ticket is one line of about 170 bytes; a longer
/// file is not a ticket and is not read whole.
const TICKET_BYTES: u64 = 4096;

/// Why the server's arguments are not one `--ticket <absolute path>` pair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArgsError {
    /// No `--ticket` pair.
    Missing,
    /// An argument the server does not take, as received (in UTF-8; a part that is not
    /// becomes U+FFFD).
    Unexpected(String),
    /// The ticket path is not absolute.
    NotAbsolute(PathBuf),
}

impl std::fmt::Display for ArgsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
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
    /// The file could not be read: the system's text.
    Io(String),
    /// The bytes are not a ticket of this version (`hbs_wire::operate::Ticket::decode`), or the
    /// file is longer than a ticket can be.
    Form(String),
}

impl std::fmt::Display for TicketError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TicketError::Io(text) | TicketError::Form(text) => f.write_str(text),
        }
    }
}

impl std::error::Error for TicketError {}

/// The ticket's absolute path from the server's arguments (without the program name).
pub fn parse_server_args(args: impl IntoIterator<Item = OsString>) -> Result<PathBuf, ArgsError> {
    let mut args = args.into_iter();
    let unexpected =
        |argument: OsString| ArgsError::Unexpected(argument.to_string_lossy().into_owned());
    match args.next() {
        None => return Err(ArgsError::Missing),
        Some(flag) if flag == TICKET_ARG => {}
        Some(other) => return Err(unexpected(other)),
    }
    let path = PathBuf::from(args.next().ok_or(ArgsError::Missing)?);
    if let Some(extra) = args.next() {
        return Err(unexpected(extra));
    }
    if !path.is_absolute() {
        return Err(ArgsError::NotAbsolute(path));
    }
    Ok(path)
}

/// Reads the ticket file once.
pub fn load_ticket(path: &Path) -> Result<Ticket, TicketError> {
    let io = |error: std::io::Error| TicketError::Io(error.to_string());
    let file = File::open(path).map_err(io)?;
    if !file.metadata().map_err(io)?.is_file() {
        return Err(TicketError::Io(format!(
            "the ticket is not a file: {}",
            path.display()
        )));
    }
    let mut bytes = Vec::new();
    file.take(TICKET_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(io)?;
    if bytes.len() as u64 > TICKET_BYTES {
        return Err(TicketError::Form(format!(
            "the ticket file is longer than {TICKET_BYTES} bytes"
        )));
    }
    Ticket::decode(&bytes).map_err(|error| TicketError::Form(error.to_string()))
}
