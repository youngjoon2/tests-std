#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../../hbs_catalog/fixtures/waits.rs"]
mod catalog_waits;
#[path = "../fixtures/conditional_wait.rs"]
mod conditional_fixture;

use hbs_catalog::{Catalog, Command, CommandKind, Evidence, Knowledge, WaitBehavior};
use hbs_doc::{Document, Input, ParamLookup, Uncertainty};
use hbs_plan::{
    CheckKind, ConditionalWaitSemantics, DirectWaitSource, Fact, Issue, Outcome, PlannedMillis,
    PlannedRow, Reason, RowKind, Rule, TimeSource, calculate, calculate_analysis,
};

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";

fn snapshot(commands: Vec<Command>) -> Catalog {
    Catalog::new(conditional_fixture::snapshot().versions().clone(), commands)
}

fn supplied(kind: Knowledge<CommandKind>, behavior: Knowledge<WaitBehavior>) -> Command {
    let mut command = Command::new("Fake", Evidence::Confirmed);
    command.kind = kind;
    command.wait_behavior = behavior;
    command
}

fn conditional(kind: Knowledge<CommandKind>) -> Command {
    supplied(
        kind,
        Knowledge::known(WaitBehavior::Conditional {
            timeout_param: "FakeLimit".into(),
        }),
    )
}

fn assert_reason<T>(fact: &Fact<T>, reason: Reason) {
    assert!(
        matches!(&fact.outcome, Outcome::Undetermined(issues) if issues.iter().any(|issue| issue.reason == reason))
    );
}

fn assert_maximum_reason(row: &PlannedRow, reason: Reason) {
    // hbs_plan.md §6.1/7: these row maximum failures each have one cause.
    // Slot observations can legitimately collect several independent causes.
    assert_eq!(
        row.conditional_wait_maximum.outcome,
        Outcome::Undetermined(vec![Issue {
            row: Some(row.id),
            reason,
        }])
    );
}

#[test]
fn supplied_upper_bound_is_independent_of_classification_and_preserves_evidence() {
    let data = conditional_fixture::snapshot();
    let document = Document::from_text(conditional_fixture::DOCUMENT);
    let plan = calculate(&document, Some(&data));
    // 문서 03 §3 L49, HC-057/214; T035 decision 2: unknown classification is no conflict.
    for (row, expected) in plan.rows.iter().zip([125, 7]) {
        let fact = &row.conditional_wait_maximum;
        let maximum = fact.value().unwrap();
        assert_eq!(maximum.upper_bound, PlannedMillis(expected));
        assert_eq!(maximum.source, TimeSource::StudioPlan);
        assert_eq!(
            maximum.semantics,
            ConditionalWaitSemantics::UpperBoundMayCompleteEarlier
        );
        assert_eq!(fact.rows, vec![row.id]);
        assert_reason(&row.classification, Reason::ClassificationNotProvided);
        assert_eq!(row.direct_wait, None);
        assert_eq!(
            row.wait_behavior.value(),
            data.commands()[0].wait_behavior.value()
        );
        let supplier = data.commands()[0].wait_behavior.evidence().unwrap();
        assert!(row.wait_behavior.basis.catalog_evidence.contains(supplier));
        assert!(fact.basis.catalog_evidence.contains(supplier));
        for id in ["HC-057", "HC-213", "HC-214", "HC-150"] {
            assert!(fact.basis.assumptions.contains(&id), "missing {id}");
        }
        assert!(fact.basis.rules.contains(&Rule::ConditionalWaitMaximum));
        assert!(Rule::ConditionalWaitMaximum.reference().contains("HC-214"));
    }
    assert!(
        plan.rows[1]
            .conditional_wait_maximum
            .basis
            .catalog_evidence
            .contains(data.commands()[0].aliases.evidence().unwrap())
    );
    assert_eq!(
        plan.inputs.catalog.as_ref().unwrap().commands,
        data.commands()
    );
}

