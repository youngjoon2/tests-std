//! The intake of bundle B (`hbs_cli.md` 21.3, OD-71 (a)): what the host makes of the messages
//! one connection receives, against one registry. It sits beside the link (`crate::link`) and
//! knows nothing of how the simulator was launched; in stage 3 it moves with the link to
//! `hbs_link` unchanged.
//!
//! - The receive classification of the connection ([`classify`]), built from
//!   `hbs_wire::device::Method::parse` and `class()` (annex C 3.2.2): `device.event` is
//!   `Normal`, everything else `Lossy`.
//! - What a received message is to the host ([`received`]): a stream message, a `log`, a
//!   request of the adapter, or another message.
//! - The subscription table of the connection ([`Subscriptions`]): subscription id, stream, the
//!   event reading its items are read against, and the credit left (B3, B6 to B9).
//! - A `device.event` read in the steps 1 to 5 of 21.3 ([`Subscriptions::take`]), and the checks
//!   1 to 3 alone while no engine takes it ([`Subscriptions::passed`]): on the abort path, and
//!   before the engine runs or after it completed, where the messages that fail a check are
//!   counted by it ([`Unserved`], 21.9 item 5).
//!
//! The wire's member names are `hbs_wire`'s (design 11 rule 5). One name is written here: the
//! member of a `device.event` that holds its items, whose paths 21.3 item 5 names (`items.`)
//! and whose elements a raw item is the text of (item 4). `hbs_wire` gives the items typed
//! only, so their texts as received are taken from the message's own `params` (see
//! [`raw_items`]).

use hbs_catalog::Reading;
use hbs_engine::{ItemIn, StreamBatch, StreamItem};
use hbs_record::{LineThrough, StreamRef};
use hbs_rpc::{Id, Intake, Message, MessageKind, RawValue, object_fields};
use hbs_schema::{ClockName, Nanos, UnitTable};
use hbs_wire::Known;
use hbs_wire::device::{
    Body, Direction, Event, EventItem, Log, MessageClass, Method, data_from_wire,
};

use crate::limits::{STREAM_BUDGET, STREAM_CREDIT};
use crate::why::Why;

/// The envelope member of a request's or a notification's body (JSON-RPC 2.0, `hbs_rpc`'s
/// vocabulary).
const PARAMS: &str = "params";

/// The member of a `device.event` that holds its items: the paths of its members this version
/// does not know start with it and a dot (`hbs_cli.md` 21.3 item 5, `hbs_wire.md` 5).
const ITEMS: &str = "items";

/// The receive classification of a device connection (`hbs_cli.md` 21.3, "받는 분류"; it
/// replaces the stage-1 table of 6.4). A notification of the adapter whose method's class is
/// `Normal` is `Normal`: that is `device.event` (`hbs_wire.md` 17.1, "credit 안에서, B8"), which
/// must not be dropped without a word. Everything else is `Lossy`: `log` (its class), a name
/// `Method::parse` does not know, a name of the host's side (whatever its class: `device.safe`
/// is urgent to send, not to receive), and every request of the adapter. No message is
/// received as `Urgent`: bundles A and B have none from the adapter.
pub(crate) fn classify(message: &Message) -> Intake {
    match &message.kind {
        MessageKind::Notification { method } => match Method::parse(method) {
            Some(method)
                if method.direction() == Direction::AdapterToHost
                    && method.class() == MessageClass::Normal =>
            {
                Intake::Normal
            }
            _ => Intake::Lossy,
        },
        MessageKind::Request { .. } | MessageKind::Response { .. } => Intake::Lossy,
    }
}

/// What a message the simulator sent on its own is to the host (`hbs_cli.md` 21.3, 21.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Received {
    /// A `device.event` notification.
    Stream,
    /// A `log` notification: its level as received and its text.
    Log { level: String, text: String },
    /// A request of the adapter (a message with an `id`, bundle D): answered `unsupported`.
    Request(Id),
    /// Any other message: another notification, or a `log` that does not read as one.
    Other,
}

