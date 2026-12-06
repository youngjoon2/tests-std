//! Written values bound to the type a declaration gives them (description document, sections
//! 3.3, 3.4, 4.3 and 4.10 item 4). A bound value is the value as written: the unit is the
//! written one, looked up in the unit table, never converted. A `$dut.<path>` is the value the
//! run's profile holds there, a `$name` the caller's value of a `param` or the slot of a loop
//! variable or a `let`.

use std::cmp::Ordering;

use hbs_bench::{DutProfile, DutValue};
use hbs_schema::{
    DecimalError, Diagnostic, DiagnosticData, Dimension, Name, Quantity, QuantityError, Spanned,
    UnitTable, Value, ValueType,
};
use hbs_script::{Reference, ValueExpr};
use hbs_text::ByteRange;

use crate::bind::{Binder, Ctx, Named};
use crate::input::Listed;
use crate::kind::{PlanKind, finding};
use crate::message;
use crate::node::PlanValue;
use crate::session::SecretSource;

/// The words that are the two values of a `bool` (design 6.3).
const TRUE: &str = "true";
const FALSE: &str = "false";

/// Why a written value gives no bound value: a finding of the binding layer, on this range.
pub(crate) struct NoValue(pub(crate) PlanKind, pub(crate) ByteRange);

/// What the plan knows, when it is built, of the value a place gets.
#[derive(Clone, Debug)]
pub(crate) enum Known {
    /// One value: written, read from the profile, or the caller's.
    One(Value),
    /// One of the values a `for each` lists, each where it is written.
    Each(Vec<Located>),
    /// A value a run fills in (`let`).
    Unknown,
}

/// A value of a `for each` line and where it is written.
#[derive(Clone, Debug)]
pub(crate) struct Located {
    pub(crate) value: Value,
    pub(crate) file: usize,
    pub(crate) range: ByteRange,
}

/// A bound value: what the plan holds, what is known of it, and the token it was written as.
#[derive(Clone, Debug)]
pub(crate) struct Bound {
    pub(crate) value: PlanValue,
    pub(crate) known: Known,
    pub(crate) range: ByteRange,
}

/// The written value bound to the declared type, or why it does not bind. References are not
/// read here ([`Binder::value`]).
///
/// A quantity needs a unit of the table (`unit-missing`, `unit-unknown` on the unit word) of
/// the declared dimension (`dimension-mismatch`). An integer is a number without a fraction or
/// a `0x`/`0b` number, an address a whole number from 0 to `u64::MAX`, a `bool` the word
/// `true` or `false`, an enumeration one of its words, a unit a symbol of the table. A text is
/// a `"…"` or `'…'` string, a path or an image a `'…'` string (`path-needs-raw` for `"…"`),
/// bytes a `hex"…"`. Anything else is `value-type`.
pub(crate) fn literal(
    written: &Spanned<ValueExpr>,
    declared: &ValueType,
    units: &UnitTable,
) -> Result<Value, NoValue> {
    let range = written.range;
    let not_this = NoValue(PlanKind::ValueType, range);
    match (declared, &written.value) {
        (ValueType::Quantity(dimension), _) => {
            quantity(written, dimension.clone(), units).map(Value::Quantity)
        }
        (ValueType::Int, ValueExpr::Number(number)) if number.scale() == 0 => {
            Ok(Value::Int(number.mantissa()))
        }
        (ValueType::Int, ValueExpr::Integer { value, .. }) => Ok(Value::Int(*value)),
        (ValueType::Address, ValueExpr::Number(number)) if number.scale() == 0 => {
            u64::try_from(number.mantissa())
                .map(Value::Address)
                .map_err(|_| not_this)
        }
        (ValueType::Address, ValueExpr::Integer { value, .. }) => u64::try_from(*value)
            .map(Value::Address)
            .map_err(|_| not_this),
        (ValueType::Bool, ValueExpr::Word(word)) if word.as_str() == TRUE => Ok(Value::Bool(true)),
        (ValueType::Bool, ValueExpr::Word(word)) if word.as_str() == FALSE => {
            Ok(Value::Bool(false))
        }
        (ValueType::Enum(words), ValueExpr::Word(word)) if words.contains(word) => {
            Ok(Value::Word(word.clone()))
        }
        (ValueType::Text, ValueExpr::Text(text) | ValueExpr::Raw(text)) => {
            Ok(Value::Text(text.clone()))
        }
        (ValueType::Path | ValueType::Image, ValueExpr::Raw(path)) => Ok(Value::Path(path.clone())),
        (ValueType::Path | ValueType::Image, ValueExpr::Text(_)) => {
            Err(NoValue(PlanKind::PathNeedsRaw, range))
        }
        (ValueType::Bytes, ValueExpr::Bytes(bytes)) => Ok(Value::Bytes(bytes.clone())),
        (ValueType::Unit, ValueExpr::Word(word)) => match units.lookup(word.as_str()) {
            Some(unit) => Ok(Value::Unit(unit.clone())),
            None => Err(NoValue(PlanKind::UnitUnknown, range)),
        },
        _ => Err(not_this),
    }
}

