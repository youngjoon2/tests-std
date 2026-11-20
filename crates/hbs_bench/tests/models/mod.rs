//! The model fixtures against the tree fixtures: two hand-made forms of the same files must
//! say the same thing (plan 5, rule 8). And the profiles of the process-free cases.

use hbs_bench::fixtures::{
    TEXT_DUT_BOARD_A, TEXT_DUT_BOARD_A_FOREIGN, dut_board_a, dut_board_a_foreign, dut_no_feeds,
    dut_two_roles, sim_board_a, sim_board_a_foreign, tree_dut_board_a, tree_dut_board_a_foreign,
    tree_sim_board_a, tree_sim_board_a_foreign,
};
use hbs_bench::{DutProfile, RuleEffect, SimModel};
use hbs_schema::fixtures::{amps, decimal, name, unit, volts};
use hbs_schema::{Nanos, Quantity, Spanned, Tree, TreeKind, Value};
use hbs_script::{CompareOp, Condition, ConditionTest, Operand, ValueExpr};

use crate::support::{at, entry, keys, spell, table_of, text_of};

/// Every rail, role and value of a profile is what its tree holds, and the range of `sim` is
/// the range of the value in the tree.
fn profile_matches_tree(profile: &DutProfile, tree: &Tree, text: &str) {
    assert_eq!(
        profile.name.as_str(),
        text_of(&entry(tree, &["name"]).value)
    );

    let sim = profile.sim.as_ref().unwrap_or_else(|| panic!("no model"));
    let written = entry(tree, &["sim"]);
    assert_eq!(sim.value, text_of(&written.value));
    assert_eq!(sim.range, written.value.range);
    assert_eq!(at(text, sim.range), format!("\"{}\"", sim.value));

    let rails = table_of(&entry(tree, &["rail"]).value);
    let names: Vec<&str> = profile
        .rails
        .iter()
        .map(|rail| rail.name.as_str())
        .collect();
    assert_eq!(names, keys(rails));
    for rail in &profile.rails {
        let at_rail = |key: &str| text_of(&entry(tree, &["rail", rail.name.as_str(), key]).value);
        assert_eq!(spell(&rail.nominal), at_rail("nominal"));
        assert_eq!(spell(&rail.min), at_rail("min"));
        assert_eq!(spell(&rail.max), at_rail("max"));
        assert_eq!(spell(&rail.max_current), at_rail("max_current"));
    }

    let roles = table_of(&entry(tree, &["role"]).value);
    let names: Vec<&str> = profile
        .roles
        .iter()
        .map(|role| role.name.as_str())
        .collect();
    assert_eq!(names, keys(roles));
    for role in &profile.roles {
        let table = table_of(&entry(tree, &["role", role.name.as_str()]).value);
        assert_eq!(
            role.type_name.as_str(),
            text_of(&entry(tree, &["role", role.name.as_str(), "type"]).value)
        );
        let feeds = table.get("feeds").map(|found| text_of(&found.value));
        assert_eq!(role.feeds.as_ref().map(|rail| rail.as_str()), feeds);
        assert!(table.get("needs").is_none());
        assert!(role.needs.is_empty());
    }
}

#[test]
fn the_board_a_profile_is_what_its_tree_holds() {
    profile_matches_tree(&dut_board_a(), &tree_dut_board_a(), TEXT_DUT_BOARD_A);
}

#[test]
fn the_foreign_profile_is_what_its_tree_holds() {
    profile_matches_tree(
        &dut_board_a_foreign(),
        &tree_dut_board_a_foreign(),
        TEXT_DUT_BOARD_A_FOREIGN,
    );
}

/// Plan 1.2: the profiles differ only in `name` and `sim`.
#[test]
fn the_foreign_profile_is_board_a_with_another_name_and_model() {
    let board = dut_board_a();
    let foreign = dut_board_a_foreign();
    assert_eq!(foreign.name, name("board_a_foreign"));
    assert_eq!(
        foreign.sim.as_ref().map(|sim| sim.value.as_str()),
        Some("board_a_foreign.sim.toml")
    );
    assert_eq!(
        DutProfile {
            name: board.name.clone(),
            sim: board.sim.clone(),
            ..foreign
        },
        board
    );
}

