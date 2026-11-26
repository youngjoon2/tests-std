use super::*;
use hbs_schema::{ClockName, Nanos, StepRef};
use std::collections::HashSet;
bodies!(
    c::DebugStart,
    c::DebugControl,
    c::DebugChanged,
    c::DebugInspection
);

fn check_steps(values: &[StepRef]) -> Result<(), WireError> {
    if values.len() > c::BREAKPOINTS_MAX {
        return Err(bad("too many resolved breakpoints"));
    }
    let mut seen = HashSet::with_capacity(values.len());
    if values.iter().any(|step| !seen.insert(step)) {
        return Err(bad("duplicate resolved breakpoint"));
    }
    Ok(())
}
fn write_steps(out: &mut Object<'_>, values: &[StepRef]) -> Result<(), WireError> {
    check_steps(values)?;
    out.array("breakpoints", |items| {
        values
            .iter()
            .try_for_each(|step| items.object(|o| crate::line_write::step_members(o, step)))
    })
}
fn read_steps(fields: &mut Fields<'_, '_>) -> Result<Vec<StepRef>, WireError> {
    let node = fields.req("breakpoints")?;
    if node.items("breakpoints")?.len() > c::BREAKPOINTS_MAX {
        return Err(bad("too many resolved breakpoints"));
    }
    let values = fields.each(node, "breakpoints", &mut crate::line_read::step_members)?;
    check_steps(&values)?;
    Ok(values)
}
impl Shape for c::DebugStart {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.object("start", |o| self.start.write(o))?;
        write_steps(out, &self.breakpoints)?;
        out.bool("pause_on_failure", self.pause_on_failure);
        // FX-LIVE: the inspection of each halt, asked for; without it the bytes are as before.
        if let Some(inspect) = self.inspect {
            out.bool("inspect", inspect);
        }
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            start: fields.object("start", c::Start::read)?,
            breakpoints: read_steps(fields)?,
            pause_on_failure: fields.bool("pause_on_failure")?,
            inspect: fields
                .opt("inspect")
                .map(|value| value.bool("inspect"))
                .transpose()?,
        })
    }
}
impl Shape for c::DebugControl {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        self.check()?;
        out.string("run", &self.run);
        out.number("token", self.token);
        out.string(
            "operation",
            spelling(
                "operation",
                &self.operation,
                c::DebugOperation::as_str,
                c::DebugOperation::parse,
            )?,
        );
        if let Some(b) = &self.breakpoints {
            write_steps(out, b)?;
        }
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let run = fields.string("run")?;
        let token = fields.u64("token")?;
        let operation = known(fields, "operation", c::DebugOperation::parse)?;
        let breakpoints = if let Some(node) = fields.opt("breakpoints") {
            if node.items("breakpoints")?.len() > c::BREAKPOINTS_MAX {
                return Err(bad("too many resolved breakpoints"));
            }
            let items = fields.each(node, "breakpoints", &mut crate::line_read::step_members)?;
            check_steps(&items)?;
            Some(items)
        } else {
            None
        };
        let value = Self {
            run,
            token,
            operation,
            breakpoints,
        };
        value.check()?;
        Ok(value)
    }
}
impl c::DebugControl {
    fn check(&self) -> Result<(), WireError> {
        if let Known::Known(op) = self.operation
            && (op == c::DebugOperation::ReplaceBreakpoints) != self.breakpoints.is_some()
        {
            return Err(bad("operation and breakpoint list disagree"));
        }
        Ok(())
    }
}
impl Shape for c::DebugChanged {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("run", &self.run);
        target(out, &self.target)?;
        out.number("token", self.token);
        out.string(
            "state",
            spelling(
                "state",
                &self.state,
                c::DebugState::as_str,
                c::DebugState::parse,
            )?,
        );
        out.array("frames", |items| {
            self.frames
                .iter()
                .try_for_each(|f| items.object(|o| f.write(o)))
        })?;
        if let Some(step) = &self.step {
            out.object("step", |o| crate::line_write::step_members(o, step))?;
        }
        if let Some((clock, at)) = &self.at {
            out.number("at_ns", at.0);
            out.string(
                "clock",
                spelling("clock", clock, ClockName::as_str, ClockName::parse)?,
            );
        }
        if let Some(until) = self.until {
            if self.at.is_none() {
                return Err(bad("missing clock for debug deadline"));
            }
            out.number("until_ns", until.0);
        }
        if let Some(inspection) = &self.inspection {
            check_inspected(&self.state, self.at.is_some(), inspection)?;
            out.object("inspection", |o| inspection.write(o))?;
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let run = f.string("run")?;
        let target = known(f, "target", c::Target::parse)?;
        let token = f.u64("token")?;
        let state = known(f, "state", c::DebugState::parse)?;
        let frames = f.objects("frames", c::Frame::read)?;
        let step = f
            .opt("step")
            .map(|node| {
                f.open(
                    node,
                    "step",
                    f.path_of("step"),
                    crate::line_read::step_members,
                )
            })
            .transpose()?;
        let ns = f
            .opt("at_ns")
            .map(|n| n.u64("at_ns").map(Nanos))
            .transpose()?;
        let clock = f
            .opt("clock")
            .map(|n| known_of(n, "clock", ClockName::parse))
            .transpose()?;
        if clock.is_some() != ns.is_some() {
            return Err(bad("debug clock and instant must occur together"));
        }
        let until = f
            .opt("until_ns")
            .map(|n| n.u64("until_ns").map(Nanos))
            .transpose()?;
        if until.is_some() && clock.is_none() {
            return Err(bad("missing clock for debug deadline"));
        }
        let inspection = f
            .opt("inspection")
            .map(|node| {
                f.open(
                    node,
                    "inspection",
                    f.path_of("inspection"),
                    c::Inspection::read,
                )
            })
            .transpose()?;
        if let Some(inspection) = &inspection {
            check_inspected(&state, clock.is_some(), inspection)?;
        }
        Ok(Self {
            run,
            target,
            token,
            state,
            frames,
            step,
            at: clock.zip(ns),
            until,
            inspection,
        })
    }
}