/// The written value as a quantity of `dimension`.
fn quantity(
    written: &Spanned<ValueExpr>,
    dimension: Dimension,
    units: &UnitTable,
) -> Result<Quantity, NoValue> {
    match &written.value {
        ValueExpr::Quantity { number, unit } => match units.lookup(&unit.value) {
            None => Err(NoValue(PlanKind::UnitUnknown, unit.range)),
            Some(found) if found.dimension != dimension => {
                Err(NoValue(PlanKind::DimensionMismatch, written.range))
            }
            Some(found) => Ok(Quantity {
                value: *number,
                unit: found.clone(),
            }),
        },
        ValueExpr::Number(_) => Err(NoValue(PlanKind::UnitMissing, written.range)),
        _ => Err(NoValue(PlanKind::ValueType, written.range)),
    }
}

/// A value of a `for each` line, typed by its form (there is no declaration): a whole number
/// is an `int`, a quantity of the table its dimension, `true` and `false` a `bool`, another
/// word an enumeration of that word, a `"…"` string a text, a `'…'` string a path, `hex"…"`
/// bytes. Anything else is `value-type`.
pub(crate) fn listed(
    written: &Spanned<ValueExpr>,
    units: &UnitTable,
) -> Result<(Value, ValueType), NoValue> {
    let range = written.range;
    match &written.value {
        ValueExpr::Number(number) if number.scale() == 0 => {
            Ok((Value::Int(number.mantissa()), ValueType::Int))
        }
        ValueExpr::Integer { value, .. } => Ok((Value::Int(*value), ValueType::Int)),
        ValueExpr::Quantity { number, unit } => match units.lookup(&unit.value) {
            None => Err(NoValue(PlanKind::UnitUnknown, unit.range)),
            Some(found) => Ok((
                Value::Quantity(Quantity {
                    value: *number,
                    unit: found.clone(),
                }),
                ValueType::Quantity(found.dimension.clone()),
            )),
        },
        ValueExpr::Word(word) if word.as_str() == TRUE => Ok((Value::Bool(true), ValueType::Bool)),
        ValueExpr::Word(word) if word.as_str() == FALSE => {
            Ok((Value::Bool(false), ValueType::Bool))
        }
        ValueExpr::Word(word) => Ok((
            Value::Word(word.clone()),
            ValueType::Enum(vec![word.clone()]),
        )),
        ValueExpr::Text(text) => Ok((Value::Text(text.clone()), ValueType::Text)),
        ValueExpr::Raw(path) => Ok((Value::Path(path.clone()), ValueType::Path)),
        ValueExpr::Bytes(bytes) => Ok((Value::Bytes(bytes.clone()), ValueType::Bytes)),
        _ => Err(NoValue(PlanKind::ValueType, range)),
    }
}

