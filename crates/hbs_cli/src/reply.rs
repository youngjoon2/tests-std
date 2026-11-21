//! What the host makes of a reply of the simulator before the engine sees it: the response
//! table of `hbs_cli.md` 11 (ER-3, FB-2, FB-5, I7, OD-41).
//!
//! A body is read with the `hbs_wire` codec and a value is held against its declaration with
//! `value_from_wire`. Whatever is not understood (an unknown spelling, an unknown member, a body
//! that does not decode, a value that does not fit, an origin above the declared one, an empty
//! `detail`) is not understood: the call's result is unknown and the received `result` or
//! `error` member is kept as it came. The mapping does not depend on why the engine asked.

use hbs_catalog::{DeviceType, Reading};
use hbs_engine::{CallKind, CallReply, ExchangeOutcome, Observed, SafeChannelResult, UnknownCause};
use hbs_rpc::{Message, MessageKind, RawValue};
use hbs_schema::{Detail, Name, Nanos, Rating, UnitTable};
use hbs_wire::device::{
    Body, DeviceOpened, Empty, ErrorKind, ErrorObject, Initialized, Invoked, Marked, Outcome,
    SafeChannel, SafeDone, SafePlanStored, SimAdvanced, Subscribed, ValueOut, ratings_from_wire,
    value_from_wire,
};
use hbs_wire::{Known, PROTOCOL};

use crate::why::Why;

/// The member of a reply the host reads.
enum Member<'a> {
    Result(&'a RawValue),
    Error(&'a RawValue),
}

/// The `result` or the `error` member of a reply (`hbs_rpc` gives a reply exactly one).
fn member(message: &Message) -> Option<Member<'_>> {
    match message.kind {
        MessageKind::Response {
            is_error: false, ..
        } => message.field("result").map(Member::Result),
        MessageKind::Response { is_error: true, .. } => message.field("error").map(Member::Error),
        MessageKind::Request { .. } | MessageKind::Notification { .. } => None,
    }
}

/// The received `result` or `error` member as it came: the text a record keeps of a reply it
/// does not understand. A message with neither (which `hbs_rpc` does not hand over as a reply)
/// is kept whole.
pub(crate) fn received(message: &Message) -> String {
    match member(message) {
        Some(Member::Result(raw) | Member::Error(raw)) => raw.get().to_owned(),
        None => message.raw().to_owned(),
    }
}

/// The reply was not understood.
pub(crate) fn not_understood(message: &Message) -> Why {
    Why::NotUnderstood(received(message))
}

/// The detail of a call or an exchange whose reply was not understood.
fn unknown(message: &Message) -> Detail {
    not_understood(message).detail()
}

/// A body of type `T` with no member this version does not know.
fn understood<T: Body>(raw: &RawValue) -> Option<T> {
    let received = T::decode(raw).ok()?;
    received.unknown_fields.is_empty().then_some(received.value)
}

/// An error reply this version understands: a kind it knows, no unknown member, and no empty
/// `detail` (a record cannot hold an empty text: `encode_line` refuses it; decision 12 of
/// package S1-C, S1-12 2). `code` and `message` are not looked at: the meaning is `data.kind`.
fn answered(raw: &RawValue) -> Option<(ErrorKind, Option<String>)> {
    let error: ErrorObject = understood(raw)?;
    let Known::Known(kind) = error.data.kind else {
        return None;
    };
    if error.data.detail.as_deref() == Some("") {
        return None;
    }
    Some((kind, error.data.detail))
}

/// The detail of an error reply: its kind's spelling and its `detail`.
fn error_detail(kind: ErrorKind, text: Option<String>) -> Detail {
    Detail {
        kind: kind.as_str().to_owned(),
        text,
    }
}

