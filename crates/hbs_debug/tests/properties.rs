//! Bounded generated replay contracts. All catalogs and document values are fabricated.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::{collections::HashSet, sync::Arc};

use hbs_catalog::{Catalog, Command, CommandKind, ContractId, Evidence, Knowledge, Versions};
use hbs_debug::{
    Breakpoints, Freshness, Location, Operation, OperationOutcome, RowDisposition, Session,
    SessionState, Source, Unavailable,
};
use hbs_doc::{Document, Edit, Editor, RowId, Span};
use hbs_plan::{CatalogInput, Outcome, Plan, Reason, RowKind, calculate};
use proptest::{prelude::*, test_runner::RngSeed};

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";
type GeneratedRow = (u8, u8, u8, u16);

fn contract() -> ContractId {
    ContractId::new("HC-154").unwrap()
}

fn fake_catalog(kinds: &[u8]) -> Catalog {
    let mut commands = Vec::new();
    for (index, kind) in kinds.iter().enumerate() {
        if *kind == 0 {
            continue;
        }
        let mut command = Command::new(format!("Fake{index}"), Evidence::unverified(contract()));
        command.kind = match kind {
            1 => Knowledge::unverified(CommandKind::Action, contract()),
            2 => Knowledge::unverified(CommandKind::Expect, contract()),
            3 => Knowledge::unverified(CommandKind::Wait, contract()),
            4 => Knowledge::NotProvided,
            _ => Knowledge::unverified(CommandKind::Other("FakeUnknownKind".into()), contract()),
        };
        if *kind == 6 {
            // Distinct records with the same name are ambiguous supplier knowledge.
            commands.push(command.clone());
        }
        commands.push(command);
    }
    Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        commands,
    )
}

fn fake_source(rows: &[GeneratedRow]) -> String {
    let identities = ["0", "1", "2", "3", "", "-", "bad", "18446744073709551616"];
    let mut source = HEADER.to_owned();
    for &(tc, sequence, command, window) in rows {
        if command == 7 {
            source.push_str("broken fake row\n");
        } else {
            source.push_str(&format!(
                "{},{},Fake{command},waitTime=1,{window},fake generated row\n",
                identities[usize::from(tc)],
                identities[usize::from(sequence)],
            ));
        }
    }
    source
}

/// Obtain an absent ID by deleting its actual row in this Editor lineage, without inventing an ID.
fn editor_with_missing_row(source: &str) -> (Editor, RowId) {
    let source = format!("{source}7,7,FakeRemovable,,0,fake removed row\n");
    let mut editor = Editor::new(Document::from_text(&source));
    let missing = editor.document().rows().last().unwrap().id;
    editor.apply(&[Edit::DeleteRow { row: missing }]).unwrap();
    (editor, missing)
}

fn assert_row_coverage(session: &Session) {
    // I4, FB-7, T019 AC7: every plan row has exactly one visible replay disposition.
    let plan = session.plan();
    let rows: Vec<_> = session.rows().collect();
    assert_eq!(rows.len(), plan.rows.len());
    assert_eq!(
        rows.iter().map(|entry| entry.row.id).collect::<Vec<_>>(),
        plan.rows.iter().map(|row| row.id).collect::<Vec<_>>()
    );
    let unique: HashSet<_> = rows.iter().map(|entry| entry.row.id).collect();
    assert_eq!(unique.len(), rows.len());
    assert_eq!(session.gaps(), plan.order.gaps);
    for entry in rows {
        assert_eq!(entry.source, Source::Plan);
        assert_eq!(session.row(entry.row.id), Some(entry));
        if let Some(gap) = plan.order.gaps.iter().find(|gap| gap.row == entry.row.id) {
            assert_eq!(entry.disposition, RowDisposition::Unplaced { gap });
            continue;
        }
        let slot = plan
            .slots
            .iter()
            .find(|slot| slot.rows.contains(&entry.row.id))
            .unwrap();
        let expected = match &entry.row.classification.outcome {
            Outcome::Determined(RowKind::Expect) => RowDisposition::Observation { slot: slot.key },
            Outcome::Undetermined(issues) => RowDisposition::ClassificationUndetermined {
                slot: slot.key,
                issues,
            },
            Outcome::Determined(RowKind::Action | RowKind::Wait) => {
                match &slot.action_order.outcome {
                    Outcome::Determined(_) => RowDisposition::Command(Location::Command {
                        slot: slot.key,
                        row: entry.row.id,
                    }),
                    Outcome::Undetermined(issues) => RowDisposition::SlotOrderUndetermined {
                        slot: slot.key,
                        issues,
                    },
                }
            }
        };
        assert_eq!(entry.disposition, expected);
    }
}

