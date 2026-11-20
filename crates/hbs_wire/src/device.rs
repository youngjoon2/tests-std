//! Protocol bundle A: the bodies of the host's requests and of the adapter's replies, the
//! JSON-RPC error object, the value conversions against a declared type (both directions, on
//! the host side and on the simulator side) and the transcript mask (contract 18; plan 3.8,
//! design 4).
//!
//! A body is the `params` or the `result` member of one JSON-RPC message, or its `error`
//! member. The envelope (`id`, `jsonrpc`, `method`) belongs to `hbs_rpc`. Members are written
//! in the order of the struct fields, which is the order of the table in `hbs_wire.md`.

use crate::common::{Known, RawJson, Received, WireError};
use crate::{json, mask};
use hbs_schema::{ClockName, Decimal, Origin, Quantity, TimeInterval, UnitTable, Value, ValueType};
use serde_json::value::RawValue;

/// The methods of bundle A, host to adapter. Bundle A has no adapter-to-host message.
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
}

/// The send class of a message on the `hbs_rpc` lanes (contract 20).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageClass {
    Urgent,
    Normal,
}

impl Method {
    /// Every method of bundle A, in the order of the protocol table.
    pub const ALL: [Method; 8] = [
        Method::Initialize,
        Method::DeviceOpen,
        Method::DeviceSafePlan,
        Method::DeviceInvoke,
        Method::DeviceSafe,
        Method::DeviceClose,
        Method::Shutdown,
        Method::SimAdvance,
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
        }
    }

    /// The method with exactly this name. `None` for every other text, also for the methods
    /// of later bundles.
    pub fn parse(text: &str) -> Option<Method> {
        Method::ALL
            .into_iter()
            .find(|method| method.as_str() == text)
    }

    /// The lane the host sends it on: `device.safe` is urgent, every other method of bundle A
    /// is normal.
    pub fn class(&self) -> MessageClass {
        match self {
            Method::DeviceSafe => MessageClass::Urgent,
            _ => MessageClass::Normal,
        }
    }
}

/// One body of bundle A: the `params` of a request, the `result` of a reply, or the `error`
/// of a reply ([`ErrorObject`]).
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
/// text without one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgValue {
    pub value: String,
    pub unit: Option<String>,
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
}

/// The wire form of an argument value (host side): a quantity is its decimal text in the
/// standard spelling of [`Decimal`] and its unit symbol, an integer its signed decimal text, a
/// word or a text its characters. A `Bool` argument has no spelling in this version
/// (`ArgValue::value` is a string): [`WireError::Unencodable`].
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
    Ok(ArgValue { value, unit })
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
/// argument's `value` (always a string) and `unit`; so a `Bool` parameter takes no argument.
/// The raw text of [`ValueFault::NotOfType`] is the argument's value as a JSON string.
pub fn arg_from_wire(
    raw: &ArgValue,
    expected: &ValueType,
    units: &UnitTable,
) -> Result<Value, ValueFault> {
    checked(
        Scalar::Text(raw.value.clone()),
        raw.unit.as_deref(),
        expected,
        units,
        || json::escaped(&raw.value),
    )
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
    let (text, unit) = match value {
        Value::Bool(flag) => (flag.to_string(), None),
        other => {
            let arg = value_to_wire(other)?;
            (json::escaped(&arg.value), arg.unit)
        }
    };
    Ok(ValueOut {
        value: RawJson::new(json::raw_value(text)?),
        unit,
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