/// What `message` is to the host. A `log` whose body does not read (a member missing or of
/// another type) is another message (21.5); a member it does not know does not make it one.
pub(crate) fn received(message: &Message) -> Received {
    match &message.kind {
        MessageKind::Request { id, .. } => Received::Request(id.clone()),
        MessageKind::Notification { method } => match Method::parse(method) {
            Some(Method::DeviceEvent) => Received::Stream,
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
pub(crate) struct Subscriptions {
    rows: Vec<Subscription>,
}

/// A `device.event` read in the steps 1 to 5 of `hbs_cli.md` 21.3.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Taken {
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
pub(crate) enum Unpassed {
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
    pub(crate) fn why(self) -> Why {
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
pub(crate) struct Unserved {
    /// Check 1.
    pub(crate) unread: u64,
    /// Check 2.
    pub(crate) unknown: u64,
    /// Check 3.
    pub(crate) uncredited: u64,
}

impl Unserved {
    /// Counts one message that did not pass `unpassed`.
    pub(crate) fn count(&mut self, unpassed: &Unpassed) {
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
    pub(crate) fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The connection holds [`STREAM_BUDGET`] subscriptions: one more is refused before it is
    /// sent (B8).
    pub(crate) fn full(&self) -> bool {
        self.rows.len() >= STREAM_BUDGET
    }

    /// The adapter already gave this subscription id on the connection (B2).
    pub(crate) fn knows(&self, id: &str) -> bool {
        self.rows.iter().any(|row| row.id == id)
    }

    /// The row of a `done` subscription.
    pub(crate) fn add(&mut self, id: String, stream: StreamRef, reading: Option<Reading>) {
        self.rows.push(Subscription {
            id,
            stream,
            reading,
            credit: STREAM_CREDIT,
        });
    }

    /// The subscription id of `stream`.
    pub(crate) fn of(&self, stream: StreamRef) -> Option<&str> {
        self.rows
            .iter()
            .find(|row| row.stream == stream)
            .map(|row| row.id.as_str())
    }

    /// A `device.credit` of [`STREAM_CREDIT`] went out for `id` (21.3 item 7).
    pub(crate) fn credited(&mut self, id: &str) {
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
    pub(crate) fn take(
        &mut self,
        message: &Message,
        units: &UnitTable,
        run_clock: ClockName,
    ) -> Taken {
        let (event, params) = match decoded(message) {
            Ok(decoded) => decoded,
            Err(unpassed) => return Taken::Lost(unpassed.why()),
        };
        let raw = params.get().to_owned();
        let Some(texts) = raw_items(params).filter(|texts| texts.len() == event.value.items.len())
        else {
            return Taken::Lost(Why::NotUnderstood(raw));
        };
        let row = match self.credited_row(&event.value.subscription) {
            Ok(row) => row,
            Err(unpassed) => return Taken::Lost(unpassed.why()),
        };
        row.credit -= 1;
        // A member this version does not know at message level: nothing of the message is
        // understood, not even its watermark (21.3 item 5).
        let foreign = event
            .unknown_fields
            .iter()
            .any(|path| !path.starts_with(&format!("{ITEMS}.")));
        let items: Vec<ItemIn> = event
            .value
            .items
            .iter()
            .zip(&texts)
            .enumerate()
            .map(|(index, (item, text))| {
                let prefix = format!("{ITEMS}.{index}.");
                let own_unknown = event
                    .unknown_fields
                    .iter()
                    .any(|path| path.starts_with(&prefix));
                let taken = if foreign || own_unknown {
                    None
                } else {
                    understood(item, row.reading.as_ref(), units)
                };
                match taken {
                    Some(item) => ItemIn::Understood(item),
                    None => ItemIn::Raw((*text).to_owned()),
                }
            })
            .collect();
        let through = event.value.through.as_ref().map(|through| {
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
            subscription: event.value.subscription,
            stream: row.stream,
            batch: StreamBatch {
                seq: event.value.seq,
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
    pub(crate) fn passed(&mut self, message: &Message) -> Result<String, Unpassed> {
        let (event, _) = decoded(message)?;
        let row = self.credited_row(&event.value.subscription)?;
        row.credit -= 1;
        Ok(row.id.clone())
    }
}

/// Step 1: the message's `params` read as `hbs_wire::device::Event`, and the params as received.
/// A message that does not read is lost, with the text of its `params` (of the whole message
/// when it has none).
fn decoded(message: &Message) -> Result<(hbs_wire::Received<Event>, &RawValue), Unpassed> {
    let Some(params) = message.field(PARAMS) else {
        return Err(Unpassed::Unread(message.raw().to_owned()));
    };
    Event::decode(params)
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
    if origin.rank() > reading.origin.rank() {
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

/// The texts of the items of a `device.event` as they stand in its received `params`, in their
/// order: what a raw item keeps (`hbs_cli.md` 21.3 item 4, "그 항목의 JSON 글 그대로"). `None`
/// when the member is not an array of the message (the caller has read the message as an
/// `Event`, so that does not happen).
fn raw_items(params: &RawValue) -> Option<Vec<&str>> {
    let members = object_fields(params).ok()?;
    let items = members.get(ITEMS)?;
    elements(items.get())
}

/// JSON's white space.
fn white(character: char) -> bool {
    matches!(character, ' ' | '\t' | '\n' | '\r')
}

/// The texts of the elements of the JSON array `array`, each as it stands there without the
/// white space around it. `array` is JSON already read (`RawValue`), so it is well formed: the
/// split only follows strings (with their escapes) and nesting. `None` when it is no array.
fn elements(array: &str) -> Option<Vec<&str>> {
    let inner = array
        .trim_matches(white)
        .strip_prefix('[')?
        .strip_suffix(']')?;
    let mut found = Vec::new();
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    let mut start = 0;
    for (at, byte) in inner.bytes().enumerate() {
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'[' | b'{' => depth += 1,
            b']' | b'}' => depth = depth.checked_sub(1)?,
            b',' if depth == 0 => {
                found.push(inner.get(start..at)?.trim_matches(white));
                start = at + 1;
            }
            _ => {}
        }
    }
    let last = inner.get(start..)?.trim_matches(white);
    if !last.is_empty() || !found.is_empty() {
        found.push(last);
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    //! The intake of `hbs_cli.md` 21.3 without a process: the lines are those of the reference
    //! sessions and of the bundle-B `variants.lines`, the declarations those of the stage-2 std
    //! pack. The expectations are written here by hand from the steps of 21.3.
    //!
    //! The slips these catch: a receive class other than the table's (a `log` or a host-side
    //! name taken as `Normal`, a `device.event` taken as lossy, an adapter's request taken as
    //! `Normal`); a message kind mistaken (a `log` that does not read shown as a log, a request
    //! not answered); an unknown subscription or one without credit handed to the engine; a
    //! credit not used or not given back; an item with an unknown member, an unknown origin or
    //! clock, an origin above the declared one, a value that does not fit, a field missing or
    //! more, taken as understood, or a raw item not as received; a message-level unknown
    //! member or an unknown clock whose watermark is handed over as understood, or not kept;
    //! the instant of the message taken from another clock or another bound; and the split of
    //! an array that cuts a string or a nested value.

    use hbs_catalog::{DeviceType, Reading, decode_type};
    use hbs_engine::{ItemIn, StreamBatch, StreamItem};
    use hbs_files::parse_toml;
    use hbs_record::{LineThrough, StreamRef};
    use hbs_rpc::{Intake, Message};
    use hbs_schema::{ClockName, Name, Nanos, Origin, TimeInterval, UnitTable, Value};
    use hbs_wire::device::Method;

    use super::{Received, Subscriptions, Taken, Unpassed, Unserved, classify, elements, received};
    use crate::limits::{STREAM_BUDGET, STREAM_CREDIT};
    use crate::why::Why;

    const S1_BOOT: &str = include_str!("../../../fixtures/s2/transcripts/s1_boot.transcript");
    const STREAM_FAULTS: &str =
        include_str!("../../../fixtures/s2/transcripts/stream_faults.transcript");
    const VARIANTS: &str = include_str!("../../../fixtures/s2/transcripts/variants.lines");
    const RAW_ITEMS: &str = include_str!("../../../fixtures/s2/runs/stream_faults_raw.lines");
    // The two event readings the stream messages of the reference sessions are read against:
    // `line` of the std pack's `console@1` and `frame` of its `can@1`, declared by hand as
    // `hbs_catalog.md` 16 gives them, in types that declare nothing else. The tests do not name
    // a path in the product place, whose files can change their bytes (plan W-5,
    // `fixtures/README.md` addendum 1), and a fixture module serves `tests/` only (the layer
    // rule), so no pack file is read here.
    const CONSOLE: &str = "type = \"console@1\"
per_channel = false
safe = \"none\"

[reading.line]
class = \"event\"
origin = \"measured\"
[reading.line.field.text]
type = \"text\"

[twin]
";
    const CAN: &str = "type = \"can@1\"
per_channel = false
safe = \"none\"

[reading.frame]
class = \"event\"
origin = \"measured\"
default_field = \"data\"
[reading.frame.param.id]
type = \"int\"
filter = \"id\"
[reading.frame.field.id]
type = \"int\"
[reading.frame.field.data]
type = \"bytes\"
[reading.frame.field.dlc]
type = \"int\"

[twin]
";

    fn kind(text: &str) -> DeviceType {
        let tree = parse_toml(text.as_bytes()).unwrap();
        decode_type(&tree, &UnitTable::product()).value.unwrap()
    }

    fn reading(kind: &DeviceType, name: &str) -> Reading {
        kind.readings
            .iter()
            .find(|reading| reading.name.as_str() == name)
            .unwrap()
            .clone()
    }

    /// The `< ` lines of a transcript that hold `text`, as messages.
    fn lines_with(transcript: &str, text: &str) -> Vec<Message> {
        transcript
            .lines()
            .filter_map(|line| line.strip_prefix("< "))
            .filter(|line| line.contains(text))
            .map(|line| Message::parse(line.as_bytes()).unwrap())
            .collect()
    }

    /// The line `number` (1 from the format line) of `variants.lines`, as a message.
    fn variant(number: usize) -> Message {
        let line = VARIANTS.lines().nth(number - 1).unwrap();
        let text = line
            .strip_prefix("< ")
            .or_else(|| line.strip_prefix("> "))
            .unwrap();
        Message::parse(text.as_bytes()).unwrap()
    }

    fn text_value(text: &str) -> Value {
        Value::Text(text.to_owned())
    }

    fn at(ns: u64) -> TimeInterval {
        TimeInterval {
            earliest: Some(Nanos(ns)),
            latest: Nanos(ns),
        }
    }

    /// `line` with the text `from` replaced by `to` once. The member names are `hbs_wire`'s
    /// (design 11 rule 5): the tests change values only.
    fn changed(line: &Message, from: &str, to: &str) -> Message {
        let raw = line.raw();
        assert_eq!(raw.matches(from).count(), 1, "{from} in {raw}");
        Message::parse(raw.replacen(from, to, 1).as_bytes()).unwrap()
    }

    /// The banner notification of `s1_boot`.
    fn banner() -> Message {
        let [banner] = lines_with(S1_BOOT, "BOOT OK").try_into().unwrap();
        banner
    }

    /// The request `device.mark` of `s1_boot` (a message with an id).
    fn mark_request() -> Message {
        let line = S1_BOOT
            .lines()
            .filter_map(|line| line.strip_prefix("> "))
            .find(|line| line.contains("\"device.mark\""))
            .unwrap();
        Message::parse(line.as_bytes()).unwrap()
    }

    #[test]
    fn a_device_event_is_received_normal_and_everything_else_lossy() {
        let notification =
            |method: &str| changed(&banner(), "\"device.event\"", &format!("\"{method}\""));
        let request =
            |method: &str| changed(&mark_request(), "\"device.mark\"", &format!("\"{method}\""));
        for method in Method::ALL {
            let expected = if method == Method::DeviceEvent {
                Intake::Normal
            } else {
                Intake::Lossy
            };
            assert_eq!(
                classify(&notification(method.as_str())),
                expected,
                "{method:?}"
            );
            // A request of the adapter is lossy whatever its method.
            assert_eq!(
                classify(&request(method.as_str())),
                Intake::Lossy,
                "{method:?}"
            );
        }
        assert_eq!(classify(&notification("vendor.status")), Intake::Lossy);
    }

    #[test]
    fn a_message_is_a_stream_message_a_log_a_request_or_another() {
        assert_eq!(received(&banner()), Received::Stream);
        let [log] = lines_with(STREAM_FAULTS, "\"log\"").try_into().unwrap();
        assert_eq!(
            received(&log),
            Received::Log {
                level: "warn".to_owned(),
                text: "u1: 1 message dropped".to_owned()
            }
        );
        // `trace`, a level this version does not know, as received (line 40).
        assert!(matches!(
            received(&variant(40)),
            Received::Log { level, .. } if level == "trace"
        ));
        // A `log` whose text is no string does not read as one.
        let bare = changed(&log, "\"u1: 1 message dropped\"", "7");
        assert_eq!(received(&bare), Received::Other);
        let unknown = changed(&banner(), "\"device.event\"", "\"vendor.status\"");
        assert_eq!(received(&unknown), Received::Other);
        // A `device.event` with an id is a request of the adapter.
        let asked = changed(&mark_request(), "\"device.mark\"", "\"device.event\"");
        assert!(matches!(received(&asked), Received::Request(_)));
        assert!(matches!(received(&mark_request()), Received::Request(_)));
    }

    fn console() -> (Subscriptions, StreamRef) {
        let mut table = Subscriptions::default();
        let stream = StreamRef(1);
        table.add(
            "u1".to_owned(),
            stream,
            Some(reading(&kind(CONSOLE), "line")),
        );
        (table, stream)
    }

    #[test]
    fn a_message_of_a_subscription_with_credit_goes_to_the_engine_and_uses_one_credit() {
        let (mut table, stream) = console();
        let [banner] = lines_with(S1_BOOT, "BOOT OK").try_into().unwrap();
        let units = UnitTable::product();
        let taken = table.take(&banner, &units, ClockName::Virtual);
        let Taken::Message {
            subscription,
            stream: taken_stream,
            batch,
            instant,
            raw,
        } = taken
        else {
            panic!("{taken:?}");
        };
        assert_eq!(subscription, "u1");
        assert_eq!(taken_stream, stream);
        assert_eq!(
            batch,
            StreamBatch {
                seq: 1,
                items: vec![ItemIn::Understood(StreamItem {
                    values: vec![(Name::new("text").unwrap(), text_value("BOOT OK"))],
                    origin: Origin::Measured,
                    t: at(300_000_000),
                    clock: ClockName::Virtual,
                })],
                through: Some(LineThrough::Understood {
                    ns: Nanos(300_000_000),
                    clock: ClockName::Virtual,
                }),
            }
        );
        assert_eq!(instant, Some(Nanos(300_000_000)));
        assert_eq!(raw, banner.field("params").unwrap().get());
        // The one credit is used: the next message finds none until it is given back.
        assert_eq!(
            table.take(&banner, &units, ClockName::Virtual),
            Taken::Lost(Why::CreditExceeded("u1".to_owned()))
        );
        table.credited("u1");
        assert!(matches!(
            table.take(&banner, &units, ClockName::Virtual),
            Taken::Message { .. }
        ));
    }

    #[test]
    fn a_message_of_an_unknown_subscription_or_one_that_does_not_read_loses_the_port() {
        let (mut table, _) = console();
        let units = UnitTable::product();
        let [bye] = lines_with(STREAM_FAULTS, "BYE").try_into().unwrap();
        assert_eq!(
            table.take(&bye, &units, ClockName::Virtual),
            Taken::Lost(Why::SubscriptionUnknown("u3".to_owned()))
        );
        // The unknown subscription used no credit of another.
        let banner = banner();
        // A subscription that is no string: the message does not read; the params as received.
        let unread = changed(&banner, "\"u1\"", "1");
        assert_eq!(
            table.take(&unread, &units, ClockName::Virtual),
            Taken::Lost(Why::NotUnderstood(
                unread.field("params").unwrap().get().to_owned()
            ))
        );
        assert!(matches!(
            table.take(&banner, &units, ClockName::Virtual),
            Taken::Message { .. }
        ));
    }

    #[test]
    fn items_that_do_not_fit_their_reading_are_raw_as_received() {
        let mut table = Subscriptions::default();
        table.add(
            "u2".to_owned(),
            StreamRef(2),
            Some(reading(&kind(CAN), "frame")),
        );
        let units = UnitTable::product();
        let [frames] = lines_with(STREAM_FAULTS, "replayed").try_into().unwrap();
        let Taken::Message { batch, instant, .. } = table.take(&frames, &units, ClockName::Virtual)
        else {
            panic!("not taken");
        };
        let raws: Vec<ItemIn> = RAW_ITEMS
            .lines()
            .skip(1)
            .map(|line| ItemIn::Raw(line.to_owned()))
            .collect();
        assert_eq!(batch.items, raws);
        // A watermark on a clock this version knows is handed over as received, whatever the
        // clock (B15); it is no instant of the run clock, and no item is understood.
        assert_eq!(
            batch.through,
            Some(LineThrough::Understood {
                ns: Nanos(3_000_000_000),
                clock: ClockName::Adapter,
            })
        );
        assert_eq!(instant, None);
    }

    #[test]
    fn an_origin_above_the_declared_one_or_a_missing_field_is_raw() {
        let units = UnitTable::product();
        let [banner] = lines_with(S1_BOOT, "BOOT OK").try_into().unwrap();
        let mut lowered = reading(&kind(CONSOLE), "line");
        lowered.origin = Origin::CommandedUnconfirmed;
        let mut more = reading(&kind(CONSOLE), "line");
        more.fields.push(more.fields[0].clone());
        more.fields[1].name = Name::new("extra").unwrap();
        for declared in [lowered, more] {
            let mut table = Subscriptions::default();
            table.add("u1".to_owned(), StreamRef(1), Some(declared.clone()));
            let Taken::Message { batch, instant, .. } =
                table.take(&banner, &units, ClockName::Virtual)
            else {
                panic!("not taken");
            };
            assert!(
                matches!(batch.items.as_slice(), [ItemIn::Raw(_)]),
                "{declared:?}"
            );
            // The watermark on the run clock still gives the instant.
            assert_eq!(instant, Some(Nanos(300_000_000)));
        }
        // A stream that records no reading understands no item.
        let mut table = Subscriptions::default();
        table.add("u1".to_owned(), StreamRef(1), None);
        let Taken::Message { batch, .. } = table.take(&banner, &units, ClockName::Virtual) else {
            panic!("not taken");
        };
        assert!(matches!(batch.items.as_slice(), [ItemIn::Raw(_)]));
    }

    #[test]
    fn a_member_unknown_at_message_level_or_an_unknown_clock_keeps_the_watermark_raw() {
        let units = UnitTable::product();
        // Line 35 (subscription `u1`): the unknown members `items.0.data.text.lang` and, at
        // message level, `dropped`. Its item would fit `line` but for its unknown member; the
        // watermark is on the run clock and still not handed over.
        let line35 = variant(35);
        let mut table = Subscriptions::default();
        table.add(
            "u1".to_owned(),
            StreamRef(1),
            Some(reading(&kind(CONSOLE), "line")),
        );
        let Taken::Message { batch, instant, .. } = table.take(&line35, &units, ClockName::Virtual)
        else {
            panic!("not taken");
        };
        // The item's text as it stands in the message: an object holding the unknown `lang`,
        // without the message's own members.
        let params = line35.field("params").unwrap().get();
        let [ItemIn::Raw(text)] = batch.items.as_slice() else {
            panic!("{batch:?}");
        };
        assert!(params.contains(text.as_str()), "{text}");
        assert!(text.starts_with('{') && text.ends_with('}'), "{text}");
        assert!(
            text.contains("\"lang\"") && !text.contains("dropped"),
            "{text}"
        );
        assert_eq!(
            batch.through,
            Some(LineThrough::Raw {
                ns: Nanos(7000),
                clock: "virtual".to_owned()
            })
        );
        assert_eq!(instant, None);
        // Line 34 (`u1`): an item's own unknown member makes that item raw, not the watermark.
        let line34 = variant(34);
        let mut table = Subscriptions::default();
        table.add(
            "u1".to_owned(),
            StreamRef(1),
            Some(reading(&kind(CONSOLE), "line")),
        );
        let Taken::Message { batch, .. } = table.take(&line34, &units, ClockName::Virtual) else {
            panic!("not taken");
        };
        assert!(matches!(batch.items.as_slice(), [ItemIn::Raw(_)]));
        assert_eq!(batch.through, None);
        // Line 33 (`frames-7`): the clock `wall` this version does not know, as received.
        let line33 = variant(33);
        let mut table = Subscriptions::default();
        table.add("frames-7".to_owned(), StreamRef(1), None);
        let Taken::Message { batch, .. } = table.take(&line33, &units, ClockName::Virtual) else {
            panic!("not taken");
        };
        assert_eq!(
            batch.through,
            Some(LineThrough::Raw {
                ns: Nanos(5000),
                clock: "wall".to_owned()
            })
        );
        // Line 41: a `log` with a member this version does not know is still a log.
        assert_eq!(
            received(&variant(41)),
            Received::Log {
                level: "info".to_owned(),
                text: "with source".to_owned()
            }
        );
    }

    #[test]
    fn the_instant_of_a_message_without_a_run_clock_watermark_is_its_latest_run_clock_item() {
        let units = UnitTable::product();
        let (mut table, _) = console();
        // Line 28 (`u1`): no watermark, one item on the device clock. Its item three times:
        // two on the run clock ([5, 7] and [4, 9]) and the device one ([1, 20]).
        let line28 = variant(28);
        let params = line28.field("params").unwrap();
        let [item] = super::raw_items(params).unwrap().try_into().unwrap();
        let on = |interval: &str| {
            item.replace("[null,1500]", interval)
                .replace("\"device\"", "\"virtual\"")
        };
        let three = format!(
            "{},{},{}",
            on("[5,7]"),
            on("[4,9]"),
            item.replace("[null,1500]", "[1,20]")
        );
        let without = changed(&line28, item, &three);
        let Taken::Message { instant, batch, .. } =
            table.take(&without, &units, ClockName::Virtual)
        else {
            panic!("not taken");
        };
        // The device-clock item is understood but is no instant of the run clock.
        assert_eq!(batch.items.len(), 3);
        assert!(
            batch
                .items
                .iter()
                .all(|item| matches!(item, ItemIn::Understood(_)))
        );
        assert_eq!(instant, Some(Nanos(9)));
        // On the device clock only: no instant.
        let (mut table, _) = console();
        let Taken::Message { instant, .. } = table.take(&line28, &units, ClockName::Virtual) else {
            panic!("not taken");
        };
        assert_eq!(instant, None);
    }

    #[test]
    fn on_the_abort_path_a_message_that_passes_the_checks_uses_a_credit_and_gets_it_back() {
        // The slips this catches: a message that fails a check taken as passed, or said to fail
        // another check than its own (the counts of 21.9 item 5 would be of another check).
        let (mut table, _) = console();
        let [banner] = lines_with(S1_BOOT, "BOOT OK").try_into().unwrap();
        assert_eq!(table.passed(&banner), Ok("u1".to_owned()));
        // No credit left: check 3.
        assert_eq!(
            table.passed(&banner),
            Err(Unpassed::Uncredited("u1".to_owned()))
        );
        table.credited("u1");
        assert_eq!(table.passed(&banner), Ok("u1".to_owned()));
        // A subscription the table does not hold: check 2.
        let [bye] = lines_with(STREAM_FAULTS, "BYE").try_into().unwrap();
        assert_eq!(table.passed(&bye), Err(Unpassed::Unknown("u3".to_owned())));
        // A message that does not read (its subscription a number): check 1, with the text of its
        // params.
        let unread = changed(&banner, "\"u1\"", "1");
        let params = unread.field("params").unwrap().get().to_owned();
        assert_eq!(table.passed(&unread), Err(Unpassed::Unread(params)));
    }

    #[test]
    fn the_messages_no_engine_took_are_counted_by_the_check_they_failed() {
        // The slip this catches: a message counted under another check (S2-C decisions 51, C7).
        let mut unserved = Unserved::default();
        for unpassed in [
            Unpassed::Unknown("u3".to_owned()),
            Unpassed::Unread("{}".to_owned()),
            Unpassed::Unknown("u4".to_owned()),
        ] {
            unserved.count(&unpassed);
        }
        assert_eq!(
            unserved,
            Unserved {
                unread: 1,
                unknown: 2,
                uncredited: 0,
            }
        );
        unserved.count(&Unpassed::Uncredited("u1".to_owned()));
        assert_eq!(unserved.uncredited, 1);
    }

    #[test]
    fn the_table_is_full_at_the_stream_budget() {
        let mut table = Subscriptions::default();
        for index in 0..STREAM_BUDGET {
            assert!(!table.full(), "{index}");
            table.add(
                format!("u{index}"),
                StreamRef(u32::try_from(index).unwrap() + 1),
                None,
            );
        }
        assert!(table.full());
        assert!(table.knows("u0"));
        assert!(!table.knows("u99"));
        assert_eq!(table.of(StreamRef(2)), Some("u1"));
        assert_eq!(STREAM_CREDIT, 1);
    }

    #[test]
    fn an_array_is_split_into_its_elements_as_they_stand() {
        assert_eq!(elements("[]"), Some(vec![]));
        assert_eq!(elements(" [ ] "), Some(vec![]));
        assert_eq!(
            elements(r#"[{"a":"x,]}","b":[1,{"c":2}]}, 3 ,"q\"\\,"]"#),
            Some(vec![r#"{"a":"x,]}","b":[1,{"c":2}]}"#, "3", r#""q\"\\,""#])
        );
        assert_eq!(elements(r#"{"a":1}"#), None);
    }
}
