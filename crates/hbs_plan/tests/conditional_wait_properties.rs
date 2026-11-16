// Bounded generated inputs; no external dependency, unbounded values, or retained history.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashSet;

use hbs_catalog::{
    Catalog, Command, CommandKind, ContractId, Evidence, Knowledge, UnverifiedBasis, Versions,
    WaitBehavior,
};
use hbs_doc::{Document, RowId};
use hbs_plan::{
    ConditionalWaitSemantics, Fact, Issue, Outcome, Plan, PlannedMillis, Reason, Rule, SlotKey,
    TimeSource, calculate,
};

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";

struct Generator(u64);

impl Generator {
    fn next(&mut self, limit: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 32) as usize) % limit
    }
}

fn versions() -> Versions {
    Versions {
        runner: Knowledge::NotProvided,
        catalog: Knowledge::NotProvided,
        kb: Knowledge::NotProvided,
    }
}

fn wait_evidence() -> Evidence {
    Evidence::Unverified(UnverifiedBasis::new(
        ContractId::new("HC-213").unwrap(),
        vec![
            ContractId::new("HC-057").unwrap(),
            ContractId::new("HC-213").unwrap(),
        ],
    ))
}

fn assert_fact_references<T>(fact: &Fact<T>, ids: &HashSet<RowId>) {
    assert!(fact.rows.iter().all(|id| ids.contains(id)));
    if let Outcome::Undetermined(issues) = &fact.outcome {
        assert!(!issues.is_empty());
        assert!(
            issues
                .iter()
                .all(|issue| issue.row.is_none_or(|id| ids.contains(&id)))
        );
    }
}

fn assert_preserved_inputs(plan: &Plan, document: &Document, catalog: Option<&Catalog>) {
    // interfaces.md 4.6 / T035 acceptance 9: every input row and raw snapshot survives.
    assert_eq!(plan.source, TimeSource::StudioPlan);
    assert_eq!(plan.inputs.document_source, document.source());
    assert_eq!(
        plan.inputs
            .catalog
            .as_ref()
            .map(|input| input.commands.as_slice()),
        catalog.map(Catalog::commands)
    );
    assert_eq!(
        plan.inputs.catalog.as_ref().map(|input| &input.versions),
        catalog.map(Catalog::versions)
    );
    let ids: HashSet<_> = document.rows().iter().map(|row| row.id).collect();
    assert_eq!(ids.len(), plan.rows.len());
    assert_eq!(
        plan.rows.iter().map(|row| row.id).collect::<Vec<_>>(),
        document.rows().iter().map(|row| row.id).collect::<Vec<_>>()
    );
    for (row, input) in plan.rows.iter().zip(document.rows()) {
        assert_eq!(row.span, input.span);
        assert_eq!(row.line, input.line);
        assert_eq!(row.tc, input.tc);
        assert_eq!(row.sequence, input.sequence);
        assert_eq!(row.window_time, input.window_time);
        assert!(document.text(row.span).is_some());
        assert_fact_references(&row.classification, &ids);
        assert_fact_references(&row.window, &ids);
        assert_fact_references(&row.wait_behavior, &ids);
        assert_fact_references(&row.conditional_wait_maximum, &ids);
        assert_eq!(row.wait_behavior.rows, vec![row.id]);
        assert_eq!(row.conditional_wait_maximum.rows, vec![row.id]);
        if let Some(wait) = &row.direct_wait {
            assert_fact_references(wait, &ids);
        }
    }
    let mut assigned = HashSet::new();
    for slot in &plan.slots {
        assert_fact_references(&slot.action_order, &ids);
        assert_fact_references(&slot.observation, &ids);
        for row in &slot.rows {
            assert!(ids.contains(row));
            assert!(assigned.insert(*row));
        }
        if let Some(observation) = slot.observation.value() {
            assert!(
                observation
                    .determined_by
                    .iter()
                    .all(|id| slot.rows.contains(id))
            );
        }
    }
    for gap in &plan.order.gaps {
        assert!(assigned.insert(gap.row));
        assert!(!gap.issues.is_empty());
        assert!(
            gap.issues
                .iter()
                .all(|issue| issue.row.is_none_or(|id| ids.contains(&id)))
        );
    }
    assert_eq!(assigned, ids);
}

