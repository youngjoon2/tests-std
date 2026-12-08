//! The intake of bundle B (`hbs_cli.md` 21.3, OD-71 (a)): what the host makes of the messages
//! one connection receives, against one registry. It sits beside the link (`crate::link`) and
//! knows nothing of how the simulator was launched; in stage 3 it moves with the link to
//! `hbs_link` unchanged.
//!
//! - The receive classification of the connection ([`classify`]), built from
//!   `hbs_wire::device::Method::parse` and `class()` (annex C 3.2.2): `device.event` is
//!   `Normal`, `device.session_event` has places of its own (SE1, `hbs_link.md`), everything else
//!   is `Lossy`.
//! - What a received message is to the host ([`received`]): a stream message, a `log`, a
//!   request of the adapter, or another message.
//! - The subscription table of the connection ([`Subscriptions`]): subscription id, stream, the
//!   event reading its items are read against, and the credit left (B3, B6 to B9).
//! - A `device.event` read in the steps 1 to 5 of 21.3 ([`Subscriptions::take`]), and the checks
//!   1 to 3 alone while no engine takes it ([`Subscriptions::passed`]): on the abort path, and
//!   before the engine runs or after it completed, where the messages that fail a check are
//!   counted by it ([`Unserved`], 21.9 item 5).
//!
//! The wire's member names are `hbs_wire`'s (design 11 rule 5), none is written here: the text
//! of each item as received, and which unknown members are an item's and which the message's
//! (21.3 items 4 and 5), are what `hbs_wire::device::event_from_wire` gives (`hbs_wire.md` 23,
//! the stage-wide review's arch-1).

use crate::ReadingDeclaration as Reading;
use hbs_engine::resources::SessionSerial;
use hbs_engine::{ItemIn, StreamBatch, StreamItem};
use hbs_record::version7::SessionWord;
use hbs_record::{LineThrough, StreamRef};
use hbs_rpc::{Id, Intake, Message, MessageKind, RawValue};
use hbs_schema::{ClockName, Detail, Nanos, UnitTable};
use hbs_wire::Known;
use hbs_wire::device::{
    Body, Direction, EventItem, Log, MessageClass, Method, ReceivedEvent, data_from_wire,
    event_from_wire,
};
use hbs_wire::session::SessionEvent;

use crate::why::Why;
use crate::{SESSION_EVENT_BUDGET, STREAM_BUDGET, STREAM_CREDIT};

/// The envelope member of a request's or a notification's body (JSON-RPC 2.0, `hbs_rpc`'s
/// vocabulary).
const PARAMS: &str = "params";

/// The receive classification of a device connection (`hbs_cli.md` 21.3, "받는 분류"; it
/// replaces the stage-1 table of 6.4). A notification of the adapter whose method's class is
/// `Normal` is `Normal` only when it is `device.event` (`hbs_wire.md` 17.1, "credit 안에서,
/// B8"). This simulation connection is not a conformance tunnel. Everything else is `Lossy`:
/// `log` (its class), a name
/// `Method::parse` does not know, a name of the host's side (whatever its class: `device.safe`
/// is urgent to send, not to receive), and every request of the adapter. No message is
/// received as `Urgent`: bundles A and B have none from the adapter.
pub fn classify(message: &Message) -> Intake {
    match &message.kind {
        MessageKind::Notification { method } => match Method::parse(method) {
            Some(method)
                if method == Method::DeviceEvent
                    && method.direction() == Direction::AdapterToHost
                    && method.class() == MessageClass::Normal =>
            {
                Intake::Normal
            }
            Some(Method::DeviceSessionEvent) => Intake::Budgeted {
                places: SESSION_EVENT_BUDGET,
            },
            _ => Intake::Lossy,
        },
        MessageKind::Request { .. } | MessageKind::Response { .. } => Intake::Lossy,
    }
}

/// What a message the simulator sent on its own is to the host (`hbs_cli.md` 21.3, 21.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Received {
    /// A `device.event` notification.
    Stream,
    /// A `device.session_event` notification.
    SessionEvent,
    /// A `log` notification: its level as received and its text.
    Log { level: String, text: String },
    /// A request of the adapter (a message with an `id`, bundle D): answered `unsupported`.
    Request(Id),
    /// Any other message: another notification, or a `log` that does not read as one.
    Other,
}

