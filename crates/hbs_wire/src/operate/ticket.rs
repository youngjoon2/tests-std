//! The ticket file of one conversation (contract 59, 6.2): one UTF-8 JSON object on one line
//! and one LF, the members `ticket_version`, `pipe` and `secret` in that order, no white space.

use super::{OperateError, PIPE_HEX_LEN, PIPE_PREFIX, SECRET_HEX_LEN, TICKET_VERSION, Ticket};
use crate::WireError;
use crate::json::{self, Fields};

/// The members of the ticket, in the order of 6.2.
const MEMBERS: [&str; 3] = ["ticket_version", "pipe", "secret"];

/// Whether `text` is `len` lowercase hex digits.
pub(super) fn is_lower_hex(text: &str, len: usize) -> bool {
    text.len() == len
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Whether `pipe` is `PIPE_PREFIX` and `PIPE_HEX_LEN` lowercase hex digits.
fn is_pipe_name(pipe: &str) -> bool {
    pipe.strip_prefix(PIPE_PREFIX)
        .is_some_and(|random| is_lower_hex(random, PIPE_HEX_LEN))
}

impl Ticket {
    /// The ticket file's bytes (6.2), its LF included. A pipe name or a secret not of the
    /// contract's form is not written (`Unencodable`): the reader would refuse it.
    pub fn encode(&self) -> Result<Vec<u8>, OperateError> {
        if !is_pipe_name(&self.pipe) {
            return Err(unencodable(
                "the pipe name is not \\\\.\\pipe\\hbstudio-operate-<32 lowercase hex>",
            ));
        }
        if !is_lower_hex(&self.secret, SECRET_HEX_LEN) {
            return Err(unencodable("the secret is not 64 lowercase hex digits"));
        }
        let mut text = json::object(|out| {
            out.number(MEMBERS[0], TICKET_VERSION);
            out.string(MEMBERS[1], &self.pipe);
            out.string(MEMBERS[2], &self.secret);
            Ok(())
        })?;
        text.push('\n');
        Ok(text.into_bytes())
    }

    /// Reads a ticket file. In this order: not UTF-8 or not one JSON object, or a key twice
    /// (`Wire`); a version other than `TICKET_VERSION` (`TicketVersion`, before any other
    /// member is looked at: another version may hold other members); a member 6.2 does not
    /// hold (`UnknownMember`); a member missing or of the wrong type, a pipe name that is not
    /// `PIPE_PREFIX` and 32 lowercase hex digits, a secret that is not 64 (`Wire`, the field
    /// named); and last any other form than the one line `encode` writes (`NotCanonical`).
    pub fn decode(bytes: &[u8]) -> Result<Ticket, OperateError> {
        let text = std::str::from_utf8(bytes).map_err(|_| WireError::NotObject)?;
        let node = json::read(text)?;
        let mut fields = Fields::root(&node)?;
        let version = fields.u64(MEMBERS[0])?;
        if version != u64::from(TICKET_VERSION) {
            return Err(OperateError::TicketVersion(version));
        }
        let pipe = fields.opt(MEMBERS[1]);
        let secret = fields.opt(MEMBERS[2]);
        if let Some(unknown) = fields.finish().into_iter().next() {
            return Err(OperateError::UnknownMember(unknown));
        }
        let pipe = pipe
            .ok_or(WireError::Missing { field: "pipe" })?
            .string("pipe")?;
        if !is_pipe_name(&pipe) {
            return Err(WireError::WrongType { field: "pipe" }.into());
        }
        let secret = secret
            .ok_or(WireError::Missing { field: "secret" })?
            .string("secret")?;
        if !is_lower_hex(&secret, SECRET_HEX_LEN) {
            return Err(WireError::WrongType { field: "secret" }.into());
        }
        let ticket = Ticket { pipe, secret };
        if ticket.encode()? != bytes {
            return Err(OperateError::NotCanonical);
        }
        Ok(ticket)
    }
}

fn unencodable(detail: &str) -> OperateError {
    WireError::Unencodable {
        detail: detail.to_owned(),
    }
    .into()
}
