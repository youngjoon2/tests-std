//! What the host makes of a reply of the simulator before the engine sees it: the response
//! table of `hbs_cli.md` 11 (ER-3, FB-2, FB-5, I7, OD-41).
//!
//! A body is read with the `hbs_wire` codec and a value is held against its declaration with
//! `value_from_wire`. Whatever is not understood (an unknown spelling, an unknown member, a body
//! that does not decode, a value that does not fit, an origin above the declared one, an empty
//! `detail`) is not understood: the call's result is unknown and the received `result` or
//! `error` member is kept as it came. The mapping does not depend on why the engine asked.

use crate::{ReadingDeclaration as Reading, SessionDeclaration, TypeDeclaration as DeviceType};
use hbs_engine::{
    CallKind, CallReply, ExchangeOutcome, Observed, SafeChannelResult, SessionOutcome, UnknownCause,
};
use hbs_record::SafePlanLine;
use hbs_record::version7::{SafeSessionLine, SessionWord};
use hbs_rpc::{Message, MessageKind, RawValue};
use hbs_schema::{Detail, Name, Nanos, Rating, UnitTable};
use hbs_wire::device::{
    Body, DeviceOpened, Empty, ErrorKind, ErrorObject, Initialized, Invoked, Marked, Outcome,
    SafeChannel, SafeDone, SafePlanStored, SimAdvanced, Subscribed, ValueOut, ratings_from_wire,
    value_from_wire,
};
use hbs_wire::session::SessionReply;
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
pub fn received(message: &Message) -> String {
    match member(message) {
        Some(Member::Result(raw) | Member::Error(raw)) => raw.get().to_owned(),
        None => message.raw().to_owned(),
    }
}

