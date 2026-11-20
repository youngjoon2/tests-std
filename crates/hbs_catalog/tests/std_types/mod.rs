//! The hand-made std types of contract 24 (`hbs_catalog.md` 17) against the rules of the
//! document they must satisfy: the type set (O1), the invariants of section 3 widened by
//! 16.1, the twin rule `twin-incomplete` (16.9), the pair rule `pair-incomplete` (16.3) and
//! the references of 16.10. The demo pack's type of contract 30 (`demo_fan_v1`) is held to the
//! same rules, as 16.9 says. The rules are written here from the document; the decoder that
//! reports them is the wave package's.

use hbs_catalog::fixtures::{
    demo_fan_v1, std_can_v1, std_console_v1, std_debugger_v1, std_raw_v1, std_relay_v1,
    std_supply_v1,
};
use hbs_catalog::{
    DeviceType, EffectDecl, Reading, ReadingClass, SafeDecl, SafeState, Timing, TwinEmit, TwinExpr,
};
use hbs_schema::fixtures::name;
use hbs_schema::{Dimension, EffectClass, Name, ValueType};

fn std_types() -> [DeviceType; 6] {
    [
        std_supply_v1(),
        std_relay_v1(),
        std_debugger_v1(),
        std_console_v1(),
        std_can_v1(),
        std_raw_v1(),
    ]
}

/// The types the rules of 16.1, 16.3, 16.9 and 16.10 are checked on: the six std types and the
/// demo pack's type.
fn checked_types() -> Vec<DeviceType> {
    let mut types = std_types().to_vec();
    types.push(demo_fan_v1());
    types
}

/// The safe states a role of the type can reach: the fixed one, or every position's.
fn safe_states(kind: &DeviceType) -> Vec<&SafeState> {
    match &kind.safe {
        SafeDecl::Fixed(state) => vec![state],
        SafeDecl::ByRole { positions, .. } => positions
            .iter()
            .filter_map(|position| position.reach.as_ref())
            .collect(),
        SafeDecl::None => Vec::new(),
    }
}

/// The bare name a safe state confirms with.
fn confirmed_reading(state: &SafeState) -> &Name {
    match &state.confirm.left {
        hbs_script::Operand::Bare(name) => &name.value,
        other => panic!("a confirm reads {other:?}"),
    }
}

fn level<'k>(kind: &'k DeviceType, name: &Name) -> Option<&'k Reading> {
    kind.reading(name)
        .filter(|reading| reading.class == ReadingClass::Level)
}

/// O1 (S2-C decisions 3, ADR 0024): the default five types and the `raw` endpoint; the five
/// have twins, `raw` declares `twin = "none"` and `safe = "none"`.
#[test]
fn the_std_pack_holds_the_five_types_with_twins_and_the_raw_endpoint() {
    let types = std_types();
    let ids: Vec<String> = types
        .iter()
        .map(|kind| format!("{}@{}", kind.id.name.as_str(), kind.id.major))
        .collect();
    assert_eq!(
        ids,
        [
            "supply@1",
            "relay@1",
            "debugger@1",
            "console@1",
            "can@1",
            "raw@1"
        ]
    );
    let with_twin: Vec<&str> = types
        .iter()
        .filter(|kind| kind.twin.is_some())
        .map(|kind| kind.id.name.as_str())
        .collect();
    assert_eq!(with_twin, ["supply", "relay", "debugger", "console", "can"]);
    let raw = std_raw_v1();
    assert_eq!(raw.twin, None);
    assert_eq!(raw.safe, SafeDecl::None);
    assert!(raw.readings.is_empty());
}

