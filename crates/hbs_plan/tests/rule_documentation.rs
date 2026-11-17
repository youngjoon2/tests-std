// These expects only check the fixed structure of the checked-in contract table.
#![allow(clippy::expect_used)]

use hbs_plan::Rule;

// One list supplies both the values under test and an exhaustive match. Adding
// a public variant fails compilation until the contract table is reviewed;
// removing or renaming one also fails instead of silently skipping its row.
macro_rules! contract_rules {
    ($($variant:ident),+ $(,)?) => {
        const RULES: &[Rule] = &[$(Rule::$variant),+];

        fn rule_name(rule: Rule) -> &'static str {
            match rule {
                $(Rule::$variant => stringify!($variant)),+
            }
        }
    };
}

contract_rules!(
    NumericSlotOrder,
    FileRowOrder,
    CatalogClassification,
    WindowTimeInput,
    EmptyWindowTimeIsZero,
    ActionMaximum,
    ExpectMaximum,
    ActionExpectZeroMinimum,
    ActionOnlyZero,
    ExplicitDirectWait,
    WindowTimeDirectWait,
    SingleWaitCycle,
    CatalogRoles,
    ResourceCandidates,
    ContextCandidates,
    EditAction,
    EditExpectTime,
    EditExpectPlacement,
    EditWait,
    EditRelations,
    ExpectConsumption,
    CatalogEvidence,
    EvidenceEligibility,
    ReceptionEvidence,
    StateEvidence,
    StoredEvidence,
    JudgmentTiming,
    ExplicitWaitTimeCondition,
    ActiveResourceCondition,
    ReferenceCondition,
    CatalogWaitBehavior,
    WaitClassificationCompatibility,
    ConditionalWaitMaximum,
    ConditionalWaitCycle,
);

#[test]
fn rule_table_covers_every_variant_and_exact_reference() {
    // hbs_plan.md §3 is the expected public inventory and reference text.
    // No expected references are read from product source or copied here.
    let contract = include_str!("../../../docs/interfaces/hbs_plan.md");
    let start = "<!-- rule-reference-table:start -->";
    let end = "<!-- rule-reference-table:end -->";
    assert_eq!(contract.matches(start).count(), 1, "one Rule table start");
    assert_eq!(contract.matches(end).count(), 1, "one Rule table end");
    let (_, after_start) = contract.split_once(start).expect("Rule table start");
    let (table, _) = after_start.split_once(end).expect("Rule table end");
    let entries: Vec<_> = table
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with('|'))
        .skip(2) // Markdown header and separator; all remaining rows are checked.
        .map(|line| {
            let cells: Vec<_> = line.split('|').map(str::trim).collect();
            assert_eq!(cells.len(), 6, "four Rule table columns: {line}");
            assert!(cells[0].is_empty() && cells[5].is_empty(), "{line}");
            assert!(!cells[2].is_empty(), "Rule meaning is missing: {line}");
            assert!(!cells[4].is_empty(), "Rule fact scope is missing: {line}");
            let name = cells[1]
                .strip_prefix('`')
                .and_then(|text| text.strip_suffix('`'))
                .expect("Rule name in backticks");
            let reference = cells[3]
                .strip_prefix('`')
                .and_then(|text| text.strip_suffix('`'))
                .expect("Rule reference in backticks");
            (name, reference)
        })
        .collect();

    assert_eq!(entries.len(), RULES.len(), "Rule table inventory size");
    for &rule in RULES {
        let name = rule_name(rule);
        let matches: Vec<_> = entries.iter().filter(|entry| entry.0 == name).collect();
        assert_eq!(matches.len(), 1, "exactly one documented row for {name}");
        assert_eq!(rule.reference(), matches[0].1, "reference for {name}");
    }
}
