//! The way from the conversation's channel to the model (contract 59, 6.3, 6.4): the [`Link`]
//! the peer fills when it has made the channel, and the background task that drives the channel
//! once the model has it.
//!
//! The task hands the channel's events to the model in their order, and the model's answers to
//! the channel's thread in theirs. `Channel::reply` returns once its line is in the pipe, which
//! waits while the server does not read; so it is never called on the foreground, and not on an
//! executor's thread either: a thread of the channel holds it, writes the answers one after
//! another, and between its writes gives the task the future of the channel's next event. While
//! an answer waits, no event is read: the events wait in the channel (its bound) and the server's
//! lines in the pipe, so the answers that wait are bounded by the events already handed over.
//! The task itself never waits on the pipe; it takes the model's commands at all times.
//!
//! The model's close (the link's end, or its last answer `Command::Close`) does not wait for the
//! server (contract 59, 5 and 10): when an answer the task handed over is not written yet, the
//! task closes the channel with its closer, which ends the answer that waits at once (its line is
//! not written whole) and every answer after it, the last one too. When every answer is written,
//! the last answer is written only when the pipe takes it at once
//! (`Channel::reply_without_waiting`). Then the thread closes the channel (its `close` joins the
//! channel's reader, which the close has stopped) and ends, and the task with it.
//!
//! A panic of the channel's thread is the channel's end, told with the panic's text
//! (`ChannelEnd::Io`), not the end of the app's own close (`Closed`): the person sees that the
//! channel failed.

