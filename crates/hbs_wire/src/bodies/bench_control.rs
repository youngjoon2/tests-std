//! Wire bodies for the stage-four extension of the control protocol.
use super::*;

bodies!(
    c::BenchFiles,
    c::BenchConnection,
    c::BenchApproval,
    c::BenchPermitRequest,
    c::BenchObservation,
    c::BenchRecovery,
    c::RecoveryReport
);

/// `{"bench":{"path":…}}` (FX-SAFE, `hbs_wire.md` 29.1): the bench of `bench.preflight`
/// without a digest, as `hbs safe --bench` takes a path. An empty path is not a bench file.
impl Shape for c::BenchRecovery {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        if self.bench.is_empty() {
            return Err(bad("bench.path: empty"));
        }
        out.object("bench", |out| {
            out.string("path", &self.bench);
            Ok(())
        })
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let bench = fields.object("bench", |fields| fields.string("path"))?;
        if bench.is_empty() {
            return Err(WireError::WrongType { field: "path" });
        }
        Ok(Self { bench })
    }
}

fn write_outcome(
    out: &mut Object<'_>,
    outcome: Option<&Known<c::ChannelOutcome>>,
) -> Result<(), WireError> {
    if let Some(v) = outcome {
        out.string(
            "outcome",
            spelling(
                "outcome",
                v,
                c::ChannelOutcome::as_str,
                c::ChannelOutcome::parse,
            )?,
        );
    }
    Ok(())
}
fn read_outcome(
    fields: &mut Fields<'_, '_>,
) -> Result<Option<Known<c::ChannelOutcome>>, WireError> {
    fields
        .opt("outcome")
        .map(|n| known_of(n, "outcome", c::ChannelOutcome::parse))
        .transpose()
}

impl Shape for c::RecoveredChannel {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("bench", &self.bench);
        out.string("device", &self.device);
        out.string("endpoint", &self.endpoint);
        out.string("channel", &self.channel);
        out.string("role", &self.role);
        write_outcome(out, self.outcome.as_ref())?;
        out.bool("settled", self.settled);
        if let Some(v) = &self.detail {
            out.string("detail", v);
        }
        write_words(out, self.reason.as_deref())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            bench: fields.string("bench")?,
            device: fields.string("device")?,
            endpoint: fields.string("endpoint")?,
            channel: fields.string("channel")?,
            role: fields.string("role")?,
            outcome: read_outcome(fields)?,
            settled: fields.bool("settled")?,
            detail: fields.opt_string("detail")?,
            reason: read_words(fields)?,
        })
    }
}

impl Shape for c::RecoveredBus {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("device", &self.device);
        write_outcome(out, self.outcome.as_ref())?;
        write_words(out, self.reason.as_deref())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            device: fields.string("device")?,
            outcome: read_outcome(fields)?,
            reason: read_words(fields)?,
        })
    }
}

impl Shape for c::RecoveryFault {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("device", &self.device);
        write_words(out, Some(&self.reason))
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            device: fields.string("device")?,
            reason: read_words(fields)?.ok_or(WireError::Missing { field: "reason" })?,
        })
    }
}

impl Shape for c::RecoveryReport {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.bool("all_confirmed", self.all_confirmed);
        out.array("channels", |items| {
            self.channels
                .iter()
                .try_for_each(|v| items.object(|out| v.write(out)))
        })?;
        out.array("buses", |items| {
            self.buses
                .iter()
                .try_for_each(|v| items.object(|out| v.write(out)))
        })?;
        out.array("faults", |items| {
            self.faults
                .iter()
                .try_for_each(|v| items.object(|out| v.write(out)))
        })
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            all_confirmed: fields.bool("all_confirmed")?,
            channels: fields.objects("channels", c::RecoveredChannel::read)?,
            buses: fields.objects("buses", c::RecoveredBus::read)?,
            faults: fields.objects("faults", c::RecoveryFault::read)?,
        })
    }
}

