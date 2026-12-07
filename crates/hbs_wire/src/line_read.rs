//! Reads one record line (`hbs_record.md` 4, 18, `hbs_wire.md` 8). Members may come in any
//! order; a member this version does not know is reported by its path, never consumed.

use hbs_record::version5::{ComputedInput, SuiteHeader};
use hbs_record::version6::{Overrun, OverrunCause, SlotAnchor, SlotEvent};
use hbs_record::{
    ActionEvent, ActionOutcome, DutRef, EndState, EndStateEvent, Enter, Event, EventBody,
    FaultEvent, FaultKind, Flow, Header, IdentityCause, IdentityNote, ImageCause, ImageRef,
    InputKind, InputRef, IterInfo, Leave, LetEvent, LetSource, LimitRefusal, LimitRule,
    LineLimitNote, LineOutcome, LineQuantity, LineThrough, LineValue, MarkEvent, Mode, PackItem,
    PackPlace, PackRef, PackUnit, PathKind, PreconditionCause, PreflightRefusal, ReadCause,
    ReadEvent, ReadValue, RefusalError, RefusalStage, Refused, RefusedAbout, RefusedDiagnostic,
    RefusedPlace, RegionNote, ResourceEvent, ResourceOp, ResourceOutcome, RoleRef, RunSelection,
    SafeChannelLine, SafeEvent, SafeNothing, SafePlanEvent, SafePlanLine, ScopeKind, StreamEvent,
    StreamItemLine, StreamRef, SubscribeEvent, Tool, UnboundNote, UnfitArg, UnknownUnit,
    VerdictEvent, VerdictNote, WaitEvent,
};
use hbs_schema::{
    AddressRange, ClockName, Decimal, Detail, Digest, EffectClass, Layer, Name, Nanos, Origin,
    Quantity, ScopeSeg, Severity, SkipReason, Source, StepRef, StopOn, TimeSpan, TypeId, TypeName,
    UnitDecl, UnitTable, Value, Verdict, VerdictKind,
};
use hbs_text::{ByteRange, Position};

use crate::common::{Received, WireError};
use crate::device::ValueKind;
use crate::json::{self, Fields, Kind, Node};
use crate::line_write::{ENGINE, MET, NOT_KNOWN, NOT_READ};
use crate::time::{read_interval, read_span};
use crate::value::{self, Grammar, KindFault, Scalar};

mod stage_three;
mod started_by;
pub(crate) use started_by::started_by;

/// The spelling of the outcome of a refused action or read.
const REFUSED: &str = "refused";

pub(crate) fn decode(line: &str, units: &UnitTable) -> Result<Received<Event>, WireError> {
    let node = json::read(line)?;
    let r = Reader { units };
    let mut fields = Fields::root(&node)?;
    let kind = fields.string("k")?;
    let n = fields.u64("n")?;
    let f = &mut fields;
    let body = match kind.as_str() {
        "header" => EventBody::Header(header(f)?),
        "refused" => EventBody::Refused(r.refused(f)?),
        "fault" => EventBody::Fault(fault(f)?),
        "safe_plan" => EventBody::SafePlan(safe_plan(f)?),
        "enter" => EventBody::Enter(r.enter(f)?),
        "leave" => EventBody::Leave(leave(f)?),
        "action" => EventBody::Action(r.action(f)?),
        "read" => EventBody::Read(r.read(f)?),
        "wait" => EventBody::Wait(wait(f)?),
        "verdict" => EventBody::Verdict(r.verdict(f)?),
        "safe" => EventBody::Safe(safe(f)?),
        "end_state" => EventBody::EndState(end_state(f)?),
        "tail" => EventBody::Tail,
        "subscribe" => EventBody::Subscribe(subscribe(f)?),
        "mark" => EventBody::Mark(mark(f)?),
        "event" => EventBody::Stream(r.stream(f)?),
        "manual" => EventBody::Manual(r.manual(f)?),
        "command_value" => EventBody::CommandValue(hbs_record::CommandValue {
            step: step(f)?,
            command: f.string("command")?,
            label: f.string("label")?,
            value: f.object("value", |v| r.line_value(v))?,
            origin: f
                .opt_string("origin")?
                .map(|word| Origin::parse(&word).ok_or(WireError::WrongType { field: "origin" }))
                .transpose()?,
            from: computed_inputs(f, "from")?,
            at: Nanos(f.u64("at")?),
            clock: f.parsed("clock", ClockName::parse)?,
        }),
        "let" => EventBody::Let(r.binding(f)?),
        "resource" => EventBody::Resource(resource(f)?),
        "slot" => EventBody::Slot(slot(f)?),
        "arm" | "pause" | "ladder" | "connection" | "control_lost" | "journal_failure"
        | "node_error" | "stop" | "not_run" | "run_end" | "ask" | "operator" | "suite_stop" => {
            stage_three::body(&r, &kind, f)?
        }
        _ => return Err(WireError::WrongType { field: "k" }),
    };
    let source = fields.parsed("source", Source::parse)?;
    if let EventBody::Pause(pause) = &body
        && pause.requires_deadline(source)
        && pause.until.is_none()
    {
        return Err(WireError::Missing { field: "until" });
    }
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
    split(&text).ok_or(WireError::WrongType { field: key })
}