/// What `message` is to the host. A `log` whose body does not read (a member missing or of
/// another type) is another message (21.5); a member it does not know does not make it one.
pub fn received(message: &Message) -> Received {
    match &message.kind {
        MessageKind::Request { id, .. } => Received::Request(id.clone()),
        MessageKind::Notification { method } => match Method::parse(method) {
            Some(Method::DeviceEvent) => Received::Stream,
            Some(Method::DeviceSessionEvent) => Received::SessionEvent,
            Some(Method::Log) => match message.field(PARAMS).map(Log::decode) {
                Some(Ok(log)) => Received::Log {
                    level: match log.value.level {
                        Known::Known(level) => level.as_str().to_owned(),
                        Known::Unrecognized(spelling) => spelling,
                    },
                    text: log.value.text,
                },
                Some(Err(_)) | None => Received::Other,
            },
            _ => Received::Other,
        },
        // `hbs_rpc` hands a reply to its request, never as a message.
        MessageKind::Response { .. } => Received::Other,
    }
}

/// A session of the connection that may still send its event.
#[derive(Clone, Debug)]
struct Waiting {
    session: SessionSerial,
    device: String,
    /// Its start was answered.
    started: bool,
}

/// The sessions of one connection that may still send their one event (SE3, `hbs_link.md`,
/// "P3-C2A"): started on it, not known to have ended, no event received.
#[derive(Clone, Debug, Default)]
pub struct Sessions {
    waiting: Vec<Waiting>,
}

/// A `device.session_event` the host read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionTaken {
    /// The event of a session that waits. `fault`: it does not read as one (`event_gap`,
    /// `not_understood`), and the session is `unknown`.
    Event {
        session: SessionSerial,
        state: SessionWord,
        fault: Option<Detail>,
        /// The instant of the run clock it carries.
        instant: Option<Nanos>,
        /// The text of the received `params`.
        raw: String,
    },
    /// No waiting session's event: the port is lost (SE4).
    Lost(Why),
}

impl Sessions {
    /// [`SESSION_EVENT_BUDGET`] sessions wait: one more is not started (SE5).
    pub fn full(&self) -> bool {
        self.waiting.len() >= SESSION_EVENT_BUDGET
    }

    /// No session of the connection may send an event.
    pub fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }

    /// The start of `session` on `device` is written.
    pub(crate) fn starting(&mut self, session: SessionSerial, device: String) {
        self.waiting.push(Waiting {
            session,
            device,
            started: false,
        });
    }

    /// An answer left `session` running, or not known (`may_run`), or ended.
    pub(crate) fn answered(&mut self, session: SessionSerial, may_run: bool) {
        if !may_run {
            self.waiting.retain(|row| row.session != session);
        }
        for row in &mut self.waiting {
            row.started |= row.session == session;
        }
    }

    /// A `device.session_event` as received.
    pub fn take(&mut self, message: &Message, run_clock: ClockName) -> SessionTaken {
        let params = message.field(PARAMS);
        let raw = params.map_or(message.raw(), RawValue::get).to_owned();
        let Some(Ok(read)) = params.map(SessionEvent::decode) else {
            return SessionTaken::Lost(Why::NotUnderstood(raw));
        };
        let event = read.value;
        let Some(at) = self.waiting.iter().position(|row| {
            row.started && row.device == event.device && row.session.as_text() == event.session_id
        }) else {
            return SessionTaken::Lost(Why::NotUnderstood(raw));
        };
        let session = self.waiting.remove(at).session;
        let fault = |kind: &str| {
            Some(Detail {
                kind: kind.to_owned(),
                text: Some(raw.clone()),
            })
        };
        let said = match &event.state {
            Known::Known(state) => SessionWord::parse(state.as_str()),
            Known::Unrecognized(_) => None,
        }
        .filter(|state| *state != SessionWord::Running && read.unknown_fields.is_empty());
        let (state, fault) = match said {
            _ if event.seq != 1 => (SessionWord::Unknown, fault("event_gap")),
            Some(state) => (state, None),
            None => (SessionWord::Unknown, fault("not_understood")),
        };
        SessionTaken::Event {
            session,
            state,
            fault,
            instant: (event.clock == Known::Known(run_clock)).then_some(event.t.latest),
            raw,
        }
    }
}

