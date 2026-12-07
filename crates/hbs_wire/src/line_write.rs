//! Writes one record line (`hbs_record.md` 4, 18): `k`, `n`, the members of the line kind in
//! the order of its table, `source` last, no white space.

use hbs_record::version5::ComputedInput;
use hbs_record::version6::{OverrunCause, SlotEvent};
use hbs_record::{
    ActionEvent, ActionOutcome, EndStateEvent, Enter, Event, EventBody, FaultEvent, Header,
    IdentityNote, Leave, LetEvent, LetSource, LimitRefusal, LineLimitNote, LineOutcome,
    LineQuantity, LineThrough, LineValue, MarkEvent, PackItem, PackUnit, ReadEvent, RefusalError,
    Refused, RefusedAbout, RefusedDiagnostic, ResourceEvent, ResourceOp, SafeEvent, SafeNothing,
    SafePlanEvent, ScopeKind, StreamEvent, StreamItemLine, SubscribeEvent, UnknownUnit,
    VerdictEvent, WaitEvent,
};
use hbs_schema::{ClockName, Detail, Name, Quantity, StepRef, Unit, UnitTable, Value};
use hbs_text::{ByteRange, Position};

use crate::common::WireError;
use crate::device::ValueKind;
use crate::json::{self, Object};
use crate::time::{write_interval, write_span};
use crate::value;

mod stage_three;
mod started_by;
pub(crate) use started_by::started_by;