fn split(text: &str) -> Option<(Name, Name)> {
    text.split_once('.')
        .and_then(|(role, member)| Some((Name::new(role)?, Name::new(member)?)))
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

fn opt_step(fields: &mut Fields<'_, '_>) -> Result<Option<StepRef>, WireError> {
    match opt(fields, "step")? {
        Some(node) => {
            let path = fields.path_of("step");
            Ok(Some(fields.open(node, "step", path, step_members)?))
        }
        None => Ok(None),
    }
}

pub(crate) fn step_members(fields: &mut Fields<'_, '_>) -> Result<StepRef, WireError> {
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

/// `line`, `column` and `range` of a place in a file.
fn place(fields: &mut Fields<'_, '_>) -> Result<(Position, ByteRange), WireError> {
    let line = fields.req("line")?.usize("line")?;
    let column = fields.req("column")?.usize("column")?;
    let range = match fields.req("range")?.items("range")? {
        [start, end] => ByteRange {
            start: start.usize("range")?,
            end: end.usize("range")?,
        },
        _ => return Err(WireError::WrongType { field: "range" }),
    };
    Ok((Position { line, column }, range))
}

/// Fails when the line holds the member `key`, which its outcome, error, scope, flow or op
/// excludes.
fn excluded(fields: &mut Fields<'_, '_>, key: &'static str) -> Result<(), WireError> {
    match fields.opt(key) {
        Some(_) => Err(WireError::WrongType { field: key }),
        None => Ok(()),
    }
}

/// A member whose one spelling is `spelling` (`release`, `until`, `hbs_record.md` 4.3): `true`
/// when it is there.
fn flag(fields: &mut Fields<'_, '_>, key: &'static str, spelling: &str) -> Result<bool, WireError> {
    match fields.opt(key) {
        Some(node) if node.string(key)? == spelling => Ok(true),
        Some(_) => Err(WireError::WrongType { field: key }),
        None => Ok(false),
    }
}

/// The array member `key` of names.
fn names(fields: &mut Fields<'_, '_>, key: &'static str) -> Result<Vec<Name>, WireError> {
    fields
        .strings(key)?
        .iter()
        .map(|text| Name::new(text).ok_or(WireError::WrongType { field: key }))
        .collect()
}

/// A decimal in its standard spelling only: the text [`Decimal`] writes for the number it
/// reads (`hbs_record.md` 4.1). Another spelling of a number (`+12`, `-0`, `-0.0`) would be
/// written back as other bytes with nothing in `unknown_fields`, so it is
/// [`WireError::WrongType`] like a text that is no number.
fn standard_decimal(fields: &mut Fields<'_, '_>, key: &'static str) -> Result<Decimal, WireError> {
    let text = fields.string(key)?;
    match Decimal::parse(&text) {
        Ok(number) if number.to_string() == text => Ok(number),
        _ => Err(WireError::WrongType { field: key }),
    }
}

/// One pack unit declaration as written: the header's `units` and the simulator's units input
/// (`hbs_wire.md` 19.2). The declaration is kept as written, not checked: `with_units` says
/// what it makes of it (`hbs_wire.md` 8.1).
pub(crate) fn unit_decl(fields: &mut Fields<'_, '_>) -> Result<PackUnit, WireError> {
    let pack = fields.parsed("pack", TypeName::new)?;
    let symbol = fields.string("symbol")?;
    let dimension = fields.string("dimension")?;
    let factor = standard_decimal(fields, "factor")?;
    Ok(PackUnit {
        pack,
        unit: UnitDecl {
            symbol,
            dimension,
            factor,
        },
    })
}

fn header(fields: &mut Fields<'_, '_>) -> Result<Header, WireError> {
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
    let mut path_kinds = Vec::new();
    let inputs = fields.objects("inputs", |fields| {
        let input = InputRef {
            kind: fields.parsed("kind", InputKind::parse)?,
            path: fields.string("path")?,
            input: digest(fields, "in")?,
        };
        path_kinds.push(
            fields
                .opt_string("path_kind")?
                .map(|text| {
                    PathKind::parse(&text).ok_or(WireError::WrongType { field: "path_kind" })
                })
                .transpose()?,
        );
        Ok(input)
    })?;
    // A header no input of which says what its path is holds no entry (`Header::path_kinds`).
    if path_kinds.iter().all(Option::is_none) {
        path_kinds.clear();
    }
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
            verification: stage_three::verification(fields)?,

            role,
            type_id,
            source,
            driver,
        })
    })?;
    let flags = fields.strings("flags")?;
    let packs = match opt(fields, "packs")? {
        Some(node) => fields.each(node, "packs", &mut pack_item)?,
        None => Vec::new(),
    };
    let units = match opt(fields, "units")? {
        Some(node) => fields.each(node, "units", &mut unit_decl)?,
        None => Vec::new(),
    };
    let selection = match opt(fields, "selection")? {
        Some(node) => {
            let path = fields.path_of("selection");
            let selection = fields.open(node, "selection", path, |fields| {
                Ok(RunSelection {
                    tests: fields.strings("tests")?,
                    tags: names(fields, "tags")?,
                })
            })?;
            // A selection that selects nothing is no selection, and then the member is absent.
            if selection.is_empty() {
                return Err(WireError::WrongType { field: "selection" });
            }
            selection
        }
        None => RunSelection::default(),
    };
    let images = match opt(fields, "images")? {
        Some(node) => fields.each(node, "images", &mut |fields| {
            Ok(ImageRef {
                name: name(fields, "name")?,
                input: digest(fields, "in")?,
            })
        })?,
        None => Vec::new(),
    };
    // Who started the run (contract 59, 8), when the control side said so.
    let started_by = match opt(fields, "started_by")? {
        Some(node) => Some(started_by::record_of(started_by(
            fields,
            node,
            "started_by",
        )?)),
        None => None,
    };
    // The run suite of a suite run (record version 5, ADR 0058): its name, its file's digest and
    // its stop words (`[]` when it has none). Which version holds it is the fold's.
    let suite = stage_three::optional(fields, "suite", |fields| {
        let stop_on = fields
            .strings("stop_on")?
            .iter()
            .map(|word| StopOn::parse(word).ok_or(WireError::WrongType { field: "stop_on" }))
            .collect::<Result<_, _>>()?;
        Ok(SuiteHeader {
            name: name(fields, "name")?,
            input: digest(fields, "in")?,
            stop_on,
        })
    })?;
    Ok(Header {
        arming: stage_three::optional(fields, "arming", stage_three::arming)?.map(Box::new),
        bench: stage_three::optional(fields, "bench", stage_three::bench)?.map(Box::new),
        started_by,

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
        path_kinds,
        roles,
        flags,
        packs,
        units,
        selection,
        images,
        suite,
    })
}

