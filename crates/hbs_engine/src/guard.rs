//! The guard: the one module that turns a call the engine wants to make into a [`CheckedCall`].
//!
//! The checks are in the description document (sections 6 and 16.11). The guard takes the
//! effect classes, the groups, the limit-bound parameters and fields, the `requires_fresh`
//! readings and the regions from the role's type in the registry and from the DUT profile, the
//! ratings and the groups from what the opened endpoint reported, and the image facts from
//! the runnable plan. It never takes them from the plan node: the node gives only the values
//! that are checked. A refused call makes no `CheckedCall`, so it has no serial and no
//! `Effect::Call`.
//!
//! No other module of the crate can build a `CheckedCall`: its field is private to this module.
//! A verb call goes through these steps here: [`admit`] (effect class and target, group,
//! bindings, argument values against their declared type and range and then the effective
//! limits, regions), the precondition reads ([`Admitted::next`] and [`Awaiting::judge`]), the
//! identity of a `destructive` call ([`identity`]), and the call itself, which
//! [`Admitted::next`] gives only once every earlier step passed. A read is a call of a level
//! reading of the role's type ([`read`]); it passes the group, the declared values and the
//! limits of its arguments too. A subscription passes the group check ([`subscription`]).

use std::cmp::Ordering;

use hbs_bench::{BoundSource, DutProfile, LimitLookup, RatingCheck, intersect};
use hbs_catalog::session::Session;
use hbs_catalog::{DeviceType, Param, ReadingClass, Verb, WriteSpan};
use hbs_plan::{ImageFact, ImageState};
use hbs_record::{
    IdentityCause, IdentityNote, ImageCause, LimitRefusal, PreconditionCause, RefusalError,
    RegionNote, UnboundNote, UnfitArg, WriteSpanCause,
};
use hbs_schema::{
    AddressRange, EffectClass, LimitNote, Name, Origin, Quantity, StepRef, Value, ValueType,
};

use crate::call::{CallCause, CallKind, CallParts, CallSerial};
use crate::judge::{self, Holds};
use crate::port::{CallReply, OpenedRole};
use crate::resources::{Received, SessionSerial};
use crate::value::Test;

/// A device call that passed the guard.
///
/// It has no public constructor, no `Clone`, no `Default` and no fixture. One checked call can
/// become one request, once: [`CheckedCall::into_parts`] consumes it.
///
/// Nothing outside the guard builds one:
///
/// ```compile_fail,E0451
/// fn forge(parts: hbs_engine::CallParts) -> hbs_engine::CheckedCall {
///     hbs_engine::CheckedCall { parts }
/// }
/// ```
///
/// It cannot be copied:
///
/// ```compile_fail,E0277
/// fn copy(call: &hbs_engine::CheckedCall) -> hbs_engine::CheckedCall {
///     Clone::clone(call)
/// }
/// ```
///
/// It cannot be made from nothing:
///
/// ```compile_fail,E0277
/// fn empty() -> hbs_engine::CheckedCall {
///     Default::default()
/// }
/// ```
///
/// And it is gone once its parts are taken:
///
/// ```compile_fail,E0382
/// fn twice(call: hbs_engine::CheckedCall) {
///     let _first = call.into_parts();
///     let _second = call.into_parts();
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct CheckedCall {
    parts: CallParts,
}

impl CheckedCall {
    /// Role used to choose the bound connection before the link consumes this call.
    pub fn role(&self) -> &Name {
        &self.parts.role
    }

    /// Identifies a call the host must report as not sent when durable recording failed.
    pub fn serial(&self) -> CallSerial {
        self.parts.serial
    }

    /// Distinguishes a guarded safety confirmation during recovery from an ordinary call.
    pub fn cause(&self) -> CallCause {
        self.parts.cause
    }

    /// The content of the call, for encoding. The call is used up.
    pub fn into_parts(self) -> CallParts {
        self.parts
    }

    /// Read-only call fields for engine bookkeeping and recovery encoding. They carry no authority to send.
    pub fn parts(&self) -> &CallParts {
        &self.parts
    }
}

/// A call that passed every check: it becomes a checked call once it has its serial. So a
/// call the guard refuses never takes a serial (description document, section 4.3).
#[derive(Clone, Debug)]
pub(crate) struct Cleared {
    role: Name,
    member: Name,
    kind: CallKind,
    args: Vec<(Name, Value)>,
    effect: EffectClass,
    cause: CallCause,
    step: Option<StepRef>,
}

impl Cleared {
    pub(crate) fn role(&self) -> &Name {
        &self.role
    }
    pub(crate) fn member(&self) -> &Name {
        &self.member
    }
    pub(crate) fn effect(&self) -> EffectClass {
        self.effect
    }

    /// The checked call, numbered.
    pub(crate) fn call(self, serial: CallSerial) -> CheckedCall {
        CheckedCall {
            parts: CallParts {
                serial,
                role: self.role,
                member: self.member,
                kind: self.kind,
                args: self.args,
                effect: self.effect,
                cause: self.cause,
                step: self.step,
            },
        }
    }
}

/// Why the guard gives no call.
#[derive(Debug)]
pub(crate) enum Refusal {
    /// The guard refuses the call. The action (or read) line records this error.
    Refused(RefusalError),
    /// The declarations do not describe the call: a parameter, a reading or a field the type
    /// does not have, or a verb whose side is not known. `Engine::new` refuses every plan with
    /// such a node, so a run it built does not meet one.
    Undeclared,
}

/// What the guard sees of one role when a call of it is made: its type, the profile, the
/// role's safe position word, what its endpoint reported, the image facts of the run.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ask<'a> {
    pub(crate) kind: &'a DeviceType,
    pub(crate) dut: &'a DutProfile,
    pub(crate) role: &'a Name,
    pub(crate) position: Option<&'a Name>,
    pub(crate) opened: &'a OpenedRole,
    pub(crate) images: &'a [ImageFact],
    pub(crate) access: Access,
    pub(crate) generation: u64,
}

/// Set only from the private session state; no public request can assert authority.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Access {
    pub(crate) requires_arming: bool,
    pub(crate) armed: bool,
    pub(crate) product_type: bool,
    pub(crate) safe_verified: bool,
}

