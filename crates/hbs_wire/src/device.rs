//! Protocol bundles A and B: the bodies of the host's requests and notifications and of the
//! adapter's replies and notifications, the JSON-RPC error object, the value conversions
//! against a declared type (both directions, on the host side and on the simulator side) and
//! the transcript mask (contract 18; contract 29b; plan 3.8, design 4).
//!
//! A body is the `params` or the `result` member of one JSON-RPC message, or its `error`
//! member. The envelope (`id`, `jsonrpc`, `method`) belongs to `hbs_rpc`. Members are written
//! in the order of the struct fields, which is the order of the table in `hbs_wire.md`.
//!
//! Contract 29b (S2-C2 row e2) added bundle B: the methods, their direction, kind and class
//! are real; the bodies, the `data` and `ratings` conversions are the stage stub
//! [`WireError::NotInThisStage`] (`hbs_wire.md` 17) until S2-N12.

use crate::common::{Known, RawJson, Received, WireError};
use crate::{json, mask};
use hbs_schema::{
    ClockName, Decimal, Origin, Quantity, Rating, TimeInterval, UnitTable, Value, ValueType,
};
use serde_json::value::RawValue;

/// The methods of bundles A and B, in the order of their protocol tables. Every method of
/// bundle A is a request from the host to the adapter; bundle B adds requests and
/// notifications in both directions ([`Method::direction`], [`Method::kind`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Method {
    Initialize,
    DeviceOpen,
    DeviceSafePlan,
    DeviceInvoke,
    DeviceSafe,
    DeviceClose,
    Shutdown,
    /// Simulator host only (the virtual time rule, `hbs_wire.md` 6).
    SimAdvance,
    /// Bundle B: subscribe to one event reading of one endpoint channel.
    DeviceSubscribe,
    /// Bundle B: the barrier of one subscription.
    DeviceMark,
    /// Bundle B: more credit for one subscription (a notification).
    DeviceCredit,
    /// Bundle B: items of one subscription (a notification from the adapter).
    DeviceEvent,
    /// Bundle B: one log line of the adapter (a notification from the adapter).
    Log,
}

/// The send and receive class of a message on the `hbs_rpc` lanes (contract 20, widened by
/// contract 29a): `Urgent`, then `Flow`, then `Normal`; `Lossy` is a receive class only.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageClass {
    Urgent,
    /// Sent on the `Flow` lane of `hbs_rpc` (credit, design 4 "credit").
    Flow,
    Normal,
    /// A received message that may be dropped when the queue is full (design 4 "손실 허용").
    Lossy,
}

/// Who writes a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    HostToAdapter,
    AdapterToHost,
}

/// Whether a message is a request (it has an `id` and gets one reply) or a notification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageKind {
    Request,
    Notification,
}

impl Method {
    /// Every method, bundle A first, each bundle in the order of its protocol table
    /// (`hbs_wire.md` 3 and 17.1).
    pub const ALL: [Method; 13] = [
        Method::Initialize,
        Method::DeviceOpen,
        Method::DeviceSafePlan,
        Method::DeviceInvoke,
        Method::DeviceSafe,
        Method::DeviceClose,
        Method::Shutdown,
        Method::SimAdvance,
        Method::DeviceSubscribe,
        Method::DeviceMark,
        Method::DeviceCredit,
        Method::DeviceEvent,
        Method::Log,
    ];

