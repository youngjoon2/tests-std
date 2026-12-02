//! Contract 53 record bodies. These are observations and never grant permission to arm.

use super::*;
use hbs_record::{
    ArmState, ArmingHeader, BenchHeader, Capability, CapabilityVerification, IdentityReport,
    LadderStep, PauseAction, version5::DeviceLayers,
};

pub(super) fn detail_at(out: &mut Object<'_>, key: &str, value: &Detail) -> Result<(), WireError> {
    out.object(key, |out| {
        out.string("kind", &value.kind);
        if let Some(text) = &value.text {
            if text.is_empty() {
                return Err(unencodable("detail: an empty text in place of none"));
            }
            out.string("text", text);
        }
        Ok(())
    })
}
pub(super) fn reason(out: &mut Object<'_>, value: Option<&Detail>) -> Result<(), WireError> {
    if let Some(value) = value {
        detail_at(out, "reason", value)?;
    }
    Ok(())
}
pub(super) fn verification(
    out: &mut Object<'_>,
    values: &[CapabilityVerification],
) -> Result<(), WireError> {
    if values.is_empty() {
        return Ok(());
    }
    out.array("verification", |items| {
        values.iter().try_for_each(|value| {
            items.object(|out| {
                out.object("capability", |out| {
                    match &value.capability {
                        Capability::Base => out.string("kind", "base"),
                        Capability::Group(group) => {
                            out.string("kind", "group");
                            out.string("group", group.as_str());
                        }
                        Capability::SafetyEof => out.string("kind", "safety_eof"),
                    }
                    Ok(())
                })?;
                out.string("level", value.level.as_str());
                Ok(())
            })
        })
    })
}
fn job_result(
    out: &mut Object<'_>,
    key: &str,
    value: &Result<bool, String>,
) -> Result<(), WireError> {
    match value {
        Ok(value) => {
            out.bool(key, *value);
            Ok(())
        }
        Err(error) => out.object(key, |out| {
            out.string("error", error);
            Ok(())
        }),
    }
}
pub(super) fn arming(out: &mut Object<'_>, value: &ArmingHeader) -> Result<(), WireError> {
    out.bool("rehearsal", value.rehearsal);
    if let Some(permit) = &value.permit {
        if permit.is_empty() {
            return Err(unencodable("permit: an empty name in place of none"));
        }
        out.string("permit", permit);
    }
    out.string("fingerprint", value.fingerprint.as_str());
    out.array("jobs", |items| {
        value.jobs.iter().try_for_each(|job| {
            items.object(|out| {
                out.string("connection", &job.connection);
                job_result(out, "in_job", &job.in_job)?;
                job_result(out, "kill_on_close", &job.kill_on_close)?;
                job_result(out, "breakaway", &job.breakaway)
            })
        })
    })
}
pub(super) fn bench(out: &mut Object<'_>, value: &BenchHeader) -> Result<(), WireError> {
    out.array("devices", |items| {
        value.devices.iter().try_for_each(|device| {
            items.object(|out| {
                out.string("device", &device.device);
                out.string("state", device.state.as_str());
                out.array("expected", |items| {
                    device.expected.iter().try_for_each(|(key, value)| {
                        items.object(|out| {
                            out.string("key", key.as_str());
                            out.string("value", value);
                            Ok(())
                        })
                    })
                })?;
                out.object("reported", |out| {
                    match &device.reported {
                        IdentityReport::NoQuery => out.string("kind", "no_query"),
                        IdentityReport::Absent => out.string("kind", "absent"),
                        IdentityReport::Unreadable { raw } => {
                            out.string("kind", "unreadable");
                            out.string("raw", raw);
                        }
                        IdentityReport::Fields(fields) => {
                            out.string("kind", "fields");
                            out.array("fields", |items| {
                                fields.iter().try_for_each(|(key, value)| {
                                    items.object(|out| {
                                        out.string("key", key);
                                        out.string("value", value);
                                        Ok(())
                                    })
                                })
                            })?;
                        }
                    }
                    Ok(())
                })?;
                if let Some(layer) = &device.layer {
                    out.object("layer", |out| device_layers(out, layer))?;
                }
                Ok(())
            })
        })
    })
}