/// A verb call that passed the checks before its reads (section 16.11, steps 1 to 5). Its
/// precondition reads come next (step 6), then its identity (step 7).
#[derive(Clone, Debug)]
pub(crate) struct Admitted {
    role: Name,
    /// The verb, or the declared session of a session's start or update.
    verb: Name,
    kind: CallKind,
    effect: EffectClass,
    args: Vec<(Name, Value)>,
    step: Option<StepRef>,
    /// The notes of the values below a minimum so far: the arguments, then the fields of the
    /// precondition reads that passed.
    below_min: Vec<LimitNote>,
    /// The verb's `requires_fresh` readings, in declared order.
    fresh: Vec<Name>,
    /// How many of them were read and passed.
    passed: usize,
    /// The identity of the run is still to be read before this call (a `destructive` call of a
    /// run whose identity is not verified yet).
    identify: bool,
    generation: u64,
}

/// A verb call whose precondition read of `reading` is outstanding.
#[derive(Clone, Debug)]
pub(crate) struct Awaiting {
    admitted: Admitted,
    reading: Name,
}

/// What an admitted verb call needs next.
#[derive(Debug)]
pub(crate) enum Next {
    /// The read of the next `requires_fresh` reading.
    Read(Cleared, Awaiting),
    /// The guard refused the read of this reading: the call is refused for it (section 16.11
    /// "읽기의 거부").
    ReadRefused(RefusalError, Name),
    /// The identity of the run, before the call (section 16.11 step 7).
    Identify(Admitted),
    /// The verb call itself, with every note of a value below a minimum.
    Send(Cleared, Vec<LimitNote>),
}

/// One value held against one effective limit (the table of section 6.1, step 3).
enum Held {
    Refused(LimitRefusal),
    Below(LimitNote),
    Within,
}

/// The limit a value is held against: the role's binding, narrowed by the rating the endpoint
/// reported for the limit kind (section 16.11 step 4).
struct Effective {
    max: Quantity,
    min: Option<Quantity>,
    rating_min: Option<Quantity>,
    /// The DUT limit writes its `min` below zero: a value below zero is held against the limit
    /// like any other (FR judgment D-25). A rating never makes it so.
    takes_negative: bool,
    /// The `limit` an `above_max` entry names: the binding's origin, or `rating` when the
    /// rating set the maximum.
    max_label: String,
    min_origin: Option<String>,
}

/// The effective limit of a role for one limit kind.
enum Limit {
    Bound(Box<Effective>),
    /// The binding and the rating cannot be compared: no effective limit can be found.
    Incomparable,
    Unbound,
}

/// The spelling of the limit an `above_max` names when the rating set the maximum.
const RATING: &str = "rating";

fn limit_of(ask: &Ask<'_>, limit_kind: &Name) -> Limit {
    let binding = match ask.dut.limit(ask.role, limit_kind) {
        LimitLookup::Bound(binding) => binding,
        LimitLookup::Unbound | LimitLookup::NoSuchRole => return Limit::Unbound,
    };
    let takes_negative = binding
        .min
        .as_ref()
        .is_some_and(|min| min.value.mantissa() < 0);
    let Some(rating) = ask
        .opened
        .ratings
        .iter()
        .find(|rating| rating.kind == *limit_kind)
    else {
        return Limit::Bound(Box::new(Effective {
            max: binding.max,
            min: binding.min,
            rating_min: None,
            takes_negative,
            max_label: binding.origin,
            min_origin: binding.min_origin,
        }));
    };
    match intersect(&binding, None, rating) {
        Ok(RatingCheck::Covered(effective)) => Limit::Bound(Box::new(Effective {
            max_label: match effective.max_from {
                BoundSource::Rating => RATING.to_owned(),
                BoundSource::Limit => effective.origin,
            },
            max: effective.max,
            min: effective.min,
            rating_min: effective.rating_min,
            takes_negative,
            min_origin: effective.min_origin,
        })),
        // No nominal is given, so `Short` cannot come; a kind that differs cannot either.
        Ok(RatingCheck::Short { .. }) | Err(_) => Limit::Incomparable,
    }
}

/// Whether a verb of this effect class may be called on this target (section 16.11, step 1).
/// The simulated target allows everything but `destructive` and `unguarded`; `unguarded` when
/// the profile's `allow_unguarded` names the verb of the role, `destructive` when the profile
/// declares `[identify]` (steps 5 and 7 look further).
fn allowed(ask: &Ask<'_>, effect: EffectClass, vendor: Option<&Name>, verb: &Name) -> bool {
    if ask.access.requires_arming
        && !ask.access.armed
        && !ask.access.safe_verified
        && effect != EffectClass::Observe
    {
        return false;
    }
    if ask.access.requires_arming
        && !ask.access.armed
        && !matches!(effect, EffectClass::Observe | EffectClass::DeEnergize)
    {
        return false;
    }
    match effect {
        EffectClass::Unguarded => ask.dut.allow_unguarded.iter().any(|entry| {
            entry.role == *ask.role && entry.vendor.as_ref() == vendor && entry.verb == *verb
        }),
        EffectClass::Destructive => !ask.dut.identify.is_empty(),
        _ => true,
    }
}

/// Step 2 of section 16.11: a member of a capability group is called (and subscribed) only when
/// the opened endpoint reported that group.
fn offered(ask: &Ask<'_>, group: Option<&Name>) -> Result<(), Refusal> {
    match group {
        Some(group) if !ask.opened.groups.contains(group) => {
            Err(Refusal::Refused(RefusalError::GroupNotOffered {
                group: group.clone(),
            }))
        }
        _ => Ok(()),
    }
}

/// What an address or an image argument writes to (step 5).
enum Target<'a> {
    Address(u64),
    /// The path the value writes; the `[image]` entry with that path names the image.
    Image(&'a str),
}

/// One argument of a call that writes to an address range, with where it comes from.
struct Write<'a> {
    param: &'a Name,
    from: String,
    to: Target<'a>,
}

/// A value that is not of its parameter's declared type.
struct NotOfType;

/// Whether `value` is of the declared type, and for an address or an image argument what it
/// writes to. This is the one place a value meets its type: a quantity of the declared
/// dimension, an integer, a truth value, a text, a word of the enumeration, bytes, an address, a
/// path (an image is a path), a role of the run's profile whose type has the declared name, a
/// unit. Every other pair, and a type this version does not know, is not of the type.
pub(crate) fn fits(dut: &DutProfile, declared: &ValueType, value: &Value) -> bool {
    of_type(dut, declared, value).is_ok()
}