fn assert_position_facts(session: &Session) {
    // interfaces.md 4.8 L120, 문서 03 §6 L86: source is always plan, including stale positions.
    let position = session.position();
    assert_eq!(position.source, Source::Plan);
    assert_eq!(position.revision, session.revision());
    assert_eq!(position.freshness, session.freshness());
    assert_eq!(position.order_basis, &session.plan().order.basis);
    if let Some(slot) = position.slot {
        // T019 decision 2 / 문서 03 §4 L55~L62: observations are slot members, not steps.
        let observations: Vec<_> = slot
            .rows
            .iter()
            .copied()
            .filter(|id| {
                session.row(*id).unwrap().row.classification.value() == Some(&RowKind::Expect)
            })
            .collect();
        assert_eq!(position.observations, observations);
        let incomplete = match &slot.action_order.outcome {
            Outcome::Determined(_) => false,
            Outcome::Undetermined(issues) => issues
                .iter()
                .any(|issue| matches!(issue.reason, Reason::UnplacedRows(_))),
        };
        assert_eq!(position.order_incomplete, incomplete);
    }
    if let Location::Command { row, slot } = position.location {
        let command = position.command.unwrap();
        assert_eq!(command.id, row);
        assert_eq!(position.slot.unwrap().key, slot);
        assert!(matches!(
            command.classification.value(),
            Some(RowKind::Action | RowKind::Wait)
        ));
    } else {
        assert!(position.command.is_none());
    }
}

fn assert_all_reachable_rows(plan: Arc<Plan>, revision: hbs_doc::Revision) {
    let mut session = Session::start(Arc::clone(&plan), revision, &Breakpoints::default()).unwrap();
    let mut expected = Vec::new();
    // The plan owns order (문서 03 §1 L8~L9, HC-040/041/153). Replay may not sort it anew.
    for key in &plan.order.known_slots {
        let slot = plan.slots.iter().find(|slot| slot.key == *key).unwrap();
        expected.push(Location::SlotBoundary(*key));
        if let Outcome::Determined(actions) = &slot.action_order.outcome {
            expected.extend(
                actions
                    .iter()
                    .map(|&row| Location::Command { slot: *key, row }),
            );
            // T019 decision 3: a slot end is an order position, not a clock/window endpoint.
            expected.push(Location::SlotEnd(*key));
        }
    }
    expected.push(Location::PlanEnd);
    for (index, location) in expected.iter().enumerate() {
        assert_eq!(session.position().location, *location);
        assert_position_facts(&session);
        if index + 1 < expected.len() {
            // T019 decision 4: an unknown slot has only its boundary. Never enter its actions.
            let operation = if matches!(
                session.availability(Operation::StepIn),
                Err(Unavailable::SlotOrderUndetermined { .. })
            ) {
                Operation::StepOver
            } else {
                Operation::StepIn
            };
            assert!(matches!(
                session.execute(operation).outcome,
                OperationOutcome::Moved { .. }
            ));
        }
    }
}

