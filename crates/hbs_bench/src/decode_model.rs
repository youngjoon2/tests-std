//! Decoding the tree of a simulation model (`*.sim.toml`): start states and rules with the
//! effects `draw`, `emit` and `put` (contract 16 section 5, contract 24 section 5.1), and the
//! answer rules, whose `on` names the verb calls they answer (package FX-TWIN, section 5.5).

use hbs_schema::{
    Decoded, Dimension, Name, Nanos, Spanned, Tree, TreeEntry, TreeKind, TreeTable, TreeValue,
    UnitTable, Value,
};
use hbs_script::{Condition, ConditionTest, Operand, ValueExpr, parse_condition};

use crate::kind::BenchKind;
use crate::model::{InitialState, Rule, RuleEffect, SimModel};
use crate::read::{self, Findings, element_of, every, place_of};

/// The keys of a rule that give it an effect.
const EFFECT_KEYS: [&str; 3] = ["draw", "emit", "put"];

/// The keys of an answer rule (one with `on`) that give it an effect: an answer happens at an
/// instant, and a `draw` lasts while a rule is active, which an answer rule never is.
const ANSWER_EFFECT_KEYS: [&str; 2] = ["emit", "put"];

/// Decodes the tree of a `*.sim.toml`.
///
/// The value is `None` when any diagnostic is an error. Whether the roles, state names,
/// inputs, readings, fields and tables it names exist, and what type each text of an effect
/// has, is not looked at here: the twin world checks them against the role's type.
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

/// One rule: its conditions, its delay and its effects. The effects are in the file order of
/// their keys, and the inputs of a `draw` in their order at its place. A rule with `on` is an
/// answer rule (section 5.5): its `on` stands among the effects at the place of its key, it
/// takes no `draw` (the later of the two keys is `key-conflict`), and its effects are `emit`
/// and `put`.
fn rule(found: &mut Findings, table: &TreeTable, units: &UnitTable, place: &str) -> Option<Rule> {
    let mut when = None;
    let mut after = None;
    let mut effects: Vec<Option<Vec<RuleEffect>>> = Vec::new();
    for entry in &table.entries {
        let key = entry.key.as_str();
        let at = place_of(place, key);
        let value = &entry.value;
        match key {
            "when" => when = conditions(found, value, &at),
            "after" => after = delay(found, value, units, &at),
            "draw" => effects.push(draws(found, value, units, &at)),
            "emit" => effects.push(emit(found, value, &at).map(|effect| vec![effect])),
            "put" => effects.push(put(found, value, &at).map(|effect| vec![effect])),
            "on" => effects.push(trigger(found, value, &at).map(|effect| vec![effect])),
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, &at),
        }
    }
    read::require(found, table, place, &["when", "after"]);
    let keyed = |key: &str| table.entries.iter().find(|entry| entry.key == key);
    let effect_keys: &[&str] = match (keyed("on"), keyed("draw")) {
        (None, _) => &EFFECT_KEYS,
        (Some(on), draw) => {
            if let Some(draw) = draw {
                let later = if on.key_range.start < draw.key_range.start {
                    draw
                } else {
                    on
                };
                found.add(
                    BenchKind::KeyConflict,
                    later.key_range,
                    &place_of(place, &later.key),
                );
            }
            &ANSWER_EFFECT_KEYS
        }
    };
    if effect_keys.iter().all(|key| table.get(key).is_none()) {
        found.add(BenchKind::EffectMissing, table.range, place);
    }
    let effects = every(effects.into_iter())?;
    Some(Rule {
        when: when?,
        after: after?,
        effects: effects.into_iter().flatten().collect(),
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
        Ok(condition) => match model_form(&condition) {
            Ok(()) => return Some(condition),
            Err(kind) => kind,
        },
        Err(_) => BenchKind::ConditionInvalid,
    };
    found.add(kind, item.range, place);
    None
}

/// Whether a condition is of the forms a model reads (contract 24, `hbs_bench.md` 5.1): the
/// left side is `role.reading[.field]`, with arguments or without, and the test is a
/// comparison or a range whose values, like the arguments' values, are numbers, quantities,
/// words, `0x`/`0b` integers, strings or bytes.
///
/// Every other form of the grammar is refused with the kind of its side: a source that is no
/// reading (a bare name, `call`, `$`) or a source alone ("it happens", which only an event
/// reads) is `operand-not-allowed`; the tests `contains` and `matches`, and a value with a
/// tolerance or a `$` reference, are `condition-invalid`. The left side is looked at first.
/// Whether a reading is an event is the type's to know (contract 25 checks it).
fn model_form(condition: &Condition) -> Result<(), BenchKind> {
    let Operand::Reading { args, .. } = &condition.left else {
        return Err(BenchKind::OperandNotAllowed);
    };
    let values: Vec<&ValueExpr> = match &condition.test {
        ConditionTest::Compare { value, .. } => vec![&value.value],
        ConditionTest::InRange { low, high } => vec![&low.value, &high.value],
        ConditionTest::Occurs => return Err(BenchKind::OperandNotAllowed),
        _ => return Err(BenchKind::ConditionInvalid),
    };
    let arguments = args.iter().map(|argument| &argument.value.value);
    if arguments.chain(values).all(is_model_value) {
        Ok(())
    } else {
        Err(BenchKind::ConditionInvalid)
    }
}