/// The reply to `initialize` (`hbs_cli.md` 11.2): understood with `protocol` 1 and the registry
/// digest's 64 hex digits, `manifest`. The adapter's name and version are not looked at.
/// `Err` is the detail of `handshake_failed`.
pub(crate) fn initialized(message: &Message, manifest: &str) -> Result<(), Why> {
    match member(message) {
        Some(Member::Result(raw)) => match understood::<Initialized>(raw) {
            Some(body) if body.protocol != PROTOCOL => {
                Err(Why::Protocol(body.protocol.to_string()))
            }
            // An empty digest cannot be written as the text of a detail; it is not understood.
            Some(body) if body.manifest_sha256 != manifest && !body.manifest_sha256.is_empty() => {
                Err(Why::Manifest(body.manifest_sha256))
            }
            Some(body) if body.manifest_sha256 == manifest => Ok(()),
            Some(_) | None => Err(not_understood(message)),
        },
        Some(Member::Error(raw)) => Err(match answered(raw) {
            Some((kind, text)) => Why::Answered { kind, text },
            None => not_understood(message),
        }),
        None => Err(not_understood(message)),
    }
}

/// What a role was opened as: the device id, the endpoint id and its one channel, and what the
/// endpoint reported (`hbs_cli.md` 11.3): its ratings, typed, and its capability groups, each in
/// the order received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Opened {
    pub device: String,
    pub endpoint: String,
    pub channel: String,
    pub ratings: Vec<Rating>,
    pub groups: Vec<Name>,
}

/// The reply to `device.open` of a role of type `kind` (`hbs_cli.md` 11.2 and 11.3): understood
/// with one endpoint of that type and exactly one channel (one channel per role), the channel
/// the endpoint id when the type has no channels (`per_channel = false`, row j0), every group a
/// name, and ratings `ratings_from_wire` takes against `units` without an unknown member. `Err`
/// is the detail of `open_failed`; a reply of another shape is not understood: a rating with a
/// member this version does not know would let the guard call or refuse against a limit no one
/// declared.
pub(crate) fn opened(
    message: &Message,
    kind: &DeviceType,
    units: &UnitTable,
) -> Result<Opened, Why> {
    match member(message) {
        Some(Member::Result(raw)) => {
            let Some(body) = understood::<DeviceOpened>(raw) else {
                return Err(not_understood(message));
            };
            let [endpoint] = body.endpoints.as_slice() else {
                return Err(not_understood(message));
            };
            let [channel] = endpoint.channels.as_slice() else {
                return Err(not_understood(message));
            };
            if endpoint.type_id != kind.id.to_string()
                || (!kind.per_channel && *channel != endpoint.id)
            {
                return Err(not_understood(message));
            }
            let groups: Option<Vec<Name>> = endpoint
                .groups
                .iter()
                .map(|group| Name::new(group))
                .collect();
            let Some(groups) = groups else {
                return Err(not_understood(message));
            };
            let ratings = match ratings_from_wire(&endpoint.ratings, units) {
                Ok(received) if received.unknown_fields.is_empty() => received.value,
                Ok(_) | Err(_) => return Err(not_understood(message)),
            };
            Ok(Opened {
                device: body.device.clone(),
                endpoint: endpoint.id.clone(),
                channel: channel.clone(),
                ratings,
                groups,
            })
        }
        Some(Member::Error(raw)) => Err(match answered(raw) {
            Some((kind, text)) => Why::Answered { kind, text },
            None => not_understood(message),
        }),
        None => Err(not_understood(message)),
    }
}

/// The outcome of an exchange that the adapter answered with an error of a known kind.
fn exchange_error(kind: ErrorKind, text: Option<String>) -> ExchangeOutcome {
    let detail = error_detail(kind, text);
    match kind {
        ErrorKind::Rejected | ErrorKind::Unsupported | ErrorKind::OutOfRange => {
            ExchangeOutcome::AdapterRejected { detail }
        }
        ErrorKind::NotSent => ExchangeOutcome::NotSent { detail },
        ErrorKind::OutcomeUnknown => ExchangeOutcome::Unknown {
            cause: UnknownCause::AdapterSaidUnknown,
            detail,
        },
        ErrorKind::Io => ExchangeOutcome::Unknown {
            cause: UnknownCause::Io,
            detail,
        },
    }
}