fn of_type<'a>(
    dut: &DutProfile,
    declared: &ValueType,
    value: &'a Value,
) -> Result<Option<Target<'a>>, NotOfType> {
    match (declared, value) {
        (ValueType::Address, Value::Address(address)) => Ok(Some(Target::Address(*address))),
        (ValueType::Image, Value::Path(path)) => Ok(Some(Target::Image(path))),
        (ValueType::Quantity(dimension), Value::Quantity(quantity))
            if quantity.unit.dimension == *dimension =>
        {
            Ok(None)
        }
        (ValueType::Enum(words), Value::Word(word)) if words.contains(word) => Ok(None),
        (ValueType::Role(type_name), Value::Role(role))
            if dut
                .roles
                .iter()
                .any(|declared| declared.name == *role && declared.type_name == *type_name) =>
        {
            Ok(None)
        }
        (ValueType::Int, Value::Int(_))
        | (ValueType::Bool, Value::Bool(_))
        | (ValueType::Text, Value::Text(_))
        | (ValueType::Bytes, Value::Bytes(_))
        | (ValueType::Path, Value::Path(_))
        | (ValueType::Unit, Value::Unit(_)) => Ok(None),
        _ => Err(NotOfType),
    }
}

/// Whether `value` lies in the declared range, both ends inside. A value that cannot be held
/// against an end (another dimension, another kind of value) is not inside it.
pub(crate) fn in_range(value: &Value, range: Option<&(Value, Value)>) -> bool {
    let Some((low, high)) = range else {
        return true;
    };
    let order = |end: &Value| match (value, end) {
        (Value::Quantity(value), Value::Quantity(end)) => value.compare(end).ok(),
        (Value::Int(value), Value::Int(end)) => Some(value.cmp(end)),
        (Value::Address(value), Value::Address(end)) => Some(value.cmp(end)),
        _ => None,
    };
    matches!(
        (order(low), order(high)),
        (
            Some(Ordering::Greater | Ordering::Equal),
            Some(Ordering::Less | Ordering::Equal)
        )
    )
}

/// The first half of step 4 of section 16.11 (decision 47's C9): every argument's value is one
/// its parameter declares, of the declared type and inside the declared range
/// (`Param::range`). Every value sent is held so, whatever it came from: the value of a name
/// the run fills (`let`) is known only now, and a plan built against other declarations may
/// hold any value. Every argument whose value is not is listed, in argument order
/// (`arg_unfit`); none is clipped. The answer is what the address and image arguments write to
/// (step 5).
fn declared_values<'a>(
    ask: &Ask<'_>,
    params: &[Param],
    args: &'a [(Name, Value)],
) -> Result<Vec<Write<'a>>, Refusal> {
    let mut writes = Vec::new();
    let mut unfit = Vec::new();
    for (name, value) in args {
        let param = params
            .iter()
            .find(|param| param.name == *name)
            .ok_or(Refusal::Undeclared)?;
        let from = format!("arg:{}", name.as_str());
        match of_type(ask.dut, &param.value_type, value) {
            Ok(target) if in_range(value, param.range.as_ref()) => {
                if let Some(to) = target {
                    writes.push(Write {
                        param: name,
                        from,
                        to,
                    });
                }
            }
            _ => unfit.push(UnfitArg {
                from,
                got: value.clone().into(),
            }),
        }
    }
    if unfit.is_empty() {
        Ok(writes)
    } else {
        Err(Refusal::Refused(RefusalError::ArgUnfit(unfit)))
    }
}

/// The same classification is used for permit eligibility and call admission.
pub(crate) fn bench_effect(declared: EffectClass, untrusted: bool) -> EffectClass {
    if untrusted && !crate::session::power_effect(declared) {
        EffectClass::Energize
    } else {
        declared
    }
}

/// Steps 1 to 5 of section 16.11 for a call of `verb` of the role's type with `args` (the
/// values sent: as written, from the profile, the declared defaults, the run's names).
///
/// The first refusing step is the answer: the effect class on the target, the group the verb
/// belongs to, the bindings of every limit-bound argument (in argument order) and of every
/// limit-bound field of the `requires_fresh` readings (in declared order), the argument values
/// against their declared type and range, then against the effective limits, the regions of a
/// `destructive` call. `verified` says whether the identity of the run is verified already.
pub(crate) fn admit(
    ask: &Ask<'_>,
    verb: &Verb,
    vendor: Option<&Name>,
    args: &[(Name, Value)],
    step: Option<&StepRef>,
    verified: bool,
) -> Result<Admitted, Refusal> {
    let declared = ask
        .kind
        .effect_of(&verb.name, ask.position)
        .ok_or(Refusal::Undeclared)?;
    let effect = bench_effect(
        declared,
        ask.access.requires_arming && (!ask.access.product_type || vendor.is_some()),
    );
    let callee = Callee {
        name: &verb.name,
        kind: CallKind::Verb,
        group: verb.group.as_ref(),
        effect,
        params: &verb.params,
        fresh: &verb.requires_fresh,
        spans: &verb.spans,
    };
    admit_callee(ask, &callee, vendor, args, step, verified)
}

/// What an effect call calls, as its type declares it.
struct Callee<'a> {
    name: &'a Name,
    kind: CallKind,
    group: Option<&'a Name>,
    effect: EffectClass,
    params: &'a [Param],
    fresh: &'a [Name],
    spans: &'a [WriteSpan],
}

/// A session's start (`update`: its update) with `args`, under the name `serial` (ADR 0061,
/// `hbs_engine.md`, "P3-C2"): the checks of a verb of the session's effect class. A session of a
/// type the product does not define counts on a bench as one that energizes.
pub(crate) fn admit_session(
    ask: &Ask<'_>,
    session: &Session,
    (serial, update): (SessionSerial, bool),
    args: &[(Name, Value)],
    step: &StepRef,
    verified: bool,
) -> Result<Admitted, Refusal> {
    let callee = Callee {
        name: &session.name,
        kind: if update {
            CallKind::SessionUpdate(serial)
        } else {
            CallKind::SessionStart(serial)
        },
        group: session.group.as_ref(),
        effect: bench_effect(
            session.effect,
            ask.access.requires_arming && !ask.access.product_type,
        ),
        params: &session.params,
        fresh: &[],
        spans: &[],
    };
    // An update changes the arguments the session declares in `update`, and no others.
    if update && args.iter().any(|(name, _)| !session.update.contains(name)) {
        return Err(Refusal::Undeclared);
    }
    admit_callee(ask, &callee, None, args, Some(step), verified)
}

/// A read of the fields of the session `serial`: a call of class `observe`.
pub(crate) fn session_read(
    ask: &Ask<'_>,
    session: &Session,
    serial: SessionSerial,
    cause: CallCause,
    step: Option<StepRef>,
) -> Result<Cleared, Refusal> {
    offered(ask, session.group.as_ref())?;
    Ok(Cleared {
        role: ask.role.clone(),
        member: session.name.clone(),
        kind: CallKind::SessionRead(serial),
        args: Vec::new(),
        effect: EffectClass::Observe,
        cause,
        step,
    })
}