/// Section 3 and 16.1: one name space for verbs, readings and streams; every reference of a
/// member resolves; required is false exactly with a default or a filter; the words that mean
/// "not known" are words of their field.
#[test]
fn every_type_keeps_the_invariants_of_a_decoded_type() {
    for kind in checked_types() {
        let label = kind.id.name.as_str().to_owned();
        let mut members: Vec<&Name> = kind.verbs.iter().map(|verb| &verb.name).collect();
        members.extend(kind.readings.iter().map(|reading| &reading.name));
        members.extend(kind.streams.iter().map(|stream| &stream.name));
        for (at, member) in members.iter().enumerate() {
            assert!(
                !members[at + 1..].contains(member),
                "{label}: {member:?} twice"
            );
        }
        let groups_of = kind
            .verbs
            .iter()
            .map(|verb| &verb.group)
            .chain(kind.readings.iter().map(|reading| &reading.group))
            .chain(kind.streams.iter().map(|stream| &stream.group));
        for group in groups_of.flatten() {
            assert!(kind.groups.contains(group), "{label}: {group:?}");
        }
        for state in safe_states(&kind) {
            assert!(kind.verb(&state.verb).is_some(), "{label}");
            let reading = level(&kind, confirmed_reading(state))
                .unwrap_or_else(|| panic!("{label}: the confirm reads no level"));
            assert_eq!(reading.fields.len(), 1, "{label}");
            assert_eq!(reading.fields[0].name, reading.name, "{label}");
        }
        if let SafeDecl::ByRole {
            positions,
            default: Some(default),
        } = &kind.safe
        {
            assert!(positions.iter().any(|position| position.word == *default));
        }
        for verb in &kind.verbs {
            for fresh in &verb.requires_fresh {
                assert!(level(&kind, fresh).is_some(), "{label}");
            }
            if let Some(confirmed_by) = &verb.confirmed_by {
                assert!(level(&kind, confirmed_by).is_some(), "{label}");
            }
            let by = match &verb.timing {
                Some(Timing::Blocks { by }) => Some(by),
                Some(Timing::DeviceTimed { by }) => by.as_ref(),
                _ => None,
            };
            if let Some(by) = by {
                let param = verb.params.iter().find(|param| param.name == *by);
                assert!(
                    param.is_some_and(|param| matches!(
                        param.value_type,
                        ValueType::Quantity(hbs_schema::Dimension::Duration)
                    )),
                    "{label}: timed by {by:?}"
                );
            }
            if let EffectDecl::BySafeSide { .. } = verb.effect {
                assert_ne!(kind.safe, SafeDecl::None, "{label}");
            }
        }
        let params = kind
            .verbs
            .iter()
            .flat_map(|verb| &verb.params)
            .chain(kind.readings.iter().flat_map(|reading| &reading.params));
        for param in params {
            assert_eq!(
                param.required,
                param.default.is_none() && param.filter.is_none(),
                "{label}: {:?}",
                param.name
            );
            if let Some(limit) = &param.limit {
                assert!(kind.limit_kinds.contains(limit), "{label}");
            }
        }
        for reading in &kind.readings {
            let fields: Vec<&Name> = reading.fields.iter().map(|field| &field.name).collect();
            assert_eq!(
                reading.poll_period.is_some(),
                reading.class == ReadingClass::Level
            );
            // Only an event chooses a default field; a condition on a level of several fields
            // names its field (stage 1).
            if let Some(default) = &reading.default_field {
                assert_eq!(reading.class, ReadingClass::Event, "{label}");
                assert!(fields.contains(&default), "{label}");
            } else if reading.class == ReadingClass::Event {
                assert!(
                    fields.len() <= 1,
                    "{label}: {:?} needs a default field",
                    reading.name
                );
            }
            for param in &reading.params {
                if let Some(filter) = &param.filter {
                    assert_eq!(reading.class, ReadingClass::Event);
                    assert!(fields.contains(&filter), "{label}");
                }
            }
            if let Some(derived) = &reading.derived {
                let from = kind.reading(&derived.from);
                assert!(from.is_some_and(|from| from.class == ReadingClass::Event));
                assert_eq!(derived.extract.as_str(), "number");
                assert!(reading.fields.is_empty());
            } else {
                assert!(!reading.fields.is_empty(), "{label}");
            }
            for field in &reading.fields {
                if !field.not_known.is_empty() {
                    let ValueType::Enum(words) = &field.value_type else {
                        panic!("{label}: not_known on a field that is no enumeration");
                    };
                    assert!(field.not_known.iter().all(|word| words.contains(word)));
                }
                if let Some(limit) = &field.limit {
                    assert!(kind.limit_kinds.contains(limit), "{label}");
                }
            }
        }
        for stream in &kind.streams {
            if let Some(records) = &stream.records {
                let reading = kind.reading(records);
                assert!(reading.is_some_and(|reading| reading.class == ReadingClass::Event));
            }
        }
    }
}

