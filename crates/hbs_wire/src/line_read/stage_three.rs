//! Record additions from contract 53, using the same input tree and unknown-member order.

use super::*;
use hbs_record::{
    ArmEvent, ArmState, ArmingHeader, BenchHeader, Capability, CapabilityVerification,
    ConnectionAction, ConnectionEvent, ControlLoss, ControlLostEvent, DeviceIdentity,
    IdentityLabel, IdentityReport, JobCheck, JournalFailureEvent, LadderEvent, LadderStep,
    NodeErrorEvent, NodePhase, NotRunEvent, NotRunReason, PauseAction, PauseEvent, RunEndEvent,
    StopEvent, StopKind, VerificationLevel,
    version5::{DeviceLayers, SuiteStopEvent},
};
use hbs_schema::BenchLayer;

pub(super) fn optional<'n, 'a, T>(
    fields: &mut Fields<'n, 'a>,
    key: &'static str,
    read: impl FnOnce(&mut Fields<'n, 'a>) -> Result<T, WireError>,
) -> Result<Option<T>, WireError> {
    match opt(fields, key)? {
        Some(node) => fields.open(node, key, fields.path_of(key), read).map(Some),
        None => Ok(None),
    }
}
pub(super) fn reason(fields: &mut Fields<'_, '_>) -> Result<Option<Detail>, WireError> {
    optional(fields, "reason", detail_members)
}
pub(super) fn verification(
    fields: &mut Fields<'_, '_>,
) -> Result<Vec<CapabilityVerification>, WireError> {
    let Some(node) = opt(fields, "verification")? else {
        return Ok(Vec::new());
    };
    fields.each(node, "verification", &mut |fields| {
        let capability = fields.object("capability", |fields| {
            match fields.string("kind")?.as_str() {
                "base" => {
                    excluded(fields, "group")?;
                    Ok(Capability::Base)
                }
                "group" => Ok(Capability::Group(name(fields, "group")?)),
                "safety_eof" => {
                    excluded(fields, "group")?;
                    Ok(Capability::SafetyEof)
                }
                _ => Err(WireError::WrongType { field: "kind" }),
            }
        })?;
        Ok(CapabilityVerification {
            capability,
            level: fields.parsed("level", VerificationLevel::parse)?,
        })
    })
}
fn job_result(
    fields: &mut Fields<'_, '_>,
    key: &'static str,
) -> Result<Result<bool, String>, WireError> {
    let node = fields.req(key)?;
    if let Kind::Bool(value) = node.kind {
        return Ok(Ok(value));
    }
    fields.open(node, key, fields.path_of(key), |fields| {
        Ok(Err(fields.string("error")?))
    })
}
pub(super) fn arming(fields: &mut Fields<'_, '_>) -> Result<ArmingHeader, WireError> {
    Ok(ArmingHeader {
        rehearsal: fields.bool("rehearsal")?,
        permit: opt(fields, "permit")?
            .map(|node| node.string("permit"))
            .transpose()?,
        fingerprint: digest(fields, "fingerprint")?,
        jobs: fields.objects("jobs", |fields| {
            Ok(JobCheck {
                connection: fields.string("connection")?,
                in_job: job_result(fields, "in_job")?,
                kill_on_close: job_result(fields, "kill_on_close")?,
                breakaway: job_result(fields, "breakaway")?,
            })
        })?,
    })
}
pub(super) fn bench(fields: &mut Fields<'_, '_>) -> Result<BenchHeader, WireError> {
    Ok(BenchHeader {
        devices: fields.objects("devices", |fields| {
            Ok(DeviceIdentity {
                device: fields.string("device")?,
                state: fields.parsed("state", IdentityLabel::parse)?,
                expected: fields.objects("expected", |fields| {
                    Ok((name(fields, "key")?, fields.string("value")?))
                })?,
                reported: fields.object("reported", |fields| {
                    match fields.string("kind")?.as_str() {
                        "no_query" => {
                            excluded(fields, "raw")?;
                            excluded(fields, "fields")?;
                            Ok(IdentityReport::NoQuery)
                        }
                        "absent" => {
                            excluded(fields, "raw")?;
                            excluded(fields, "fields")?;
                            Ok(IdentityReport::Absent)
                        }
                        "unreadable" => {
                            excluded(fields, "fields")?;
                            Ok(IdentityReport::Unreadable {
                                raw: fields.string("raw")?,
                            })
                        }
                        "fields" => {
                            excluded(fields, "raw")?;
                            Ok(IdentityReport::Fields(
                                fields.objects("fields", |fields| {
                                    Ok((fields.string("key")?, fields.string("value")?))
                                })?,
                            ))
                        }
                        _ => Err(WireError::WrongType { field: "kind" }),
                    }
                })?,
                layer: optional(fields, "layer", device_layers)?,
            })
        })?,
    })
}

