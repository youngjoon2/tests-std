//! The std pack's revision 0.7.0 (package FX-STD7, the rest of GEN-V-12, `hbs_catalog.md`
//! 17.6): the twin of the shipped `supply@1` holds its load at its current limit with the
//! further cases of a twin reading (16.6.1), and its trip rule holds on the current that flows.
//! The shipped file is the frozen one (0.3.0) with the five lines of 0.6.0 (judgment D-26) and
//! the five lines of 0.7.0, and nothing else; no other declaration of the type changed, and no
//! reading was added. The trees are declared line by line from the text (`support::tree_of`).

use hbs_catalog::fixtures::{
    TEXT_PRODUCT_SUPPLY, TEXT_STD_SUPPLY, product_supply_v1, std_supply_v1,
};
use hbs_catalog::{DeviceType, Twin, TwinCase, TwinExpr, TwinReading, decode_type};
use hbs_schema::UnitTable;
use hbs_schema::fixtures::name;
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, reference, word};

use crate::support::{lines, tree_of};

/// The frozen supply file's lines, each in the place the shipped 0.7.0 file has it, with the
/// lines 0.6.0 and 0.7.0 put before, in place of or after it, written by hand from
/// `hbs_catalog.md` 17.5 and 17.6; and how many times each line the revisions change stands in
/// the frozen file.
fn shipped_from_frozen() -> (Vec<String>, [usize; 6]) {
    let mut hits = [0; 6];
    let mut shipped: Vec<String> = Vec::new();
    for line in lines(TEXT_STD_SUPPLY) {
        let before: &[&str] = match line {
            "[group.protection.verb.set_ovp]" => {
                hits[0] += 1;
                &["[group.protection]", "protects = \"hardware\""]
            }
            "[group.watchdog.verb.arm]" => {
                hits[1] += 1;
                &[
                    "[group.watchdog]",
                    "protects = \"watchdog\"",
                    "armed = { reading = \"watchdog_state\", field = \"state\", word = \"armed\" }",
                ]
            }
            _ => &[],
        };
        shipped.extend(before.iter().map(|line| (*line).to_owned()));
        let kept = match line {
            "when = [\"output == on\"]" => {
                hits[2] += 1;
                "when = [\"output == on\", \"current <= $limit\"]"
            }
            "when = [\"output == on\", \"current > $ocp\"]" => {
                hits[3] += 1;
                "when = [\"output == on\", \"current > $ocp\", \"limit > $ocp\"]"
            }
            other => other,
        };
        shipped.push(kept.to_owned());
        let after = match line {
            "value = \"voltage\"" => {
                hits[4] += 1;
                Some("case = [{ when = [\"output == on\"] }]")
            }
            "value = \"current\"" => {
                hits[5] += 1;
                Some("case = [{ when = [\"output == on\"], value = \"limit\" }]")
            }
            _ => None,
        };
        shipped.extend(after.map(str::to_owned));
    }
    (shipped, hits)
}

/// The shipped supply file is the frozen file with the five lines of 0.6.0 (the two protecting
/// groups' declarations, each right before its group's first table) and the five lines of 0.7.0
/// (`current <= $limit` added to the `when` of the twin readings `voltage` and `current`, one
/// `case` after each one's `value`, `limit > $ocp` added to the trip rule's `when`), and every
/// other line as it was, in its order. Each line the revisions change stands where 17.5 and 17.6
/// say, once (the twin readings' `when = ["output == on"]` twice). Mutations caught: another line
/// of the pack changed with them, a `case` left out or put on another reading, the trip rule
/// left as it was, a line of 0.6.0 lost.
#[test]
fn the_shipped_supply_is_the_frozen_file_with_its_declarations_and_its_current_limit() {
    let (expected, hits) = shipped_from_frozen();
    assert_eq!(hits, [1, 1, 2, 1, 1, 1]);
    assert_eq!(lines(TEXT_PRODUCT_SUPPLY), expected);
    assert_eq!(
        lines(TEXT_PRODUCT_SUPPLY).len(),
        lines(TEXT_STD_SUPPLY).len() + 7
    );
}

