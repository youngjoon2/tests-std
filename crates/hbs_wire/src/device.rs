//! Protocol bundles A and B: the bodies of the host's requests and notifications and of the
//! adapter's replies and notifications, the JSON-RPC error object, the value conversions
//! against a declared type (both directions, on the host side and on the simulator side) and
//! the transcript mask (contract 18; contract 29b; plan 3.8, design 4).
//!
//! A body is the `params` or the `result` member of one JSON-RPC message, or its `error`
//! member. The envelope (`id`, `jsonrpc`, `method`) belongs to `hbs_rpc`. Members are written
//! in the order of the struct fields, which is the order of the table in `hbs_wire.md`.
//!
//! Contract 29b (S2-C2 row e2) added bundle B: the methods with their direction, kind and
//! class, the bodies of subscriptions, credit, barriers, watermarks, stream items and `log`,
//! the member `as` beside a value, and the conversions of `data` and `ratings`; S2-N12 wrote
//! their bodies (`hbs_wire.md` 17, 22).

use crate::common::{Known, RawJson, Received, WireError};
use crate::session::{self, ArgSlot, ArtifactReport, Basis, SafeSession};
use crate::value::{self, Grammar, KindFault, Scalar};
use crate::{json, mask, ratings};
use hbs_schema::{
    ClockName, Decimal, Origin, Quantity, Rating, TimeInterval, UnitTable, Value, ValueType,
};
use serde_json::value::RawValue;

mod bundle_c;
pub use crate::control::DiscoveryIssueKind;
pub use crate::discovery::{
    CANDIDATES_MAX, DiscoveryCandidate, DiscoveryHint, DiscoveryIssue, DiscoveryQuery,
    DiscoveryResult,
};
pub use bundle_c::*;
mod settings;
pub use settings::{settings_from_wire, settings_to_wire};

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
    DeviceCancel,
    DeviceKick,
    DeviceHealth,
    TunnelWrite,
    TunnelRead,
    DriverDiscover,
    /// Bundle E (`hbs_wire.md`, "P3-C2"): start a declared session.
    DeviceSessionStart,
    /// Bundle E: change a session's declared update arguments.
    DeviceSessionUpdate,
    /// Bundle E: a session's state and declared fields.
    DeviceSessionRead,
    /// Bundle E: stop a session.
    DeviceSessionStop,
    /// Bundle E: a session's state changed by itself (a notification from the adapter).
    DeviceSessionEvent,
}