    /// The method name on the wire.
    pub fn as_str(&self) -> &'static str {
        match self {
            Method::Initialize => "initialize",
            Method::DeviceOpen => "device.open",
            Method::DeviceSafePlan => "device.safe_plan",
            Method::DeviceInvoke => "device.invoke",
            Method::DeviceSafe => "device.safe",
            Method::DeviceClose => "device.close",
            Method::Shutdown => "shutdown",
            Method::SimAdvance => "sim.advance",
            Method::DeviceSubscribe => "device.subscribe",
            Method::DeviceMark => "device.mark",
            Method::DeviceCredit => "device.credit",
            Method::DeviceEvent => "device.event",
            Method::Log => "log",
        }
    }

    /// The method with exactly this name. `None` for every other text, also for the methods
    /// of later bundles.
    pub fn parse(text: &str) -> Option<Method> {
        Method::ALL
            .into_iter()
            .find(|method| method.as_str() == text)
    }

    /// The class of the message (`hbs_wire.md` 3 and 17.1): `device.safe` is urgent,
    /// `device.credit` is sent on the flow lane, `log` may be dropped when received, every
    /// other method is normal. A host builds its receive classification from this table and
    /// states its own overrides (`device.credit` is received `Normal` by the simulator).
    pub fn class(&self) -> MessageClass {
        match self {
            Method::DeviceSafe => MessageClass::Urgent,
            Method::DeviceCredit => MessageClass::Flow,
            Method::Log => MessageClass::Lossy,
            _ => MessageClass::Normal,
        }
    }

    /// Who writes the message: `device.event` and `log` come from the adapter, every other
    /// method from the host.
    pub fn direction(&self) -> Direction {
        match self {
            Method::DeviceEvent | Method::Log => Direction::AdapterToHost,
            _ => Direction::HostToAdapter,
        }
    }

    /// `device.credit`, `device.event` and `log` are notifications; every other method is a
    /// request.
    pub fn kind(&self) -> MessageKind {
        match self {
            Method::DeviceCredit | Method::DeviceEvent | Method::Log => MessageKind::Notification,
            _ => MessageKind::Request,
        }
    }
}

/// The kind of a value that is neither a quantity nor a word: the member `as` beside `value`
/// in the record lines, in `values` and `args` of bundle A and in `data` of bundle B
/// (`hbs_wire.md` 4.1, ADR 0028 D).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueKind {
    Text,
    Int,
    Bool,
    Bytes,
    Address,
    /// A path as written (`Value::Path`), an image value too: the declared type, not the
    /// value, says that a path names an image (contract 29c, S2-C decisions 23 item 5).
    Path,
    /// The name of a role (`Value::Role`, contract 29c).
    Role,
}

impl ValueKind {
    /// Every kind, in the order of the spelling table.
    pub const ALL: [ValueKind; 7] = [
        ValueKind::Text,
        ValueKind::Int,
        ValueKind::Bool,
        ValueKind::Bytes,
        ValueKind::Address,
        ValueKind::Path,
        ValueKind::Role,
    ];

    /// The spelling: `text`, `int`, `bool`, `bytes`, `address`, `path`, `role`.
    pub fn as_str(&self) -> &'static str {
        match self {
            ValueKind::Text => "text",
            ValueKind::Int => "int",
            ValueKind::Bool => "bool",
            ValueKind::Bytes => "bytes",
            ValueKind::Address => "address",
            ValueKind::Path => "path",
            ValueKind::Role => "role",
        }
    }

    /// The kind with exactly this spelling.
    pub fn parse(text: &str) -> Option<ValueKind> {
        ValueKind::ALL
            .into_iter()
            .find(|kind| kind.as_str() == text)
    }
}

/// One body of bundle A or B: the `params` of a request or a notification, the `result` of a
/// reply, or the `error` of a reply ([`ErrorObject`]).
pub trait Body: Sized {
    /// The body as one JSON object, members in field order, no insignificant white space.
    fn encode(&self) -> Result<Box<RawValue>, WireError>;
    /// The body from one JSON object, with the names of the members this version does not
    /// know.
    fn decode(raw: &RawValue) -> Result<Received<Self>, WireError>;
}

/// `host` of `initialize` and `adapter` of its result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerInfo {
    pub name: String,
    pub version: String,
}

/// `initialize` params.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Initialize {
    pub protocol: u32,
    pub host: PeerInfo,
    /// The 64 lowercase hex digits of the registry digest (without `sha256:`).
    pub manifest_sha256: String,
}

/// `initialize` result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Initialized {
    pub protocol: u32,
    pub adapter: PeerInfo,
    pub manifest_sha256: String,
}

/// `mode` of `device.open`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenMode {
    Normal,
    SafeOnly,
}

impl OpenMode {
    /// The spelling: `normal`, `safe_only`.
    pub fn as_str(&self) -> &'static str {
        match self {
            OpenMode::Normal => "normal",
            OpenMode::SafeOnly => "safe_only",
        }
    }

    /// The mode with exactly this spelling.
    pub fn parse(text: &str) -> Option<OpenMode> {
        match text {
            "normal" => Some(OpenMode::Normal),
            "safe_only" => Some(OpenMode::SafeOnly),
            _ => None,
        }
    }
}