impl Shape for c::BenchFiles {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        if self.profile_chain.is_empty() {
            return Err(bad("profile_chain: empty input list"));
        }
        out.object("bench", |out| self.bench.write(out))?;
        if let Some(local) = &self.bench_local {
            out.object("bench_local", |out| local.write(out))?;
        }
        out.array("profile_chain", |items| {
            self.profile_chain
                .iter()
                .try_for_each(|v| items.object(|out| v.write(out)))
        })?;
        if let Some(binding) = &self.manual {
            out.object("manual_session", |out| binding.write(out))?;
        }
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let bench = fields.object("bench", c::InputFile::read)?;
        let bench_local = fields
            .opt("bench_local")
            .map(|node| {
                fields.open(
                    node,
                    "bench_local",
                    fields.path_of("bench_local"),
                    c::InputFile::read,
                )
            })
            .transpose()?;
        let profile_chain = fields.objects("profile_chain", c::InputFile::read)?;
        if profile_chain.is_empty() {
            return Err(WireError::WrongType {
                field: "profile_chain",
            });
        }
        Ok(Self {
            bench,
            bench_local,
            profile_chain,
            manual: fields
                .opt("manual_session")
                .map(|node| {
                    fields
                        .open(
                            node,
                            "manual_session",
                            fields.path_of("manual_session"),
                            c::ManualBinding::read,
                        )
                        .map(Box::new)
                })
                .transpose()?,
        })
    }
}

impl Shape for c::BenchConnection {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.number("session", self.session);
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            session: fields.u64("session")?,
        })
    }
}

impl Shape for c::BenchApproval {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.number("session", self.session);
        write_digest(out, "fingerprint", &self.fingerprint)?;
        out.strings("unreadable_protection", &self.unreadable_protection);
        out.strings("unverified_safety", &self.unverified_safety);
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            session: fields.u64("session")?,
            fingerprint: read_digest(fields, "fingerprint")?,
            unreadable_protection: fields.strings("unreadable_protection")?,
            unverified_safety: fields.strings("unverified_safety")?,
        })
    }
}

impl Shape for c::BenchPermitRequest {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.object("approval", |out| self.approval.write(out))?;
        out.number("expires_utc", self.expires_utc);
        if let Some(flag) = self.without_watchdog {
            out.bool("without_watchdog", flag);
        }
        if let Some(digest) = &self.test_bundle {
            write_digest(out, "test_bundle", digest)?;
        }
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            approval: fields.object("approval", c::BenchApproval::read)?,
            expires_utc: fields.req("expires_utc")?.i64("expires_utc")?,
            without_watchdog: fields
                .opt("without_watchdog")
                .map(|v| v.bool("without_watchdog"))
                .transpose()?,
            test_bundle: optional_digest(fields, "test_bundle")?,
        })
    }
}

#[path = "bench_control/evidence.rs"]
mod evidence;
impl Shape for c::BenchDevice {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("device", &self.device);
        out.string("connection", &self.connection);
        out.string(
            "state",
            spelling(
                "state",
                &self.state,
                c::DevicePhase::as_str,
                c::DevicePhase::parse,
            )?,
        );
        out.string(
            "identity",
            spelling(
                "identity",
                &self.identity,
                c::DeviceIdentity::as_str,
                c::DeviceIdentity::parse,
            )?,
        );
        if let Some(value) = self.unreadable_protection {
            out.bool("unreadable_protection", value);
        }
        if let Some(value) = self.unverified_safety {
            out.bool("unverified_safety", value);
        }
        out.array("evidence", |items| {
            self.evidence
                .iter()
                .try_for_each(|v| items.object(|out| v.write(out)))
        })?;
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            device: fields.string("device")?,
            connection: fields.string("connection")?,
            state: known(fields, "state", c::DevicePhase::parse)?,
            identity: known(fields, "identity", c::DeviceIdentity::parse)?,
            unreadable_protection: fields
                .opt("unreadable_protection")
                .map(|v| v.bool("unreadable_protection"))
                .transpose()?,
            unverified_safety: fields
                .opt("unverified_safety")
                .map(|v| v.bool("unverified_safety"))
                .transpose()?,
            evidence: fields.objects("evidence", c::BenchEvidence::read)?,
        })
    }
}

