//! Who started a run (contract 59, 8; `hbs_wire.md` 「시작한 쪽」): the object of a start's
//! `requested_by` and of a record header's `started_by`, `{"by":"agent","agent":…,"approval":…}`.
//! Both members are read here, so the two places read one form.

use hbs_record::started_by::{AgentApproval, AgentName, StartedBy, StartedByRecord};

use crate::Known;
use crate::common::WireError;
use crate::json::{Fields, Node};

/// The spelling of `by` for a run an AI operation started ([`StartedBy::by`] of
/// [`StartedBy::Agent`]): the only `by` this version reads.
pub(crate) const BY_AGENT: &str = "agent";

/// Who started the run, from the object `node` of the member `key` of `fields`. A `by`, an
/// `agent` or an `approval` this version does not know keeps the member's JSON text as it was
/// received (FB-2): nothing of it is guessed, and nothing inside it is then an unknown member,
/// since the text holds it all. A member that is no object, or a `by`, `agent` or `approval` that
/// is missing or no string, is the wrong shape. Inside a value this version reads, a member it
/// does not know is reported by its path, as anywhere.
pub(crate) fn started_by<'n, 'a>(
    fields: &mut Fields<'n, 'a>,
    node: &'n Node<'a>,
    key: &'static str,
) -> Result<Known<StartedBy>, WireError> {
    let path = fields.path_of(key);
    fields.open(node, key, path, |inner| {
        let by = inner.string("by")?;
        let read = if by == BY_AGENT {
            let agent = inner.string("agent")?;
            let approval = inner.string("approval")?;
            AgentName::parse(&agent)
                .zip(AgentApproval::parse(&approval))
                .map(|(agent, approval)| StartedBy::Agent { agent, approval })
        } else {
            None
        };
        Ok(match read {
            Some(value) => Known::Known(value),
            None => {
                for member in node.entries(key)? {
                    inner.opt(&member.key);
                }
                Known::Unrecognized(node.text().to_owned())
            }
        })
    })
}

/// The header member as the record holds it.
pub(crate) fn record_of(read: Known<StartedBy>) -> StartedByRecord {
    match read {
        Known::Known(value) => StartedByRecord::Read(value),
        Known::Unrecognized(text) => StartedByRecord::Unrecognized(text),
    }
}
