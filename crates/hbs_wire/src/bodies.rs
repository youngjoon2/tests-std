//! The codec of the bundle-A bodies (those of bundle B are S2-N12's): each body is one JSON
//! object whose members are written in the order of the protocol table (`hbs_wire.md` 3), and
//! read back with every member this version does not know reported by its path
//! (`hbs_wire.md` 5).

use hbs_schema::{ClockName, Origin};
use serde_json::value::RawValue;

use crate::common::{Known, Received, WireError};
use crate::device::{
    ArgValue, Body, Close, DeviceOpen, DeviceOpened, Empty, Endpoint, ErrorData, ErrorKind,
    ErrorObject, Initialize, Initialized, Invoke, Invoked, OpenMode, Outcome, PeerInfo, Safe,
    SafeChannel, SafeDone, SafePlan, SafePlanEntry, SafePlanStored, SimAdvance, SimAdvanced,
    ValueKind, ValueOut,
};
use crate::json::{self, Fields, Kind, Node, Object};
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
    let text = fields.string(key)?;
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
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Initialized {
            protocol: fields.u32("protocol")?,
            adapter: fields.object("adapter", PeerInfo::read)?,
            manifest_sha256: fields.string("manifest_sha256")?,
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
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(SafePlanEntry {
            endpoint: fields.string("endpoint")?,
            channel: fields.string("channel")?,
            target: fields.string("target")?,
            delay_ms: fields.u64("delay_ms")?,
            grace_ms: fields.u64("grace_ms")?,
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

/// The member `as` of a value (contract 29b): writing and reading it are S2-N12's
/// (`hbs_wire.md` 4.1). Until then a value with `as` is not written, and a received `as` is a
/// member this version does not know.
fn no_kind_yet(kind: &Option<Known<ValueKind>>) -> Result<(), WireError> {
    match kind {
        None => Ok(()),
        Some(_) => Err(WireError::Unencodable {
            detail: "as: the kind of a value is not written in this version".to_owned(),
        }),
    }
}

impl Shape for ArgValue {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        no_kind_yet(&self.kind)?;
        // An argument's value is a JSON string in this version (`hbs_wire.md` 3): another
        // JSON value would not be read back.
        if serde_json::from_str::<String>(self.value.get()).is_err() {
            return Err(WireError::Unencodable {
                detail: "value: an argument's value is a JSON string in this version".to_owned(),
            });
        }
        out.raw("value", self.value.get());
        if let Some(unit) = &self.unit {
            out.string("unit", unit);
        }
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let value = fields.req("value")?;
        value.string("value")?;
        Ok(ArgValue {
            value: value.raw_json(),
            unit: fields.opt_string("unit")?,
            kind: None,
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
            Ok((name.to_owned(), ArgValue::read(fields)?))
        })?;
        Ok(Invoke {
            device,
            endpoint,
            call,
            verb,
            channel,
            args,
            deadline_ms: fields.u64("deadline_ms")?,
        })
    }
}

impl Shape for ValueOut {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        no_kind_yet(&self.kind)?;
        out.raw("value", self.value.get());
        if let Some(unit) = &self.unit {
            out.string("unit", unit);
        }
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
            kind: None,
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
        })
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let outcome = known(fields, "outcome", Outcome::parse)?;
        let values = fields.req("values")?;
        let values = fields.named(values, "values", |name, fields| {
            Ok((name.to_owned(), ValueOut::read(fields)?))
        })?;
        Ok(Invoked { outcome, values })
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
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(SafeChannel {
            endpoint: fields.string("endpoint")?,
            channel: fields.string("channel")?,
            commanded: fields.bool("commanded")?,
        })
    }
}

impl Shape for SafeDone {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.array("channels", |items| {
            self.channels
                .iter()
                .try_for_each(|channel| items.object(|out| channel.write(out)))
        })
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(SafeDone {
            channels: fields.objects("channels", SafeChannel::read)?,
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