impl Shape for c::BenchChannel {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("device", &self.device);
        out.string("endpoint", &self.endpoint);
        out.string("channel", &self.channel);
        if let Some(v) = &self.role {
            out.string("role", v);
        }
        if let Some(v) = &self.outcome {
            out.string(
                "outcome",
                spelling(
                    "outcome",
                    v,
                    c::ChannelOutcome::as_str,
                    c::ChannelOutcome::parse,
                )?,
            );
        }
        if let Some(v) = &self.detail {
            out.string("detail", v);
        }
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            device: fields.string("device")?,
            endpoint: fields.string("endpoint")?,
            channel: fields.string("channel")?,
            role: fields.opt_string("role")?,
            outcome: fields
                .opt("outcome")
                .map(|n| known_of(n, "outcome", c::ChannelOutcome::parse))
                .transpose()?,
            detail: fields.opt_string("detail")?,
        })
    }
}

fn optional_digest(
    fields: &mut Fields<'_, '_>,
    key: &'static str,
) -> Result<Option<String>, WireError> {
    fields
        .opt(key)
        .map(|v| {
            let s = v.string(key)?;
            if is_digest(&s) {
                Ok(s)
            } else {
                Err(WireError::WrongType { field: key })
            }
        })
        .transpose()
}

impl Shape for c::BenchObservation {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.number("session", self.session);
        if let Some(revision) = self.revision {
            out.number("revision", revision);
        }
        if let Some(t) = self.idle_time {
            out.number("idle_observed_ns", t.observed_ns);
            out.number("idle_deadline_ns", t.deadline_ns);
        }
        out.bool("closed", self.closed);
        out.string(
            "state",
            spelling(
                "state",
                &self.state,
                c::BenchPhase::as_str,
                c::BenchPhase::parse,
            )?,
        );
        if let Some(v) = &self.fingerprint {
            write_digest(out, "fingerprint", v)?;
        }
        out.array("devices", |items| {
            self.devices
                .iter()
                .try_for_each(|v| items.object(|out| v.write(out)))
        })?;
        out.array("channels", |items| {
            self.channels
                .iter()
                .try_for_each(|v| items.object(|out| v.write(out)))
        })?;
        if let Some(v) = &self.permit {
            out.string("permit", v);
        }
        out.array("evidence", |items| {
            self.evidence
                .iter()
                .try_for_each(|v| items.object(|out| v.write(out)))
        })?;
        if let Some(v) = &self.detail {
            out.string("detail", v);
        }
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let idle_time = match (
            fields
                .opt("idle_observed_ns")
                .map(|v| v.u64("idle_observed_ns"))
                .transpose()?,
            fields
                .opt("idle_deadline_ns")
                .map(|v| v.u64("idle_deadline_ns"))
                .transpose()?,
        ) {
            (None, None) => None,
            (Some(observed_ns), Some(deadline_ns)) => Some(c::BenchIdleTime {
                observed_ns,
                deadline_ns,
            }),
            (None, Some(_)) => {
                return Err(WireError::Missing {
                    field: "idle_observed_ns",
                });
            }
            (Some(_), None) => {
                return Err(WireError::Missing {
                    field: "idle_deadline_ns",
                });
            }
        };
        Ok(Self {
            idle_time,
            session: fields.u64("session")?,
            revision: fields
                .opt("revision")
                .map(|v| v.u64("revision"))
                .transpose()?,
            closed: fields.bool("closed")?,
            state: known(fields, "state", c::BenchPhase::parse)?,
            fingerprint: optional_digest(fields, "fingerprint")?,
            devices: fields.objects("devices", c::BenchDevice::read)?,
            channels: fields.objects("channels", c::BenchChannel::read)?,
            permit: fields.opt_string("permit")?,
            evidence: fields.objects("evidence", c::BenchEvidence::read)?,
            detail: fields.opt_string("detail")?,
        })
    }
}