/// Whether the type `next` joins the type `first` of the values of one `for each`: the same
/// type, or two enumerations (their words joined, in order).
pub(crate) fn unify(first: &mut ValueType, next: &ValueType) -> bool {
    match (first, next) {
        (ValueType::Enum(words), ValueType::Enum(more)) => {
            for word in more {
                if !words.contains(word) {
                    words.push(word.clone());
                }
            }
            true
        }
        (first, next) => *first == *next,
    }
}

/// Whether a value of type `source` (of a `$name`) fits a place of type `place`: the same
/// type, an enumeration whose words the place's has, or a path for an image and back.
pub(crate) fn fits(source: &ValueType, place: &ValueType) -> bool {
    match (source, place) {
        (ValueType::Enum(words), ValueType::Enum(allowed)) => {
            words.iter().all(|word| allowed.contains(word))
        }
        (ValueType::Path, ValueType::Image) | (ValueType::Image, ValueType::Path) => true,
        _ => source == place,
    }
}

/// The finding of a time that is no duration of a `wait` or a `within`: not a whole number of
/// nanoseconds (`duration-not-whole-ns`), below zero or beyond `u64` ns (`value-type`).
pub(crate) fn duration_fault(time: &Quantity) -> Option<PlanKind> {
    match time.to_nanos() {
        Ok(_) => None,
        Err(error) => Some(quantity_fault(&error, PlanKind::DurationNotWholeNs)),
    }
}

/// The kind of an error of the exact arithmetic of quantities (S2-C decisions 11, 14 and 15):
/// every error is named, so an error a later widening adds does not fall to a kind by a
/// wildcard. `inexact` is the kind of a number that is not exact in the unit asked for.
pub(crate) fn quantity_fault(error: &QuantityError, inexact: PlanKind) -> PlanKind {
    match error {
        QuantityError::Number(DecimalError::Inexact) => inexact,
        QuantityError::Number(_) => PlanKind::ValueType,
        QuantityError::DimensionMismatch { .. } => PlanKind::DimensionMismatch,
        QuantityError::TemperatureScales { .. } => PlanKind::TemperatureScales,
        QuantityError::ToleranceBelowZero => PlanKind::ToleranceBelowZero,
        QuantityError::RatioOfTemperature => PlanKind::RatioOfTemperature,
    }
}

/// Where `value` stands against the declared range `low ..= high`: `None` inside, `Some(kind)`
/// outside (`range-exceeded`) or when the two cannot be compared (the kind of the comparison's
/// error).
pub(crate) fn range_fault(value: &Value, low: &Value, high: &Value) -> Option<PlanKind> {
    let compare = |a: &Value, b: &Value| -> Result<Ordering, PlanKind> {
        match (a, b) {
            (Value::Quantity(a), Value::Quantity(b)) => a
                .compare(b)
                .map_err(|error| quantity_fault(&error, PlanKind::ValueType)),
            (Value::Int(a), Value::Int(b)) => Ok(a.cmp(b)),
            (Value::Address(a), Value::Address(b)) => Ok(a.cmp(b)),
            _ => Err(PlanKind::ValueType),
        }
    };
    match (compare(value, low), compare(value, high)) {
        (Err(kind), _) | (_, Err(kind)) => Some(kind),
        (Ok(Ordering::Less), _) | (_, Ok(Ordering::Greater)) => Some(PlanKind::RangeExceeded),
        _ => None,
    }
}

/// Why a profile gives no value for a place.
enum DutFault {
    /// The path is not a value of this profile (`dut-value-missing`).
    Missing,
    /// The value does not fit the place.
    Kind(PlanKind),
}

/// Whether `profile` holds a value at `path`.
pub(crate) fn holds(profile: &DutProfile, path: &[&str]) -> bool {
    !matches!(
        profile.value_at(path),
        DutValue::Missing | DutValue::NotAValue
    )
}

