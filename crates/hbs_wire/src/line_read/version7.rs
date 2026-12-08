//! The lines and members of record version 7 (`hbs_wire.md`, "P3-C2").

use super::*;
use crate::line_rules::{self, Misfit};
use hbs_record::version7::{
    ArtifactEvent, ArtifactOutcome, ArtifactReport, Basis, SafeSessionLine, SecretMarker,
    SecretStore, SecretsHeader, SessionPart, SessionWord,
};

const SECRET: &str = "secret";
const SENSITIVE: &str = "sensitive";

fn fits(rule: Result<(), Misfit>) -> Result<(), WireError> {
    rule.map_err(|misfit| match misfit {
        Misfit::Missing(field) => WireError::Missing { field },
        Misfit::Excluded(field) => WireError::WrongType { field },
    })
}

/// The session of a stored plan's entry; `None` for an action entry.
pub(super) fn plan_session(fields: &mut Fields<'_, '_>) -> Result<Option<String>, WireError> {
    let id = fields.opt_string("session_id")?;
    id.as_deref()
        .map_or(Ok(()), |id| fits(line_rules::session_id(id)))?;
    Ok(id)
}

/// The marker in a value's place; `None` for a value. A marker holds no member of a value.
pub(super) fn marker(fields: &mut Fields<'_, '_>) -> Result<Option<SecretMarker>, WireError> {
    let (field, marker) = match (fields.opt(SECRET), fields.opt(SENSITIVE)) {
        (None, None) => return Ok(None),
        (Some(_), Some(_)) => (SECRET, None),
        (Some(node), None) => {
            let name = Name::new(&node.string(SECRET)?);
            (SECRET, name.map(SecretMarker::Stored))
        }
        (None, Some(node)) => {
            let parts = split(&node.string(SENSITIVE)?);
            (
                SENSITIVE,
                parts.map(|(role, reading)| SecretMarker::Sensitive { role, reading }),
            )
        }
    };
    let alone = ["value", "unit", "as"]
        .iter()
        .all(|key| fields.opt(key).is_none());
    match marker.filter(|_| alone) {
        Some(marker) => Ok(Some(marker)),
        None => Err(WireError::WrongType { field }),
    }
}

/// How many places of the line's texts the host masked: 1 or more.
pub(super) fn redacted(fields: &mut Fields<'_, '_>) -> Result<Option<u64>, WireError> {
    let Some(node) = fields.opt("redacted") else {
        return Ok(None);
    };
    match node.u64("redacted")? {
        0 => Err(WireError::WrongType { field: "redacted" }),
        count => Ok(Some(count)),
    }
}

pub(super) fn basis(fields: &mut Fields<'_, '_>) -> Result<Option<Basis>, WireError> {
    stage_three::optional(fields, "basis", |fields| {
        let samples = fields.u64("samples")?;
        let lost = fields.u64("lost")?;
        let span = read_span(fields.req("span")?, "span")?;
        Ok(Basis {
            samples,
            lost,
            from: span.start,
            to: span.end,
            clock: fields.parsed("clock", ClockName::parse)?,
        })
    })
}

pub(super) fn secrets(fields: &mut Fields<'_, '_>) -> Result<Option<SecretsHeader>, WireError> {
    stage_three::optional(fields, "secrets", |fields| {
        let store = fields.parsed("store", SecretStore::parse)?;
        let names = names(fields, "names")?;
        // A plan that calls no secret has no such member.
        if names.is_empty() {
            return Err(WireError::WrongType { field: "names" });
        }
        Ok(SecretsHeader { store, names })
    })
}

pub(super) fn safe_sessions(
    fields: &mut Fields<'_, '_>,
) -> Result<Vec<SafeSessionLine>, WireError> {
    let Some(node) = opt(fields, "sessions")? else {
        return Ok(Vec::new());
    };
    fields.each(node, "sessions", &mut |fields| {
        let session_id = fields.string("session_id")?;
        fits(line_rules::session_id(&session_id))?;
        let commanded = fields.req("commanded")?;
        let commanded = if commanded.is_null() {
            None
        } else {
            Some(commanded.bool("commanded")?)
        };
        Ok(SafeSessionLine {
            session_id,
            commanded,
            state: fields.parsed("state", SessionWord::parse)?,
            reason: stage_three::reason(fields)?,
        })
    })
}

