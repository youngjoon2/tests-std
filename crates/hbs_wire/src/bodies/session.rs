//! Bundle E (`hbs_wire.md`, "P3-C2"): the bodies of a session's start, update, read, stop and
//! event, and the members the bundle adds to the bodies of the bundles before it. The rules of a
//! session's id, an event's number and an artifact's report hold for what is written as for what
//! is read, so every body written is one this version reads back.

use hbs_catalog::session::SessionState;
use hbs_record::version7::SecretMarker;
use hbs_schema::{Name, Nanos, TimeSpan};

use super::command::{read_named, write_named};
use super::*;
use crate::session::{
    ArgSlot, ArtifactReport, Basis, SESSION_ID_MAX, SafeSession, SessionEvent, SessionRead,
    SessionReply, SessionStart, SessionStop, SessionUpdate,
};
use crate::time::{read_span, write_span};

bodies!(
    SessionStart,
    SessionUpdate,
    SessionRead,
    SessionStop,
    SessionReply,
    SessionEvent,
);

const SESSION_ID: &str = "session_id";
const SECRET: &str = "secret";
const SENSITIVE: &str = "sensitive";
const ARTIFACTS: &str = "artifacts";

/// A session's name is 1 to [`SESSION_ID_MAX`] bytes; nothing else of it is looked at.
fn session_id(text: &str) -> Result<(), WireError> {
    if text.is_empty() || text.len() > SESSION_ID_MAX {
        return Err(WireError::WrongType { field: SESSION_ID });
    }
    Ok(())
}

fn write_session_id(out: &mut Object<'_>, text: &str) -> Result<(), WireError> {
    session_id(text)?;
    out.string(SESSION_ID, text);
    Ok(())
}

fn read_session_id(fields: &mut Fields<'_, '_>) -> Result<String, WireError> {
    let text = fields.string(SESSION_ID)?;
    session_id(&text)?;
    Ok(text)
}

/// The session entry of a safe plan: its `session_id`, absent in a verb entry.
pub(super) fn write_entry_session(
    out: &mut Object<'_>,
    session: &Option<String>,
) -> Result<(), WireError> {
    match session {
        Some(text) => write_session_id(out, text),
        None => Ok(()),
    }
}

pub(super) fn read_entry_session(fields: &mut Fields<'_, '_>) -> Result<Option<String>, WireError> {
    let text = fields.opt_string(SESSION_ID)?;
    text.as_deref().map(session_id).transpose()?;
    Ok(text)
}

/// The place of a call's artifacts, last in its params.
pub(super) fn write_artifact_dir(out: &mut Object<'_>, dir: &Option<String>) {
    if let Some(dir) = dir {
        out.string("artifact_dir", dir);
    }
}

pub(super) fn read_artifact_dir(fields: &mut Fields<'_, '_>) -> Result<Option<String>, WireError> {
    fields.opt_string("artifact_dir")
}

/// A report's files have names of their own: two of one name make two claims about one file.
fn artifacts(reports: &[ArtifactReport]) -> Result<(), WireError> {
    let twice = reports.iter().enumerate().any(|(at, report)| {
        reports
            .iter()
            .take(at)
            .any(|earlier| earlier.name == report.name)
    });
    if twice {
        return Err(WireError::WrongType { field: ARTIFACTS });
    }
    Ok(())
}

pub(super) fn write_artifacts(
    out: &mut Object<'_>,
    reports: &Option<Vec<ArtifactReport>>,
) -> Result<(), WireError> {
    let Some(reports) = reports else {
        return Ok(());
    };
    artifacts(reports)?;
    out.array(ARTIFACTS, |items| {
        reports
            .iter()
            .try_for_each(|report| items.object(|out| report.write(out)))
    })
}

pub(super) fn read_artifacts(
    fields: &mut Fields<'_, '_>,
) -> Result<Option<Vec<ArtifactReport>>, WireError> {
    let Some(node) = fields.opt(ARTIFACTS) else {
        return Ok(None);
    };
    let reports = fields.each(node, ARTIFACTS, &mut ArtifactReport::read)?;
    artifacts(&reports)?;
    Ok(Some(reports))
}

pub(super) fn write_basis(out: &mut Object<'_>, basis: &Option<Basis>) -> Result<(), WireError> {
    match basis {
        Some(basis) => out.object("basis", |out| basis.write(out)),
        None => Ok(()),
    }
}