/// A number, a quantity, a word, a prefixed integer, a string or bytes.
fn is_model_value(value: &ValueExpr) -> bool {
    matches!(
        value,
        ValueExpr::Number(_)
            | ValueExpr::Quantity { .. }
            | ValueExpr::Word(_)
            | ValueExpr::Integer { .. }
            | ValueExpr::Text(_)
            | ValueExpr::Raw(_)
            | ValueExpr::Bytes(_)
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

/// `emit = { role = "<role>", <event reading> = <value> }`: `role` and exactly one other key,
/// the event reading. A string value is the text of the reading's default field; a table
/// gives a text per field, in file order. A second reading key is `key-conflict`.
fn emit(found: &mut Findings, value: &TreeValue, place: &str) -> Option<RuleEffect> {
    let table = read::table(found, value, place)?;
    let mut role = None;
    let mut reading: Option<Option<(Name, Fields)>> = None;
    for entry in &table.entries {
        let at = place_of(place, &entry.key);
        if entry.key == "role" {
            role = read::name(found, &entry.value, &at);
        } else if reading.is_some() {
            found.add(BenchKind::KeyConflict, entry.key_range, &at);
        } else {
            let name = read::key_name(found, entry, &at);
            let fields = event_fields(found, &entry.value, &at);
            reading = Some(name.zip(fields));
        }
    }
    read::require(found, table, place, &["role"]);
    let Some(reading) = reading else {
        found.add(BenchKind::EffectMissing, table.range, place);
        return None;
    };
    let (reading, fields) = reading?;
    Some(RuleEffect::Emit {
        role: role?,
        reading,
        fields,
    })
}

/// The texts of an event, each with the field it is for (`None`: the default field).
type Fields = Vec<(Option<Name>, Spanned<String>)>;

/// The value of an `emit` reading key: a string for the default field, or a table of field
/// texts that is not empty.
fn event_fields(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Fields> {
    let table = match &value.kind {
        TreeKind::Text(_) => {
            let text = read::spanned_text(found, value, place)?;
            return Some(vec![(None, text)]);
        }
        TreeKind::Table(table) => table,
        _ => {
            found.add(BenchKind::ValueType, value.range, place);
            return None;
        }
    };
    if table.entries.is_empty() {
        found.add(BenchKind::EffectMissing, table.range, place);
        return None;
    }
    every(table.entries.iter().map(|field| {
        let at = place_of(place, &field.key);
        let name = read::key_name(found, field, &at);
        let text = read::spanned_text(found, &field.value, &at);
        name.zip(text).map(|(name, text)| (Some(name), text))
    }))
}

/// `put = { role = "<role>", table = "<table>", key = "<text>", value = "<text>" }`: all four
/// keys are required; the key and the value are texts as written.
fn put(found: &mut Findings, value: &TreeValue, place: &str) -> Option<RuleEffect> {
    let table = read::table(found, value, place)?;
    let mut role = None;
    let mut named = None;
    let mut key = None;
    let mut written = None;
    for entry in &table.entries {
        let at = place_of(place, &entry.key);
        let value = &entry.value;
        match entry.key.as_str() {
            "role" => role = read::name(found, value, &at),
            "table" => named = read::name(found, value, &at),
            "key" => key = read::spanned_text(found, value, &at),
            "value" => written = read::spanned_text(found, value, &at),
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, &at),
        }
    }
    read::require(found, table, place, &["role", "table", "key", "value"]);
    Some(RuleEffect::Put {
        role: role?,
        table: named?,
        key: key?,
        value: written?,
    })
}

/// The arguments of a call an answer rule answers, each with the parameter it is for.
type Arguments = Vec<(Name, Spanned<String>)>;

/// `on = { role = "<role>", <verb> = { <parameter> = "<text>", ... } }` (section 5.5): `role`
/// and exactly one other key, the verb whose calls the rule answers. Its value is a table of
/// argument texts, in file order; an empty table answers every call of the verb. A second verb
/// key is `key-conflict`; without one the `on` table has `key-missing`.
fn trigger(found: &mut Findings, value: &TreeValue, place: &str) -> Option<RuleEffect> {
    let table = read::table(found, value, place)?;
    let mut role = None;
    let mut verb: Option<Option<(Name, Arguments)>> = None;
    for entry in &table.entries {
        let at = place_of(place, &entry.key);
        if entry.key == "role" {
            role = read::name(found, &entry.value, &at);
        } else if verb.is_some() {
            found.add(BenchKind::KeyConflict, entry.key_range, &at);
        } else {
            let name = read::key_name(found, entry, &at);
            let args = arguments(found, &entry.value, &at);
            verb = Some(name.zip(args));
        }
    }
    read::require(found, table, place, &["role"]);
    let Some(verb) = verb else {
        found.add_words(
            BenchKind::KeyMissing,
            table.range,
            format!("{place}: Missing the verb whose calls the rule answers."),
            format!("{place}: 규칙이 답할 호출의 동작 키가 없다"),
        );
        return None;
    };
    let (verb, args) = verb?;
    Some(RuleEffect::On {
        role: role?,
        verb,
        args,
    })
}

/// The value of the verb key of `on`: a table of argument texts, each under the name of its
/// parameter, in file order. It may be empty.
fn arguments(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Arguments> {
    let table = read::table(found, value, place)?;
    every(table.entries.iter().map(|arg| {
        let at = place_of(place, &arg.key);
        let name = read::key_name(found, arg, &at);
        let text = read::spanned_text(found, &arg.value, &at);
        name.zip(text)
    }))
}

#[cfg(test)]
mod tests {
    use hbs_schema::{Decimal, Name, Spanned, TypeName};
    use hbs_script::{
        Argument, Call, CompareOp, Condition, ConditionTest, Operand, Radix, Reference, ValueExpr,
    };
    use hbs_text::ByteRange;

    use super::model_form;
    use crate::kind::BenchKind;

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

    fn argument(value: ValueExpr) -> Argument {
        Argument {
            name: name("addr"),
            value: spanned(value),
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

    /// The values a model reads, as the value of a comparison, an end of a range, or the
    /// value of an argument.
    fn model_values() -> Vec<ValueExpr> {
        vec![
            twelve(),
            ValueExpr::Quantity {
                number: decimal(12),
                unit: spanned("V".to_owned()),
            },
            ValueExpr::Word(name("on").value),
            ValueExpr::Integer {
                value: 0x2000_0000,
                radix: Radix::Hex,
            },
            ValueExpr::Integer {
                value: 5,
                radix: Radix::Binary,
            },
            ValueExpr::Text("BOOT OK".to_owned()),
            ValueExpr::Raw("BOOT OK".to_owned()),
            ValueExpr::Bytes(vec![0x01, 0x02]),
        ]
    }

    /// The values a model does not read: a tolerance and the two references.
    fn later_values() -> Vec<ValueExpr> {
        vec![
            ValueExpr::Toleranced {
                center: Box::new(spanned(twelve())),
                tolerance: Box::new(spanned(twelve())),
            },
            ValueExpr::Reference(Reference::Name {
                name: name("level").value,
                field: None,
            }),
            ValueExpr::Reference(Reference::Dut {
                path: vec![name("rail").value],
            }),
        ]
    }

    #[test]
    fn readings_with_arguments_and_every_value_of_contract_24_are_model_forms() {
        for value in model_values() {
            for test in [
                equals(value.clone()),
                ConditionTest::InRange {
                    low: spanned(twelve()),
                    high: spanned(value.clone()),
                },
            ] {
                assert_eq!(model_form(&of(reading(Vec::new()), test.clone())), Ok(()));
                let with_argument = reading(vec![argument(value.clone())]);
                assert_eq!(model_form(&of(with_argument, test)), Ok(()));
            }
        }
    }

    #[test]
    fn a_source_that_is_no_reading_or_stands_alone_is_operand_not_allowed() {
        let call = Call {
            name: spanned(match TypeName::new("power_up") {
                Some(name) => name,
                None => panic!("no type name"),
            }),
            primary: None,
            args: Vec::new(),
        };
        let reference = Operand::Reference(spanned(Reference::Name {
            name: name("level").value,
            field: None,
        }));
        for condition in [
            of(Operand::Bare(name("output")), equals(twelve())),
            of(Operand::Call(call), equals(twelve())),
            of(reference, equals(twelve())),
            of(reading(Vec::new()), ConditionTest::Occurs),
            // The left side is looked at before the value.
            of(
                Operand::Bare(name("output")),
                equals(later_values()[0].clone()),
            ),
        ] {
            assert_eq!(
                model_form(&condition),
                Err(BenchKind::OperandNotAllowed),
                "{condition:?}"
            );
        }
    }

    #[test]
    fn a_text_test_or_a_value_a_model_does_not_read_is_condition_invalid() {
        let text = || spanned(ValueExpr::Text("on".to_owned()));
        let mut refused = vec![
            of(reading(Vec::new()), ConditionTest::Contains(text())),
            of(reading(Vec::new()), ConditionTest::Matches(text())),
        ];
        for value in later_values() {
            refused.push(of(reading(Vec::new()), equals(value.clone())));
            refused.push(of(
                reading(Vec::new()),
                ConditionTest::InRange {
                    low: spanned(value.clone()),
                    high: spanned(twelve()),
                },
            ));
            refused.push(of(reading(vec![argument(value)]), equals(twelve())));
        }
        for condition in refused {
            assert_eq!(
                model_form(&condition),
                Err(BenchKind::ConditionInvalid),
                "{condition:?}"
            );
        }
    }
}
