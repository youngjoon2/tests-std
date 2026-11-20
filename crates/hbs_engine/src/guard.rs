//! The guard: the one module that turns a call the engine wants to make into a [`CheckedCall`].
//!
//! The checks of stage 1 are in the description document (section 6). The guard takes the
//! effect classes, the limit-bound parameters and fields and the `requires_fresh` readings from
//! the role's type in the registry, and the limits from the DUT profile. It never takes them
//! from the plan node: the node gives only the values that are checked. A refused call makes no
//! `CheckedCall`, so it has no serial and no `Effect::Call`.
//!
//! No other module of the crate can build a `CheckedCall`: its field is private to this module.
//! A verb call goes through three steps here: [`admit`] (effect class, bindings, argument
//! values), the precondition reads ([`Admitted::next`] and [`Awaiting::judge`]), and the call
//! itself, which [`Admitted::next`] gives only once every precondition read has passed. A read
//! is a call of a level reading of the role's type ([`read`]).

use std::cmp::Ordering;

use hbs_bench::{DutProfile, LimitBinding, LimitLookup};
use hbs_catalog::{DeviceType, EffectDecl, ReadingClass, Verb};
use hbs_record::{LimitRefusal, PreconditionCause, RefusalError, UnboundNote};
use hbs_schema::{EffectClass, LimitNote, Name, StepRef, Value};

use crate::call::{CallCause, CallKind, CallParts, CallSerial};
use crate::port::CallReply;
use crate::target::RunTarget;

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
    /// The content of the call, for encoding. The call is used up.
    pub fn into_parts(self) -> CallParts {
        self.parts
    }

    /// The content of the call, for the engine's own bookkeeping (the serial it waits for, the
    /// role an `energize` call was made for).
    pub(crate) fn parts(&self) -> &CallParts {
        &self.parts
    }
}

/// Why the guard gives no call.
#[derive(Debug)]
pub(crate) enum Refusal {
    /// The guard refuses the call. The action line records this error.
    Refused(RefusalError),
    /// The declarations do not describe the call: a parameter, a reading or a field the type
    /// does not have. `Engine::new` refuses every plan with such a node, so a run it built does
    /// not meet one.
    Undeclared,
}

/// A verb call that passed the effect class, the bindings and the argument values (section
/// 6.1, steps 1 to 3). Its precondition reads come next (step 4).
#[derive(Clone, Debug)]
pub(crate) struct Admitted {
    role: Name,
    verb: Name,
    effect: EffectClass,
    args: Vec<(Name, Value)>,
    step: StepRef,
    /// The notes of the values below a minimum so far: the arguments, then the fields of the
    /// precondition reads that passed.
    below_min: Vec<LimitNote>,
    /// The verb's `requires_fresh` readings, in declared order.
    fresh: Vec<Name>,
    /// How many of them were read and passed.
    passed: usize,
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
    Read(CheckedCall, Awaiting),
    /// The verb call itself, with every note of a value below a minimum.
    Send(CheckedCall, Vec<LimitNote>),
}

/// One value held against one binding (the table of section 6.1, step 3).
enum Held {
    Refused(LimitRefusal),
    Below(LimitNote),
    Within,
}