/// One row of the subscription table.
#[derive(Clone, Debug)]
struct Subscription {
    /// The id the adapter chose (B2).
    id: String,
    stream: StreamRef,
    /// The event reading whose items the subscription carries: the subscribed event reading,
    /// or the reading a subscribed stream records (`Stream::records`, `hbs_engine.md` 16.1).
    /// `None` for a stream that records none: no item of it is understood.
    reading: Option<Reading>,
    /// The credit left (B6, B7).
    credit: u64,
}

/// The subscription table of one connection (`hbs_cli.md` 21.3): a row from the `done` answer
/// of `device.subscribe` to the end of the run (B3), the credit starting at
/// [`STREAM_CREDIT`].
#[derive(Clone, Debug, Default)]
pub struct Subscriptions {
    rows: Vec<Subscription>,
}

/// A `device.event` read in the steps 1 to 5 of `hbs_cli.md` 21.3.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Taken {
    /// The message for the engine, one credit of its subscription used.
    Message {
        /// The subscription to give the credit back to once the engine's lines are appended.
        subscription: String,
        stream: StreamRef,
        batch: StreamBatch,
        /// The instant of the run clock the message carries (21.2): the watermark handed over
        /// as understood when it is on the run clock, else the latest late bound of the items
        /// understood on the run clock; `None` when it carries neither.
        instant: Option<Nanos>,
        /// The text of the received `params`, the text of the detail if the message cannot be
        /// used (S2-C decisions 40 item 4).
        raw: String,
    },
    /// The port is lost: the message does not read (`not_understood`), names a subscription the
    /// table does not hold (`subscription_unknown`) or one with no credit left
    /// (`credit_exceeded`, B9). Nothing of it is evidence.
    Lost(Why),
}

/// Which of the checks 1 to 3 of `hbs_cli.md` 21.3 a `device.event` did not pass, with the text
/// the detail of a lost port holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unpassed {
    /// 1: it does not read as `hbs_wire::device::Event`: the text of its `params` (of the whole
    /// message when it has none).
    Unread(String),
    /// 2: its subscription is not in the table: the subscription as received.
    Unknown(String),
    /// 3: its subscription has no credit left: the subscription.
    Uncredited(String),
}

impl Unpassed {
    /// Why the port is lost for it while the engine runs (21.3 items 1 to 3, 21.6).
    pub fn why(self) -> Why {
        match self {
            Unpassed::Unread(text) => Why::NotUnderstood(text),
            Unpassed::Unknown(subscription) => Why::SubscriptionUnknown(subscription),
            Unpassed::Uncredited(subscription) => Why::CreditExceeded(subscription),
        }
    }
}

/// The `device.event` messages that came while the engine did not run (before it starts, and
/// while the session ends after it completed) and did not pass the checks 1 to 3, by the check
/// (`hbs_cli.md` 21.9 item 5; S2-C decisions 51, C7). They go to no engine and no record: the
/// counts are said on the error stream at the end of the session.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Unserved {
    /// Check 1.
    pub unread: u64,
    /// Check 2.
    pub unknown: u64,
    /// Check 3.
    pub uncredited: u64,
}

impl Unserved {
    /// Counts one message that did not pass `unpassed`.
    pub fn count(&mut self, unpassed: &Unpassed) {
        let counter = match unpassed {
            Unpassed::Unread(_) => &mut self.unread,
            Unpassed::Unknown(_) => &mut self.unknown,
            Unpassed::Uncredited(_) => &mut self.uncredited,
        };
        *counter = counter.saturating_add(1);
    }
}

impl Subscriptions {
    /// No subscription was answered `done` on the connection.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The connection holds [`STREAM_BUDGET`] subscriptions: one more is refused before it is
    /// sent (B8).
    pub fn full(&self) -> bool {
        self.rows.len() >= STREAM_BUDGET
    }

    /// The adapter already gave this subscription id on the connection (B2).
    pub fn knows(&self, id: &str) -> bool {
        self.rows.iter().any(|row| row.id == id)
    }

