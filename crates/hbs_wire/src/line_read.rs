//! Reads one record line (`hbs_record.md` 4, `hbs_wire.md` 8). Members may come in any order;
//! a member this version does not know is reported by its path, never consumed.

use hbs_record::{
    ActionEvent, ActionOutcome, DutRef, EndState, EndStateEvent, Enter, Event, EventBody,
    FaultEvent, FaultKind, Flow, Header, InputKind, InputRef, Leave, LimitRefusal, LimitRule,
    LineLimitNote, LineOutcome, LineQuantity, LineValue, Mode, PreconditionCause, ReadCause,
    ReadEvent, ReadValue, RefusalError, RefusalStage, Refused, RefusedDiagnostic, RoleRef,
    RunSelection, SafeChannelLine, SafeEvent, SafePlanEvent, SafePlanLine, ScopeKind, Tool,
    UnboundNote, VerdictEvent, WaitEvent,
};
use hbs_schema::{
    ClockName, Decimal, Detail, Digest, EffectClass, Layer, Name, Nanos, Origin, Quantity,
    ScopeSeg, Severity, Source, StepRef, TimeSpan, TypeId, Unit, UnitTable, Value, Verdict,
    VerdictKind,
};
use hbs_text::{ByteRange, Position};

use crate::common::{Received, WireError};
use crate::json::{self, Fields, Node};
use crate::time::{read_interval, read_span};

/// The spelling of the outcome of a refused action.
const REFUSED: &str = "refused";

pub(crate) fn decode(line: &str, units: &UnitTable) -> Result<Received<Event>, WireError> {
    let node = json::read(line)?;
    let r = Reader { units };
    let mut fields = Fields::root(&node)?;
    let kind = fields.string("k")?;
    let n = fields.u64("n")?;
    let f = &mut fields;
    let body = match kind.as_str() {
        "header" => EventBody::Header(r.header(f)?),
        "refused" => EventBody::Refused(r.refused(f)?),
        "fault" => EventBody::Fault(fault(f)?),
        "safe_plan" => EventBody::SafePlan(safe_plan(f)?),
        "enter" => EventBody::Enter(enter(f)?),
        "leave" => EventBody::Leave(leave(f)?),
        "action" => EventBody::Action(r.action(f)?),
        "read" => EventBody::Read(r.read(f)?),
        "wait" => EventBody::Wait(wait(f)?),
        "verdict" => EventBody::Verdict(r.verdict(f)?),
        "safe" => EventBody::Safe(safe(f)?),
        "end_state" => EventBody::EndState(end_state(f)?),
        "tail" => EventBody::Tail,
        _ => return Err(WireError::WrongType { field: "k" }),
    };
    let source = fields.parsed("source", Source::parse)?;
    Ok(Received {
        value: Event { n, source, body },
        unknown_fields: fields.finish(),
    })
}

/// A member marked `?`: absent when there is nothing to say, never written as `[]`, `{}` or
/// `""` in place of nothing.
fn opt<'n, 'a>(
    fields: &mut Fields<'n, 'a>,
    key: &'static str,
) -> Result<Option<&'n Node<'a>>, WireError> {
    match fields.opt(key) {
        Some(node) if node.is_empty() => Err(WireError::WrongType { field: key }),
        other => Ok(other),
    }
}

fn name(fields: &mut Fields<'_, '_>, key: &'static str) -> Result<Name, WireError> {
    fields.parsed(key, Name::new)
}

fn digest(fields: &mut Fields<'_, '_>, key: &'static str) -> Result<Digest, WireError> {
    fields.parsed(key, Digest::new)
}

/// `<role>.<name>`, split at the first `.`: a name holds no `.`.
fn joined(fields: &mut Fields<'_, '_>, key: &'static str) -> Result<(Name, Name), WireError> {
    let text = fields.string(key)?;
    text.split_once('.')
        .and_then(|(role, member)| Some((Name::new(role)?, Name::new(member)?)))
        .ok_or(WireError::WrongType { field: key })
}

