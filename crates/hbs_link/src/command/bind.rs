//! Bundle D conversion at the process boundary. Registry projection stays in the CLI.
use super::{CallbackBody, Fault, PackProcess};
use hbs_engine::command::{Callback, Invocation, Launch};
use hbs_schema::{Name, Nanos, UnitTable, Value, ValueType, language::LocalizedText};
use hbs_wire::{
    Known,
    device::{self, ArgValue, Body, ErrorKind, ValueKind},
    session::ArgSlot,
};

fn name(word: &str) -> Result<Name, String> {
    Name::new(word).ok_or_else(|| "invalid_name".to_owned())
}
fn annotation(raw: &ArgValue, units: &UnitTable) -> Result<Value, String> {
    let ty = match (&raw.kind, &raw.unit) {
        (None, Some(unit)) => {
            ValueType::Quantity(units.lookup(unit).ok_or("unknown_unit")?.dimension.clone())
        }
        (None, None) => ValueType::Text,
        (Some(Known::Known(kind)), None) => match kind {
            ValueKind::Bool => ValueType::Bool,
            ValueKind::Int => ValueType::Int,
            ValueKind::Text => ValueType::Text,
            ValueKind::Address => ValueType::Address,
            ValueKind::Bytes => ValueType::Bytes,
            ValueKind::Path => ValueType::Path,
            ValueKind::Unit => ValueType::Unit,
            ValueKind::Role => return Err("invalid_annotation_type".into()),
        },
        _ => return Err("invalid_annotation_type".into()),
    };
    device::arg_from_wire(raw, &ty, units).map_err(|_| "invalid_value".to_owned())
}
pub fn bind_callback(
    body: CallbackBody,
    launch: &Launch,
    units: &UnitTable,
    arguments: impl FnOnce(&Name, &Name, Vec<(String, ArgValue)>) -> Result<Vec<(Name, Value)>, String>,
) -> Result<Callback, String> {
    Ok(match body {
        CallbackBody::Wait(w) => Callback::Wait {
            duration: Nanos(w.duration_ns),
        },
        CallbackBody::Record(r) => Callback::Record {
            label: r.label,
            value: annotation(&r.value, units)?,
        },
        // `Exchange::receive` lets a command send none.
        CallbackBody::Ask(_) => return Err("unknown_callback".to_owned()),
        CallbackBody::Invoke(c) => {
            let formal = name(&c.role)?;
            let actual = launch
                .roles
                .iter()
                .find(|(f, _)| *f == formal)
                .map(|(_, role)| role)
                .ok_or("undeclared_role")?;
            let member = name(&c.member)?;
            let mut values = Vec::with_capacity(c.args.len());
            for (key, arg) in c.args {
                // `Exchange::receive` lets no marker through.
                let ArgSlot::Value(value) = arg else {
                    return Err("invalid_value".to_owned());
                };
                values.push((key, value));
            }
            let args = arguments(actual, &member, values)?;
            Callback::Invoke {
                formal,
                member,
                args,
            }
        }
    })
}

/// A memory vector has no route to an equipment endpoint. It can serve declared
/// observations, inject an unknown outcome, and advance its own clock. Why it cannot is said
/// in each language (`hbs pack test` shows the console's).
pub trait MemoryCallbacks {
    fn sample(
        &mut self,
        formal: &Name,
        member: &Name,
        args: &[(Name, Value)],
    ) -> Result<Option<device::Invoked>, LocalizedText>;
    fn advance(&mut self, by: Nanos) -> Result<(), LocalizedText>;
}
impl PackProcess {
    pub fn answer_memory(
        &mut self,
        id: Invocation,
        ticket: u64,
        callback: Callback,
        vector: &mut impl MemoryCallbacks,
    ) -> Result<(), Fault> {
        let raw = match callback {
            Callback::Invoke {
                formal,
                member,
                args,
            } => match vector
                .sample(&formal, &member, &args)
                .map_err(Fault::said)?
            {
                Some(reply) => reply.encode(),
                None => {
                    return self.answer(id, ticket, Err((ErrorKind::OutcomeUnknown, "reply_lost")));
                }
            },
            Callback::Record { .. } => device::Empty {}.encode(),
            Callback::Wait { duration } => {
                vector.advance(duration).map_err(Fault::said)?;
                device::Empty {}.encode()
            }
        }
        .map_err(|error| {
            Fault::kept(
                "invalid_value".to_owned(),
                hbs_schema::human_text!(
                    |lang| "the callback's answer cannot be encoded: {}",
                    "콜백의 답을 부호화할 수 없다: {}",
                    error.message_in(lang)
                ),
            )
        })?;
        self.answer(id, ticket, Ok(&raw))
    }
}