/// Section 16.9: a type with a twin has a twin entry for every safe verb, every safe-confirm
/// reading of every safe position, and every reading a verb names in `requires_fresh` or
/// `confirmed_by` (`twin-incomplete` otherwise). The six std files and the demo type satisfy
/// it.
#[test]
fn every_twin_is_complete_for_safing_freshness_and_confirmation() {
    for kind in checked_types() {
        let Some(twin) = &kind.twin else {
            continue;
        };
        let label = kind.id.name.as_str();
        let has_verb = |name: &Name| twin.verbs.iter().any(|entry| entry.verb == *name);
        let has_reading = |name: &Name| twin.readings.iter().any(|entry| entry.reading == *name);
        for state in safe_states(&kind) {
            assert!(has_verb(&state.verb), "{label}: safe verb {:?}", state.verb);
            assert!(has_reading(confirmed_reading(state)), "{label}");
        }
        for verb in &kind.verbs {
            for reading in verb.requires_fresh.iter().chain(&verb.confirmed_by) {
                assert!(has_reading(reading), "{label}: {reading:?}");
            }
        }
    }
}

/// Section 16.3: a state pair has two verbs or more, holds the verb of every safe position
/// that has one (so the role's safe verb ends the holding), and no pair stands in a type with
/// a position that sends nothing or without a safe state.
#[test]
fn every_state_pair_holds_the_safe_verbs_of_its_type() {
    let mut pairs_seen = Vec::new();
    for kind in checked_types() {
        let mut pairs: Vec<&Name> = kind.verbs.iter().filter_map(|v| v.pair.as_ref()).collect();
        pairs.dedup();
        let label = kind.id.name.as_str();
        for pair in pairs {
            let verbs: Vec<&Name> = kind
                .verbs
                .iter()
                .filter(|verb| verb.pair.as_ref() == Some(pair))
                .map(|verb| &verb.name)
                .collect();
            assert!(verbs.len() >= 2, "{label}: {pair:?}");
            let states = safe_states(&kind);
            assert!(!states.is_empty(), "{label}");
            for state in states {
                assert!(verbs.contains(&&state.verb), "{label}: {pair:?}");
            }
            if let SafeDecl::ByRole { positions, .. } = &kind.safe {
                assert!(positions.iter().all(|position| position.reach.is_some()));
            }
            pairs_seen.push(format!("{label}.{}", pair.as_str()));
        }
    }
    assert_eq!(
        pairs_seen,
        ["supply.output", "relay.contact", "demo.fan.running"]
    );
}