/// The send and receive class of a message on the `hbs_rpc` lanes (contract 20, widened by
/// contract 29a): `Urgent`, then `Flow`, then `Normal`; `Lossy` is a receive class only.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageClass {
    Urgent,
    /// The independent watchdog lane, between urgent and flow.
    Kick,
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
    /// (`hbs_wire.md` 3, 17.1, 24.1, 30 and "P3-C2").
    pub const ALL: [Method; 24] = [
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
        Method::DeviceCancel,
        Method::DeviceKick,
        Method::DeviceHealth,
        Method::TunnelWrite,
        Method::TunnelRead,
        Method::DriverDiscover,
        Method::DeviceSessionStart,
        Method::DeviceSessionUpdate,
        Method::DeviceSessionRead,
        Method::DeviceSessionStop,
        Method::DeviceSessionEvent,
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
            Method::DeviceCancel => "device.cancel",
            Method::DeviceKick => "device.kick",
            Method::DeviceHealth => "device.health",
            Method::TunnelWrite => "tunnel.write",
            Method::TunnelRead => "tunnel.read",
            Method::DriverDiscover => "driver.discover",
            Method::DeviceSessionStart => session::SESSION_START,
            Method::DeviceSessionUpdate => session::SESSION_UPDATE,
            Method::DeviceSessionRead => session::SESSION_READ,
            Method::DeviceSessionStop => session::SESSION_STOP,
            Method::DeviceSessionEvent => session::SESSION_EVENT,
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
            Method::DeviceKick => MessageClass::Kick,
            Method::DeviceCredit | Method::DeviceCancel => MessageClass::Flow,
            Method::Log => MessageClass::Lossy,
            _ => MessageClass::Normal,
        }
    }

    /// Who writes the message: `device.event`, `log`, `tunnel.write` and
    /// `device.session_event` come from the adapter, every other method from the host.
    pub fn direction(&self) -> Direction {
        match self {
            Method::DeviceEvent
            | Method::Log
            | Method::TunnelWrite
            | Method::DeviceSessionEvent => Direction::AdapterToHost,
            _ => Direction::HostToAdapter,
        }
    }

    /// `device.credit`, `device.event`, `log`, `device.cancel`, `device.kick`, the tunnel's two
    /// and `device.session_event` are notifications; every other method is a request.
    pub fn kind(&self) -> MessageKind {
        match self {
            Method::DeviceCredit
            | Method::DeviceEvent
            | Method::Log
            | Method::DeviceCancel
            | Method::DeviceKick
            | Method::TunnelWrite
            | Method::TunnelRead
            | Method::DeviceSessionEvent => MessageKind::Notification,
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
    /// A unit symbol (`Value::Unit`, the value of `ValueType::Unit`): the value's text is the
    /// symbol (S2-C decisions 31 item 10).
    Unit,
}

impl ValueKind {
    /// Every kind, in the order of the spelling table.
    pub const ALL: [ValueKind; 8] = [
        ValueKind::Text,
        ValueKind::Int,
        ValueKind::Bool,
        ValueKind::Bytes,
        ValueKind::Address,
        ValueKind::Path,
        ValueKind::Role,
        ValueKind::Unit,
    ];

    /// The spelling: `text`, `int`, `bool`, `bytes`, `address`, `path`, `role`, `unit`.
    pub fn as_str(&self) -> &'static str {
        match self {
            ValueKind::Text => "text",
            ValueKind::Int => "int",
            ValueKind::Bool => "bool",
            ValueKind::Bytes => "bytes",
            ValueKind::Address => "address",
            ValueKind::Path => "path",
            ValueKind::Role => "role",
            ValueKind::Unit => "unit",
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
    /// Declared bound from stdin EOF to process exit; absent is unknown.
    pub eof_deadline_ms: Option<u64>,
    /// Declared bound on starting a saved safety plan; absent is unknown.
    pub latency_bound_ms: Option<u64>,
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
    /// Exact byte sequences read while opening the device, in receive order.
    /// Absent if the open performed no read.
    pub received: Option<Vec<String>>,
    /// Observed serial input lines, when the adapter reports them. No inferred output state.
    pub control_lines: Option<ControlLines>,
}

/// Reported identity is an ordered object of text pairs, without guessed field meanings.
pub fn identity_from_wire(identity: &RawJson) -> Result<Vec<(String, String)>, crate::WireError> {
    let node = crate::json::read(identity.get())?;
    node.entries("identity")?
        .iter()
        .map(|member| Ok((member.key.clone(), member.value.string("identity")?)))
        .collect()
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
    /// Bundle E: a session entry. The entry stops this session and `target` is the session's
    /// declared name, not a verb; the host named the session (`r<n>`) and it may not have
    /// started yet. `None` is a verb entry, as before. Whoever stores or executes a plan and
    /// holds no session refuses a plan with such an entry.
    pub session_id: Option<String>,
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

/// One argument of `device.invoke`: a decimal string with its unit, a word, or a value with
/// its kind (`as`). `value` is the JSON text of the member `value`: a JSON string, or a JSON
/// bool in an argument that has `as` (a `Bool` argument, `hbs_wire.md` 4.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgValue {
    pub value: RawJson,
    pub unit: Option<String>,
    /// The member `as` (contract 29b), after `unit`. `None` when absent.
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
    /// Each a value or, to the simulator only, the marker of a secret (bundle E).
    pub args: Vec<(String, ArgSlot)>,
    pub deadline_ms: u64,
    /// Bundle E: the absolute folder of the call's declared artifacts, to a bench adapter only.
    pub artifact_dir: Option<String>,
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
    /// The member `as` (contract 29b), after `unit`. `None` when absent.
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
    /// Bundle E: the basis of an aggregate reading's values.
    pub basis: Option<Basis>,
    /// Bundle E: the artifacts the call says it wrote into its `artifact_dir`.
    pub artifacts: Option<Vec<ArtifactReport>>,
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
    /// Failure before sending, or reply evidence after the complete command was sent.
    pub reason: Option<SafeReason>,
}

/// `device.safe` result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeDone {
    /// One for each verb entry of the plan.
    pub channels: Vec<SafeChannel>,
    /// Bundle E: one for each session entry of the plan, in the plan's order; `None` for a plan
    /// without one.
    pub sessions: Option<Vec<SafeSession>>,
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
    /// dimension; or a unit value (`as` `unit`) whose symbol is not in the unit table.
    UnitUnknown { symbol: String },
    /// A quantity without `unit`.
    UnitMissing,
}

/// The wire form of an argument value (host side): the spelling of `hbs_wire.md` 4.1. A
/// quantity is its decimal text in the standard spelling of [`Decimal`] with its unit symbol,
/// a word its letters, each as a JSON string; every other value has its kind in `as` (`int`,
/// `text`, `bytes`, `address`, `path`, `role`, `unit` as a JSON string, `bool` as a JSON bool).
/// [`WireError::Unencodable`] only for a kind of value this version does not know.
pub fn value_to_wire(value: &Value) -> Result<ArgValue, WireError> {
    let spelled = value::spell(value)?;
    Ok(ArgValue {
        value: RawJson::new(json::raw_value(spelled.json)?),
        unit: spelled.unit,
        kind: spelled.kind.map(Known::Known),
    })
}

/// Reads one returned value against the type its declaration gives (host side). With
/// [`arg_from_wire`] and [`data_from_wire`], the only place a wire value becomes a [`Value`].
/// The origin, the time and the clock are not looked at, and a quantity keeps the unit it came
/// in. A value with `as` is a value of that kind, which must be the kind of the declared type;
/// a value without `as` is read by its declared type as in stage 1 (bundle A is frozen,
/// `hbs_wire.md` 4.1).
pub fn value_from_wire(
    raw: &ValueOut,
    expected: &ValueType,
    units: &UnitTable,
) -> Result<Value, ValueFault> {
    let text = raw.value.get();
    checked(
        Scalar::of(text),
        raw.unit.as_deref(),
        raw.kind.as_ref(),
        expected,
        units,
        Place::Values,
        || text.to_owned(),
    )
}

/// Reads one computed output of a code command against the type its declaration gives in the
/// call (host side, contract change P2-C, ADR 0059): the rules of [`value_from_wire`] on its
/// `value`, `unit` and `as`. A computed output has no time and no clock to look at.
pub fn computed_from_wire(
    raw: &crate::command::ComputedValue,
    expected: &ValueType,
    units: &UnitTable,
) -> Result<Value, ValueFault> {
    let text = raw.value.get();
    checked(
        Scalar::of(text),
        raw.unit.as_deref(),
        raw.kind.as_ref(),
        expected,
        units,
        Place::Values,
        || text.to_owned(),
    )
}

/// Reads one argument of a `device.invoke` against the type of the parameter its declaration
/// gives (simulator side, `hbs_wire.md` 4). The same rules as [`value_from_wire`], on the
/// argument's `value`, `unit` and `as`. An argument without `as` is read as in stage 1, where
/// an argument's value was always a JSON string: a `Bool` parameter takes only an argument
/// with `as` `bool`.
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
    checked(
        Scalar::of(text),
        raw.unit.as_deref(),
        raw.kind.as_ref(),
        expected,
        units,
        Place::Args,
        || standard_spelling(text),
    )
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
/// spelling of [`value_to_wire`], and the origin, time and clock given with it.
pub fn value_out_to_wire(
    value: &Value,
    origin: Origin,
    t: TimeInterval,
    clock: ClockName,
) -> Result<ValueOut, WireError> {
    let arg = value_to_wire(value)?;
    Ok(ValueOut {
        value: arg.value,
        unit: arg.unit,
        kind: arg.kind,
        origin: Known::Known(origin),
        t,
        clock: Known::Known(clock),
    })
}

/// Where a received value stands: a value without `as` is read differently.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// `values` of bundle A: without `as`, the stage-1 types (a quantity, an integer, a bool, a
    /// text, a word).
    Values,
    /// `args` of bundle A: as `values`, but a stage-1 argument was always a JSON string, so a
    /// bool argument has `as`.
    Args,
    /// `data` of bundle B: every value that is neither a quantity nor a word has `as` (S2-C
    /// decisions 23 item 1).
    Data,
}