/// `output == on`, as a twin condition.
fn powered() -> hbs_script::Condition {
    condition(
        "output == on",
        &["output"],
        compare(CompareOp::Eq, word("on")),
    )
}

/// `<left> <op> $<right>`, as a twin condition.
fn against(text: &str, left: &str, op: CompareOp, right: &str) -> hbs_script::Condition {
    let written = format!("${right}");
    condition(text, &[left], compare(op, reference(&written, right, None)))
}

fn twin(kind: &DeviceType) -> &Twin {
    match &kind.twin {
        Some(twin) => twin,
        None => panic!("{:?} has no twin", kind.id),
    }
}

fn entry<'t>(twin: &'t Twin, reading: &str) -> &'t TwinReading {
    twin.readings
        .iter()
        .find(|entry| entry.reading.as_str() == reading)
        .unwrap_or_else(|| panic!("no twin entry {reading}"))
}

/// The shipped file decodes without a finding to its hand-made type. Its twin's `voltage` and
/// `current` hold while the output is on and the drawn current is within the setting `limit`
/// (`current <= $limit`), each with one case while the output is on: the voltage without a
/// value, the current at the state variable `limit`; their `values` and `otherwise` are the
/// frozen ones. Its one rule trips while the output is on and the current that flows is above
/// the OCP (`current > $ocp` and `limit > $ocp`), with the frozen effects. Everything else of the
/// type, the twin's other entries, state, inputs, ratings and the type's readings, is the frozen
/// supply's with the 0.6.0 declarations: no reading (such as a mode) was added. Mutations caught:
/// a case with a made-up voltage, the current's case at another variable (the drawn `current`),
/// the conditions of the trip rule left at the frozen ones, a reading added to show the limit.
#[test]
fn the_shipped_supply_twin_holds_its_load_at_its_limit_and_trips_on_the_current_that_flows() {
    let decoded = decode_type(
        &tree_of("shipped supply", TEXT_PRODUCT_SUPPLY),
        &UnitTable::product(),
    );
    assert_eq!(decoded.diagnostics, []);
    let Some(shipped) = decoded.value else {
        panic!("the shipped supply does not decode");
    };
    assert_eq!(shipped, product_supply_v1());

    let frozen = std_supply_v1();
    let within = || against("current <= $limit", "current", CompareOp::Le, "limit");
    let limited = twin(&shipped);
    let voltage = entry(limited, "voltage");
    let current = entry(limited, "current");
    assert_eq!(voltage.when, [powered(), within()]);
    assert_eq!(
        voltage.cases,
        [TwinCase {
            when: vec![powered()],
            value: None,
        }]
    );
    assert_eq!(current.when, [powered(), within()]);
    assert_eq!(
        current.cases,
        [TwinCase {
            when: vec![powered()],
            value: Some(TwinExpr::Var(name("limit"))),
        }]
    );
    for (reading, kept) in [("voltage", voltage), ("current", current)] {
        let was = entry(twin(&frozen), reading);
        assert_eq!(kept.values, was.values, "{reading}");
        assert_eq!(kept.otherwise, was.otherwise, "{reading}");
    }
    let [rule] = limited.rules.as_slice() else {
        panic!("one rule: {:?}", limited.rules);
    };
    assert_eq!(
        rule.when,
        [
            powered(),
            against("current > $ocp", "current", CompareOp::Gt, "ocp"),
            against("limit > $ocp", "limit", CompareOp::Gt, "ocp"),
        ]
    );
    let [was] = twin(&frozen).rules.as_slice() else {
        panic!("one frozen rule");
    };
    assert_eq!((&rule.set, &rule.emit), (&was.set, &was.emit));

    let with_frozen_twin_parts = Twin {
        readings: twin(&frozen).readings.clone(),
        rules: twin(&frozen).rules.clone(),
        ..limited.clone()
    };
    assert_eq!(&with_frozen_twin_parts, twin(&frozen));
    assert_eq!(shipped.readings.len(), frozen.readings.len());
    assert_eq!(
        DeviceType {
            protections: Vec::new(),
            twin: frozen.twin.clone(),
            ..shipped
        },
        frozen
    );
}