/// An exchange whose reply was not understood.
fn exchange_unknown(message: &Message) -> ExchangeOutcome {
    ExchangeOutcome::Unknown {
        cause: UnknownCause::NotUnderstood,
        detail: unknown(message),
    }
}

/// The outcome of an error reply of an exchange.
fn exchange_answered(message: &Message, raw: &RawValue) -> ExchangeOutcome {
    match answered(raw) {
        Some((kind, text)) => exchange_error(kind, text),
        None => exchange_unknown(message),
    }
}

/// The reply to `device.safe_plan` with `revision` (`hbs_cli.md` 11.2): done when `stored` is
/// the revision sent.
pub(crate) fn stored(message: &Message, revision: u64) -> ExchangeOutcome {
    match member(message) {
        Some(Member::Result(raw)) => match understood::<SafePlanStored>(raw) {
            Some(body) if body.stored == revision => ExchangeOutcome::Done,
            Some(_) | None => exchange_unknown(message),
        },
        Some(Member::Error(raw)) => exchange_answered(message, raw),
        None => exchange_unknown(message),
    }
}

/// The reply to `device.safe` of a role opened as `endpoint` and `channel`
/// (`hbs_cli.md` 11.2): done when every channel of the reply is that endpoint's opened
/// channel, each named once; the channels say, in the reply's order, whether the plan's verb
/// was sent. A reply that names one channel twice makes two claims about it and is not
/// understood (FB-8): what it says of that channel would depend on which entry is taken. A
/// reply that is not done has no channels.
pub(crate) fn safe_done(
    message: &Message,
    endpoint: &str,
    channel: &str,
) -> (ExchangeOutcome, Vec<SafeChannelResult>) {
    match member(message) {
        Some(Member::Result(raw)) => match understood::<SafeDone>(raw) {
            Some(body)
                if body
                    .channels
                    .iter()
                    .all(|entry| entry.endpoint == endpoint && entry.channel == channel)
                    && each_once(&body.channels) =>
            {
                let channels = body
                    .channels
                    .into_iter()
                    .map(|entry| SafeChannelResult {
                        channel: entry.channel,
                        commanded: Some(entry.commanded),
                    })
                    .collect();
                (ExchangeOutcome::Done, channels)
            }
            Some(_) | None => (exchange_unknown(message), Vec::new()),
        },
        Some(Member::Error(raw)) => (exchange_answered(message, raw), Vec::new()),
        None => (exchange_unknown(message), Vec::new()),
    }
}

/// No endpoint and channel is named by two entries of a `device.safe` reply.
fn each_once(channels: &[SafeChannel]) -> bool {
    channels.iter().enumerate().all(|(at, entry)| {
        channels
            .iter()
            .take(at)
            .all(|earlier| earlier.endpoint != entry.endpoint || earlier.channel != entry.channel)
    })
}

/// A call whose reply was not understood.
fn call_unknown(message: &Message) -> CallReply {
    CallReply::Unknown {
        cause: UnknownCause::NotUnderstood,
        detail: unknown(message),
    }
}