/// Steps 1 to 3 of section 6.1 for a call of `verb` of the role's type `kind` with `args`.
///
/// The first refusing step is the answer: the effect class on the target, then the bindings of
/// every limit-bound argument (in the order the line wrote them) and of every limit-bound field
/// of the `requires_fresh` readings (in declared order), then the argument values.
pub(crate) fn admit(
    target: RunTarget,
    kind: &DeviceType,
    dut: &DutProfile,
    role: &Name,
    verb: &Verb,
    args: &[(Name, Value)],
    step: &StepRef,
) -> Result<Admitted, Refusal> {
    // An effect by safe side (contract 24) is not a declaration this guard reads yet; `fit`
    // refuses every plan with a node that calls such a verb.
    let EffectDecl::Always(effect) = verb.effect else {
        return Err(Refusal::Undeclared);
    };
    if !allowed(target, effect) {
        return Err(Refusal::Refused(RefusalError::EffectRefused { effect }));
    }
    let mut unbound = Vec::new();
    let mut held = Vec::new();
    for (name, value) in args {
        let param = verb
            .params
            .iter()
            .find(|param| param.name == *name)
            .ok_or(Refusal::Undeclared)?;
        let Some(limit_kind) = &param.limit else {
            continue;
        };
        let from = format!("arg:{}", name.as_str());
        match dut.limit(role, limit_kind) {
            LimitLookup::Bound(binding) => held.push((value, limit_kind, binding, from)),
            LimitLookup::Unbound | LimitLookup::NoSuchRole => unbound.push(UnboundNote {
                limit_kind: limit_kind.clone(),
                from,
            }),
        }
    }
    for reading in &verb.requires_fresh {
        let declared = kind.reading(reading).ok_or(Refusal::Undeclared)?;
        for field in &declared.fields {
            let Some(limit_kind) = &field.limit else {
                continue;
            };
            if !matches!(dut.limit(role, limit_kind), LimitLookup::Bound(_)) {
                unbound.push(UnboundNote {
                    limit_kind: limit_kind.clone(),
                    from: field_source(role, reading, &field.name),
                });
            }
        }
    }
    if !unbound.is_empty() {
        return Err(Refusal::Refused(RefusalError::LimitUnbound(unbound)));
    }
    let mut refusals = Vec::new();
    let mut below_min = Vec::new();
    for (value, limit_kind, binding, from) in held {
        match hold(value, limit_kind, &binding, from) {
            Held::Refused(refusal) => refusals.push(refusal),
            Held::Below(note) => below_min.push(note),
            Held::Within => {}
        }
    }
    if !refusals.is_empty() {
        return Err(Refusal::Refused(RefusalError::LimitRefused(refusals)));
    }
    Ok(Admitted {
        role: role.clone(),
        verb: verb.name.clone(),
        effect,
        args: args.to_vec(),
        step: step.clone(),
        below_min,
        fresh: verb.requires_fresh.clone(),
        passed: 0,
    })
}

/// A read of `reading` of the role's type `kind`: a call of class `observe` without arguments.
/// `None` when the type has no level reading of that name (section 6.1: the guard sees that
/// the reading is a level reading of the type).
pub(crate) fn read(
    kind: &DeviceType,
    role: &Name,
    reading: &Name,
    cause: CallCause,
    step: Option<StepRef>,
    serial: CallSerial,
) -> Option<CheckedCall> {
    let declared = kind.reading(reading)?;
    (declared.class == ReadingClass::Level).then(|| CheckedCall {
        parts: CallParts {
            serial,
            role: role.clone(),
            member: declared.name.clone(),
            kind: CallKind::Reading,
            args: Vec::new(),
            effect: EffectClass::Observe,
            cause,
            step,
        },
    })
}

impl Admitted {
    /// The next call of this verb call: the read of the next `requires_fresh` reading, or the
    /// verb call once every reading passed. `None` when the type has no level reading of the
    /// next name.
    pub(crate) fn next(self, kind: &DeviceType, serial: CallSerial) -> Option<Next> {
        match self.fresh.get(self.passed).cloned() {
            Some(reading) => {
                let call = read(
                    kind,
                    &self.role,
                    &reading,
                    CallCause::Precondition,
                    Some(self.step.clone()),
                    serial,
                )?;
                Some(Next::Read(
                    call,
                    Awaiting {
                        admitted: self,
                        reading,
                    },
                ))
            }
            None => {
                let call = CheckedCall {
                    parts: CallParts {
                        serial,
                        role: self.role,
                        member: self.verb,
                        kind: CallKind::Verb,
                        args: self.args,
                        effect: self.effect,
                        cause: CallCause::Line,
                        step: Some(self.step),
                    },
                };
                Some(Next::Send(call, self.below_min))
            }
        }
    }
}

impl Awaiting {
    /// The reading whose read is outstanding.
    pub(crate) fn reading(&self) -> &Name {
        &self.reading
    }