#[test]
fn shared_catalog_fixture_retains_all_five_supplied_states_and_exact_key_spelling() {
    let data = catalog_waits::snapshot();
    assert_eq!(data.commands().len(), 5);
    let source = concat!(
        "1,1,FakeDirectT034,waitTime=50,100,fake\n",
        "1,2,FakeMissingT034,timeout=99,100,fake\n",
        "1,3,FakeConditionalT034, 최대Timeout🧪 =70,0,fake\n",
        "1,4,FakeConditionalAliasT034,최대Timeout🧪=70,0,fake\n",
        "1,5,FakeOtherT034,,0,fake\n",
        "1,6,FakeConflictT034,FakeLimit=70;waitTime=9,0,fake\n",
    );
    let document = Document::from_text(&format!("{HEADER}{source}"));
    let plan = calculate(&document, Some(&data));
    // HC-213 exact supplied key; hbs_doc §2: whitespace is unreadable, never trimmed.
    assert!(matches!(
        document.rows()[2].params.lookup(" 최대Timeout🧪 "),
        ParamLookup::Unique(pair)
            if pair.value == Input::Unresolved(Uncertainty::SurroundingWhitespace)
    ));
    assert_maximum_reason(
        &plan.rows[2],
        Reason::DocumentInput(Uncertainty::SurroundingWhitespace),
    );
    assert!(matches!(
        document.rows()[3].params.lookup(" 최대Timeout🧪 "),
        ParamLookup::Missing
    ));
    assert_maximum_reason(
        &plan.rows[3],
        Reason::MissingConditionalWaitParam(" 최대Timeout🧪 ".into()),
    );
    let supplier = data.commands()[2].wait_behavior.evidence().unwrap();
    for row in &plan.rows[2..4] {
        assert!(
            row.conditional_wait_maximum
                .basis
                .catalog_evidence
                .contains(supplier)
        );
    }
    assert_maximum_reason(&plan.rows[1], Reason::WaitBehaviorNotProvided);
    assert_maximum_reason(
        &plan.rows[4],
        Reason::OtherWaitBehavior("  가짜 대기🚀\r\n".into()),
    );
    assert_eq!(
        plan.rows[4].wait_behavior.value(),
        data.commands()[3].wait_behavior.value()
    );
    // T035 decision 2/3: supplied Wait classification and order stay, both times conflict.
    let conflict = &plan.rows[5];
    assert_eq!(conflict.classification.value(), Some(&RowKind::Wait));
    assert_reason(
        conflict.direct_wait.as_ref().unwrap(),
        Reason::ClassificationWaitMismatch,
    );
    assert_maximum_reason(conflict, Reason::ClassificationWaitMismatch);
    assert_eq!(plan.slots[5].action_order.value(), Some(&vec![conflict.id]));
    assert_reason(
        &plan.slots[5].observation,
        Reason::ConditionalWaitCycleUnspecified,
    );
    assert_eq!(
        plan.rows[0]
            .direct_wait
            .as_ref()
            .unwrap()
            .value()
            .unwrap()
            .duration,
        PlannedMillis(50)
    );
    assert_eq!(
        plan.slots[0].observation.value().unwrap().duration,
        PlannedMillis(100)
    );
}

