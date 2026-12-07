use super::*;
use hbs_schema::{ClockName, Nanos, Origin, StepRef, Verdict, VerdictKind};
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
        // UXR-C4: the names and the stopping verdict, asked for with the inspection only.
        if let Some(values) = self.values {
            check_values(self.inspect)?;
            out.bool("values", values);
        }
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let value = Self {
            start: fields.object("start", c::Start::read)?,
            breakpoints: read_steps(fields)?,
            pause_on_failure: fields.bool("pause_on_failure")?,
            inspect: fields
                .opt("inspect")
                .map(|value| value.bool("inspect"))
                .transpose()?,
            values: fields
                .opt("values")
                .map(|value| value.bool("values"))
                .transpose()?,
        };
        if value.values.is_some() {
            check_values(value.inspect)?;
        }
        Ok(value)
    }
}

/// UXR-C4: `values` rides only with `"inspect":true`; the names come with a halt's inspection.
fn check_values(inspect: Option<bool>) -> Result<(), WireError> {
    if inspect == Some(true) {
        Ok(())
    } else {
        Err(WireError::WrongType { field: "values" })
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
    // UXR-C4: only a halt at a failure has what stopped it.
    if inspection.stopped_by.is_some() && *state != Known::Known(c::DebugState::AtFailure) {
        return Err(bad("a stopping verdict outside a halt at a failure"));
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
        // UXR-C4: the names and their count together, then what stopped a halt at a failure.
        if let Some((bindings, omitted)) = &self.bindings {
            check_entries(bindings.len())?;
            out.array("bindings", |items| {
                bindings
                    .iter()
                    .try_for_each(|entry| items.object(|o| entry.write(o)))
            })?;
            out.number("bindings_omitted", omitted);
        }
        if let Some(stopped_by) = &self.stopped_by {
            out.object("stopped_by", |o| stopped_by.write(o))?;
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        for key in ["held", "targets", "observers"] {
            check_entries(f.req(key)?.items(key)?.len())?;
        }
        let held = f.objects("held", c::HeldEntry::read)?;
        let held_omitted = f.u64("held_omitted")?;
        let targets = f.objects("targets", c::TargetEntry::read)?;
        let targets_omitted = f.u64("targets_omitted")?;
        let observers = f.objects("observers", c::ObserverEntry::read)?;
        let observers_omitted = f.u64("observers_omitted")?;
        let bindings = match (
            f.opt("bindings").is_some(),
            f.opt("bindings_omitted").is_some(),
        ) {
            (false, false) => None,
            (true, true) => {
                check_entries(f.req("bindings")?.items("bindings")?.len())?;
                Some((
                    f.objects("bindings", c::BindingEntry::read)?,
                    f.u64("bindings_omitted")?,
                ))
            }
            _ => return Err(bad("bindings and their count come together")),
        };
        let stopped_by = f
            .opt("stopped_by")
            .map(|node| {
                f.open(
                    node,
                    "stopped_by",
                    f.path_of("stopped_by"),
                    c::StoppedBy::read,
                )
            })
            .transpose()?;
        Ok(Self {
            held,
            held_omitted,
            targets,
            targets_omitted,
            observers,
            observers_omitted,
            bindings,
            stopped_by,
        })
    }
}

impl c::BindingEntry {
    /// A known state carries only its own members (`hbs_wire.md` "UXR-C4"): a value has a value
    /// and a `let`'s origin (a loop variable none), the inputs exactly with the origin
    /// `computed`; `missing` has its `why`; `empty` and `sensitive` nothing. No state without a
    /// value is written with one.
    fn check(&self) -> Result<(), WireError> {
        let valued = [
            self.value.is_some(),
            self.origin.is_some(),
            self.computed_from.is_some(),
            self.not_known,
        ];
        let shape = match &self.state {
            Known::Known(c::BindingState::Value) => {
                self.value.is_some()
                    && self.why.is_none()
                    && self.computed_from.is_some()
                        == (self.origin == Some(Known::Known(Origin::Computed)))
            }
            Known::Known(c::BindingState::Missing) => self.why.is_some() && valued == [false; 4],
            Known::Known(c::BindingState::Empty | c::BindingState::Sensitive) => {
                self.why.is_none() && valued == [false; 4]
            }
            Known::Unrecognized(_) => true,
        };
        let loop_origin = self.kind == Known::Known(c::BindingKind::Loop) && self.origin.is_some();
        if self.name.is_empty() || !shape || loop_origin {
            return Err(bad("binding members disagree with its kind or state"));
        }
        Ok(())
    }
}

impl Shape for c::BindingEntry {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        self.check()?;
        o.string(
            "kind",
            spelling(
                "kind",
                &self.kind,
                c::BindingKind::as_str,
                c::BindingKind::parse,
            )?,
        );
        o.string("name", &self.name);
        o.object("step", |o| crate::line_write::step_members(o, &self.step))?;
        o.string(
            "state",
            spelling(
                "state",
                &self.state,
                c::BindingState::as_str,
                c::BindingState::parse,
            )?,
        );
        if let Some(value) = &self.value {
            o.object("value", |o| value.write(o))?;
        }
        if let Some(origin) = &self.origin {
            o.string(
                "origin",
                spelling("origin", origin, Origin::as_str, Origin::parse)?,
            );
        }
        crate::line_write::computed_inputs(o, "computed_from", self.computed_from.as_deref())?;
        if self.not_known {
            o.bool("not_known", true);
        }
        if let Some(why) = &self.why {
            o.string(
                "why",
                spelling("why", why, c::MissingWhy::as_str, c::MissingWhy::parse)?,
            );
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let value = Self {
            kind: known(f, "kind", c::BindingKind::parse)?,
            name: f.string("name")?,
            step: f.object("step", crate::line_read::step_members)?,
            state: known(f, "state", c::BindingState::parse)?,
            value: f
                .opt("value")
                .map(|node| f.open(node, "value", f.path_of("value"), ArgValue::read))
                .transpose()?,
            origin: f
                .opt("origin")
                .map(|node| known_of(node, "origin", Origin::parse))
                .transpose()?,
            computed_from: crate::line_read::computed_inputs(f, "computed_from")?,
            // Written only when true: `false` is no spelling of it.
            not_known: match f.opt("not_known") {
                Some(node) if node.bool("not_known")? => true,
                Some(_) => return Err(WireError::WrongType { field: "not_known" }),
                None => false,
            },
            why: f
                .opt("why")
                .map(|node| known_of(node, "why", c::MissingWhy::parse))
                .transpose()?,
        };
        value.check()?;
        Ok(value)
    }
}

impl Shape for c::StoppedBy {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        check_entries(self.verdicts.len())?;
        o.string(
            "cause",
            spelling(
                "cause",
                &self.cause,
                c::StopCause::as_str,
                c::StopCause::parse,
            )?,
        );
        if let Some(step) = &self.step {
            o.object("step", |o| crate::line_write::step_members(o, step))?;
        }
        o.array("verdicts", |items| {
            self.verdicts
                .iter()
                .try_for_each(|verdict| items.object(|o| verdict.write(o)))
        })?;
        o.number("verdicts_omitted", self.verdicts_omitted);
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let cause = known(f, "cause", c::StopCause::parse)?;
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
        check_entries(f.req("verdicts")?.items("verdicts")?.len())?;
        Ok(Self {
            cause,
            step,
            verdicts: f.objects("verdicts", c::StoppedVerdict::read)?,
            verdicts_omitted: f.u64("verdicts_omitted")?,
        })
    }
}

impl c::StoppedVerdict {
    /// A known verdict word carries the reason its word carries (`Verdict::from_parts`), and an
    /// interval of evidence its clock.
    fn check(&self) -> Result<(), WireError> {
        let reason = match &self.verdict {
            Known::Known(kind) => Verdict::from_parts(*kind, self.reason.as_deref()).is_some(),
            Known::Unrecognized(_) => true,
        };
        if !reason || (self.evidence.is_some() && self.clock.is_none()) {
            return Err(bad("a stopping verdict's members disagree"));
        }
        Ok(())
    }
}

impl Shape for c::StoppedVerdict {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        self.check()?;
        o.object("step", |o| crate::line_write::step_members(o, &self.step))?;
        o.string(
            "mode",
            spelling(
                "mode",
                &self.mode,
                c::ObserverMode::as_str,
                c::ObserverMode::parse,
            )?,
        );
        o.string(
            "verdict",
            spelling(
                "verdict",
                &self.verdict,
                VerdictKind::as_str,
                VerdictKind::parse,
            )?,
        );
        if let Some(reason) = &self.reason {
            o.string("reason", reason);
        }
        if let Some(value) = &self.value {
            o.object("value", |o| value.write(o))?;
        }
        if let Some(origin) = &self.origin {
            o.string(
                "origin",
                spelling("origin", origin, Origin::as_str, Origin::parse)?,
            );
        }
        if let Some(evidence) = &self.evidence {
            o.array("evidence", |items| {
                write_interval(items, evidence);
                Ok(())
            })?;
        }
        if let Some(clock) = &self.clock {
            o.string(
                "clock",
                spelling("clock", clock, ClockName::as_str, ClockName::parse)?,
            );
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let value = Self {
            step: f.object("step", crate::line_read::step_members)?,
            mode: known(f, "mode", c::ObserverMode::parse)?,
            verdict: known(f, "verdict", VerdictKind::parse)?,
            reason: f.opt_string("reason")?,
            value: f
                .opt("value")
                .map(|node| f.open(node, "value", f.path_of("value"), ArgValue::read))
                .transpose()?,
            origin: f
                .opt("origin")
                .map(|node| known_of(node, "origin", Origin::parse))
                .transpose()?,
            evidence: f
                .opt("evidence")
                .map(|node| read_interval(node, "evidence"))
                .transpose()?,
            clock: f
                .opt("clock")
                .map(|node| known_of(node, "clock", ClockName::parse))
                .transpose()?,
        };
        value.check()?;
        Ok(value)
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
