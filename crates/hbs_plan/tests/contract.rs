// Test assertions deliberately unwrap expected, documented model values.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../fixtures/plan.rs"]
mod fixture;

use hbs_catalog::{Catalog, Command, CommandKind, ContractId, Evidence, Knowledge, Versions};
use hbs_doc::{Column, Document, Edit, Editor, Input, Uncertainty};
use hbs_plan::*;

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";

fn document(rows: &str) -> Document {
    Document::from_text(&format!("{HEADER}{rows}"))
}

fn plan(rows: &str) -> Plan {
    calculate(&document(rows), Some(&fixture::snapshot()))
}

fn value<T>(fact: &Fact<T>) -> &T {
    match &fact.outcome {
        Outcome::Determined(value) => value,
        Outcome::Undetermined(issues) => panic!("expected determined value, got {issues:?}"),
    }
}

fn issues<T>(fact: &Fact<T>) -> &[Issue] {
    match &fact.outcome {
        Outcome::Determined(_) => panic!("expected unresolved fact"),
        Outcome::Undetermined(issues) => {
            assert!(
                !issues.is_empty(),
                "an unresolved fact needs an explanation"
            );
            issues
        }
    }
}

fn has_reason<T>(fact: &Fact<T>, reason: &Reason) -> bool {
    issues(fact).iter().any(|issue| &issue.reason == reason)
}

fn supplied(basis: &Basis, id: &str) -> bool {
    basis
        .catalog_evidence
        .iter()
        .any(|evidence| match evidence {
            Evidence::Confirmed => false,
            Evidence::Unverified(contracts) => contracts.contracts().any(|c| c.as_str() == id),
        })
}

fn command(name: &str, kind: Knowledge<CommandKind>) -> Command {
    let mut result = Command::new(name, Evidence::Confirmed);
    result.kind = kind;
    result
}

fn catalog(commands: Vec<Command>) -> Catalog {
    Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        commands,
    )
}

#[test]
fn action_maximum_uses_the_winning_row_and_never_adds_windows() {
    let p = calculate(
        &Document::from_text(fixture::DOCUMENT),
        Some(&fixture::snapshot()),
    );
    let window = &p.slots[0].observation;
    // 문서 03 §1 L14, L19~L20; HC-043/047/151: max(100,300), not 1400.
    assert_eq!(value(window).duration, PlannedMillis(300));
    assert_eq!(value(window).rule, Rule::ActionMaximum);
    assert_eq!(value(window).determined_by, vec![p.rows[1].id]);
    assert_eq!(
        window.rows,
        p.rows[..3].iter().map(|row| row.id).collect::<Vec<_>>()
    );
    assert!(window.basis.assumptions.contains(&"HC-151"));
    assert!(window.basis.rules.contains(&Rule::ActionMaximum));
    assert!(supplied(&window.basis, "HC-154"));
    assert!(supplied(&window.basis, "HC-188"));
    assert_eq!(p.source, TimeSource::StudioPlan); // 문서 03 L3; I5.
}

#[test]
fn expect_only_uses_the_longest_window_including_every_tie() {
    let p = plan("1,1,FakeExpect,,40,a\n1,1,FakeExpect,,70,b\n1,1,FakeExpect,,70,c\n");
    let observed = value(&p.slots[0].observation);
    // 문서 03 §1 L15; HC-044: Expect-only maximum, including equal maxima.
    assert_eq!(observed.duration, PlannedMillis(70));
    assert_eq!(observed.rule, Rule::ExpectMaximum);
    assert_eq!(observed.determined_by, vec![p.rows[1].id, p.rows[2].id]);
}