/// `device.open` params. `unit` and `target` are absent when `None`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceOpen {
    pub instance: String,
    pub driver: String,
    pub address: String,
    pub unit: Option<String>,
    /// Opaque in bundle A: an object whose content later contracts define.
    pub settings: RawJson,
    /// Opaque in bundle A.
    pub target: Option<RawJson>,
    pub mode: Known<OpenMode>,
    pub deadline_ms: u64,
}

/// One entry of `endpoints` in the `device.open` result. `type_id` is the member `type`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Endpoint {
    pub id: String,
    pub type_id: String,
    pub groups: Vec<String>,
    pub channels: Vec<String>,
    /// Opaque in bundle A.
    pub ratings: RawJson,
}

/// `device.open` result. `identity` is `null` when `None`; `sent` holds the bytes the open
/// sent to the device, one hex string per write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceOpened {
    pub device: String,
    /// Opaque in bundle A.
    pub identity: Option<RawJson>,
    pub endpoints: Vec<Endpoint>,
    pub sent: Vec<String>,
}

/// One entry of the safe plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafePlanEntry {
    pub endpoint: String,
    pub channel: String,
    /// The name of the verb that reaches the safe state (OD-33).
    pub target: String,
    /// From the start of the plan's execution.
    pub delay_ms: u64,
    /// How long an uninterruptible action in progress may go on first.
    pub grace_ms: u64,
}

/// `device.safe_plan` params.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafePlan {
    pub device: String,
    pub revision: u64,
    pub plan: Vec<SafePlanEntry>,
}

/// `device.safe_plan` result: the stored revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafePlanStored {
    pub stored: u64,
}

/// One argument of `device.invoke`: a decimal string with its unit, or a word, integer or
/// text without one. `value` is the JSON text of the member `value`; in this version it is
/// always a JSON string (a `Bool` argument, a JSON bool with `as`, is S2-N12's, `hbs_wire.md`
/// 4.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgValue {
    pub value: RawJson,
    pub unit: Option<String>,
    /// The member `as` (contract 29b). `None` when absent; in this version the codec reads
    /// it as a member it does not know and refuses to write `Some` (S2-N12).
    pub kind: Option<Known<ValueKind>>,
}

/// `device.invoke` params. `args` is an object; its members are in this order. `channel` is
/// absent when `None`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invoke {
    pub device: String,
    pub endpoint: String,
    /// The call serial (`c1`, `c2`, ...).
    pub call: String,
    /// A verb, or the name of a level reading (OD-2).
    pub verb: String,
    pub channel: Option<String>,
    pub args: Vec<(String, ArgValue)>,
    pub deadline_ms: u64,
}

/// `outcome` of `device.invoke`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Done,
    /// The device answered with a refusal.
    Rejected,
    Failed,
}

impl Outcome {
    /// The spelling: `done`, `rejected`, `failed`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Outcome::Done => "done",
            Outcome::Rejected => "rejected",
            Outcome::Failed => "failed",
        }
    }

    /// The outcome with exactly this spelling.
    pub fn parse(text: &str) -> Option<Outcome> {
        match text {
            "done" => Some(Outcome::Done),
            "rejected" => Some(Outcome::Rejected),
            "failed" => Some(Outcome::Failed),
            _ => None,
        }
    }
}

/// One returned value, as the adapter reported it. `value` is the JSON text of the member
/// `value` (a string or a JSON bool); it is checked against the declared type only by
/// [`value_from_wire`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueOut {
    pub value: RawJson,
    pub unit: Option<String>,
    /// The member `as` (contract 29b), after `unit`. `None` when absent; in this version the
    /// codec reads it as a member it does not know and refuses to write `Some` (S2-N12).
    pub kind: Option<Known<ValueKind>>,
    pub origin: Known<Origin>,
    pub t: TimeInterval,
    pub clock: Known<ClockName>,
}

/// `device.invoke` result. `values` is an object; its members are in this order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invoked {
    pub outcome: Known<Outcome>,
    pub values: Vec<(String, ValueOut)>,
}

/// `device.safe` params.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Safe {
    pub device: String,
    pub deadline_ms: u64,
}

/// One entry of the `device.safe` result: whether the adapter sent the plan's verb.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeChannel {
    pub endpoint: String,
    pub channel: String,
    pub commanded: bool,
}