/// The value `$dut.<path>` of `profile` for a place of type `place` (section 3.3): a quantity
/// of the place's dimension, a text, an integer (an address when the place is one), a `bool`,
/// or for an image the path its entry writes.
fn dut_value(profile: &DutProfile, path: &[&str], place: &ValueType) -> Result<Value, DutFault> {
    match (profile.value_at(path), place) {
        (DutValue::Missing | DutValue::NotAValue, _) => Err(DutFault::Missing),
        (DutValue::Quantity(quantity), ValueType::Quantity(dimension)) => {
            if quantity.unit.dimension == *dimension {
                Ok(Value::Quantity(quantity))
            } else {
                Err(DutFault::Kind(PlanKind::DimensionMismatch))
            }
        }
        (DutValue::Text(text), ValueType::Text) => Ok(Value::Text(text)),
        (DutValue::Int(number), ValueType::Int) => Ok(Value::Int(number)),
        (DutValue::Int(number), ValueType::Address) => u64::try_from(number)
            .map(Value::Address)
            .map_err(|_| DutFault::Kind(PlanKind::ValueType)),
        (DutValue::Bool(flag), ValueType::Bool) => Ok(Value::Bool(flag)),
        (DutValue::Image(name), ValueType::Image | ValueType::Path) => profile
            .images
            .iter()
            .find(|image| image.name == name)
            .map(|image| Value::Path(image.path.value.clone()))
            .ok_or(DutFault::Missing),
        _ => Err(DutFault::Kind(PlanKind::ValueType)),
    }
}

/// The value `$dut.<path>` of `profile` with its type, for a `for each` line.
fn dut_listed(profile: &DutProfile, path: &[&str]) -> Option<(Value, ValueType)> {
    Some(match profile.value_at(path) {
        DutValue::Quantity(quantity) => {
            let dimension = quantity.unit.dimension.clone();
            (Value::Quantity(quantity), ValueType::Quantity(dimension))
        }
        DutValue::Text(text) => (Value::Text(text), ValueType::Text),
        DutValue::Int(number) => (Value::Int(number), ValueType::Int),
        DutValue::Bool(flag) => (Value::Bool(flag), ValueType::Bool),
        DutValue::Image(name) => {
            let image = profile.images.iter().find(|image| image.name == name)?;
            (Value::Path(image.path.value.clone()), ValueType::Image)
        }
        DutValue::Missing | DutValue::NotAValue => return None,
    })
}

/// The values the listed profiles `check` (indices into `listed`) hold where `bound` reads
/// the run's profile (`$dut.<path>`), each with its profile and of the type of the place: the
/// values the limits and the declared ranges are held against for those profiles too
/// (FR-FNA-13, design 6.7). A value a listed profile does not hold, or holds as another type,
/// has its finding where the value is bound and is not here; a value that is not a `$dut`
/// value has none.
pub(crate) fn listed_values<'l>(
    listed: &'l [Listed<'l>],
    check: &[usize],
    bound: &Bound,
    place: &ValueType,
) -> Vec<(&'l DutProfile, Value)> {
    let PlanValue::Dut { path, .. } = &bound.value else {
        return Vec::new();
    };
    let segments: Vec<&str> = path.split('.').collect();
    check
        .iter()
        .filter_map(|index| match listed.get(*index) {
            Some(Listed::Profile(input)) => dut_value(input.profile, &segments, place)
                .ok()
                .map(|value| (input.profile, value)),
            _ => None,
        })
        .collect()
}

/// The data of a finding about a listed profile's value: `Profile { profile, limit }`
/// (section 4.12).
pub(crate) fn profile_data(
    profile: &DutProfile,
    limit: Option<hbs_schema::LimitNote>,
) -> DiagnosticData {
    DiagnosticData::Profile {
        profile: profile.name.clone(),
        limit,
    }
}

