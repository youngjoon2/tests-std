//! The values a run sends and holds against: a plan value resolved at the moment a line runs,
//! the names the run fills (`let` and loop variables), and the values of a condition the
//! type writes (the confirmation of its safe state), bound to the declared type of what they
//! meet. A condition of the profile's `[identify]` is bound by the planner's rule
//! (`hbs_plan::identity_check`, description document section 16.11).
//!
//! A plan value is written (`Literal`), read from the profile (`Dut`), a declared default the
//! binding filled (`Default`), or a name the run fills (`Slot`, description document section
//! 16.11 "값"). The first three are known when the plan is built; a slot is known only once
//! the line that fills it ran. A slot without a value is never filled in (X3): the line that
//! reads it learns why it has none.

use hbs_plan::{PlanTestExpr, PlanValue, SlotId};
use hbs_record::version5::ComputedInput;
use hbs_schema::{Name, Origin, Quantity, UnitTable, Value, ValueType};
use hbs_script::{CompareOp, ConditionTest, Radix, ValueExpr};

/// A name the run filled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Filled {
    pub(crate) value: Value,
    /// The origin of a `let` value, and of a loop variable whose value is such a name's; `None`
    /// for a loop variable whose value the plan wrote.
    pub(crate) origin: Option<Origin>,
    /// The value is a word its field declares "not known" (L5): a condition over it is
    /// neither true nor false.
    pub(crate) not_known: bool,
    /// The inputs of a computed value (ADR 0059), present exactly when `origin` is
    /// [`Origin::Computed`]: the origins it rests on, by argument.
    pub(crate) inputs: Option<Vec<ComputedInput>>,
    /// The value is an aggregate's that lost samples or does not cover its window, or rests on
    /// one: a condition over it is neither true nor false (`hbs_engine.md`, "P3-C2").
    pub(crate) lost: bool,
}

/// What a computed value rests on (ADR 0059): the inputs its lines show, and whether one of the
/// arguments is a value an aggregate lost samples for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Computed {
    pub(crate) inputs: Vec<ComputedInput>,
    pub(crate) lost: bool,
}

/// What a computed value of a code command called with `args` rests on.
pub(crate) fn computed_of(args: &[(Name, PlanValue)], slots: &Slots) -> Computed {
    let lost = args.iter().any(|(_, value)| match value {
        PlanValue::Slot(slot) => {
            matches!(slots.get(*slot), Slot::Filled(filled) if filled.lost)
        }
        _ => false,
    });
    Computed {
        inputs: inputs_of(args, slots),
        lost,
    }
}

impl Filled {
    /// Whether a condition that reads this value rests on a weak ground (X3, L5). A computed
    /// value is weak when an input it rests on is (`hbs_engine.md`, "계산 코드 명령").
    pub(crate) fn weak(&self) -> bool {
        self.lost
            || self.not_known
            || self.origin.is_some_and(|origin| origin.is_weak())
            || self
                .inputs
                .as_ref()
                .is_some_and(|inputs| inputs.iter().any(weak_input))
    }
}

/// Whether an input of a computed value is a weak ground (`hbs_engine.md`, "계산 코드 명령",
/// judgment J132 4): its origin is weak, or the value it stands for is a word its field declares
/// "not known" (L5).
pub(crate) fn weak_input(input: &ComputedInput) -> bool {
    input.origin.is_weak() || input.not_known
}

/// The inputs of a computed value that rests on the arguments `args` of a code command, in
/// declared order (`hbs_record.md`, "근원의 목록"): an argument that holds a name the run filled
/// with an origin gives that origin; one that holds a computed value gives the origins that
/// value rests on, in the order of the spelling table, each once; a written value, a profile's
/// value, a default and a loop variable over one give none. An entry is "not known" (L5) when a value it
/// stands for is: the name's own value, or one entry of that origin of the computed value.
fn inputs_of(args: &[(Name, PlanValue)], slots: &Slots) -> Vec<ComputedInput> {
    let mut inputs: Vec<ComputedInput> = Vec::new();
    for (arg, value) in args {
        let PlanValue::Slot(slot) = value else {
            continue;
        };
        let Slot::Filled(filled) = slots.get(*slot) else {
            continue;
        };
        let mut grounds: Vec<(Origin, bool)> = match (&filled.origin, &filled.inputs) {
            (Some(Origin::Computed), Some(rest)) => rest
                .iter()
                .map(|input| (input.origin, input.not_known))
                .collect(),
            (Some(origin), _) => vec![(*origin, filled.not_known)],
            (None, _) => Vec::new(),
        };
        grounds.sort_by_key(|(origin, _)| origin.table_place());
        let mut merged: Vec<(Origin, bool)> = Vec::with_capacity(grounds.len());
        for (origin, not_known) in grounds {
            match merged.last_mut() {
                Some((last, seen)) if *last == origin => *seen |= not_known,
                _ => merged.push((origin, not_known)),
            }
        }
        inputs.extend(merged.into_iter().map(|(origin, not_known)| ComputedInput {
            arg: arg.clone(),
            origin,
            not_known,
        }));
    }
    inputs
}

