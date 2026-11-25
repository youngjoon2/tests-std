use hbs_catalog::{CommandLookup, Registry};
use hbs_engine::{
    CallReply, Observed, UnknownCause,
    command::{Callback, Launch},
};
use hbs_link::command::CallbackBody;
use hbs_schema::{ClockName, Detail, Name, Nanos, Origin, TimeInterval, Value};
use hbs_wire::{
    Known,
    command::{Finished, Run},
    device::{self, Outcome},
};
pub(crate) fn run(launch: &Launch, now: Nanos) -> Result<Run, String> {
    let duration = launch
        .deadline
        .0
        .checked_sub(now.0)
        .filter(|n| *n > 0)
        .ok_or("command deadline elapsed")?;
    Ok(Run {
        command: launch.command.as_text(),
        deadline_ms: duration.div_ceil(1_000_000),
        roles: launch
            .roles
            .iter()
            .map(|(a, b)| (a.as_str().into(), b.as_str().into()))
            .collect(),
        args: launch
            .args
            .iter()
            .map(|(n, v)| {
                device::value_to_wire(v)
                    .map(|w| (n.as_str().into(), w))
                    .map_err(|e| format!("{e:?}"))
            })
            .collect::<Result<_, _>>()?,
    })
}
pub(crate) fn callback<'a>(
    body: CallbackBody,
    launch: &Launch,
    reg: &Registry,
    role_type: impl Fn(&Name) -> Option<&'a hbs_schema::TypeId>,
) -> Result<Callback, String> {
    hbs_link::command::bind_callback(body, launch, reg.units(), |actual, member, raw_args| {
        let actual_type = role_type(actual).ok_or("role_not_open")?;
        let kind = reg.type_by_id(actual_type).ok_or("unknown_type")?;
        let params = kind
            .verb(member)
            .map(|v| &v.params)
            .or_else(|| kind.reading(member).map(|r| &r.params))
            .ok_or("unknown_member")?;
        let mut args = Vec::new();
        for (key, raw) in raw_args {
            let p = params
                .iter()
                .find(|p| p.name.as_str() == key)
                .ok_or("unknown_parameter")?;
            let v = device::arg_from_wire(&raw, &p.value_type, reg.units())
                .map_err(|_| "invalid_value")?;
            args.push((p.name.clone(), v));
        }
        Ok(args)
    })
}
pub(crate) fn invoked(reply: &CallReply) -> Result<device::Invoked, String> {
    let (outcome, values) = match reply {
        CallReply::Done { values } => (Outcome::Done, values.as_slice()),
        CallReply::Failed { .. } => (Outcome::Failed, &[][..]),
        CallReply::DeviceRejected { .. } => (Outcome::Rejected, &[][..]),
        _ => return Err(format!("callback has no device outcome: {reply:?}")),
    };
    Ok(device::Invoked {
        outcome: Known::Known(outcome),
        values: values
            .iter()
            .map(|v| {
                device::value_out_to_wire(&v.value, v.origin, v.t, v.clock)
                    .map(|w| (v.name.as_str().into(), w))
                    .map_err(|e| format!("{e:?}"))
            })
            .collect::<Result<_, _>>()?,
    })
}
pub(crate) fn lost(cause: UnknownCause, detail: String) -> CallReply {
    CallReply::Unknown {
        cause,
        detail: Detail {
            kind: cause.as_str().into(),
            text: Some(detail),
        },
    }
}
pub(crate) fn finished(
    launch: &Launch,
    done: Finished,
    reg: &Registry,
    evidence: &[Observed],
    now: Nanos,
) -> Result<CallReply, String> {
    finished_on(launch, done, reg, evidence, now, ClockName::Engine)
}