/// Every range in a condition of a model points at its own text in the condition string of
/// the tree: the condition's ranges are offsets into that string, not into the file.
fn condition_matches(condition: &Condition, written: &str) {
    assert_eq!(condition.range.start, 0, "{written}");
    assert_eq!(condition.range.end, written.len(), "{written}");
    let named = |name: &Spanned<hbs_schema::Name>| {
        assert_eq!(at(written, name.range), name.value.as_str(), "{written}");
    };
    match &condition.left {
        Operand::Reading {
            role,
            reading,
            field,
            ..
        } => {
            named(role);
            named(reading);
            if let Some(field) = field {
                named(field);
            }
        }
        Operand::Bare(name) => named(name),
        other => panic!("an operand of a later contract: {other:?}"),
    }
    let ConditionTest::Compare { op, value } = &condition.test else {
        panic!("not a comparison: {condition:?}");
    };
    let spelled = match op.value {
        CompareOp::Eq => "==",
        CompareOp::Ne => "!=",
        CompareOp::Lt => "<",
        CompareOp::Le => "<=",
        CompareOp::Gt => ">",
        CompareOp::Ge => ">=",
    };
    assert_eq!(at(written, op.range), spelled, "{written}");
    let value_text = at(written, value.range);
    match &value.value {
        ValueExpr::Word(word) => assert_eq!(value_text, word.as_str()),
        ValueExpr::Quantity { number, unit } => {
            assert_eq!(at(written, unit.range), unit.value);
            let quantity = Quantity {
                value: *number,
                unit: hbs_schema::fixtures::unit(&unit.value),
            };
            assert_eq!(value_text, spell(&quantity));
        }
        other => panic!("a value this test does not spell: {other:?}"),
    }
}

/// The rules of a model are what the tree's `[[rule]]` tables hold.
fn rules_match_tree(model: &SimModel, tree: &Tree) {
    let TreeKind::Array(tables) = &entry(tree, &["rule"]).value.kind else {
        panic!("`rule` is not an array");
    };
    assert_eq!(model.rules.len(), tables.len());
    for (rule, table) in model.rules.iter().zip(tables) {
        let TreeKind::Table(table) = &table.kind else {
            panic!("a rule that is not a table");
        };
        assert_eq!(keys(table), ["when", "after", "draw"]);
        let when = table.get("when").map(|found| &found.value.kind);
        let Some(TreeKind::Array(written)) = when else {
            panic!("`when` is not an array");
        };
        assert_eq!(rule.when.len(), written.len());
        for (condition, written) in rule.when.iter().zip(written) {
            condition_matches(condition, text_of(written));
        }
        let after = table.get("after").map(|found| text_of(&found.value));
        assert_eq!(after, Some("300 ms"));
        assert_eq!(rule.after, Nanos(300 * 1_000_000));

        let draw = table
            .get("draw")
            .map(|found| table_of(&found.value))
            .unwrap_or_else(|| panic!("no `draw`"));
        let role = draw.get("role").map(|found| text_of(&found.value));
        let inputs: Vec<(&str, &str)> = draw
            .entries
            .iter()
            .filter(|member| member.key != "role")
            .map(|member| (member.key.as_str(), text_of(&member.value)))
            .collect();
        assert_eq!(rule.effects.len(), inputs.len());
        for (effect, (input, value)) in rule.effects.iter().zip(inputs) {
            let RuleEffect::Draw {
                role: drawn,
                input: driven,
                value: amount,
            } = effect
            else {
                panic!("an effect of a later contract: {effect:?}");
            };
            assert_eq!(Some(drawn.as_str()), role);
            assert_eq!(driven.as_str(), input);
            assert_eq!(spell(amount), value);
        }
    }
}

#[test]
fn the_board_a_model_is_what_its_tree_holds() {
    let model = sim_board_a();
    rules_match_tree(&model, &tree_sim_board_a());
    assert!(model.initial.is_empty());
    assert!(tree_sim_board_a().root.get("initial").is_none());
}

#[test]
fn the_foreign_model_is_what_its_tree_holds() {
    let model = sim_board_a_foreign();
    let tree = tree_sim_board_a_foreign();
    rules_match_tree(&model, &tree);
    let initial = table_of(&entry(&tree, &["initial"]).value);
    let roles: Vec<&str> = model
        .initial
        .iter()
        .map(|state| state.role.as_str())
        .collect();
    assert_eq!(roles, keys(initial));
    for state in &model.initial {
        let table = table_of(&entry(&tree, &["initial", state.role.as_str()]).value);
        let names: Vec<&str> = state.values.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, keys(table));
        for (name, value) in &state.values {
            let Value::Quantity(quantity) = value else {
                panic!("a start value that is not a quantity: {value:?}");
            };
            let written = table.get(name.as_str()).map(|found| text_of(&found.value));
            assert_eq!(Some(spell(quantity).as_str()), written);
        }
    }
}