/// The value against its declared type (`hbs_wire.md` 4, 4.1). The member `as` is looked at
/// first: with it, the kind must be the declared type's kind and there is no `unit`. A quantity
/// is looked at in this order: its JSON type, a missing unit, a unit that is not in `units` or
/// of another dimension, then its number. Every other mismatch is [`ValueFault::NotOfType`]
/// with `raw`.
fn checked(
    scalar: Scalar,
    unit: Option<&str>,
    kind: Option<&Known<ValueKind>>,
    expected: &ValueType,
    units: &UnitTable,
    place: Place,
    raw: impl Fn() -> String,
) -> Result<Value, ValueFault> {
    let not_of_type = || ValueFault::NotOfType { raw: raw() };
    match kind {
        Some(Known::Known(kind)) => {
            if value::kind_of(expected) != Some(*kind) || unit.is_some() {
                return Err(not_of_type());
            }
            return value::of_kind(*kind, scalar, units, Grammar::Device).map_err(
                |fault| match fault {
                    KindFault::NotOfKind => not_of_type(),
                    KindFault::UnitUnknown(symbol) => ValueFault::UnitUnknown { symbol },
                },
            );
        }
        Some(Known::Unrecognized(_)) => return Err(not_of_type()),
        None => {}
    }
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
    let stage_one = place != Place::Data;
    let value = match (expected, scalar) {
        (ValueType::Enum(words), Scalar::Text(text)) => words
            .iter()
            .find(|word| word.as_str() == text)
            .map(|word| Value::Word(word.clone())),
        (ValueType::Int, Scalar::Text(text)) if stage_one => {
            value::integer(&text, Grammar::Device).map(Value::Int)
        }
        (ValueType::Bool, Scalar::Bool(flag)) if place == Place::Values => Some(Value::Bool(flag)),
        (ValueType::Text, Scalar::Text(text)) if stage_one => Some(Value::Text(text)),
        _ => None,
    };
    value.ok_or_else(not_of_type)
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

/// One item of a `device.event` as the host receives it ([`event_from_wire`]): the item, the
/// item's JSON text as it stands in the message (`hbs_cli.md` 21.3 item 4: a raw item is that
/// text), and the members inside it this version does not know, by their path from `params`
/// (`items.0.data.text.lang`), in the order received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceivedItem {
    pub item: EventItem,
    /// The element of `items` as received, without the white space around it.
    pub text: RawJson,
    pub unknown_fields: Vec<String>,
}

