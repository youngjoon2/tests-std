//! Wire bodies for the stage-four extension of the control protocol.
use super::*;

bodies!(
    c::BenchFiles,
    c::BenchConnection,
    c::BenchApproval,
    c::BenchPermitRequest,
    c::DiscoveryQuery,
    c::DiscoveryResult,
    c::BenchObservation
);

impl Shape for c::BenchFiles {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        if self.profile_chain.is_empty() {
            return Err(bad("profile_chain: empty input list"));
        }
        out.object("bench", |out| self.bench.write(out))?;
        out.array("profile_chain", |items| {
            self.profile_chain
                .iter()
                .try_for_each(|v| items.object(|out| v.write(out)))
        })?;
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let bench = fields.object("bench", c::InputFile::read)?;
        let profile_chain = fields.objects("profile_chain", c::InputFile::read)?;
        if profile_chain.is_empty() {
            return Err(WireError::WrongType {
                field: "profile_chain",
            });
        }
        Ok(Self {
            bench,
            profile_chain,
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
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            approval: fields.object("approval", c::BenchApproval::read)?,
            expires_utc: fields.req("expires_utc")?.i64("expires_utc")?,
        })
    }
}

impl Shape for c::DiscoveryQuery {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("driver", &self.driver);
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            driver: fields.string("driver")?,
        })
    }
}

impl Shape for c::DiscoveryCandidate {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("address", &self.address);
        if let Some(v) = &self.description {
            out.string("description", v);
        }
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            address: fields.string("address")?,
            description: fields.opt_string("description")?,
        })
    }
}

impl Shape for c::DiscoveryResult {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.array("candidates", |items| {
            self.candidates
                .iter()
                .try_for_each(|v| items.object(|out| v.write(out)))
        })?;
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            candidates: fields.objects("candidates", c::DiscoveryCandidate::read)?,
        })
    }
}

impl Shape for c::BenchEvidence {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("label", &self.label);
        if let Some(v) = &self.requested {
            out.string("requested", v);
        }
        if let Some(v) = &self.observed {
            out.string("observed", v);
        }
        out.string("origin", &self.origin);
        if let Some(v) = &self.detail {
            out.string("detail", v);
        }
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            label: fields.string("label")?,
            requested: fields.opt_string("requested")?,
            observed: fields.opt_string("observed")?,
            origin: fields.string("origin")?,
            detail: fields.opt_string("detail")?,
        })
    }
}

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

impl Shape for c::BenchObservation {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.number("session", self.session);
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
        Ok(Self {
            session: fields.u64("session")?,
            closed: fields.bool("closed")?,
            state: known(fields, "state", c::BenchPhase::parse)?,
            fingerprint: fields
                .opt("fingerprint")
                .map(|n| {
                    let s = n.string("fingerprint")?;
                    if is_digest(&s) {
                        Ok(s)
                    } else {
                        Err(WireError::WrongType {
                            field: "fingerprint",
                        })
                    }
                })
                .transpose()?,
            devices: fields.objects("devices", c::BenchDevice::read)?,
            channels: fields.objects("channels", c::BenchChannel::read)?,
            permit: fields.opt_string("permit")?,
            evidence: fields.objects("evidence", c::BenchEvidence::read)?,
            detail: fields.opt_string("detail")?,
        })
    }
}