/// `layer` of a header device (record version 5): each key that has a layer, in the order
/// `address`, `unit`, `expect`, `settings`. A layer object with no key is no value: it is not
/// written in place of none.
fn device_layers(out: &mut Object<'_>, layer: &DeviceLayers) -> Result<(), WireError> {
    let keys = [
        ("address", layer.address),
        ("unit", layer.unit),
        ("expect", layer.expect),
        ("settings", layer.settings),
    ];
    if keys.iter().all(|(_, layer)| layer.is_none()) {
        return Err(unencodable("layer: an empty object in place of none"));
    }
    for (key, layer) in keys {
        if let Some(layer) = layer {
            out.string(key, layer.as_str());
        }
    }
    Ok(())
}
fn timestamp(out: &mut Object<'_>, at: hbs_schema::Nanos, clock: ClockName) {
    out.number("at", at.0);
    out.string("clock", clock.as_str());
}
fn deadline(
    out: &mut Object<'_>,
    key: &str,
    value: Option<hbs_schema::Nanos>,
    at: hbs_schema::Nanos,
    required: bool,
) -> Result<(), WireError> {
    if required && value.is_none() {
        return Err(unencodable(&format!("{key}: a deadline is required")));
    }
    if let Some(value) = value {
        if value < at {
            return Err(unencodable(&format!("{key}: before the recorded time")));
        }
        out.number(key, value.0);
    }
    Ok(())
}
pub(super) fn body(
    w: &Writer<'_>,
    out: &mut Object<'_>,
    body: &EventBody,
) -> Result<(), WireError> {
    match body {
        EventBody::Arm(value) => {
            out.string("state", value.state.as_str());
            if matches!(value.state, ArmState::Refused | ArmState::Disarmed)
                && value.reason.is_none()
            {
                return Err(unencodable("reason: required on refused or disarmed"));
            }
            reason(out, value.reason.as_ref())?;
            timestamp(out, value.at, value.clock);
        }
        EventBody::Pause(value) => {
            out.string("action", value.action.as_str());
            out.number("at", value.at.0);
            if value.action == PauseAction::Resumed && value.until.is_some() {
                return Err(excluded("until", "on paused or kept"));
            }
            deadline(
                out,
                "until",
                value.until,
                value.at,
                value.requires_deadline(w.source),
            )?;
            out.string("clock", value.clock.as_str());
        }
        EventBody::Ladder(value) => {
            out.string("connection", &value.connection);
            out.string("step", value.step.as_str());
            out.number("at", value.at.0);
            deadline(
                out,
                "deadline",
                value.deadline,
                value.at,
                matches!(value.step, LadderStep::WaitT1 | LadderStep::WaitT2),
            )?;
            out.string("clock", value.clock.as_str());
            detail(out, value.detail.as_ref())?;
        }
        EventBody::Connection(value) => {
            out.string("connection", &value.connection);
            out.string("action", value.action.as_str());
            timestamp(out, value.at, value.clock);
            detail(out, value.detail.as_ref())?;
        }
        EventBody::ControlLost(value) => {
            out.string("reason", value.reason.as_str());
            if let Some(position) = &value.step {
                step(out, position)?;
            }
            if let Some(scope) = value.engine_release {
                out.string("engine_release", scope.as_str());
            }
            timestamp(out, value.at, value.clock);
        }
        EventBody::JournalFailure(value) => {
            out.string("device", &value.device);
            detail_at(out, "detail", &value.detail)?;
            timestamp(out, value.at, value.clock);
        }
        EventBody::NodeError(value) => {
            step(out, &value.step)?;
            out.string("phase", value.phase.as_str());
            detail_at(out, "cause", &value.cause)?;
            if let Some(value) = &value.value {
                out.object("value", |out| w.line_value(out, value))?;
            }
        }
        // Record version 2 (FX-STOP): a person's stop and a test it left unrun.
        EventBody::Stop(value) => {
            out.string("kind", value.kind.as_str());
            if let Some(position) = &value.step {
                step(out, position)?;
            }
            timestamp(out, value.at, value.clock);
        }
        // Record version 5 (ADR 0058): a run suite's stop, after the test it names.
        EventBody::SuiteStop(value) => {
            step(out, &value.step)?;
            out.string("verdict", value.verdict.as_str());
            timestamp(out, value.at, value.clock);
        }
        EventBody::NotRun(value) => {
            step(out, &value.step)?;
            if value.title.is_empty() {
                return Err(unencodable("title: an empty title in place of the test's"));
            }
            out.string("title", &value.title);
            out.string("reason", value.reason.as_str());
        }
        // Record version 3 (FX-END): the run's end that has no line of its own.
        EventBody::RunEnd(value) => {
            out.string("reason", value.reason.as_str());
            if let Some(position) = &value.step {
                step(out, position)?;
            }
            timestamp(out, value.at, value.clock);
        }
        // Record version 4 (FX-ASK1): a person line, the text the run showed, the answer, and
        // the time from the asking to the answer.
        EventBody::Ask(value) | EventBody::Operator(value) => {
            let fits = match body {
                EventBody::Ask(_) => value.answer.of_ask(),
                _ => value.answer.of_operator(),
            };
            if !fits {
                return Err(unencodable("answer: no answer of this line"));
            }
            step(out, &value.step)?;
            out.string("text", &value.text);
            out.string("answer", value.answer.as_str());
            out.array("t", |items| {
                write_span(items, &value.t);
                Ok(())
            })?;
            out.string("clock", value.clock.as_str());
        }
        _ => return Err(unencodable("a line kind this version does not know")),
    }
    Ok(())
}
