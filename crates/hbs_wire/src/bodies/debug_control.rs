use super::*;
use hbs_schema::{ClockName, Nanos, StepRef};
use std::collections::HashSet;
bodies!(c::DebugStart, c::DebugControl, c::DebugChanged);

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
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            start: fields.object("start", c::Start::read)?,
            breakpoints: read_steps(fields)?,
            pause_on_failure: fields.bool("pause_on_failure")?,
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
        Ok(Self {
            run,
            target,
            token,
            state,
            frames,
            step,
            at: clock.zip(ns),
            until,
        })
    }
}