pub(super) fn artifact(fields: &mut Fields<'_, '_>) -> Result<ArtifactEvent, WireError> {
    let line = ArtifactEvent {
        step: opt_step(fields)?,
        handle: opt_name(fields, "handle")?,
        call: fields.string("call")?,
        name: name(fields, "name")?,
        media: fields.string("media")?,
        path: fields.string("path")?,
        bytes: fields
            .opt("bytes")
            .map(|node| node.u64("bytes"))
            .transpose()?,
        digest: fields
            .opt("digest")
            .map(|_| digest(fields, "digest"))
            .transpose()?,
        reported: stage_three::optional(fields, "reported", |fields| {
            Ok(ArtifactReport {
                bytes: fields.u64("bytes")?,
                digest: digest(fields, "digest")?,
            })
        })?,
        outcome: fields.parsed("outcome", ArtifactOutcome::parse)?,
        detail: detail(fields)?,
    };
    fits(line_rules::artifact(&line))?;
    Ok(line)
}

/// A name that may be absent.
pub(super) fn opt_name(
    fields: &mut Fields<'_, '_>,
    key: &'static str,
) -> Result<Option<Name>, WireError> {
    fields.opt(key).map(|_| name(fields, key)).transpose()
}

impl Reader<'_> {
    /// The values of a reply by field: a `read` line's, and from version 7 a session call's.
    pub(super) fn read_values<'n, 'a>(
        &self,
        fields: &mut Fields<'n, 'a>,
        node: &'n Node<'a>,
    ) -> Result<Vec<ReadValue>, WireError> {
        fields.named(node, "values", |key, fields| {
            Ok(ReadValue {
                field: Name::new(key).ok_or(WireError::WrongType { field: "values" })?,
                value: self.line_value(fields)?,
                origin: fields.parsed("origin", Origin::parse)?,
                t: read_interval(fields.req("t")?, "t")?,
                clock: fields.parsed("clock", ClockName::parse)?,
            })
        })
    }

    /// A `resource` line: a stream's, or a session's when it holds a member of one.
    pub(super) fn resource(&self, fields: &mut Fields<'_, '_>) -> Result<ResourceEvent, WireError> {
        let step = opt_step(fields)?;
        let op = fields.parsed("op", ResourceOp::parse)?;
        let handle = name(fields, "handle")?;
        let reading = match fields.opt("reading") {
            Some(_) if op != ResourceOp::Start => {
                return Err(WireError::WrongType { field: "reading" });
            }
            Some(_) => Some(joined(fields, "reading")?),
            None => None,
        };
        let session = fields
            .opt("session")
            .map(|_| joined(fields, "session"))
            .transpose()?;
        let session_id = fields.opt_string("session_id")?;
        let args = match opt(fields, "args")? {
            Some(node) => self.named_values(fields, node, "args")?,
            None => Vec::new(),
        };
        let t = span(fields, "t")?;
        let at = fields
            .opt("at")
            .map(|node| node.u64("at").map(Nanos))
            .transpose()?;
        let clock = clock(fields, t.is_some() || at.is_some())?;
        let outcome = fields.parsed("outcome", ResourceOutcome::parse)?;
        let (refusal, detail) = if outcome == ResourceOutcome::Refused {
            (Some(self.refusal(fields)?), None)
        } else {
            not_refused(fields)?;
            (None, detail(fields)?)
        };
        let state = fields
            .opt("state")
            .map(|_| fields.parsed("state", SessionWord::parse))
            .transpose()?;
        let values = match opt(fields, "values")? {
            Some(node) => self.read_values(fields, node)?,
            None => Vec::new(),
        };
        let engine_release = flag(fields, "release", ENGINE)?;
        let path = match opt(fields, "path")? {
            Some(_) if op != ResourceOp::Attach => {
                return Err(WireError::WrongType { field: "path" });
            }
            Some(node) => Some(node.string("path")?),
            None => None,
        };
        let items = match fields.opt("items") {
            Some(_) if op == ResourceOp::Start => {
                return Err(WireError::WrongType { field: "items" });
            }
            Some(node) => Some(node.u64("items")?),
            None => None,
        };
        let part = SessionPart {
            session,
            session_id,
            args,
            t,
            at,
            clock,
            refusal,
            state,
            values,
        };
        let line = ResourceEvent {
            step,
            op,
            handle,
            reading,
            session: (part != SessionPart::default()).then(|| Box::new(part)),
            outcome,
            engine_release,
            path,
            items,
            detail,
        };
        fits(line_rules::resource(&line))?;
        Ok(line)
    }
}