/// A pack of the header's list, or a place that was not read (`{place, state: not_read}`).
fn pack_item(fields: &mut Fields<'_, '_>) -> Result<PackItem, WireError> {
    if fields.opt("place").is_some() {
        let place = fields.parsed("place", PackPlace::parse)?;
        if fields.string("state")? != NOT_READ {
            return Err(WireError::WrongType { field: "state" });
        }
        return Ok(PackItem::NotRead { place });
    }
    Ok(PackItem::Pack(PackRef {
        id: fields.parsed("id", TypeName::new)?,
        version: fields.string("version")?,
        digest: digest(fields, "digest")?,
        state: fields.string("state")?,
    }))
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
    let role = name(fields, "role")?;
    let revision = fields.u64("revision")?;
    let plan = fields.objects("plan", |fields| {
        Ok(SafePlanLine {
            channel: fields.string("channel")?,
            target: name(fields, "target")?,
            delay_ms: fields.u64("delay_ms")?,
            grace_ms: fields.u64("grace_ms")?,
        })
    })?;
    let outcome = fields.parsed("outcome", LineOutcome::parse)?;
    let detail = detail(fields)?;
    let nothing = match opt(fields, "nothing")? {
        Some(_) if !plan.is_empty() => return Err(WireError::WrongType { field: "nothing" }),
        Some(node) => {
            let path = fields.path_of("nothing");
            Some(fields.open(node, "nothing", path, |fields| {
                match fields.string("reason")?.as_str() {
                    "position" => Ok(SafeNothing::Position(name(fields, "position")?)),
                    "none_declared" => {
                        excluded(fields, "position")?;
                        Ok(SafeNothing::NoneDeclared)
                    }
                    _ => Err(WireError::WrongType { field: "reason" }),
                }
            })?)
        }
        None => None,
    };
    Ok(SafePlanEvent {
        role,
        revision,
        plan,
        outcome,
        detail,
        nothing,
    })
}

fn leave(fields: &mut Fields<'_, '_>) -> Result<Leave, WireError> {
    let step = step(fields)?;
    let scope = fields.parsed("scope", ScopeKind::parse)?;
    let flow = fields.parsed("flow", Flow::parse)?;
    let at = Nanos(fields.u64("at")?);
    let clock = fields.parsed("clock", ClockName::parse)?;
    let reason = match fields.opt("reason") {
        Some(_) if flow != Flow::Skipped => return Err(WireError::WrongType { field: "reason" }),
        Some(_) => Some(fields.parsed("reason", SkipReason::parse)?),
        None => None,
    };
    Ok(Leave {
        step,
        scope,
        flow,
        at,
        clock,
        reason,
    })
}

fn wait(fields: &mut Fields<'_, '_>) -> Result<WaitEvent, WireError> {
    let step = step(fields)?;
    let t = read_span(fields.req("t")?, "t")?;
    let clock = fields.parsed("clock", ClockName::parse)?;
    let until_met = flag(fields, "until", MET)?;
    let late = fields
        .opt("late")
        .map(|node| node.u64("late"))
        .transpose()?;
    if until_met && late.is_some() {
        return Err(WireError::WrongType { field: "late" });
    }
    Ok(WaitEvent {
        step,
        t,
        clock,
        late,
        until_met,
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
        Ok(SafeChannelLine {
            reason: stage_three::reason(fields)?,
            channel,
            commanded,
        })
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
        reason: stage_three::reason(fields)?,

        role: name(fields, "role")?,
        channel: fields.string("channel")?,
        state: fields.parsed("state", EndState::parse)?,
    })
}

fn stream_ref(fields: &mut Fields<'_, '_>) -> Result<StreamRef, WireError> {
    fields.parsed("stream", StreamRef::parse)
}

fn subscribe(fields: &mut Fields<'_, '_>) -> Result<SubscribeEvent, WireError> {
    let stream = stream_ref(fields)?;
    let (role, reading) = joined(fields, "reading")?;
    let t = span(fields, "t")?;
    let clock = clock(fields, t.is_some())?;
    Ok(SubscribeEvent {
        stream,
        role,
        reading,
        t,
        clock,
        outcome: fields.parsed("outcome", LineOutcome::parse)?,
        detail: detail(fields)?,
    })
}

fn mark(fields: &mut Fields<'_, '_>) -> Result<MarkEvent, WireError> {
    let stream = stream_ref(fields)?;
    let step = step(fields)?;
    let mark_seq = fields
        .opt("mark_seq")
        .map(|node| node.u64("mark_seq"))
        .transpose()?;
    let t = span(fields, "t")?;
    let clock = clock(fields, t.is_some())?;
    let outcome = fields.parsed("outcome", LineOutcome::parse)?;
    if mark_seq.is_some() && outcome != LineOutcome::Done {
        return Err(WireError::WrongType { field: "mark_seq" });
    }
    Ok(MarkEvent {
        stream,
        step,
        mark_seq,
        t,
        clock,
        outcome,
        detail: detail(fields)?,
    })
}

/// A `slot` line (record version 6, `hbs_wire.md` "SLOT-C"): `held_to` and `overrun` never
/// stand together, and the overrun names its line only when the lines or the next slot's
/// preparation were late.
fn slot(fields: &mut Fields<'_, '_>) -> Result<SlotEvent, WireError> {
    let step = step(fields)?;
    let length = fields.u64("length")?;
    let anchor = fields.parsed("anchor", SlotAnchor::parse)?;
    let nominal = read_span(fields.req("nominal")?, "nominal")?;
    let lines_done = Nanos(fields.u64("lines_done")?);
    let held_to = fields
        .opt("held_to")
        .map(|node| node.u64("held_to").map(Nanos))
        .transpose()?;
    let overrun = stage_three::optional(fields, "overrun", |fields| {
        let by = fields.u64("by")?;
        let cause = fields.parsed("cause", OverrunCause::parse)?;
        let step = opt_step(fields)?;
        let named = matches!(cause, OverrunCause::Lines | OverrunCause::Prepare);
        if named != step.is_some() {
            return Err(WireError::WrongType { field: "overrun" });
        }
        Ok(Overrun { by, cause, step })
    })?;
    if held_to.is_some() && overrun.is_some() {
        return Err(WireError::WrongType { field: "held_to" });
    }
    let clock = fields.parsed("clock", ClockName::parse)?;
    Ok(SlotEvent {
        step,
        length,
        anchor,
        nominal,
        lines_done,
        held_to,
        overrun,
        clock,
    })
}

