use super::*;
use crate::bodies::command::{read_named, write_named};
use hbs_schema::{Nanos, Source};
bodies!(
    c::ManualRequest,
    c::ManualResult,
    c::MonitorUpdate,
    c::MonitorCredit
);

fn optional<T: Shape>(f: &mut Fields<'_, '_>, key: &'static str) -> Result<Option<T>, WireError> {
    f.opt(key)
        .map(|n| f.open(n, key, f.path_of(key), T::read))
        .transpose()
}
fn bounded(len: usize) -> Result<(), WireError> {
    if len > c::MONITOR_BATCH_MAX {
        Err(bad("monitor batch exceeds limit"))
    } else {
        Ok(())
    }
}
impl Shape for c::ManualLimit {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.string("kind", &self.kind);
        o.object("max", |o| self.max.write(o))?;
        if let Some(v) = &self.min {
            o.object("min", |o| v.write(o))?;
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            kind: f.string("kind")?,
            max: f.object("max", ArgValue::read)?,
            min: optional(f, "min")?,
        })
    }
}
impl c::ManualRequest {
    fn check(&self) -> Result<(), WireError> {
        if self.session == 0 || self.revision == 0 || self.member.is_empty() {
            return Err(bad(
                "manual request has no current session, revision or member",
            ));
        }
        if matches!(&self.at,c::ManualAt::Idle{output_parent} if output_parent.is_empty())
            || matches!(&self.at,c::ManualAt::Halted{run,token} if run.is_empty()||*token==0)
        {
            return Err(bad("missing manual execution position"));
        }
        check_target(&self.target)?;
        // UXR-C4: only a read has values to ask for.
        if self.values.is_some() && self.kind == Known::Known(c::ManualKind::Invoke) {
            return Err(WireError::WrongType { field: "values" });
        }
        bounded(self.args.len())
    }
}
impl Shape for c::ManualRequest {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        self.check()?;
        o.number("session", self.session);
        o.number("revision", self.revision);
        match &self.at {
            c::ManualAt::Idle { output_parent } => o.object("idle", |o| {
                o.string("output_parent", output_parent);
                Ok(())
            })?,
            c::ManualAt::Halted { run, token } => o.object("halted", |o| {
                o.string("run", run);
                o.number("token", token);
                Ok(())
            })?,
        }
        self.target.write(o)?;
        o.string(
            "kind",
            spelling(
                "kind",
                &self.kind,
                c::ManualKind::as_str,
                c::ManualKind::parse,
            )?,
        );
        o.string("member", &self.member);
        write_named(o, "args", &self.args)?;
        if let Some(values) = self.values {
            o.bool("values", values);
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let at = match (f.opt("idle"), f.opt("halted")) {
            (Some(_), None) => f.object("idle", |f| {
                Ok(c::ManualAt::Idle {
                    output_parent: f.string("output_parent")?,
                })
            })?,
            (None, Some(_)) => f.object("halted", |f| {
                Ok(c::ManualAt::Halted {
                    run: f.string("run")?,
                    token: f.u64("token")?,
                })
            })?,
            _ => {
                return Err(bad(
                    "manual request requires exactly one execution position",
                ));
            }
        };
        let target = c::ManualTarget::read(f)?;
        let result = Self {
            session: f.u64("session")?,
            revision: f.u64("revision")?,
            at,
            target,
            kind: known(f, "kind", c::ManualKind::parse)?,
            member: f.string("member")?,
            args: read_named(f, "args")?,
            values: f.opt("values").map(|v| v.bool("values")).transpose()?,
        };
        result.check()?;
        Ok(result)
    }
}
impl c::ManualResult {
    /// UXR-C4: values read are a completed read's. An answer of any other outcome has none.
    fn check(&self) -> Result<(), WireError> {
        if self.readings.is_some() && self.outcome != Known::Known(c::ManualCompletion::Done) {
            return Err(WireError::WrongType { field: "readings" });
        }
        Ok(())
    }
}
impl Shape for c::ManualResult {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        self.check()?;
        o.number("session", self.session);
        o.string("directory", &self.directory);
        o.number("number", self.number);
        o.string(
            "outcome",
            spelling(
                "outcome",
                &self.outcome,
                c::ManualCompletion::as_str,
                c::ManualCompletion::parse,
            )?,
        );
        if let Some(detail) = &self.detail {
            o.object("detail", |o| detail.write(o))?;
        }
        if let Some(readings) = &self.readings {
            o.array("readings", |a| {
                readings.iter().try_for_each(|r| a.object(|o| r.write(o)))
            })?;
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let result = Self {
            session: f.u64("session")?,
            directory: f.string("directory")?,
            number: f.u64("number")?,
            outcome: known(f, "outcome", c::ManualCompletion::parse)?,
            detail: optional(f, "detail")?,
            readings: f
                .opt("readings")
                .map(|_| f.objects("readings", c::MonitorReading::read))
                .transpose()?,
        };
        result.check()?;
        Ok(result)
    }
}
impl Shape for hbs_schema::Detail {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.string("kind", &self.kind);
        if let Some(text) = &self.text {
            o.string("text", text);
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            kind: f.string("kind")?,
            text: f.opt_string("text")?,
        })
    }
}
impl Shape for c::MonitorIssue {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.string(
            "kind",
            spelling(
                "kind",
                &self.kind,
                c::MonitorIssueKind::as_str,
                c::MonitorIssueKind::parse,
            )?,
        );
        for (key, value) in [
            ("role", &self.role),
            ("reading", &self.reading),
            ("stream", &self.stream),
        ] {
            if let Some(v) = value {
                o.string(key, v);
            }
        }
        if let Some(v) = self.sequence {
            o.number("sequence", v);
        }
        if let Some(v) = self.previous {
            o.number("previous", v);
        }
        if let Some(d) = &self.detail {
            o.object("detail", |o| d.write(o))?;
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            kind: known(f, "kind", c::MonitorIssueKind::parse)?,
            role: f.opt_string("role")?,
            reading: f.opt_string("reading")?,
            stream: f.opt_string("stream")?,
            sequence: f.opt("sequence").map(|n| n.u64("sequence")).transpose()?,
            previous: f.opt("previous").map(|n| n.u64("previous")).transpose()?,
            detail: optional(f, "detail")?,
        })
    }
}