    /// Judges the answer to the precondition read (section 6.2).
    ///
    /// A read that did not end `done` refuses with its cause. A `done` read is looked at field
    /// by field, the limit-bound fields in declared order, and the first problem refuses: the
    /// field is missing, its value is not a quantity of the dimension the field declares, its
    /// origin is not the one the reading declares. When every field can be used, each value is
    /// held against the role's binding as an argument is (section 6.1, step 3): every refused
    /// field is listed, and a field below its minimum is noted for the action line.
    pub(crate) fn judge(
        self,
        kind: &DeviceType,
        dut: &DutProfile,
        reply: &CallReply,
    ) -> Result<Admitted, Refusal> {
        let unverified = |cause| {
            Err(Refusal::Refused(RefusalError::PreconditionUnverified {
                reading: self.reading.clone(),
                cause,
            }))
        };
        let values = match reply {
            CallReply::Done { values } => values,
            CallReply::Failed { .. } => return unverified(PreconditionCause::ReadFailed),
            CallReply::DeviceRejected { .. } | CallReply::AdapterRejected { .. } => {
                return unverified(PreconditionCause::ReadRejected);
            }
            CallReply::NotSent { .. } => return unverified(PreconditionCause::ReadNotSent),
            CallReply::Unknown { .. } => return unverified(PreconditionCause::ReadUnknown),
        };
        let declared = kind.reading(&self.reading).ok_or(Refusal::Undeclared)?;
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
            if seen.origin != declared.origin {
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
            match dut.limit(&admitted.role, limit_kind) {
                LimitLookup::Bound(binding) => match hold(value, limit_kind, &binding, from) {
                    Held::Refused(refusal) => refusals.push(refusal),
                    Held::Below(note) => below_min.push(note),
                    Held::Within => {}
                },
                // `admit` saw the binding in the same profile; a role without one is refused
                // as unbound, never held against nothing.
                LimitLookup::Unbound | LimitLookup::NoSuchRole => {
                    return Err(Refusal::Refused(RefusalError::LimitUnbound(vec![
                        UnboundNote {
                            limit_kind: limit_kind.clone(),
                            from,
                        },
                    ])));
                }
            }
        }
        if !refusals.is_empty() {
            return Err(Refusal::Refused(RefusalError::LimitRefused(refusals)));
        }
        admitted.below_min.extend(below_min);
        admitted.passed += 1;
        Ok(admitted)
    }
}

/// Whether a verb of this effect class may be called on this target (section 6.1, step 1).
/// Stage 1: everything but `destructive` and `unguarded` on the simulated target; their
/// preconditions are outside the stage-1 subset.
fn allowed(target: RunTarget, effect: EffectClass) -> bool {
    match target {
        RunTarget::Simulated => {
            !matches!(effect, EffectClass::Destructive | EffectClass::Unguarded)
        }
    }
}

/// One value against the role's binding of one limit kind; the first rule of the table that
/// fits is the answer: not comparable with the maximum or the minimum, below zero, above the
/// maximum, below the minimum (allowed and noted). `got` is the value as given, unconverted.
fn hold(value: &Value, limit_kind: &Name, binding: &LimitBinding, from: String) -> Held {
    let incomparable = |from| {
        Held::Refused(LimitRefusal::Incomparable {
            limit_kind: limit_kind.clone(),
            got: value.clone().into(),
            from,
        })
    };
    let Value::Quantity(got) = value else {
        return incomparable(from);
    };
    let to_max = got.compare(&binding.max);
    let to_min = binding.min.as_ref().map(|min| got.compare(min)).transpose();
    let (Ok(to_max), Ok(to_min)) = (to_max, to_min) else {
        return incomparable(from);
    };
    if got.value.mantissa() < 0 {
        return Held::Refused(LimitRefusal::Negative {
            limit_kind: limit_kind.clone(),
            got: got.clone().into(),
            from,
        });
    }
    if to_max == Ordering::Greater {
        return Held::Refused(LimitRefusal::AboveMax(
            LimitNote {
                limit: binding.origin.clone(),
                limit_kind: limit_kind.clone(),
                bound: binding.max.clone(),
                got: got.clone(),
                from,
            }
            .into(),
        ));
    }
    // A minimum comes with the profile path that set it; a binding without that path names
    // no limit to note against.
    match (to_min, &binding.min, &binding.min_origin) {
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
