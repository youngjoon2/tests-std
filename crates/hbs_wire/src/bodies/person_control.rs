//! FX-ASK2: the bodies of a person line asked over the control channel (`hbs_wire.md`
//! 「FX-ASK2 · 사람의 물음과 답」). Members in the order of that section's table.
use super::*;
use hbs_schema::{ClockName, Nanos};
bodies!(c::PersonAsked, c::PersonAnswer, c::PersonEnded);

impl Shape for c::PersonAsked {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        if self.text.is_empty() {
            return Err(bad("a person line without its text"));
        }
        let (clock, at) = &self.at;
        if self.until < *at {
            return Err(bad("a person line's wait ends before its asking"));
        }
        out.string("run", &self.run);
        out.number("token", self.token);
        out.string(
            "line",
            spelling(
                "line",
                &self.line,
                c::PersonLine::as_str,
                c::PersonLine::parse,
            )?,
        );
        out.object("step", |o| crate::line_write::step_members(o, &self.step))?;
        out.string("text", &self.text);
        out.number("limit_ms", self.limit_ms);
        out.number("at_ns", at.0);
        out.string(
            "clock",
            spelling("clock", clock, ClockName::as_str, ClockName::parse)?,
        );
        out.number("until_ns", self.until.0);
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let run = f.string("run")?;
        let token = f.u64("token")?;
        let line = known(f, "line", c::PersonLine::parse)?;
        let step = f.object("step", crate::line_read::step_members)?;
        let text = f.string("text")?;
        let limit_ms = f.u64("limit_ms")?;
        let at = Nanos(f.u64("at_ns")?);
        let clock = known(f, "clock", ClockName::parse)?;
        let until = Nanos(f.u64("until_ns")?);
        if text.is_empty() {
            return Err(bad("a person line without its text"));
        }
        if until < at {
            return Err(bad("a person line's wait ends before its asking"));
        }
        Ok(Self {
            run,
            token,
            line,
            step,
            text,
            limit_ms,
            at: (clock, at),
            until,
        })
    }
}

impl Shape for c::PersonAnswer {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("run", &self.run);
        out.number("token", self.token);
        out.string(
            "answer",
            spelling(
                "answer",
                &self.answer,
                c::PersonReply::as_str,
                c::PersonReply::parse,
            )?,
        );
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            run: f.string("run")?,
            token: f.u64("token")?,
            answer: known(f, "answer", c::PersonReply::parse)?,
        })
    }
}

impl Shape for c::PersonEnded {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("run", &self.run);
        out.number("token", self.token);
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            run: f.string("run")?,
            token: f.u64("token")?,
        })
    }
}