use crate::HostMessage;
use futures::{
    FutureExt, SinkExt, StreamExt,
    channel::{mpsc, oneshot},
    future::{self, BoxFuture, Fuse, FusedFuture},
};
use hbs_control_mcp::host::{Channel, ChannelEnd, ChannelError, ChannelEvent, Closer};
use hbs_schema::language::{Language, RawSource};
use hbs_wire::operate::{OperateError, Outcome, RequestId};
use std::any::Any;
use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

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
    /// The conversation's close: answer the request `id` of card `card` with `outcome` as the
    /// channel's last line, then close the channel (the model drops the link after it). The
    /// answer is written when every answer before it is written and the pipe takes it at once.
    Close {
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

/// One answer for the channel.
struct Answer {
    card: u64,
    id: RequestId,
    outcome: Outcome,
}

/// The future of the channel's next event (`Channel::next_event`).
type NextEvent = BoxFuture<'static, Result<ChannelEvent, ChannelError>>;

/// What the task asks of the channel's thread, in its order.
enum Order {
    /// Write this answer (`Channel::reply`: it waits while the server does not read).
    Reply(Answer),
    /// Write the conversation's last answer without waiting (`Channel::reply_without_waiting`).
    Last(Answer),
    /// Give the future of the channel's next event.
    NextEvent(oneshot::Sender<NextEvent>),
}

/// What the channel's thread tells the task.
enum Report {
    /// The answer of card `card` was not written for another cause than the channel's end.
    NotAnswered { card: u64, error: ChannelError },
    /// The channel's close failed.
    CloseFailed(ChannelError),
    /// The thread stopped by a panic while it served the orders, with the panic's text
    /// ([`panic_text`]). It tells this before it closes the channel.
    Stopped(String),
}

/// What the channel's thread does with the orders until they end: [`serve`]. A test gives one
/// that stops by a panic.
type Serve =
    fn(&mut Channel, &std::sync::mpsc::Receiver<Order>, &mpsc::UnboundedSender<Report>, &AtomicU64);

/// The task's way to the channel's thread.
struct Holder {
    orders: std::sync::mpsc::Sender<Order>,
    /// The answers the task ordered (`Order::Reply`).
    ordered: u64,
    /// The answers the thread has written or failed to write.
    written: Arc<AtomicU64>,
}

impl Holder {
    /// Starts the thread that holds `channel`: it writes the answers it is given one after
    /// another, gives the futures of the events between its writes (`serve`), and when the
    /// orders end it closes the channel and ends (dropping `reports`). When the thread cannot be
    /// made, the channel goes with it (it is closed as it is dropped) and the error is the
    /// system's.
    fn start(
        channel: Channel,
        reports: mpsc::UnboundedSender<Report>,
        serve: Serve,
    ) -> std::io::Result<Holder> {
        let (orders, taken) = std::sync::mpsc::channel();
        let written = Arc::new(AtomicU64::new(0));
        let counted = Arc::clone(&written);
        thread::Builder::new()
            .name("hbs_assist operation channel".to_owned())
            .spawn(move || hold(channel, serve, &taken, &reports, &counted))?;
        Ok(Holder {
            orders,
            ordered: 0,
            written,
        })
    }

    /// Hands an order to the thread. A thread that has ended (its reports have ended or end
    /// soon) takes none: the task learns it from the reports.
    fn order(&mut self, order: Order) {
        if matches!(order, Order::Reply(_)) {
            self.ordered += 1;
        }
        let _ = self.orders.send(order);
    }

    /// Whether an answer the task ordered is not written yet: it is being written, perhaps
    /// waiting for the server, or waits behind one.
    fn writing(&self) -> bool {
        self.written.load(Ordering::Acquire) < self.ordered
    }
}

/// The channel's thread: the orders (`serve`), then the channel's close. When `serve` stops by a
/// panic, the thread tells the panic's text before the channel closes, so the task tells that
/// end and not the `Ended(Closed)` the close gives the events; the channel is then dropped,
/// which closes it as the unwinding would have (a failed close has no one to tell: the end told
/// is the panic).
fn hold(
    mut channel: Channel,
    serve: Serve,
    orders: &std::sync::mpsc::Receiver<Order>,
    reports: &mpsc::UnboundedSender<Report>,
    written: &AtomicU64,
) {
    // The channel is not used after a panic but dropped, and the reports and the count are
    // only sent to and added to: no state a panic left half made is read.
    let served = panic::catch_unwind(AssertUnwindSafe(|| {
        serve(&mut channel, orders, reports, written)
    }));
    if let Err(stop) = served {
        // A task that went has no one to tell.
        let _ = reports.unbounded_send(Report::Stopped(panic_text(stop.as_ref())));
        drop(channel);
        return;
    }
    if let Err(error) = channel.close() {
        let _ = reports.unbounded_send(Report::CloseFailed(error));
    }
}

/// The text of a panic: its message as the panic gave it (a `&str` or `String`), else the
/// spelling of what it gave (its `Debug` form). No words of this app's languages are put around
/// it: the panel shows it after `통로가 닫힘: `, as it shows the system's text of a failed close.
fn panic_text(stop: &(dyn Any + Send)) -> String {
    if let Some(text) = stop.downcast_ref::<&str>() {
        (*text).to_owned()
    } else if let Some(text) = stop.downcast_ref::<String>() {
        text.clone()
    } else {
        format!("{stop:?}")
    }
}

/// The orders in their order, until they end ([`Serve`] of the product).
fn serve(
    channel: &mut Channel,
    orders: &std::sync::mpsc::Receiver<Order>,
    reports: &mpsc::UnboundedSender<Report>,
    written: &AtomicU64,
) {
    for order in orders {
        let (card, result) = match order {
            Order::Reply(answer) => {
                let result = channel.reply(&answer.id, &answer.outcome);
                written.fetch_add(1, Ordering::Release);
                (answer.card, result)
            }
            Order::Last(answer) => (
                answer.card,
                channel.reply_without_waiting(&answer.id, &answer.outcome),
            ),
            Order::NextEvent(give) => {
                // A task that went takes no future.
                let _ = give.send(channel.next_event());
                continue;
            }
        };
        match result {
            // The channel's end is its state, which the model has from the events.
            Ok(()) | Err(ChannelError::Ended(_)) => {}
            Err(error) => {
                // A task that went has no one to tell.
                let _ = reports.unbounded_send(Report::NotAnswered { card, error });
            }
        }
    }
}

/// Closes the channel when the task goes, also when the task is dropped while an answer waits
/// (the executor dropped it): that answer then ends and the thread closes the channel. After
/// the thread's own close it closes nothing more.
struct Closing(Closer);

impl Drop for Closing {
    fn drop(&mut self) {
        // The channel is closed for its answers and events whatever the stop's call gives;
        // there is no one to tell.
        let _ = self.0.close();
    }
}

/// Drives `channel` until the model's close: hands its events to `deliveries` and the answers
/// to the channel's thread. Then the thread closes the channel and the task ends with it; a
/// failed close is the channel's end, and so is a panic of the thread.
pub(crate) async fn drive(
    channel: Channel,
    commands: mpsc::UnboundedReceiver<Command>,
    deliveries: mpsc::Sender<Delivery>,
) {
    drive_with(channel, commands, deliveries, serve).await;
}

/// [`drive`], with the channel's thread serving the orders by `serve`.
async fn drive_with(
    channel: Channel,
    mut commands: mpsc::UnboundedReceiver<Command>,
    mut deliveries: mpsc::Sender<Delivery>,
    serve: Serve,
) {
    let closing = Closing(channel.closer());
    let (told, mut reports) = mpsc::unbounded();
    let mut holder = match Holder::start(channel, told, serve) {
        Ok(holder) => Some(holder),
        // The thread was not made; the channel went with it and is closed. The system's
        // failure is told by its text, as a failed close is.
        Err(error) => {
            let end = ChannelEnd::Io(error.to_string());
            let _ = deliveries
                .send(Delivery::Event(ChannelEvent::Ended(end)))
                .await;
            return;
        }
    };
    // The future of the next event, once the thread has given it, and the ask for it.
    let mut event: Option<NextEvent> = None;
    let mut asked: Fuse<oneshot::Receiver<NextEvent>> = Fuse::terminated();
    let mut ended = false;
    loop {
        if let Some(holder) = holder.as_mut()
            && !ended
            && event.is_none()
            && asked.is_terminated()
        {
            let (give, given) = oneshot::channel();
            holder.order(Order::NextEvent(give));
            asked = given.fuse();
        }
        let next = match event.as_mut() {
            Some(next) => next.left_future(),
            None => future::pending().right_future(),
        };
        let command = if holder.is_some() {
            commands.next().left_future()
        } else {
            future::pending().right_future()
        };
        let mut close = None;
        futures::select_biased! {
            report = reports.next() => match report {
                Some(Report::NotAnswered { card, error }) => {
                    if deliveries.send(Delivery::NotAnswered { card, error }).await.is_err() {
                        // The model went: it has no one to answer.
                        close = Some(None);
                    }
                }
                Some(Report::CloseFailed(error)) => {
                    let end = ended_by(error);
                    // A model that went has no one to tell.
                    let _ = deliveries.send(Delivery::Event(ChannelEvent::Ended(end))).await;
                }
                // The thread stopped by a panic (before the model's close or in it): that is
                // the channel's end, with the panic's text, as a failed close is. The thread
                // told it before it closed the channel, so the close's `Ended(Closed)` is not
                // handed over first; no event or answer goes after it.
                Some(Report::Stopped(text)) => {
                    holder = None;
                    event = None;
                    asked = Fuse::terminated();
                    let end = ChannelEvent::Ended(ChannelEnd::Io(text));
                    // A model that went has no one to tell.
                    let _ = deliveries.send(Delivery::Event(end)).await;
                }
                // The thread has ended. Its orders end only with the holder (the model's close
                // or a task that went), and a panic while it serves them is told first
                // (`Report::Stopped`): the end is the one already handed over or the model's.
                None => break,
            },
            command = command.fuse() => match command {
                // An ended channel writes no answer.
                Some(Command::Reply { .. }) if ended => {}
                Some(Command::Reply { card, id, outcome }) => {
                    if let Some(holder) = holder.as_mut() {
                        holder.order(Order::Reply(Answer { card, id, outcome }));
                    }
                }
                Some(Command::Close { card, id, outcome }) => {
                    close = Some(Some(Answer { card, id, outcome }));
                }
                None => close = Some(None),
            },
            given = asked => {
                // A thread that went gives none: its reports end.
                if let Ok(next) = given
                    && holder.is_some()
                {
                    event = Some(next);
                }
            },
            got = next.fuse() => {
                event = None;
                match got {
                    Ok(got) => {
                        ended = matches!(got, ChannelEvent::Ended(_));
                        if deliveries.send(Delivery::Event(got)).await.is_err() {
                            // The model went: it has no one to answer.
                            close = Some(None);
                        }
                    }
                    Err(_) => ended = true,
                }
            },
        }
        if let Some(last) = close
            && let Some(holder) = holder.take()
        {
            // No event is handed over after the model's close.
            event = None;
            asked = Fuse::terminated();
            if let Err(error) = close_with(holder, last, &closing.0) {
                let end = ended_by(error);
                let _ = deliveries
                    .send(Delivery::Event(ChannelEvent::Ended(end)))
                    .await;
            }
        }
    }
}

/// The model's close, with its last answer when it gave one, without waiting for the server:
/// when an answer is not written yet the closer closes the channel (the answer that waits ends,
/// no answer after it is written); else the last answer goes as the channel's last line, one
/// the pipe takes at once or not at all. The orders end: the thread closes the channel. `Err`
/// when the closer's stop could not be told (the system's text).
fn close_with(
    mut holder: Holder,
    last: Option<Answer>,
    closer: &Closer,
) -> Result<(), ChannelError> {
    if holder.writing() {
        return closer.close();
    }
    if let Some(answer) = last {
        holder.order(Order::Last(answer));
    }
    Ok(())
}

/// The words of a channel error for the screen in `lang` (`ux.md` 1 and 13.1, package UXR-FIN):
/// the system's text of a failed call after the operating system's raw marker; an ended channel
/// in this app's words (`ux.md` 3: `통로가 닫힘`, `통로 인증 실패`, `통로 규약 오류 {name}`); an
/// answer the codec would not write by the codec's words, which are the engine side's prose
/// (the named limit, `ux.md` 13.4), after the engine's raw marker.
pub(crate) fn channel_error_in(lang: Language, error: &ChannelError) -> String {
    match error {
        ChannelError::Io(text) => RawSource::Os.marked_in(lang, text),
        ChannelError::Ended(end) => channel_end_in(lang, end),
        ChannelError::Unwritable(cause) => codec_text_in(lang, cause),
    }
}

/// The words of a channel's end in `lang`, as the conversation's panel says them (package
/// UXR-FIN2: the panel's line under its head reads these, the system's text of a failed pipe
/// after the operating system's raw marker).
pub fn channel_end_in(lang: Language, end: &ChannelEnd) -> String {
    let closed = lang.label("channel closed", "통로가 닫힘");
    match end {
        ChannelEnd::Closed => closed.to_owned(),
        ChannelEnd::TicketRefused => lang
            .label("channel authentication failed", "통로 인증 실패")
            .to_owned(),
        ChannelEnd::Protocol(name) => hbs_schema::human_format!(
            lang,
            "channel protocol error {name}",
            "통로 규약 오류 {name}"
        ),
        ChannelEnd::Io(text) => format!("{closed}: {}", RawSource::Os.marked_in(lang, text)),
    }
}

/// The codec's words for a value it would not write (an answer, the channel's ticket), after
/// the engine's raw marker: the codec (`hbs_wire`) writes them in English only (the named
/// limit, `ux.md` 13.4).
pub(crate) fn codec_text_in(lang: Language, cause: &OperateError) -> String {
    RawSource::Engine.marked_in(lang, &cause.to_string())
}

/// The end of a channel whose close failed: the system's text of a failed call, or the end the
/// channel had already met. A close writes no answer, so it is never refused by the codec; were
/// it, the codec's words name a line not in the contract's form, which is the protocol's end.
fn ended_by(error: ChannelError) -> ChannelEnd {
    match error {
        ChannelError::Io(text) => ChannelEnd::Io(text),
        ChannelError::Ended(end) => end,
        ChannelError::Unwritable(cause) => ChannelEnd::Protocol(cause.to_string()),
    }
}

#[cfg(test)]
mod tests;