#[test]
fn small_documents_with_all_wait_behaviors_are_total_deterministic_and_preserve_inputs() {
    // Fixed seed 35035, 384 cases, <= 16 source pieces and 4..=6 commands.
    // T035 acceptance 9; AGENTS §5: each case is dropped before the next one.
    let mut rng = Generator(35035);
    let pieces = [
        "",
        "\0",
        "한글🧪",
        "\u{feff}",
        "\n",
        "\r\n",
        ",",
        "\"",
        "# FAKE comment\n",
        "1,1,FakeA,Limit=50,100,fake\n",
        "2,1,FakeB,waitTime=7,0,fake\n",
        "1,2,FakeC,최대🧪=01,3,fake\n",
        "1,1,FakeD,Limit=0,0,fake\n",
        "1,1,FakeAlias,Limit=18446744073709551616,0,fake\n",
        "1,,FakeA,broken,1,fake\n",
        "0,01,FakeB, Limit=5,bad,fake\n",
        "1,1,FakeC,Limit=1;limit=2,0,fake\n",
        "1,1,FakeD,;;,0,fake\n",
        "1,1,FakeA,\"open\n",
    ];
    let names = ["FakeA", "FakeB", "FakeC", "FakeD", "FakeA", "FakeAlias"];
    let keys = ["Limit", "최대🧪", " K ", "", "limit"];
    for case in 0..384 {
        let mut source = if rng.next(3) == 0 {
            String::new()
        } else {
            HEADER.to_owned()
        };
        for _ in 0..rng.next(17) {
            source.push_str(pieces[rng.next(pieces.len())]);
        }
        let mut commands = Vec::new();
        for (index, name) in names.iter().take(4 + rng.next(3)).enumerate() {
            let mut command = Command::new(*name, Evidence::Confirmed);
            if rng.next(2) == 0 {
                command.aliases = Knowledge::known(vec!["FakeAlias".into()]);
            }
            command.kind = match rng.next(5) {
                0 => Knowledge::NotProvided,
                1 => Knowledge::known(CommandKind::Action),
                2 => Knowledge::known(CommandKind::Expect),
                3 => Knowledge::known(CommandKind::Wait),
                _ => Knowledge::known(CommandKind::Other("FAKE future kind".into())),
            };
            let behavior = match (index + case) % 4 {
                0 => None,
                1 => Some(WaitBehavior::Direct),
                2 => Some(WaitBehavior::Conditional {
                    timeout_param: keys[rng.next(keys.len())].into(),
                }),
                _ => Some(WaitBehavior::Other(" FAKE 대기🚀\r\n".into())),
            };
            command.wait_behavior = match behavior {
                None => Knowledge::NotProvided,
                Some(value) => Knowledge::Provided {
                    value,
                    evidence: wait_evidence(),
                },
            };
            commands.push(command);
        }
        let supplied = Catalog::new(versions(), commands);
        let catalog = if rng.next(5) == 0 {
            None
        } else {
            Some(&supplied)
        };
        let document = Document::from_text(&source);
        let first = calculate(&document, catalog);
        assert_eq!(first, calculate(&document, catalog), "case {case}");
        assert_eq!(document.source(), source);
        assert_preserved_inputs(&first, &document, catalog);
    }
}