/// Why a name holds no value when a line reads it (X3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unfilled {
    /// The `let` that names it ended without a value by a verdict (fail or inconclusive).
    Failed,
    /// The `let` that names it did not end `done`, or was never reached.
    Errored,
}

/// The state of one slot of the plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    Empty,
    Filled(Filled),
    /// The line that fills it ran and gave no value.
    Missing(Unfilled),
}

/// The slots of a run, by `SlotId`.
#[derive(Clone, Debug, Default)]
pub(crate) struct Slots {
    slots: Vec<Slot>,
    /// UXR-C4 fix round 1 (package UXR-W3J): the slots a loop's new round left as an earlier
    /// round gave them, until their line sets them in this round. Only what a halt shows of a
    /// name reads it ([`Slots::earlier_round`]); the walk reads a slot as it holds (X3).
    earlier: Vec<bool>,
}

impl Slots {
    pub(crate) fn new(count: usize) -> Slots {
        Slots {
            slots: vec![Slot::Empty; count],
            earlier: vec![false; count],
        }
    }

    pub(crate) fn set(&mut self, slot: SlotId, value: Slot) {
        if let Some(place) = self.slots.get_mut(slot.0 as usize) {
            *place = value;
        }
        if let Some(earlier) = self.earlier.get_mut(slot.0 as usize) {
            *earlier = false;
        }
    }

    /// A loop's new round begins: what `slot` holds is an earlier round's until its line sets it
    /// in this round (package UXR-W3J). Nothing the walk reads changes.
    pub(crate) fn begin_round(&mut self, slot: SlotId) {
        if let Some(earlier) = self.earlier.get_mut(slot.0 as usize) {
            *earlier = true;
        }
    }

    /// Whether `slot` holds what an earlier round of a loop gave it: its line has not run in the
    /// round the walk stands in.
    pub(crate) fn earlier_round(&self, slot: SlotId) -> bool {
        self.earlier.get(slot.0 as usize).copied().unwrap_or(false)
    }

    pub(crate) fn get(&self, slot: SlotId) -> &Slot {
        self.slots.get(slot.0 as usize).unwrap_or(&Slot::Empty)
    }
}

/// A plan value at the moment its line runs, and whether it rests on a weak ground.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Resolved {
    pub(crate) value: Value,
    pub(crate) weak: bool,
}

/// The value a plan value stands for now. A slot that holds no value answers why.
pub(crate) fn resolve(value: &PlanValue, slots: &Slots) -> Result<Resolved, Unfilled> {
    let plain = |value: &Value| {
        Ok(Resolved {
            value: value.clone(),
            weak: false,
        })
    };
    match value {
        PlanValue::Literal(value) | PlanValue::Default(value) => plain(value),
        PlanValue::Dut { value, .. } => plain(value),
        PlanValue::Slot(slot) => match slots.get(*slot) {
            Slot::Filled(filled) => Ok(Resolved {
                value: filled.value.clone(),
                weak: filled.weak(),
            }),
            Slot::Missing(why) => Err(*why),
            // A slot no line filled yet: the line that fills it was never reached.
            Slot::Empty => Err(Unfilled::Errored),
        },
        // A form of value this version does not know: nothing to send or hold against.
        _ => Err(Unfilled::Errored),
    }
}

/// What a loop's variable holds for one value of its `for each`: a name's value with all that
/// name rests on, or a value the plan wrote, which rests on nothing.
pub(crate) fn listed(value: &PlanValue, slots: &Slots) -> Result<Filled, Unfilled> {
    if let PlanValue::Slot(slot) = value
        && let Slot::Filled(filled) = slots.get(*slot)
    {
        return Ok(filled.clone());
    }
    resolve(value, slots).map(|resolved| Filled {
        value: resolved.value,
        origin: None,
        not_known: false,
        inputs: None,
        lost: false,
    })
}

/// Every value of a list of arguments, in order.
pub(crate) fn resolve_args(
    args: &[(Name, PlanValue)],
    slots: &Slots,
) -> Result<(Vec<(Name, Value)>, bool), Unfilled> {
    let mut weak = false;
    let mut out = Vec::with_capacity(args.len());
    for (name, value) in args {
        let resolved = resolve(value, slots)?;
        weak |= resolved.weak;
        out.push((name.clone(), resolved.value));
    }
    Ok((out, weak))
}

/// A test with its operands resolved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Test {
    Compare {
        op: CompareOp,
        value: Value,
    },
    InRange {
        low: Value,
        high: Value,
    },
    Near {
        op: CompareOp,
        center: Value,
        tolerance: Value,
    },
    Contains(Value),
    Matches(Value),
    Occurs,
}

