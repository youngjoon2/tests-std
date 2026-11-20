//! Decoding the tree of a simulation model (`*.sim.toml`), the stage-1 subset (contract 16,
//! section 5).

use hbs_schema::{
    Decoded, DiagnosticKind, Dimension, Name, Nanos, Tree, TreeEntry, TreeTable, TreeValue,
    UnitTable, Value,
};
use hbs_script::{Condition, Operand, ScriptKind, parse_condition};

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
fn condition(found: &mut Findings, item: &TreeValue, place: &str) -> Option<Condition> {
    let text = read::text(found, item, place)?;
    let kind = match parse_condition(text) {
        Ok(condition) if matches!(condition.left, Operand::Reading { .. }) => {
            return Some(condition);
        }
        // A model reads `role.reading[.field]` only (plan 2.4).
        Ok(_) => BenchKind::OperandNotAllowed,
        Err(refused) if refused.kind == DiagnosticKind(ScriptKind::NotSupportedYet.as_str()) => {
            BenchKind::NotSupportedYet
        }
        Err(_) => BenchKind::ConditionInvalid,
    };
    found.add(kind, item.range, place);
    None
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