impl Binder<'_> {
    /// The written value of a line of `ctx` bound to the place's type, or `None` after its
    /// finding.
    pub(crate) fn value(
        &mut self,
        ctx: &Ctx,
        written: &Spanned<ValueExpr>,
        place: &ValueType,
    ) -> Option<Bound> {
        let range = written.range;
        let secret = *place == ValueType::Secret;
        match &written.value {
            // ADR 0062: a secret reference stands in a `secret` argument only, and a `secret`
            // argument takes a secret only (`secret-flow`, `secret-literal` on the value).
            ValueExpr::Reference(Reference::Secret { name }) => {
                if !secret {
                    self.report(ctx, PlanKind::SecretFlow, range);
                    return None;
                }
                self.stage_refuse(ctx);
                Some(Bound {
                    value: PlanValue::Secret(SecretSource::Stored(name.clone())),
                    known: Known::Unknown,
                    range,
                })
            }
            ValueExpr::Reference(Reference::Name { name, field }) => {
                self.named(ctx, name, field.as_ref(), range, place)
            }
            _ if secret => {
                self.report(ctx, PlanKind::SecretLiteral, range);
                None
            }
            ValueExpr::Reference(Reference::Dut { path }) => self.dut(ctx, path, range, place),
            _ => match literal(written, place, self.registry.units()) {
                Ok(value) => Some(Bound {
                    value: PlanValue::Literal(value.clone()),
                    known: Known::One(value),
                    range,
                }),
                Err(NoValue(PlanKind::UnitMissing, at)) => {
                    match place {
                        ValueType::Quantity(dimension) => self.unit_missing(ctx, dimension, at),
                        _ => self.report(ctx, PlanKind::UnitMissing, at),
                    }
                    None
                }
                Err(NoValue(kind, at)) => {
                    self.report(ctx, kind, at);
                    None
                }
            },
        }
    }

    /// `unit-missing` on the number at `at`, a value of `dimension`, with the words of design
    /// 6.9: the argument it is written for when it is one ([`Binder::arg_place`]).
    fn unit_missing(&mut self, ctx: &Ctx, dimension: &Dimension, at: ByteRange) {
        let written = match ctx.at {
            None => self.written(ctx.file, at),
            Some(_) => None,
        };
        let Some(written) = written else {
            self.report(ctx, PlanKind::UnitMissing, at);
            return;
        };
        let place = self
            .arg_place
            .as_ref()
            .map(|(owner, param)| (owner.as_str(), param.as_str()));
        let message = message::unit_missing(place, dimension, written, self.registry.units());
        self.findings.report_message(
            ctx.file,
            PlanKind::UnitMissing,
            at,
            DiagnosticData::None,
            message,
        );
    }

    /// A duration of a `wait`, a `within` or a `timeout`: a time that is a whole number of
    /// nanoseconds from 0 to `u64` ns, checked for every value it can have.
    pub(crate) fn duration(&mut self, ctx: &Ctx, written: &Spanned<ValueExpr>) -> Option<Bound> {
        let bound = self.value(ctx, written, &ValueType::Quantity(Dimension::Duration))?;
        let mut whole = true;
        match &bound.known {
            Known::One(Value::Quantity(time)) => {
                if let Some(kind) = duration_fault(time) {
                    self.report(ctx, kind, bound.range);
                    whole = false;
                }
            }
            Known::Each(located) => {
                for at in located {
                    if let Value::Quantity(time) = &at.value
                        && let Some(kind) = duration_fault(time)
                    {
                        self.findings.report(at.file, kind, at.range);
                        whole = false;
                    }
                }
            }
            _ => {}
        }
        whole.then_some(bound)
    }

    /// A `$name` of a line: the caller's value of a `param` of the group, or the slot of a
    /// loop variable or a `let`, of a type that fits the place (`ref-type`); no such name is
    /// `ref-unknown`. A field of a name (`$name.field`) is not a value of this plan
    /// (`ref-type`): a slot holds one field.
    fn named(
        &mut self,
        ctx: &Ctx,
        name: &Name,
        field: Option<&Name>,
        range: ByteRange,
        place: &ValueType,
    ) -> Option<Bound> {
        let secret = *place == ValueType::Secret;
        let answer = match self.lookup(ctx, name) {
            None => Err(PlanKind::RefUnknown),
            // ADR 0062: a sensitive name and a group's `secret` parameter stand in a `secret`
            // argument only; a `secret` argument takes no other name.
            Some(Named::Slot { id, .. }) if field.is_none() && self.is_sensitive(*id) => {
                if secret {
                    Ok(Bound {
                        value: PlanValue::Secret(SecretSource::Sensitive(*id)),
                        known: Known::Unknown,
                        range,
                    })
                } else {
                    Err(PlanKind::SecretFlow)
                }
            }
            Some(Named::Value {
                value,
                known,
                value_type: ValueType::Secret,
            }) if field.is_none() => {
                if secret {
                    Ok(Bound {
                        value: value.clone(),
                        known: known.clone(),
                        range,
                    })
                } else {
                    Err(PlanKind::SecretFlow)
                }
            }
            Some(_) if secret => Err(PlanKind::SecretLiteral),
            Some(_) if field.is_some() => Err(PlanKind::RefType),
            Some(Named::Value {
                value,
                known,
                value_type,
            }) if fits(value_type, place) => Ok(Bound {
                value: value.clone(),
                known: known.clone(),
                range,
            }),
            Some(Named::Slot {
                id,
                value_type: Some(value_type),
                known,
                ..
            }) if fits(value_type, place) => Ok(Bound {
                value: PlanValue::Slot(*id),
                known: known.clone(),
                range,
            }),
            Some(_) => Err(PlanKind::RefType),
        };
        match answer {
            Ok(bound) => {
                if matches!(bound.value, PlanValue::Secret(_)) {
                    self.stage_refuse(ctx);
                }
                Some(bound)
            }
            Err(kind) => {
                self.report(ctx, kind, range);
                None
            }
        }
    }

    /// `$dut.<path>`: the value the run's profile holds at `path`, of a type that fits the
    /// place; a path the profile does not hold is `dut-value-missing` with the profile. The
    /// profiles of `ctx.check` are asked too. Without a profile of the run the value is not
    /// known and the line has no node (the plan says it has no profile).
    fn dut(
        &mut self,
        ctx: &Ctx,
        path: &[Name],
        range: ByteRange,
        place: &ValueType,
    ) -> Option<Bound> {
        let segments: Vec<&str> = path.iter().map(Name::as_str).collect();
        let text = segments.join(".");
        let answer = self
            .dut
            .map(|profile| (profile, dut_value(profile, &segments, place)));
        let run = answer
            .as_ref()
            .map(|(_, answer)| !matches!(answer, Err(DutFault::Missing)));
        let bound = match answer {
            None => None,
            Some((_, Ok(value))) => Some(Bound {
                value: PlanValue::Dut {
                    path: text,
                    value: value.clone(),
                },
                known: Known::One(value),
                range,
            }),
            Some((_, Err(DutFault::Missing))) => None,
            Some((_, Err(DutFault::Kind(kind)))) => {
                self.report(ctx, kind, range);
                None
            }
        };
        self.dut_missing(ctx, &segments, range, run);
        // FR-FNA-13 (design 6.7: the static check of a `$dut.` value runs for every profile of
        // the list): a listed profile's value of another type than the place is its finding,
        // with the profile.
        if self.dut.is_some() {
            let listed = self.listed;
            for index in &ctx.check {
                let Some(Listed::Profile(input)) = listed.get(*index) else {
                    continue;
                };
                if let Err(DutFault::Kind(kind)) = dut_value(input.profile, &segments, place) {
                    self.report_with(ctx, kind, range, profile_data(input.profile, None));
                }
            }
        }
        bound
    }

    /// `dut-value-missing` on the `$dut` token at `range` for each profile of the line's check
    /// that does not hold `path`, with the profile: the run's when `run` is `Some(false)` (the
    /// run's profile holds no value there), then those of `ctx.check` (section 4.10 item 4).
    /// `run` is `None` when the run's profile is not checked (a skipped test). The words name
    /// the profiles of the check that hold the value and the test's `duts` line (design 6.9).
    pub(crate) fn dut_missing(
        &mut self,
        ctx: &Ctx,
        path: &[&str],
        range: ByteRange,
        run: Option<bool>,
    ) {
        let listed = self.listed;
        let mut checked: Vec<(&DutProfile, bool)> = Vec::new();
        if let (Some(profile), Some(holds_it)) = (self.dut, run) {
            checked.push((profile, holds_it));
        }
        for index in &ctx.check {
            if let Some(Listed::Profile(input)) = listed.get(*index) {
                checked.push((input.profile, holds(input.profile, path)));
            }
        }
        let holders: Vec<&str> = checked
            .iter()
            .filter(|(_, holds_it)| *holds_it)
            .map(|(profile, _)| profile.name.as_str())
            .collect();
        let text = path.join(".");
        for (profile, holds_it) in &checked {
            if *holds_it {
                continue;
            }
            let message =
                message::dut_value_missing(profile.name.as_str(), &text, &holders, ctx.duts);
            self.findings.report_message(
                ctx.file,
                PlanKind::DutValueMissing,
                ctx.at.unwrap_or(range),
                DiagnosticData::Profile {
                    profile: profile.name.clone(),
                    limit: None,
                },
                message,
            );
        }
    }

    /// A value of a `for each` line with its type: written, `$dut.<path>` or a `$name`.
    pub(crate) fn listed_value(
        &mut self,
        ctx: &Ctx,
        written: &Spanned<ValueExpr>,
    ) -> Option<(Bound, ValueType)> {
        let range = written.range;
        match &written.value {
            // ADR 0062: no secret is a value a loop goes over.
            ValueExpr::Reference(Reference::Secret { .. }) => {
                self.report(ctx, PlanKind::SecretFlow, range);
                None
            }
            ValueExpr::Reference(Reference::Name { name, field }) => {
                let found = match (self.lookup(ctx, name), field) {
                    (None, _) => {
                        self.report(ctx, PlanKind::RefUnknown, range);
                        return None;
                    }
                    (Some(Named::Slot { id, .. }), None) if self.is_sensitive(*id) => {
                        self.report(ctx, PlanKind::SecretFlow, range);
                        return None;
                    }
                    (
                        Some(Named::Value {
                            value_type: ValueType::Secret,
                            ..
                        }),
                        None,
                    ) => {
                        self.report(ctx, PlanKind::SecretFlow, range);
                        return None;
                    }
                    (Some(Named::Value { value_type, .. }), None) => Some(value_type.clone()),
                    (
                        Some(Named::Slot {
                            value_type: Some(value_type),
                            ..
                        }),
                        None,
                    ) => Some(value_type.clone()),
                    _ => None,
                };
                let Some(value_type) = found else {
                    self.report(ctx, PlanKind::RefType, range);
                    return None;
                };
                let bound = self.named(ctx, name, None, range, &value_type)?;
                Some((bound, value_type))
            }
            ValueExpr::Reference(Reference::Dut { path }) => {
                let segments: Vec<&str> = path.iter().map(Name::as_str).collect();
                let answer = self.dut.map(|profile| dut_listed(profile, &segments));
                let run = answer.as_ref().map(Option::is_some);
                let answer = answer.flatten().map(|(value, value_type)| {
                    (
                        Bound {
                            value: PlanValue::Dut {
                                path: segments.join("."),
                                value: value.clone(),
                            },
                            known: Known::One(value),
                            range,
                        },
                        value_type,
                    )
                });
                self.dut_missing(ctx, &segments, range, run);
                answer
            }
            _ => match listed(written, self.registry.units()) {
                Ok((value, value_type)) => Some((
                    Bound {
                        value: PlanValue::Literal(value.clone()),
                        known: Known::One(value),
                        range,
                    },
                    value_type,
                )),
                Err(NoValue(kind, at)) => {
                    self.report(ctx, kind, at);
                    None
                }
            },
        }
    }

    /// The finding of a group file's `param` line that `hbs_catalog::group_command` refused,
    /// as a finding of this layer (`unit-unknown` or `value-type`) on its range.
    pub(crate) fn param_finding(&mut self, file: usize, found: &Diagnostic) {
        let kind = if found.kind.0 == PlanKind::UnitUnknown.as_str() {
            PlanKind::UnitUnknown
        } else {
            PlanKind::ValueType
        };
        let mut diagnostic = finding(kind, found.range, DiagnosticData::None);
        diagnostic.message.clone_from(&found.message);
        self.findings.push(file, diagnostic);
    }
}