/// `device.safe` result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeDone {
    pub channels: Vec<SafeChannel>,
}

/// `device.close` params.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Close {
    pub device: String,
}

/// The empty object: `shutdown` params, `device.close` and `shutdown` results.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Empty {}

/// `sim.advance` params: an absolute virtual time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimAdvance {
    pub to_ns: u64,
}

/// `sim.advance` result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimAdvanced {
    pub delivered_through_ns: u64,
}

/// The kind of an error reply (design 4). `Rejected` here means refused before the device
/// was touched; the device's own refusal is [`Outcome::Rejected`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    NotSent,
    Rejected,
    OutcomeUnknown,
    Io,
    Unsupported,
    OutOfRange,
}

impl ErrorKind {
    /// Every kind, in the order of their codes.
    pub const ALL: [ErrorKind; 6] = [
        ErrorKind::NotSent,
        ErrorKind::Rejected,
        ErrorKind::OutcomeUnknown,
        ErrorKind::Io,
        ErrorKind::Unsupported,
        ErrorKind::OutOfRange,
    ];

    /// The JSON-RPC `code` of this kind: 1 to 6 in the order of [`ErrorKind::ALL`] (OD-16).
    pub fn code(&self) -> i64 {
        match self {
            ErrorKind::NotSent => 1,
            ErrorKind::Rejected => 2,
            ErrorKind::OutcomeUnknown => 3,
            ErrorKind::Io => 4,
            ErrorKind::Unsupported => 5,
            ErrorKind::OutOfRange => 6,
        }
    }

    /// The spelling, also the JSON-RPC `message` of the error.
    pub fn as_str(&self) -> &'static str {
        match self {
            ErrorKind::NotSent => "not_sent",
            ErrorKind::Rejected => "rejected",
            ErrorKind::OutcomeUnknown => "outcome_unknown",
            ErrorKind::Io => "io",
            ErrorKind::Unsupported => "unsupported",
            ErrorKind::OutOfRange => "out_of_range",
        }
    }

    /// The kind with exactly this spelling.
    pub fn parse(text: &str) -> Option<ErrorKind> {
        ErrorKind::ALL
            .into_iter()
            .find(|kind| kind.as_str() == text)
    }
}

/// `data` of the error object. `detail` is free text; nothing reads meaning from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorData {
    pub kind: Known<ErrorKind>,
    pub detail: Option<String>,
}

/// The whole JSON-RPC `error` member of a reply. `code` and `message` are kept as received;
/// the meaning is `data.kind` alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorObject {
    pub code: i64,
    pub message: String,
    pub data: ErrorData,
}

/// Why a returned value does not fit its declared type. Each variant keeps what was
/// received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueFault {
    /// The value is not of the declared type: the JSON text of `value` as received.
    NotOfType { raw: String },
    /// A quantity whose unit symbol is not in the unit table, or not of the declared
    /// dimension.
    UnitUnknown { symbol: String },
    /// A quantity without `unit`.
    UnitMissing,
    /// The stage stub (plan C-1) of [`data_from_wire`]: nothing was read.
    NotInThisStage,
}

/// The wire form of an argument value (host side): a quantity is its decimal text in the
/// standard spelling of [`Decimal`] and its unit symbol, an integer its signed decimal text, a
/// word or a text its characters, each as a JSON string. A `Bool` argument has no spelling in
/// this version: [`WireError::Unencodable`]. No `as` is written yet (S2-N12, `hbs_wire.md`
/// 4.1).
pub fn value_to_wire(value: &Value) -> Result<ArgValue, WireError> {
    let (value, unit) = match value {
        Value::Quantity(quantity) => (
            quantity.value.to_string(),
            Some(quantity.unit.symbol.clone()),
        ),
        Value::Int(number) => (number.to_string(), None),
        Value::Word(word) => (word.as_str().to_owned(), None),
        Value::Text(text) => (text.clone(), None),
        Value::Bool(_) => {
            return Err(WireError::Unencodable {
                detail: "a Bool argument has no spelling in bundle A".to_owned(),
            });
        }
        _ => {
            return Err(WireError::Unencodable {
                detail: "a kind of value bundle A does not know".to_owned(),
            });
        }
    };
    Ok(ArgValue {
        value: RawJson::new(json::raw_value(json::escaped(&value))?),
        unit,
        kind: None,
    })
}

