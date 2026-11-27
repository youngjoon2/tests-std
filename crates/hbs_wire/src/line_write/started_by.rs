//! Who started a run (contract 59, 8; `hbs_wire.md` 「시작한 쪽」), written as the member `key`:
//! a start's `requested_by` or a record header's `started_by`.

use hbs_record::started_by::{StartedBy, StartedByRecord};

use crate::Known;
use crate::common::WireError;
use crate::json::{self, Fields, Object};

/// Writes `value` as the member `key`. A value this version reads is its object, members in the
/// order `by`, `agent`, `approval`. A value kept as received is written as its text, and only
/// when reading that text gives it back as a value this version does not read: a text this
/// version reads (a known value held as unknown), a text that is not one object or not of the
/// member's shape, is not written.
pub(crate) fn started_by(
    out: &mut Object<'_>,
    key: &'static str,
    value: &Known<StartedBy>,
) -> Result<(), WireError> {
    match value {
        Known::Known(known @ StartedBy::Agent { agent, approval }) => out.object(key, |out| {
            out.string("by", known.by());
            out.string("agent", agent.as_str());
            out.string("approval", approval.as_str());
            Ok(())
        }),
        Known::Unrecognized(text) => {
            let held = json::object(|out| {
                out.raw(key, text);
                Ok(())
            })?;
            let node = json::read(&held)?;
            let mut fields = Fields::root(&node)?;
            let member = fields.req(key)?;
            let read = crate::line_read::started_by(&mut fields, member, key)?;
            if read != *value || !fields.finish().is_empty() {
                return Err(WireError::Unencodable {
                    detail: format!(
                        "{key}: {text} is not a value of this member this version does not read"
                    ),
                });
            }
            out.raw(key, text);
            Ok(())
        }
    }
}

/// The header member as the wire writes it.
pub(crate) fn known_of(value: &StartedByRecord) -> Known<StartedBy> {
    match value {
        StartedByRecord::Read(value) => Known::Known(*value),
        StartedByRecord::Unrecognized(text) => Known::Unrecognized(text.clone()),
    }
}