pub(super) fn read_basis(fields: &mut Fields<'_, '_>) -> Result<Option<Basis>, WireError> {
    if fields.opt("basis").is_none() {
        return Ok(None);
    }
    fields.object("basis", Basis::read).map(Some)
}

/// The answers to a safe plan's session entries.
pub(super) fn write_safe_sessions(
    out: &mut Object<'_>,
    sessions: &Option<Vec<SafeSession>>,
) -> Result<(), WireError> {
    let Some(sessions) = sessions else {
        return Ok(());
    };
    out.array("sessions", |items| {
        sessions
            .iter()
            .try_for_each(|session| items.object(|out| session.write(out)))
    })
}

pub(super) fn read_safe_sessions(
    fields: &mut Fields<'_, '_>,
) -> Result<Option<Vec<SafeSession>>, WireError> {
    match fields.opt("sessions") {
        Some(node) => fields
            .each(node, "sessions", &mut SafeSession::read)
            .map(Some),
        None => Ok(None),
    }
}

fn write_state(out: &mut Object<'_>, state: &Known<SessionState>) -> Result<(), WireError> {
    let text = spelling("state", state, |state| state.as_str(), SessionState::parse)?;
    out.string("state", text);
    Ok(())
}

fn read_state(fields: &mut Fields<'_, '_>) -> Result<Known<SessionState>, WireError> {
    known(fields, "state", SessionState::parse)
}

/// A value (its members as before), or a marker: one member, `secret` or `sensitive`. An object
/// that holds a marker's member beside any other is neither: a value next to the marker is what
/// the marker exists to keep away.
impl Shape for ArgSlot {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        match self {
            ArgSlot::Value(value) => return value.write(out),
            ArgSlot::Marker(SecretMarker::Stored(name)) => out.string(SECRET, name.as_str()),
            ArgSlot::Marker(SecretMarker::Sensitive { role, reading }) => out.string(
                SENSITIVE,
                &format!("{}.{}", role.as_str(), reading.as_str()),
            ),
        }
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let only = fields.len() == 1;
        if let Some(node) = fields.opt(SECRET) {
            let field = SECRET;
            let name = node.string(field)?;
            let name = Name::new(&name).filter(|_| only);
            return name
                .map(|name| ArgSlot::Marker(SecretMarker::Stored(name)))
                .ok_or(WireError::WrongType { field });
        }
        if let Some(node) = fields.opt(SENSITIVE) {
            let field = SENSITIVE;
            let text = node.string(field)?;
            let parts = text.split_once('.').filter(|_| only);
            return parts
                .and_then(|(role, reading)| {
                    Some(ArgSlot::Marker(SecretMarker::Sensitive {
                        role: Name::new(role)?,
                        reading: Name::new(reading)?,
                    }))
                })
                .ok_or(WireError::WrongType { field });
        }
        ArgValue::read(fields).map(ArgSlot::Value)
    }
}

impl Shape for SessionStart {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("device", &self.device);
        out.string("endpoint", &self.endpoint);
        out.string("call", &self.call);
        out.string("session", &self.session);
        write_session_id(out, &self.session_id)?;
        if let Some(channel) = &self.channel {
            out.string("channel", channel);
        }
        write_named(out, "args", &self.args)?;
        out.number("deadline_ms", self.deadline_ms);
        write_artifact_dir(out, &self.artifact_dir);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(SessionStart {
            device: fields.string("device")?,
            endpoint: fields.string("endpoint")?,
            call: fields.string("call")?,
            session: fields.string("session")?,
            session_id: read_session_id(fields)?,
            channel: fields.opt_string("channel")?,
            args: read_named(fields, "args")?,
            deadline_ms: fields.u64("deadline_ms")?,
            artifact_dir: read_artifact_dir(fields)?,
        })
    }
}

impl Shape for SessionUpdate {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("device", &self.device);
        out.string("call", &self.call);
        write_session_id(out, &self.session_id)?;
        write_named(out, "args", &self.args)?;
        out.number("deadline_ms", self.deadline_ms);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(SessionUpdate {
            device: fields.string("device")?,
            call: fields.string("call")?,
            session_id: read_session_id(fields)?,
            args: read_named(fields, "args")?,
            deadline_ms: fields.u64("deadline_ms")?,
        })
    }
}

/// The two requests that name a session and carry nothing else.
macro_rules! session_call {
    ($body:ty) => {
        impl Shape for $body {
            fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
                out.string("device", &self.device);
                out.string("call", &self.call);
                write_session_id(out, &self.session_id)?;
                out.number("deadline_ms", self.deadline_ms);
                Ok(())
            }

            fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
                Ok(Self {
                    device: fields.string("device")?,
                    call: fields.string("call")?,
                    session_id: read_session_id(fields)?,
                    deadline_ms: fields.u64("deadline_ms")?,
                })
            }
        }
    };
}
session_call!(SessionRead);
session_call!(SessionStop);