/// Reads one returned value against the type its declaration gives (host side). With
/// [`arg_from_wire`], the only place a wire value becomes a [`Value`]. The origin, the time
/// and the clock are not looked at, and a quantity keeps the unit it came in.
pub fn value_from_wire(
    raw: &ValueOut,
    expected: &ValueType,
    units: &UnitTable,
) -> Result<Value, ValueFault> {
    let text = raw.value.get();
    let scalar = if let Ok(string) = serde_json::from_str::<String>(text) {
        Scalar::Text(string)
    } else if let Ok(flag) = serde_json::from_str::<bool>(text) {
        Scalar::Bool(flag)
    } else {
        Scalar::Other
    };
    checked(scalar, raw.unit.as_deref(), expected, units, || {
        text.to_owned()
    })
}

/// Reads one argument of a `device.invoke` against the type of the parameter its declaration
/// gives (simulator side, `hbs_wire.md` 4). The same rules as [`value_from_wire`], on the
/// argument's `value` and `unit`. In this version an argument's value is a JSON string;
/// any other JSON value is [`ValueFault::NotOfType`], so a `Bool` parameter takes no argument.
///
/// The raw text of [`ValueFault::NotOfType`] is the argument's string written again with the
/// standard escapes of this crate's writer, not with the escapes it was received with:
/// `"\u0031x"` and `"1x"` both give `"1x"`, the answer from before contract 29b kept the
/// received text (W-1, `hbs_wire.md` 4). A value that is no JSON string is its JSON text as
/// held.
pub fn arg_from_wire(
    raw: &ArgValue,
    expected: &ValueType,
    units: &UnitTable,
) -> Result<Value, ValueFault> {
    let text = raw.value.get();
    let scalar = match serde_json::from_str::<String>(text) {
        Ok(string) => Scalar::Text(string),
        Err(_) => Scalar::Other,
    };
    checked(scalar, raw.unit.as_deref(), expected, units, || {
        standard_spelling(text)
    })
}

/// A JSON string in the standard escapes of [`json::escaped`], any other JSON text as it is.
/// Only the raw text of a fault is built with it, so the string is read a second time there
/// and not for every argument.
fn standard_spelling(text: &str) -> String {
    match serde_json::from_str::<String>(text) {
        Ok(string) => json::escaped(&string),
        Err(_) => text.to_owned(),
    }
}

/// The wire form of one returned value (simulator side, `hbs_wire.md` 4): the value in the
/// spelling of [`value_to_wire`] as a JSON string (a JSON bool for a `Bool`), its unit symbol
/// for a quantity, and the origin, time and clock given with it.
pub fn value_out_to_wire(
    value: &Value,
    origin: Origin,
    t: TimeInterval,
    clock: ClockName,
) -> Result<ValueOut, WireError> {
    let (value, unit) = match value {
        Value::Bool(flag) => (RawJson::new(json::raw_value(flag.to_string())?), None),
        other => {
            let arg = value_to_wire(other)?;
            (arg.value, arg.unit)
        }
    };
    Ok(ValueOut {
        value,
        unit,
        kind: None,
        origin: Known::Known(origin),
        t,
        clock: Known::Known(clock),
    })
}

/// What the JSON value of a returned value or of an argument is.
enum Scalar {
    Text(String),
    Bool(bool),
    Other,
}