impl Test {
    /// The values the test holds a value against, in the order the test writes them (the
    /// `expected` of an identity mismatch).
    pub(crate) fn operands(&self) -> Vec<Value> {
        match self {
            Test::Compare { value, .. } | Test::Contains(value) | Test::Matches(value) => {
                vec![value.clone()]
            }
            Test::InRange { low, high } => vec![low.clone(), high.clone()],
            Test::Near {
                center, tolerance, ..
            } => vec![center.clone(), tolerance.clone()],
            Test::Occurs => Vec::new(),
        }
    }
}

/// The test of an observation with its operands resolved now, and whether one of them rests
/// on a weak ground (X3).
pub(crate) fn resolve_test(test: &PlanTestExpr, slots: &Slots) -> Result<(Test, bool), Unfilled> {
    let one = |value: &PlanValue| resolve(value, slots);
    Ok(match test {
        PlanTestExpr::Compare { op, value } => {
            let value = one(value)?;
            (
                Test::Compare {
                    op: *op,
                    value: value.value,
                },
                value.weak,
            )
        }
        PlanTestExpr::InRange { low, high } => {
            let (low, high) = (one(low)?, one(high)?);
            let weak = low.weak || high.weak;
            (
                Test::InRange {
                    low: low.value,
                    high: high.value,
                },
                weak,
            )
        }
        PlanTestExpr::Near {
            op,
            center,
            tolerance,
        } => {
            let (center, tolerance) = (one(center)?, one(tolerance)?);
            let weak = center.weak || tolerance.weak;
            (
                Test::Near {
                    op: *op,
                    center: center.value,
                    tolerance: tolerance.value,
                },
                weak,
            )
        }
        PlanTestExpr::Contains(value) => {
            let value = one(value)?;
            (Test::Contains(value.value), value.weak)
        }
        PlanTestExpr::Matches(value) => {
            let value = one(value)?;
            (Test::Matches(value.value), value.weak)
        }
        PlanTestExpr::Occurs => (Test::Occurs, false),
        // A form of test this version does not know: nothing to hold a value against.
        _ => return Err(Unfilled::Errored),
    })
}

/// The words of the two values of a `bool`, as the binding layer reads them (`hbs_plan`).
const TRUE: &str = "true";
const FALSE: &str = "false";

/// A value a declaration wrote (an operand of the condition that confirms a safe state), bound to
/// the declared type of what it meets, as the plan's binding binds a written value: a quantity
/// of the table with the declared dimension, a word of the enumeration, an integer, a truth
/// value, a text, an address. `None` when it does not bind (description document, section 16.11
/// "조건의 묶음").
pub(crate) fn bind(written: &ValueExpr, declared: &ValueType, units: &UnitTable) -> Option<Value> {
    match (written, declared) {
        (ValueExpr::Quantity { number, unit }, ValueType::Quantity(dimension)) => {
            let unit = units.lookup(&unit.value)?;
            (unit.dimension == *dimension).then(|| {
                Value::Quantity(Quantity {
                    value: *number,
                    unit: unit.clone(),
                })
            })
        }
        (ValueExpr::Word(word), ValueType::Enum(words)) => {
            words.contains(word).then(|| Value::Word(word.clone()))
        }
        (ValueExpr::Word(word), ValueType::Bool) => match word.as_str() {
            TRUE => Some(Value::Bool(true)),
            FALSE => Some(Value::Bool(false)),
            _ => None,
        },
        (ValueExpr::Number(number), ValueType::Int) => {
            (number.scale() == 0).then(|| Value::Int(number.mantissa()))
        }
        (ValueExpr::Integer { value, .. }, ValueType::Int) => Some(Value::Int(*value)),
        (ValueExpr::Number(number), ValueType::Address) => {
            if number.scale() != 0 {
                return None;
            }
            u64::try_from(number.mantissa()).ok().map(Value::Address)
        }
        (
            ValueExpr::Integer {
                value,
                radix: Radix::Hex | Radix::Binary,
            },
            ValueType::Address,
        ) => u64::try_from(*value).ok().map(Value::Address),
        (ValueExpr::Text(text), ValueType::Text) => Some(Value::Text(text.clone())),
        (ValueExpr::Bytes(bytes), ValueType::Bytes) => Some(Value::Bytes(bytes.clone())),
        _ => None,
    }
}

