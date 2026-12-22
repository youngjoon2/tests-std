//! The codec of device and control bodies: each body is one JSON object whose members are
//! written in the order of the protocol table (`hbs_wire.md` 3, 17.1), and read back with every
//! member this version does not know reported by its path (`hbs_wire.md` 5).

use hbs_schema::{ClockName, Origin};
use serde_json::value::RawValue;

use crate::common::{Known, RawJson, Received, WireError};
use crate::device::{
    ArgValue, Body, Close, Credit, DataValue, DeviceOpen, DeviceOpened, EVENT_ITEMS_MAX, Empty,
    Endpoint, ErrorData, ErrorKind, ErrorObject, Event, EventItem, Initialize, Initialized, Invoke,
    Invoked, Log, LogLevel, Mark, Marked, OpenMode, Outcome, PeerInfo, ReceivedEvent, ReceivedItem,
    Safe, SafeChannel, SafeDone, SafePlan, SafePlanEntry, SafePlanStored, SimAdvance, SimAdvanced,
    Subscribe, Subscribed, Through, ValueKind, ValueOut,
};
use crate::json::{self, Fields, Found, Kind, Node, Object};
use crate::session::ArgSlot;
use crate::time::{read_interval, write_interval};

/// How one body, or one object inside it, is written and read.
trait Shape: Sized {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError>;
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError>;
}

fn encode_body<T: Shape>(body: &T) -> Result<Box<RawValue>, WireError> {
    json::raw_value(json::object(|out| body.write(out))?)
}

fn decode_body<T: Shape>(raw: &RawValue) -> Result<Received<T>, WireError> {
    let node = json::read(raw.get())?;
    let mut fields = Fields::root(&node)?;
    let value = T::read(&mut fields)?;
    Ok(Received {
        value,
        unknown_fields: fields.finish(),
    })
}

macro_rules! bodies {
    ($($body:ty),+ $(,)?) => {
        $(
            impl Body for $body {
                fn encode(&self) -> Result<Box<RawValue>, WireError> {
                    encode_body(self)
                }

                fn decode(raw: &RawValue) -> Result<Received<Self>, WireError> {
                    decode_body(raw)
                }
            }
        )+
    };
}

mod bundle_c;
mod command;
mod control;
mod discovery;
mod program;
mod session;

bodies!(
    Initialize,
    Initialized,
    DeviceOpen,
    DeviceOpened,
    SafePlan,
    SafePlanStored,
    Invoke,
    Invoked,
    Safe,
    SafeDone,
    Close,
    Empty,
    SimAdvance,
    SimAdvanced,
    ErrorObject,
    Subscribe,
    Subscribed,
    Mark,
    Marked,
    Credit,
    Event,
    Log,
);

/// The spelling a [`Known`] value is written with. An unrecognized spelling that this version
/// knows cannot be written: read back it would be the known value, not what was written.
fn spelling<'k, T>(
    field: &str,
    known: &'k Known<T>,
    as_str: impl Fn(&T) -> &'static str,
    parse: impl Fn(&str) -> Option<T>,
) -> Result<&'k str, WireError> {
    match known {
        Known::Known(value) => Ok(as_str(value)),
        Known::Unrecognized(text) if parse(text).is_none() => Ok(text),
        Known::Unrecognized(text) => Err(WireError::Unencodable {
            detail: format!("{field}: {text} is a known spelling held as unrecognized"),
        }),
    }
}

/// A spelling from a closed table, or the text itself when the table does not know it.
fn known<T>(
    fields: &mut Fields<'_, '_>,
    key: &'static str,
    parse: impl Fn(&str) -> Option<T>,
) -> Result<Known<T>, WireError> {
    known_of(fields.req(key)?, key, parse)
}

/// The spelling `node` holds, known or kept as it is.
fn known_of<T>(
    node: &Node<'_>,
    key: &'static str,
    parse: impl Fn(&str) -> Option<T>,
) -> Result<Known<T>, WireError> {
    let text = node.string(key)?;
    Ok(match parse(&text) {
        Some(value) => Known::Known(value),
        None => Known::Unrecognized(text),
    })
}

impl Shape for PeerInfo {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("name", &self.name);
        out.string("version", &self.version);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(PeerInfo {
            name: fields.string("name")?,
            version: fields.string("version")?,
        })
    }
}