fn assert_operation_pair(first: &mut Session, second: &mut Session, operation: Operation) {
    // interfaces.md 4.8 L119 and T019 AC13/14: pure query, identical denial, no movement.
    let before = first.position().location;
    let state = first.state();
    let freshness = first.freshness();
    for query in Operation::ALL {
        assert_eq!(first.availability(query), second.availability(query));
        assert_eq!(first.position().location, before);
        assert_eq!(first.state(), state);
        assert_eq!(first.freshness(), freshness);
    }
    let queried = second.availability(operation);
    let first_result = first.execute(operation);
    assert_eq!(first_result.source, Source::Plan);
    match queried {
        Err(reason) => {
            assert_eq!(first_result.outcome, OperationOutcome::Unavailable(reason));
            assert_eq!(first_result.position.location, before);
        }
        Ok(()) => assert!(!matches!(
            first_result.outcome,
            OperationOutcome::Unavailable(_)
        )),
    }
    let second_result = second.execute(operation);
    assert_eq!(first_result, second_result);
    assert_eq!(first.position(), second.position());
    assert_eq!(first.state(), second.state());
    if state == SessionState::Stopped || freshness == Freshness::Stale {
        assert_eq!(first.position().location, before);
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 80,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(19001),
        max_shrink_iters: 512,
        ..ProptestConfig::default()
    })]

    #[test]
    fn arbitrary_documents_catalogs_and_operations_preserve_replay_contracts(
        rows in proptest::collection::vec((0u8..8, 0u8..8, 0u8..8, 0u16..1001), 0..24),
        kinds in proptest::collection::vec(0u8..7, 4..5),
        catalog_present in any::<bool>(),
        requested_breakpoints in proptest::collection::vec(0usize..32, 0..16),
        events in proptest::collection::vec((0u8..12, 0usize..32), 0..64),
    ) {
        let (mut editor, missing) = editor_with_missing_row(&fake_source(&rows));
        let catalog = fake_catalog(&kinds);
        let revision = editor.revision();
        let plan = Arc::new(calculate(editor.document(), catalog_present.then_some(&catalog)));
        let mut changed_catalog = plan.inputs.catalog.clone().unwrap_or(CatalogInput {
            versions: catalog.versions().clone(),
            commands: catalog.commands().to_vec(),
        });
        changed_catalog.commands.push(Command::new("FakeAddedKnowledge", Evidence::unverified(contract())));
        let end = editor.document().source().len();
        editor.apply(&[Edit::Replace { span: Span { start: end, end }, text: "# fake revision change\n".into() }]).unwrap();
        let newer_revision = editor.revision();
        assert_ne!(newer_revision, revision);
        let pool: Vec<_> = plan.rows.iter().map(|row| row.id).chain(std::iter::once(missing)).collect();
        let mut first_breakpoints = Breakpoints::new(requested_breakpoints.iter().map(|index| pool[index % pool.len()]).chain(std::iter::once(missing)));
        let mut second_breakpoints = first_breakpoints.clone();
        let mut first = Session::start(Arc::clone(&plan), revision, &first_breakpoints).unwrap();
        let mut second = Session::start(Arc::clone(&plan), revision, &second_breakpoints).unwrap();
        assert_row_coverage(&first);
        assert_all_reachable_rows(Arc::clone(&plan), revision);
        assert!(first.row(missing).is_none());

        // Ensure every generated case also exercises stale and ended sessions, even an empty event list.
        let suffix = [(7, 0), (0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (5, 0), (0, 0)];
        for (event, row_index) in events.into_iter().chain(suffix) {
            match event {
                0..=5 => assert_operation_pair(&mut first, &mut second, Operation::ALL[usize::from(event)]),
                6 | 7 => {
                    let current = if event == 6 { revision } else { newer_revision };
                    assert_eq!(first.observe_inputs(current, plan.inputs.catalog.as_ref()), second.observe_inputs(current, plan.inputs.catalog.as_ref()));
                    if event == 7 {
                        assert_eq!(first.freshness(), Freshness::Stale);
                    }
                }
                8 | 9 => {
                    let row = pool[row_index % pool.len()];
                    let enabled = event == 8;
                    assert_eq!(
                        first.set_breakpoint(&mut first_breakpoints, row, enabled),
                        second.set_breakpoint(&mut second_breakpoints, row, enabled),
                    );
                    assert_eq!(first_breakpoints, second_breakpoints);
                }
                _ => {
                    // hbs_plan §2: equal version labels cannot hide a changed catalog record.
                    let current_catalog = if event == 10 { Some(&changed_catalog) } else { plan.inputs.catalog.as_ref() };
                    assert_eq!(first.observe_inputs(revision, current_catalog), second.observe_inputs(revision, current_catalog));
                    if event == 10 {
                        assert_eq!(first.freshness(), Freshness::Stale);
                    }
                }
            }
            assert_position_facts(&first);
            assert_eq!(first.breakpoint_resolutions().collect::<Vec<_>>(), second.breakpoint_resolutions().collect::<Vec<_>>());
        }
        assert_eq!(first.state(), SessionState::Stopped);
        assert_eq!(first.freshness(), Freshness::Stale);
    }

    #[test]
    fn malformed_public_plan_references_are_rejected_without_panicking(kind in 0u8..8) {
        // ER-5, T019 AC14: external DTOs cannot turn malformed references into an indexed panic.
        let source = format!("{HEADER}1,1,Fake0,,0,fake action\n1,1,Fake1,,0,fake expect\n2,1,Fake0,,0,fake action\n");
        let (editor, missing) = editor_with_missing_row(&source);
        let catalog = fake_catalog(&[1, 2, 3, 4]);
        let mut plan = calculate(editor.document(), Some(&catalog));
        match kind {
            0 => plan.rows.push(plan.rows[0].clone()),
            1 => plan.slots.push(plan.slots[0].clone()),
            2 => plan.order.known_slots.clear(),
            3 => plan.slots[0].rows.push(missing),
            4 => plan.slots[0].rows.push(plan.rows[0].id),
            5 => plan.slots[0].action_order.outcome = Outcome::Determined(vec![plan.rows[1].id]),
            6 => plan.slots[0].action_order.outcome = Outcome::Determined(vec![plan.rows[2].id]),
            _ => plan.slots[0].action_order.outcome = Outcome::Undetermined(Vec::new()),
        }
        prop_assert!(Session::start(Arc::new(plan), editor.revision(), &Breakpoints::new([missing])).is_err());
    }
}