/// The value against its declared type (`hbs_wire.md` 4). A quantity is looked at in this
/// order: its JSON type, a missing unit, a unit that is not in `units` or of another
/// dimension, then its number. Every other mismatch is [`ValueFault::NotOfType`] with `raw`.
fn checked(
    scalar: Scalar,
    unit: Option<&str>,
    expected: &ValueType,
    units: &UnitTable,
    raw: impl Fn() -> String,
) -> Result<Value, ValueFault> {
    let not_of_type = || ValueFault::NotOfType { raw: raw() };
    if let ValueType::Quantity(dimension) = expected {
        let Scalar::Text(text) = scalar else {
            return Err(not_of_type());
        };
        let Some(symbol) = unit else {
            return Err(ValueFault::UnitMissing);
        };
        let Some(unit) = units
            .lookup(symbol)
            .filter(|unit| unit.dimension == *dimension)
        else {
            return Err(ValueFault::UnitUnknown {
                symbol: symbol.to_owned(),
            });
        };
        let value = Decimal::parse(&text).map_err(|_| not_of_type())?;
        return Ok(Value::Quantity(Quantity {
            value,
            unit: unit.clone(),
        }));
    }
    if unit.is_some() {
        return Err(not_of_type());
    }
    let value = match (expected, scalar) {
        (ValueType::Int, Scalar::Text(text)) => integer(&text).map(Value::Int),
        (ValueType::Bool, Scalar::Bool(flag)) => Some(Value::Bool(flag)),
        (ValueType::Text, Scalar::Text(text)) => Some(Value::Text(text)),
        (ValueType::Enum(words), Scalar::Text(text)) => words
            .iter()
            .find(|word| word.as_str() == text)
            .map(|word| Value::Word(word.clone())),
        _ => None,
    };
    value.ok_or_else(not_of_type)
}

/// A decimal integer: the grammar of [`Decimal::parse`] without a fraction.
fn integer(text: &str) -> Option<i128> {
    Decimal::parse(text)
        .ok()
        .filter(|number| number.scale() == 0)
        .map(|number| number.mantissa())
}

// ---- Bundle B (contract 29b, `hbs_wire.md` 17) ----

/// `device.subscribe` params (a request, host to adapter). `channel` is absent when `None`.
/// `stream` is the name of the event reading; `credit` is the initial credit (B7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subscribe {
    pub device: String,
    pub endpoint: String,
    pub stream: String,
    pub channel: Option<String>,
    pub credit: u64,
}

/// `device.subscribe` result: the subscription id the adapter chose (B2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subscribed {
    pub subscription: String,
}

/// `device.mark` params (a request, host to adapter): the barrier of one subscription (B11).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    pub subscription: String,
}

/// `device.mark` result: the `seq` of the last `device.event` sent for the subscription (0
/// when none was sent), and the adapter's own report of the instant, with its clock (B11,
/// B14). The engine does not judge by `t` (design 7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marked {
    pub mark_seq: u64,
    pub t: TimeInterval,
    pub clock: Known<ClockName>,
}

/// `device.credit` params (a notification, host to adapter): `credit` more `device.event`
/// messages for the subscription (B6, B7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Credit {
    pub subscription: String,
    pub credit: u64,
}

/// One value of an item's `data`: the spelling of a returned value (`hbs_wire.md` 4) without
/// `origin`, `t` and `clock`, which are per item. `value` is the JSON text of the member
/// `value`; it is checked against the declared field type only by [`data_from_wire`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataValue {
    pub value: RawJson,
    pub unit: Option<String>,
    /// The member `as`, after `unit` (`hbs_wire.md` 4.1).
    pub kind: Option<Known<ValueKind>>,
}

/// One item of a `device.event`: the adapter's interval and clock, the origin it gives, and
/// the fields of the event reading in the order received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventItem {
    pub t: TimeInterval,
    pub clock: Known<ClockName>,
    pub origin: Known<Origin>,
    pub data: Vec<(String, DataValue)>,
}

/// The watermark of a `device.event`: the two members `through_ns` and `clock`, present
/// together or not at all (B15).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Through {
    pub ns: u64,
    pub clock: Known<ClockName>,
}

/// `device.event` params (a notification, adapter to host). `seq` counts the messages of the
/// subscription from 1 (B10); `items` is always present and may be empty, at most
/// [`EVENT_ITEMS_MAX`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub subscription: String,
    pub seq: u64,
    pub items: Vec<EventItem>,
    pub through: Option<Through>,
}

/// `level` of `log`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
}

impl LogLevel {
    /// Every level, in the order of the spelling table.
    pub const ALL: [LogLevel; 4] = [
        LogLevel::Error,
        LogLevel::Warn,
        LogLevel::Info,
        LogLevel::Debug,
    ];

    /// The spelling: `error`, `warn`, `info`, `debug`.
    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Error => "error",
            LogLevel::Warn => "warn",
            LogLevel::Info => "info",
            LogLevel::Debug => "debug",
        }
    }

    /// The level with exactly this spelling.
    pub fn parse(text: &str) -> Option<LogLevel> {
        LogLevel::ALL
            .into_iter()
            .find(|level| level.as_str() == text)
    }
}

