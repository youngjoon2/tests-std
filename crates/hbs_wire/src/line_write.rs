//! Writes one record line (`hbs_record.md` 4): `k`, `n`, the members of the line kind in the
//! order of its table, `source` last, no white space.

use hbs_record::{
    ActionEvent, ActionOutcome, EndStateEvent, Enter, Event, EventBody, FaultEvent, Header, Leave,
    LimitRefusal, LineLimitNote, LineOutcome, LineQuantity, LineValue, ReadEvent, RefusalError,
    Refused, SafeEvent, SafePlanEvent, VerdictEvent, WaitEvent,
};
use hbs_schema::{ClockName, Detail, Name, Quantity, StepRef, UnitTable, Value};

use crate::common::WireError;
use crate::json::{self, Object};
use crate::time::{write_interval, write_span};

pub(crate) fn encode(event: &Event, units: &UnitTable) -> Result<String, WireError> {
    let w = Writer { units };
    json::object(|out| {
        out.string("k", kind(&event.body)?);
        out.number("n", event.n);
        w.body(out, &event.body)?;
        out.string("source", event.source.as_str());
        Ok(())
    })
}

fn unencodable(detail: &str) -> WireError {
    WireError::Unencodable {
        detail: detail.to_owned(),
    }
}

/// A member contract 29c adds that holds something: S2-N12 writes it. Until then the line is
/// refused, so that nothing it holds is dropped from the bytes.
fn not_written_yet(member: &str) -> WireError {
    WireError::Unencodable {
        detail: format!("{member}: a member of contract 29c this version does not write yet"),
    }
}

/// A value contract 29c spells (a value with `as`, a quantity kept as written): S2-N12 writes
/// it. Until then the line is refused, so that the value is neither dropped nor written as
/// another value.
fn value_not_written_yet(value: &str) -> WireError {
    WireError::Unencodable {
        detail: format!("{value}: a value of contract 29c this version does not write yet"),
    }
}

/// The `k` of a line.
fn kind(body: &EventBody) -> Result<&'static str, WireError> {
    Ok(match body {
        EventBody::Header(_) => "header",
        EventBody::Refused(_) => "refused",
        EventBody::Fault(_) => "fault",
        EventBody::SafePlan(_) => "safe_plan",
        EventBody::Enter(_) => "enter",
        EventBody::Leave(_) => "leave",
        EventBody::Action(_) => "action",
        EventBody::Read(_) => "read",
        EventBody::Wait(_) => "wait",
        EventBody::Verdict(_) => "verdict",
        EventBody::Safe(_) => "safe",
        EventBody::EndState(_) => "end_state",
        EventBody::Tail => "tail",
        _ => return Err(unencodable("a line kind this version does not know")),
    })
}

/// `clock` after the time members of a line: present exactly when one of them is.
fn clock(out: &mut Object<'_>, timed: bool, clock: Option<ClockName>) -> Result<(), WireError> {
    match (timed, clock) {
        (true, Some(clock)) => {
            out.string("clock", clock.as_str());
            Ok(())
        }
        (false, None) => Ok(()),
        (true, None) => Err(unencodable("a time member without its clock")),
        (false, Some(_)) => Err(unencodable("a clock without a time member")),
    }
}

/// `<role>.<name>`, the form of `verb` and `reading`.
fn joined(role: &Name, name: &Name) -> String {
    format!("{}.{}", role.as_str(), name.as_str())
}

fn step(out: &mut Object<'_>, step: &StepRef) -> Result<(), WireError> {
    out.object("step", |out| {
        out.string("in", step.input.as_str());
        out.number("line", step.line);
        out.array("path", |items| {
            for segment in &step.path {
                items.string(&segment.as_text());
            }
            Ok(())
        })
    })
}

fn detail(out: &mut Object<'_>, detail: Option<&Detail>) -> Result<(), WireError> {
    let Some(detail) = detail else {
        return Ok(());
    };
    out.object("detail", |out| {
        out.string("kind", &detail.kind);
        match detail.text.as_deref() {
            Some("") => Err(unencodable("detail: an empty text in place of none")),
            Some(text) => {
                out.string("text", text);
                Ok(())
            }
            None => Ok(()),
        }
    })
}

struct Writer<'u> {
    units: &'u UnitTable,
}