#[test]
fn action_expect_zero_uses_five_even_if_expect_is_longer() {
    let p = plan("1,1,FakeAction,,0,a\n1,1,FakeExpect,,1000,e\n");
    // 문서 03 §1 L16 and HC-152 explicitly ignore the Expect WindowTime here.
    let observed = value(&p.slots[0].observation);
    assert_eq!(observed.duration, PlannedMillis(5));
    assert_eq!(observed.rule, Rule::ActionExpectZeroMinimum);
    assert!(p.slots[0].observation.basis.assumptions.contains(&"HC-151"));
    assert!(p.slots[0].observation.basis.assumptions.contains(&"HC-152"));
    assert_eq!(observed.determined_by, vec![p.rows[0].id, p.rows[1].id]);
}

#[test]
fn action_only_zero_has_no_additional_shared_wait() {
    let p = plan("1,1,FakeAction,,0,inline still runs\n");
    // 문서 03 §1 L17; HC-046/152: zero shared wait is not zero execution duration.
    let observed = value(&p.slots[0].observation);
    assert_eq!(observed.duration, PlannedMillis(0));
    assert_eq!(observed.rule, Rule::ActionOnlyZero);
    assert_eq!(value(&p.slots[0].action_order), &vec![p.rows[0].id]);
}

#[test]
fn context_document_example_requires_supplied_classification() {
    let doc = Document::from_text(fixture::CONTEXT_DOCUMENT);
    let p = calculate(&doc, Some(&fixture::snapshot()));
    // 문서 02 §3 L52~L54, L57~L58: supplied Action+Expect gives 5ms, then direct 100ms.
    assert_eq!(value(&p.slots[0].observation).duration, PlannedMillis(5));
    assert_eq!(
        value(p.rows[2].direct_wait.as_ref().unwrap()).duration,
        PlannedMillis(100)
    );
    let unavailable = calculate(&doc, None);
    assert!(has_reason(
        &unavailable.rows[0].classification,
        &Reason::CatalogUnavailable
    ));
    assert!(unavailable.rows[2].direct_wait.is_none());
    assert!(matches!(
        unavailable.slots[0].observation.outcome,
        Outcome::Undetermined(_)
    ));
}

#[test]
fn numeric_execution_order_groups_nonadjacent_rows_in_file_order() {
    let p = plan(concat!(
        "10,2,FakeAction,,1,a\n",
        "2,10,FakeAction,,2,b\n",
        "2,2,FakeAction,,3,c\n",
        "10,2,FakeExpect,,8,d\n",
        "2,2,FakeAction,,4,e\n",
    ));
    // 문서 03 §1 L8~L9; HC-040/041/149: numeric keys, file-order members.
    assert_eq!(
        p.order.known_slots,
        vec![
            SlotKey { tc: 2, sequence: 2 },
            SlotKey {
                tc: 2,
                sequence: 10
            },
            SlotKey {
                tc: 10,
                sequence: 2
            },
        ]
    );
    assert!(p.order.gaps.is_empty());
    assert_eq!(p.slots[0].rows, vec![p.rows[2].id, p.rows[4].id]);
    assert_eq!(value(&p.slots[0].action_order), &p.slots[0].rows);
    assert_eq!(p.slots[2].rows, vec![p.rows[0].id, p.rows[3].id]);
    assert!(p.order.basis.assumptions.contains(&"HC-149"));
}

#[test]
fn equal_action_maxima_preserve_all_winning_rows() {
    let p = plan("1,1,FakeAction,,300,a\n1,1,FakeAction,,100,b\n1,1,FakeAction,,300,c\n");
    // 문서 03 §1 L14; every row attaining the HC-151 maximum determines the value.
    assert_eq!(
        value(&p.slots[0].observation).determined_by,
        vec![p.rows[0].id, p.rows[2].id]
    );
}