/// The stop of the session `serial`: the safe side, which no effect class refuses. Its group was
/// held when it started.
pub(crate) fn session_stop(
    ask: &Ask<'_>,
    session: &Session,
    serial: SessionSerial,
    step: Option<StepRef>,
) -> Cleared {
    Cleared {
        role: ask.role.clone(),
        member: session.name.clone(),
        kind: CallKind::SessionStop(serial),
        args: Vec::new(),
        effect: EffectClass::DeEnergize,
        cause: CallCause::Line,
        step,
    }
}

/// The steps of [`admit`] once the effect class of the call is known.
fn admit_callee(
    ask: &Ask<'_>,
    callee: &Callee<'_>,
    vendor: Option<&Name>,
    args: &[(Name, Value)],
    step: Option<&StepRef>,
    verified: bool,
) -> Result<Admitted, Refusal> {
    let effect = callee.effect;
    if !allowed(ask, effect, vendor, callee.name) {
        return Err(Refusal::Refused(RefusalError::EffectRefused { effect }));
    }
    offered(ask, callee.group)?;
    let mut unbound = Vec::new();
    let mut held = Vec::new();
    for (name, value) in args {
        let param = callee
            .params
            .iter()
            .find(|param| param.name == *name)
            .ok_or(Refusal::Undeclared)?;
        let Some(limit_kind) = &param.limit else {
            continue;
        };
        let from = format!("arg:{}", name.as_str());
        match limit_of(ask, limit_kind) {
            Limit::Unbound => unbound.push(UnboundNote {
                limit_kind: limit_kind.clone(),
                from,
            }),
            limit => held.push((value, limit_kind, limit, from)),
        }
    }
    for reading in callee.fresh {
        let declared = ask.kind.reading(reading).ok_or(Refusal::Undeclared)?;
        for field in &declared.fields {
            let Some(limit_kind) = &field.limit else {
                continue;
            };
            if matches!(limit_of(ask, limit_kind), Limit::Unbound) {
                unbound.push(UnboundNote {
                    limit_kind: limit_kind.clone(),
                    from: field_source(ask.role, reading, &field.name),
                });
            }
        }
    }
    if !unbound.is_empty() {
        return Err(Refusal::Refused(RefusalError::LimitUnbound(unbound)));
    }
    let writes = declared_values(ask, callee.params, args)?;
    let mut refusals = Vec::new();
    let mut below_min = Vec::new();
    for (value, limit_kind, limit, from) in held {
        match hold(value, limit_kind, &limit, from) {
            Held::Refused(refusal) => refusals.push(refusal),
            Held::Below(note) => below_min.push(note),
            Held::Within => {}
        }
    }
    if !refusals.is_empty() {
        return Err(Refusal::Refused(RefusalError::LimitRefused(refusals)));
    }
    if effect == EffectClass::Destructive {
        regions(ask, callee.spans, &writes)?;
    }
    Ok(Admitted {
        generation: ask.generation,
        role: ask.role.clone(),
        verb: callee.name.clone(),
        kind: callee.kind,
        effect,
        args: args.to_vec(),
        step: step.cloned(),
        below_min,
        fresh: callee.fresh.to_vec(),
        passed: 0,
        identify: effect == EffectClass::Destructive && !verified,
    })
}

/// Step 5 of section 16.11: every `address` argument, and every segment of every `image`
/// argument, lies wholly inside one of the role's flash regions. An image argument names the
/// first `[image]` entry of the profile whose written path is the value, and that entry's fact
/// of the run must be `Present` with at least one segment (`no_segments` otherwise: a check
/// over no segment shows nothing inside, fail-closed). A role without regions holds no
/// address and no segment, so every such argument is refused. `writes` are what the address
/// and image arguments write to, their values of their declared types ([`declared_values`]):
/// an argument of another type writes nothing a region bounds.
fn regions(ask: &Ask<'_>, spans: &[WriteSpan], writes: &[Write<'_>]) -> Result<(), Refusal> {
    let regions: &[AddressRange] = ask
        .dut
        .roles
        .iter()
        .find(|role| role.name == *ask.role)
        .map_or(&[], |role| role.flash_regions.as_slice());
    let inside = |range: &AddressRange| {
        regions
            .iter()
            .any(|region| region.first <= range.first && range.last <= region.last)
    };
    let mut outside = Vec::new();
    for Write { param, from, to } in writes {
        match to {
            Target::Address(address) => {
                let unknown = |cause| {
                    Refusal::Refused(RefusalError::SpanUnavailable {
                        from: from.clone(),
                        got: Box::new(Value::Address(*address).into()),
                        cause,
                    })
                };
                let span = spans
                    .iter()
                    .find(|span| span.param == **param)
                    .ok_or_else(|| unknown(WriteSpanCause::Missing))?;
                let tail = span
                    .bytes
                    .checked_sub(1)
                    .ok_or_else(|| unknown(WriteSpanCause::Zero))?;
                let last = address
                    .checked_add(tail)
                    .ok_or_else(|| unknown(WriteSpanCause::Overflow))?;
                let range = AddressRange {
                    first: *address,
                    last,
                };
                if !inside(&range) {
                    outside.push(RegionNote {
                        from: from.clone(),
                        range,
                    });
                }
            }
            Target::Image(path) => {
                let unavailable = |image: Option<Name>, cause| {
                    Err(Refusal::Refused(RefusalError::ImageUnavailable {
                        from: from.clone(),
                        image,
                        cause,
                    }))
                };
                let Some(entry) = ask
                    .dut
                    .images
                    .iter()
                    .find(|entry| entry.path.value == *path)
                else {
                    return unavailable(None, ImageCause::NoEntry);
                };
                let fact = ask.images.iter().find(|fact| fact.name == entry.name);
                let segments = match fact.map(|fact| &fact.state) {
                    Some(ImageState::Present { segments, .. }) => segments,
                    Some(ImageState::Unreadable { .. }) => {
                        return unavailable(Some(entry.name.clone()), ImageCause::Unreadable);
                    }
                    // A missing file, and an entry the run holds no fact for: not present.
                    _ => return unavailable(Some(entry.name.clone()), ImageCause::Missing),
                };
                // An image without a segment shows nothing inside a region: the check does not
                // pass by having nothing to hold (fail-closed). A load of it may still write
                // (erase) what the declarations do not say.
                if segments.is_empty() {
                    return unavailable(Some(entry.name.clone()), ImageCause::NoSegments);
                }
                for segment in segments {
                    if !inside(segment) {
                        outside.push(RegionNote {
                            from: from.clone(),
                            range: *segment,
                        });
                    }
                }
            }
        }
    }
    if outside.is_empty() {
        Ok(())
    } else {
        Err(Refusal::Refused(RefusalError::OutsideRegion(outside)))
    }
}

