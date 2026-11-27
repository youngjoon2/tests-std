//! The app's end of one conversation's operation channel (contract 59, 6.2 to 6.4): the named
//! pipe the app makes (this user only, remote clients refused, one instance), the ticket that
//! names it, and the messages the server sends. Owned by `hbs_assist`, one per conversation.
//! Reads run on a background thread; the model polls [`Channel::next_event`] on its executor.

use futures::future::BoxFuture;
use hbs_wire::operate::{Operation, Outcome, RequestId, Ticket};

/// One conversation's channel. Made by [`Channel::open`]; closing it closes the pipe.
pub struct Channel {
    _private: (),
}

/// What the app reads from the channel, in the order it arrived.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChannelEvent {
    /// The server greeted with the ticket's secret and the app's protocol.
    Connected { server_version: String },
    /// One operation the agent asks for. The app answers it with [`Channel::reply`].
    Request { id: RequestId, operation: Operation },
    /// The agent cancelled the request `id` (`operate.withdraw`).
    Withdrawn { id: RequestId },
    /// The channel ended; no event follows.
    Ended(ChannelEnd),
}

/// Why the channel ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChannelEnd {
    /// The server closed its end, or the app closed the channel.
    Closed,
    /// The greeting's secret was not the ticket's (`ticket_refused`): the app closed the pipe.
    TicketRefused,
    /// The first message was refused for its form (6.3: `hello_required` before a greeting,
    /// `protocol_unsupported` for another protocol; the app closed the pipe), or a later line is
    /// not this contract's message (a bounded excerpt as received).
    Protocol(String),
    /// The pipe failed: the system's text.
    Io(String),
}

/// Why the channel could not be made or written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChannelError {
    /// The pipe of this contract is not written yet (package M).
    NotInThisStage,
    /// The channel has ended.
    Ended(ChannelEnd),
    /// A system call failed: its text.
    Io(String),
}

impl Channel {
    /// Makes the pipe of a new conversation with a new random name and secret, and the ticket
    /// that names them. The caller writes the ticket into the conversation folder (`hbs_agent`).
    pub fn open() -> Result<(Channel, Ticket), ChannelError> {
        Err(ChannelError::NotInThisStage)
    }

    /// The next event of the channel.
    pub fn next_event(&mut self) -> BoxFuture<'static, Result<ChannelEvent, ChannelError>> {
        Box::pin(futures::future::ready(Err(ChannelError::NotInThisStage)))
    }

    /// Answers the request `request` with `outcome` (6.4).
    pub fn reply(&self, _request: &RequestId, _outcome: &Outcome) -> Result<(), ChannelError> {
        Err(ChannelError::NotInThisStage)
    }

    /// Closes the pipe; the server's next read ends.
    pub fn close(self) -> Result<(), ChannelError> {
        Err(ChannelError::NotInThisStage)
    }
}