#[test]
fn unknown_sequence_blocks_its_tc_but_keeps_other_tc_known() {
    for sequence in ["", "-", "bad", "01"] {
        let p = plan(&format!(
            "1,1,FakeAction,,20,a\n1,{sequence},FakeAction,,999,unplaced\n2,1,FakeAction,,30,b\n"
        ));
        // interfaces.md 4.6; HC-149: no guessed placement for unreadable identity.
        assert_eq!(p.order.gaps.len(), 1);
        assert_eq!(p.order.gaps[0].row, p.rows[1].id);
        assert_eq!(p.order.gaps[0].scope, OrderScope::TestCase(1));
        assert!(has_reason(
            &p.slots[0].observation,
            &Reason::UnplacedRows(OrderScope::TestCase(1))
        ));
        assert!(has_reason(
            &p.slots[0].action_order,
            &Reason::UnplacedRows(OrderScope::TestCase(1))
        ));
        assert_eq!(value(&p.slots[1].observation).duration, PlannedMillis(30));
    }
}

#[test]
fn unknown_tc_and_unresolved_csv_regions_are_never_silently_dropped() {
    for tail in [
        ",1,FakeAction,,999,unplaced\n",
        "-,1,FakeAction,,999,unplaced\n",
        "bad,1,FakeAction,,999,unplaced\n",
        "1,2,FakeAction,\"open\n# maybe still quoted\n\n",
    ] {
        let doc = document(&format!("1,1,FakeAction,,20,a\n{tail}"));
        let p = calculate(&doc, Some(&fixture::snapshot()));
        assert_eq!(p.rows.len(), doc.rows().len());
        assert!(!p.order.gaps.is_empty());
        assert!(
            p.order
                .gaps
                .iter()
                .all(|gap| gap.scope == OrderScope::AllTestCases)
        );
        assert!(has_reason(
            &p.slots[0].observation,
            &Reason::UnplacedRows(OrderScope::AllTestCases)
        ));
        for gap in &p.order.gaps {
            assert!(!gap.issues.is_empty());
            assert!(p.rows.iter().any(|row| row.id == gap.row));
        }
    }
}

#[test]
fn classification_distinguishes_missing_catalog_missing_command_and_missing_kind() {
    let doc = document("1,1,Wait,waitTime=100,0,fake\n");
    let absent = calculate(&doc, None);
    assert!(has_reason(
        &absent.rows[0].classification,
        &Reason::CatalogUnavailable
    ));
    let empty = calculate(&doc, Some(&catalog(Vec::new())));
    assert!(has_reason(
        &empty.rows[0].classification,
        &Reason::CommandMissing
    ));
    let mut unclassified = command("Wait", Knowledge::NotProvided);
    unclassified.lifecycle.role = Knowledge::known("Wait".into());
    unclassified.effect = Knowledge::known("Action".into());
    let no_kind = calculate(&doc, Some(&catalog(vec![unclassified])));
    assert!(has_reason(
        &no_kind.rows[0].classification,
        &Reason::ClassificationNotProvided
    ));
    // HC-154/059; no name/lifecycle/effect inference even for the documented name.
    assert!(absent.rows[0].direct_wait.is_none());
    assert!(empty.rows[0].direct_wait.is_none());
    assert!(no_kind.rows[0].direct_wait.is_none());
}

#[test]
fn ambiguous_other_and_unreadable_classifications_have_distinct_reasons() {
    let doc = document("1,1,Fake,,10,fake\n");
    let ambiguous = calculate(
        &doc,
        Some(&catalog(vec![
            command("Fake", Knowledge::known(CommandKind::Action)),
            command("FAKE", Knowledge::known(CommandKind::Expect)),
        ])),
    );
    assert!(has_reason(
        &ambiguous.rows[0].classification,
        &Reason::AmbiguousCommand {
            candidates: vec![0, 1]
        }
    ));
    let other = calculate(
        &doc,
        Some(&catalog(vec![command(
            "Fake",
            Knowledge::known(CommandKind::Other("FakeFutureKind".into())),
        )])),
    );
    assert!(has_reason(
        &other.rows[0].classification,
        &Reason::OtherClassification("FakeFutureKind".into())
    ));
    let empty = plan("1,1,,,10,empty command\n");
    assert!(has_reason(
        &empty.rows[0].classification,
        &Reason::CommandCellEmpty
    ));
    let broken = plan("1,1,FakeAction\n");
    assert!(has_reason(
        &broken.rows[0].classification,
        &Reason::CommandCellUnavailable
    ));
}