    /// The row of a `done` subscription.
    pub fn add(&mut self, id: String, stream: StreamRef, reading: Option<Reading>) {
        self.rows.push(Subscription {
            id,
            stream,
            reading,
            credit: STREAM_CREDIT,
        });
    }

    /// The subscription id of `stream`.
    pub fn of(&self, stream: StreamRef) -> Option<&str> {
        self.rows
            .iter()
            .find(|row| row.stream == stream)
            .map(|row| row.id.as_str())
    }

    /// A `device.credit` of [`STREAM_CREDIT`] went out for `id` (21.3 item 7).
    pub fn credited(&mut self, id: &str) {
        if let Some(row) = self.rows.iter_mut().find(|row| row.id == id) {
            row.credit = row.credit.saturating_add(STREAM_CREDIT);
        }
    }

    /// The row of the subscription `id`, with credit left: checks 2 and 3 of 21.3.
    fn credited_row(&mut self, id: &str) -> Result<&mut Subscription, Unpassed> {
        let Some(row) = self.rows.iter_mut().find(|row| row.id == id) else {
            return Err(Unpassed::Unknown(id.to_owned()));
        };
        if row.credit == 0 {
            return Err(Unpassed::Uncredited(id.to_owned()));
        }
        Ok(row)
    }

    /// A `device.event` read in the steps 1 to 5 of `hbs_cli.md` 21.3: decoded (1), its
    /// subscription in the table (2) with credit left (3), one credit used and each item read
    /// against the subscription's event reading (4), the watermark handed over as understood
    /// or as raw (5). `units` is the registry's unit table, `run_clock` the clock of the run.
    pub fn take(&mut self, message: &Message, units: &UnitTable, run_clock: ClockName) -> Taken {
        let (event, params) = match decoded(message) {
            Ok(decoded) => decoded,
            Err(unpassed) => return Taken::Lost(unpassed.why()),
        };
        let raw = params.get().to_owned();
        let row = match self.credited_row(&event.subscription) {
            Ok(row) => row,
            Err(unpassed) => return Taken::Lost(unpassed.why()),
        };
        row.credit -= 1;
        // A member this version does not know outside the items: nothing of the message is
        // understood, not even its watermark (21.3 item 5).
        let foreign = !event.unknown_fields.is_empty();
        let items: Vec<ItemIn> = event
            .items
            .iter()
            .map(|received| {
                let taken = if foreign || !received.unknown_fields.is_empty() {
                    None
                } else {
                    understood(&received.item, row.reading.as_ref(), units)
                };
                match taken {
                    Some(item) => ItemIn::Understood(item),
                    None => ItemIn::Raw(received.text.get().to_owned()),
                }
            })
            .collect();
        let through = event.through.as_ref().map(|through| {
            let ns = Nanos(through.ns);
            match &through.clock {
                Known::Known(clock) if !foreign => LineThrough::Understood { ns, clock: *clock },
                Known::Known(clock) => LineThrough::Raw {
                    ns,
                    clock: clock.as_str().to_owned(),
                },
                Known::Unrecognized(spelling) => LineThrough::Raw {
                    ns,
                    clock: spelling.clone(),
                },
            }
        });
        let instant = match &through {
            Some(LineThrough::Understood { ns, clock }) if *clock == run_clock => Some(*ns),
            _ => items
                .iter()
                .filter_map(|item| match item {
                    ItemIn::Understood(item) if item.clock == run_clock => Some(item.t.latest),
                    ItemIn::Understood(_) | ItemIn::Raw(_) => None,
                })
                .max(),
        };
        Taken::Message {
            subscription: event.subscription,
            stream: row.stream,
            batch: StreamBatch {
                unknown_fields: event.unknown_fields,
                seq: event.seq,
                items,
                through,
            },
            instant,
            raw,
        }
    }

    /// A `device.event` that comes while no engine takes it (`hbs_cli.md` 21.3, "중단 길" item
    /// 2; 21.9 item 5): one that passes the checks 1 to 3 uses one credit and its subscription is
    /// returned, for the host to give the credit back; it goes to no engine. One that does not
    /// pass gets nothing: the check it failed is returned.
    pub fn passed(&mut self, message: &Message) -> Result<String, Unpassed> {
        let (event, _) = decoded(message)?;
        let row = self.credited_row(&event.subscription)?;
        row.credit -= 1;
        Ok(row.id.clone())
    }
}