impl Shape for c::MonitorReading {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.string("role", &self.role);
        o.string("reading", &self.reading);
        o.string("field", &self.field);
        if let Some(v) = &self.value {
            o.object("value", |o| v.write(o))?;
        }
        o.string(
            "origin",
            spelling("origin", &self.origin, Origin::as_str, Origin::parse)?,
        );
        o.string(
            "source",
            spelling("source", &self.source, Source::as_str, Source::parse)?,
        );
        o.string(
            "clock",
            spelling("clock", &self.clock, ClockName::as_str, ClockName::parse)?,
        );
        if let Some(t) = self.interval {
            o.array("t", |a| {
                write_interval(a, &t);
                Ok(())
            })?;
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            role: f.string("role")?,
            reading: f.string("reading")?,
            field: f.string("field")?,
            value: optional(f, "value")?,
            origin: known(f, "origin", Origin::parse)?,
            source: known(f, "source", Source::parse)?,
            clock: known(f, "clock", ClockName::parse)?,
            interval: f.opt("t").map(|n| read_interval(n, "t")).transpose()?,
        })
    }
}
/// The first member of a batch or a credit (FX-SIMMON): `session` (a bench connection's
/// generation, as before) or `run` (a simulation run's id), never both.
fn write_session(o: &mut Object<'_>, session: &c::MonitorSession) -> Result<(), WireError> {
    match session {
        c::MonitorSession::Bench(number) => o.number("session", number),
        c::MonitorSession::Run(run) if run.is_empty() => {
            return Err(bad("a monitor run has no id"));
        }
        c::MonitorSession::Run(run) => o.string("run", run),
    }
    Ok(())
}
fn read_session(f: &mut Fields<'_, '_>) -> Result<c::MonitorSession, WireError> {
    let session = match (f.opt("session").is_some(), f.opt("run").is_some()) {
        (true, false) => c::MonitorSession::Bench(f.u64("session")?),
        (false, true) => c::MonitorSession::Run(f.string("run")?),
        (false, false) => return Err(WireError::Missing { field: "session" }),
        (true, true) => return Err(bad("a monitor batch names one session")),
    };
    if matches!(&session, c::MonitorSession::Run(run) if run.is_empty()) {
        return Err(bad("a monitor run has no id"));
    }
    Ok(session)
}
impl Shape for c::MonitorUpdate {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        bounded(self.readings.len())?;
        bounded(self.console.len())?;
        write_session(o, &self.session)?;
        o.number("sequence", self.sequence);
        o.number("at_ns", self.at.0);
        o.string(
            "clock",
            spelling("clock", &self.clock, ClockName::as_str, ClockName::parse)?,
        );
        o.array("readings", |a| {
            self.readings
                .iter()
                .try_for_each(|r| a.object(|o| r.write(o)))
        })?;
        if let Some(device) = &self.device {
            o.string("device", device);
        }
        o.strings("console", &self.console);
        if !self.issues.is_empty() {
            bounded(self.issues.len())?;
            o.array("issues", |a| {
                self.issues
                    .iter()
                    .try_for_each(|v| a.object(|o| v.write(o)))
            })?;
        }
        o.number("lost", self.lost);
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        for key in ["readings", "console"] {
            bounded(f.req(key)?.items(key)?.len())?;
        }
        Ok(Self {
            session: read_session(f)?,
            sequence: f.u64("sequence")?,
            at: Nanos(f.u64("at_ns")?),
            clock: known(f, "clock", ClockName::parse)?,
            readings: f.objects("readings", c::MonitorReading::read)?,
            device: f.opt_string("device")?,
            console: f.strings("console")?,
            issues: if let Some(node) = f.opt("issues") {
                bounded(node.items("issues")?.len())?;
                f.objects("issues", c::MonitorIssue::read)?
            } else {
                Vec::new()
            },
            lost: f.u64("lost")?,
        })
    }
}