fn resource(fields: &mut Fields<'_, '_>) -> Result<ResourceEvent, WireError> {
    let step = opt_step(fields)?;
    let op = fields.parsed("op", ResourceOp::parse)?;
    let handle = name(fields, "handle")?;
    let reading = match fields.opt("reading") {
        Some(_) if op != ResourceOp::Start => {
            return Err(WireError::WrongType { field: "reading" });
        }
        Some(_) => Some(joined(fields, "reading")?),
        None => None,
    };
    let outcome = fields.parsed("outcome", ResourceOutcome::parse)?;
    let engine_release = flag(fields, "release", ENGINE)?;
    let path = match opt(fields, "path")? {
        Some(_) if op != ResourceOp::Attach => return Err(WireError::WrongType { field: "path" }),
        Some(node) => Some(node.string("path")?),
        None => None,
    };
    let items = match fields.opt("items") {
        Some(_) if op == ResourceOp::Start => return Err(WireError::WrongType { field: "items" }),
        Some(node) => Some(node.u64("items")?),
        None => None,
    };
    Ok(ResourceEvent {
        step,
        op,
        handle,
        reading,
        outcome,
        engine_release,
        path,
        items,
        detail: detail(fields)?,
    })
}

/// The readers that need the unit table: values are quantities in its units, quantities kept
/// as written, words, or values with `as`.
struct Reader<'u> {
    units: &'u UnitTable,
}

