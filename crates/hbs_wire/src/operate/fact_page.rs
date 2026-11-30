//! A single oversized record or test still occupies one position in the caller's list.
use super::{Approval, OperateError, Outcome, fits, raw, too_long};
use crate::WireError;
use crate::json::{self, Kind, Node};

pub(super) fn single(
    encoded: &str,
    card: u64,
    approval: Approval,
) -> Result<Outcome, OperateError> {
    let page = json::read(encoded)?;
    let attempt = |limit| -> Result<Outcome, OperateError> {
        let mut text = String::new();
        bounded(&page, &mut text, limit, true)?;
        Ok(Outcome::Performed {
            card,
            approval,
            facts: raw(text)?,
        })
    };
    let mut best = attempt(1)?;
    if !fits(&best)? {
        return Err(too_long(&best));
    }
    // Keep the largest prefix that fits both escaped reply envelopes.
    let (mut low, mut high) = (1, crate::operate::CHANNEL_LINE_BYTES + 1);
    while high - low > 1 {
        let middle = low + (high - low) / 2;
        let candidate = attempt(middle)?;
        if fits(&candidate)? {
            low = middle;
            best = candidate;
        } else {
            high = middle;
        }
    }
    Ok(best)
}

fn bounded(node: &Node<'_>, out: &mut String, limit: usize, root: bool) -> Result<(), WireError> {
    match &node.kind {
        Kind::Object(members) => {
            out.push('{');
            for (i, member) in members.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                json::escape_into(out, &member.key);
                out.push(':');
                if member.key == "unrecognized" && member.value.text().len() > limit {
                    json::escape_into(out, "…");
                } else {
                    bounded(&member.value, out, limit, false)?;
                }
                if let Kind::Array(items) = &member.value.kind
                    && items.len() > limit
                {
                    out.push(',');
                    json::escape_into(out, &format!("{}_count", member.key));
                    out.push(':');
                    out.push_str(&items.len().to_string());
                }
            }
            if root {
                out.push_str(r#","truncated":true"#);
            }
            out.push('}');
        }
        Kind::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().take(limit).enumerate() {
                if i > 0 {
                    out.push(',');
                }
                bounded(item, out, limit, false)?;
            }
            out.push(']');
        }
        Kind::String if node.text().len() > limit => {
            let value = node.string("facts")?;
            if value.len() > limit {
                let end = value.floor_char_boundary(limit);
                json::escape_into(out, &format!("{}…", &value[..end]));
            } else {
                out.push_str(node.text());
            }
        }
        _ => out.push_str(node.text()),
    }
    Ok(())
}