pub(crate) fn encode(event: &Event, units: &UnitTable) -> Result<String, WireError> {
    let w = Writer {
        units,
        source: event.source,
    };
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

/// A member that its line's outcome, scope or flow leaves out (`hbs_record.md` 4.2, 18.1):
/// written, it would be read back as a line that is no line.
fn excluded(member: &str, because: &str) -> WireError {
    WireError::Unencodable {
        detail: format!("{member}: only {because}"),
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
        EventBody::Subscribe(_) => "subscribe",
        EventBody::Mark(_) => "mark",
        EventBody::Stream(_) => "event",
        EventBody::Let(_) => "let",
        EventBody::Resource(_) => "resource",
        EventBody::Arm(_) => "arm",
        EventBody::Pause(_) => "pause",
        EventBody::Ladder(_) => "ladder",
        EventBody::Connection(_) => "connection",
        EventBody::ControlLost(_) => "control_lost",
        EventBody::JournalFailure(_) => "journal_failure",
        EventBody::NodeError(_) => "node_error",
        EventBody::Manual(_) => "manual",
        EventBody::CommandValue(_) => "command_value",
        EventBody::Stop(_) => "stop",
        EventBody::NotRun(_) => "not_run",
        EventBody::RunEnd(_) => "run_end",
        EventBody::Ask(_) => "ask",
        EventBody::Operator(_) => "operator",
        EventBody::SuiteStop(_) => "suite_stop",
        EventBody::Slot(_) => "slot",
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
    out.object("step", |out| step_members(out, step))
}

pub(crate) fn step_members(out: &mut Object<'_>, step: &StepRef) -> Result<(), WireError> {
    out.string("in", step.input.as_str());
    out.number("line", step.line);
    out.array("path", |items| {
        for segment in &step.path {
            items.string(&segment.as_text());
        }
        Ok(())
    })
}

fn span(
    out: &mut Object<'_>,
    key: &str,
    t: Option<&hbs_schema::TimeSpan>,
) -> Result<(), WireError> {
    match t {
        Some(t) => out.array(key, |items| {
            write_span(items, t);
            Ok(())
        }),
        None => Ok(()),
    }
}

fn detail(out: &mut Object<'_>, detail: Option<&Detail>) -> Result<(), WireError> {
    let Some(detail) = detail else {
        return Ok(());
    };
    stage_three::detail_at(out, "detail", detail)
}

/// `line`, `column` and `range` of a place in a file.
fn place(out: &mut Object<'_>, position: &Position, range: &ByteRange) -> Result<(), WireError> {
    out.number("line", position.line);
    out.number("column", position.column);
    out.array("range", |items| {
        items.number(range.start);
        items.number(range.end);
        Ok(())
    })
}

/// The inputs of a computed value (record version 5, ADR 0059) as the member `key`: an array of
/// `{arg, origin, weak?}` in the order held, `[]` when it is empty; `weak` (`not_known`) only on
/// an entry whose value is a declared "not known" word (judgment J132 4). Nothing when the line
/// holds none.
pub(crate) fn computed_inputs(
    out: &mut Object<'_>,
    key: &str,
    inputs: Option<&[ComputedInput]>,
) -> Result<(), WireError> {
    let Some(inputs) = inputs else {
        return Ok(());
    };
    out.array(key, |items| {
        inputs.iter().try_for_each(|input| {
            items.object(|out| {
                out.string("arg", input.arg.as_str());
                out.string("origin", input.origin.as_str());
                if input.not_known {
                    out.string("weak", NOT_KNOWN);
                }
                Ok(())
            })
        })
    })
}

/// A list of names written as an array of strings.
fn names(out: &mut Object<'_>, key: &str, names: &[Name]) {
    let texts: Vec<String> = names.iter().map(|name| name.as_str().to_owned()).collect();
    out.strings(key, &texts);
}

/// The members of one pack unit declaration: the header's `units` and the simulator's units
/// input (`hbs_wire.md` 19.2).
pub(crate) fn unit_decl(out: &mut Object<'_>, declared: &PackUnit) -> Result<(), WireError> {
    out.string("pack", declared.pack.as_str());
    out.string("symbol", &declared.unit.symbol);
    out.string("dimension", &declared.unit.dimension);
    out.string("factor", &declared.unit.factor.to_string());
    Ok(())
}

/// A `slot` line (record version 6, `hbs_wire.md` "SLOT-C"): `held_to` and `overrun` never
/// together, and an overrun names its line exactly when the lines or the next slot's preparation
/// were late; written otherwise, it would be read back as no line.
fn slot_line(out: &mut Object<'_>, slot: &SlotEvent) -> Result<(), WireError> {
    if slot.held_to.is_some() && slot.overrun.is_some() {
        return Err(excluded("held_to", "with a slot that kept its time"));
    }
    step(out, &slot.step)?;
    out.number("length", slot.length);
    out.string("anchor", slot.anchor.as_str());
    span(out, "nominal", Some(&slot.nominal))?;
    out.number("lines_done", slot.lines_done.0);
    if let Some(held_to) = slot.held_to {
        out.number("held_to", held_to.0);
    }
    if let Some(overrun) = &slot.overrun {
        let named = matches!(overrun.cause, OverrunCause::Lines | OverrunCause::Prepare);
        if named != overrun.step.is_some() {
            return Err(excluded(
                "overrun.step",
                "when the lines or the next slot's preparation were late",
            ));
        }
        out.object("overrun", |out| {
            out.number("by", overrun.by);
            out.string("cause", overrun.cause.as_str());
            match &overrun.step {
                Some(line) => step(out, line),
                None => Ok(()),
            }
        })?;
    }
    out.string("clock", slot.clock.as_str());
    Ok(())
}

struct Writer<'u> {
    source: hbs_schema::Source,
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
            EventBody::Subscribe(subscribe) => self.subscribe(out, subscribe),
            EventBody::Mark(mark) => self.mark(out, mark),
            EventBody::Stream(stream) => self.stream(out, stream),
            EventBody::Manual(e) => self.manual(out, e),
            EventBody::CommandValue(event) => {
                step(out, &event.step)?;
                out.string("command", &event.command);
                out.string("label", &event.label);
                out.object("value", |out| self.line_value(out, &event.value))?;
                if let Some(origin) = event.origin {
                    out.string("origin", origin.as_str());
                }
                computed_inputs(out, "from", event.from.as_deref())?;
                out.number("at", event.at.0);
                out.string("clock", event.clock.as_str());
                Ok(())
            }
            EventBody::Let(binding) => self.binding(out, binding),
            EventBody::Resource(resource) => self.resource(out, resource),
            EventBody::Slot(slot) => slot_line(out, slot),
            _ => stage_three::body(self, out, body),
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
        // `path_kinds` is empty or holds one entry per input (`Header::path_kinds`): another
        // length would put a kind on the wrong input, so it is not written.
        if !header.path_kinds.is_empty() && header.path_kinds.len() != header.inputs.len() {
            return Err(WireError::Unencodable {
                detail: format!(
                    "the header says the path kind of {} inputs and has {} inputs",
                    header.path_kinds.len(),
                    header.inputs.len()
                ),
            });
        }
        out.array("inputs", |items| {
            header
                .inputs
                .iter()
                .enumerate()
                .try_for_each(|(index, input)| {
                    items.object(|out| {
                        out.string("kind", input.kind.as_str());
                        out.string("path", &input.path);
                        out.string("in", input.input.as_str());
                        if let Some(kind) = header.path_kind(index) {
                            out.string("path_kind", kind.as_str());
                        }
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
                    stage_three::verification(out, &role.verification)
                })
            })
        })?;
        out.strings("flags", &header.flags);
        if !header.packs.is_empty() {
            out.array("packs", |items| {
                header.packs.iter().try_for_each(|item| {
                    items.object(|out| {
                        match item {
                            PackItem::Pack(pack) => {
                                out.string("id", pack.id.as_str());
                                out.string("version", &pack.version);
                                out.string("digest", pack.digest.as_str());
                                out.string("state", &pack.state);
                            }
                            PackItem::NotRead { place } => {
                                out.string("place", place.as_str());
                                out.string("state", NOT_READ);
                            }
                        }
                        Ok(())
                    })
                })
            })?;
        }
        if !header.units.is_empty() {
            out.array("units", |items| {
                header
                    .units
                    .iter()
                    .try_for_each(|declared| items.object(|out| unit_decl(out, declared)))
            })?;
        }
        if !header.selection.is_empty() {
            out.object("selection", |out| {
                out.strings("tests", &header.selection.tests);
                names(out, "tags", &header.selection.tags);
                Ok(())
            })?;
        }
        if !header.images.is_empty() {
            out.array("images", |items| {
                header.images.iter().try_for_each(|image| {
                    items.object(|out| {
                        out.string("name", image.name.as_str());
                        out.string("in", image.input.as_str());
                        Ok(())
                    })
                })
            })?;
        }
        if let Some(arming) = &header.arming {
            out.object("arming", |out| stage_three::arming(out, arming))?;
        }
        if let Some(bench) = &header.bench {
            out.object("bench", |out| stage_three::bench(out, bench))?;
        }
        // Last of the header, before the line's `source` (contract 59, 8).
        if let Some(by) = &header.started_by {
            started_by(out, "started_by", &started_by::known_of(by))?;
        }
        // A suite run's suite (record version 5, ADR 0058), after `started_by`: its stop words
        // are written `[]` when it has none.
        if let Some(suite) = &header.suite {
            out.object("suite", |out| {
                out.string("name", suite.name.as_str());
                out.string("in", suite.input.as_str());
                let words: Vec<String> = suite
                    .stop_on
                    .iter()
                    .map(|word| word.as_str().to_owned())
                    .collect();
                out.strings("stop_on", &words);
                Ok(())
            })?;
        }
        Ok(())
    }

    fn refused(&self, out: &mut Object<'_>, refused: &Refused) -> Result<(), WireError> {
        out.string("stage", refused.stage.as_str());
        out.array("diagnostics", |items| {
            refused
                .diagnostics
                .iter()
                .try_for_each(|diagnostic| items.object(|out| self.diagnostic(out, diagnostic)))
        })?;
        match (&refused.session, refused.stage) {
            (Some(reason), hbs_record::RefusalStage::BenchSession)
                if refused.diagnostics.is_empty() && refused.preflight.is_empty() =>
            {
                out.object("reason", |out| {
                    out.string("kind", reason.kind.as_str());
                    out.string("detail", &reason.detail);
                    Ok(())
                })?;
            }
            (None, hbs_record::RefusalStage::BenchSession) | (Some(_), _) => {
                return Err(WireError::WrongType { field: "reason" });
            }
            (None, _) => {}
        }
        if !refused.preflight.is_empty() {
            out.array("refusals", |items| {
                refused.preflight.iter().try_for_each(|refusal| {
                    items.object(|out| {
                        out.string("kind", &refusal.kind);
                        out.string("subject", &refusal.subject);
                        if let Some(at) = &refusal.place {
                            out.string("in", at.input.as_str());
                            place(out, &at.position, &at.range)?;
                        }
                        Ok(())
                    })
                })
            })?;
        }
        Ok(())
    }

    fn diagnostic(
        &self,
        out: &mut Object<'_>,
        diagnostic: &RefusedDiagnostic,
    ) -> Result<(), WireError> {
        out.string("in", diagnostic.input.as_str());
        place(out, &diagnostic.position, &diagnostic.range)?;
        out.string("severity", diagnostic.severity.as_str());
        out.string("layer", diagnostic.layer.as_str());
        out.string("kind", &diagnostic.kind);
        if let Some(note) = &diagnostic.exceeded {
            out.object("exceeded", |out| self.limit_note(out, note))?;
        }
        match &diagnostic.about {
            Some(RefusedAbout::Profile(profile)) => out.string("profile", profile.as_str()),
            Some(RefusedAbout::SafeOrder { profile, name }) => {
                out.string("profile", profile.as_str());
                out.string("safe_order", name.as_str());
            }
            Some(RefusedAbout::File(input)) => out.string("file", input.as_str()),
            None => {}
        }
        Ok(())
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
        if let Some(nothing) = &plan.nothing {
            if !plan.plan.is_empty() {
                return Err(excluded("nothing", "with a plan without entries"));
            }
            out.object("nothing", |out| {
                out.string("reason", nothing.as_str());
                if let SafeNothing::Position(position) = nothing {
                    out.string("position", position.as_str());
                }
                Ok(())
            })?;
        }
        Ok(())
    }

    fn enter(&self, out: &mut Object<'_>, enter: &Enter) -> Result<(), WireError> {
        step(out, &enter.step)?;
        out.string("scope", enter.scope.as_str());
        if let Some(title) = &enter.title {
            out.string("title", title);
        }
        out.number("at", enter.at.0);
        out.string("clock", enter.clock.as_str());
        if let Some(iter) = &enter.iter {
            if enter.scope != ScopeKind::Iteration {
                return Err(excluded("iter", "with the scope iteration"));
            }
            out.object("iter", |out| {
                out.number("index", iter.index);
                if let Some(count) = iter.count {
                    out.number("count", count);
                }
                self.named_values(out, "vars", &iter.vars)
            })?;
        }
        Ok(())
    }

    fn leave(&self, out: &mut Object<'_>, leave: &Leave) -> Result<(), WireError> {
        step(out, &leave.step)?;
        out.string("scope", leave.scope.as_str());
        out.string("flow", leave.flow.as_str());
        out.number("at", leave.at.0);
        out.string("clock", leave.clock.as_str());
        if let Some(reason) = leave.reason {
            if leave.flow != hbs_record::Flow::Skipped {
                return Err(excluded("reason", "with the flow skipped"));
            }
            out.string("reason", reason.as_str());
        }
        Ok(())
    }

    /// An object whose members are names chosen by the line (`args`, `vars`), each a value.
    fn named_values(
        &self,
        out: &mut Object<'_>,
        key: &str,
        values: &[(Name, LineValue)],
    ) -> Result<(), WireError> {
        json::unique_keys(key, values.iter().map(|(name, _)| name.as_str()))?;
        out.object(key, |out| {
            values.iter().try_for_each(|(name, value)| {
                out.object(name.as_str(), |out| self.line_value(out, value))
            })
        })
    }

    fn manual(&self, out: &mut Object<'_>, e: &hbs_record::ManualEvent) -> Result<(), WireError> {
        use hbs_record::{ManualMember, ManualOutcome};
        if e.session == 0 || e.revision == 0 || e.halted_token == Some(0) {
            return Err(unencodable("manual position must be current"));
        }
        out.number("session", e.session);
        out.number("revision", e.revision);
        if let Some(token) = e.halted_token {
            out.number("halted_token", token);
        }
        out.string("role", e.role.as_str());
        match &e.member {
            ManualMember::Read(n) if e.effect == hbs_schema::EffectClass::Observe => {
                out.string("reading", n.as_str())
            }
            ManualMember::Read(_) => return Err(unencodable("reading requires observe effect")),
            ManualMember::Verb(n) => out.string("verb", n.as_str()),
        }
        if !e.args.is_empty() {
            self.named_values(out, "args", &e.args)?;
        }
        out.string("effect", e.effect.as_str());
        out.number("at", e.at.0);
        out.string("clock", e.clock.as_str());
        match &e.outcome {
            ManualOutcome::Requested => out.string("outcome", "requested"),
            ManualOutcome::Issued {
                outcome,
                detail: why,
            } => {
                out.string("outcome", outcome.as_str());
                detail(out, why.as_ref())?;
            }
            ManualOutcome::Refused(r) => {
                out.string("outcome", "refused");
                self.refusal(out, r)?;
                self.effect_detail(out, r)?;
            }
        }
        self.below_min(out, &e.below_min)
    }
    fn action(&self, out: &mut Object<'_>, action: &ActionEvent) -> Result<(), WireError> {
        step(out, &action.step)?;
        out.string("verb", &joined(&action.role, &action.verb));
        if !action.args.is_empty() {
            self.named_values(out, "args", &action.args)?;
        }
        span(out, "t", action.t.as_ref())?;
        clock(out, action.t.is_some(), action.clock)?;
        out.string("outcome", action.outcome.as_str());
        match &action.outcome {
            ActionOutcome::Issued(_) => {
                self.below_min(out, &action.below_min)?;
                detail(out, action.detail.as_ref())?;
            }
            ActionOutcome::Refused(refusal) => {
                if action.detail.is_some() {
                    return Err(unencodable(
                        "a refused action holds no detail of the other side",
                    ));
                }
                self.refusal(out, refusal)?;
                self.below_min(out, &action.below_min)?;
                self.effect_detail(out, refusal)?;
            }
        }
        if action.engine_release {
            out.string("release", ENGINE);
        }
        Ok(())
    }

    /// The `detail` of an `effect_refused` refusal: the effect class (`hbs_record.md` 4.6).
    fn effect_detail(&self, out: &mut Object<'_>, refusal: &RefusalError) -> Result<(), WireError> {
        if let RefusalError::EffectRefused { effect } = refusal {
            out.object("detail", |out| {
                out.string("kind", effect.as_str());
                Ok(())
            })?;
        }
        Ok(())
    }

    /// `error` and, by the error, the member it carries: `refusal` (also of `arg_unfit`),
    /// `precondition`, `group`, `region`, `image` or `identity` (`hbs_record.md` 4.2, 18.1).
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
            RefusalError::GroupNotOffered { group } => {
                out.string("group", group.as_str());
                Ok(())
            }
            RefusalError::OutsideRegion(notes) => {
                if notes.is_empty() {
                    return Err(unencodable("outside_region without an entry"));
                }
                out.array("region", |items| {
                    notes.iter().try_for_each(|note| {
                        items.object(|out| {
                            out.string("from", &note.from);
                            out.object("first", |out| {
                                self.value(out, &Value::Address(note.range.first))
                            })?;
                            out.object("last", |out| {
                                self.value(out, &Value::Address(note.range.last))
                            })
                        })
                    })
                })
            }
            RefusalError::SpanUnavailable { from, got, cause } => out.object("span", |out| {
                out.string("from", from);
                out.object("got", |out| self.line_value(out, got))?;
                out.string("cause", cause.as_str());
                Ok(())
            }),
            RefusalError::ImageUnavailable { from, image, cause } => out.object("image", |out| {
                out.string("from", from);
                if let Some(image) = image {
                    out.string("name", image.as_str());
                }
                out.string("cause", cause.as_str());
                Ok(())
            }),
            RefusalError::IdentityMismatch(note) => {
                out.object("identity", |out| self.identity_note(out, note))
            }
            RefusalError::IdentityUnverified { check, cause } => out.object("identity", |out| {
                out.number("check", check);
                out.string("cause", cause.as_str());
                Ok(())
            }),
            RefusalError::ArgUnfit(entries) => {
                if entries.is_empty() {
                    return Err(unencodable("arg_unfit without an entry"));
                }
                out.array("refusal", |items| {
                    entries.iter().try_for_each(|entry| {
                        items.object(|out| {
                            out.string("from", &entry.from);
                            out.object("got", |out| self.line_value(out, &entry.got))
                        })
                    })
                })
            }
            _ => Err(unencodable("a refusal this version does not know")),
        }
    }

    fn identity_note(&self, out: &mut Object<'_>, note: &IdentityNote) -> Result<(), WireError> {
        out.number("check", note.check);
        out.string("field", note.field.as_str());
        out.array("expected", |items| {
            note.expected
                .iter()
                .try_for_each(|value| items.object(|out| self.line_value(out, value)))
        })?;
        out.object("got", |out| self.line_value(out, &note.got))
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
            LimitRefusal::AboveMax(note) | LimitRefusal::BelowRatingMin(note) => {
                self.limit_note(out, note)
            }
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

    /// A unit of a quantity or of a unit value must be the unit of its symbol in the table the
    /// line is written with: reading the line with that table gives that unit.
    fn table_unit(&self, unit: &Unit) -> Result<(), WireError> {
        if self.units.lookup(&unit.symbol) != Some(unit) {
            return Err(WireError::Unencodable {
                detail: format!(
                    "the unit {} is not a unit of the record's unit table",
                    unit.symbol
                ),
            });
        }
        Ok(())
    }

    /// `value` and `unit` of a quantity in a unit of the table.
    fn quantity(&self, out: &mut Object<'_>, quantity: &Quantity) -> Result<(), WireError> {
        self.table_unit(&quantity.unit)?;
        out.string("value", &quantity.value.to_string());
        out.string("unit", &quantity.unit.symbol);
        Ok(())
    }

    /// A quantity kept as written (`hbs_record.md` 4.5): its number and its symbol as they
    /// are. One that would not be read back as itself is not written: an empty symbol (the
    /// reader refuses it) and a symbol the table holds (the reader gives the table's unit).
    fn unknown_unit(&self, out: &mut Object<'_>, kept: &UnknownUnit) -> Result<(), WireError> {
        if kept.symbol.is_empty() {
            return Err(unencodable(
                "a quantity kept as written with an empty unit symbol",
            ));
        }
        if self.units.lookup(&kept.symbol).is_some() {
            return Err(WireError::Unencodable {
                detail: format!(
                    "a quantity kept as written in the unit {}, which the record's unit table holds",
                    kept.symbol
                ),
            });
        }
        out.string("value", &kept.value.to_string());
        out.string("unit", &kept.symbol);
        Ok(())
    }

    /// A quantity of a record line: in a unit of the table, or kept as written.
    fn line_quantity(
        &self,
        out: &mut Object<'_>,
        quantity: &LineQuantity,
    ) -> Result<(), WireError> {
        match quantity {
            LineQuantity::Known(quantity) => self.quantity(out, quantity),
            LineQuantity::UnknownUnit(kept) => self.unknown_unit(out, kept),
        }
    }

    /// A value of a record line: one this version reads, a quantity kept as written, or a unit
    /// value kept as written.
    fn line_value(&self, out: &mut Object<'_>, value: &LineValue) -> Result<(), WireError> {
        match value {
            LineValue::Known(value) => self.value(out, value),
            LineValue::UnknownUnit(kept) => self.unknown_unit(out, kept),
            LineValue::UnknownUnitValue { symbol } => self.unknown_unit_value(out, symbol),
        }
    }

    /// A unit value kept as written (`hbs_record.md` 4.5): its symbol as `value`, `as` `unit`.
    /// One that would not be read back as itself is not written, as for a quantity kept as
    /// written: an empty symbol (the reader refuses it) and a symbol the table holds (the reader
    /// gives the table's unit).
    fn unknown_unit_value(&self, out: &mut Object<'_>, symbol: &str) -> Result<(), WireError> {
        if symbol.is_empty() {
            return Err(unencodable(
                "a unit value kept as written with an empty symbol",
            ));
        }
        if self.units.lookup(symbol).is_some() {
            return Err(WireError::Unencodable {
                detail: format!(
                    "a unit value kept as written in the unit {symbol}, which the record's unit table holds"
                ),
            });
        }
        out.string("value", symbol);
        out.string("as", ValueKind::Unit.as_str());
        Ok(())
    }

    /// `value`, `unit` and `as` of a value (`hbs_record.md` 4.5, `hbs_wire.md` 4.1).
    fn value(&self, out: &mut Object<'_>, value: &Value) -> Result<(), WireError> {
        match value {
            Value::Quantity(quantity) => return self.quantity(out, quantity),
            Value::Unit(unit) => self.table_unit(unit)?,
            _ => {}
        }
        let spelled = value::spell(value)?;
        out.raw("value", &spelled.json);
        if let Some(unit) = &spelled.unit {
            out.string("unit", unit);
        }
        if let Some(kind) = spelled.kind {
            out.string("as", kind.as_str());
        }
        Ok(())
    }

    fn read(&self, out: &mut Object<'_>, read: &ReadEvent) -> Result<(), WireError> {
        let refused = match &read.outcome {
            ActionOutcome::Refused(refusal) => Some(refusal),
            ActionOutcome::Issued(_) => None,
        };
        if refused.is_some() {
            if read.t.is_some() || read.clock.is_some() {
                return Err(unencodable(
                    "t: a refused read was not sent and has no time",
                ));
            }
            if read.detail.is_some() {
                return Err(unencodable(
                    "a refused read holds no detail of the other side",
                ));
            }
        }
        if let Some(at) = &read.step {
            step(out, at)?;
        }
        out.string("reading", &joined(&read.role, &read.reading));
        if !read.args.is_empty() {
            self.named_values(out, "args", &read.args)?;
        }
        out.string("cause", read.cause.as_str());
        span(out, "t", read.t.as_ref())?;
        clock(out, read.t.is_some(), read.clock)?;
        out.string("outcome", read.outcome.as_str());
        if let Some(refusal) = refused {
            self.refusal(out, refusal)?;
            self.effect_detail(out, refusal)?;
        }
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
        if let Some(late) = wait.late {
            if wait.until_met {
                return Err(excluded("late", "with a wait that was not met"));
            }
            out.number("late", late);
        }
        if wait.until_met {
            out.string("until", MET);
        }
        Ok(())
    }

    fn verdict(&self, out: &mut Object<'_>, verdict: &VerdictEvent) -> Result<(), WireError> {
        step(out, &verdict.step)?;
        if let Some(unrun) = &verdict.unrun {
            out.object("unrun", |out| {
                out.object("planned_step", |out| step_members(out, &unrun.planned_step))?;
                out.object("blocked_by", |out| step_members(out, &unrun.blocked_by))
            })?;
        }
        out.string("mode", verdict.mode.as_str());
        if let Some(ordinal) = verdict.ordinal {
            if ordinal == 0 {
                return Err(unencodable("an ordinal counts from 1"));
            }
            out.number("ordinal", ordinal);
        }
        span(out, "window", verdict.window.as_ref())?;
        if let Some(hold) = verdict.hold {
            out.number("hold", hold);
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
        computed_inputs(out, "computed_from", verdict.computed_from.as_deref())?;
        out.number("samples", verdict.samples);
        if let Some(gap) = verdict.gap {
            out.number("gap", gap);
        }
        if let Some(read_late) = verdict.read_late {
            out.number("read_late", read_late);
        }
        if let Some(through) = verdict.through {
            out.number("through", through.0);
        }
        out.string("verdict", verdict.verdict.kind().as_str());
        if let Some(reason) = verdict.verdict.reason() {
            out.string("reason", reason);
        }
        if !verdict.notes.is_empty() {
            let notes: Vec<String> = verdict
                .notes
                .iter()
                .map(|note| note.as_str().to_owned())
                .collect();
            out.strings("notes", &notes);
        }
        Ok(())
    }

    fn safe(&self, out: &mut Object<'_>, safe: &SafeEvent) -> Result<(), WireError> {
        out.string("role", safe.role.as_str());
        span(out, "t", safe.t.as_ref())?;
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
                    stage_three::reason(out, channel.reason.as_ref())
                })
            })
        })?;
        detail(out, safe.detail.as_ref())
    }

    fn end_state(&self, out: &mut Object<'_>, end: &EndStateEvent) -> Result<(), WireError> {
        out.string("role", end.role.as_str());
        out.string("channel", &end.channel);
        out.string("state", end.state.as_str());
        stage_three::reason(out, end.reason.as_ref())
    }

    fn subscribe(&self, out: &mut Object<'_>, line: &SubscribeEvent) -> Result<(), WireError> {
        out.string("stream", &line.stream.as_text());
        out.string("reading", &joined(&line.role, &line.reading));
        span(out, "t", line.t.as_ref())?;
        clock(out, line.t.is_some(), line.clock)?;
        out.string("outcome", line.outcome.as_str());
        detail(out, line.detail.as_ref())
    }

    fn mark(&self, out: &mut Object<'_>, line: &MarkEvent) -> Result<(), WireError> {
        out.string("stream", &line.stream.as_text());
        step(out, &line.step)?;
        if let Some(mark_seq) = line.mark_seq {
            if line.outcome != LineOutcome::Done {
                return Err(excluded("mark_seq", "with the outcome done"));
            }
            out.number("mark_seq", mark_seq);
        }
        span(out, "t", line.t.as_ref())?;
        clock(out, line.t.is_some(), line.clock)?;
        out.string("outcome", line.outcome.as_str());
        detail(out, line.detail.as_ref())
    }

    fn stream(&self, out: &mut Object<'_>, line: &StreamEvent) -> Result<(), WireError> {
        out.string("stream", &line.stream.as_text());
        out.number("seq", line.seq);
        out.number("at", line.at.0);
        out.string("clock", line.clock.as_str());
        out.array("items", |items| {
            line.items.iter().try_for_each(|item| {
                items.object(|out| match item {
                    StreamItemLine::Understood {
                        t,
                        clock,
                        origin,
                        data,
                    } => {
                        out.array("t", |items| {
                            write_interval(items, t);
                            Ok(())
                        })?;
                        out.string("clock", clock.as_str());
                        out.string("origin", origin.as_str());
                        self.named_values(out, "data", data)
                    }
                    StreamItemLine::Raw(text) => {
                        out.string("raw", text);
                        Ok(())
                    }
                })
            })
        })?;
        match &line.through {
            Some(LineThrough::Understood { ns, clock }) => out.array("through", |items| {
                items.number(ns.0);
                items.string(clock.as_str());
                Ok(())
            })?,
            Some(LineThrough::Raw { ns, clock }) => out.array("through_raw", |items| {
                items.number(ns.0);
                items.string(clock);
                Ok(())
            })?,
            None => {}
        }
        if !line.unknown_fields.is_empty() {
            out.array("unknown_fields", |items| {
                line.unknown_fields.iter().try_for_each(|member| {
                    items.object(|out| {
                        out.string("path", &member.path);
                        out.string("raw", &member.raw);
                        Ok(())
                    })
                })
            })?;
        }
        Ok(())
    }

    /// A `let` line: exactly one of `reading`, `command` and `from` (record version 2, FX-ENG4),
    /// and the origin, which only a copied name may lack.
    fn binding(&self, out: &mut Object<'_>, line: &LetEvent) -> Result<(), WireError> {
        step(out, &line.step)?;
        out.string("name", line.name.as_str());
        let copied = match &line.source {
            LetSource::Reading { role, reading } => {
                out.string("reading", &joined(role, reading));
                false
            }
            LetSource::Command { command, output } => {
                out.object("command", |out| {
                    out.string("id", command);
                    out.string("output", output.as_str());
                    Ok(())
                })?;
                false
            }
            LetSource::From(from) => {
                out.string("from", from.as_str());
                true
            }
            _ => return Err(unencodable("a let source this version does not write")),
        };
        out.object("value", |out| self.line_value(out, &line.value))?;
        match line.origin {
            Some(origin) => out.string("origin", origin.as_str()),
            None if !copied => {
                return Err(unencodable(
                    "origin: a let of a reading or a command output has one",
                ));
            }
            None => {}
        }
        computed_inputs(out, "computed_from", line.computed_from.as_deref())?;
        if let Some(evidence) = &line.evidence {
            out.array("evidence", |items| {
                write_interval(items, evidence);
                Ok(())
            })?;
        }
        clock(out, line.evidence.is_some(), line.clock)
    }

    fn resource(&self, out: &mut Object<'_>, line: &ResourceEvent) -> Result<(), WireError> {
        if let Some(at) = &line.step {
            step(out, at)?;
        }
        out.string("op", line.op.as_str());
        out.string("handle", line.handle.as_str());
        if let Some((role, stream)) = &line.reading {
            if line.op != ResourceOp::Start {
                return Err(excluded("reading", "with the op start"));
            }
            out.string("reading", &joined(role, stream));
        }
        out.string("outcome", line.outcome.as_str());
        if line.engine_release {
            out.string("release", ENGINE);
        }
        if let Some(path) = &line.path {
            if line.op != ResourceOp::Attach {
                return Err(excluded("path", "with the op attach"));
            }
            // A member marked `?` is never written empty in place of nothing: the reader
            // refuses `"path":""` (`hbs_wire.md` 8 "없음은 없다").
            if path.is_empty() {
                return Err(unencodable("path: an empty text in place of none"));
            }
            out.string("path", path);
        }
        if let Some(items) = line.items {
            if line.op == ResourceOp::Start {
                return Err(excluded("items", "with the ops stop and attach"));
            }
            out.number("items", items);
        }
        detail(out, line.detail.as_ref())
    }
}

/// The one spelling of `release` (`engine_release`, `hbs_record.md` 4.3).
pub(crate) const ENGINE: &str = "engine";
/// The one spelling of a wait's `until` (`until_met`).
pub(crate) const MET: &str = "met";
/// The `state` of a pack place that was not read (`PackItem::NotRead`).
pub(crate) const NOT_READ: &str = "not_read";
/// The one spelling of a computed input's `weak` (`ComputedInput::not_known`, judgment J132 4):
/// the word the record writes for a declared "not known" value (`IdentityCause::NotKnown`).
pub(crate) const NOT_KNOWN: &str = "not_known";
