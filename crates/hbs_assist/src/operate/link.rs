//! The way from the conversation's channel to the model (contract 59, 6.3, 6.4): the [`Link`]
//! the peer fills when it has made the channel, and the background task that owns the channel
//! once the model has it.
//!
//! The task reads the channel's events and hands them to the model in their order, and writes
//! the model's answers in theirs. `Channel::reply` returns once its line is in the pipe, which
//! waits while the server does not read; so it is never called on the foreground. While an
//! answer waits, the task reads no event: the events wait in the channel (its bound) and the
//! server's lines in the pipe, so the answers that wait are bounded by the events already
//! handed over. A waiting answer ends when its line is written or when the pipe ends (the
//! server ends with the agent the conversation's close ends); the close the model asks for
//! comes after it (`Channel::close` takes the channel, which the answer borrows).

use crate::HostMessage;
use futures::{
    FutureExt, SinkExt, StreamExt,
    channel::{mpsc, oneshot},
    future,
};
use hbs_control_mcp::host::{Channel, ChannelEnd, ChannelError, ChannelEvent};
use hbs_wire::operate::{Outcome, RequestId};

/// The events the task hands over at most before the model has taken them.
pub(crate) const DELIVERIES: usize = 16;

/// The conversation's channel, once the peer has made it, or why it could not
/// (`ChannelState::Unavailable`). [`crate::Assist::attach_operations`] takes it.
pub struct Link(oneshot::Receiver<Result<Channel, HostMessage>>);

impl Link {
    /// A link to a channel already made (one made outside the peer, as a test makes it).
    pub fn ready(channel: Channel) -> Link {
        let (sender, link) = Link::pair();
        sender.send(Ok(channel));
        link
    }

    /// The link the peer fills while it opens the conversation.
    pub(crate) fn pair() -> (LinkSender, Link) {
        let (sender, receiver) = oneshot::channel();
        (LinkSender(sender), Link(receiver))
    }

    /// What the peer sent; `None` when it sent nothing (the conversation did not open).
    pub(crate) async fn opened(self) -> Option<Result<Channel, HostMessage>> {
        self.0.await.ok()
    }
}

/// The peer's end of a [`Link`].
pub(crate) struct LinkSender(oneshot::Sender<Result<Channel, HostMessage>>);

impl LinkSender {
    /// Sends the channel or why there is none. A model that no longer waits drops the link;
    /// the channel then comes back here and is closed when it is dropped.
    pub(crate) fn send(self, opened: Result<Channel, HostMessage>) {
        if let Err(Ok(channel)) = self.0.send(opened) {
            // `Channel`'s drop closes it the same way; there is no one to tell.
            let _ = channel.close();
        }
    }
}

/// What the model asks of the task.
pub(crate) enum Command {
    /// Answer the request `id` of card `card` with `outcome`.
    Reply {
        card: u64,
        id: RequestId,
        outcome: Outcome,
    },
}

/// What the task hands to the model.
#[derive(Debug)]
pub(crate) enum Delivery {
    /// One event of the channel, in the order it came.
    Event(ChannelEvent),
    /// The answer of card `card` was not written (the channel had not ended): the system's
    /// text, or why the codec does not write it.
    NotAnswered { card: u64, error: ChannelError },
}

/// Owns `channel` until `commands` ends: hands its events to `deliveries` and writes the answers.
/// Then it closes the channel; a failed close is the channel's end.
pub(crate) async fn drive(
    mut channel: Channel,
    mut commands: mpsc::UnboundedReceiver<Command>,
    mut deliveries: mpsc::Sender<Delivery>,
) {
    let mut ended = false;
    loop {
        // A future for each turn of the loop: the one polled last is the one the channel wakes.
        let event = if ended {
            future::pending().boxed()
        } else {
            channel.next_event()
        };
        futures::select_biased! {
            command = commands.next() => match command {
                Some(Command::Reply { card, id, outcome }) => match channel.reply(&id, &outcome) {
                    // The channel's end is its state, which the model has from the events.
                    Ok(()) | Err(ChannelError::Ended(_)) => {}
                    Err(error) => {
                        if deliveries.send(Delivery::NotAnswered { card, error }).await.is_err() {
                            break;
                        }
                    }
                },
                None => break,
            },
            event = event.fuse() => match event {
                Ok(event) => {
                    ended = matches!(event, ChannelEvent::Ended(_));
                    if deliveries.send(Delivery::Event(event)).await.is_err() {
                        break;
                    }
                }
                Err(_) => ended = true,
            },
        }
    }
    if let Err(error) = channel.close() {
        let end = ChannelEnd::Io(system_text(&error));
        // A model that went has no one to tell.
        let _ = deliveries
            .send(Delivery::Event(ChannelEvent::Ended(end)))
            .await;
    }
}

/// The words of a channel error for the screen (`ux.md` 1, the system's text): the system's
/// text of a failed call as the system wrote it, else the spelling of what the channel says
/// (its `Debug` form: no words of this app's languages are put around it).
pub(crate) fn system_text(error: &ChannelError) -> String {
    match error {
        ChannelError::Io(text) => text.clone(),
        ChannelError::Ended(end) => format!("{end:?}"),
        ChannelError::Unwritable(cause) => format!("{cause:?}"),
    }
}