/// `device.event` params as the host receives them ([`event_from_wire`]): the members of
/// [`Event`], each item with its text and its own unknown members, and the unknown members
/// outside every item (`dropped`), by their path from `params`, in the order received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceivedEvent {
    pub subscription: String,
    pub seq: u64,
    pub items: Vec<ReceivedItem>,
    pub through: Option<Through>,
    pub unknown_fields: Vec<hbs_record::UnknownMember>,
}

/// Reads `device.event` params on the host side (`hbs_wire.md` 23): the rules and errors of
/// [`Event`]'s [`Body::decode`], with what the host keeps of each item as received. An unknown
/// member is the item's when the reading found it inside that item, whatever its name: a
/// member named `items.0.x` beside `items` is the message's. The unknown members of all items
/// and of the message together are those `Event::decode` names.
pub fn event_from_wire(params: &RawValue) -> Result<ReceivedEvent, WireError> {
    crate::bodies::event_received(params)
}

/// The most items one `device.event` holds. Decoding refuses more with
/// `WrongType { field: "items" }` and encoding with `Unencodable`; a simulator instant with
/// more items is split into several messages, each of which costs one credit (`hbs_wire.md`
/// 17.1). The bound keeps one message well below the line limit of `hbs_rpc` for items of the
/// declared types.
pub const EVENT_ITEMS_MAX: usize = 32;