/// Step 1: the message's `params` read by `hbs_wire::device::event_from_wire` (the rules of
/// `hbs_wire::device::Event`, each item with its text as received), and the params as
/// received. A message that does not read is lost, with the text of its `params` (of the whole
/// message when it has none).
fn decoded(message: &Message) -> Result<(ReceivedEvent, &RawValue), Unpassed> {
    let Some(params) = message.field(PARAMS) else {
        return Err(Unpassed::Unread(message.raw().to_owned()));
    };
    event_from_wire(params)
        .map(|event| (event, params))
        .map_err(|_| Unpassed::Unread(params.get().to_owned()))
}

/// An item understood against `reading` (`hbs_cli.md` 21.3 item 4): its origin and clock
/// spellings this version knows, its origin not above the reading's declared one, its `data`
/// holding every declared field exactly once and nothing else, and every value taken by
/// `data_from_wire` against the field's type. The values in the order received; the interval
/// and the clock as reported. `None` otherwise, and for a subscription whose stream records no
/// reading. An unknown member of the item is seen by the caller.
fn understood(
    item: &EventItem,
    reading: Option<&Reading>,
    units: &UnitTable,
) -> Option<StreamItem> {
    let reading = reading?;
    let Known::Known(origin) = item.origin else {
        return None;
    };
    if !origin.at_most(&reading.origin) {
        return None;
    }
    let Known::Known(clock) = item.clock else {
        return None;
    };
    if item.data.len() != reading.fields.len() {
        return None;
    }
    let mut seen = vec![false; reading.fields.len()];
    let mut values = Vec::with_capacity(item.data.len());
    for (name, raw) in &item.data {
        let index = reading
            .fields
            .iter()
            .position(|field| field.name.as_str() == name)?;
        let (field, was_seen) = reading.fields.get(index).zip(seen.get_mut(index))?;
        if *was_seen {
            return None;
        }
        *was_seen = true;
        values.push((
            field.name.clone(),
            data_from_wire(raw, &field.value_type, units).ok()?,
        ));
    }
    Some(StreamItem {
        values,
        origin,
        t: item.t,
        clock,
    })
}

#[cfg(test)]
mod tests {
    //! The origin ceiling of a stream item (`understood`, review F2, ADR 0059). Mutation caught:
    //! the ceiling compared by `rank`, under which an item a device gave as `computed` (no rank)
    //! passes under any declared origin.

    use hbs_schema::{ClockName, Name, Nanos, Origin, TimeInterval, UnitTable, Value, ValueType};
    use hbs_wire::Known;
    use hbs_wire::device::{EventItem, data_to_wire};

    use super::{Reading, understood};
    use crate::FieldDeclaration;

    fn item(origin: Origin) -> EventItem {
        EventItem {
            t: TimeInterval {
                earliest: Some(Nanos(1)),
                latest: Nanos(1),
            },
            clock: Known::Known(ClockName::Adapter),
            origin: Known::Known(origin),
            data: vec![(
                "count".to_owned(),
                data_to_wire(&Value::Int(3)).unwrap_or_else(|error| panic!("{error:?}")),
            )],
        }
    }

    #[test]
    fn an_item_is_taken_only_under_its_readings_declared_origin() {
        let reading = |origin: Origin| Reading {
            fields: vec![FieldDeclaration {
                name: Name::new("count").unwrap_or_else(|| panic!("a name")),
                value_type: ValueType::Int,
            }],
            origin,
            aggregate: false,
        };
        let units = UnitTable::product();
        let taken = |origin: Origin, declared: Origin| {
            understood(&item(origin), Some(&reading(declared)), &units).is_some()
        };
        assert!(taken(Origin::Measured, Origin::Measured));
        assert!(!taken(Origin::Measured, Origin::Commanded));
        assert!(!taken(Origin::Computed, Origin::Measured));
        assert!(!taken(Origin::Computed, Origin::Unknown));
    }
}