/// `log` params (a notification, adapter to host). `text` is free text; nothing reads meaning
/// from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Log {
    pub level: Known<LogLevel>,
    pub text: String,
}

/// The most items one `device.event` holds. Decoding refuses more with
/// `WrongType { field: "items" }`; a simulator instant with more items is split into several
/// messages, each of which costs one credit (`hbs_wire.md` 17.1). The bound keeps one message
/// well below the line limit of `hbs_rpc` for items of the declared types.
pub const EVENT_ITEMS_MAX: usize = 32;

macro_rules! bodies_not_in_this_stage {
    ($($body:ty),+ $(,)?) => {
        $(
            /// Stage stub (plan C-1): `Err(WireError::NotInThisStage)` both ways; S2-N12.
            impl Body for $body {
                fn encode(&self) -> Result<Box<RawValue>, WireError> {
                    Err(WireError::NotInThisStage)
                }

                fn decode(_raw: &RawValue) -> Result<Received<Self>, WireError> {
                    Err(WireError::NotInThisStage)
                }
            }
        )+
    };
}

bodies_not_in_this_stage!(Subscribe, Subscribed, Mark, Marked, Credit, Event, Log);

/// Reads one field of an event item against the type its event reading declares for that
/// field (host side). The same rules as [`value_from_wire`], with `as` (`hbs_wire.md` 4.1).
///
/// Stage stub (plan C-1): `Err(ValueFault::NotInThisStage)`; S2-N12.
pub fn data_from_wire(
    _raw: &DataValue,
    _expected: &ValueType,
    _units: &UnitTable,
) -> Result<Value, ValueFault> {
    Err(ValueFault::NotInThisStage)
}

/// The wire form of one field of an event item (simulator side): the spelling of
/// [`value_out_to_wire`] without origin, time and clock, with `as` (`hbs_wire.md` 4.1).
///
/// Stage stub (plan C-1): `Err(WireError::NotInThisStage)`; S2-N12.
pub fn data_to_wire(_value: &Value) -> Result<DataValue, WireError> {
    Err(WireError::NotInThisStage)
}

/// The ratings of an endpoint of the `device.open` result (host side): the content of the
/// opaque member `ratings` (`hbs_wire.md` 17.3). `ratings` is a JSON object whose member
/// `items` holds the elements `{kind, min?, max}` of annex B OD-D-10 (a), one per limit kind;
/// `{}` is no rating. The ratings come in the order received, their quantities in units of
/// `units`; members this version does not know are named in
/// [`Received::unknown_fields`] by their path from the `ratings` object (`items.0.extra`).
///
/// Stage stub (plan C-1): `Err(WireError::NotInThisStage)`; S2-N12.
pub fn ratings_from_wire(
    _raw: &RawJson,
    _units: &UnitTable,
) -> Result<Received<Vec<Rating>>, WireError> {
    Err(WireError::NotInThisStage)
}

/// The member `ratings` of an endpoint for these ratings (simulator side, `hbs_wire.md`
/// 17.3): `{}` for none, as a stage-1 session writes it, otherwise the elements
/// `{kind, min?, max}` in the given order under `items`. Two ratings of one kind are
/// [`WireError::Unencodable`].
///
/// Stage stub (plan C-1): `Err(WireError::NotInThisStage)`; S2-N12.
pub fn ratings_to_wire(_ratings: &[Rating]) -> Result<RawJson, WireError> {
    Err(WireError::NotInThisStage)
}

/// Members of a message line that differ between runs and builds, written `*` in the
/// reference transcripts: `params.host.version` of an `initialize` request and
/// `result.adapter.version` of its result.
pub const MASKED_TRANSCRIPT_FIELDS: [&str; 2] = ["host.version", "adapter.version"];

/// One message line as written on the wire (no prefix, no line ending) with the members of
/// [`MASKED_TRANSCRIPT_FIELDS`] written `*`: `params.host.version` when `method` is
/// `initialize`, and `result.adapter.version` when `result.adapter` is an object with a
/// `version`. Every other byte stays as it is, and every other line comes back unchanged. A
/// line that is not one JSON object is [`WireError::NotObject`].
pub fn mask_transcript_line(line: &str) -> Result<String, WireError> {
    mask::transcript_line(line)
}