impl Shape for SessionReply {
    /// A reply that gives no field has no `values`: `{}` is never written for it.
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        let outcome = spelling("outcome", &self.outcome, Outcome::as_str, Outcome::parse)?;
        out.string("outcome", outcome);
        write_state(out, &self.state)?;
        if let Some(values) = &self.values {
            if values.is_empty() {
                return Err(WireError::Unencodable {
                    detail: "values: a session's reply without a field has no values".to_owned(),
                });
            }
            write_named(out, "values", values)?;
        }
        write_artifacts(out, &self.artifacts)
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let outcome = known(fields, "outcome", Outcome::parse)?;
        let state = read_state(fields)?;
        let values = match fields.opt("values") {
            Some(_) => Some(read_named(fields, "values")?),
            None => None,
        };
        Ok(SessionReply {
            outcome,
            state,
            values,
            artifacts: read_artifacts(fields)?,
        })
    }
}

impl Shape for SessionEvent {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("device", &self.device);
        write_session_id(out, &self.session_id)?;
        out.number("seq", event_seq(self.seq)?);
        write_state(out, &self.state)?;
        out.array("t", |items| {
            write_interval(items, &self.t);
            Ok(())
        })?;
        let clock = spelling("clock", &self.clock, ClockName::as_str, ClockName::parse)?;
        out.string("clock", clock);
        if let Some(detail) = &self.detail {
            out.string("detail", detail);
        }
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(SessionEvent {
            device: fields.string("device")?,
            session_id: read_session_id(fields)?,
            seq: event_seq(fields.u64("seq")?)?,
            state: read_state(fields)?,
            t: read_interval(fields.req("t")?, "t")?,
            clock: known(fields, "clock", ClockName::parse)?,
            detail: fields.opt_string("detail")?,
        })
    }
}

/// A session's events are numbered from 1.
fn event_seq(seq: u64) -> Result<u64, WireError> {
    if seq == 0 {
        return Err(WireError::WrongType { field: "seq" });
    }
    Ok(seq)
}

impl Shape for ArtifactReport {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        digest(&self.sha256)?;
        out.string("name", &self.name);
        out.number("bytes", self.bytes);
        out.string("sha256", &self.sha256);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let name = fields.string("name")?;
        let bytes = fields.u64("bytes")?;
        let sha256 = fields.string("sha256")?;
        digest(&sha256)?;
        Ok(ArtifactReport {
            name,
            bytes,
            sha256,
        })
    }
}

/// The 64 lowercase hex digits of a SHA-256, without `sha256:`.
fn digest(text: &str) -> Result<(), WireError> {
    let hex = |byte: u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
    if text.len() != 64 || !text.bytes().all(hex) {
        return Err(WireError::WrongType { field: "sha256" });
    }
    Ok(())
}

impl Shape for Basis {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.number("samples", self.samples);
        out.number("lost", self.lost);
        out.array("span", |items| {
            write_span(
                items,
                &TimeSpan {
                    start: Nanos(self.from_ns),
                    end: Nanos(self.to_ns),
                },
            );
            Ok(())
        })?;
        let clock = spelling("clock", &self.clock, ClockName::as_str, ClockName::parse)?;
        out.string("clock", clock);
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let samples = fields.u64("samples")?;
        let lost = fields.u64("lost")?;
        let span = read_span(fields.req("span")?, "span")?;
        Ok(Basis {
            samples,
            lost,
            from_ns: span.start.0,
            to_ns: span.end.0,
            clock: known(fields, "clock", ClockName::parse)?,
        })
    }
}

impl Shape for SafeSession {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        write_session_id(out, &self.session_id)?;
        out.bool("commanded", self.commanded);
        write_state(out, &self.state)?;
        if let Some(reason) = &self.reason {
            out.object("reason", |out| reason.write(out))?;
        }
        Ok(())
    }

    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let session_id = read_session_id(fields)?;
        let commanded = fields.bool("commanded")?;
        let state = read_state(fields)?;
        let reason = if fields.opt("reason").is_some() {
            Some(fields.object("reason", crate::device::SafeReason::read)?)
        } else {
            None
        };
        Ok(SafeSession {
            session_id,
            commanded,
            state,
            reason,
        })
    }
}