impl Shape for Initialize {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.number("protocol", self.protocol);
        out.object("host", |out| self.host.write(out))?;
        out.string("manifest_sha256", &self.manifest_sha256);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Initialize {
            protocol: fields.u32("protocol")?,
            host: fields.object("host", PeerInfo::read)?,
            manifest_sha256: fields.string("manifest_sha256")?,
        })
    }
}

impl Shape for Initialized {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.number("protocol", self.protocol);
        out.object("adapter", |out| self.adapter.write(out))?;
        out.string("manifest_sha256", &self.manifest_sha256);
        if let Some(value) = self.eof_deadline_ms {
            out.number("eof_deadline_ms", value);
        }
        if let Some(value) = self.latency_bound_ms {
            out.number("latency_bound_ms", value);
        }
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Initialized {
            protocol: fields.u32("protocol")?,
            adapter: fields.object("adapter", PeerInfo::read)?,
            manifest_sha256: fields.string("manifest_sha256")?,
            eof_deadline_ms: fields
                .opt("eof_deadline_ms")
                .map(|node| node.u64("eof_deadline_ms"))
                .transpose()?,
            latency_bound_ms: fields
                .opt("latency_bound_ms")
                .map(|node| node.u64("latency_bound_ms"))
                .transpose()?,
        })
    }
}

impl Shape for DeviceOpen {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("instance", &self.instance);
        out.string("driver", &self.driver);
        out.string("address", &self.address);
        if let Some(unit) = &self.unit {
            out.string("unit", unit);
        }
        out.raw("settings", self.settings.get());
        if let Some(target) = &self.target {
            out.raw("target", target.get());
        }
        let mode = spelling("mode", &self.mode, OpenMode::as_str, OpenMode::parse)?;
        out.string("mode", mode);
        out.number("deadline_ms", self.deadline_ms);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(DeviceOpen {
            instance: fields.string("instance")?,
            driver: fields.string("driver")?,
            address: fields.string("address")?,
            unit: fields.opt_string("unit")?,
            settings: fields.req("settings")?.raw_json(),
            target: fields.opt("target").map(Node::raw_json),
            mode: known(fields, "mode", OpenMode::parse)?,
            deadline_ms: fields.u64("deadline_ms")?,
        })
    }
}

impl Shape for Endpoint {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("id", &self.id);
        out.string("type", &self.type_id);
        out.strings("groups", &self.groups);
        out.strings("channels", &self.channels);
        out.raw("ratings", self.ratings.get());
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Endpoint {
            id: fields.string("id")?,
            type_id: fields.string("type")?,
            groups: fields.strings("groups")?,
            channels: fields.strings("channels")?,
            ratings: fields.req("ratings")?.raw_json(),
        })
    }
}

/// A reported read must contain at least one byte and preserve whole octets.
fn read_bytes_valid(reads: &[String]) -> bool {
    !reads.is_empty()
        && reads.iter().all(|text| {
            !text.is_empty()
                && text.len().is_multiple_of(2)
                && text
                    .bytes()
                    .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
        })
}

impl Shape for DeviceOpened {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("device", &self.device);
        match &self.identity {
            // `null` is the identity that is not there; an object is one that is.
            Some(identity) if identity.get().starts_with('{') => {
                out.raw("identity", identity.get())
            }
            Some(_) => {
                return Err(WireError::Unencodable {
                    detail: "identity: not a JSON object".to_owned(),
                });
            }
            None => out.null("identity"),
        }
        out.array("endpoints", |items| {
            self.endpoints
                .iter()
                .try_for_each(|endpoint| items.object(|out| endpoint.write(out)))
        })?;
        out.strings("sent", &self.sent);
        if let Some(bytes) = &self.received {
            if !read_bytes_valid(bytes) {
                return Err(WireError::Unencodable {
                    detail: "received: expected nonempty hexadecimal reads".into(),
                });
            }
            out.strings("received", bytes);
        }
        if let Some(lines) = &self.control_lines {
            out.object("control_lines", |out| lines.write(out))?;
        }
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let device = fields.string("device")?;
        let identity = fields.req("identity")?;
        let identity = match identity.kind {
            Kind::Null => None,
            Kind::Object(_) => Some(identity.raw_json()),
            _ => return Err(WireError::WrongType { field: "identity" }),
        };
        Ok(DeviceOpened {
            device,
            identity,
            endpoints: fields.objects("endpoints", Endpoint::read)?,
            sent: fields.strings("sent")?,
            received: if fields.opt("received").is_some() {
                let reads = fields.strings("received")?;
                if !read_bytes_valid(&reads) {
                    return Err(WireError::WrongType { field: "received" });
                }
                Some(reads)
            } else {
                None
            },
            control_lines: if fields.opt("control_lines").is_some() {
                Some(fields.object("control_lines", crate::device::ControlLines::read)?)
            } else {
                None
            },
        })
    }
}