/// FX-LIVE fix round 1: the halt's inspection again. Whether the token is a halt, and whether that
/// halt had a clock for an observer's interval, is the receiver's to judge from the halt's
/// `run.debug_changed`; the body has no state of its own.
impl Shape for c::DebugInspection {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("run", &self.run);
        out.number("token", self.token);
        out.object("inspection", |o| self.inspection.write(o))
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            run: f.string("run")?,
            token: f.u64("token")?,
            inspection: f.object("inspection", c::Inspection::read)?,
        })
    }
}

/// FX-LIVE: an inspection belongs to a halt (a run that goes on has none: its values could be
/// stale), and the start of an observer's interval is on the observation's clock.
fn check_inspected(
    state: &Known<c::DebugState>,
    clocked: bool,
    inspection: &c::Inspection,
) -> Result<(), WireError> {
    if !matches!(state, Known::Known(state) if state.is_halt()) {
        return Err(bad("an inspection outside a halt"));
    }
    if !clocked && inspection.observers.iter().any(|o| o.from.is_some()) {
        return Err(bad("missing clock for an observer's interval"));
    }
    Ok(())
}

fn check_entries(len: usize) -> Result<(), WireError> {
    if len > c::INSPECTION_ENTRIES_MAX {
        return Err(bad("too many inspection entries"));
    }
    Ok(())
}

impl Shape for c::Inspection {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        for len in [self.held.len(), self.targets.len(), self.observers.len()] {
            check_entries(len)?;
        }
        out.array("held", |items| {
            self.held
                .iter()
                .try_for_each(|entry| items.object(|o| entry.write(o)))
        })?;
        out.number("held_omitted", self.held_omitted);
        out.array("targets", |items| {
            self.targets
                .iter()
                .try_for_each(|entry| items.object(|o| entry.write(o)))
        })?;
        out.number("targets_omitted", self.targets_omitted);
        out.array("observers", |items| {
            self.observers
                .iter()
                .try_for_each(|entry| items.object(|o| entry.write(o)))
        })?;
        out.number("observers_omitted", self.observers_omitted);
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        for key in ["held", "targets", "observers"] {
            check_entries(f.req(key)?.items(key)?.len())?;
        }
        Ok(Self {
            held: f.objects("held", c::HeldEntry::read)?,
            held_omitted: f.u64("held_omitted")?,
            targets: f.objects("targets", c::TargetEntry::read)?,
            targets_omitted: f.u64("targets_omitted")?,
            observers: f.objects("observers", c::ObserverEntry::read)?,
            observers_omitted: f.u64("observers_omitted")?,
        })
    }
}