#[test]
fn maximum_value_and_key_failures_are_distinct_without_window_fallback() {
    let data = conditional_fixture::snapshot();
    // HC-214 and T035 decision 5 use HC-189's exact notation, never WindowTime fallback.
    let cases = [
        ("", Reason::MissingConditionalWaitParam("FakeLimit".into())),
        (
            "timeout=23",
            Reason::MissingConditionalWaitParam("FakeLimit".into()),
        ),
        (
            "FakeLimit=1;FakeLimit=2",
            Reason::AmbiguousConditionalWaitParam("FakeLimit".into()),
        ),
        (
            "fakelimit=23",
            Reason::DocumentInput(Uncertainty::ParamKeyCase),
        ),
        (
            "FakeLimit=1;fakelimit=2",
            Reason::DocumentInput(Uncertainty::ParamKeyCase),
        ),
        (
            " FakeLimit=23",
            Reason::DocumentInput(Uncertainty::SurroundingWhitespace),
        ),
        (
            "FakeLimit =23",
            Reason::DocumentInput(Uncertainty::SurroundingWhitespace),
        ),
        (";;", Reason::DocumentInput(Uncertainty::EmptyParamPair)),
        (
            "other=1;",
            Reason::DocumentInput(Uncertainty::EmptyParamPair),
        ),
        (
            "broken",
            Reason::DocumentInput(Uncertainty::InvalidParamPair),
        ),
        ("FakeLimit=", Reason::EmptyConditionalWaitMaximum),
        ("FakeLimit=0", Reason::NonPositiveConditionalWaitMaximum),
        ("FakeLimit=00", Reason::NonPositiveConditionalWaitMaximum),
        ("FakeLimit=-1", Reason::ConditionalWaitMaximumNotation),
        ("FakeLimit=+1", Reason::ConditionalWaitMaximumNotation),
        ("FakeLimit=1.5", Reason::ConditionalWaitMaximumNotation),
        ("FakeLimit=1ms", Reason::ConditionalWaitMaximumNotation),
        ("FakeLimit=false", Reason::ConditionalWaitMaximumNotation),
        ("FakeLimit=１", Reason::ConditionalWaitMaximumNotation),
        (
            "FakeLimit= 23",
            Reason::DocumentInput(Uncertainty::SurroundingWhitespace),
        ),
        (
            "FakeLimit=23 ",
            Reason::DocumentInput(Uncertainty::SurroundingWhitespace),
        ),
        (
            "FakeLimit=18446744073709551616",
            Reason::ConditionalWaitMaximumOverflow,
        ),
    ];
    for (params, reason) in cases {
        let document = Document::from_text(&format!(
            "{HEADER}1,1,FakeConditionalT035,{params},999,fake\n"
        ));
        let plan = calculate(&document, Some(&data));
        assert_eq!(
            plan.rows[0].conditional_wait_maximum.outcome,
            Outcome::Undetermined(vec![Issue {
                row: Some(plan.rows[0].id),
                reason
            }]),
            "{params:?}"
        );
        // T035 decision 3 applies even if the maximum is unreadable or absent.
        assert_reason(
            &plan.slots[0].observation,
            Reason::ConditionalWaitCycleUnspecified,
        );
        assert_reason(
            &plan.slots[0].observation,
            Reason::ClassificationNotProvided,
        );
    }
    for (text, expected) in [("001", 1), ("18446744073709551615", u64::MAX)] {
        let document = Document::from_text(&format!(
            "{HEADER}1,1,FakeConditionalT035,FakeLimit={text},999,fake\n"
        ));
        assert_eq!(
            calculate(&document, Some(&data)).rows[0]
                .conditional_wait_maximum
                .value()
                .unwrap()
                .upper_bound,
            PlannedMillis(expected)
        );
    }
}

#[test]
fn absent_knowledge_and_lookups_reuse_existing_reasons() {
    let document = Document::from_text(&format!("{HEADER}1,1,Fake,FakeLimit=12,0,fake\n"));
    let empty = snapshot(vec![]);
    let ambiguous = snapshot(vec![
        conditional(Knowledge::NotProvided),
        conditional(Knowledge::NotProvided),
    ]);
    for (catalog, expected) in [
        (None, Reason::CatalogUnavailable),
        (Some(&empty), Reason::CommandMissing),
        (
            Some(&ambiguous),
            Reason::AmbiguousCommand {
                candidates: vec![0, 1],
            },
        ),
    ] {
        let plan = calculate(&document, catalog);
        assert_maximum_reason(&plan.rows[0], expected.clone());
        assert_reason(&plan.rows[0].wait_behavior, expected);
    }
}

#[test]
fn names_params_and_other_catalog_fields_do_not_supply_wait_behavior() {
    let mut commands = Vec::new();
    for name in ["WaitForCanSleep", "WaitForFake"] {
        let mut command = conditional(Knowledge::known(CommandKind::Action));
        command.name = name.into();
        command.wait_behavior = Knowledge::NotProvided;
        command.aliases = Knowledge::known(vec![format!("{name}Alias")]);
        command.allowed_params = Knowledge::known(vec!["timeout".into()]);
        commands.push(command);
    }
    let data = snapshot(commands);
    let document = Document::from_text(&format!(
        "{HEADER}1,1,WaitForCanSleep,timeout=25,10,fake\n1,1,WaitForFakeAlias,timeout=35,20,fake\n"
    ));
    let plan = calculate(&document, Some(&data));
    // 문서 03 §3 L51, HC-059: names, aliases, keys, classification cannot infer a wait.
    for row in &plan.rows {
        assert_maximum_reason(row, Reason::WaitBehaviorNotProvided);
    }
    assert_eq!(
        plan.slots[0].observation.value().unwrap().duration,
        PlannedMillis(20)
    );
}

