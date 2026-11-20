//! Decoding the tree of a simulation model (`*.sim.toml`), the stage-1 subset (contract 16,
//! section 5).

use hbs_schema::{
    Decoded, DiagnosticKind, Dimension, Name, Nanos, Tree, TreeEntry, TreeTable, TreeValue,
    UnitTable, Value,
};
use hbs_script::{Condition, ConditionTest, Operand, ValueExpr, parse_condition};

use crate::kind::BenchKind;
use crate::model::{InitialState, Rule, RuleEffect, SimModel};
use crate::read::{self, Findings, element_of, every, place_of};

/// Decodes the tree of a `*.sim.toml`.
///
/// The value is `None` when any diagnostic is an error. Whether the roles, state names,
/// inputs and readings it names exist is not looked at here: the twin world checks them.
pub fn decode_sim_model(tree: &Tree, units: &UnitTable) -> Decoded<SimModel> {
    let mut found = Findings::new();
    let mut initial = Some(Vec::new());
    let mut rules = Some(Vec::new());
    for entry in &tree.root.entries {
        let key = entry.key.as_str();
        match key {
            // Without `schema` the model is schema 1 (OD-21).
            "schema" => read::schema(&mut found, &entry.value, key),
            "initial" => initial = start_states(&mut found, entry, units),
            "rule" => rules = rules_of(&mut found, entry, units),
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, key),
        }
    }
    let model = match (initial, rules) {
        (Some(initial), Some(rules)) => Some(SimModel { initial, rules }),
        _ => None,
    };
    found.finish(model)
}

/// The `initial` table: the start state of one role's twin per entry, in key order (OD-4).
fn start_states(
    found: &mut Findings,
    entry: &TreeEntry,
    units: &UnitTable,
) -> Option<Vec<InitialState>> {
    let table = read::table(found, &entry.value, "initial")?;
    every(
        table
            .entries
            .iter()
            .map(|item| start_state(found, item, units)),
    )
}

/// `[initial.<role>]`: state names with their values, in file order.
fn start_state(found: &mut Findings, item: &TreeEntry, units: &UnitTable) -> Option<InitialState> {
    let place = place_of("initial", &item.key);
    let role = read::key_name(found, item, &place);
    let table = read::table(found, &item.value, &place)?;
    let values = every(table.entries.iter().map(|entry| {
        let at = place_of(&place, &entry.key);
        let state = read::key_name(found, entry, &at);
        let value = start_value(found, &entry.value, units, &at);
        state.zip(value)
    }));
    Some(InitialState {
        role: role?,
        values: values?,
    })
}

/// A start value: a string that is a name is an enumeration word, any other string is read
/// as a quantity. A name starts with a letter or `_` and a quantity with a sign, a digit or
/// `.`, so no text is both.
fn start_value(
    found: &mut Findings,
    value: &TreeValue,
    units: &UnitTable,
    place: &str,
) -> Option<Value> {
    let text = read::text(found, value, place)?;
    match Name::new(text) {
        Some(word) => Some(Value::Word(word)),
        None => read::quantity_text(found, text, value.range, units, place).map(Value::Quantity),
    }
}

/// `[[rule]]`: an array whose elements are tables, one rule each, in order.
fn rules_of(found: &mut Findings, entry: &TreeEntry, units: &UnitTable) -> Option<Vec<Rule>> {
    let items = read::array(found, &entry.value, "rule")?;
    every(items.iter().enumerate().map(|(index, item)| {
        let place = element_of("rule", index);
        let table = read::table(found, item, &place)?;
        rule(found, table, units, &place)
    }))
}

/// One rule: its conditions, its delay and its effects.
fn rule(found: &mut Findings, table: &TreeTable, units: &UnitTable, place: &str) -> Option<Rule> {
    let mut when = None;
    let mut after = None;
    let mut effects = Some(Vec::new());
    for entry in &table.entries {
        let key = entry.key.as_str();
        let at = place_of(place, key);
        match key {
            "when" => when = conditions(found, &entry.value, &at),
            "after" => after = delay(found, &entry.value, units, &at),
            "draw" => effects = draws(found, &entry.value, units, &at),
            // Contract 24 adds it.
            "emit" => found.add(BenchKind::NotSupportedYet, entry.key_range, &at),
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, &at),
        }
    }
    read::require(found, table, place, &["when", "after"]);
    if table.get("draw").is_none() && table.get("emit").is_none() {
        found.add(BenchKind::EffectMissing, table.range, place);
    }
    Some(Rule {
        when: when?,
        after: after?,
        effects: effects?,
    })
}