impl c::HeldEntry {
    /// The members of a known kind are its own: a pair names its pair and release, a release its
    /// release, a handle its stream and name. A manual holding has no line; a test's or a file's
    /// has one.
    fn check(&self) -> Result<(), WireError> {
        let has = [
            self.pair.is_some(),
            self.stream.is_some(),
            self.handle.is_some(),
            self.release.is_some(),
        ];
        let shape = match self.kind {
            Known::Known(c::HeldKind::Pair) => has == [true, false, false, true],
            Known::Known(c::HeldKind::Release) => has == [false, false, false, true],
            Known::Known(c::HeldKind::Handle) => has == [false, true, true, false],
            Known::Unrecognized(_) => true,
        };
        let line = match self.by {
            Known::Known(c::HeldBy::Manual) => self.step.is_none(),
            Known::Known(c::HeldBy::Test | c::HeldBy::File) => self.step.is_some(),
            Known::Unrecognized(_) => true,
        };
        if self.role.is_empty() || !shape || !line {
            return Err(bad("held entry members disagree with its kind"));
        }
        Ok(())
    }
}

impl Shape for c::HeldEntry {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        self.check()?;
        o.string(
            "kind",
            spelling("kind", &self.kind, c::HeldKind::as_str, c::HeldKind::parse)?,
        );
        o.string("role", &self.role);
        for (key, value) in [
            ("pair", &self.pair),
            ("stream", &self.stream),
            ("handle", &self.handle),
            ("release", &self.release),
        ] {
            if let Some(value) = value {
                o.string(key, value);
            }
        }
        o.string(
            "by",
            spelling("by", &self.by, c::HeldBy::as_str, c::HeldBy::parse)?,
        );
        if let Some(step) = &self.step {
            o.object("step", |o| crate::line_write::step_members(o, step))?;
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let value = Self {
            kind: known(f, "kind", c::HeldKind::parse)?,
            role: f.string("role")?,
            pair: f.opt_string("pair")?,
            stream: f.opt_string("stream")?,
            handle: f.opt_string("handle")?,
            release: f.opt_string("release")?,
            by: known(f, "by", c::HeldBy::parse)?,
            step: f
                .opt("step")
                .map(|node| {
                    f.open(
                        node,
                        "step",
                        f.path_of("step"),
                        crate::line_read::step_members,
                    )
                })
                .transpose()?,
        };
        value.check()?;
        Ok(value)
    }
}

impl c::TargetEntry {
    /// A state comes only from a `done` read.
    fn check(&self) -> Result<(), WireError> {
        let done = self.outcome == Some(Known::Known(c::ManualCompletion::Done));
        if self.role.is_empty() || (self.state.is_some() && !done) {
            return Err(bad("a target state without a done read"));
        }
        Ok(())
    }
}

impl Shape for c::TargetEntry {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        self.check()?;
        o.string("role", &self.role);
        if let Some(outcome) = &self.outcome {
            o.string(
                "outcome",
                spelling(
                    "outcome",
                    outcome,
                    c::ManualCompletion::as_str,
                    c::ManualCompletion::parse,
                )?,
            );
        }
        if let Some(state) = &self.state {
            o.object("state", |o| state.write(o))?;
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let value = Self {
            role: f.string("role")?,
            outcome: f
                .opt("outcome")
                .map(|node| known_of(node, "outcome", c::ManualCompletion::parse))
                .transpose()?,
            state: f
                .opt("state")
                .map(|node| f.open(node, "state", f.path_of("state"), c::MonitorReading::read))
                .transpose()?,
        };
        value.check()?;
        Ok(value)
    }
}

impl Shape for c::ObserverEntry {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.string(
            "mode",
            spelling(
                "mode",
                &self.mode,
                c::ObserverMode::as_str,
                c::ObserverMode::parse,
            )?,
        );
        o.string("role", &self.role);
        o.string("reading", &self.reading);
        o.object("step", |o| crate::line_write::step_members(o, &self.step))?;
        if let Some(from) = self.from {
            o.number("from_ns", from.0);
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            mode: known(f, "mode", c::ObserverMode::parse)?,
            role: f.string("role")?,
            reading: f.string("reading")?,
            step: f.object("step", crate::line_read::step_members)?,
            from: f
                .opt("from_ns")
                .map(|node| node.u64("from_ns").map(Nanos))
                .transpose()?,
        })
    }
}
