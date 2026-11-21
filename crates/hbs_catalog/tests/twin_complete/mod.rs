//! The twin rule of contract 24 branch by branch (`hbs_catalog.md` 16.9, package S2-AN, G1 of
//! the stage-2 check): a type with a twin has a twin entry for the safe verb of every safe
//! position (the one of a fixed safe state), for the reading each of them confirms with, and for
//! every reading a verb of the root or of a group names in `requires_fresh` or `confirmed_by`.
//! Two hand-written type files hold every branch with a member of its own; a case takes out one
//! twin entry and nothing else, and the decoder must give exactly the one finding of the
//! contract (`twin-incomplete`, an error of layer `binding` on the `twin` key) and no type. The
//! files as written give no finding.
//!
//! The cases are a hand list. A second list, the branches of 16.9 written from the section, and
//! the entries the rule asks of the two files, counted from their decoded types, both hold it to
//! the section: a branch without a case, or an entry the rule asks without one, fails.

use hbs_catalog::{DeviceType, SafeDecl, SafeState, decode_type};
use hbs_schema::{Layer, Name, Severity, UnitTable};

use crate::support::{covered, tree_of};

/// A type with a fixed safe state: `dim`, confirmed by `glow`.
const FIXED: &str = r#"type = "acme.lamp@1"
per_channel = false
safe = { verb = "dim", confirm = "glow == off" }

[verb.dim]
effect = "de_energize"
[verb.light]
effect = "energize"

[reading.glow]
class = "level"
values = ["on", "off"]
origin = "measured"
poll_period = "100 ms"

[twin]
state = { glow = "off" }
[twin.verb.dim]
set = { glow = "off" }
[twin.reading.glow]
value = "glow"
"#;

/// A type whose safe positions the profile chooses: `shut` sends `close` and confirms with
/// `door`, `cut` sends `drop` and confirms with `power`, `keep` sends nothing. `lift` names two
/// readings in `requires_fresh`, `tune` one in `confirmed_by`, and the group verb `boost` one in
/// `confirmed_by` and one in `requires_fresh`. Each reading is named by one branch only.
const POSITIONS: &str = r#"type = "acme.gate@1"
per_channel = false

[safe]
[safe.position.shut]
verb = "close"
confirm = "door == shut"
[safe.position.cut]
verb = "drop"
confirm = "power == off"
[safe.position.keep]

[verb.close]
effect = "de_energize"
[verb.drop]
effect = "de_energize"
[verb.lift]
effect = "energize"
requires_fresh = ["temp", "load"]
[verb.tune]
effect = "setpoint"
confirmed_by = "height"

[reading.door]
class = "level"
values = ["open", "shut"]
origin = "measured"
poll_period = "100 ms"
[reading.power]
class = "level"
values = ["on", "off"]
origin = "measured"
poll_period = "100 ms"
[reading.temp]
class = "level"
values = ["low", "high"]
origin = "measured"
poll_period = "100 ms"
[reading.load]
class = "level"
values = ["low", "high"]
origin = "measured"
poll_period = "100 ms"
[reading.height]
class = "level"
values = ["low", "high"]
origin = "measured"
poll_period = "100 ms"

[group.extra]
[group.extra.verb.boost]
effect = "stimulate"
requires_fresh = ["flow"]
confirmed_by = "speed"
[group.extra.reading.speed]
class = "level"
values = ["low", "high"]
origin = "measured"
poll_period = "100 ms"
[group.extra.reading.flow]
class = "level"
values = ["low", "high"]
origin = "measured"
poll_period = "100 ms"

[twin]
state = { door = "shut", power = "off", temp = "low", load = "low", height = "low", speed = "low", flow = "low" }
groups = ["extra"]
[twin.verb.close]
set = { door = "shut" }
[twin.verb.drop]
set = { power = "off" }
[twin.reading.door]
value = "door"
[twin.reading.power]
value = "power"
[twin.reading.temp]
value = "temp"
[twin.reading.load]
value = "load"
[twin.reading.height]
value = "height"
[twin.reading.speed]
value = "speed"
[twin.reading.flow]
value = "flow"
"#;

/// The branches of 16.9, written from the section.
const BRANCHES: [&str; 6] = [
    "the safe verb of a fixed safe state",
    "the reading a fixed safe state confirms with",
    "the safe verb of a safe position",
    "the reading a safe position confirms with",
    "a reading a verb names in requires_fresh",
    "a reading a verb names in confirmed_by",
];

/// One case: its branch, its file and the twin entry it takes out.
struct Case {
    branch: &'static str,
    file: &'static str,
    entry: &'static str,
}

/// The cases, by hand: every entry 16.9 asks of the two files, once.
const CASES: [Case; 11] = [
    Case {
        branch: BRANCHES[0],
        file: FIXED,
        entry: "[twin.verb.dim]",
    },
    Case {
        branch: BRANCHES[1],
        file: FIXED,
        entry: "[twin.reading.glow]",
    },
    Case {
        branch: BRANCHES[2],
        file: POSITIONS,
        entry: "[twin.verb.close]",
    },
    Case {
        branch: BRANCHES[2],
        file: POSITIONS,
        entry: "[twin.verb.drop]",
    },
    Case {
        branch: BRANCHES[3],
        file: POSITIONS,
        entry: "[twin.reading.door]",
    },
    Case {
        branch: BRANCHES[3],
        file: POSITIONS,
        entry: "[twin.reading.power]",
    },
    Case {
        branch: BRANCHES[4],
        file: POSITIONS,
        entry: "[twin.reading.temp]",
    },
    // The second name of the list.
    Case {
        branch: BRANCHES[4],
        file: POSITIONS,
        entry: "[twin.reading.load]",
    },
    Case {
        branch: BRANCHES[5],
        file: POSITIONS,
        entry: "[twin.reading.height]",
    },
    // A verb of a group.
    Case {
        branch: BRANCHES[5],
        file: POSITIONS,
        entry: "[twin.reading.speed]",
    },
    Case {
        branch: BRANCHES[4],
        file: POSITIONS,
        entry: "[twin.reading.flow]",
    },
];