/// `when`: one condition per string, in order. An empty array is a rule that always holds.
fn conditions(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Vec<Condition>> {
    let items = read::array(found, value, place)?;
    every(
        items
            .iter()
            .enumerate()
            .map(|(index, item)| condition(found, item, &element_of(place, index))),
    )
}

/// One `when` string, read by the condition grammar of `.hbt`. The condition keeps the
/// ranges inside its own text; a finding goes on the whole string value, because escapes in
/// the string would put the two kinds of offset apart.
///
/// A condition of a form this crate does not read yet is `not-supported-yet` before anything
/// else, whatever the parser made of it (plan W-4): the full parser types the forms of
/// contract 22, and [`is_model_form`] refuses them here. The parser of stage 1 refuses them
/// itself with the subset marker, whose spelling is one in every crate (plan C-7).
fn condition(found: &mut Findings, item: &TreeValue, place: &str) -> Option<Condition> {
    let text = read::text(found, item, place)?;
    let kind = match parse_condition(text) {
        Ok(condition) if !is_model_form(&condition) => BenchKind::NotSupportedYet,
        Ok(condition) if matches!(condition.left, Operand::Reading { .. }) => {
            return Some(condition);
        }
        // A model reads `role.reading[.field]` only (plan 2.4).
        Ok(_) => BenchKind::OperandNotAllowed,
        Err(refused) if refused.kind == DiagnosticKind(BenchKind::NotSupportedYet.as_str()) => {
            BenchKind::NotSupportedYet
        }
        Err(_) => BenchKind::ConditionInvalid,
    };
    found.add(kind, item.range, place);
    None
}

/// Whether a condition is of the forms a model reads in stage 1: a left operand
/// `role.reading[.field]` without arguments or a bare name (which has its own finding), and a
/// comparison with, or a range of, numbers, quantities and words. Every other form of the
/// grammar (contract 22: a `call` or `$` source, reading arguments, a source alone,
/// `contains`, `matches`, a string, a tolerance or a prefixed integer as the value) is not.
fn is_model_form(condition: &Condition) -> bool {
    let left = match &condition.left {
        Operand::Reading { args, .. } => args.is_empty(),
        Operand::Bare(_) => true,
        _ => false,
    };
    let values = match &condition.test {
        ConditionTest::Compare { value, .. } => is_model_value(&value.value),
        ConditionTest::InRange { low, high } => {
            is_model_value(&low.value) && is_model_value(&high.value)
        }
        _ => false,
    };
    left && values
}

/// A number, a quantity or a word.
fn is_model_value(value: &ValueExpr) -> bool {
    matches!(
        value,
        ValueExpr::Number(_) | ValueExpr::Quantity { .. } | ValueExpr::Word(_)
    )
}

/// `after`: a duration in whole nanoseconds.
fn delay(found: &mut Findings, value: &TreeValue, units: &UnitTable, place: &str) -> Option<Nanos> {
    let duration = read::quantity(found, value, units, Some(Dimension::Duration), place)?;
    match duration.to_nanos() {
        Ok(nanos) => Some(nanos),
        Err(_) => {
            found.add(BenchKind::ValueType, value.range, place);
            None
        }
    }
}

/// `draw`: the role, and one effect per other key, in file order. The dimension of an input
/// is the type's to know.
fn draws(
    found: &mut Findings,
    value: &TreeValue,
    units: &UnitTable,
    place: &str,
) -> Option<Vec<RuleEffect>> {
    let table = read::table(found, value, place)?;
    let mut role = None;
    let mut inputs = Vec::new();
    for entry in &table.entries {
        let at = place_of(place, &entry.key);
        if entry.key == "role" {
            role = read::name(found, &entry.value, &at);
        } else {
            let input = read::key_name(found, entry, &at);
            let amount = read::quantity(found, &entry.value, units, None, &at);
            inputs.push(input.zip(amount));
        }
    }
    read::require(found, table, place, &["role"]);
    if inputs.is_empty() {
        found.add(BenchKind::EffectMissing, table.range, place);
    }
    let role = role?;
    let inputs = every(inputs.into_iter())?;
    Some(
        inputs
            .into_iter()
            .map(|(input, value)| RuleEffect::Draw {
                role: role.clone(),
                input,
                value,
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use hbs_schema::{Decimal, Name, Spanned, TypeName};
    use hbs_script::{
        Argument, Call, CompareOp, Condition, ConditionTest, Operand, Reference, ValueExpr,
    };
    use hbs_text::ByteRange;

    use super::is_model_form;

    const AT: ByteRange = ByteRange { start: 0, end: 1 };

    fn spanned<T>(value: T) -> Spanned<T> {
        Spanned { value, range: AT }
    }

    fn name(text: &str) -> Spanned<Name> {
        match Name::new(text) {
            Some(name) => spanned(name),
            None => panic!("`{text}` is no name"),
        }
    }

    fn reading(args: Vec<Argument>) -> Operand {
        Operand::Reading {
            role: name("main"),
            reading: name("voltage"),
            field: None,
            args,
        }
    }

    fn decimal(mantissa: i128) -> Decimal {
        match Decimal::from_parts(mantissa, 0) {
            Some(decimal) => decimal,
            None => panic!("{mantissa} is no decimal"),
        }
    }

    fn twelve() -> ValueExpr {
        ValueExpr::Number(decimal(12))
    }

    fn equals(value: ValueExpr) -> ConditionTest {
        ConditionTest::Compare {
            op: spanned(CompareOp::Eq),
            value: spanned(value),
        }
    }

    fn of(left: Operand, test: ConditionTest) -> Condition {
        Condition {
            range: AT,
            left,
            test,
        }
    }

    #[test]
    fn the_stage_1_forms_are_model_forms() {
        let word = || ValueExpr::Word(name("on").value);
        let volts = || ValueExpr::Quantity {
            number: decimal(12),
            unit: spanned("V".to_owned()),
        };
        for test in [
            equals(twelve()),
            equals(word()),
            equals(volts()),
            ConditionTest::InRange {
                low: spanned(twelve()),
                high: spanned(volts()),
            },
        ] {
            assert!(is_model_form(&of(reading(Vec::new()), test.clone())));
            // A bare name is a stage-1 form: its own finding is `operand-not-allowed`.
            assert!(is_model_form(&of(Operand::Bare(name("output")), test)));
        }
    }

    #[test]
    fn every_later_form_of_a_condition_is_no_model_form() {
        let text = || ValueExpr::Text("on".to_owned());
        let call = Call {
            name: spanned(match TypeName::new("power_up") {
                Some(name) => name,
                None => panic!("no type name"),
            }),
            primary: None,
            args: Vec::new(),
        };
        let argument = Argument {
            name: name("channel"),
            value: spanned(twelve()),
        };
        let later_values = [
            text(),
            ValueExpr::Raw("on".to_owned()),
            ValueExpr::Bytes(vec![0x0c]),
            ValueExpr::Integer {
                value: 12,
                radix: hbs_script::Radix::Hex,
            },
            ValueExpr::Reference(Reference::Name {
                name: name("level").value,
                field: None,
            }),
            ValueExpr::Reference(Reference::Dut {
                path: vec![name("rail").value],
            }),
            ValueExpr::Toleranced {
                center: Box::new(spanned(twelve())),
                tolerance: Box::new(spanned(twelve())),
            },
        ];
        let mut later = vec![
            of(reading(vec![argument]), equals(twelve())),
            of(Operand::Call(call), equals(twelve())),
            of(
                Operand::Reference(spanned(Reference::Name {
                    name: name("level").value,
                    field: None,
                })),
                equals(twelve()),
            ),
            of(reading(Vec::new()), ConditionTest::Occurs),
            of(
                reading(Vec::new()),
                ConditionTest::Contains(spanned(text())),
            ),
            of(reading(Vec::new()), ConditionTest::Matches(spanned(text()))),
        ];
        for value in later_values {
            later.push(of(reading(Vec::new()), equals(value.clone())));
            later.push(of(
                reading(Vec::new()),
                ConditionTest::InRange {
                    low: spanned(twelve()),
                    high: spanned(value),
                },
            ));
        }
        for condition in later {
            assert!(!is_model_form(&condition), "{condition:?}");
        }
    }
}