#[test]
fn catalog_lookup_controls_alias_and_ascii_case_without_normalization() {
    let mut fake = command("ÄFake", Knowledge::known(CommandKind::Action));
    fake.aliases = Knowledge::known(vec!["FakeAlias".into()]);
    let data = catalog(vec![fake]);
    let p = calculate(
        &document("1,1,fAkEaLiAs,,10,a\n1,2,ÄfAKE,,20,b\n1,3,äFake,,30,c\n1,4, FakeAlias,,40,d\n"),
        Some(&data),
    );
    // HC-188: ASCII folds, non-ASCII case and whitespace do not.
    assert_eq!(value(&p.rows[0].classification), &RowKind::Action);
    assert_eq!(value(&p.rows[1].classification), &RowKind::Action);
    assert!(has_reason(
        &p.rows[2].classification,
        &Reason::CommandMissing
    ));
    assert!(has_reason(
        &p.rows[3].classification,
        &Reason::DocumentInput(hbs_doc::Uncertainty::SurroundingWhitespace)
    ));
    assert!(supplied(&p.slots[0].observation.basis, "HC-188"));
}

#[test]
fn supplier_name_alias_and_kind_evidence_survives_derivation() {
    let mut c = command(
        "FakeNamed",
        Knowledge::unverified(CommandKind::Action, ContractId::new("HC-154").unwrap()),
    );
    c.name_evidence = Evidence::unverified(ContractId::new("HC-009").unwrap());
    c.aliases = Knowledge::unverified(vec!["FakeAlias".into()], ContractId::new("HC-159").unwrap());
    let p = calculate(
        &document("1,1,FakeNamed,,10,name\n1,2,FakeAlias,,20,alias\n"),
        Some(&catalog(vec![c])),
    );
    assert!(supplied(&p.slots[0].observation.basis, "HC-009"));
    assert!(supplied(&p.slots[1].observation.basis, "HC-159"));
    for slot in &p.slots {
        assert!(supplied(&slot.observation.basis, "HC-154"));
        assert!(supplied(&slot.observation.basis, "HC-188"));
        assert!(slot.observation.basis.assumptions.contains(&"HC-151"));
    }
}

#[test]
fn original_empty_dash_digits_and_unresolved_window_inputs_remain_distinct() {
    let p = plan(
        "1,1,FakeAction,,,empty\n1,2,FakeAction,,-,dash\n1,3,FakeAction,,0007,digits\n1,4,FakeAction,,7ms,unknown\n",
    );
    // 문서 02 §1 L20, HC-020/148/187: interpretation does not replace lexical input.
    assert_eq!(p.rows[0].window_time.input, Input::Empty);
    assert_eq!(p.rows[1].window_time.input, Input::DashAsEmpty);
    assert_eq!(p.rows[2].window_time.input, Input::Value(7));
    assert!(matches!(p.rows[3].window_time.input, Input::Unresolved(_)));
    assert_eq!(value(&p.rows[0].window), &PlannedMillis(0));
    assert_eq!(value(&p.rows[1].window), &PlannedMillis(0));
    assert_eq!(value(&p.rows[2].window), &PlannedMillis(7));
    for row in &p.rows[..2] {
        assert!(row.window.basis.assumptions.contains(&"HC-020"));
        assert!(
            row.window
                .basis
                .rules
                .contains(&Rule::EmptyWindowTimeIsZero)
        );
    }
    assert!(p.rows[1].window.basis.assumptions.contains(&"HC-148"));
    assert!(p.rows[2].window.basis.assumptions.contains(&"HC-187"));
    assert!(matches!(
        p.slots[3].observation.outcome,
        Outcome::Undetermined(_)
    ));
}

