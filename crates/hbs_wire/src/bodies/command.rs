//! Bundle D shares value and evidence codecs with device calls.
use super::*;
use crate::command::{
    CommandOutput, ComputedValue, Finished, Invoke as Callback, Record, Run, Wait,
};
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
        session::write_artifact_dir(out, &self.artifact_dir);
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
            artifact_dir: session::read_artifact_dir(fields)?,
        })
    }
}
impl Shape for Finished {
    /// `outcome, outputs, detail?, artifacts?` (contract changes P2-C and P3-C2): the detail of an outcome that is not
    /// `done`; a `done` result has none.
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string(
            "outcome",
            spelling("outcome", &self.outcome, Outcome::as_str, Outcome::parse)?,
        );
        write_named(out, "outputs", &self.outputs)?;
        if let Some(detail) = &self.detail {
            if self.outcome == Known::Known(Outcome::Done) {
                return Err(WireError::Unencodable {
                    detail: "detail: a done result has no detail".to_owned(),
                });
            }
            out.string("detail", detail);
        }
        session::write_artifacts(out, &self.artifacts)
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let outcome = known(fields, "outcome", Outcome::parse)?;
        let outputs = read_named(fields, "outputs")?;
        let detail = fields.opt_string("detail")?;
        // A `done` result that says why it failed is not understood (`hbs_wire.md`, "P2-C").
        if detail.is_some() && outcome == Known::Known(Outcome::Done) {
            return Err(WireError::WrongType { field: "detail" });
        }
        Ok(Self {
            outcome,
            outputs,
            detail,
            artifacts: session::read_artifacts(fields)?,
        })
    }
}
impl Shape for CommandOutput {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        match self {
            CommandOutput::Observed(value) => value.write(out),
            CommandOutput::Computed(value) => value.write(out),
        }
    }
    /// An output whose `origin` is `computed` is a computed one; any other is an observed one
    /// with its time (`hbs_wire.md`, "P2-C").
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let computed = fields
            .opt("origin")
            .map(|node| node.string("origin"))
            .transpose()?
            .is_some_and(|origin| origin == Origin::Computed.as_str());
        if computed {
            ComputedValue::read(fields).map(CommandOutput::Computed)
        } else {
            ValueOut::read(fields).map(CommandOutput::Observed)
        }
    }
}
impl Shape for ComputedValue {
    /// `value, unit?, as?, origin`: the spelling of section 4.1 and the origin `computed`; no
    /// `t` and no `clock` (a computed value has no device time).
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        let text = self.value.get();
        let readable = serde_json::from_str::<String>(text).is_ok()
            || (self.kind.is_some() && serde_json::from_str::<bool>(text).is_ok());
        if !readable {
            return Err(WireError::Unencodable {
                detail: "value: a computed value is a JSON string, or a JSON bool with as"
                    .to_owned(),
            });
        }
        out.raw("value", text);
        if let Some(unit) = &self.unit {
            out.string("unit", unit);
        }
        write_kind(out, &self.kind)?;
        out.string("origin", Origin::Computed.as_str());
        Ok(())
    }
    /// A computed output that holds a time or a clock is not understood (`hbs_wire.md`,
    /// "P2-C", rule 1).
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let value = fields.req("value")?;
        let kind = fields.opt("as");
        if !argument_value(kind.is_some(), value) {
            return Err(WireError::WrongType { field: "value" });
        }
        if fields.string("origin")? != Origin::Computed.as_str() {
            return Err(WireError::WrongType { field: "origin" });
        }
        if fields.opt("t").is_some() {
            return Err(WireError::WrongType { field: "t" });
        }
        if fields.opt("clock").is_some() {
            return Err(WireError::WrongType { field: "clock" });
        }
        Ok(ComputedValue {
            value: value.raw_json(),
            unit: fields.opt_string("unit")?,
            kind: kind_of(kind)?,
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