/// Section 16.3: an energize verb is in a state pair, so that the role's safe verb ends what
/// it left on, with the one exception the section names: `debugger.power_on`. That verb takes
/// the voltage held against the limit kind `voltage`, which the role's `feeds` rail binds
/// (design 3), and no safe position of the debugger sends `power_off`.
#[test]
fn every_energize_verb_is_in_a_pair_but_the_target_power_of_the_debugger() {
    let mut outside = Vec::new();
    for kind in checked_types() {
        for verb in &kind.verbs {
            let energizes = match verb.effect {
                EffectDecl::Always(class) => class == EffectClass::Energize,
                EffectDecl::BySafeSide {
                    toward_safe,
                    otherwise,
                } => toward_safe == EffectClass::Energize || otherwise == EffectClass::Energize,
            };
            if energizes && verb.pair.is_none() {
                outside.push(format!("{}.{}", kind.id.name.as_str(), verb.name.as_str()));
            }
        }
    }
    assert_eq!(outside, ["debugger.power_on"]);
    let debugger = std_debugger_v1();
    assert_eq!(debugger.limit_kinds, [name("voltage")]);
    let Some(power_on) = debugger.verb(&name("power_on")) else {
        panic!("no debugger.power_on");
    };
    let held: Vec<(&str, &ValueType, Option<&str>, bool)> = power_on
        .params
        .iter()
        .map(|param| {
            (
                param.name.as_str(),
                &param.value_type,
                param.limit.as_ref().map(Name::as_str),
                param.required,
            )
        })
        .collect();
    assert_eq!(
        held,
        [(
            "voltage",
            &ValueType::Quantity(Dimension::Voltage),
            Some("voltage"),
            true
        )]
    );
    for state in safe_states(&debugger) {
        assert_ne!(state.verb.as_str(), "power_off");
    }
}

/// Section 16.10: every name a twin entry, expression, emitted event, table, rating, group or
/// stream points to is declared (`twin-name-unknown`, `limit-kind-undeclared` otherwise).
#[test]
fn every_name_a_twin_uses_is_declared() {
    for kind in checked_types() {
        let Some(twin) = &kind.twin else {
            continue;
        };
        let label = kind.id.name.as_str().to_owned();
        let state: Vec<&Name> = twin.state.iter().map(|var| &var.name).collect();
        let mut vars = state.clone();
        vars.extend(twin.inputs.iter().map(|var| &var.name));
        let tables: Vec<&Name> = twin.tables.iter().map(|table| &table.name).collect();
        let expr_ok = |expr: &TwinExpr, params: &[&Name]| -> bool {
            fn walk(expr: &TwinExpr, params: &[&Name], vars: &[&Name], tables: &[&Name]) -> bool {
                match expr {
                    TwinExpr::Param(param) => params.contains(&param),
                    TwinExpr::Var(var) => vars.contains(&var),
                    TwinExpr::Literal(_) => true,
                    TwinExpr::Lookup { table, key } => {
                        tables.contains(&table) && walk(key, params, vars, tables)
                    }
                    TwinExpr::Masked { value, mask } => {
                        walk(value, params, vars, tables) && walk(mask, params, vars, tables)
                    }
                    _ => false,
                }
            }
            walk(expr, params, &vars, &tables)
        };
        let emit_ok = |emit: &TwinEmit| {
            let Some(reading) = kind.reading(&emit.reading) else {
                return false;
            };
            reading.class == ReadingClass::Event
                && emit.fields.iter().all(|(field, expr)| {
                    reading.fields.iter().any(|known| known.name == *field) && expr_ok(expr, &[])
                })
        };
        for group in &twin.groups {
            assert!(kind.groups.contains(group), "{label}: {group:?}");
        }
        for stream in &twin.streams {
            assert!(kind.stream(stream).is_some(), "{label}: {stream:?}");
        }
        for rating in &twin.rating {
            assert!(kind.limit_kinds.contains(&rating.kind), "{label}");
        }
        for entry in &twin.verbs {
            let verb = kind
                .verb(&entry.verb)
                .unwrap_or_else(|| panic!("{label}: twin verb {:?}", entry.verb));
            let params: Vec<&Name> = verb.params.iter().map(|param| &param.name).collect();
            for (target, expr) in &entry.set {
                assert!(state.contains(&target), "{label}: set {target:?}");
                assert!(expr_ok(expr, &params), "{label}: {expr:?}");
            }
            assert!(entry.emit.iter().all(emit_ok), "{label}");
            for later in &entry.later {
                assert!(expr_ok(&later.after, &params));
                assert!(
                    later
                        .set
                        .iter()
                        .all(|(target, expr)| state.contains(&target) && expr_ok(expr, &params))
                );
                assert!(later.emit.iter().all(emit_ok));
            }
            for put in &entry.put {
                assert!(tables.contains(&&put.table));
            }
        }
        for entry in &twin.readings {
            let reading = kind
                .reading(&entry.reading)
                .unwrap_or_else(|| panic!("{label}: twin reading {:?}", entry.reading));
            assert_eq!(reading.class, ReadingClass::Level, "{label}");
            let params: Vec<&Name> = reading.params.iter().map(|param| &param.name).collect();
            for (field, expr) in &entry.values {
                assert!(reading.fields.iter().any(|known| known.name == *field));
                assert!(expr_ok(expr, &params), "{label}: {expr:?}");
            }
        }
        for rule in &twin.rules {
            assert!(!rule.when.is_empty());
            assert!(
                rule.set
                    .iter()
                    .all(|(target, expr)| state.contains(&target) && expr_ok(expr, &[]))
            );
            assert!(rule.emit.iter().all(emit_ok), "{label}");
        }
    }
}

