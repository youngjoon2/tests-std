//! Bundle D shares value and evidence codecs with device calls.
use super::*;
use crate::command::{Finished, Invoke as Callback, Record, Run, Wait};
bodies!(Run, Finished, Callback, Wait, Record);

pub(super) fn write_named<T: Shape>(
    out: &mut Object<'_>,
    key: &'static str,
    pairs: &[(String, T)],
) -> Result<(), WireError> {
    json::unique_keys(key, pairs.iter().map(|(k, _)| k.as_str()))?;
    out.object(key, |out| {
        pairs
            .iter()
            .try_for_each(|(k, v)| out.object(k, |out| v.write(out)))
    })
}
pub(super) fn read_named<T: Shape>(
    fields: &mut Fields<'_, '_>,
    key: &'static str,
) -> Result<Vec<(String, T)>, WireError> {
    let node = fields.req(key)?;
    fields.named(node, key, |k, fields| Ok((k.to_owned(), T::read(fields)?)))
}
impl Shape for Run {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        if self.deadline_ms == 0 {
            return Err(WireError::Unencodable {
                detail: "deadline_ms must be positive".into(),
            });
        }
        out.string("command", &self.command);
        write_named(out, "args", &self.args)?;
        json::unique_keys("roles", self.roles.iter().map(|(k, _)| k.as_str()))?;
        out.object("roles", |out| {
            for (formal, actual) in &self.roles {
                out.string(formal, actual);
            }
            Ok(())
        })?;
        out.number("deadline_ms", self.deadline_ms);
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let command = fields.string("command")?;
        let args = read_named(fields, "args")?;
        let roles = fields
            .req("roles")?
            .entries("roles")?
            .iter()
            .map(|m| Ok((m.key.clone(), m.value.string("roles")?)))
            .collect::<Result<_, WireError>>()?;
        let deadline_ms = fields.u64("deadline_ms")?;
        if deadline_ms == 0 {
            return Err(WireError::WrongType {
                field: "deadline_ms",
            });
        }
        Ok(Self {
            command,
            args,
            roles,
            deadline_ms,
        })
    }
}
impl Shape for Finished {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string(
            "outcome",
            spelling("outcome", &self.outcome, Outcome::as_str, Outcome::parse)?,
        );
        write_named(out, "outputs", &self.outputs)
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            outcome: known(fields, "outcome", Outcome::parse)?,
            outputs: read_named(fields, "outputs")?,
        })
    }
}
impl Shape for Callback {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("parent", &self.parent);
        out.string("role", &self.role);
        out.string("member", &self.member);
        write_named(out, "args", &self.args)
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            parent: fields.string("parent")?,
            role: fields.string("role")?,
            member: fields.string("member")?,
            args: read_named(fields, "args")?,
        })
    }
}
impl Shape for Wait {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("parent", &self.parent);
        out.number("duration_ns", self.duration_ns);
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            parent: fields.string("parent")?,
            duration_ns: fields.u64("duration_ns")?,
        })
    }
}
impl Shape for Record {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("parent", &self.parent);
        out.string("label", &self.label);
        out.object("value", |out| self.value.write(out))
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            parent: fields.string("parent")?,
            label: fields.string("label")?,
            value: fields.object("value", ArgValue::read)?,
        })
    }
}
