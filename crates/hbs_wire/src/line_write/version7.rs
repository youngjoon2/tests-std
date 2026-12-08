//! The lines and members of record version 7 (`hbs_wire.md`, "P3-C2").

use super::*;
use crate::line_rules::{self, Misfit};
use hbs_record::ReadValue;
use hbs_record::version7::{ArtifactEvent, Basis, SafeSessionLine, SecretMarker, SecretsHeader};
use hbs_schema::TimeSpan;

/// A line that is none is not written: it would not be read back.
fn fits(rule: Result<(), Misfit>) -> Result<(), WireError> {
    rule.map_err(|misfit| WireError::Unencodable {
        detail: match misfit {
            Misfit::Missing(field) => format!("{field}: the line must hold it"),
            Misfit::Excluded(field) => format!("{field}: not on this line"),
        },
    })
}

/// The session of a stored plan's entry.
pub(super) fn session_id(out: &mut Object<'_>, id: &str) -> Result<(), WireError> {
    fits(line_rules::session_id(id))?;
    out.string("session_id", id);
    Ok(())
}

pub(super) fn marker(out: &mut Object<'_>, marker: &SecretMarker) {
    match marker {
        SecretMarker::Stored(name) => out.string("secret", name.as_str()),
        SecretMarker::Sensitive { role, reading } => {
            out.string("sensitive", &joined(role, reading));
        }
    }
}

/// How many places of the line's texts the host masked, right before `source`: never 0.
pub(super) fn redacted(out: &mut Object<'_>, count: Option<u64>) -> Result<(), WireError> {
    match count {
        Some(0) => Err(WireError::WrongType { field: "redacted" }),
        Some(count) => {
            out.number("redacted", count);
            Ok(())
        }
        None => Ok(()),
    }
}

pub(super) fn basis(out: &mut Object<'_>, basis: Option<&Basis>) -> Result<(), WireError> {
    let Some(basis) = basis else {
        return Ok(());
    };
    out.object("basis", |out| {
        out.number("samples", basis.samples);
        out.number("lost", basis.lost);
        let covered = TimeSpan {
            start: basis.from,
            end: basis.to,
        };
        span(out, "span", Some(&covered))?;
        out.string("clock", basis.clock.as_str());
        Ok(())
    })
}

pub(super) fn secrets(
    out: &mut Object<'_>,
    secrets: Option<&SecretsHeader>,
) -> Result<(), WireError> {
    let Some(secrets) = secrets else {
        return Ok(());
    };
    if secrets.names.is_empty() {
        return Err(unencodable(
            "secrets: a plan that calls none has no such member",
        ));
    }
    out.object("secrets", |out| {
        out.string("store", secrets.store.as_str());
        names(out, "names", &secrets.names);
        Ok(())
    })
}

pub(super) fn safe_sessions(
    out: &mut Object<'_>,
    sessions: &[SafeSessionLine],
) -> Result<(), WireError> {
    if sessions.is_empty() {
        return Ok(());
    }
    out.array("sessions", |items| {
        sessions.iter().try_for_each(|session| {
            fits(line_rules::session_id(&session.session_id))?;
            items.object(|out| {
                out.string("session_id", &session.session_id);
                match session.commanded {
                    Some(commanded) => out.bool("commanded", commanded),
                    None => out.null("commanded"),
                }
                out.string("state", session.state.as_str());
                stage_three::reason(out, session.reason.as_ref())
            })
        })
    })
}

pub(super) fn artifact(out: &mut Object<'_>, line: &ArtifactEvent) -> Result<(), WireError> {
    fits(line_rules::artifact(line))?;
    if let Some(at) = &line.step {
        step(out, at)?;
    }
    if let Some(handle) = &line.handle {
        out.string("handle", handle.as_str());
    }
    out.string("call", &line.call);
    out.string("name", line.name.as_str());
    out.string("media", &line.media);
    out.string("path", &line.path);
    if let Some(bytes) = line.bytes {
        out.number("bytes", bytes);
    }
    if let Some(digest) = &line.digest {
        out.string("digest", digest.as_str());
    }
    if let Some(reported) = &line.reported {
        out.object("reported", |out| {
            out.number("bytes", reported.bytes);
            out.string("digest", reported.digest.as_str());
            Ok(())
        })?;
    }
    out.string("outcome", line.outcome.as_str());
    detail(out, line.detail.as_ref())
}

impl Writer<'_> {
    /// The values of a reply by field: a `read` line's, and from version 7 a session call's.
    pub(super) fn read_values(
        &self,
        out: &mut Object<'_>,
        values: &[ReadValue],
    ) -> Result<(), WireError> {
        if values.is_empty() {
            return Ok(());
        }
        json::unique_keys("values", values.iter().map(|v| v.field.as_str()))?;
        out.object("values", |out| {
            values.iter().try_for_each(|value| {
                out.object(value.field.as_str(), |out| {
                    self.line_value(out, &value.value)?;
                    out.string("origin", value.origin.as_str());
                    out.array("t", |items| {
                        write_interval(items, &value.t);
                        Ok(())
                    })?;
                    out.string("clock", value.clock.as_str());
                    Ok(())
                })
            })
        })
    }

    /// A `resource` line: a stream's, or a session's.
    pub(super) fn resource(
        &self,
        out: &mut Object<'_>,
        line: &ResourceEvent,
    ) -> Result<(), WireError> {
        fits(line_rules::resource(line))?;
        let part = line.session.as_deref();
        if let Some(at) = &line.step {
            step(out, at)?;
        }
        out.string("op", line.op.as_str());
        out.string("handle", line.handle.as_str());
        if let Some((role, stream)) = &line.reading {
            if line.op != ResourceOp::Start {
                return Err(excluded("reading", "with the op start"));
            }
            out.string("reading", &joined(role, stream));
        }
        if let Some(part) = part {
            if let Some((role, session)) = &part.session {
                out.string("session", &joined(role, session));
            }
            if let Some(id) = &part.session_id {
                out.string("session_id", id);
            }
            if !part.args.is_empty() {
                self.named_values(out, "args", &part.args)?;
            }
            span(out, "t", part.t.as_ref())?;
            if let Some(at) = part.at {
                out.number("at", at.0);
            }
            clock(out, part.t.is_some() || part.at.is_some(), part.clock)?;
        }
        out.string("outcome", line.outcome.as_str());
        let refusal = part.and_then(|part| part.refusal.as_ref());
        if let Some(refusal) = refusal {
            self.refusal(out, refusal)?;
        }
        if let Some(part) = part {
            if let Some(state) = part.state {
                out.string("state", state.as_str());
            }
            self.read_values(out, &part.values)?;
        }
        if line.engine_release {
            out.string("release", ENGINE);
        }
        if let Some(path) = &line.path {
            if line.op != ResourceOp::Attach {
                return Err(excluded("path", "with the op attach"));
            }
            // A member marked `?` is never written empty in place of nothing: the reader
            // refuses `"path":""` (`hbs_wire.md` 8 "없음은 없다").
            if path.is_empty() {
                return Err(unencodable("path: an empty text in place of none"));
            }
            out.string("path", path);
        }
        if let Some(items) = line.items {
            if line.op == ResourceOp::Start {
                return Err(excluded("items", "with the ops stop and attach"));
            }
            out.number("items", items);
        }
        match refusal {
            Some(refusal) => self.effect_detail(out, refusal),
            None => detail(out, line.detail.as_ref()),
        }
    }
}
