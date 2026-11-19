// Bounded deterministic generated-input properties; no new dependency or growing history.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeMap, HashSet};

use hbs_catalog::{Catalog, Command, CommandKind, ContractId, Evidence, Knowledge, Versions};
use hbs_doc::{Document, Input};
use hbs_plan::{Fact, Outcome, Plan, PlannedMillis, Rule, SlotKey, TimeSource, calculate};

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";

type OracleMembers = Vec<(usize, bool, u64)>;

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
        runner: Knowledge::known("FAKE-PROPERTY-RUNNER".into()),
        catalog: Knowledge::NotProvided,
        kb: Knowledge::NotProvided,
    }
}

fn assert_fact<T>(fact: &Fact<T>, ids: &HashSet<hbs_doc::RowId>) {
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

fn assert_structure(plan: &Plan, document: &Document) {
    // interfaces.md 4.6: all candidate rows survive; unresolved facts explain themselves.
    assert_eq!(plan.source, TimeSource::StudioPlan);
    assert_eq!(plan.inputs.document_source, document.source());
    assert_eq!(
        plan.rows.iter().map(|row| row.id).collect::<Vec<_>>(),
        document.rows().iter().map(|row| row.id).collect::<Vec<_>>()
    );
    let ids: HashSet<_> = plan.rows.iter().map(|row| row.id).collect();
    assert_eq!(ids.len(), plan.rows.len());
    let mut assigned = HashSet::new();
    for slot in &plan.slots {
        assert_fact(&slot.observation, &ids);
        assert_fact(&slot.action_order, &ids);
        for id in &slot.rows {
            assert!(assigned.insert(*id));
            let row = plan.rows.iter().find(|row| row.id == *id).unwrap();
            assert_eq!(row.tc.input, Input::Value(slot.key.tc));
            assert_eq!(row.sequence.input, Input::Value(slot.key.sequence));
        }
    }
    for gap in &plan.order.gaps {
        assert!(assigned.insert(gap.row));
        assert!(!gap.issues.is_empty());
    }
    assert_eq!(assigned, ids);
    assert!(
        plan.order
            .known_slots
            .windows(2)
            .all(|pair| pair[0] < pair[1])
    );
    assert_eq!(
        plan.order.known_slots,
        plan.slots.iter().map(|slot| slot.key).collect::<Vec<_>>()
    );
    for row in &plan.rows {
        assert_fact(&row.classification, &ids);
        assert_fact(&row.window, &ids);
        if let Some(wait) = &row.direct_wait {
            assert_fact(wait, &ids);
        }
        assert!(document.text(row.span).is_some());
    }
}

#[test]
fn arbitrary_small_documents_and_catalogs_are_total_deterministic_and_lossless_in_identity() {
    // Fixed seed 13013, 384 independent cases, <= 24 source pieces and <= 7 commands.
    // interfaces.md 4.6 totality/determinism; AGENTS §5 bounded-memory requirement.
    let mut rng = Generator(13013);
    let pieces = [
        "",
        "\0",
        "한글🧪",
        "\u{feff}",
        "\n",
        "\r",
        "\r\n",
        ",",
        "\"",
        "\"\"",
        "-",
        "# fake comment\n",
        " ",
        "1,1,FakeA,,100,fake\n",
        "2,3,FakeE,,0,fake\n",
        "1,1,Wait,waitTime=50,100,fake\n",
        "1,,FakeA,broken,9,fake\n",
        "1,1,FakeA,\"open\n",
        "1,1,FakeA,,,fake\n",
        "1,1,Unknown,,1,fake\n",
        "1,1,FakeA,waitTime=;waitTime=1,1,fake\n",
        "0,01,FakeE,WaitTime=100,bad,fake\n",
    ];
    let names = [
        "",
        "FakeA",
        "FakeE",
        "Wait",
        "WaitForFake",
        "FAKEA",
        "한글🧪",
        "ÄFake",
    ];
    for case in 0..384 {
        let mut source = if rng.next(2) == 0 {
            HEADER.to_owned()
        } else {
            String::new()
        };
        for _ in 0..rng.next(25) {
            source.push_str(pieces[rng.next(pieces.len())]);
        }
        let mut commands = Vec::new();
        for _ in 0..rng.next(8) {
            let mut command = Command::new(names[rng.next(names.len())], Evidence::Confirmed);
            command.aliases = if rng.next(2) == 0 {
                Knowledge::known(vec![names[rng.next(names.len())].into()])
            } else {
                Knowledge::NotProvided
            };
            command.kind = match rng.next(5) {
                0 => Knowledge::NotProvided,
                1 => Knowledge::known(CommandKind::Action),
                2 => Knowledge::known(CommandKind::Expect),
                3 => Knowledge::unverified(CommandKind::Wait, ContractId::new("HC-154").unwrap()),
                _ => Knowledge::known(CommandKind::Other("FakeFutureKind".into())),
            };
            commands.push(command);
        }
        let data = Catalog::new(versions(), commands);
        let catalog = if rng.next(5) == 0 { None } else { Some(&data) };
        let document = Document::from_text(&source);
        let first = calculate(&document, catalog);
        let second = calculate(&document, catalog);
        assert_eq!(first, second, "determinism case {case}");
        assert_eq!(document.source(), source);
        assert_structure(&first, &document);
        // Both results and inputs are dropped each iteration; no history accumulates.
    }
}

#[test]
fn generated_known_slots_agree_with_document_rule_oracle() {
    // Independent inputs and expected values from 문서 03 §1 L8~L20, HC-149/151/152.
    // Fixed seed 13014, 256 cases, 0..23 rows. This includes shuffled, repeated keys.
    let mut rng = Generator(13014);
    let mut action = Command::new("FakeA", Evidence::Confirmed);
    action.kind = Knowledge::known(CommandKind::Action);
    let mut expect = Command::new("FakeE", Evidence::Confirmed);
    expect.kind = Knowledge::known(CommandKind::Expect);
    let data = Catalog::new(versions(), vec![action, expect]);
    for _ in 0..256 {
        let mut source = HEADER.to_owned();
        let mut oracle: BTreeMap<(u64, u64), OracleMembers> = BTreeMap::new();
        for index in 0..rng.next(24) {
            let tc = (rng.next(4) + 1) as u64;
            let sequence = (rng.next(5) + 1) as u64;
            let is_action = rng.next(2) == 0;
            let duration = [0, 0, 1, 5, 100, 300, 1000][rng.next(7)];
            let name = if is_action { "FakeA" } else { "FakeE" };
            source.push_str(&format!("{tc},{sequence},{name},,{duration},fake\n"));
            oracle
                .entry((tc, sequence))
                .or_default()
                .push((index, is_action, duration));
        }
        let document = Document::from_text(&source);
        let plan = calculate(&document, Some(&data));
        assert!(plan.order.gaps.is_empty());
        assert_eq!(plan.slots.len(), oracle.len());
        for (slot, ((tc, sequence), members)) in plan.slots.iter().zip(oracle) {
            assert_eq!(slot.key, SlotKey { tc, sequence });
            let expected_rows: Vec<_> = members
                .iter()
                .map(|(index, _, _)| document.rows()[*index].id)
                .collect();
            assert_eq!(slot.rows, expected_rows);
            let has_action = members.iter().any(|(_, action, _)| *action);
            let has_expect = members.iter().any(|(_, action, _)| !action);
            let eligible: Vec<_> = members
                .iter()
                .filter(|(_, action, _)| !has_action || *action)
                .collect();
            let maximum = eligible.iter().map(|(_, _, ms)| *ms).max().unwrap();
            let (expected, rule, winners) = if has_action && maximum == 0 {
                if has_expect {
                    (5, Rule::ActionExpectZeroMinimum, expected_rows)
                } else {
                    (0, Rule::ActionOnlyZero, expected_rows)
                }
            } else {
                let winners = eligible
                    .iter()
                    .filter(|(_, _, ms)| *ms == maximum)
                    .map(|(index, _, _)| document.rows()[*index].id)
                    .collect();
                (
                    maximum,
                    if has_action {
                        Rule::ActionMaximum
                    } else {
                        Rule::ExpectMaximum
                    },
                    winners,
                )
            };
            let observed = slot
                .observation
                .value()
                .expect("all oracle inputs are known");
            assert_eq!(observed.duration, PlannedMillis(expected));
            assert_eq!(observed.rule, rule);
            assert_eq!(observed.determined_by, winners);
            let expected_actions: Vec<_> = members
                .iter()
                .filter(|(_, action, _)| *action)
                .map(|(index, _, _)| document.rows()[*index].id)
                .collect();
            assert_eq!(slot.action_order.value(), Some(&expected_actions));
        }
    }
}