#[test]
fn every_unreadable_window_or_classification_blocks_its_shared_window() {
    for (name, window) in [
        ("MissingFake", "20"),
        ("FakeAction", "1.5"),
        ("FakeExpect", "bad"),
        ("FakeAction", "+1"),
        ("FakeAction", " 1"),
        ("FakeAction", "١"),
        ("FakeAction", "18446744073709551616"),
    ] {
        let p = plan(&format!(
            "1,1,FakeAction,,300,known\n1,1,{name},,{window},uncertain\n"
        ));
        // interfaces.md 4.6, I4: never exclude the uncertain member and report 300.
        assert!(
            issues(&p.slots[0].observation)
                .iter()
                .any(|issue| issue.row == Some(p.rows[1].id))
        );
    }
}

#[test]
fn legacy_timeout_blocks_all_windows_but_not_explicit_direct_wait() {
    let doc = Document::from_text(
        "TC#,Sequence,Command,Params,Timeout,Description\n1,1,FakeAction,,100,a\n2,1,Wait,waitTime=50,100,w\n",
    );
    let p = calculate(&doc, Some(&fixture::snapshot()));
    // HC-147 and T013 manager decision 4: every legacy shared observation is unknown.
    for slot in &p.slots {
        assert!(has_reason(&slot.observation, &Reason::LegacyTimeoutMeaning));
    }
    assert_eq!(
        value(p.rows[1].direct_wait.as_ref().unwrap()).duration,
        PlannedMillis(50)
    );
}

#[test]
fn wait_examples_keep_direct_wait_and_shared_cycle_separate() {
    let p = calculate(
        &Document::from_text(fixture::DOCUMENT),
        Some(&fixture::snapshot()),
    );
    // 문서 03 §3 L45: direct 50, CSV cycle 100. No residual or total duration inferred.
    assert_eq!(
        value(p.rows[3].direct_wait.as_ref().unwrap()).duration,
        PlannedMillis(50)
    );
    assert_eq!(value(&p.slots[1].observation).duration, PlannedMillis(100));
    // 문서 03 §3 L46~L47: direct 100 even though the cycle is zero.
    assert_eq!(
        value(p.rows[4].direct_wait.as_ref().unwrap()).duration,
        PlannedMillis(100)
    );
    assert_eq!(value(&p.slots[2].observation).duration, PlannedMillis(0));
    for (row, slot) in [(&p.rows[3], &p.slots[1]), (&p.rows[4], &p.slots[2])] {
        let direct = row.direct_wait.as_ref().unwrap();
        assert_eq!(value(direct).source, DirectWaitSource::ExplicitParam);
        assert!(direct.basis.assumptions.contains(&"HC-189"));
        assert!(slot.observation.basis.assumptions.contains(&"HC-153"));
        assert_eq!(value(&slot.action_order), &vec![row.id]);
    }
}

#[test]
fn single_wait_cycle_is_independent_of_explicit_wait_magnitude_and_has_order_basis() {
    // 文書 03 §3 L44~L47, HC-153; T013 F1 / T015 20~21.
    // Positive direct waits are not limited to the two document example numbers.
    for (wait, window) in [(200, 100), (17, 3), (8, 8), (7, 91)] {
        let document = Document::from_text(&format!(
            "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Wait,waitTime={wait},{window},fake\n"
        ));
        let plan = calculate(&document, Some(&fixture::snapshot()));
        assert_eq!(
            value(plan.rows[0].direct_wait.as_ref().unwrap()).duration,
            PlannedMillis(wait)
        );
        assert_eq!(
            value(&plan.slots[0].observation).duration,
            PlannedMillis(window)
        );
        assert_eq!(value(&plan.slots[0].action_order), &vec![plan.rows[0].id]);
        // Independently assert both facts: removing only action_order's HC-153 fails.
        assert!(
            plan.slots[0]
                .action_order
                .basis
                .assumptions
                .contains(&"HC-153")
        );
        assert!(
            plan.slots[0]
                .observation
                .basis
                .assumptions
                .contains(&"HC-153")
        );
    }
}