impl Shape for SafePlanEntry {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("endpoint", &self.endpoint);
        out.string("channel", &self.channel);
        out.string("target", &self.target);
        out.number("delay_ms", self.delay_ms);
        out.number("grace_ms", self.grace_ms);
        session::write_entry_session(out, &self.session_id)
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(SafePlanEntry {
            endpoint: fields.string("endpoint")?,
            channel: fields.string("channel")?,
            target: fields.string("target")?,
            delay_ms: fields.u64("delay_ms")?,
            grace_ms: fields.u64("grace_ms")?,
            session_id: session::read_entry_session(fields)?,
        })
    }
}

impl Shape for SafePlan {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("device", &self.device);
        out.number("revision", self.revision);
        out.array("plan", |items| {
            self.plan
                .iter()
                .try_for_each(|entry| items.object(|out| entry.write(out)))
        })
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(SafePlan {
            device: fields.string("device")?,
            revision: fields.u64("revision")?,
            plan: fields.objects("plan", SafePlanEntry::read)?,
        })
    }
}

impl Shape for SafePlanStored {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.number("stored", self.stored);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(SafePlanStored {
            stored: fields.u64("stored")?,
        })
    }
}

/// The member `as` of a value (`hbs_wire.md` 4.1), after `value` and `unit`. A spelling this
/// version does not know is kept and written back as it was received.
fn write_kind(out: &mut Object<'_>, kind: &Option<Known<ValueKind>>) -> Result<(), WireError> {
    if let Some(kind) = kind {
        out.string(
            "as",
            spelling("as", kind, ValueKind::as_str, ValueKind::parse)?,
        );
    }
    Ok(())
}

fn read_kind(fields: &mut Fields<'_, '_>) -> Result<Option<Known<ValueKind>>, WireError> {
    kind_of(fields.opt("as"))
}

fn kind_of(node: Option<&Node<'_>>) -> Result<Option<Known<ValueKind>>, WireError> {
    node.map(|node| known_of(node, "as", ValueKind::parse))
        .transpose()
}

/// Whether the JSON value of an argument's `value` is one this version writes and reads: a
/// JSON string, or a JSON bool in an argument with `as` (a stage-1 argument was always a
/// string, and a bool is a value that is neither a quantity nor a word, `hbs_wire.md` 4.1).
fn argument_value(with_kind: bool, node: &Node<'_>) -> bool {
    match node.kind {
        Kind::String => node.string("value").is_ok(),
        Kind::Bool(_) => with_kind,
        _ => false,
    }
}

impl Shape for ArgValue {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        let text = self.value.get();
        let readable = serde_json::from_str::<String>(text).is_ok()
            || (self.kind.is_some() && serde_json::from_str::<bool>(text).is_ok());
        if !readable {
            return Err(WireError::Unencodable {
                detail: "value: an argument's value is a JSON string, or a JSON bool with as"
                    .to_owned(),
            });
        }
        out.raw("value", text);
        if let Some(unit) = &self.unit {
            out.string("unit", unit);
        }
        write_kind(out, &self.kind)
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let value = fields.req("value")?;
        let kind = fields.opt("as");
        if !argument_value(kind.is_some(), value) {
            return Err(WireError::WrongType { field: "value" });
        }
        Ok(ArgValue {
            value: value.raw_json(),
            unit: fields.opt_string("unit")?,
            kind: kind_of(kind)?,
        })
    }
}

