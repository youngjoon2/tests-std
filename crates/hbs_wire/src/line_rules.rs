//! Which members of record version 7 stand together on a line (`hbs_record.md`, "기록 판 7";
//! `hbs_wire.md`, "P3-C2"). The reader and the writer hold a line to the same rules, so every line
//! written is one this version reads back.

use hbs_record::version7::{ArtifactEvent, ArtifactOutcome, SessionPart};
use hbs_record::{ResourceEvent, ResourceOp, ResourceOutcome};

use crate::session::SESSION_ID_MAX;

/// Why a line is none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Misfit {
    /// The line must hold this member.
    Missing(&'static str),
    /// The line may not hold this member, or not with this value.
    Excluded(&'static str),
}

fn required(field: &'static str, met: bool) -> Result<(), Misfit> {
    if met {
        Ok(())
    } else {
        Err(Misfit::Missing(field))
    }
}

fn only(field: &'static str, met: bool) -> Result<(), Misfit> {
    if met {
        Ok(())
    } else {
        Err(Misfit::Excluded(field))
    }
}

/// A session's name on a line: the rule of bundle E.
pub(crate) fn session_id(text: &str) -> Result<(), Misfit> {
    only(
        "session_id",
        !text.is_empty() && text.len() <= SESSION_ID_MAX,
    )
}

/// A `resource` line: a stream's as in version 6, or a session's.
pub(crate) fn resource(line: &ResourceEvent) -> Result<(), Misfit> {
    use ResourceOp::{Attach, Ended, Start, Stop, Update};
    use ResourceOutcome::{Done, Failed, NotStarted, Refused, Unknown};
    let (op, outcome) = (line.op, line.outcome);
    let Some(part) = &line.session else {
        // A stream's line, or a call of a handle that was never started.
        only("outcome", matches!(outcome, Done | NotStarted | Failed))?;
        return required(
            "session_id",
            op != Ended && (op != Update || outcome == NotStarted),
        );
    };
    let call = matches!(op, Start | Update | Stop);
    let refused = outcome == Refused;
    only("reading", line.reading.is_none())?;
    only("path", line.path.is_none())?;
    only("items", line.items.is_none())?;
    only(
        "outcome",
        match op {
            Start | Update | Stop => true,
            Attach => matches!(outcome, Done | NotStarted | Failed),
            Ended => matches!(outcome, Done | Unknown),
        },
    )?;
    required("session", op != Start || part.session.is_some())?;
    only("session", op == Start || part.session.is_none())?;
    match &part.session_id {
        Some(id) => {
            session_id(id)?;
            // A start the guard refused got no name.
            only("session_id", !(op == Start && refused))?;
        }
        None => required("session_id", refused || outcome == NotStarted)?,
    }
    only("args", part.args.is_empty() || matches!(op, Start | Update))?;
    only("t", part.t.is_none() || (call && !refused))?;
    required("at", op != Ended || part.at.is_some())?;
    only("at", op == Ended || part.at.is_none())?;
    required("error", !refused || part.refusal.is_some())?;
    only("error", refused || part.refusal.is_none())?;
    only("detail", !refused || line.detail.is_none())?;
    required("state", op != Ended || part.state.is_some())?;
    only("state", op != Attach || part.state.is_none())?;
    only(
        "values",
        part.values.is_empty() || (call && outcome == Done),
    )?;
    only("step", op != Ended || line.step.is_none())?;
    only("release", op != Ended || !line.engine_release)?;
    // A part that says nothing would be read back as no part.
    required("session_id", **part != SessionPart::default())
}

/// The name of a call's folder: `c<n>` or `cmd<n>`, `n` in decimal.
fn is_call(text: &str) -> bool {
    let digits = text
        .strip_prefix("cmd")
        .or_else(|| text.strip_prefix('c'))
        .unwrap_or_default();
    !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
}

/// An `artifact` line: the members its outcome says the host knows, and the path of its call.
pub(crate) fn artifact(line: &ArtifactEvent) -> Result<(), Misfit> {
    use ArtifactOutcome::{Incomplete, Mismatch, Missing, NotProduced, Saved, TooLarge};
    only("call", is_call(&line.call))?;
    only(
        "path",
        line.path == format!("artifacts/{}/{}", line.call, line.name.as_str()),
    )?;
    let outcome = line.outcome;
    let measured = !matches!(outcome, NotProduced | Missing);
    required("bytes", !measured || line.bytes.is_some())?;
    only("bytes", measured || line.bytes.is_none())?;
    let read = matches!(outcome, Saved | Mismatch);
    required("digest", !read || line.digest.is_some())?;
    only(
        "digest",
        read || outcome == Incomplete || line.digest.is_none(),
    )?;
    let reported = matches!(outcome, Missing | Mismatch);
    required("reported", !reported || line.reported.is_some())?;
    only(
        "reported",
        reported || matches!(outcome, TooLarge | Incomplete) || line.reported.is_none(),
    )?;
    let same = line.reported.as_ref().is_some_and(|reported| {
        line.bytes == Some(reported.bytes) && line.digest.as_ref() == Some(&reported.digest)
    });
    only("reported", outcome != Mismatch || !same)
}