#[test]
fn generated_unclassified_conditional_rows_match_an_independent_upper_bound_oracle() {
    // Fixed seed 35036, 256 cases, 2..=16 rows, four supplied commands.
    // HC-214 / T035 decision 5: the generated positive ASCII integer is the maximum.
    // 문서 03 §3 L49 / HC-057: it is an upper bound; decisions 2/3 keep classification
    // and cycle uncertainty independently. No oracle calls the implementation reader.
    let mut rng = Generator(35036);
    let keys = ["Limit", "최대🧪", "timeout", "FakeMs"];
    for case in 0..256 {
        let key = keys[rng.next(keys.len())];
        let mut maximum = Command::new("FakeMaximum", Evidence::Confirmed);
        maximum.aliases = Knowledge::known(vec!["FakeMaximumAlias".into()]);
        maximum.allowed_params = Knowledge::known(Vec::new());
        maximum.wait_behavior = Knowledge::Provided {
            value: WaitBehavior::Conditional {
                timeout_param: key.into(),
            },
            evidence: wait_evidence(),
        };
        let mut direct = Command::new("FakeDirect", Evidence::Confirmed);
        direct.kind = Knowledge::known(CommandKind::Wait);
        direct.wait_behavior = Knowledge::known(WaitBehavior::Direct);
        let mut action = Command::new("FakeAction", Evidence::Confirmed);
        action.kind = Knowledge::known(CommandKind::Action);
        let mut other = Command::new("FakeOther", Evidence::Confirmed);
        other.wait_behavior = Knowledge::known(WaitBehavior::Other("FAKE future wait".into()));
        let catalog = Catalog::new(versions(), vec![maximum, direct, action, other]);
        let mut source = HEADER.to_owned();
        let mut expected = Vec::new();
        for index in 0..2 + rng.next(15) {
            let tc = 1 + rng.next(3) as u64;
            let sequence = 1 + rng.next(3) as u64;
            let window = rng.next(1001) as u64;
            let kind = if index == 0 { 0 } else { rng.next(4) };
            if kind == 0 {
                let ms = if rng.next(8) == 0 {
                    u64::MAX
                } else {
                    1 + rng.next(5000) as u64
                };
                let spelling = if rng.next(2) == 0 {
                    format!("{ms}")
                } else {
                    format!("00{ms}")
                };
                let name = if rng.next(2) == 0 {
                    "FakeMaximum"
                } else {
                    "FakeMaximumAlias"
                };
                source.push_str(&format!(
                    "{tc},{sequence},{name},{key}={spelling},{window},fake\n"
                ));
                expected.push((index, SlotKey { tc, sequence }, ms, window));
            } else {
                let (name, params) = match kind {
                    1 => ("FakeDirect", "waitTime=7"),
                    2 => ("FakeAction", ""),
                    _ => ("FakeOther", ""),
                };
                source.push_str(&format!("{tc},{sequence},{name},{params},{window},fake\n"));
            }
        }
        let document = Document::from_text(&source);
        let plan = calculate(&document, Some(&catalog));
        assert_preserved_inputs(&plan, &document, Some(&catalog));
        assert_eq!(plan, calculate(&document, Some(&catalog)), "case {case}");
        assert!(!expected.is_empty());
        for (index, slot_key, ms, window) in expected {
            let row = &plan.rows[index];
            let maximum = row.conditional_wait_maximum.value().unwrap();
            assert_eq!(maximum.upper_bound, PlannedMillis(ms));
            assert_eq!(maximum.source, TimeSource::StudioPlan);
            assert_eq!(
                maximum.semantics,
                ConditionalWaitSemantics::UpperBoundMayCompleteEarlier
            );
            assert_eq!(row.window.value(), Some(&PlannedMillis(window)));
            assert!(row.direct_wait.is_none());
            assert_eq!(
                row.wait_behavior.value(),
                Some(&WaitBehavior::Conditional {
                    timeout_param: key.into()
                })
            );
            assert_eq!(
                row.classification.outcome,
                Outcome::Undetermined(vec![Issue {
                    row: Some(row.id),
                    reason: Reason::ClassificationNotProvided,
                }])
            );
            let basis = &row.conditional_wait_maximum.basis;
            assert!(basis.rules.contains(&Rule::ConditionalWaitMaximum));
            for assumption in ["HC-213", "HC-057", "HC-214"] {
                assert!(basis.assumptions.contains(&assumption));
            }
            assert!(basis.catalog_evidence.contains(&wait_evidence()));
            let slot = plan.slots.iter().find(|slot| slot.key == slot_key).unwrap();
            let Outcome::Undetermined(issues) = &slot.observation.outcome else {
                panic!("conditional row must keep its cycle undetermined");
            };
            for reason in [
                Reason::ClassificationNotProvided,
                Reason::ConditionalWaitCycleUnspecified,
            ] {
                assert!(issues.contains(&Issue {
                    row: Some(row.id),
                    reason,
                }));
            }
        }
    }
}
