//! Completion (description document, section 8) against the one hand table
//! `fixtures::completion_cases()` (its groups after `call` from every source, its types after
//! `uses` and its cut at `COMPLETION_ITEMS_MAX` included), and what the table does not hold:
//! the streams after `start`, the readings of a window and of each condition line, a role of a
//! group.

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
        layers: hbs_plan::ProcedureLayers::default(),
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
            layers: hbs_plan::ProcedureLayers::default(),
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
        [
            "voltage",
            "current",
            "setpoint",
            "output",
            "trip",
            "protection_state"
        ]
    );
    // A role of a group is one of its role parameters.
    let group = completion_at_end("uses supply main\ngroup g\n  param psu supply\n  ps", true);
    assert_eq!(labels(&group), [("psu", CandidateKind::Role)]);
}

/// The readings a condition offers are those its line may read (design 6.6): the event `trip`
/// in a window's `expect`, `never` and `let` and in a `watch never`; the levels only in an
/// `always` in a window and a `watch always` (an event there is `always-on-event`, package
/// S2-N9c), as outside a window. Catches: an event offered where the binding always refuses
/// it, an event withheld from a `never` or a `watch never`, the rule keyed on the window
/// instead of the line.
#[test]
fn a_condition_offers_the_readings_its_line_may_read() {
    let levels = [
        "voltage",
        "current",
        "setpoint",
        "output",
        "protection_state",
    ];
    let all = [
        "voltage",
        "current",
        "setpoint",
        "output",
        "trip",
        "protection_state",
    ];
    let window = "uses supply main\ntest T\n  main.on\n    within 1 s\n      ";
    let test = "uses supply main\ntest T\n  ";
    for (head, line, expected) in [
        (window, "expect main.", all.as_slice()),
        (window, "never main.", all.as_slice()),
        (window, "let v = main.", all.as_slice()),
        (window, "always main.", levels.as_slice()),
        (test, "watch never main.", all.as_slice()),
        (test, "watch always main.", levels.as_slice()),
        (test, "expect main.", levels.as_slice()),
        (test, "wait until main.", levels.as_slice()),
    ] {
        let text = format!("{head}{line}");
        let completion = completion_at_end(&text, true);
        let readings: Vec<&str> = labels(&completion)
            .iter()
            .map(|(label, _)| *label)
            .collect();
        assert_eq!(readings, expected, "{line}");
    }
}

#[test]
fn candidates_past_the_bound_are_counted_and_not_given() {
    // A role of every name `q0` … : more roles than the bound, with their `uses` lines. No
    // keyword starts with `q` (contract 27 row b).
    let mut text = String::new();
    for k in 0..(COMPLETION_ITEMS_MAX + 5) {
        text.push_str(&format!("uses supply q{k}\n"));
    }
    text.push_str("test T\n  q");
    let completion = completion_at_end(&text, false);
    assert_eq!(completion.candidates.len(), COMPLETION_ITEMS_MAX);
    assert_eq!(completion.omitted, 5);
    assert_eq!(completion.candidates[0].label, "q0");
}

/// Contract 27 row b: a `$name` is offered where its scope reaches (section 8, 4.10 item 15):
/// the file `setup`'s `let`s in a test and in the file `teardown`, a name of a loop only inside
/// it, nothing from the lines after the caret's line; a typed prefix keeps the names that start
/// with it.
#[test]
fn a_name_is_offered_where_its_scope_reaches() {
    let names = |text: &str| -> Vec<(String, CandidateKind)> {
        completion_at_end(text, false)
            .candidates
            .iter()
            .map(|candidate| (candidate.label.clone(), candidate.kind))
            .collect()
    };
    let reference = |label: &str| (label.to_owned(), CandidateKind::Reference);
    assert_eq!(
        names(
            "uses supply main\nsetup\n  let base = main.voltage\ntest T\n  for each x in 1 V, 2 V\n    let inner = main.voltage\n  main.set voltage=$"
        ),
        [reference("$base")]
    );
    assert_eq!(
        names(
            "uses supply main\nsetup\n  let base = main.voltage\nteardown\n  let own = main.voltage\n  main.set voltage=$"
        ),
        [reference("$base"), reference("$own")]
    );
    assert_eq!(
        names(
            "uses supply main\ntest T\n  repeat 2\n    let r = main.voltage\n    main.set voltage=$"
        ),
        [reference("$r")]
    );
    assert_eq!(
        names(
            "uses supply main\ntest T\n  let bb = main.voltage\n  let ab = main.voltage\n  main.set voltage=$b"
        ),
        [reference("$bb")]
    );
}

/// Contract 27 row b: the keywords of a line head follow the place its indentation gives
/// (`hbs_script.md` 4.2, 19.1): under a command only `within`, under a `for each` its `in` line
/// too, inside a `step` no second `step`, and nothing where the indentation gives no place.
#[test]
fn the_keywords_of_a_line_head_follow_its_place() {
    let keywords = |text: &str| -> Vec<String> {
        completion_at_end(text, false)
            .candidates
            .iter()
            .filter(|candidate| candidate.kind == CandidateKind::Keyword)
            .map(|candidate| candidate.label.clone())
            .collect()
    };
    assert_eq!(
        keywords("uses supply main\ntest T\n  main.on\n    "),
        ["within"]
    );
    assert!(
        keywords("uses supply main\ntest T\n  for each v in 1 V\n    ").contains(&"in".to_owned())
    );
    assert!(
        !keywords("uses supply main\ntest T\n  step S\n    main.on\n    ")
            .contains(&"step".to_owned())
    );
    assert!(
        keywords("uses supply main\ntest T\n  step S\n    main.on\n  ")
            .contains(&"step".to_owned())
    );
    // Three spaces in a file of two-space indentation, and a tab.
    assert_eq!(
        completion_at_end("uses supply main\ntest T\n  main.on\n   ", false).candidates,
        []
    );
    assert_eq!(
        completion_at_end("uses supply main\ntest T\n\t", false).candidates,
        []
    );
}