/// The test of a written condition with its values bound to the field's type. `None` when a
/// value does not bind or the test is a form the profile cannot write against a level.
pub(crate) fn bind_test(
    written: &ConditionTest,
    declared: &ValueType,
    units: &UnitTable,
) -> Option<Test> {
    let one = |value: &ValueExpr| bind(value, declared, units);
    match written {
        ConditionTest::Compare { op, value } => match &value.value {
            ValueExpr::Toleranced { center, tolerance } => {
                let center = one(&center.value)?;
                let ValueExpr::Quantity { number, unit } = &tolerance.value else {
                    return None;
                };
                let unit = units.lookup(&unit.value)?;
                Some(Test::Near {
                    op: op.value,
                    center,
                    tolerance: Value::Quantity(Quantity {
                        value: *number,
                        unit: unit.clone(),
                    }),
                })
            }
            other => Some(Test::Compare {
                op: op.value,
                value: one(other)?,
            }),
        },
        ConditionTest::InRange { low, high } => Some(Test::InRange {
            low: one(&low.value)?,
            high: one(&high.value)?,
        }),
        ConditionTest::Contains(value) => {
            Some(Test::Contains(bind(&value.value, &ValueType::Text, units)?))
        }
        ConditionTest::Matches(value) => {
            Some(Test::Matches(bind(&value.value, &ValueType::Text, units)?))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    //! The inputs of a computed value (`inputs_of`, review F4, judgment J132 4): the arguments in
    //! declared order; per argument the origins in the order of the spelling table, each once;
    //! an entry "not known" when a value of that origin it stands for is. Mutations caught: the
    //! arguments taken in another order, a computed argument's origins left in the order its
    //! inputs list them or repeated, the "not known" of a merged origin dropped, a written value
    //! or a loop variable giving an input, a name's own "not known" lost.

    use hbs_plan::{PlanValue, SlotId};
    use hbs_record::version5::ComputedInput;
    use hbs_schema::{Name, Origin, Value};

    use super::{Filled, Slot, Slots, computed_of, inputs_of, weak_input};

    fn name(text: &str) -> Name {
        Name::new(text).unwrap_or_else(|| panic!("{text} is a name"))
    }

    fn input(arg: &str, origin: Origin, not_known: bool) -> ComputedInput {
        ComputedInput {
            arg: name(arg),
            origin,
            not_known,
        }
    }

    fn filled(origin: Option<Origin>, not_known: bool, inputs: Option<Vec<ComputedInput>>) -> Slot {
        Slot::Filled(Filled {
            value: Value::Int(1),
            origin,
            not_known,
            inputs,
            lost: false,
        })
    }

    #[test]
    fn the_inputs_follow_the_arguments_and_the_spelling_table_each_origin_once() {
        let mut slots = Slots::new(4);
        slots.set(SlotId(0), filled(Some(Origin::Measured), false, None));
        slots.set(
            SlotId(1),
            filled(
                Some(Origin::Computed),
                false,
                Some(vec![
                    input("x", Origin::Measured, false),
                    input("y", Origin::SetpointReadback, true),
                    input("z", Origin::Measured, true),
                    input("w", Origin::CommandedUnconfirmed, false),
                ]),
            ),
        );
        // A loop variable: the plan wrote it.
        slots.set(SlotId(2), filled(None, false, None));
        // A name whose own value is the "not known" word of its field.
        slots.set(
            SlotId(3),
            filled(Some(Origin::SetpointReadback), true, None),
        );
        let args = vec![
            (name("d"), PlanValue::Slot(SlotId(3))),
            (name("a"), PlanValue::Slot(SlotId(0))),
            (name("b"), PlanValue::Literal(Value::Int(2))),
            (name("c"), PlanValue::Slot(SlotId(1))),
            (name("e"), PlanValue::Slot(SlotId(2))),
        ];
        let inputs = inputs_of(&args, &slots);
        assert_eq!(
            inputs,
            [
                input("d", Origin::SetpointReadback, true),
                input("a", Origin::Measured, false),
                input("c", Origin::CommandedUnconfirmed, false),
                input("c", Origin::SetpointReadback, true),
                input("c", Origin::Measured, true),
            ]
        );
        let weak: Vec<bool> = inputs.iter().map(weak_input).collect();
        assert_eq!(weak, [true, false, true, true, true]);
    }

    /// A computed value rests on an aggregate that lost samples when an argument of its call
    /// does. Catches a calculation that makes such a value judgeable.
    #[test]
    fn a_computed_value_of_a_lost_one_is_lost() {
        let mut slots = Slots::new(2);
        slots.set(SlotId(0), filled(Some(Origin::Measured), false, None));
        slots.set(
            SlotId(1),
            Slot::Filled(Filled {
                value: Value::Int(1),
                origin: Some(Origin::Measured),
                not_known: false,
                inputs: None,
                lost: true,
            }),
        );
        let a = (name("a"), PlanValue::Slot(SlotId(0)));
        let b = (name("b"), PlanValue::Slot(SlotId(1)));
        assert!(!computed_of(std::slice::from_ref(&a), &slots).lost);
        assert!(computed_of(&[a, b], &slots).lost);
    }
}