impl Shape for Invoke {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("device", &self.device);
        out.string("endpoint", &self.endpoint);
        out.string("call", &self.call);
        out.string("verb", &self.verb);
        if let Some(channel) = &self.channel {
            out.string("channel", channel);
        }
        json::unique_keys("args", self.args.iter().map(|(name, _)| name.as_str()))?;
        out.object("args", |out| {
            self.args
                .iter()
                .try_for_each(|(name, arg)| out.object(name, |out| arg.write(out)))
        })?;
        out.number("deadline_ms", self.deadline_ms);
        session::write_artifact_dir(out, &self.artifact_dir);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let device = fields.string("device")?;
        let endpoint = fields.string("endpoint")?;
        let call = fields.string("call")?;
        let verb = fields.string("verb")?;
        let channel = fields.opt_string("channel")?;
        let args = fields.req("args")?;
        let args = fields.named(args, "args", |name, fields| {
            Ok((name.to_owned(), ArgSlot::read(fields)?))
        })?;
        Ok(Invoke {
            device,
            endpoint,
            call,
            verb,
            channel,
            args,
            deadline_ms: fields.u64("deadline_ms")?,
            artifact_dir: session::read_artifact_dir(fields)?,
        })
    }
}

impl Shape for ValueOut {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.raw("value", self.value.get());
        if let Some(unit) = &self.unit {
            out.string("unit", unit);
        }
        write_kind(out, &self.kind)?;
        let origin = spelling("origin", &self.origin, Origin::as_str, Origin::parse)?;
        out.string("origin", origin);
        out.array("t", |items| {
            write_interval(items, &self.t);
            Ok(())
        })?;
        let clock = spelling("clock", &self.clock, ClockName::as_str, ClockName::parse)?;
        out.string("clock", clock);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(ValueOut {
            value: fields.req("value")?.raw_json(),
            unit: fields.opt_string("unit")?,
            kind: read_kind(fields)?,
            origin: known(fields, "origin", Origin::parse)?,
            t: read_interval(fields.req("t")?, "t")?,
            clock: known(fields, "clock", ClockName::parse)?,
        })
    }
}

impl Shape for Invoked {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        let outcome = spelling("outcome", &self.outcome, Outcome::as_str, Outcome::parse)?;
        out.string("outcome", outcome);
        json::unique_keys("values", self.values.iter().map(|(name, _)| name.as_str()))?;
        out.object("values", |out| {
            self.values
                .iter()
                .try_for_each(|(name, value)| out.object(name, |out| value.write(out)))
        })?;
        session::write_basis(out, &self.basis)?;
        session::write_artifacts(out, &self.artifacts)
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let outcome = known(fields, "outcome", Outcome::parse)?;
        let values = fields.req("values")?;
        let values = fields.named(values, "values", |name, fields| {
            Ok((name.to_owned(), ValueOut::read(fields)?))
        })?;
        Ok(Invoked {
            outcome,
            values,
            basis: session::read_basis(fields)?,
            artifacts: session::read_artifacts(fields)?,
        })
    }
}

impl Shape for Safe {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("device", &self.device);
        out.number("deadline_ms", self.deadline_ms);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Safe {
            device: fields.string("device")?,
            deadline_ms: fields.u64("deadline_ms")?,
        })
    }
}

impl Shape for SafeChannel {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("endpoint", &self.endpoint);
        out.string("channel", &self.channel);
        out.bool("commanded", self.commanded);
        if let Some(reason) = &self.reason {
            out.object("reason", |out| reason.write(out))?;
        }
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let commanded = fields.bool("commanded")?;
        let reason = if fields.opt("reason").is_some() {
            Some(fields.object("reason", crate::device::SafeReason::read)?)
        } else {
            None
        };
        Ok(SafeChannel {
            endpoint: fields.string("endpoint")?,
            channel: fields.string("channel")?,
            commanded,
            reason,
        })
    }
}

impl Shape for SafeDone {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.array("channels", |items| {
            self.channels
                .iter()
                .try_for_each(|channel| items.object(|out| channel.write(out)))
        })?;
        session::write_safe_sessions(out, &self.sessions)
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(SafeDone {
            channels: fields.objects("channels", SafeChannel::read)?,
            sessions: session::read_safe_sessions(fields)?,
        })
    }
}

impl Shape for Close {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("device", &self.device);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Close {
            device: fields.string("device")?,
        })
    }
}