impl Reader<'_> {
    fn refused(&self, fields: &mut Fields<'_, '_>) -> Result<Refused, WireError> {
        let stage = fields.parsed("stage", RefusalStage::parse)?;
        let diagnostics = fields.objects("diagnostics", |fields| self.diagnostic(fields))?;
        let preflight = match opt(fields, "refusals")? {
            Some(node) => fields.each(node, "refusals", &mut |fields| {
                let kind = fields.string("kind")?;
                let subject = fields.string("subject")?;
                // The place is there whole or not at all (`hbs_record.md` 18.1).
                let placed = ["in", "line", "column", "range"]
                    .iter()
                    .any(|key| fields.opt(key).is_some());
                let place = if placed {
                    let input = digest(fields, "in")?;
                    let (position, range) = place(fields)?;
                    Some(RefusedPlace {
                        input,
                        position,
                        range,
                    })
                } else {
                    None
                };
                Ok(PreflightRefusal {
                    kind,
                    subject,
                    place,
                })
            })?,
            None => Vec::new(),
        };
        let session = if stage == RefusalStage::BenchSession {
            if !diagnostics.is_empty() || !preflight.is_empty() {
                return Err(WireError::WrongType { field: "stage" });
            }
            Some(fields.object("reason", |fields| {
                Ok(hbs_record::BenchRefusal {
                    kind: fields.parsed("kind", hbs_record::BenchRefusalKind::parse)?,
                    detail: fields.string("detail")?,
                })
            })?)
        } else {
            excluded(fields, "reason")?;
            None
        };
        Ok(Refused {
            session,
            stage,
            diagnostics,
            preflight,
        })
    }

    fn diagnostic(&self, fields: &mut Fields<'_, '_>) -> Result<RefusedDiagnostic, WireError> {
        let input = digest(fields, "in")?;
        let (position, range) = place(fields)?;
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
        // The data of the diagnostic (`hbs_record.md` 19.2): `profile` alone, `profile` with
        // `safe_order`, or `file` alone.
        let profile = fields.opt("profile").is_some();
        let safe_order = fields.opt("safe_order").is_some();
        let about = match (profile, safe_order) {
            (true, false) => {
                excluded(fields, "file")?;
                Some(RefusedAbout::Profile(name(fields, "profile")?))
            }
            (true, true) => {
                excluded(fields, "file")?;
                Some(RefusedAbout::SafeOrder {
                    profile: name(fields, "profile")?,
                    name: name(fields, "safe_order")?,
                })
            }
            (false, true) => return Err(WireError::Missing { field: "profile" }),
            (false, false) => match fields.opt("file") {
                Some(_) => Some(RefusedAbout::File(digest(fields, "file")?)),
                None => None,
            },
        };
        Ok(RefusedDiagnostic {
            input,
            position,
            range,
            severity,
            layer,
            kind,
            exceeded,
            about,
        })
    }

    fn enter(&self, fields: &mut Fields<'_, '_>) -> Result<Enter, WireError> {
        let step = step(fields)?;
        let scope = fields.parsed("scope", ScopeKind::parse)?;
        let title = fields.opt_string("title")?;
        let at = Nanos(fields.u64("at")?);
        let clock = fields.parsed("clock", ClockName::parse)?;
        let iter = match opt(fields, "iter")? {
            Some(_) if scope != ScopeKind::Iteration => {
                return Err(WireError::WrongType { field: "iter" });
            }
            Some(node) => {
                let path = fields.path_of("iter");
                Some(fields.open(node, "iter", path, |fields| {
                    let index = fields.u32("index")?;
                    let count = fields
                        .opt("count")
                        .map(|node| node.u32("count"))
                        .transpose()?;
                    let vars = fields.req("vars")?;
                    let vars = self.named_values(fields, vars, "vars")?;
                    Ok(IterInfo { index, count, vars })
                })?)
            }
            None => None,
        };
        Ok(Enter {
            step,
            scope,
            title,
            at,
            clock,
            iter,
        })
    }

    /// An object whose members are names chosen by the line (`args`, `vars`, `data`), each a
    /// value.
    fn named_values<'n, 'a>(
        &self,
        fields: &mut Fields<'n, 'a>,
        node: &'n Node<'a>,
        key: &'static str,
    ) -> Result<Vec<(Name, LineValue)>, WireError> {
        fields.named(node, key, |name, fields| {
            let name = Name::new(name).ok_or(WireError::WrongType { field: key })?;
            Ok((name, self.line_value(fields)?))
        })
    }

    fn manual(&self, f: &mut Fields<'_, '_>) -> Result<hbs_record::ManualEvent, WireError> {
        use hbs_record::{ManualEvent, ManualMember, ManualOutcome};
        let session = f.u64("session")?;
        let revision = f.u64("revision")?;
        let halted_token = f
            .opt("halted_token")
            .map(|v| v.u64("halted_token"))
            .transpose()?;
        if session == 0 || revision == 0 || halted_token == Some(0) {
            return Err(WireError::WrongType { field: "session" });
        }
        let role = name(f, "role")?;
        let member = match (f.opt("reading"), f.opt("verb")) {
            (Some(_), None) => ManualMember::Read(name(f, "reading")?),
            (None, Some(_)) => ManualMember::Verb(name(f, "verb")?),
            _ => return Err(WireError::WrongType { field: "verb" }),
        };
        let args = match opt(f, "args")? {
            Some(n) => self.named_values(f, n, "args")?,
            None => Vec::new(),
        };
        let effect = f.parsed("effect", EffectClass::parse)?;
        if matches!(member, ManualMember::Read(_)) && effect != EffectClass::Observe {
            return Err(WireError::WrongType { field: "effect" });
        }
        let at = Nanos(f.u64("at")?);
        let clock = f.parsed("clock", ClockName::parse)?;
        let outcome = match f.string("outcome")?.as_str() {
            "requested" => {
                not_refused(f)?;
                excluded(f, "detail")?;
                ManualOutcome::Requested
            }
            REFUSED => ManualOutcome::Refused(self.refusal(f)?),
            other => {
                not_refused(f)?;
                ManualOutcome::Issued {
                    outcome: LineOutcome::parse(other)
                        .ok_or(WireError::WrongType { field: "outcome" })?,
                    detail: detail(f)?,
                }
            }
        };
        let below_min = match opt(f, "below_min")? {
            Some(node) => f.each(node, "below_min", &mut |fields| self.limit_note(fields))?,
            None => Vec::new(),
        };
        Ok(ManualEvent {
            session,
            revision,
            halted_token,
            role,
            member,
            args,
            effect,
            below_min,
            at,
            clock,
            outcome,
        })
    }
    fn action(&self, fields: &mut Fields<'_, '_>) -> Result<ActionEvent, WireError> {
        let step = step(fields)?;
        let (role, verb) = joined(fields, "verb")?;
        let args = match opt(fields, "args")? {
            Some(node) => self.named_values(fields, node, "args")?,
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
            not_refused(fields)?;
            (ActionOutcome::Issued(issued), detail(fields)?)
        };
        let below_min = match opt(fields, "below_min")? {
            Some(node) => fields.each(node, "below_min", &mut |fields| self.limit_note(fields))?,
            None => Vec::new(),
        };
        let engine_release = flag(fields, "release", ENGINE)?;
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
            engine_release,
        })
    }

    /// The refusal of a refused action or read: `error`, and the member that error carries. A
    /// member another error carries is [`WireError::WrongType`], and so is a `detail` on any
    /// refusal but `effect_refused` (`hbs_wire.md` 8).
    fn refusal(&self, fields: &mut Fields<'_, '_>) -> Result<RefusalError, WireError> {
        let error = fields.string("error")?;
        let carries: &[&'static str] = match error.as_str() {
            "limit_refused" | "limit_unbound" | "arg_unfit" => &["refusal"],
            "precondition_unverified" => &["precondition"],
            "effect_refused" => &["detail"],
            "group_not_offered" => &["group"],
            "outside_region" => &["region"],
            "span_unavailable" => &["span"],
            "image_unavailable" => &["image"],
            "identity_mismatch" | "identity_unverified" => &["identity"],
            _ => return Err(WireError::WrongType { field: "error" }),
        };
        for member in REFUSAL_MEMBERS {
            if !carries.contains(&member) {
                excluded(fields, member)?;
            }
        }
        match error.as_str() {
            "limit_refused" => {
                let node = required(fields, "refusal")?;
                let entries =
                    fields.each(node, "refusal", &mut |fields| self.limit_refusal(fields))?;
                Ok(RefusalError::LimitRefused(entries))
            }
            "limit_unbound" => {
                let node = required(fields, "refusal")?;
                let notes = fields.each(node, "refusal", &mut |fields| {
                    Ok(UnboundNote {
                        limit_kind: name(fields, "limit_kind")?,
                        from: fields.string("from")?,
                    })
                })?;
                Ok(RefusalError::LimitUnbound(notes))
            }
            "arg_unfit" => {
                let node = required(fields, "refusal")?;
                let entries = fields.each(node, "refusal", &mut |fields| {
                    Ok(UnfitArg {
                        from: fields.string("from")?,
                        got: fields.object("got", |fields| self.line_value(fields))?,
                    })
                })?;
                Ok(RefusalError::ArgUnfit(entries))
            }
            "precondition_unverified" => {
                let node = required(fields, "precondition")?;
                let path = fields.path_of("precondition");
                fields.open(node, "precondition", path, |fields| {
                    Ok(RefusalError::PreconditionUnverified {
                        reading: name(fields, "reading")?,
                        cause: fields.parsed("cause", PreconditionCause::parse)?,
                    })
                })
            }
            "effect_refused" => {
                let node = required(fields, "detail")?;
                let path = fields.path_of("detail");
                fields.open(node, "detail", path, |fields| {
                    let effect = fields.parsed("kind", EffectClass::parse)?;
                    excluded(fields, "text")?;
                    Ok(RefusalError::EffectRefused { effect })
                })
            }
            "group_not_offered" => Ok(RefusalError::GroupNotOffered {
                group: name(fields, "group")?,
            }),
            "outside_region" => {
                let node = required(fields, "region")?;
                let notes = fields.each(node, "region", &mut |fields| {
                    let from = fields.string("from")?;
                    let first = fields.object("first", |fields| self.address(fields))?;
                    let last = fields.object("last", |fields| self.address(fields))?;
                    Ok(RegionNote {
                        from,
                        range: AddressRange { first, last },
                    })
                })?;
                Ok(RefusalError::OutsideRegion(notes))
            }
            "span_unavailable" => fields.object("span", |fields| {
                Ok(RefusalError::SpanUnavailable {
                    from: fields.string("from")?,
                    got: Box::new(fields.object("got", |fields| self.line_value(fields))?),
                    cause: fields.parsed("cause", hbs_record::WriteSpanCause::parse)?,
                })
            }),
            "image_unavailable" => fields.object("image", |fields| {
                let from = fields.string("from")?;
                let image = fields
                    .opt("name")
                    .map(|_| name(fields, "name"))
                    .transpose()?;
                Ok(RefusalError::ImageUnavailable {
                    from,
                    image,
                    cause: fields.parsed("cause", ImageCause::parse)?,
                })
            }),
            "identity_mismatch" => fields.object("identity", |fields| {
                let check = fields.u32("check")?;
                let field = name(fields, "field")?;
                let expected = fields.req("expected")?;
                let expected =
                    fields.each(expected, "expected", &mut |fields| self.line_value(fields))?;
                let got = fields.object("got", |fields| self.line_value(fields))?;
                Ok(RefusalError::IdentityMismatch(Box::new(IdentityNote {
                    check,
                    field,
                    expected,
                    got,
                })))
            }),
            _ => fields.object("identity", |fields| {
                Ok(RefusalError::IdentityUnverified {
                    check: fields.u32("check")?,
                    cause: fields.parsed("cause", IdentityCause::parse)?,
                })
            }),
        }
    }

    /// An address value: `{"value":"<decimal>","as":"address"}` (`hbs_record.md` 18.1).
    fn address(&self, fields: &mut Fields<'_, '_>) -> Result<u64, WireError> {
        match self.value_with_as(fields)? {
            LineValue::Known(Value::Address(address)) => Ok(address),
            _ => Err(WireError::WrongType { field: "as" }),
        }
    }

    /// One entry of a limit refusal: `rule` first, then the members of that rule. A member of
    /// another rule is not read, so it is reported as unknown.
    fn limit_refusal(&self, fields: &mut Fields<'_, '_>) -> Result<LimitRefusal, WireError> {
        let rule = fields.parsed("rule", LimitRule::parse)?;
        Ok(match rule {
            LimitRule::AboveMax => LimitRefusal::AboveMax(self.limit_note(fields)?),
            LimitRule::BelowRatingMin => LimitRefusal::BelowRatingMin(self.limit_note(fields)?),
            LimitRule::Negative => LimitRefusal::Negative {
                limit_kind: name(fields, "limit_kind")?,
                got: fields.object("got", |fields| self.line_quantity(fields))?,
                from: fields.string("from")?,
            },
            LimitRule::Incomparable => LimitRefusal::Incomparable {
                limit_kind: name(fields, "limit_kind")?,
                got: fields.object("got", |fields| self.line_value(fields))?,
                from: fields.string("from")?,
            },
        })
    }

    fn limit_note(&self, fields: &mut Fields<'_, '_>) -> Result<LineLimitNote, WireError> {
        Ok(LineLimitNote {
            limit: fields.string("limit")?,
            limit_kind: name(fields, "limit_kind")?,
            bound: fields.object("bound", |fields| self.line_quantity(fields))?,
            got: fields.object("got", |fields| self.line_quantity(fields))?,
            from: fields.string("from")?,
        })
    }

    /// The quantity of `value` and the symbol `symbol`: in the unit of that symbol in the
    /// record's unit table, or kept as written when the table does not hold the symbol
    /// (`hbs_wire.md` 8.1). An empty symbol is no symbol.
    fn quantity_of(&self, value: Decimal, symbol: String) -> Result<LineQuantity, WireError> {
        if symbol.is_empty() {
            return Err(WireError::WrongType { field: "unit" });
        }
        Ok(match self.units.lookup(&symbol) {
            Some(unit) => LineQuantity::Known(Quantity {
                value,
                unit: unit.clone(),
            }),
            None => LineQuantity::UnknownUnit(UnknownUnit { value, symbol }),
        })
    }

    /// A quantity: `value` and `unit`, both required.
    fn line_quantity(&self, fields: &mut Fields<'_, '_>) -> Result<LineQuantity, WireError> {
        let value = standard_decimal(fields, "value")?;
        let symbol = fields.string("unit")?;
        self.quantity_of(value, symbol)
    }

    /// A value: one with `as`, a quantity when `unit` is there, a word when neither is.
    fn line_value(&self, fields: &mut Fields<'_, '_>) -> Result<LineValue, WireError> {
        if fields.opt("as").is_some() {
            return self.value_with_as(fields);
        }
        match opt(fields, "unit")? {
            Some(unit) => {
                let symbol = unit.string("unit")?;
                let value = standard_decimal(fields, "value")?;
                Ok(match self.quantity_of(value, symbol)? {
                    LineQuantity::Known(quantity) => LineValue::Known(Value::Quantity(quantity)),
                    LineQuantity::UnknownUnit(kept) => LineValue::UnknownUnit(kept),
                })
            }
            None => {
                let word = fields.parsed("value", Name::new)?;
                Ok(LineValue::Known(Value::Word(word)))
            }
        }
    }

    /// A value with `as`, its number in the standard spelling (`hbs_record.md` 4.5). A value
    /// with `as` has no `unit`. A unit value whose symbol the record's unit table does not hold
    /// is kept as written (`LineValue::UnknownUnitValue`); an empty symbol names no unit.
    fn value_with_as(&self, fields: &mut Fields<'_, '_>) -> Result<LineValue, WireError> {
        let kind = fields.parsed("as", ValueKind::parse)?;
        excluded(fields, "unit")?;
        let node = fields.req("value")?;
        let scalar = match node.kind {
            Kind::String => Scalar::Text(node.string("value")?),
            Kind::Bool(flag) => Scalar::Bool(flag),
            _ => Scalar::Other,
        };
        match value::of_kind(kind, scalar, self.units, Grammar::Standard) {
            Ok(value) => Ok(LineValue::Known(value)),
            Err(KindFault::UnitUnknown(symbol)) if !symbol.is_empty() => {
                Ok(LineValue::UnknownUnitValue { symbol })
            }
            Err(KindFault::NotOfKind | KindFault::UnitUnknown(_)) => {
                Err(WireError::WrongType { field: "value" })
            }
        }
    }

    fn read(&self, fields: &mut Fields<'_, '_>) -> Result<ReadEvent, WireError> {
        let step = opt_step(fields)?;
        let (role, reading) = joined(fields, "reading")?;
        let args = match opt(fields, "args")? {
            Some(node) => self.named_values(fields, node, "args")?,
            None => Vec::new(),
        };
        let cause = fields.parsed("cause", ReadCause::parse)?;
        let t = span(fields, "t")?;
        let clock = clock(fields, t.is_some())?;
        let outcome = fields.string("outcome")?;
        if outcome == REFUSED {
            // A refused read was not sent: no time, no values, no detail of the other side
            // (`hbs_record.md` 18.1).
            if t.is_some() {
                return Err(WireError::WrongType { field: "t" });
            }
            excluded(fields, "values")?;
            let refusal = self.refusal(fields)?;
            return Ok(ReadEvent {
                step,
                role,
                reading,
                cause,
                t,
                clock,
                outcome: ActionOutcome::Refused(refusal),
                values: Vec::new(),
                detail: None,
                args,
            });
        }
        let outcome =
            LineOutcome::parse(&outcome).ok_or(WireError::WrongType { field: "outcome" })?;
        not_refused(fields)?;
        let values = match opt(fields, "values")? {
            Some(_) if outcome != LineOutcome::Done => {
                return Err(WireError::WrongType { field: "values" });
            }
            Some(node) => fields.named(node, "values", |key, fields| {
                Ok(ReadValue {
                    field: Name::new(key).ok_or(WireError::WrongType { field: "values" })?,
                    value: self.line_value(fields)?,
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
            args,
        })
    }

    fn verdict(&self, fields: &mut Fields<'_, '_>) -> Result<VerdictEvent, WireError> {
        let step = step(fields)?;
        let unrun = stage_three::optional(fields, "unrun", |fields| {
            Ok(hbs_record::UnrunPlan {
                planned_step: fields.object("planned_step", step_members)?,
                blocked_by: fields.object("blocked_by", step_members)?,
            })
        })?;
        let mode = fields.parsed("mode", Mode::parse)?;
        // Record version 6: the place of a line of an ordered expectation, from 1.
        let ordinal = fields
            .opt("ordinal")
            .map(|node| match node.u32("ordinal")? {
                0 => Err(WireError::WrongType { field: "ordinal" }),
                ordinal => Ok(ordinal),
            })
            .transpose()?;
        let window = span(fields, "window")?;
        let hold = fields
            .opt("hold")
            .map(|node| node.u64("hold"))
            .transpose()?;
        let evidence = opt(fields, "evidence")?
            .map(|node| read_interval(node, "evidence"))
            .transpose()?;
        let clock = clock(fields, window.is_some() || evidence.is_some())?;
        let value = match opt(fields, "value")? {
            Some(node) => {
                let path = fields.path_of("value");
                Some(fields.open(node, "value", path, |fields| self.line_value(fields))?)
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
        // Record version 6: how late an end read's request came after the slot's end.
        let read_late = fields
            .opt("read_late")
            .map(|node| node.u64("read_late"))
            .transpose()?;
        let through = fields
            .opt("through")
            .map(|node| node.u64("through").map(Nanos))
            .transpose()?;
        let kind = fields.parsed("verdict", VerdictKind::parse)?;
        let reason = opt(fields, "reason")?
            .map(|node| node.string("reason"))
            .transpose()?;
        let verdict = match Verdict::from_parts(kind, reason.as_deref()) {
            Some(verdict) => verdict,
            None if reason.is_none() => return Err(WireError::Missing { field: "reason" }),
            None => return Err(WireError::WrongType { field: "reason" }),
        };
        let notes = match opt(fields, "notes")? {
            Some(node) => node
                .items("notes")?
                .iter()
                .map(|note| {
                    VerdictNote::parse(&note.string("notes")?)
                        .ok_or(WireError::WrongType { field: "notes" })
                })
                .collect::<Result<Vec<_>, _>>()?,
            None => Vec::new(),
        };
        Ok(VerdictEvent {
            unrun,
            step,
            mode,
            ordinal,
            window,
            evidence,
            clock,
            value,
            origin,
            computed_from: computed_inputs(fields, "computed_from")?,
            samples,
            gap,
            read_late,
            verdict,
            hold,
            through,
            notes,
        })
    }

    fn stream(&self, fields: &mut Fields<'_, '_>) -> Result<StreamEvent, WireError> {
        let stream = stream_ref(fields)?;
        let seq = fields.u64("seq")?;
        let at = Nanos(fields.u64("at")?);
        let clock = fields.parsed("clock", ClockName::parse)?;
        let items = fields.objects("items", |fields| {
            // An item the host did not understand is its text alone (`hbs_record.md` 4.2).
            if fields.opt("raw").is_some() {
                return Ok(StreamItemLine::Raw(fields.string("raw")?));
            }
            let t = read_interval(fields.req("t")?, "t")?;
            let clock = fields.parsed("clock", ClockName::parse)?;
            let origin = fields.parsed("origin", Origin::parse)?;
            let data = fields.req("data")?;
            let data = self.named_values(fields, data, "data")?;
            Ok(StreamItemLine::Understood {
                t,
                clock,
                origin,
                data,
            })
        })?;
        let understood = through(fields, "through")?;
        let raw = through(fields, "through_raw")?;
        let through = match (understood, raw) {
            (Some(_), Some(_)) => {
                return Err(WireError::WrongType {
                    field: "through_raw",
                });
            }
            (Some((ns, clock)), None) => Some(LineThrough::Understood {
                ns,
                clock: ClockName::parse(&clock).ok_or(WireError::WrongType { field: "through" })?,
            }),
            (None, Some((ns, clock))) => Some(LineThrough::Raw { ns, clock }),
            (None, None) => None,
        };
        Ok(StreamEvent {
            unknown_fields: match opt(fields, "unknown_fields")? {
                Some(node) => fields.each(node, "unknown_fields", &mut |fields| {
                    Ok(hbs_record::UnknownMember {
                        path: fields.string("path")?,
                        raw: fields.string("raw")?,
                    })
                })?,
                None => Vec::new(),
            },

            stream,
            seq,
            at,
            clock,
            items,
            through,
        })
    }

    /// A `let` line: exactly one of `reading`, `command` and `from` (record version 2, FX-ENG4),
    /// and the origin, which only a copied name may lack.
    fn binding(&self, fields: &mut Fields<'_, '_>) -> Result<LetEvent, WireError> {
        let step = step(fields)?;
        let name = name(fields, "name")?;
        let source = let_source(fields)?;
        let value = fields.object("value", |fields| self.line_value(fields))?;
        let origin = fields
            .opt_string("origin")?
            .map(|word| Origin::parse(&word).ok_or(WireError::WrongType { field: "origin" }))
            .transpose()?;
        if origin.is_none() && !matches!(source, LetSource::From(_)) {
            return Err(WireError::Missing { field: "origin" });
        }
        let evidence = opt(fields, "evidence")?
            .map(|node| read_interval(node, "evidence"))
            .transpose()?;
        let clock = clock(fields, evidence.is_some())?;
        Ok(LetEvent {
            step,
            name,
            source,
            value,
            origin,
            computed_from: computed_inputs(fields, "computed_from")?,
            evidence,
            clock,
        })
    }
}

/// The inputs of a computed value (record version 5, ADR 0059): the member `key` (`from` of a
/// `command_value` line, `computed_from` of a `let` or verdict line), an array of `{arg, origin,
/// weak?}` in the order written, `[]` when the value rests on no input with an origin; `weak` has
/// the one spelling `not_known` (judgment J132 4). `None` when the line does not hold it. Where
/// it may stand is the fold's rule 4.
pub(crate) fn computed_inputs(
    fields: &mut Fields<'_, '_>,
    key: &'static str,
) -> Result<Option<Vec<ComputedInput>>, WireError> {
    let Some(node) = fields.opt(key) else {
        return Ok(None);
    };
    fields
        .each(node, key, &mut |fields| {
            Ok(ComputedInput {
                arg: name(fields, "arg")?,
                origin: fields.parsed("origin", Origin::parse)?,
                not_known: flag(fields, "weak", NOT_KNOWN)?,
            })
        })
        .map(Some)
}

/// Where a `let` took its value from: the one of `reading` (`<role>.<reading>`), `command`
/// (`id`, `output`) and `from` (a name) the line holds. None of them is a missing `reading`;
/// two of them make a line that is no line.
fn let_source(fields: &mut Fields<'_, '_>) -> Result<LetSource, WireError> {
    let reading = opt(fields, "reading")?.is_some();
    let command = opt(fields, "command")?.is_some();
    let from = opt(fields, "from")?.is_some();
    match (reading, command, from) {
        (true, false, false) => {
            let (role, reading) = joined(fields, "reading")?;
            Ok(LetSource::Reading { role, reading })
        }
        (false, true, false) => fields.object("command", |fields| {
            Ok(LetSource::Command {
                command: fields.string("id")?,
                output: name(fields, "output")?,
            })
        }),
        (false, false, true) => Ok(LetSource::From(name(fields, "from")?)),
        (false, false, false) => Err(WireError::Missing { field: "reading" }),
        (_, _, true) => Err(WireError::WrongType { field: "from" }),
        _ => Err(WireError::WrongType { field: "command" }),
    }
}

/// The members an error carries in a refused action or read (`hbs_record.md` 4.2, 18.1).
const REFUSAL_MEMBERS: [&str; 8] = [
    "span",
    "refusal",
    "precondition",
    "detail",
    "group",
    "region",
    "image",
    "identity",
];

/// The member `key` of a refusal, which its error carries.
fn required<'n, 'a>(
    fields: &mut Fields<'n, 'a>,
    key: &'static str,
) -> Result<&'n Node<'a>, WireError> {
    opt(fields, key)?.ok_or(WireError::Missing { field: key })
}

/// Fails when a line whose outcome is not `refused` holds what only a refusal carries: `error`
/// and the members of the errors.
fn not_refused(fields: &mut Fields<'_, '_>) -> Result<(), WireError> {
    excluded(fields, "error")?;
    REFUSAL_MEMBERS
        .iter()
        .filter(|member| **member != "detail")
        .try_for_each(|member| excluded(fields, member))
}

/// A watermark of an `event` line: `[ns, clock text]`.
fn through(
    fields: &mut Fields<'_, '_>,
    key: &'static str,
) -> Result<Option<(Nanos, String)>, WireError> {
    let Some(node) = fields.opt(key) else {
        return Ok(None);
    };
    match node.items(key)? {
        [ns, clock] => Ok(Some((Nanos(ns.u64(key)?), clock.string(key)?))),
        _ => Err(WireError::WrongType { field: key }),
    }
}