fn check_target(target: &c::ManualTarget) -> Result<(), WireError> {
    match target {
        c::ManualTarget::Role(r) if r.is_empty() => return Err(bad("missing role")),
        c::ManualTarget::Endpoint {
            device,
            endpoint,
            channel,
            limits,
        } => {
            bounded(limits.len())?;
            if device.is_empty() || endpoint.is_empty() || channel.is_empty() || limits.is_empty() {
                return Err(bad("missing manual endpoint or session limits"));
            }
            json::unique_keys("limits", limits.iter().map(|l| l.kind.as_str()))?;
            for l in limits {
                if l.kind.is_empty()
                    || l.max.unit.as_ref().is_none_or(String::is_empty)
                    || l.max.kind.is_some()
                    || l.min
                        .as_ref()
                        .is_some_and(|v| v.unit != l.max.unit || v.kind.is_some())
                {
                    return Err(bad("manual limit requires quantities of the same unit"));
                }
            }
        }
        _ => {}
    }
    Ok(())
}
impl Shape for c::ManualTarget {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        check_target(self)?;
        match self {
            c::ManualTarget::Role(role) => o.string("role", role),
            c::ManualTarget::Endpoint {
                device,
                endpoint,
                channel,
                limits,
            } => o.object("endpoint", |o| {
                o.string("device", device);
                o.string("endpoint", endpoint);
                o.string("channel", channel);
                o.array("limits", |a| {
                    limits.iter().try_for_each(|v| a.object(|o| v.write(o)))
                })
            })?,
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let target = match (f.opt_string("role")?, f.opt("endpoint")) {
            (Some(role), None) => c::ManualTarget::Role(role),
            (None, Some(_)) => f.object("endpoint", |f| {
                bounded(f.req("limits")?.items("limits")?.len())?;
                Ok(c::ManualTarget::Endpoint {
                    device: f.string("device")?,
                    endpoint: f.string("endpoint")?,
                    channel: f.string("channel")?,
                    limits: f.objects("limits", c::ManualLimit::read)?,
                })
            })?,
            _ => return Err(bad("manual request requires exactly one target")),
        };
        check_target(&target)?;
        Ok(target)
    }
}
bodies!(c::ManualBinding);
impl c::ManualBinding {
    fn check(&self) -> Result<(), WireError> {
        if hbs_schema::Name::new(&self.role).is_none()
            || hbs_schema::TypeId::parse(&self.type_id).is_none()
            || self
                .safe_position
                .as_ref()
                .is_some_and(|s| hbs_schema::Name::new(s).is_none())
            || !matches!(self.target, c::ManualTarget::Endpoint { .. })
        {
            return Err(bad(
                "manual binding requires a role name, versioned type and explicit endpoint",
            ));
        }
        Ok(())
    }
}
impl Shape for c::ManualBinding {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        self.check()?;
        o.string("role", &self.role);
        o.string("type", &self.type_id);
        if let Some(pos) = &self.safe_position {
            o.string("safe_position", pos);
        }
        o.object("target", |o| self.target.write(o))
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let value = Self {
            role: f.string("role")?,
            type_id: f.string("type")?,
            safe_position: f.opt_string("safe_position")?,
            target: f.object("target", c::ManualTarget::read)?,
        };
        value.check()?;
        Ok(value)
    }
}

impl Shape for c::MonitorCredit {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        write_session(o, &self.session)?;
        o.number("sequence", self.sequence);
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            session: read_session(f)?,
            sequence: f.u64("sequence")?,
        })
    }
}