impl Writer<'_> {
    fn body(&self, out: &mut Object<'_>, body: &EventBody) -> Result<(), WireError> {
        match body {
            EventBody::Header(header) => self.header(out, header),
            EventBody::Refused(refused) => self.refused(out, refused),
            EventBody::Fault(fault) => self.fault(out, fault),
            EventBody::SafePlan(plan) => self.safe_plan(out, plan),
            EventBody::Enter(enter) => self.enter(out, enter),
            EventBody::Leave(leave) => self.leave(out, leave),
            EventBody::Action(action) => self.action(out, action),
            EventBody::Read(read) => self.read(out, read),
            EventBody::Wait(wait) => self.wait(out, wait),
            EventBody::Verdict(verdict) => self.verdict(out, verdict),
            EventBody::Safe(safe) => self.safe(out, safe),
            EventBody::EndState(end) => self.end_state(out, end),
            EventBody::Tail => Ok(()),
            _ => Err(unencodable("a line kind this version does not know")),
        }
    }

    fn header(&self, out: &mut Object<'_>, header: &Header) -> Result<(), WireError> {
        out.number("record", header.record);
        out.number("protocol", header.protocol);
        out.object("tool", |out| {
            out.string("name", &header.tool.name);
            out.string("version", &header.tool.version);
            Ok(())
        })?;
        out.string("run", &header.run);
        out.string("started_utc", &header.started_utc);
        out.string("target", header.target.as_str());
        out.string("clock", header.clock.as_str());
        out.strings("checked", &header.checked);
        out.object("dut", |out| {
            out.string("name", header.dut.name.as_str());
            out.string("in", header.dut.input.as_str());
            Ok(())
        })?;
        match &header.sim_model {
            Some(model) => out.object("sim_model", |out| {
                out.string("in", model.as_str());
                Ok(())
            })?,
            None => out.null("sim_model"),
        }
        out.string("registry", header.registry.as_str());
        out.string("input_digest", header.input_digest.as_str());
        out.array("inputs", |items| {
            header.inputs.iter().try_for_each(|input| {
                items.object(|out| {
                    out.string("kind", input.kind.as_str());
                    out.string("path", &input.path);
                    out.string("in", input.input.as_str());
                    Ok(())
                })
            })
        })?;
        out.array("roles", |items| {
            header.roles.iter().try_for_each(|role| {
                items.object(|out| {
                    out.string("role", role.role.as_str());
                    out.string("type", &role.type_id.to_string());
                    out.string("source", role.source.as_str());
                    match &role.driver {
                        Some(driver) => out.string("driver", driver),
                        None => out.null("driver"),
                    }
                    Ok(())
                })
            })
        })?;
        out.strings("flags", &header.flags);
        if !header.packs.is_empty() {
            return Err(not_written_yet("packs"));
        }
        if !header.units.is_empty() {
            return Err(not_written_yet("units"));
        }
        if !header.selection.is_empty() {
            return Err(not_written_yet("selection"));
        }
        if !header.images.is_empty() {
            return Err(not_written_yet("images"));
        }
        Ok(())
    }

    fn refused(&self, out: &mut Object<'_>, refused: &Refused) -> Result<(), WireError> {
        if !refused.preflight.is_empty() {
            return Err(not_written_yet("the refusals of preflight"));
        }
        out.string("stage", refused.stage.as_str());
        out.array("diagnostics", |items| {
            refused.diagnostics.iter().try_for_each(|diagnostic| {
                items.object(|out| {
                    out.string("in", diagnostic.input.as_str());
                    out.number("line", diagnostic.position.line);
                    out.number("column", diagnostic.position.column);
                    out.array("range", |items| {
                        items.number(diagnostic.range.start);
                        items.number(diagnostic.range.end);
                        Ok(())
                    })?;
                    out.string("severity", diagnostic.severity.as_str());
                    out.string("layer", diagnostic.layer.as_str());
                    out.string("kind", &diagnostic.kind);
                    if let Some(note) = &diagnostic.exceeded {
                        out.object("exceeded", |out| self.limit_note(out, note))?;
                    }
                    if diagnostic.about.is_some() {
                        return Err(not_written_yet("the data of a refusing diagnostic"));
                    }
                    Ok(())
                })
            })
        })
    }

    fn fault(&self, out: &mut Object<'_>, fault: &FaultEvent) -> Result<(), WireError> {
        out.string("kind", fault.kind.as_str());
        detail(out, fault.detail.as_ref())?;
        if let Some(at) = fault.at {
            out.number("at", at.0);
        }
        clock(out, fault.at.is_some(), fault.clock)
    }

    fn safe_plan(&self, out: &mut Object<'_>, plan: &SafePlanEvent) -> Result<(), WireError> {
        out.string("role", plan.role.as_str());
        out.number("revision", plan.revision);
        out.array("plan", |items| {
            plan.plan.iter().try_for_each(|line| {
                items.object(|out| {
                    out.string("channel", &line.channel);
                    out.string("target", line.target.as_str());
                    out.number("delay_ms", line.delay_ms);
                    out.number("grace_ms", line.grace_ms);
                    Ok(())
                })
            })
        })?;
        out.string("outcome", plan.outcome.as_str());
        detail(out, plan.detail.as_ref())?;
        if plan.nothing.is_some() {
            return Err(not_written_yet(
                "the reason of a safe plan that sends nothing",
            ));
        }
        Ok(())
    }

    fn enter(&self, out: &mut Object<'_>, enter: &Enter) -> Result<(), WireError> {
        step(out, &enter.step)?;
        out.string("scope", enter.scope.as_str());
        match &enter.title {
            Some(title) => out.string("title", title),
            None => return Err(not_written_yet("an enter line without title")),
        }
        out.number("at", enter.at.0);
        out.string("clock", enter.clock.as_str());
        if enter.iter.is_some() {
            return Err(not_written_yet("iter"));
        }
        Ok(())
    }

    fn leave(&self, out: &mut Object<'_>, leave: &Leave) -> Result<(), WireError> {
        step(out, &leave.step)?;
        out.string("scope", leave.scope.as_str());
        out.string("flow", leave.flow.as_str());
        out.number("at", leave.at.0);
        out.string("clock", leave.clock.as_str());
        if leave.reason.is_some() {
            return Err(not_written_yet("reason"));
        }
        Ok(())
    }

    fn action(&self, out: &mut Object<'_>, action: &ActionEvent) -> Result<(), WireError> {
        if action.engine_release {
            return Err(not_written_yet("release"));
        }
        step(out, &action.step)?;
        out.string("verb", &joined(&action.role, &action.verb));
        if !action.args.is_empty() {
            json::unique_keys("args", action.args.iter().map(|(name, _)| name.as_str()))?;
            out.object("args", |out| {
                action.args.iter().try_for_each(|(name, value)| {
                    out.object(name.as_str(), |out| self.line_value(out, value))
                })
            })?;
        }
        if let Some(t) = &action.t {
            out.array("t", |items| {
                write_span(items, t);
                Ok(())
            })?;
        }
        clock(out, action.t.is_some(), action.clock)?;
        out.string("outcome", action.outcome.as_str());
        match &action.outcome {
            ActionOutcome::Issued(_) => {
                self.below_min(out, &action.below_min)?;
                detail(out, action.detail.as_ref())
            }
            ActionOutcome::Refused(refusal) => {
                if action.detail.is_some() {
                    return Err(unencodable(
                        "a refused action holds no detail of the other side",
                    ));
                }
                self.refusal(out, refusal)?;
                self.below_min(out, &action.below_min)?;
                if let RefusalError::EffectRefused { effect } = refusal {
                    out.object("detail", |out| {
                        out.string("kind", effect.as_str());
                        Ok(())
                    })?;
                }
                Ok(())
            }
        }
    }

    /// `error` and, by the error, `refusal` or `precondition`.
    fn refusal(&self, out: &mut Object<'_>, refusal: &RefusalError) -> Result<(), WireError> {
        out.string("error", refusal.as_str());
        match refusal {
            RefusalError::LimitRefused(entries) => {
                if entries.is_empty() {
                    return Err(unencodable("limit_refused without an entry"));
                }
                out.array("refusal", |items| {
                    entries
                        .iter()
                        .try_for_each(|entry| items.object(|out| self.limit_refusal(out, entry)))
                })
            }
            RefusalError::LimitUnbound(notes) => {
                if notes.is_empty() {
                    return Err(unencodable("limit_unbound without an entry"));
                }
                out.array("refusal", |items| {
                    notes.iter().try_for_each(|note| {
                        items.object(|out| {
                            out.string("limit_kind", note.limit_kind.as_str());
                            out.string("from", &note.from);
                            Ok(())
                        })
                    })
                })
            }
            RefusalError::PreconditionUnverified { reading, cause } => {
                out.object("precondition", |out| {
                    out.string("reading", reading.as_str());
                    out.string("cause", cause.as_str());
                    Ok(())
                })
            }
            RefusalError::EffectRefused { .. } => Ok(()),
            _ => Err(unencodable("a refusal this version does not know")),
        }
    }

    fn below_min(&self, out: &mut Object<'_>, notes: &[LineLimitNote]) -> Result<(), WireError> {
        if notes.is_empty() {
            return Ok(());
        }
        out.array("below_min", |items| {
            notes
                .iter()
                .try_for_each(|note| items.object(|out| self.limit_note(out, note)))
        })
    }

    /// One entry of a limit refusal: `rule` first, then the members of that rule only.
    fn limit_refusal(&self, out: &mut Object<'_>, entry: &LimitRefusal) -> Result<(), WireError> {
        out.string("rule", entry.rule().as_str());
        match entry {
            LimitRefusal::AboveMax(note) => self.limit_note(out, note),
            LimitRefusal::Negative {
                limit_kind,
                got,
                from,
            } => {
                out.string("limit_kind", limit_kind.as_str());
                out.object("got", |out| self.line_quantity(out, got))?;
                out.string("from", from);
                Ok(())
            }
            LimitRefusal::Incomparable {
                limit_kind,
                got,
                from,
            } => {
                out.string("limit_kind", limit_kind.as_str());
                out.object("got", |out| self.line_value(out, got))?;
                out.string("from", from);
                Ok(())
            }
        }
    }

    fn limit_note(&self, out: &mut Object<'_>, note: &LineLimitNote) -> Result<(), WireError> {
        out.string("limit", &note.limit);
        out.string("limit_kind", note.limit_kind.as_str());
        out.object("bound", |out| self.line_quantity(out, &note.bound))?;
        out.object("got", |out| self.line_quantity(out, &note.got))?;
        out.string("from", &note.from);
        Ok(())
    }

    /// `value` and `unit` of a quantity. Its unit must be the unit of that symbol in the
    /// table the line is written with: reading the line with that table gives that unit.
    fn quantity(&self, out: &mut Object<'_>, quantity: &Quantity) -> Result<(), WireError> {
        if self.units.lookup(&quantity.unit.symbol) != Some(&quantity.unit) {
            return Err(WireError::Unencodable {
                detail: format!(
                    "the unit {} is not a unit of the record's unit table",
                    quantity.unit.symbol
                ),
            });
        }
        out.string("value", &quantity.value.to_string());
        out.string("unit", &quantity.unit.symbol);
        Ok(())
    }

    /// A quantity of a record line. One whose unit the record's unit table does not hold
    /// (`hbs_record::UnknownUnit`) is S2-N12's to write (`hbs_record.md` 4.5).
    fn line_quantity(
        &self,
        out: &mut Object<'_>,
        quantity: &LineQuantity,
    ) -> Result<(), WireError> {
        match quantity {
            LineQuantity::Known(quantity) => self.quantity(out, quantity),
            LineQuantity::UnknownUnit(_) => Err(value_not_written_yet(
                "a quantity in a unit the record's unit table does not hold",
            )),
        }
    }

    /// A value of a record line, as [`Writer::line_quantity`] for a unit the table does not
    /// hold.
    fn line_value(&self, out: &mut Object<'_>, value: &LineValue) -> Result<(), WireError> {
        match value {
            LineValue::Known(value) => self.value(out, value),
            LineValue::UnknownUnit(_) => Err(value_not_written_yet(
                "a quantity in a unit the record's unit table does not hold",
            )),
        }
    }

    /// `value` (and `unit` for a quantity) of a value: quantities and words only. A value with
    /// `as` (`hbs_record.md` 4.5) is S2-N12's to write.
    fn value(&self, out: &mut Object<'_>, value: &Value) -> Result<(), WireError> {
        match value {
            Value::Quantity(quantity) => self.quantity(out, quantity),
            Value::Word(word) => {
                out.string("value", word.as_str());
                Ok(())
            }
            Value::Int(_) | Value::Bool(_) | Value::Text(_) => Err(unencodable(
                "an Int, Bool or Text value has no record spelling in this version",
            )),
            Value::Bytes(_) | Value::Address(_) | Value::Path(_) | Value::Role(_) => {
                Err(value_not_written_yet("a value with as"))
            }
            _ => Err(unencodable("a kind of value this version does not know")),
        }
    }

    fn read(&self, out: &mut Object<'_>, read: &ReadEvent) -> Result<(), WireError> {
        if !read.args.is_empty() {
            return Err(not_written_yet("args of a read"));
        }
        if let ActionOutcome::Refused(_) = read.outcome {
            return Err(not_written_yet("a refused read"));
        }
        if let Some(at) = &read.step {
            step(out, at)?;
        }
        out.string("reading", &joined(&read.role, &read.reading));
        out.string("cause", read.cause.as_str());
        if let Some(t) = &read.t {
            out.array("t", |items| {
                write_span(items, t);
                Ok(())
            })?;
        }
        clock(out, read.t.is_some(), read.clock)?;
        out.string("outcome", read.outcome.as_str());
        if !read.values.is_empty() {
            if read.outcome != ActionOutcome::Issued(LineOutcome::Done) {
                return Err(unencodable("values of a read that did not end done"));
            }
            json::unique_keys("values", read.values.iter().map(|v| v.field.as_str()))?;
            out.object("values", |out| {
                read.values.iter().try_for_each(|value| {
                    out.object(value.field.as_str(), |out| {
                        self.line_value(out, &value.value)?;
                        out.string("origin", value.origin.as_str());
                        out.array("t", |items| {
                            write_interval(items, &value.t);
                            Ok(())
                        })?;
                        out.string("clock", value.clock.as_str());
                        Ok(())
                    })
                })
            })?;
        }
        detail(out, read.detail.as_ref())
    }

    fn wait(&self, out: &mut Object<'_>, wait: &WaitEvent) -> Result<(), WireError> {
        step(out, &wait.step)?;
        out.array("t", |items| {
            write_span(items, &wait.t);
            Ok(())
        })?;
        out.string("clock", wait.clock.as_str());
        if wait.until_met {
            return Err(not_written_yet("until"));
        }
        match wait.late {
            Some(late) => out.number("late", late),
            None => return Err(not_written_yet("a wait line without late")),
        }
        Ok(())
    }

    fn verdict(&self, out: &mut Object<'_>, verdict: &VerdictEvent) -> Result<(), WireError> {
        if verdict.hold.is_some() {
            return Err(not_written_yet("hold"));
        }
        if verdict.through.is_some() {
            return Err(not_written_yet("through"));
        }
        if !verdict.notes.is_empty() {
            return Err(not_written_yet("notes"));
        }
        step(out, &verdict.step)?;
        out.string("mode", verdict.mode.as_str());
        if let Some(window) = &verdict.window {
            out.array("window", |items| {
                write_span(items, window);
                Ok(())
            })?;
        }
        if let Some(evidence) = &verdict.evidence {
            out.array("evidence", |items| {
                write_interval(items, evidence);
                Ok(())
            })?;
        }
        let timed = verdict.window.is_some() || verdict.evidence.is_some();
        clock(out, timed, verdict.clock)?;
        if let Some(value) = &verdict.value {
            out.object("value", |out| self.line_value(out, value))?;
        }
        if let Some(origin) = verdict.origin {
            out.string("origin", origin.as_str());
        }
        out.number("samples", verdict.samples);
        if let Some(gap) = verdict.gap {
            out.number("gap", gap);
        }
        out.string("verdict", verdict.verdict.kind().as_str());
        if let Some(reason) = verdict.verdict.reason() {
            out.string("reason", reason);
        }
        Ok(())
    }

    fn safe(&self, out: &mut Object<'_>, safe: &SafeEvent) -> Result<(), WireError> {
        out.string("role", safe.role.as_str());
        if let Some(t) = &safe.t {
            out.array("t", |items| {
                write_span(items, t);
                Ok(())
            })?;
        }
        clock(out, safe.t.is_some(), safe.clock)?;
        out.string("outcome", safe.outcome.as_str());
        out.array("channels", |items| {
            safe.channels.iter().try_for_each(|channel| {
                items.object(|out| {
                    out.string("channel", &channel.channel);
                    match channel.commanded {
                        Some(commanded) => out.bool("commanded", commanded),
                        None => out.null("commanded"),
                    }
                    Ok(())
                })
            })
        })?;
        detail(out, safe.detail.as_ref())
    }

    fn end_state(&self, out: &mut Object<'_>, end: &EndStateEvent) -> Result<(), WireError> {
        out.string("role", end.role.as_str());
        out.string("channel", &end.channel);
        out.string("state", end.state.as_str());
        Ok(())
    }
}