/// A read of `reading` of the role's type with `args`: a call of class `observe`. The guard
/// sees that it is a level reading of the type, that its group (if any) was offered, that every
/// argument's value is one its parameter declares, and holds its limit-bound arguments against
/// the role's limits (section 16.11, "읽기 호출").
pub(crate) fn read(
    ask: &Ask<'_>,
    reading: &Name,
    args: &[(Name, Value)],
    cause: CallCause,
    step: Option<StepRef>,
) -> Result<Cleared, Refusal> {
    let declared = ask.kind.reading(reading).ok_or(Refusal::Undeclared)?;
    if declared.class != ReadingClass::Level {
        return Err(Refusal::Undeclared);
    }
    offered(ask, declared.group.as_ref())?;
    let mut unbound = Vec::new();
    let mut refusals = Vec::new();
    for (name, value) in args {
        let param = declared
            .params
            .iter()
            .find(|param| param.name == *name)
            .ok_or(Refusal::Undeclared)?;
        let Some(limit_kind) = &param.limit else {
            continue;
        };
        let from = format!("arg:{}", name.as_str());
        match limit_of(ask, limit_kind) {
            Limit::Unbound => unbound.push(UnboundNote {
                limit_kind: limit_kind.clone(),
                from,
            }),
            limit => {
                if let Held::Refused(refusal) = hold(value, limit_kind, &limit, from) {
                    refusals.push(refusal);
                }
            }
        }
    }
    if !unbound.is_empty() {
        return Err(Refusal::Refused(RefusalError::LimitUnbound(unbound)));
    }
    // A read writes nothing: an address it is given is read, so no region bounds it.
    declared_values(ask, &declared.params, args)?;
    if !refusals.is_empty() {
        return Err(Refusal::Refused(RefusalError::LimitRefused(refusals)));
    }
    Ok(Cleared {
        role: ask.role.clone(),
        member: declared.name.clone(),
        kind: CallKind::Reading,
        args: args.to_vec(),
        effect: EffectClass::Observe,
        cause,
        step,
    })
}

/// A subscription of `member`, an event reading or a stream of the role's type (section 16.11
/// "읽기 호출", decision 47's C5): it passes the group check of step 2 as a call does, so a
/// member of a group the opened endpoint did not report is not subscribed
/// (`group_not_offered`). A subscription is no call: it has no `CheckedCall`.
pub(crate) fn subscription(ask: &Ask<'_>, member: &Name) -> Result<(), Refusal> {
    let group = match (ask.kind.reading(member), ask.kind.stream(member)) {
        (Some(reading), _) => reading.group.as_ref(),
        (None, Some(stream)) => stream.group.as_ref(),
        (None, None) => return Err(Refusal::Undeclared),
    };
    offered(ask, group)
}

/// Only the private arming sequencer uses this entry, with parameters it selected from
/// declarations and limits. It grants no exception to a user-authored action.
pub(crate) fn arming(
    ask: &Ask<'_>,
    verb: &Verb,
    args: &[(Name, Value)],
) -> Result<Cleared, Refusal> {
    if ask.access.requires_arming && !ask.access.product_type {
        return Err(Refusal::Refused(RefusalError::EffectRefused {
            effect: EffectClass::Energize,
        }));
    }
    // Only a verb of a group whose type declares what it protects (judgment D-26): the group's
    // name means nothing.
    if !verb
        .group
        .as_ref()
        .is_some_and(|group| ask.kind.protects(group).is_some())
        || ask.kind.effect_of(&verb.name, ask.position) != Some(EffectClass::Setpoint)
        || !verb.requires_fresh.is_empty()
        || args.len() != verb.params.len()
        || verb
            .params
            .iter()
            .any(|p| args.iter().filter(|(name, _)| *name == p.name).count() != 1)
    {
        return Err(Refusal::Undeclared);
    }
    offered(ask, verb.group.as_ref())?;
    declared_values(ask, &verb.params, args)?;
    for (name, value) in args {
        let param = verb
            .params
            .iter()
            .find(|p| p.name == *name)
            .ok_or(Refusal::Undeclared)?;
        if let Some(kind) = &param.limit {
            let limit = limit_of(ask, kind);
            if matches!(limit, Limit::Unbound) {
                return Err(Refusal::Refused(RefusalError::LimitUnbound(vec![
                    UnboundNote {
                        limit_kind: kind.clone(),
                        from: format!("arg:{}", name.as_str()),
                    },
                ])));
            }
            if let Held::Refused(error) =
                hold(value, kind, &limit, format!("arg:{}", name.as_str()))
            {
                return Err(Refusal::Refused(RefusalError::LimitRefused(vec![error])));
            }
        }
    }
    Ok(Cleared {
        role: ask.role.clone(),
        member: verb.name.clone(),
        kind: CallKind::Verb,
        args: args.to_vec(),
        effect: EffectClass::Setpoint,
        cause: CallCause::Arming,
        step: None,
    })
}

impl Admitted {
    pub(crate) fn effect(&self) -> EffectClass {
        self.effect
    }

    /// The identity was verified: the call needs it no more.
    pub(crate) fn verified(mut self) -> Admitted {
        self.identify = false;
        self
    }

    /// The next call of this verb call: the read of the next `requires_fresh` reading, the
    /// identity of the run, or the verb call once every earlier step passed.
    pub(crate) fn next(mut self, ask: &Ask<'_>) -> Result<Next, Refusal> {
        if !allowed(ask, self.effect, None, &self.verb) {
            return Err(Refusal::Refused(RefusalError::EffectRefused {
                effect: self.effect,
            }));
        }
        if self.generation != ask.generation {
            self.generation = ask.generation;
            self.passed = 0;
            self.identify = self.effect == EffectClass::Destructive;
        }
        if let Some(reading) = self.fresh.get(self.passed).cloned() {
            let step = self.step.clone();
            return match read(ask, &reading, &[], CallCause::Precondition, step) {
                Ok(cleared) => Ok(Next::Read(
                    cleared,
                    Awaiting {
                        admitted: self,
                        reading,
                    },
                )),
                Err(Refusal::Refused(error)) => Ok(Next::ReadRefused(error, reading)),
                Err(Refusal::Undeclared) => Err(Refusal::Undeclared),
            };
        }
        if self.identify {
            return Ok(Next::Identify(self));
        }
        Ok(Next::Send(
            Cleared {
                role: self.role,
                member: self.verb,
                kind: self.kind,
                args: self.args,
                effect: self.effect,
                cause: if self.step.is_some() {
                    CallCause::Line
                } else {
                    CallCause::Manual
                },
                step: self.step,
            },
            self.below_min,
        ))
    }
}