/// The clock of a line: present exactly when one of its time members is.
fn clock(fields: &mut Fields<'_, '_>, timed: bool) -> Result<Option<ClockName>, WireError> {
    let clock = fields
        .opt("clock")
        .map(|node| {
            ClockName::parse(&node.string("clock")?).ok_or(WireError::WrongType { field: "clock" })
        })
        .transpose()?;
    match (timed, clock) {
        (true, None) => Err(WireError::Missing { field: "clock" }),
        (false, Some(_)) => Err(WireError::WrongType { field: "clock" }),
        (_, clock) => Ok(clock),
    }
}

fn span(fields: &mut Fields<'_, '_>, key: &'static str) -> Result<Option<TimeSpan>, WireError> {
    opt(fields, key)?
        .map(|node| read_span(node, key))
        .transpose()
}

fn step(fields: &mut Fields<'_, '_>) -> Result<StepRef, WireError> {
    fields.object("step", step_members)
}

fn step_members(fields: &mut Fields<'_, '_>) -> Result<StepRef, WireError> {
    let input = digest(fields, "in")?;
    let line = fields.u32("line")?;
    let path = fields
        .req("path")?
        .items("path")?
        .iter()
        .map(|segment| {
            ScopeSeg::parse(&segment.string("path")?).ok_or(WireError::WrongType { field: "path" })
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(StepRef { input, line, path })
}

fn detail_members(fields: &mut Fields<'_, '_>) -> Result<Detail, WireError> {
    let kind = fields.string("kind")?;
    let text = opt(fields, "text")?
        .map(|node| node.string("text"))
        .transpose()?;
    Ok(Detail { kind, text })
}

fn detail(fields: &mut Fields<'_, '_>) -> Result<Option<Detail>, WireError> {
    let Some(node) = opt(fields, "detail")? else {
        return Ok(None);
    };
    let path = fields.path_of("detail");
    fields.open(node, "detail", path, detail_members).map(Some)
}

fn fault(fields: &mut Fields<'_, '_>) -> Result<FaultEvent, WireError> {
    let kind = fields.parsed("kind", FaultKind::parse)?;
    let detail = detail(fields)?;
    let at = fields.opt("at").map(|node| node.u64("at")).transpose()?;
    let clock = clock(fields, at.is_some())?;
    Ok(FaultEvent {
        kind,
        detail,
        at: at.map(Nanos),
        clock,
    })
}

fn safe_plan(fields: &mut Fields<'_, '_>) -> Result<SafePlanEvent, WireError> {
    Ok(SafePlanEvent {
        role: name(fields, "role")?,
        revision: fields.u64("revision")?,
        plan: fields.objects("plan", |fields| {
            Ok(SafePlanLine {
                channel: fields.string("channel")?,
                target: name(fields, "target")?,
                delay_ms: fields.u64("delay_ms")?,
                grace_ms: fields.u64("grace_ms")?,
            })
        })?,
        outcome: fields.parsed("outcome", LineOutcome::parse)?,
        detail: detail(fields)?,
        nothing: None,
    })
}

fn enter(fields: &mut Fields<'_, '_>) -> Result<Enter, WireError> {
    Ok(Enter {
        step: step(fields)?,
        scope: fields.parsed("scope", ScopeKind::parse)?,
        title: Some(fields.string("title")?),
        at: Nanos(fields.u64("at")?),
        clock: fields.parsed("clock", ClockName::parse)?,
        // The members contract 29c adds are read by S2-N12; until then one on a line is an
        // unknown member, reported by its path.
        iter: None,
    })
}

fn leave(fields: &mut Fields<'_, '_>) -> Result<Leave, WireError> {
    Ok(Leave {
        step: step(fields)?,
        scope: fields.parsed("scope", ScopeKind::parse)?,
        flow: fields.parsed("flow", Flow::parse)?,
        at: Nanos(fields.u64("at")?),
        clock: fields.parsed("clock", ClockName::parse)?,
        reason: None,
    })
}

fn wait(fields: &mut Fields<'_, '_>) -> Result<WaitEvent, WireError> {
    Ok(WaitEvent {
        step: step(fields)?,
        t: read_span(fields.req("t")?, "t")?,
        clock: fields.parsed("clock", ClockName::parse)?,
        late: Some(fields.u64("late")?),
        until_met: false,
    })
}

fn safe(fields: &mut Fields<'_, '_>) -> Result<SafeEvent, WireError> {
    let role = name(fields, "role")?;
    let t = span(fields, "t")?;
    let clock = clock(fields, t.is_some())?;
    let outcome = fields.parsed("outcome", LineOutcome::parse)?;
    let channels = fields.objects("channels", |fields| {
        let channel = fields.string("channel")?;
        let commanded = fields.req("commanded")?;
        let commanded = if commanded.is_null() {
            None
        } else {
            Some(commanded.bool("commanded")?)
        };
        Ok(SafeChannelLine { channel, commanded })
    })?;
    Ok(SafeEvent {
        role,
        t,
        clock,
        outcome,
        channels,
        detail: detail(fields)?,
    })
}

fn end_state(fields: &mut Fields<'_, '_>) -> Result<EndStateEvent, WireError> {
    Ok(EndStateEvent {
        role: name(fields, "role")?,
        channel: fields.string("channel")?,
        state: fields.parsed("state", EndState::parse)?,
    })
}

/// Fails when the line holds the member `key`, which its outcome or error excludes.
fn excluded(fields: &mut Fields<'_, '_>, key: &'static str) -> Result<(), WireError> {
    match fields.opt(key) {
        Some(_) => Err(WireError::WrongType { field: key }),
        None => Ok(()),
    }
}

/// The readers that need the unit table: values are quantities in its units, or words.
struct Reader<'u> {
    units: &'u UnitTable,
}

impl Reader<'_> {
    fn header(&self, fields: &mut Fields<'_, '_>) -> Result<Header, WireError> {
        let record = fields.u32("record")?;
        let protocol = fields.u32("protocol")?;
        let tool = fields.object("tool", |fields| {
            Ok(Tool {
                name: fields.string("name")?,
                version: fields.string("version")?,
            })
        })?;
        let run = fields.string("run")?;
        let started_utc = fields.string("started_utc")?;
        let target = fields.parsed("target", Source::parse)?;
        let clock = fields.parsed("clock", ClockName::parse)?;
        let checked = fields.strings("checked")?;
        let dut = fields.object("dut", |fields| {
            Ok(DutRef {
                name: name(fields, "name")?,
                input: digest(fields, "in")?,
            })
        })?;
        let model = fields.req("sim_model")?;
        let sim_model = if model.is_null() {
            None
        } else {
            let path = fields.path_of("sim_model");
            Some(fields.open(model, "sim_model", path, |fields| digest(fields, "in"))?)
        };
        let registry = digest(fields, "registry")?;
        let input_digest = digest(fields, "input_digest")?;
        let inputs = fields.objects("inputs", |fields| {
            Ok(InputRef {
                kind: fields.parsed("kind", InputKind::parse)?,
                path: fields.string("path")?,
                input: digest(fields, "in")?,
            })
        })?;
        let roles = fields.objects("roles", |fields| {
            let role = name(fields, "role")?;
            let type_id = fields.parsed("type", TypeId::parse)?;
            let source = fields.parsed("source", Source::parse)?;
            let driver = fields.req("driver")?;
            let driver = if driver.is_null() {
                None
            } else {
                Some(driver.string("driver")?)
            };
            Ok(RoleRef {
                role,
                type_id,
                source,
                driver,
            })
        })?;
        let flags = fields.strings("flags")?;
        Ok(Header {
            record,
            protocol,
            tool,
            run,
            started_utc,
            target,
            clock,
            checked,
            dut,
            sim_model,
            registry,
            input_digest,
            inputs,
            roles,
            flags,
            packs: Vec::new(),
            units: Vec::new(),
            selection: RunSelection::default(),
            images: Vec::new(),
        })
    }

    fn refused(&self, fields: &mut Fields<'_, '_>) -> Result<Refused, WireError> {
        let stage = fields.parsed("stage", RefusalStage::parse)?;
        let diagnostics = fields.objects("diagnostics", |fields| {
            let input = digest(fields, "in")?;
            let line = fields.req("line")?.usize("line")?;
            let column = fields.req("column")?.usize("column")?;
            let range = match fields.req("range")?.items("range")? {
                [start, end] => ByteRange {
                    start: start.usize("range")?,
                    end: end.usize("range")?,
                },
                _ => return Err(WireError::WrongType { field: "range" }),
            };
            let severity = fields.parsed("severity", Severity::parse)?;
            let layer = fields.parsed("layer", Layer::parse)?;
            let kind = fields.string("kind")?;
            let exceeded = match opt(fields, "exceeded")? {
                Some(node) => {
                    let path = fields.path_of("exceeded");
                    Some(fields.open(node, "exceeded", path, |fields| self.limit_note(fields))?)
                }
                None => None,
            };
            Ok(RefusedDiagnostic {
                input,
                position: Position { line, column },
                range,
                severity,
                layer,
                kind,
                exceeded,
                // The data members (`profile`, `safe_order`, `file`, `hbs_record.md` 19.2)
                // are S2-N12's to read; until then they are unknown members, reported by path.
                about: None,
            })
        })?;
        Ok(Refused {
            stage,
            diagnostics,
            preflight: Vec::new(),
        })
    }

    fn action(&self, fields: &mut Fields<'_, '_>) -> Result<ActionEvent, WireError> {
        let step = step(fields)?;
        let (role, verb) = joined(fields, "verb")?;
        let args = match opt(fields, "args")? {
            Some(node) => fields.named(node, "args", |key, fields| {
                let name = Name::new(key).ok_or(WireError::WrongType { field: "args" })?;
                Ok((name, LineValue::Known(self.value(fields)?)))
            })?,
            None => Vec::new(),
        };
        let t = span(fields, "t")?;
        let clock = clock(fields, t.is_some())?;
        let outcome = fields.string("outcome")?;
        let (outcome, detail) = if outcome == REFUSED {
            (ActionOutcome::Refused(self.refusal(fields)?), None)
        } else {
            let issued =
                LineOutcome::parse(&outcome).ok_or(WireError::WrongType { field: "outcome" })?;
            excluded(fields, "error")?;
            excluded(fields, "refusal")?;
            excluded(fields, "precondition")?;
            (ActionOutcome::Issued(issued), detail(fields)?)
        };
        let below_min = match opt(fields, "below_min")? {
            Some(node) => fields.each(node, "below_min", &mut |fields| self.limit_note(fields))?,
            None => Vec::new(),
        };
        Ok(ActionEvent {
            step,
            role,
            verb,
            args,
            t,
            clock,
            outcome,
            below_min,
            detail,
            engine_release: false,
        })
    }

    /// The refusal of a refused action: `error`, and the member that error carries. A member
    /// another error carries is [`WireError::WrongType`], and so is a `detail` on any refusal
    /// but `effect_refused` (`hbs_wire.md` 8).
    fn refusal(&self, fields: &mut Fields<'_, '_>) -> Result<RefusalError, WireError> {
        let error = fields.string("error")?;
        match error.as_str() {
            "limit_refused" | "limit_unbound" => {
                excluded(fields, "precondition")?;
                excluded(fields, "detail")?;
                let Some(node) = opt(fields, "refusal")? else {
                    return Err(WireError::Missing { field: "refusal" });
                };
                if error == "limit_refused" {
                    let entries =
                        fields.each(node, "refusal", &mut |fields| self.limit_refusal(fields))?;
                    Ok(RefusalError::LimitRefused(entries))
                } else {
                    let notes = fields.each(node, "refusal", &mut |fields| {
                        Ok(UnboundNote {
                            limit_kind: name(fields, "limit_kind")?,
                            from: fields.string("from")?,
                        })
                    })?;
                    Ok(RefusalError::LimitUnbound(notes))
                }
            }
            "precondition_unverified" => {
                excluded(fields, "refusal")?;
                excluded(fields, "detail")?;
                let Some(node) = opt(fields, "precondition")? else {
                    return Err(WireError::Missing {
                        field: "precondition",
                    });
                };
                let path = fields.path_of("precondition");
                fields.open(node, "precondition", path, |fields| {
                    Ok(RefusalError::PreconditionUnverified {
                        reading: name(fields, "reading")?,
                        cause: fields.parsed("cause", PreconditionCause::parse)?,
                    })
                })
            }
            "effect_refused" => {
                excluded(fields, "refusal")?;
                excluded(fields, "precondition")?;
                let Some(node) = opt(fields, "detail")? else {
                    return Err(WireError::Missing { field: "detail" });
                };
                let path = fields.path_of("detail");
                fields.open(node, "detail", path, |fields| {
                    let effect = fields.parsed("kind", EffectClass::parse)?;
                    excluded(fields, "text")?;
                    Ok(RefusalError::EffectRefused { effect })
                })
            }
            _ => Err(WireError::WrongType { field: "error" }),
        }
    }

    /// One entry of a limit refusal: `rule` first, then the members of that rule. A member of
    /// another rule is not read, so it is reported as unknown.
    fn limit_refusal(&self, fields: &mut Fields<'_, '_>) -> Result<LimitRefusal, WireError> {
        let rule = fields.parsed("rule", LimitRule::parse)?;
        Ok(match rule {
            LimitRule::AboveMax => LimitRefusal::AboveMax(self.limit_note(fields)?),
            LimitRule::Negative => LimitRefusal::Negative {
                limit_kind: name(fields, "limit_kind")?,
                got: LineQuantity::Known(fields.object("got", |fields| self.quantity(fields))?),
                from: fields.string("from")?,
            },
            LimitRule::Incomparable => LimitRefusal::Incomparable {
                limit_kind: name(fields, "limit_kind")?,
                got: LineValue::Known(fields.object("got", |fields| self.value(fields))?),
                from: fields.string("from")?,
            },
        })
    }

    fn limit_note(&self, fields: &mut Fields<'_, '_>) -> Result<LineLimitNote, WireError> {
        Ok(LineLimitNote {
            limit: fields.string("limit")?,
            limit_kind: name(fields, "limit_kind")?,
            bound: LineQuantity::Known(fields.object("bound", |fields| self.quantity(fields))?),
            got: LineQuantity::Known(fields.object("got", |fields| self.quantity(fields))?),
            from: fields.string("from")?,
        })
    }

    /// The unit of the record's unit table with the symbol of the member `unit`. A symbol the
    /// table does not hold is `WrongType` in this version: S2-N12 reads it as a value that
    /// keeps its text (`hbs_record::UnknownUnit`, `hbs_wire.md` 8.1).
    fn unit(&self, node: &Node<'_>) -> Result<Unit, WireError> {
        let symbol = node.string("unit")?;
        self.units
            .lookup(&symbol)
            .cloned()
            .ok_or(WireError::WrongType { field: "unit" })
    }

    /// A decimal in its standard spelling only: the text [`Decimal`] writes for the number it
    /// reads (`hbs_record.md` 4.1). Another spelling of a number (`+12`, `-0`, `-0.0`) would
    /// be written back as other bytes with nothing in `unknown_fields`, so it is
    /// [`WireError::WrongType`] like a text that is no number.
    fn decimal(fields: &mut Fields<'_, '_>) -> Result<Decimal, WireError> {
        let text = fields.string("value")?;
        match Decimal::parse(&text) {
            Ok(number) if number.to_string() == text => Ok(number),
            _ => Err(WireError::WrongType { field: "value" }),
        }
    }

    /// A quantity: `value` and `unit`, both required.
    fn quantity(&self, fields: &mut Fields<'_, '_>) -> Result<Quantity, WireError> {
        let value = Self::decimal(fields)?;
        let unit = self.unit(fields.req("unit")?)?;
        Ok(Quantity { value, unit })
    }

    /// A value: a quantity when `unit` is there, a word when it is not.
    fn value(&self, fields: &mut Fields<'_, '_>) -> Result<Value, WireError> {
        match opt(fields, "unit")? {
            Some(unit) => {
                let unit = self.unit(unit)?;
                let value = Self::decimal(fields)?;
                Ok(Value::Quantity(Quantity { value, unit }))
            }
            None => {
                let word = fields.parsed("value", Name::new)?;
                Ok(Value::Word(word))
            }
        }
    }

    fn read(&self, fields: &mut Fields<'_, '_>) -> Result<ReadEvent, WireError> {
        let step = match opt(fields, "step")? {
            Some(node) => {
                let path = fields.path_of("step");
                Some(fields.open(node, "step", path, step_members)?)
            }
            None => None,
        };
        let (role, reading) = joined(fields, "reading")?;
        let cause = fields.parsed("cause", ReadCause::parse)?;
        let t = span(fields, "t")?;
        let clock = clock(fields, t.is_some())?;
        let outcome = fields.parsed("outcome", LineOutcome::parse)?;
        let values = match opt(fields, "values")? {
            Some(_) if outcome != LineOutcome::Done => {
                return Err(WireError::WrongType { field: "values" });
            }
            Some(node) => fields.named(node, "values", |key, fields| {
                Ok(ReadValue {
                    field: Name::new(key).ok_or(WireError::WrongType { field: "values" })?,
                    value: LineValue::Known(self.value(fields)?),
                    origin: fields.parsed("origin", Origin::parse)?,
                    t: read_interval(fields.req("t")?, "t")?,
                    clock: fields.parsed("clock", ClockName::parse)?,
                })
            })?,
            None => Vec::new(),
        };
        Ok(ReadEvent {
            step,
            role,
            reading,
            cause,
            t,
            clock,
            outcome: ActionOutcome::Issued(outcome),
            values,
            detail: detail(fields)?,
            args: Vec::new(),
        })
    }

    fn verdict(&self, fields: &mut Fields<'_, '_>) -> Result<VerdictEvent, WireError> {
        let step = step(fields)?;
        let mode = fields.parsed("mode", Mode::parse)?;
        let window = span(fields, "window")?;
        let evidence = opt(fields, "evidence")?
            .map(|node| read_interval(node, "evidence"))
            .transpose()?;
        let clock = clock(fields, window.is_some() || evidence.is_some())?;
        let value = match opt(fields, "value")? {
            Some(node) => {
                let path = fields.path_of("value");
                Some(LineValue::Known(fields.open(
                    node,
                    "value",
                    path,
                    |fields| self.value(fields),
                )?))
            }
            None => None,
        };
        let origin = opt(fields, "origin")?
            .map(|node| {
                Origin::parse(&node.string("origin")?)
                    .ok_or(WireError::WrongType { field: "origin" })
            })
            .transpose()?;
        let samples = fields.u32("samples")?;
        let gap = fields.opt("gap").map(|node| node.u64("gap")).transpose()?;
        let kind = fields.parsed("verdict", VerdictKind::parse)?;
        let reason = opt(fields, "reason")?
            .map(|node| node.string("reason"))
            .transpose()?;
        let verdict = match Verdict::from_parts(kind, reason.as_deref()) {
            Some(verdict) => verdict,
            None if reason.is_none() => return Err(WireError::Missing { field: "reason" }),
            None => return Err(WireError::WrongType { field: "reason" }),
        };
        Ok(VerdictEvent {
            step,
            mode,
            window,
            evidence,
            clock,
            value,
            origin,
            samples,
            gap,
            verdict,
            hold: None,
            through: None,
            notes: Vec::new(),
        })
    }
}