/// Reads one field of an event item against the type its event reading declares for that
/// field (host side). The rules of [`value_from_wire`], with one more: every value that is
/// neither a quantity nor a word has `as`, so a value without it whose declared type is not a
/// quantity or an enumeration is [`ValueFault::NotOfType`] (S2-C decisions 23 item 1).
pub fn data_from_wire(
    raw: &DataValue,
    expected: &ValueType,
    units: &UnitTable,
) -> Result<Value, ValueFault> {
    let text = raw.value.get();
    checked(
        Scalar::of(text),
        raw.unit.as_deref(),
        raw.kind.as_ref(),
        expected,
        units,
        Place::Data,
        || text.to_owned(),
    )
}

/// The wire form of one field of an event item (simulator side): the spelling of
/// [`value_to_wire`] (`hbs_wire.md` 4.1) without origin, time and clock, which are per item.
pub fn data_to_wire(value: &Value) -> Result<DataValue, WireError> {
    let arg = value_to_wire(value)?;
    Ok(DataValue {
        value: arg.value,
        unit: arg.unit,
        kind: arg.kind,
    })
}

/// The ratings of an endpoint of the `device.open` result (host side): the content of the
/// opaque member `ratings` (`hbs_wire.md` 17.3). `ratings` is a JSON object whose member
/// `items` holds the elements `{kind, min?, max}` of annex B OD-D-10 (a), one per limit kind;
/// `{}` is no rating. The ratings come in the order received, their quantities in units of
/// `units` (a number in the grammar of [`Decimal::parse`]); members this version does not know
/// are named in [`Received::unknown_fields`] by their path from the `ratings` object
/// (`items.0.extra`). Two elements of one kind are [`WireError::DuplicateKey`] with that kind.
pub fn ratings_from_wire(
    raw: &RawJson,
    units: &UnitTable,
) -> Result<Received<Vec<Rating>>, WireError> {
    ratings::from_wire(raw, units)
}

/// The member `ratings` of an endpoint for these ratings (simulator side, `hbs_wire.md`
/// 17.3): `{}` for none, as a stage-1 session writes it, otherwise the elements
/// `{kind, min?, max}` in the given order under `items`. Two ratings of one kind are
/// [`WireError::Unencodable`].
pub fn ratings_to_wire(ratings: &[Rating]) -> Result<RawJson, WireError> {
    ratings::to_wire(ratings)
}

/// Members of a message line that differ between runs and builds, written `*` in the
/// reference transcripts: `params.host.version` of an `initialize` request,
/// `result.adapter.version` of its result, and `params.artifact_dir` of a call that has a place
/// for its artifacts (a folder of the run, `hbs_wire.md`, "P3-C2").
pub const MASKED_TRANSCRIPT_FIELDS: [&str; 3] = ["host.version", "adapter.version", "artifact_dir"];

/// One message line as written on the wire (no prefix, no line ending) with the members of
/// [`MASKED_TRANSCRIPT_FIELDS`] written `*`: `params.host.version` when `method` is
/// `initialize`, `result.adapter.version` when `result.adapter` is an object with a `version`,
/// and `params.artifact_dir` when `method` is `device.session_start`, `device.invoke` or
/// `command.run`. Every other byte stays as it is, and every other line comes back unchanged. A
/// line that is not one JSON object is [`WireError::NotObject`].
pub fn mask_transcript_line(line: &str) -> Result<String, WireError> {
    mask::transcript_line(line)
}