/// `text` without the table `entry`: its header line and the lines under it, up to the next
/// header or the end. The header stands in the text once.
fn without(text: &str, entry: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let at: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| **line == entry)
        .map(|(index, _)| index)
        .collect();
    let [start] = at.as_slice() else {
        panic!("`{entry}` is not a header of the file once");
    };
    let end = lines[start + 1..]
        .iter()
        .position(|line| line.starts_with('['))
        .map_or(lines.len(), |offset| start + 1 + offset);
    let mut kept: Vec<&str> = lines[..*start].to_vec();
    kept.extend_from_slice(&lines[end..]);
    let mut out = kept.join("\n");
    out.push('\n');
    out
}

fn decoded(text: &str) -> DeviceType {
    let decoded = decode_type(&tree_of("case", text), &UnitTable::product());
    match decoded.value {
        Some(value) if decoded.diagnostics.is_empty() => value,
        _ => panic!("does not decode: {:?}\n{text}", decoded.diagnostics),
    }
}

/// The safe states a role of the type can reach: the fixed one, or every position's that sends
/// something.
fn safe_states(kind: &DeviceType) -> Vec<&SafeState> {
    match &kind.safe {
        SafeDecl::Fixed(state) => vec![state],
        SafeDecl::ByRole { positions, .. } => positions
            .iter()
            .filter_map(|position| position.reach.as_ref())
            .collect(),
        SafeDecl::None => Vec::new(),
    }
}

/// The bare name a safe state confirms with.
fn confirmed_reading(state: &SafeState) -> &Name {
    match &state.confirm.left {
        hbs_script::Operand::Bare(name) => &name.value,
        other => panic!("a confirm reads {other:?}"),
    }
}

/// The twin entries 16.9 asks of a type, counted from its decoded value: one per safe verb, per
/// reading a safe state confirms with, and per reading any verb (of the root or of a group)
/// names in `requires_fresh` or `confirmed_by`, each once, in that order.
fn asked(kind: &DeviceType) -> Vec<String> {
    let mut entries: Vec<String> = Vec::new();
    let mut push = |entry: String| {
        if !entries.contains(&entry) {
            entries.push(entry);
        }
    };
    for state in safe_states(kind) {
        push(format!("[twin.verb.{}]", state.verb.as_str()));
        push(format!(
            "[twin.reading.{}]",
            confirmed_reading(state).as_str()
        ));
    }
    for verb in &kind.verbs {
        for reading in verb.requires_fresh.iter().chain(&verb.confirmed_by) {
            push(format!("[twin.reading.{}]", reading.as_str()));
        }
    }
    entries
}

/// The case list holds every branch of 16.9, and for each file exactly the twin entries the rule
/// asks of it (the decoded type counts them: two positions that send, two readings in one
/// `requires_fresh`, a group verb). Catches: a branch or an entry the list leaves out, a case
/// that takes out an entry the rule does not ask.
#[test]
fn the_cases_hold_every_branch_and_every_entry_the_rule_asks() {
    for branch in BRANCHES {
        assert!(
            CASES.iter().any(|case| case.branch == branch),
            "no case of the branch `{branch}`"
        );
    }
    for (file, name) in [(FIXED, "lamp"), (POSITIONS, "gate")] {
        let kind = decoded(file);
        let mut expected = asked(&kind);
        expected.sort();
        let mut listed: Vec<String> = CASES
            .iter()
            .filter(|case| case.file == file)
            .map(|case| case.entry.to_owned())
            .collect();
        listed.sort();
        assert_eq!(listed, expected, "{name}");
    }
}

/// 16.9 branch by branch: each file as written decodes without a finding; each case's file
/// without its one twin entry gives exactly one finding, `twin-incomplete`, an error of layer
/// `binding` whose range is the `twin` key, and no type. Catches: a branch the decoder does not
/// look at (a fixed safe state, a position other than the first, the second name of a
/// `requires_fresh`, `confirmed_by`, a verb of a group), a type taken without the entry, a
/// second finding, another kind, layer, severity or range.
#[test]
fn a_twin_without_one_entry_the_rule_asks_is_refused_with_one_finding() {
    for file in [FIXED, POSITIONS] {
        let decoded = decode_type(&tree_of("case", file), &UnitTable::product());
        assert_eq!(decoded.diagnostics, Vec::new(), "\n{file}");
        assert!(decoded.value.is_some());
    }
    for case in &CASES {
        let text = without(case.file, case.entry);
        let decoded = decode_type(&tree_of("case", &text), &UnitTable::product());
        let found: Vec<(&str, Severity, Layer, &str)> = decoded
            .diagnostics
            .iter()
            .map(|diagnostic| {
                (
                    diagnostic.kind.0,
                    diagnostic.severity,
                    diagnostic.layer,
                    covered(&text, diagnostic.range),
                )
            })
            .collect();
        assert_eq!(
            found,
            [("twin-incomplete", Severity::Error, Layer::Binding, "twin")],
            "{}: without {}\n{text}",
            case.branch,
            case.entry
        );
        assert!(decoded.value.is_none(), "{}: a type", case.entry);
    }
}