/// [`finished`] on the run clock `run_clock`: an output below `setpoint_readback` is stamped
/// `now` on it. A bench's clock is the engine's; a simulation's is virtual (FR judgment D-8). A
/// measured or read-back output keeps the instant and the clock of its callback evidence.
pub(crate) fn finished_on(
    launch: &Launch,
    done: Finished,
    reg: &Registry,
    evidence: &[Observed],
    now: Nanos,
    run_clock: ClockName,
) -> Result<CallReply, String> {
    let CommandLookup::Found(def) = reg.command(&launch.command.name) else {
        return Err("command declaration missing".into());
    };
    if def.id != launch.command {
        return Err("command declaration changed".into());
    }
    if !matches!(done.outcome, Known::Known(Outcome::Done)) {
        if !done.outputs.is_empty() {
            return Err("unsuccessful command returned outputs".into());
        }
        let d = Detail {
            kind: "command-outcome".into(),
            text: Some(match &done.outcome {
                Known::Known(k) => k.as_str().into(),
                Known::Unrecognized(raw) => raw.clone(),
            }),
        };
        return match done.outcome {
            Known::Known(Outcome::Rejected) => Ok(CallReply::AdapterRejected { detail: d }),
            Known::Known(Outcome::Failed) => Ok(CallReply::Failed { detail: d }),
            _ => Err("unknown command outcome".into()),
        };
    }
    if done.outputs.len() != def.outputs.len()
        || def.outputs.iter().any(|f| {
            done.outputs
                .iter()
                .filter(|(n, _)| n == f.name.as_str())
                .count()
                != 1
        })
    {
        return Err("output names differ from the declaration".into());
    }
    let mut values = Vec::new();
    for (key, raw) in done.outputs {
        let o = def
            .outputs
            .iter()
            .find(|o| o.name.as_str() == key)
            .ok_or("unexpected command output")?;
        let Known::Known(origin) = raw.origin else {
            return Err("unknown output origin".into());
        };
        let Known::Known(clock) = raw.clock else {
            return Err("unknown output clock".into());
        };
        let value = device::value_from_wire(&raw, &o.value_type, reg.units())
            .map_err(|e| format!("{e:?}"))?;
        if o.origin
            .is_none_or(|ceiling| origin.rank() > ceiling.rank())
            || o.unit
                .as_ref()
                .is_some_and(|u| !matches!(&value,Value::Quantity(q) if &q.unit==u))
        {
            return Err("output origin or unit differs from the declaration".into());
        }
        let (t, clock) = if origin.rank() >= Origin::SetpointReadback.rank() {
            let mut matches = evidence
                .iter()
                .filter(|v| v.value == value && v.origin.rank() >= origin.rank());
            let first = matches
                .next()
                .ok_or("reported measurement has no matching callback evidence")?;
            let actual = if matches.next().is_none() {
                first
            } else {
                let mut exact = evidence.iter().filter(|v| {
                    v.value == value
                        && v.origin.rank() >= origin.rank()
                        && v.t == raw.t
                        && v.clock == clock
                });
                let choice = exact.next().ok_or("ambiguous source observation")?;
                if exact.next().is_some() {
                    return Err("ambiguous source observation".into());
                }
                choice
            };
            (actual.t, actual.clock)
        } else {
            (
                TimeInterval {
                    earliest: None,
                    latest: now,
                },
                run_clock,
            )
        };
        values.push(Observed {
            name: o.name.clone(),
            value,
            origin,
            t,
            clock,
        });
    }
    Ok(CallReply::Done { values })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn command_timeout_is_the_remaining_positive_interval_rounded_up_in_milliseconds() {
        let launch = Launch {
            invocation: hbs_engine::command::Invocation(7),
            pack: hbs_schema::TypeName::new("sample").unwrap(),
            command: hbs_catalog::CommandId {
                name: hbs_schema::TypeName::new("sample.spin_sample").unwrap(),
                major: Some(1),
            },
            args: Vec::new(),
            roles: Vec::new(),
            deadline: Nanos(3_000_001),
        };
        for (now, ms) in [(0, 4), (1, 3), (1_000_000, 3), (3_000_000, 1)] {
            assert_eq!(run(&launch, Nanos(now)).unwrap().deadline_ms, ms);
        }
        assert!(run(&launch, launch.deadline).is_err());
    }
}