impl Awaiting {
    /// The reading whose read is outstanding.
    pub(crate) fn reading(&self) -> &Name {
        &self.reading
    }

    /// Judges the answer to the precondition read (section 6.2, with the effective limits of
    /// section 16.11 step 6).
    ///
    /// A read that did not end `done` refuses with its cause. A `done` read is looked at field
    /// by field, the limit-bound fields in declared order, and the first problem refuses: the
    /// field is missing, its value is not a quantity of the dimension the field declares, its
    /// origin is not the one the reading declares (an aggregate that lost samples is taken for a
    /// weaker one). When every field can be used, each value is
    /// held against the role's effective limit as an argument is: every refused field is
    /// listed, and a field below its minimum is noted for the action line.
    pub(crate) fn judge(self, ask: &Ask<'_>, received: &Received) -> Result<Admitted, Refusal> {
        if self.admitted.generation != ask.generation {
            let mut admitted = self.admitted;
            admitted.generation = ask.generation;
            admitted.passed = 0;
            admitted.identify = admitted.effect == EffectClass::Destructive;
            return Ok(admitted);
        }
        let unverified = |cause| {
            Err(Refusal::Refused(RefusalError::PreconditionUnverified {
                reading: self.reading.clone(),
                cause,
            }))
        };
        let values = match &received.reply {
            CallReply::Done { values } | CallReply::Aggregate { values, .. } => values,
            CallReply::Failed { .. } => return unverified(PreconditionCause::ReadFailed),
            CallReply::DeviceRejected { .. } | CallReply::AdapterRejected { .. } => {
                return unverified(PreconditionCause::ReadRejected);
            }
            CallReply::NotSent { .. } => return unverified(PreconditionCause::ReadNotSent),
            // A session's answer answers no reading.
            CallReply::Unknown { .. } | CallReply::Session { .. } => {
                return unverified(PreconditionCause::ReadUnknown);
            }
        };
        let declared = ask.kind.reading(&self.reading).ok_or(Refusal::Undeclared)?;
        let mut limited = Vec::new();
        for field in &declared.fields {
            let Some(limit_kind) = &field.limit else {
                continue;
            };
            let Some(seen) = values.iter().find(|value| value.name == field.name) else {
                return unverified(PreconditionCause::FieldMissing);
            };
            let readable = match (&seen.value, &field.unit) {
                (Value::Quantity(quantity), Some(unit)) => {
                    quantity.unit.dimension == unit.dimension
                }
                _ => false,
            };
            if !readable {
                return unverified(PreconditionCause::ValueUnreadable);
            }
            if received.lost || seen.origin != declared.origin {
                return unverified(PreconditionCause::OriginLowered);
            }
            limited.push((&seen.value, limit_kind, &field.name));
        }
        let Awaiting {
            mut admitted,
            reading,
        } = self;
        let mut refusals = Vec::new();
        let mut below_min = Vec::new();
        for (value, limit_kind, field) in limited {
            let from = field_source(&admitted.role, &reading, field);
            match limit_of(ask, limit_kind) {
                // `admit` saw the binding in the same profile; a role without one is refused
                // as unbound, never held against nothing.
                Limit::Unbound => {
                    return Err(Refusal::Refused(RefusalError::LimitUnbound(vec![
                        UnboundNote {
                            limit_kind: limit_kind.clone(),
                            from,
                        },
                    ])));
                }
                limit => match hold(value, limit_kind, &limit, from) {
                    Held::Refused(refusal) => refusals.push(refusal),
                    Held::Below(note) => below_min.push(note),
                    Held::Within => {}
                },
            }
        }
        if !refusals.is_empty() {
            return Err(Refusal::Refused(RefusalError::LimitRefused(refusals)));
        }
        admitted.below_min.extend(below_min);
        admitted.passed += 1;
        Ok(admitted)
    }

    /// The precondition read was refused by the guard (section 16.11, "읽기의 거부"): the call
    /// is refused with the cause `read_refused`.
    pub(crate) fn refused(reading: Name) -> RefusalError {
        RefusalError::PreconditionUnverified {
            reading,
            cause: PreconditionCause::ReadRefused,
        }
    }
}

/// One condition of the profile's `[identify]`, bound (section 16.11 "조건의 묶음"): the
/// level reading of a role of the plan it reads, with its arguments (as written, then the
/// declared defaults), the field, the test with its values bound, what the reading declares.
#[derive(Clone, Debug)]
pub(crate) struct IdentityCheck {
    pub(crate) role: Name,
    pub(crate) reading: Name,
    pub(crate) field: Name,
    pub(crate) args: Vec<(Name, Value)>,
    pub(crate) test: Test,
    pub(crate) origin: Origin,
    pub(crate) not_known: Vec<Name>,
}

/// What one identity read gave.
#[derive(Clone, Debug)]
pub(crate) enum IdentityRead {
    Answered(Received),
    /// The guard refused the read.
    Refused,
}

/// The answer of the identity of the run (section 16.11 step 7).
#[derive(Clone, Debug)]
pub(crate) enum Identity {
    Verified,
    /// A condition read the declared origin and does not hold: the first such, with its two
    /// values.
    Mismatch(IdentityNote),
    /// No condition is wrong and one could not show a match: the first such, with its cause.
    Unverified {
        check: u32,
        cause: IdentityCause,
    },
    /// The profile declares conditions the run did not bind, or a bound condition was not
    /// read: nothing showed the identity, so it is not verified (fail-closed, section 16.11
    /// step 7). `Engine::new` binds every condition of a plan that holds a call that needs the
    /// identity, so a run does not meet this.
    Unbound,
}