/// The reply to `device.invoke` (`hbs_cli.md` 11.1). `kind` says whether the call was a verb
/// or a reading; `reading` is the declaration of the reading (`None` when the type of the role
/// has none of that name: then no reply of it is understood), `units` the unit table its values
/// are read with.
pub(crate) fn invoked(
    message: &Message,
    kind: CallKind,
    reading: Option<&Reading>,
    units: &UnitTable,
) -> CallReply {
    match member(message) {
        Some(Member::Result(raw)) => {
            let Some(body) = understood::<Invoked>(raw) else {
                return call_unknown(message);
            };
            match body.outcome {
                Known::Known(Outcome::Done) => {
                    let values = match kind {
                        CallKind::Verb => body.values.is_empty().then(Vec::new),
                        CallKind::Reading => {
                            reading.and_then(|reading| observed(&body.values, reading, units))
                        }
                    };
                    match values {
                        Some(values) => CallReply::Done { values },
                        None => call_unknown(message),
                    }
                }
                Known::Known(Outcome::Rejected) if body.values.is_empty() => {
                    CallReply::DeviceRejected {
                        detail: outcome_detail(Outcome::Rejected),
                    }
                }
                Known::Known(Outcome::Failed) if body.values.is_empty() => CallReply::Failed {
                    detail: outcome_detail(Outcome::Failed),
                },
                Known::Known(Outcome::Rejected | Outcome::Failed) | Known::Unrecognized(_) => {
                    call_unknown(message)
                }
            }
        }
        Some(Member::Error(raw)) => match answered(raw) {
            Some((kind, text)) => {
                let detail = error_detail(kind, text);
                match kind {
                    ErrorKind::Rejected | ErrorKind::Unsupported | ErrorKind::OutOfRange => {
                        CallReply::AdapterRejected { detail }
                    }
                    ErrorKind::NotSent => CallReply::NotSent { detail },
                    ErrorKind::OutcomeUnknown => CallReply::Unknown {
                        cause: UnknownCause::AdapterSaidUnknown,
                        detail,
                    },
                    ErrorKind::Io => CallReply::Unknown {
                        cause: UnknownCause::Io,
                        detail,
                    },
                }
            }
            None => call_unknown(message),
        },
        None => call_unknown(message),
    }
}

/// The detail of a device's own answer `rejected` or `failed`: its spelling, no text (the
/// reply carries none).
fn outcome_detail(outcome: Outcome) -> Detail {
    Detail {
        kind: outcome.as_str().to_owned(),
        text: None,
    }
}

/// The values of a done reading, in the reply's order, when the reply holds every field the
/// reading declares exactly once and nothing else, every value fits its field's type, every
/// origin is one this version knows and not above the reading's declared origin, and every
/// clock is one this version knows. `None` otherwise. The time and the clock are kept as
/// reported; they are recorded, not used to judge (design 7).
fn observed(
    values: &[(String, ValueOut)],
    reading: &Reading,
    units: &UnitTable,
) -> Option<Vec<Observed>> {
    if values.len() != reading.fields.len() {
        return None;
    }
    let mut seen = vec![false; reading.fields.len()];
    let mut taken = Vec::with_capacity(values.len());
    for (name, raw) in values {
        let index = reading
            .fields
            .iter()
            .position(|field| field.name.as_str() == name)?;
        let (field, was_seen) = reading.fields.get(index).zip(seen.get_mut(index))?;
        if *was_seen {
            return None;
        }
        *was_seen = true;
        let value = value_from_wire(raw, &field.value_type, units).ok()?;
        let Known::Known(origin) = raw.origin else {
            return None;
        };
        if origin.rank() > reading.origin.rank() {
            return None;
        }
        let Known::Known(clock) = raw.clock else {
            return None;
        };
        taken.push(Observed {
            name: field.name.clone(),
            value,
            origin,
            t: raw.t,
            clock,
        });
    }
    Some(taken)
}

/// One `sim.advance` as the host sent it and what came under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Advance {
    /// The host's now when it sent the request.
    pub from: Nanos,
    /// `to_ns`: the `at` of the engine's `WaitUntil`.
    pub to: Nanos,
    /// The host's now when the reply came: the instant of the last stream message handed over
    /// under the advance, or `from` (`hbs_cli.md` 21.2).
    pub now: Nanos,
    /// Whether the connection holds a subscription (a session with one follows V5).
    pub subscribed: bool,
    /// The stream messages handed to the engine under the advance.
    pub streams: usize,
}