#[test]
fn classification_combinations_keep_their_own_order_and_uncertainty() {
    // T035 decision 2, interface §6.1: only known contradictory meanings conflict.
    for (kind, expected_kind, classification_reason) in [
        (
            Knowledge::NotProvided,
            None,
            Some(Reason::ClassificationNotProvided),
        ),
        (
            Knowledge::known(CommandKind::Action),
            Some(RowKind::Action),
            None,
        ),
        (
            Knowledge::known(CommandKind::Expect),
            Some(RowKind::Expect),
            None,
        ),
        (
            Knowledge::known(CommandKind::Other(" raw🧪 ".into())),
            None,
            Some(Reason::OtherClassification(" raw🧪 ".into())),
        ),
    ] {
        let data = snapshot(vec![conditional(kind)]);
        let document = Document::from_text(&format!("{HEADER}1,1,Fake,FakeLimit=61,500,fake\n"));
        let plan = calculate(&document, Some(&data));
        let row = &plan.rows[0];
        assert_eq!(row.classification.value().copied(), expected_kind);
        assert_eq!(
            row.conditional_wait_maximum.value().unwrap().upper_bound,
            PlannedMillis(61)
        );
        assert_reason(
            &plan.slots[0].observation,
            Reason::ConditionalWaitCycleUnspecified,
        );
        match classification_reason {
            Some(reason) => {
                assert_reason(&row.classification, reason.clone());
                assert_reason(&plan.slots[0].action_order, reason.clone());
                assert_reason(&plan.slots[0].observation, reason);
            }
            None => assert_eq!(
                plan.slots[0].action_order.value().unwrap(),
                &if expected_kind == Some(RowKind::Action) {
                    vec![row.id]
                } else {
                    vec![]
                }
            ),
        }
    }
    for kind in [CommandKind::Action, CommandKind::Expect] {
        let data = snapshot(vec![supplied(
            Knowledge::known(kind),
            Knowledge::known(WaitBehavior::Direct),
        )]);
        let document = Document::from_text(&format!("{HEADER}1,1,Fake,waitTime=11,23,fake\n"));
        let plan = calculate(&document, Some(&data));
        assert_maximum_reason(&plan.rows[0], Reason::ClassificationWaitMismatch);
        assert_reason(
            &plan.slots[0].observation,
            Reason::ClassificationWaitMismatch,
        );
        assert!(plan.slots[0].action_order.value().is_some());
        assert_eq!(plan.rows[0].direct_wait, None);
    }
}