/// Sorts every condition into match, mismatch or "could not show", and answers in this order:
/// any mismatch, else anything that could not show, else verified. `declared` is the number of
/// the profile's `[identify]` conditions: an identity of fewer bound conditions, or of fewer
/// reads than conditions, is [`Identity::Unbound`], never verified (an empty list of
/// conditions shows no match).
pub(crate) fn identity(
    declared: usize,
    checks: &[IdentityCheck],
    reads: &[IdentityRead],
) -> Identity {
    if declared == 0 || checks.len() != declared || reads.len() != checks.len() {
        return Identity::Unbound;
    }
    let mut unverified = None;
    for (index, (check, read)) in checks.iter().zip(reads).enumerate() {
        let place = u32::try_from(index + 1).unwrap_or(u32::MAX);
        let cause = match read {
            IdentityRead::Refused => Some(IdentityCause::ReadRefused),
            IdentityRead::Answered(received) => match &received.reply {
                CallReply::Done { .. } | CallReply::Aggregate { .. } => None,
                CallReply::Failed { .. } => Some(IdentityCause::ReadFailed),
                CallReply::DeviceRejected { .. } | CallReply::AdapterRejected { .. } => {
                    Some(IdentityCause::ReadRejected)
                }
                CallReply::NotSent { .. } => Some(IdentityCause::ReadNotSent),
                // A session's answer answers no reading.
                CallReply::Unknown { .. } | CallReply::Session { .. } => {
                    Some(IdentityCause::ReadUnknown)
                }
            },
        };
        let shown = match (cause, read) {
            (Some(cause), _) => Err(cause),
            (None, IdentityRead::Answered(received)) => {
                match judge::field(&received.reply, &check.field) {
                    None => Err(IdentityCause::FieldMissing),
                    Some(seen) if judge::not_known(&seen.value, &check.not_known) => {
                        Err(IdentityCause::NotKnown)
                    }
                    // Only the declared origin shows a match: a weaker one cannot, nor can an
                    // aggregate that lost samples.
                    Some(seen) if received.lost || seen.origin != check.origin => {
                        Err(IdentityCause::OriginWeak)
                    }
                    Some(seen) => match judge::holds(&check.test, &seen.value) {
                        Holds::Yes => Ok(None),
                        Holds::No => Ok(Some(seen.value.clone())),
                        Holds::Incomparable => Err(IdentityCause::ValueUnreadable),
                    },
                }
            }
            (None, IdentityRead::Refused) => Err(IdentityCause::ReadRefused),
        };
        match shown {
            Ok(None) => {}
            Ok(Some(got)) => {
                return Identity::Mismatch(IdentityNote {
                    check: place,
                    field: check.field.clone(),
                    expected: check.test.operands().into_iter().map(Into::into).collect(),
                    got: got.into(),
                });
            }
            Err(cause) => {
                if unverified.is_none() {
                    unverified = Some((place, cause));
                }
            }
        }
    }
    match unverified {
        Some((check, cause)) => Identity::Unverified { check, cause },
        None => Identity::Verified,
    }
}

/// One value against the role's effective limit of one limit kind; the first rule of the
/// table that fits is the answer: not comparable with the maximum or the minimum (or no
/// effective limit can be found), below zero (unless the DUT limit writes its `min` below zero,
/// FR judgment D-25), above the maximum, below the minimum (allowed and noted). `got` is the
/// value as given, unconverted.
fn hold(value: &Value, limit_kind: &Name, limit: &Limit, from: String) -> Held {
    let incomparable = |from| {
        Held::Refused(LimitRefusal::Incomparable {
            limit_kind: limit_kind.clone(),
            got: value.clone().into(),
            from,
        })
    };
    let Limit::Bound(limit) = limit else {
        return incomparable(from);
    };
    let Value::Quantity(got) = value else {
        return incomparable(from);
    };
    let to_max = got.compare(&limit.max);
    let to_min = limit.min.as_ref().map(|min| got.compare(min)).transpose();
    let to_rating = limit
        .rating_min
        .as_ref()
        .map(|min| got.compare(min))
        .transpose();
    let (Ok(to_max), Ok(to_min), Ok(to_rating)) = (to_max, to_min, to_rating) else {
        return incomparable(from);
    };
    if got.value.mantissa() < 0 && !limit.takes_negative {
        return Held::Refused(LimitRefusal::Negative {
            limit_kind: limit_kind.clone(),
            got: got.clone().into(),
            from,
        });
    }
    if to_max == Ordering::Greater {
        return Held::Refused(LimitRefusal::AboveMax(
            LimitNote {
                limit: limit.max_label.clone(),
                limit_kind: limit_kind.clone(),
                bound: limit.max.clone(),
                got: got.clone(),
                from,
            }
            .into(),
        ));
    }
    if let (Some(Ordering::Less), Some(bound)) = (to_rating, &limit.rating_min) {
        return Held::Refused(LimitRefusal::BelowRatingMin(
            LimitNote {
                limit: RATING.to_owned(),
                limit_kind: limit_kind.clone(),
                bound: bound.clone(),
                got: got.clone(),
                from,
            }
            .into(),
        ));
    }
    // A minimum comes with the profile path that set it; a limit without that path names no
    // limit to note against.
    match (to_min, &limit.min, &limit.min_origin) {
        (Some(Ordering::Less), Some(min), Some(min_origin)) => Held::Below(LimitNote {
            limit: min_origin.clone(),
            limit_kind: limit_kind.clone(),
            bound: min.clone(),
            got: got.clone(),
            from,
        }),
        _ => Held::Within,
    }
}

/// Where a read-back value comes from: `<role>.<reading>.<field>`.
fn field_source(role: &Name, reading: &Name, field: &Name) -> String {
    format!("{}.{}.{}", role.as_str(), reading.as_str(), field.as_str())
}

/// Owns one connection and its recovery confirmation serials for the connection's lifetime.
/// The connection is moved in; callers can neither take it back nor reset its sequence.
/// A detached description of a recovery read gives no authority to submit an ordinary call.
///
/// ```compile_fail,E0382
/// fn twice<C>(connection: C) {
///     let first = hbs_engine::RecoverySession::bind(connection);
///     let second = hbs_engine::RecoverySession::bind(connection);
/// }
/// ```
pub struct RecoverySession<C> {
    connection: C,
    issued: u64,
}

impl<C> RecoverySession<C> {
    pub fn bind(connection: C) -> Self {
        Self {
            connection,
            issued: 0,
        }
    }

    pub fn connection(&self) -> &C {
        &self.connection
    }

    /// Lends one guarded read to the caller for encoding. Its authority cannot leave this call.
    pub fn with_confirmation<T>(
        &mut self,
        confirmation: &RecoveryConfirmation<'_>,
        encode: impl FnOnce(&CheckedCall) -> T,
    ) -> Option<T> {
        self.issued = self.issued.checked_add(1)?;
        Some(encode(&confirmation.call(CallSerial(self.issued))))
    }
}