#[test]
fn absent_wait_param_uses_csv_for_direct_wait_but_leaves_composition_unknown() {
    for (params, window, expected) in [("", "70", 70), ("-", "0", 0), ("fake=1", "", 0)] {
        let p = plan(&format!("1,1,Wait,{params},{window},fake\n"));
        // 문서 03 §3 L43; HC-052 direct wait, HC-153/Q-25 unresolved composition.
        let direct = value(p.rows[0].direct_wait.as_ref().unwrap());
        assert_eq!(direct.duration, PlannedMillis(expected));
        assert_eq!(direct.source, DirectWaitSource::WindowTime);
        assert!(has_reason(
            &p.slots[0].observation,
            &Reason::WaitCompositionUnspecified
        ));
    }
}

#[test]
fn explicit_invalid_wait_never_falls_back_to_csv() {
    for (params, reason) in [
        ("waitTime=", Reason::EmptyWaitTime),
        ("waitTime=0", Reason::NonPositiveWaitTime),
        ("waitTime=000", Reason::NonPositiveWaitTime),
        ("waitTime=false", Reason::WaitTimeNotation),
        ("waitTime=-1", Reason::WaitTimeNotation),
        ("waitTime=+1", Reason::WaitTimeNotation),
        ("waitTime=1.5", Reason::WaitTimeNotation),
        ("waitTime=1ms", Reason::WaitTimeNotation),
        ("waitTime=١", Reason::WaitTimeNotation),
        ("waitTime=18446744073709551616", Reason::WaitTimeOverflow),
        ("waitTime=50;waitTime=100", Reason::AmbiguousWaitTime),
        (
            "WaitTime=100",
            Reason::DocumentInput(Uncertainty::ParamKeyCase),
        ),
        (
            "waitTime=50;WaitTime=100",
            Reason::DocumentInput(Uncertainty::ParamKeyCase),
        ),
    ] {
        let p = plan(&format!("1,1,Wait,{params},99,fake\n"));
        // 문서 03 §3 L48; HC-150/189. An explicit invalid value is not absence.
        let direct = p.rows[0].direct_wait.as_ref().unwrap();
        assert!(has_reason(direct, &reason), "{params}: {direct:?}");
        assert!(matches!(
            p.slots[0].observation.outcome,
            Outcome::Undetermined(_)
        ));
    }
    let valid = plan("1,1,Wait,waitTime=00050,100,fake\n");
    assert_eq!(
        value(valid.rows[0].direct_wait.as_ref().unwrap()).duration,
        PlannedMillis(50)
    );
}

#[test]
fn mixed_wait_compositions_remain_unknown_but_position_is_preserved() {
    for other in ["FakeAction,,100", "FakeExpect,,100", "Wait,waitTime=100,0"] {
        let p = plan(&format!(
            "1,1,Wait,waitTime=50,100,first\n1,1,{other},second\n"
        ));
        // HC-153/Q-25: no unsupported mixed cycle formula; direct wait still visible.
        assert!(has_reason(
            &p.slots[0].observation,
            &Reason::WaitCompositionUnspecified
        ));
        assert_eq!(
            value(p.rows[0].direct_wait.as_ref().unwrap()).duration,
            PlannedMillis(50)
        );
        assert_eq!(value(&p.slots[0].action_order).first(), Some(&p.rows[0].id));
    }
}