#[test]
fn conditional_rows_block_only_the_shared_window_without_summing_any_time() {
    let mut direct = supplied(
        Knowledge::known(CommandKind::Wait),
        Knowledge::known(WaitBehavior::Direct),
    );
    direct.name = "FakeDirect".into();
    let mut action = supplied(
        Knowledge::known(CommandKind::Action),
        Knowledge::NotProvided,
    );
    action.name = "FakeAction".into();
    let mut expect = supplied(
        Knowledge::known(CommandKind::Expect),
        Knowledge::NotProvided,
    );
    expect.name = "FakeExpect".into();
    let data = snapshot(vec![
        conditional(Knowledge::known(CommandKind::Action)),
        direct,
        action,
        expect,
    ]);
    // T035 decision 3, 문서 03 §3 L50: conditional alone, with Action, with Expect, with Wait.
    for extra in [
        "",
        "1,1,FakeAction,,100,fake\n",
        "1,1,FakeExpect,,800,fake\n",
        "1,1,FakeDirect,waitTime=17,100,fake\n1,1,Fake,FakeLimit=29,7,fake\n",
    ] {
        let document =
            Document::from_text(&format!("{HEADER}1,1,Fake,FakeLimit=31,300,fake\n{extra}"));
        let plan = calculate(&document, Some(&data));
        assert_reason(
            &plan.slots[0].observation,
            Reason::ConditionalWaitCycleUnspecified,
        );
        assert!(plan.slots[0].action_order.value().is_some());
        assert_eq!(plan.rows[0].window.value(), Some(&PlannedMillis(300)));
        assert_eq!(
            plan.rows[0]
                .conditional_wait_maximum
                .value()
                .unwrap()
                .upper_bound,
            PlannedMillis(31)
        );
        let observation = &plan.slots[0].observation;
        assert!(
            observation
                .basis
                .rules
                .contains(&Rule::ConditionalWaitCycle)
        );
        assert!(observation.basis.assumptions.contains(&"HC-058"));
        if plan.rows.len() == 3 {
            assert_eq!(
                plan.rows[1]
                    .direct_wait
                    .as_ref()
                    .unwrap()
                    .value()
                    .unwrap()
                    .duration,
                PlannedMillis(17)
            );
            assert_eq!(
                plan.rows[2]
                    .conditional_wait_maximum
                    .value()
                    .unwrap()
                    .upper_bound,
                PlannedMillis(29)
            );
            assert_reason(observation, Reason::WaitCompositionUnspecified);
        }
    }
}

#[test]
fn direct_behavior_does_not_fill_classification_and_unknown_behavior_keeps_raw_text() {
    for kind in [
        Knowledge::NotProvided,
        Knowledge::known(CommandKind::Other(" raw ".into())),
    ] {
        let data = snapshot(vec![supplied(kind, Knowledge::known(WaitBehavior::Direct))]);
        let document = Document::from_text(&format!("{HEADER}1,1,Fake,waitTime=50,100,fake\n"));
        let plan = calculate(&document, Some(&data));
        assert_eq!(plan.rows[0].direct_wait, None);
        assert_eq!(plan.rows[0].classification.value(), None);
        assert_maximum_reason(&plan.rows[0], Reason::DirectWaitHasNoConditionalMaximum);
    }
    let data = snapshot(vec![supplied(
        Knowledge::known(CommandKind::Wait),
        Knowledge::known(WaitBehavior::Other(" raw🚀\r\n ".into())),
    )]);
    let document = Document::from_text(&format!("{HEADER}1,1,Fake,waitTime=50,100,fake\n"));
    let plan = calculate(&document, Some(&data));
    assert_maximum_reason(
        &plan.rows[0],
        Reason::OtherWaitBehavior(" raw🚀\r\n ".into()),
    );
    assert_reason(
        plan.rows[0].direct_wait.as_ref().unwrap(),
        Reason::OtherWaitBehavior(" raw🚀\r\n ".into()),
    );
}

#[test]
fn existing_direct_wait_values_survive_and_maximum_is_not_a_studio_timeout_check() {
    for behavior in [
        Knowledge::NotProvided,
        Knowledge::known(WaitBehavior::Direct),
    ] {
        let data = snapshot(vec![supplied(
            Knowledge::known(CommandKind::Wait),
            behavior,
        )]);
        for (params, expected, source) in [
            ("waitTime=50", 50, DirectWaitSource::ExplicitParam),
            ("", 100, DirectWaitSource::WindowTime),
        ] {
            let document = Document::from_text(&format!("{HEADER}1,1,Fake,{params},100,fake\n"));
            let plan = calculate(&document, Some(&data));
            let wait = plan.rows[0].direct_wait.as_ref().unwrap().value().unwrap();
            assert_eq!(
                (wait.duration, wait.source),
                (PlannedMillis(expected), source)
            );
        }
    }
    let data = snapshot(vec![conditional(Knowledge::NotProvided)]);
    for params in ["", "FakeLimit=", "FakeLimit=0", "FakeLimit=17"] {
        let document = Document::from_text(&format!("{HEADER}1,1,Fake,{params},100,fake\n"));
        let analysis = calculate_analysis(&document, Some(&data));
        // T035 decision 2: timeout-required validation is not supplied by this feature.
        assert!(
            !analysis
                .checks
                .iter()
                .any(|check| check.kind == CheckKind::ExplicitWaitTime)
        );
    }
}