/// The reply to a `sim.advance` (`hbs_cli.md` 11.2, 11.3): the time the engine reaches. Without
/// a subscription on the connection, understood when `delivered_through_ns` is `to_ns` (11.2).
/// With one, V5 (`hbs_wire.md` 6.1): `delivered_through_ns` = `x` with `from < x <= to`, `x`
/// before `to` only when a stream message came under the advance, and `x` not before the
/// instant of the messages handed over under it (the engine's clock does not go back, 21.9 of
/// `hbs_cli.md`). Anything else (an error reply, another value, a reply not understood) means
/// the simulator's clock cannot be trusted: `Err` is why it is lost.
pub(crate) fn advanced(message: &Message, advance: &Advance) -> Result<Nanos, Why> {
    match member(message) {
        Some(Member::Result(raw)) => match understood::<SimAdvanced>(raw) {
            Some(body) => {
                let x = Nanos(body.delivered_through_ns);
                let reached = if advance.subscribed {
                    advance.from < x
                        && x <= advance.to
                        && x >= advance.now
                        && (x == advance.to || advance.streams > 0)
                } else {
                    x == advance.to
                };
                if reached {
                    Ok(x)
                } else {
                    Err(not_understood(message))
                }
            }
            None => Err(not_understood(message)),
        },
        Some(Member::Error(_)) | None => Err(not_understood(message)),
    }
}

/// The reply to `device.subscribe` (`hbs_cli.md` 11.3): done when it reads as `Subscribed`
/// with no member this version does not know, and its subscription is a text that is not empty
/// and that `known` (the connection's table, B2) does not hold. Then the subscription comes
/// with it. The other outcomes are those of `device.safe_plan` (an id already given is not
/// understood).
pub(crate) fn subscribed(
    message: &Message,
    known: impl Fn(&str) -> bool,
) -> (ExchangeOutcome, Option<String>) {
    match member(message) {
        Some(Member::Result(raw)) => match understood::<Subscribed>(raw) {
            Some(body) if !body.subscription.is_empty() && !known(&body.subscription) => {
                (ExchangeOutcome::Done, Some(body.subscription))
            }
            Some(_) | None => (exchange_unknown(message), None),
        },
        Some(Member::Error(raw)) => (exchange_answered(message, raw), None),
        None => (exchange_unknown(message), None),
    }
}

/// The reply to `device.mark` (`hbs_cli.md` 11.3): done when it reads as `Marked` with a clock
/// spelling this version knows and no member it does not know; then its `mark_seq`. The
/// reported `t` and clock go nowhere: the engine uses its own interval of the exchange (B14).
pub(crate) fn marked(message: &Message) -> (ExchangeOutcome, Option<u64>) {
    match member(message) {
        Some(Member::Result(raw)) => match understood::<Marked>(raw) {
            Some(body) if matches!(body.clock, Known::Known(_)) => {
                (ExchangeOutcome::Done, Some(body.mark_seq))
            }
            Some(_) | None => (exchange_unknown(message), None),
        },
        Some(Member::Error(raw)) => (exchange_answered(message, raw), None),
        None => (exchange_unknown(message), None),
    }
}

/// What a reply to `device.close` or `shutdown` was (`hbs_cli.md` 6.6). It is shown, not
/// recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Closing {
    /// The empty result.
    Done,
    /// An error reply of a known kind: its spelling and its `detail`.
    Answered {
        kind: &'static str,
        detail: Option<String>,
    },
    /// Not understood: the received member as it came.
    NotUnderstood(String),
}

pub(crate) fn closed(message: &Message) -> Closing {
    match member(message) {
        Some(Member::Result(raw)) => match understood::<Empty>(raw) {
            Some(Empty {}) => Closing::Done,
            None => Closing::NotUnderstood(received(message)),
        },
        Some(Member::Error(raw)) => match answered(raw) {
            Some((kind, detail)) => Closing::Answered {
                kind: kind.as_str(),
                detail,
            },
            None => Closing::NotUnderstood(received(message)),
        },
        None => Closing::NotUnderstood(received(message)),
    }
}

#[cfg(test)]
mod tests {
    //! The open reply of stage 2 (`hbs_cli.md` 11.2 row j0, 11.3 `device.open`): what the
    //! endpoint reports reaches the engine typed, and a type without channels names its one
    //! channel by the endpoint id. The replies are those of the stage-2 twins in the reference
    //! session `s1_boot`. The slips these catch: the groups or the ratings left out (the guard
    //! would see an endpoint that reported none), a rating read in another order or with another
    //! value, a channel-less device whose channel is not its endpoint id taken, a group that is
    //! no name or a rating with a member this version does not know taken.