impl Shape for Empty {
    fn write(&self, _out: &mut Object<'_>) -> Result<(), WireError> {
        Ok(())
    }

    fn read(_fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Empty {})
    }
}

impl Shape for SimAdvance {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.number("to_ns", self.to_ns);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(SimAdvance {
            to_ns: fields.u64("to_ns")?,
        })
    }
}

impl Shape for SimAdvanced {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.number("delivered_through_ns", self.delivered_through_ns);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(SimAdvanced {
            delivered_through_ns: fields.u64("delivered_through_ns")?,
        })
    }
}

impl Shape for ErrorData {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        let kind = spelling("kind", &self.kind, ErrorKind::as_str, ErrorKind::parse)?;
        out.string("kind", kind);
        if let Some(detail) = &self.detail {
            out.string("detail", detail);
        }
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(ErrorData {
            kind: known(fields, "kind", ErrorKind::parse)?,
            detail: fields.opt_string("detail")?,
        })
    }
}

impl Shape for ErrorObject {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.number("code", self.code);
        out.string("message", &self.message);
        out.object("data", |out| self.data.write(out))
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(ErrorObject {
            code: fields.req("code")?.i64("code")?,
            message: fields.string("message")?,
            data: fields.object("data", ErrorData::read)?,
        })
    }
}

// ---- Bundle B (`hbs_wire.md` 17.1) ----

impl Shape for Subscribe {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("device", &self.device);
        out.string("endpoint", &self.endpoint);
        out.string("stream", &self.stream);
        if let Some(channel) = &self.channel {
            out.string("channel", channel);
        }
        out.number("credit", self.credit);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Subscribe {
            device: fields.string("device")?,
            endpoint: fields.string("endpoint")?,
            stream: fields.string("stream")?,
            channel: fields.opt_string("channel")?,
            credit: fields.u64("credit")?,
        })
    }
}

impl Shape for Subscribed {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("subscription", &self.subscription);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Subscribed {
            subscription: fields.string("subscription")?,
        })
    }
}

impl Shape for Mark {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("subscription", &self.subscription);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Mark {
            subscription: fields.string("subscription")?,
        })
    }
}

impl Shape for Marked {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.number("mark_seq", self.mark_seq);
        out.array("t", |items| {
            write_interval(items, &self.t);
            Ok(())
        })?;
        let clock = spelling("clock", &self.clock, ClockName::as_str, ClockName::parse)?;
        out.string("clock", clock);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Marked {
            mark_seq: fields.u64("mark_seq")?,
            t: read_interval(fields.req("t")?, "t")?,
            clock: known(fields, "clock", ClockName::parse)?,
        })
    }
}

impl Shape for Credit {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("subscription", &self.subscription);
        out.number("credit", self.credit);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Credit {
            subscription: fields.string("subscription")?,
            credit: fields.u64("credit")?,
        })
    }
}

impl Shape for DataValue {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.raw("value", self.value.get());
        if let Some(unit) = &self.unit {
            out.string("unit", unit);
        }
        write_kind(out, &self.kind)
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(DataValue {
            value: fields.req("value")?.raw_json(),
            unit: fields.opt_string("unit")?,
            kind: read_kind(fields)?,
        })
    }
}

impl Shape for EventItem {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.array("t", |items| {
            write_interval(items, &self.t);
            Ok(())
        })?;
        let clock = spelling("clock", &self.clock, ClockName::as_str, ClockName::parse)?;
        out.string("clock", clock);
        let origin = spelling("origin", &self.origin, Origin::as_str, Origin::parse)?;
        out.string("origin", origin);
        json::unique_keys("data", self.data.iter().map(|(name, _)| name.as_str()))?;
        out.object("data", |out| {
            self.data
                .iter()
                .try_for_each(|(name, value)| out.object(name, |out| value.write(out)))
        })
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let t = read_interval(fields.req("t")?, "t")?;
        let clock = known(fields, "clock", ClockName::parse)?;
        let origin = known(fields, "origin", Origin::parse)?;
        let data = fields.req("data")?;
        let data = fields.named(data, "data", |name, fields| {
            Ok((name.to_owned(), DataValue::read(fields)?))
        })?;
        Ok(EventItem {
            t,
            clock,
            origin,
            data,
        })
    }
}