/// A declared, argument-free confirmation of a previously stored safe position.
/// Construction checks the type, the saved targets and the groups the endpoint actually offers.
pub struct RecoveryConfirmation<'a> {
    role: Name,
    kind: &'a DeviceType,
    reading: &'a hbs_catalog::Reading,
    field: &'a hbs_catalog::ReadingField,
    test: Test,
}
impl<'a> RecoveryConfirmation<'a> {
    pub fn for_plan(
        role: &Name,
        kind: &'a DeviceType,
        position: Option<&Name>,
        targets: &[&Name],
        groups: &[Name],
        units: &hbs_schema::UnitTable,
    ) -> Result<Option<Self>, crate::EngineError> {
        use hbs_catalog::SafeLookup;
        let invalid = || {
            crate::run::unexpected(
                "stored safety action or confirmation does not match the current endpoint declaration",
            )
        };
        for target in targets {
            let verb = kind.verb(target).ok_or_else(invalid)?;
            if !verb.params.is_empty()
                || kind.effect_of(target, position) != Some(EffectClass::DeEnergize)
                || verb.group.as_ref().is_some_and(|g| !groups.contains(g))
            {
                return Err(invalid());
            }
        }
        let safe = match kind.safe_for(position) {
            SafeLookup::Reach(state) if targets.contains(&&state.verb) => state,
            SafeLookup::NoneDeclared | SafeLookup::Nothing => return Ok(None),
            _ => return Err(invalid()),
        };
        Self::from_condition(role, kind, safe, groups, units)
    }

    /// A bus-on open may fail before a plan exists. Only its declared confirmation reading
    /// may be issued during recovery of that durable open intention.
    pub fn for_open_position(
        role: &Name,
        kind: &'a DeviceType,
        position: Option<&Name>,
        groups: &[Name],
        units: &hbs_schema::UnitTable,
    ) -> Result<Option<Self>, crate::EngineError> {
        match kind.safe_for(position) {
            hbs_catalog::SafeLookup::Reach(safe) => {
                Self::from_condition(role, kind, safe, groups, units)
            }
            hbs_catalog::SafeLookup::Nothing | hbs_catalog::SafeLookup::NoneDeclared => Ok(None),
            _ => Err(crate::run::unexpected("unknown saved bus safe position")),
        }
    }

    fn from_condition(
        role: &Name,
        kind: &'a DeviceType,
        safe: &hbs_catalog::SafeState,
        groups: &[Name],
        units: &hbs_schema::UnitTable,
    ) -> Result<Option<Self>, crate::EngineError> {
        let invalid = || {
            crate::run::unexpected(
                "safe confirmation does not match the current endpoint declaration",
            )
        };
        let hbs_script::Operand::Bare(member) = &safe.confirm.left else {
            return Err(invalid());
        };
        let reading = kind.reading(&member.value).ok_or_else(invalid)?;
        let [field] = reading.fields.as_slice() else {
            return Err(invalid());
        };
        if reading.class != ReadingClass::Level
            || reading.derived.is_some()
            || reading.params.iter().any(|p| p.required)
            || field.name != reading.name
        {
            return Err(invalid());
        }
        if reading.group.as_ref().is_some_and(|g| !groups.contains(g)) {
            return Ok(None);
        }
        let test = crate::value::bind_test(&safe.confirm.test, &field.value_type, units)
            .ok_or_else(invalid)?;
        Ok(Some(Self {
            role: role.clone(),
            kind,
            reading,
            field,
            test,
        }))
    }

    pub fn role(&self) -> &Name {
        &self.role
    }

    /// The type that declares the reading.
    pub fn kind(&self) -> &DeviceType {
        self.kind
    }

    pub fn reading(&self) -> &hbs_catalog::Reading {
        self.reading
    }

    fn call(&self, serial: CallSerial) -> CheckedCall {
        Cleared {
            role: self.role.clone(),
            member: self.reading.name.clone(),
            kind: CallKind::Reading,
            args: Vec::new(),
            effect: EffectClass::Observe,
            cause: CallCause::SafeConfirm,
            step: None,
        }
        .call(serial)
    }

    pub fn state(&self, reply: &CallReply, commanded: bool) -> hbs_record::EndState {
        judge::end_state(
            judge::Against {
                field: &self.field.name,
                not_known: &self.field.not_known,
                test: &self.test,
                weak_operand: None,
            },
            self.reading.origin,
            &Received::reading(self.kind, &self.reading.name, &[], reply.clone()),
            true,
            Some(commanded),
        )
    }
}

#[cfg(test)]
mod tests {
    //! The answer of the identity over what was bound and read (section 16.11 step 7, the
    //! stage-wide review's safety-2). A run cannot reach these through `Engine::new`, which
    //! binds every condition of a plan that holds a call needing the identity; they pin that
    //! the guard itself is fail-closed. Mutations caught: an empty list of conditions read as
    //! verified (the `zip` of nothing), a profile's conditions left unbound read as verified,
    //! a bound condition without its read read as verified.

    use hbs_schema::{ClockName, Name, Nanos, Origin, TimeInterval, Value};
    use hbs_script::CompareOp;

    use super::{Identity, IdentityCheck, IdentityRead, identity};
    use crate::port::{CallReply, Observed};
    use crate::resources::Received;
    use crate::value::Test;

    fn name(text: &str) -> Name {
        Name::new(text).unwrap()
    }

    /// `probe.read32 == 7`, bound.
    fn check() -> IdentityCheck {
        IdentityCheck {
            role: name("probe"),
            reading: name("read32"),
            field: name("read32"),
            args: Vec::new(),
            test: Test::Compare {
                op: CompareOp::Eq,
                value: Value::Int(7),
            },
            origin: Origin::Measured,
            not_known: Vec::new(),
        }
    }

    /// The read of `check` that answered `7` with the declared origin.
    fn holds() -> IdentityRead {
        IdentityRead::Answered(Received::plain(CallReply::Done {
            values: vec![Observed {
                name: name("read32"),
                value: Value::Int(7),
                origin: Origin::Measured,
                t: TimeInterval {
                    earliest: Some(Nanos(0)),
                    latest: Nanos(0),
                },
                clock: ClockName::Virtual,
            }],
        }))
    }

    #[test]
    fn an_identity_over_conditions_not_bound_or_not_read_is_not_verified() {
        assert!(matches!(identity(1, &[], &[]), Identity::Unbound));
        assert!(matches!(identity(0, &[], &[]), Identity::Unbound));
        assert!(matches!(
            identity(2, &[check()], &[holds()]),
            Identity::Unbound
        ));
        assert!(matches!(identity(1, &[check()], &[]), Identity::Unbound));
        // Every declared condition bound and read, and holding: verified.
        assert!(matches!(
            identity(1, &[check()], &[holds()]),
            Identity::Verified
        ));
    }
}