/// 17.2 (contract change S2-C4): the debugger twin answers `reset(mode)`. Its entry keeps the
/// mode in the state variable `reset_mode` (`none` at first) and does nothing else; for each
/// word of the parameter's enumeration exactly one twin rule turns that word into the state the
/// document names (`halt` is `halted`, `run` is `running`, both words of the level `state`) and
/// puts `reset_mode` back to `none`, with no event. No reading reads `reset_mode`.
#[test]
fn the_debugger_twin_turns_each_reset_mode_into_its_state() {
    use hbs_catalog::{TwinRule, TwinVerb};
    use hbs_schema::Value;
    use hbs_script::CompareOp;
    use hbs_script::fixtures::{compare, condition, word};

    let debugger = std_debugger_v1();
    let Some(twin) = &debugger.twin else {
        panic!("the debugger has a twin");
    };
    let literal = |text: &str| TwinExpr::Literal(Value::Word(name(text)));
    assert!(
        twin.state
            .iter()
            .any(|var| var.name == name("reset_mode") && var.initial == Value::Word(name("none")))
    );
    let entries: Vec<&TwinVerb> = twin
        .verbs
        .iter()
        .filter(|entry| entry.verb == name("reset"))
        .collect();
    let [entry] = entries.as_slice() else {
        panic!("one reset entry: {entries:?}");
    };
    assert_eq!(
        (&entry.set, &entry.put, &entry.emit, &entry.later),
        (
            &vec![(name("reset_mode"), TwinExpr::Param(name("mode")))],
            &Vec::new(),
            &Vec::new(),
            &Vec::new()
        )
    );
    let Some(reset) = debugger.verb(&name("reset")) else {
        panic!("no debugger.reset");
    };
    let [mode] = reset.params.as_slice() else {
        panic!("reset has one parameter");
    };
    assert_eq!(
        mode.value_type,
        ValueType::Enum(vec![name("halt"), name("run")])
    );
    let Some(state) = debugger.reading(&name("state")) else {
        panic!("no debugger.state");
    };
    let ValueType::Enum(states) = &state.fields[0].value_type else {
        panic!("state is an enumeration");
    };
    for (mode, reached) in [("halt", "halted"), ("run", "running")] {
        assert!(states.contains(&name(reached)), "{reached}");
        let text = format!("reset_mode == {mode}");
        let expected = TwinRule {
            when: vec![condition(
                &text,
                &["reset_mode"],
                compare(CompareOp::Eq, word(mode)),
            )],
            set: vec![
                (name("state"), literal(reached)),
                (name("reset_mode"), literal("none")),
            ],
            emit: Vec::new(),
        };
        let matching = twin.rules.iter().filter(|rule| **rule == expected).count();
        assert_eq!(matching, 1, "{mode}");
    }
    assert_eq!(twin.rules.len(), 2);
    let reads_reset_mode = |expr: &TwinExpr| *expr == TwinExpr::Var(name("reset_mode"));
    assert!(twin.readings.iter().all(|reading| {
        !reading
            .values
            .iter()
            .any(|(_, expr)| reads_reset_mode(expr))
    }));
}