    use hbs_catalog::{DeviceType, decode_type};
    use hbs_engine::{ExchangeOutcome, UnknownCause};
    use hbs_files::parse_toml;
    use hbs_rpc::Message;
    use hbs_schema::{Detail, Name, Quantity, Rating, UnitTable};

    use super::{marked, opened, subscribed};
    use crate::why::Why;

    const S1_BOOT: &str = include_str!("../../../fixtures/s2/transcripts/s1_boot.transcript");
    const STREAM_FAULTS: &str =
        include_str!("../../../fixtures/s2/transcripts/stream_faults.transcript");

    /// A type that declares only what an open reply is read against: the std pack's type
    /// `name@1`, with channels or without as the std pack declares it (`hbs_catalog.md` 16).
    /// Written by hand, as the loader's cases write their types.
    fn std_type(name: &str) -> DeviceType {
        let per_channel = !matches!(name, "console" | "can" | "debugger" | "raw");
        let text = format!(
            "type = \"{name}@1\"
per_channel = {per_channel}
safe = \"none\"

[verb.spin]
effect = \"energize\"

[twin]
"
        );
        let tree = parse_toml(text.as_bytes()).unwrap();
        decode_type(&tree, &UnitTable::product()).value.unwrap()
    }

    /// The reply line of `s1_boot` with the id `rpc:<id>`.
    fn reply(id: u32) -> Message {
        let quoted = format!("\"rpc:{id}\"");
        let line = S1_BOOT
            .lines()
            .find(|line| line.starts_with("< ") && line.contains(&quoted))
            .unwrap();
        Message::parse(&line.as_bytes()[2..]).unwrap()
    }

    /// `message` with `from` replaced by `to` once.
    fn changed(message: &Message, from: &str, to: &str) -> Message {
        let raw = message.raw();
        assert_eq!(raw.matches(from).count(), 1, "{from}");
        Message::parse(raw.replace(from, to).as_bytes()).unwrap()
    }

    fn name(text: &str) -> Name {
        Name::new(text).unwrap()
    }

    #[test]
    fn the_groups_and_the_ratings_of_the_endpoint_are_taken_in_their_order() {
        let units = UnitTable::product();
        let main = opened(&reply(2), &std_type("supply"), &units).unwrap();
        assert_eq!(main.device, "d1");
        assert_eq!(
            (main.endpoint.as_str(), main.channel.as_str()),
            ("twin", "1")
        );
        assert_eq!(
            main.groups,
            [name("protection"), name("watchdog"), name("remote_sense")]
        );
        assert_eq!(
            main.ratings,
            [
                Rating {
                    kind: name("voltage"),
                    min: None,
                    max: Quantity::parse("30 V", &units).unwrap(),
                },
                Rating {
                    kind: name("current"),
                    min: None,
                    max: Quantity::parse("5 A", &units).unwrap(),
                },
            ]
        );
        // `{}`: an endpoint that reports no rating.
        let ign = opened(&reply(3), &std_type("relay"), &units).unwrap();
        assert_eq!(ign.groups, [name("readback"), name("pulse")]);
        assert!(ign.ratings.is_empty());
    }

    #[test]
    fn a_device_without_channels_names_its_channel_by_its_endpoint_id() {
        let units = UnitTable::product();
        let console = std_type("console");
        assert!(!console.per_channel);
        let uart = opened(&reply(4), &console, &units).unwrap();
        assert_eq!(
            (uart.endpoint.as_str(), uart.channel.as_str()),
            ("twin", "twin")
        );
        assert!(uart.groups.is_empty());
        // The member names are `hbs_wire`'s (design 11 rule 5): only the values are written.
        let other = changed(&reply(4), "[\"twin\"]", "[\"1\"]");
        assert_eq!(
            opened(&other, &console, &units),
            Err(Why::NotUnderstood(super::received(&other)))
        );
        // A type with channels takes another name for its one channel.
        let supply = std_type("supply");
        let named = changed(&reply(2), "[\"1\"]", "[\"twin\"]");
        assert_eq!(opened(&named, &supply, &units).unwrap().channel, "twin");
    }