/// `layer` of a header device (record version 5, ADR 0057): the layer of each key that has a
/// value, `shared` or `local`. Another spelling has no place in a record (4.3).
fn device_layers(fields: &mut Fields<'_, '_>) -> Result<DeviceLayers, WireError> {
    let mut layer = |key: &'static str| -> Result<Option<BenchLayer>, WireError> {
        fields
            .opt(key)
            .map(|node| {
                BenchLayer::parse(&node.string(key)?).ok_or(WireError::WrongType { field: key })
            })
            .transpose()
    };
    Ok(DeviceLayers {
        address: layer("address")?,
        unit: layer("unit")?,
        expect: layer("expect")?,
        settings: layer("settings")?,
    })
}
fn timestamp(fields: &mut Fields<'_, '_>) -> Result<(Nanos, ClockName), WireError> {
    Ok((
        Nanos(fields.u64("at")?),
        fields.parsed("clock", ClockName::parse)?,
    ))
}
fn deadline(
    fields: &mut Fields<'_, '_>,
    key: &'static str,
    at: Nanos,
    required: bool,
) -> Result<Option<Nanos>, WireError> {
    let value = fields
        .opt(key)
        .map(|node| node.u64(key).map(Nanos))
        .transpose()?;
    if required && value.is_none() {
        return Err(WireError::Missing { field: key });
    }
    if value.is_some_and(|end| end < at) {
        return Err(WireError::WrongType { field: key });
    }
    Ok(value)
}
pub(super) fn body(
    r: &Reader<'_>,
    kind: &str,
    fields: &mut Fields<'_, '_>,
) -> Result<EventBody, WireError> {
    Ok(match kind {
        "arm" => {
            let state = fields.parsed("state", ArmState::parse)?;
            let reason = reason(fields)?;
            if matches!(state, ArmState::Refused | ArmState::Disarmed) && reason.is_none() {
                return Err(WireError::Missing { field: "reason" });
            }
            let (at, clock) = timestamp(fields)?;
            EventBody::Arm(ArmEvent {
                state,
                reason,
                at,
                clock,
            })
        }
        "pause" => {
            let action = fields.parsed("action", PauseAction::parse)?;
            let (at, clock) = timestamp(fields)?;
            let until = if action == PauseAction::Resumed {
                excluded(fields, "until")?;
                None
            } else {
                deadline(fields, "until", at, action == PauseAction::Kept)?
            };
            EventBody::Pause(PauseEvent {
                action,
                at,
                clock,
                until,
            })
        }
        "ladder" => {
            let connection = fields.string("connection")?;
            let step = fields.parsed("step", LadderStep::parse)?;
            let (at, clock) = timestamp(fields)?;
            let deadline = deadline(
                fields,
                "deadline",
                at,
                matches!(step, LadderStep::WaitT1 | LadderStep::WaitT2),
            )?;
            EventBody::Ladder(LadderEvent {
                connection,
                step,
                at,
                clock,
                deadline,
                detail: detail(fields)?,
            })
        }
        "connection" => {
            let connection = fields.string("connection")?;
            let action = fields.parsed("action", ConnectionAction::parse)?;
            let (at, clock) = timestamp(fields)?;
            EventBody::Connection(ConnectionEvent {
                connection,
                action,
                at,
                clock,
                detail: detail(fields)?,
            })
        }
        "control_lost" => {
            let reason = fields.parsed("reason", ControlLoss::parse)?;
            let (at, clock) = timestamp(fields)?;
            let step = optional(fields, "step", step_members)?;
            EventBody::ControlLost(ControlLostEvent {
                reason,
                engine_release: fields
                    .opt_string("engine_release")?
                    .map(|word| {
                        hbs_record::ReleaseScope::parse(&word).ok_or(WireError::WrongType {
                            field: "engine_release",
                        })
                    })
                    .transpose()?,
                step,
                at,
                clock,
            })
        }
        "journal_failure" => {
            let device = fields.string("device")?;
            let detail = fields.object("detail", detail_members)?;
            let (at, clock) = timestamp(fields)?;
            EventBody::JournalFailure(JournalFailureEvent {
                device,
                detail,
                at,
                clock,
            })
        }
        "node_error" => EventBody::NodeError(NodeErrorEvent {
            step: step(fields)?,
            phase: fields.parsed("phase", NodePhase::parse)?,
            cause: fields.object("cause", detail_members)?,
            value: optional(fields, "value", |fields| r.line_value(fields))?,
        }),
        // Record version 2 (FX-STOP): a person's stop and a test it left unrun.
        "stop" => {
            let kind = fields.parsed("kind", StopKind::parse)?;
            let step = optional(fields, "step", step_members)?;
            let (at, clock) = timestamp(fields)?;
            EventBody::Stop(StopEvent {
                kind,
                step,
                at,
                clock,
            })
        }
        // Record version 5 (ADR 0058): a run suite's stop, after the test it names. Where it
        // stands and the verdict word it may hold are the fold's (`hbs_record.md`).
        "suite_stop" => {
            let step = step(fields)?;
            let verdict = fields.parsed("verdict", VerdictKind::parse)?;
            let (at, clock) = timestamp(fields)?;
            EventBody::SuiteStop(SuiteStopEvent {
                step,
                verdict,
                at,
                clock,
            })
        }
        "not_run" => {
            let step = step(fields)?;
            let title = fields.string("title")?;
            if title.is_empty() {
                return Err(WireError::WrongType { field: "title" });
            }
            EventBody::NotRun(NotRunEvent {
                step,
                title,
                reason: fields.parsed("reason", NotRunReason::parse)?,
            })
        }
        // Record version 3 (FX-END): the run's end that has no line of its own, in the shape of
        // the stop line. Which reasons stand in it is the fold's (`hbs_record.md`).
        "run_end" => {
            let reason = fields.parsed("reason", NotRunReason::parse)?;
            let step = optional(fields, "step", step_members)?;
            let (at, clock) = timestamp(fields)?;
            EventBody::RunEnd(RunEndEvent {
                reason,
                step,
                at,
                clock,
            })
        }
        // Record version 4 (FX-ASK1): a person line. The answer is one of that line's: an `ask`
        // is not confirmed, an `operator` is answered neither yes nor no. Which version holds it
        // is the fold's (`hbs_record.md`).
        "ask" | "operator" => {
            let step = step(fields)?;
            let text = fields.string("text")?;
            let answer = fields.parsed("answer", hbs_record::OperatorAnswer::parse)?;
            let fits = if kind == "ask" {
                answer.of_ask()
            } else {
                answer.of_operator()
            };
            if !fits {
                return Err(WireError::WrongType { field: "answer" });
            }
            let t = read_span(fields.req("t")?, "t")?;
            let clock = fields.parsed("clock", ClockName::parse)?;
            let line = hbs_record::PersonEvent {
                step,
                text,
                answer,
                t,
                clock,
            };
            if kind == "ask" {
                EventBody::Ask(line)
            } else {
                EventBody::Operator(line)
            }
        }
        _ => return Err(WireError::WrongType { field: "k" }),
    })
}