/// Plan 1.2 and 1.3: the twin of `main` starts at 30 V and 5 A; the rule is the rule of
/// `board_a`.
#[test]
fn the_foreign_model_is_the_board_a_rule_and_a_start_state_of_main() {
    let foreign = sim_board_a_foreign();
    assert_eq!(foreign.rules, sim_board_a().rules);
    assert_eq!(foreign.initial.len(), 1);
    assert_eq!(foreign.initial[0].role, name("main"));
    assert_eq!(
        foreign.initial[0].values,
        [
            (name("voltage"), Value::Quantity(volts(30, 0))),
            (name("limit"), Value::Quantity(amps(5, 0))),
        ]
    );
}

/// The rule draws 250 mA (plan 1.3: the twin's current is `0 A` plus `250 mA`), 300 ms
/// after both conditions hold.
#[test]
fn the_rule_draws_two_hundred_fifty_milliamperes_into_the_current_of_main() {
    let model = sim_board_a();
    assert_eq!(model.rules.len(), 1);
    let rule = &model.rules[0];
    assert_eq!(rule.after, Nanos(300_000_000));
    assert_eq!(
        rule.effects,
        [RuleEffect::Draw {
            role: name("main"),
            input: name("current"),
            value: Quantity {
                value: decimal(250, 0),
                unit: unit("mA"),
            },
        }]
    );
    let left: Vec<String> = rule
        .when
        .iter()
        .map(|condition| match &condition.left {
            Operand::Reading { role, reading, .. } => {
                format!("{}.{}", role.value.as_str(), reading.value.as_str())
            }
            other => panic!("not a reading: {other:?}"),
        })
        .collect();
    assert_eq!(left, ["main.output", "main.voltage"]);
}

/// Plan 1.4, `unbound_runtime`: the role exists and no rail feeds it.
#[test]
fn the_profile_without_feeds_has_the_role_and_the_rail_and_no_binding() {
    let profile = dut_no_feeds();
    assert_eq!(profile.name, name("board_no_feeds"));
    assert_eq!(profile.sim, None);
    assert_eq!(profile.rails, dut_board_a().rails);
    assert_eq!(profile.roles.len(), 1);
    assert_eq!(profile.roles[0].name, name("main"));
    assert_eq!(profile.roles[0].type_name.as_str(), "supply");
    assert_eq!(profile.roles[0].feeds, None);
}

/// Plan 1.4, `two_roles`: two supply roles, each on its own rail, in this order.
#[test]
fn the_profile_with_two_roles_feeds_each_role_from_its_own_rail() {
    let profile = dut_two_roles();
    assert_eq!(profile.name, name("board_two_roles"));
    assert_eq!(profile.sim, None);
    let roles: Vec<(&str, &str, Option<&str>)> = profile
        .roles
        .iter()
        .map(|role| {
            (
                role.name.as_str(),
                role.type_name.as_str(),
                role.feeds.as_ref().map(|rail| rail.as_str()),
            )
        })
        .collect();
    assert_eq!(
        roles,
        [
            ("main", "supply", Some("vbat")),
            ("aux", "supply", Some("vaux"))
        ]
    );
    assert_eq!(profile.rails[0], dut_board_a().rails[0]);
    let aux = &profile.rails[1];
    assert_eq!(aux.name, name("vaux"));
    assert_eq!(
        [&aux.nominal, &aux.min, &aux.max, &aux.max_current].map(spell),
        ["5 V", "4.5 V", "5.5 V", "1 A"]
    );
}

/// The models are values of the decoders' types and nothing here is shared by accident: each
/// call builds a new value.
#[test]
fn every_fixture_returns_an_equal_value_on_every_call() {
    assert_eq!(dut_board_a(), dut_board_a());
    assert_eq!(sim_board_a(), sim_board_a());
    assert_ne!(dut_board_a(), dut_board_a_foreign());
    assert_ne!(sim_board_a(), sim_board_a_foreign());
    assert_ne!(dut_board_a(), dut_no_feeds());
    assert_ne!(dut_board_a(), dut_two_roles());
}