#[test]
fn wait_name_prefix_never_overrides_supplied_nonwait_classification() {
    let p = calculate(
        &document("1,1,WaitForFake,waitTime=999,30,fake\n"),
        Some(&catalog(vec![command(
            "WaitForFake",
            Knowledge::known(CommandKind::Action),
        )])),
    );
    // 문서 03 §3 L51; HC-059: the name has no semantic authority.
    assert_eq!(value(&p.rows[0].classification), &RowKind::Action);
    assert!(p.rows[0].direct_wait.is_none());
    assert_eq!(value(&p.slots[0].observation).duration, PlannedMillis(30));
    let conditional = calculate(
        &document("1,1,WaitForCanSleep,timeout=100,30,fake\n"),
        Some(&catalog(vec![command(
            "WaitForCanSleep",
            Knowledge::known(CommandKind::Other("FakeConditionalWait".into())),
        )])),
    );
    assert!(conditional.rows[0].direct_wait.is_none());
    assert!(matches!(
        conditional.slots[0].observation.outcome,
        Outcome::Undetermined(_)
    ));
}

#[test]
fn input_identity_tracks_content_versions_and_unversioned_catalog_changes() {
    let doc = document("1,1,FakeAction,,100,first\n");
    let data = fixture::snapshot();
    let first = calculate(&doc, Some(&data));
    assert_eq!(first.inputs.document_source, doc.source());
    assert_eq!(
        first.inputs.catalog.as_ref().unwrap().versions,
        *data.versions()
    );
    assert_eq!(
        first.inputs.catalog.as_ref().unwrap().commands,
        data.commands()
    );
    let mut editor = Editor::new(doc);
    let id = editor.document().rows()[0].id;
    editor
        .apply(&[Edit::SetCell {
            row: id,
            column: Column::WindowTime,
            value: "200".into(),
        }])
        .unwrap();
    let changed = calculate(editor.document(), Some(&data));
    assert_ne!(first.inputs, changed.inputs);
    assert_eq!(
        value(&changed.slots[0].observation).duration,
        PlannedMillis(200)
    );
    let absent = calculate(editor.document(), None);
    let empty = calculate(editor.document(), Some(&catalog(Vec::new())));
    assert_ne!(absent.inputs, empty.inputs);
    // HC-049, overview 7.5: absent versions cannot identify differing snapshot content.
    let a = calculate(
        editor.document(),
        Some(&catalog(vec![command(
            "FakeAction",
            Knowledge::known(CommandKind::Action),
        )])),
    );
    let e = calculate(
        editor.document(),
        Some(&catalog(vec![command(
            "FakeAction",
            Knowledge::known(CommandKind::Expect),
        )])),
    );
    assert_ne!(a.inputs, e.inputs);
}

#[test]
fn empty_headerless_and_broken_inputs_remain_total_without_fabricating_cells() {
    // interfaces.md 4.6: total computation, not a claim that these inputs can execute.
    let empty_catalog = catalog(Vec::new());
    for source in [
        "",
        "1,1,FakeAction,,100,fake\n",
        "\"open\n# quoted\n",
        HEADER,
    ] {
        let doc = Document::from_text(source);
        for supplied in [None, Some(&empty_catalog)] {
            let first = calculate(&doc, supplied);
            assert_eq!(first, calculate(&doc, supplied));
            assert_eq!(first.inputs.document_source, source);
            assert_eq!(first.rows.len(), doc.rows().len());
            for (planned, original) in first.rows.iter().zip(doc.rows()) {
                assert_eq!(
                    planned.command.is_none(),
                    original.cell(Column::Command).is_none()
                );
            }
        }
    }
}

#[test]
fn maximum_representable_times_are_not_summed_or_narrowed() {
    // HC-187/189: u64 is a Studio representation limit, not a hilbench acceptance claim.
    let p = plan(
        "1,1,FakeAction,,18446744073709551615,a\n1,1,FakeAction,,18446744073709551615,b\n2,1,Wait,waitTime=18446744073709551615,0,w\n",
    );
    assert_eq!(
        value(&p.slots[0].observation).duration,
        PlannedMillis(u64::MAX)
    );
    assert_eq!(
        value(p.rows[2].direct_wait.as_ref().unwrap()).duration,
        PlannedMillis(u64::MAX)
    );
}
