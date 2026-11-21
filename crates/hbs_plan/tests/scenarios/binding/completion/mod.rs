//! Completion (description document, section 8) against the one hand table
//! `fixtures::completion_cases()` (its groups after `call` from every source, its types after
//! `uses` and its cut at `COMPLETION_ITEMS_MAX` included), and what the table does not hold:
//! the streams after `start`, the readings of a window, a role of a group.

use hbs_bench::fixtures::dut_ecu_a;
use hbs_catalog::fixtures::{registry_demo, std_registry};
use hbs_plan::fixtures::{CaseProfile, CaseRegistry, completion_cases};
use hbs_plan::{
    COMPLETION_ITEMS_MAX, CandidateKind, Completion, CompletionInput, DutInput, ImportTarget,
    complete,
};
use hbs_script::NodeKind;

use super::support::{FileOf, written};

/// The completion at the end of `text` with `std_registry()` and `ecu_a` when `profile`.
fn completion_at_end(text: &str, profile: bool) -> Completion {
    let file = written(text, 'a');
    let registry = std_registry();
    let run = dut_ecu_a();
    complete(&CompletionInput {
        files: &[file.source()],
        file: 0,
        offset: text.len(),
        pack_groups: &[],
        registry: &registry,
        dut: profile.then_some(DutInput {
            profile: &run,
            procedures: None,
        }),
    })
}

#[test]
fn every_case_of_the_hand_table_is_what_complete_gives() {
    let cases = completion_cases();
    assert!(!cases.is_empty());
    for case in cases {
        // The case's file, then its imports in line order, then the profile's procedures.
        let test = written(&case.text, 'a');
        let imported: Vec<FileOf> = case.imports.iter().map(|text| written(text, 'b')).collect();
        let procedures = case.procedures.map(|text| written(text, 'c'));
        let mut root = test.source();
        root.imports = test
            .script
            .nodes
            .iter()
            .filter(|node| matches!(node.kind, NodeKind::Import(_)))
            .zip(1..)
            .map(|(node, index)| (node.line, ImportTarget::File(index)))
            .collect();
        assert_eq!(root.imports.len(), imported.len(), "{}", case.name);
        let mut files = vec![root];
        files.extend(imported.iter().map(FileOf::source));
        let procedures_at = procedures.as_ref().map(|file| {
            files.push(file.source());
            files.len() - 1
        });
        let registry = match case.registry {
            CaseRegistry::Std => std_registry(),
            CaseRegistry::Demo => registry_demo(),
        };
        let run = dut_ecu_a();
        let dut = match case.profile {
            CaseProfile::None => {
                assert!(procedures_at.is_none(), "{}", case.name);
                None
            }
            CaseProfile::EcuA => Some(DutInput {
                profile: &run,
                procedures: procedures_at,
            }),
        };
        let completion = complete(&CompletionInput {
            files: &files,
            file: 0,
            offset: case.offset,
            pack_groups: &[],
            registry: &registry,
            dut,
        });
        assert_eq!(completion, case.expected, "{}", case.name);
    }
}

fn labels(completion: &Completion) -> Vec<(&str, CandidateKind)> {
    completion
        .candidates
        .iter()
        .map(|candidate| (candidate.label.as_str(), candidate.kind))
        .collect()
}

#[test]
fn the_places_beyond_the_table_offer_what_their_declarations_name() {
    let call = completion_at_end(
        "uses supply main\ngroup power_cycle\n  param psu supply\n  psu.off\ntest T\n  call pow",
        true,
    );
    assert_eq!(labels(&call), [("power_cycle", CandidateKind::Group)]);
    let uses = completion_at_end("uses re", true);
    assert_eq!(labels(&uses), [("relay", CandidateKind::Type)]);
    let start = completion_at_end("uses can bus\ntest T\n  start bus.", true);
    assert_eq!(labels(&start), [("log", CandidateKind::Member)]);
    // In a window an event is offered too.
    let window = completion_at_end(
        "uses supply main\ntest T\n  main.on\n    within 1 s\n      expect main.",
        true,
    );
    let readings: Vec<&str> = labels(&window).iter().map(|(label, _)| *label).collect();
    assert_eq!(
        readings,
        ["voltage", "current", "setpoint", "output", "trip"]
    );
    // A role of a group is one of its role parameters.
    let group = completion_at_end("uses supply main\ngroup g\n  param psu supply\n  ps", true);
    assert_eq!(labels(&group), [("psu", CandidateKind::Role)]);
}

#[test]
fn candidates_past_the_bound_are_counted_and_not_given() {
    // A role of every name `r0` … : more roles than the bound, with their `uses` lines.
    let mut text = String::new();
    for k in 0..(COMPLETION_ITEMS_MAX + 5) {
        text.push_str(&format!("uses supply r{k}\n"));
    }
    text.push_str("test T\n  r");
    let completion = completion_at_end(&text, false);
    assert_eq!(completion.candidates.len(), COMPLETION_ITEMS_MAX);
    assert_eq!(completion.omitted, 5);
    assert_eq!(completion.candidates[0].label, "r0");
}