impl Shape for Event {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        if self.items.len() > EVENT_ITEMS_MAX {
            return Err(WireError::Unencodable {
                detail: format!(
                    "items: {} items, more than {EVENT_ITEMS_MAX} in one message",
                    self.items.len()
                ),
            });
        }
        out.string("subscription", &self.subscription);
        out.number("seq", self.seq);
        out.array("items", |items| {
            self.items
                .iter()
                .try_for_each(|item| items.object(|out| item.write(out)))
        })?;
        if let Some(through) = &self.through {
            out.number("through_ns", through.ns);
            let clock = spelling("clock", &through.clock, ClockName::as_str, ClockName::parse)?;
            out.string("clock", clock);
        }
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let (event, kept) = read_event(fields)?;
        for item in kept {
            fields.adopt(item.found);
        }
        Ok(event)
    }
}

/// What a `device.event` holds of each item besides the item: its text as received and the
/// unknown members inside it.
struct Kept {
    text: RawJson,
    found: Found,
}

/// Reads a `device.event` body with each item's own unknown members kept apart from the
/// message's ([`Fields::apart`]): [`Event`]'s reading takes them back as the body's, and
/// [`event_received`] gives them with their item.
fn read_event(fields: &mut Fields<'_, '_>) -> Result<(Event, Vec<Kept>), WireError> {
    let subscription = fields.string("subscription")?;
    let seq = fields.u64("seq")?;
    let items = fields.req("items")?;
    if items.items("items")?.len() > EVENT_ITEMS_MAX {
        return Err(WireError::WrongType { field: "items" });
    }
    let (items, kept): (Vec<EventItem>, Vec<Kept>) = fields
        .apart(items, "items", &mut EventItem::read)?
        .into_iter()
        .map(|item| {
            (
                item.value,
                Kept {
                    text: item.text,
                    found: item.found,
                },
            )
        })
        .unzip();
    let ns = fields
        .opt("through_ns")
        .map(|node| node.u64("through_ns"))
        .transpose()?;
    let clock = fields
        .opt("clock")
        .map(|node| known_of(node, "clock", ClockName::parse))
        .transpose()?;
    // The watermark and its clock come together (B15), as the time members of a record line
    // and their clock do (`hbs_wire.md` 8).
    let through = match (ns, clock) {
        (Some(ns), Some(clock)) => Some(Through { ns, clock }),
        (None, None) => None,
        (Some(_), None) => return Err(WireError::Missing { field: "clock" }),
        (None, Some(_)) => return Err(WireError::WrongType { field: "clock" }),
    };
    let event = Event {
        subscription,
        seq,
        items,
        through,
    };
    Ok((event, kept))
}

/// `device.event` params as the host receives them (`hbs_wire.md` 23): the body as
/// [`Event`] reads it, each item with its text and its own unknown members, and the unknown
/// members outside every item. Which member an unknown one is inside is told by the reading,
/// not by its path.
pub(crate) fn event_received(raw: &RawValue) -> Result<ReceivedEvent, WireError> {
    let node = json::read(raw.get())?;
    let mut fields = Fields::root(&node)?;
    let (event, kept) = read_event(&mut fields)?;
    let Event {
        subscription,
        seq,
        items,
        through,
    } = event;
    let items = items
        .into_iter()
        .zip(kept)
        .map(|(item, kept)| ReceivedItem {
            item,
            text: kept.text,
            unknown_fields: kept.found.paths(),
        })
        .collect();
    // All known message fields are scalars or the items read apart above. Unknown
    // message members therefore belong to this root, even when a key contains dots.
    let unknown = fields.finish();
    let unknown_fields = node
        .entries("params")?
        .iter()
        .filter(|member| unknown.contains(&member.key))
        .map(|member| hbs_record::UnknownMember {
            path: member.key.clone(),
            raw: member.value.raw_json().get().to_owned(),
        })
        .collect();
    Ok(ReceivedEvent {
        subscription,
        seq,
        items,
        through,
        unknown_fields,
    })
}

impl Shape for Log {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        let level = spelling("level", &self.level, LogLevel::as_str, LogLevel::parse)?;
        out.string("level", level);
        out.string("text", &self.text);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Log {
            level: known(fields, "level", LogLevel::parse)?,
            text: fields.string("text")?,
        })
    }
}