    #[test]
    fn a_group_that_is_no_name_or_a_rating_this_version_does_not_know_is_not_understood() {
        let units = UnitTable::product();
        let supply = std_type("supply");
        // The member names are `hbs_wire`'s (design 11 rule 5): the changes are made at the
        // values. A group that is no name; a member of the first rating this version does not know
        // (after its maximum); a unit the table does not know.
        for (from, to) in [
            ("\"watchdog\"", "\"watch dog\""),
            ("\"V\"}},{", "\"V\"},\"rated_by\":\"vendor\"},{"),
            ("\"V\"}},{", "\"parsec\"}},{"),
        ] {
            let other = changed(&reply(2), from, to);
            assert_eq!(
                opened(&other, &supply, &units),
                Err(Why::NotUnderstood(super::received(&other))),
                "{to}"
            );
        }
    }

    /// The reply line of `transcript` with the id `rpc:<id>`.
    fn reply_of(transcript: &str, id: u32) -> Message {
        let quoted = format!("\"rpc:{id}\"");
        let line = transcript
            .lines()
            .find(|line| line.starts_with("< ") && line.contains(&quoted))
            .unwrap();
        Message::parse(&line.as_bytes()[2..]).unwrap()
    }

    fn not_understood(message: &Message) -> ExchangeOutcome {
        ExchangeOutcome::Unknown {
            cause: UnknownCause::NotUnderstood,
            detail: Detail {
                kind: "not_understood".to_owned(),
                text: Some(super::received(message)),
            },
        }
    }

    // `hbs_cli.md` 11.3, `device.subscribe`. The slips this catches: an id the connection already
    // gave, or an empty one, taken as a new subscription; an error reply mapped to another
    // outcome or without its detail.
    #[test]
    fn a_subscription_is_done_with_an_id_not_seen_before() {
        let done = reply_of(S1_BOOT, 11);
        assert_eq!(
            subscribed(&done, |_| false),
            (ExchangeOutcome::Done, Some("u1".to_owned()))
        );
        assert_eq!(
            subscribed(&done, |id| id == "u1"),
            (not_understood(&done), None)
        );
        let empty = changed(&done, "\"u1\"", "\"\"");
        assert_eq!(
            subscribed(&empty, |_| false),
            (not_understood(&empty), None)
        );
        let refused = reply_of(STREAM_FAULTS, 21);
        assert_eq!(
            subscribed(&refused, |_| false),
            (
                ExchangeOutcome::AdapterRejected {
                    detail: Detail {
                        kind: "rejected".to_owned(),
                        text: Some("subscription refused".to_owned()),
                    },
                },
                None
            )
        );
    }

    // `hbs_cli.md` 11.3, `device.mark`. The slips this catches: another `mark_seq`, a clock this
    // version does not know taken, an error reply with a `mark_seq`.
    #[test]
    fn a_barrier_is_done_with_its_mark_seq_and_a_clock_this_version_knows() {
        assert_eq!(
            marked(&reply_of(S1_BOOT, 12)),
            (ExchangeOutcome::Done, Some(0))
        );
        assert_eq!(
            marked(&reply_of(STREAM_FAULTS, 11)),
            (ExchangeOutcome::Done, Some(1))
        );
        let wall = changed(&reply_of(S1_BOOT, 12), "\"virtual\"", "\"wall\"");
        assert_eq!(marked(&wall), (not_understood(&wall), None));
        let refused = reply_of(STREAM_FAULTS, 23);
        assert_eq!(
            marked(&refused),
            (
                ExchangeOutcome::AdapterRejected {
                    detail: Detail {
                        kind: "rejected".to_owned(),
                        text: Some("mark refused".to_owned()),
                    },
                },
                None
            )
        );
    }
}