/// The reply was not understood.
pub fn not_understood(message: &Message) -> Why {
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

/// The result of a call with no member this host does not understand. A call's artifacts answer
/// what this host does not ask for yet (bundle E): nothing would read them, so a result that
/// holds some is not understood. A result other than `done` holds nothing but its outcome.
pub(crate) fn call_body(raw: &RawValue) -> Option<Invoked> {
    understood::<Invoked>(raw).filter(|body| {
        let done = matches!(body.outcome, Known::Known(Outcome::Done));
        body.artifacts.is_none() && (done || body.basis.is_none())
    })
}

/// What the values of an aggregate reading stand on (`hbs_wire.md`, "P3-C2"). `None` for a span
/// that runs backwards and a clock this version does not know: the answer is not understood.
fn basis_of(basis: &hbs_wire::session::Basis) -> Option<hbs_record::version7::Basis> {
    let Known::Known(clock) = basis.clock else {
        return None;
    };
    (basis.from_ns <= basis.to_ns).then_some(hbs_record::version7::Basis {
        samples: basis.samples,
        lost: basis.lost,
        from: Nanos(basis.from_ns),
        to: Nanos(basis.to_ns),
        clock,
    })
}

/// The result of `device.safe`, likewise: the plans this host stores name no session, so a
/// result that answers for one is not understood as a whole (`hbs_wire.md`, "P3-C2").
pub(crate) fn safe_body(raw: &RawValue) -> Option<SafeDone> {
    understood::<SafeDone>(raw).filter(|body| body.sessions.is_none())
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
pub fn initialized(message: &Message, manifest: &str) -> Result<(), Why> {
    initialization(message, manifest).map(drop)
}

pub fn initialization(message: &Message, manifest: &str) -> Result<Initialized, Why> {
    match member(message) {
        Some(Member::Result(raw)) => match understood::<Initialized>(raw) {
            Some(body) if body.protocol != PROTOCOL => {
                Err(Why::Protocol(body.protocol.to_string()))
            }
            // An empty digest cannot be written as the text of a detail; it is not understood.
            Some(body) if body.manifest_sha256 != manifest && !body.manifest_sha256.is_empty() => {
                Err(Why::Manifest(body.manifest_sha256))
            }
            Some(body) if body.manifest_sha256 == manifest => Ok(body),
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
pub struct Opened {
    pub device: String,
    pub endpoint: String,
    pub channel: String,
    pub ratings: Vec<Rating>,
    pub groups: Vec<Name>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportedEndpoint {
    pub id: Name,
    pub channels: Vec<String>,
    pub groups: Vec<Name>,
    pub ratings: Vec<Rating>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceFacts {
    pub device: String,
    pub endpoints: Vec<ReportedEndpoint>,
    pub sent: Vec<String>,
    pub received: Option<Vec<String>>,
    pub identity_text: Option<String>,
    pub control_lines: Option<hbs_wire::device::ControlLines>,
    pub reported: hbs_bench::ReportedIdentity,
}
impl DeviceFacts {
    pub fn endpoint(&self, id: &Name) -> Option<&ReportedEndpoint> {
        self.endpoints.iter().find(|e| &e.id == id)
    }
}
/// The device-wide form used by bench sessions and safe-only reopening.
pub fn opened_device(
    message: &Message,
    device: &Name,
    wired: &[&str],
    kind: &DeviceType,
    units: &UnitTable,
) -> Result<DeviceFacts, Why> {
    let body = match member(message) {
        Some(Member::Result(raw)) => {
            understood::<DeviceOpened>(raw).ok_or_else(|| not_understood(message))?
        }
        Some(Member::Error(raw)) => {
            return Err(match answered(raw) {
                Some((kind, text)) => Why::Answered { kind, text },
                None => not_understood(message),
            });
        }
        None => return Err(not_understood(message)),
    };
    let reported_ids: Vec<_> = body
        .endpoints
        .iter()
        .map(|endpoint| endpoint.id.as_str())
        .collect();
    if reported_ids.is_empty()
        || reported_ids
            .iter()
            .enumerate()
            .any(|(i, id)| Name::new(id).is_none() || reported_ids[..i].contains(id))
        || wired.iter().any(|id| !reported_ids.contains(id))
    {
        return Err(Why::NotUnderstood(format!(
            "endpoints of device {}: opened [{}], wired [{}]",
            device.as_str(),
            reported_ids.join(", "),
            wired.join(", ")
        )));
    }
    let mut endpoints = Vec::new();
    for endpoint in &body.endpoints {
        if endpoint.type_id != kind.id.to_string()
            || endpoint.channels.is_empty()
            || endpoint
                .channels
                .iter()
                .enumerate()
                .any(|(index, channel)| {
                    channel.is_empty() || endpoint.channels[..index].contains(channel)
                })
            || (!kind.per_channel && endpoint.channels != [endpoint.id.clone()])
        {
            return Err(not_understood(message));
        }
        let groups: Option<Vec<Name>> = endpoint
            .groups
            .iter()
            .map(|group| Name::new(group))
            .collect();
        let groups = groups.ok_or_else(|| not_understood(message))?;
        let ratings =
            ratings_from_wire(&endpoint.ratings, units).map_err(|_| not_understood(message))?;
        if !ratings.unknown_fields.is_empty() {
            return Err(not_understood(message));
        }
        endpoints.push(ReportedEndpoint {
            id: Name::new(&endpoint.id).ok_or_else(|| not_understood(message))?,
            channels: endpoint.channels.clone(),
            groups,
            ratings: ratings.value,
        });
    }
    let reported = match &body.identity {
        None => hbs_bench::ReportedIdentity::Absent,
        Some(raw) => match device_identity(raw) {
            Ok(fields) => hbs_bench::ReportedIdentity::Fields(fields),
            Err(_) => hbs_bench::ReportedIdentity::Unreadable {
                raw: raw.get().to_owned(),
            },
        },
    };
    Ok(DeviceFacts {
        device: body.device,
        endpoints,
        sent: body.sent,
        received: body.received,
        identity_text: body
            .identity
            .as_ref()
            .map(|identity| identity.get().to_owned()),
        control_lines: body.control_lines,
        reported,
    })
}

fn device_identity(raw: &hbs_wire::RawJson) -> Result<Vec<(String, String)>, hbs_wire::WireError> {
    hbs_wire::device::identity_from_wire(raw)
}

/// The reply to `device.open` of a role of type `kind` (`hbs_cli.md` 11.2 and 11.3): understood
/// with one endpoint of that type and exactly one channel (one channel per role), the channel
/// the endpoint id when the type has no channels (`per_channel = false`, row j0), every group a
/// name, and ratings `ratings_from_wire` takes against `units` without an unknown member. `Err`
/// is the detail of `open_failed`; a reply of another shape is not understood: a rating with a
/// member this version does not know would let the guard call or refuse against a limit no one
/// declared.
pub fn opened(message: &Message, kind: &DeviceType, units: &UnitTable) -> Result<Opened, Why> {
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
pub fn stored(message: &Message, revision: u64) -> ExchangeOutcome {
    match member(message) {
        Some(Member::Result(raw)) => match understood::<SafePlanStored>(raw) {
            Some(body) if body.stored == revision => ExchangeOutcome::Done,
            Some(_) | None => exchange_unknown(message),
        },
        Some(Member::Error(raw)) => exchange_answered(message, raw),
        None => exchange_unknown(message),
    }
}

/// The reply to `device.safe` of a device opened with `opened` (endpoint and channel), held
/// against the plans it may hold (SR2 to SR4, `hbs_cli.md`, "P3-C2A"; none: a plan without
/// entries). It is understood when its channels are opened ones, each named once, or as often as
/// one of the plans acts on it, and its sessions are that plan's: a reply that names a channel
/// otherwise makes two claims about it (FB-8). Then what it says, in its order. A reply that is
/// not done says nothing.
pub fn safe_planned(
    message: &Message,
    opened: &[(&str, &str)],
    plans: &[Vec<SafePlanLine>],
) -> (
    ExchangeOutcome,
    Vec<SafeChannelResult>,
    Vec<SafeSessionLine>,
) {
    let nothing = |outcome| (outcome, Vec::new(), Vec::new());
    let raw = match member(message) {
        Some(Member::Result(raw)) => raw,
        Some(Member::Error(raw)) => return nothing(exchange_answered(message, raw)),
        None => return nothing(exchange_unknown(message)),
    };
    let empty = [Vec::new()];
    let plans = if plans.is_empty() { &empty } else { plans };
    let Some((body, sessions)) = understood::<SafeDone>(raw)
        .filter(|body| plans.iter().any(|plan| answers(body, opened, plan)))
        .and_then(|body| {
            let sessions = body.sessions.iter().flatten().map(safe_session);
            let sessions = sessions.collect::<Option<Vec<_>>>()?;
            Some((body, sessions))
        })
    else {
        return nothing(exchange_unknown(message));
    };
    let channels = body
        .channels
        .into_iter()
        .map(|entry| SafeChannelResult {
            channel: entry.channel,
            commanded: Some(entry.commanded),
        })
        .collect();
    (ExchangeOutcome::Done, channels, sessions)
}

/// Whether `body` can be the answer of a device that ran `plan` (SR3).
fn answers(body: &SafeDone, opened: &[(&str, &str)], plan: &[SafePlanLine]) -> bool {
    let every_opened = body.channels.iter().all(|entry| {
        opened
            .iter()
            .any(|(endpoint, channel)| entry.endpoint == *endpoint && entry.channel == *channel)
    });
    let as_often = opened.iter().all(|(endpoint, channel)| {
        let named = body
            .channels
            .iter()
            .filter(|entry| entry.endpoint == *endpoint && entry.channel == *channel)
            .count();
        let acted = plan
            .iter()
            .filter(|entry| entry.session_id.is_none() && entry.channel == *channel)
            .count();
        if acted <= 1 {
            named <= 1
        } else {
            named == 0 || named == acted
        }
    });
    let planned: Vec<&str> = plan
        .iter()
        .filter_map(|entry| entry.session_id.as_deref())
        .collect();
    let sessions = match &body.sessions {
        None => planned.is_empty(),
        Some(said) => {
            let named = said.iter().map(|session| session.session_id.as_str());
            !planned.is_empty() && named.eq(planned)
        }
    };
    every_opened && as_often && sessions
}

/// What a safe's answer says of one session. `None`: a spelling this version does not know.
fn safe_session(said: &hbs_wire::session::SafeSession) -> Option<SafeSessionLine> {
    let Known::Known(state) = said.state else {
        return None;
    };
    let reason = match &said.reason {
        None => None,
        Some(reason) => {
            let Known::Known(kind) = reason.kind else {
                return None;
            };
            if reason.detail.as_deref() == Some("") {
                return None;
            }
            Some(Detail {
                kind: kind.as_str().to_owned(),
                text: reason.detail.clone(),
            })
        }
    };
    Some(SafeSessionLine {
        session_id: said.session_id.clone(),
        commanded: Some(said.commanded),
        state: SessionWord::parse(state.as_str())?,
        reason,
    })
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

/// Device-wide safety reply: accept only registered channels and keep every reported cause.
pub fn session_safe(
    message: &Message,
    channels: &[(String, String)],
) -> (ExchangeOutcome, Vec<hbs_engine::SessionSafeResult>) {
    match member(message) {
        Some(Member::Result(raw)) => match safe_body(raw) {
            Some(body)
                if each_once(&body.channels)
                    && body.channels.iter().all(|entry| {
                        channels
                            .iter()
                            .any(|(e, c)| e == &entry.endpoint && c == &entry.channel)
                            && entry.reason.as_ref().is_none_or(|reason| {
                                matches!(reason.kind, Known::Known(_))
                                    && reason.detail.as_deref() != Some("")
                            })
                    }) =>
            {
                (
                    ExchangeOutcome::Done,
                    body.channels
                        .into_iter()
                        .map(|entry| hbs_engine::SessionSafeResult {
                            endpoint: entry.endpoint,
                            channel: entry.channel,
                            commanded: Some(entry.commanded),
                            reason: entry.reason.map(|reason| Detail {
                                kind: match reason.kind {
                                    Known::Known(kind) => kind.as_str().to_owned(),
                                    Known::Unrecognized(text) => text,
                                },
                                text: reason.detail,
                            }),
                        })
                        .collect(),
                )
            }
            Some(_) | None => (exchange_unknown(message), Vec::new()),
        },
        Some(Member::Error(raw)) => (exchange_answered(message, raw), Vec::new()),
        None => (exchange_unknown(message), Vec::new()),
    }
}

pub fn health(message: &Message) -> (ExchangeOutcome, Option<bool>, Option<Detail>) {
    use hbs_wire::device::{HealthDone, HealthStatus};
    match member(message) {
        Some(Member::Result(raw)) => match understood::<HealthDone>(raw) {
            Some(body) if body.detail.as_deref() != Some("") => {
                let healthy = match body.status {
                    Known::Known(HealthStatus::Healthy) => Some(true),
                    Known::Known(HealthStatus::Unhealthy) => Some(false),
                    Known::Known(HealthStatus::Unknown) => None,
                    Known::Unrecognized(_) => return (exchange_unknown(message), None, None),
                };
                (
                    ExchangeOutcome::Done,
                    healthy,
                    body.detail.map(|text| Detail {
                        kind: "health".to_owned(),
                        text: Some(text),
                    }),
                )
            }
            Some(_) | None => (exchange_unknown(message), None, None),
        },
        Some(Member::Error(raw)) => (exchange_answered(message, raw), None, None),
        None => (exchange_unknown(message), None, None),
    }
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
/// are read with. The answer to an aggregate reading holds the basis its values stand on, and no
/// other answer holds one.
pub fn invoked(
    message: &Message,
    kind: CallKind,
    reading: Option<&Reading>,
    units: &UnitTable,
) -> CallReply {
    match member(message) {
        Some(Member::Result(raw)) => {
            let Some(body) = call_body(raw) else {
                return call_unknown(message);
            };
            match body.outcome {
                Known::Known(Outcome::Done) => {
                    let values = match kind {
                        CallKind::Verb => body.values.is_empty().then(Vec::new),
                        CallKind::Reading => {
                            reading.and_then(|reading| observed(&body.values, reading, units))
                        }
                        // A session's call is not sent as `device.invoke`.
                        _ => None,
                    };
                    let aggregate = kind == CallKind::Reading
                        && reading.is_some_and(|reading| reading.aggregate);
                    let done = match (values, aggregate, &body.basis) {
                        (Some(values), false, None) => Some(CallReply::Done { values }),
                        (Some(values), true, Some(basis)) => {
                            basis_of(basis).map(|basis| CallReply::Aggregate { values, basis })
                        }
                        _ => None,
                    };
                    done.unwrap_or_else(|| call_unknown(message))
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
        Some(Member::Error(raw)) => call_error(message, raw),
        None => call_unknown(message),
    }
}

/// The error reply to a call.
fn call_error(message: &Message, raw: &RawValue) -> CallReply {
    let Some((kind, text)) = answered(raw) else {
        return call_unknown(message);
    };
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

/// The reply to a session's call of `kind` (the table of `hbs_cli.md`, "P3-C2"). `declared`: the
/// fields of the session; `None` when the role's type has none of that name: then no reply of it
/// is understood. No host asks for artifacts yet, so a reply that reports some is not understood.
pub fn session(
    message: &Message,
    kind: CallKind,
    declared: Option<&SessionDeclaration>,
    units: &UnitTable,
) -> CallReply {
    match member(message) {
        Some(Member::Result(raw)) => understood::<SessionReply>(raw)
            .filter(|body| body.artifacts.is_none())
            .and_then(|body| session_reply(&body, kind, declared?, units))
            .unwrap_or_else(|| call_unknown(message)),
        Some(Member::Error(raw)) => call_error(message, raw),
        None => call_unknown(message),
    }
}

fn session_reply(
    body: &SessionReply,
    kind: CallKind,
    declared: &SessionDeclaration,
    units: &UnitTable,
) -> Option<CallReply> {
    use SessionWord::{Failed, Finished, Running, Stopped, Unknown};
    let (Known::Known(outcome), Known::Known(state)) = (&body.outcome, &body.state) else {
        return None;
    };
    let state = SessionWord::parse(state.as_str())?;
    let outcome = match outcome {
        Outcome::Done => {
            let values = match &body.values {
                Some(values) => session_values(values, declared, units)?,
                None => Vec::new(),
            };
            let fits = match kind {
                CallKind::SessionStart(_) => matches!(state, Running | Finished),
                CallKind::SessionUpdate(_) => state != Unknown,
                CallKind::SessionRead(_) if state == Running => {
                    values.len() == declared.fields.len()
                }
                CallKind::SessionRead(_) => state != Unknown && body.values.is_none(),
                CallKind::SessionStop(_) => matches!(state, Stopped | Finished | Failed),
                CallKind::Verb | CallKind::Reading => false,
            };
            if !fits {
                return None;
            }
            SessionOutcome::Done { values }
        }
        refused @ (Outcome::Rejected | Outcome::Failed) => {
            let started = matches!(kind, CallKind::SessionStart(_));
            let fits = match state {
                Running => !started,
                Failed | Unknown => true,
                Finished | Stopped => false,
            };
            if !fits || body.values.is_some() {
                return None;
            }
            let detail = outcome_detail(*refused);
            match refused {
                Outcome::Rejected => SessionOutcome::DeviceRejected { detail },
                _ => SessionOutcome::Failed { detail },
            }
        }
    };
    Some(CallReply::Session { outcome, state })
}

/// The fields a session's reply gave, each declared, once, of its type and not above its origin.
fn session_values(
    values: &[(String, ValueOut)],
    declared: &SessionDeclaration,
    units: &UnitTable,
) -> Option<Vec<Observed>> {
    let mut taken: Vec<Observed> = Vec::with_capacity(values.len());
    for (name, raw) in values {
        let (field, ceiling) = declared
            .fields
            .iter()
            .find(|(field, _)| field.name.as_str() == name)?;
        if taken.iter().any(|seen| seen.name == field.name) {
            return None;
        }
        let value = value_from_wire(raw, &field.value_type, units).ok()?;
        let (Known::Known(origin), Known::Known(clock)) = (&raw.origin, &raw.clock) else {
            return None;
        };
        if !origin.at_most(ceiling) {
            return None;
        }
        taken.push(Observed {
            name: field.name.clone(),
            value,
            origin: *origin,
            t: raw.t,
            clock: *clock,
        });
    }
    Some(taken)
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
/// reading declares exactly once and nothing else (an aggregate reading may leave out a field
/// that has no value: the smallest or largest of no item), every value fits its field's type, every
/// origin is one this version knows and not above the reading's declared origin, and every
/// clock is one this version knows. `None` otherwise. The time and the clock are kept as
/// reported; they are recorded, not used to judge (design 7).
fn observed(
    values: &[(String, ValueOut)],
    reading: &Reading,
    units: &UnitTable,
) -> Option<Vec<Observed>> {
    if !reading.aggregate && values.len() != reading.fields.len() {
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
        if !origin.at_most(&reading.origin) {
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
pub struct Advance {
    /// The host's now when it sent the request.
    pub from: Nanos,
    /// `to_ns`: the `at` of the engine's `WaitUntil`.
    pub to: Nanos,
    /// The host's now when the reply came: the instant of the last stream message handed over
    /// under the advance, or `from` (`hbs_cli.md` 21.2).
    pub now: Nanos,
    /// Whether the connection holds a subscription, or a session that may send its event (V8):
    /// then the advance follows V5.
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
pub fn advanced(message: &Message, advance: &Advance) -> Result<Nanos, Why> {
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
pub fn subscribed(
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
pub fn marked(message: &Message) -> (ExchangeOutcome, Option<u64>) {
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
pub enum Closing {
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

pub fn closed(message: &Message) -> Closing {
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
    //! The origin ceiling of a done reading's values (`observed`, review F2, ADR 0059). Mutation
    //! caught: the ceiling compared by `rank`, under which a value a device gave as `computed`
    //! (no rank) passes under any declared origin.

    use hbs_schema::{ClockName, Name, Nanos, Origin, TimeInterval, UnitTable, Value, ValueType};
    use hbs_wire::device::value_out_to_wire;

    use super::{Reading, observed};
    use crate::FieldDeclaration;

    fn reply(origin: Origin) -> Vec<(String, hbs_wire::device::ValueOut)> {
        let raw = value_out_to_wire(
            &Value::Int(3),
            origin,
            TimeInterval {
                earliest: Some(Nanos(1)),
                latest: Nanos(1),
            },
            ClockName::Virtual,
        )
        .unwrap_or_else(|error| panic!("{error:?}"));
        vec![("count".to_owned(), raw)]
    }

    #[test]
    fn a_value_is_taken_only_under_its_readings_declared_origin() {
        let reading = |origin: Origin| Reading {
            fields: vec![FieldDeclaration {
                name: Name::new("count").unwrap_or_else(|| panic!("a name")),
                value_type: ValueType::Int,
            }],
            origin,
            aggregate: false,
        };
        let units = UnitTable::product();
        let taken = observed(&reply(Origin::Measured), &reading(Origin::Measured), &units);
        assert_eq!(taken.map(|values| values.len()), Some(1));
        assert!(
            observed(
                &reply(Origin::Measured),
                &reading(Origin::Commanded),
                &units
            )
            .is_none()
        );
        assert!(observed(&reply(Origin::Computed), &reading(Origin::Measured), &units).is_none());
        assert!(observed(&reply(Origin::Computed), &reading(Origin::Unknown), &units).is_none());
    }
}
