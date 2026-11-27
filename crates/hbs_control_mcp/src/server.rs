//! The stdio MCP server (contract 59, 6.3 to 6.5): joins the conversation's pipe, greets the app,
//! answers the MCP handshake and `tools/list` from the operation table, and carries each
//! `tools/call` to the app.

use crate::TicketError;
use hbs_wire::operate::Ticket;
use std::io::{BufRead, Write};

/// Why the server stopped other than at the end of its input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServeError {
    /// The server of this contract is not written yet (package M).
    NotInThisStage,
    /// Reading the MCP input or writing the output failed: the system's text.
    Io(String),
}

impl std::fmt::Display for ServeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServeError::NotInThisStage => f.write_str("not in this stage"),
            ServeError::Io(text) => f.write_str(text),
        }
    }
}

impl std::error::Error for ServeError {}

/// Serves one conversation's operation tools on `input` and `output` until `input` ends.
/// `diagnostics` takes the server's own lines (stderr). A ticket that could not be read makes
/// the MCP handshake fail with its cause.
pub fn serve(
    _ticket: Result<Ticket, TicketError>,
    _input: impl BufRead,
    _output: impl Write,
    _diagnostics: impl Write,
) -> Result<(), ServeError> {
    Err(ServeError::NotInThisStage)
}
