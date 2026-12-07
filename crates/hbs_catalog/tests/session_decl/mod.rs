//! Package P3-N1 (contract change P3-C1, ADR 0061 and ADR 0062; `hbs_catalog.md`, "P3-C1"): the
//! stage-3 declarations of a type file. Every hand case of `fixtures/s15/session/pack/decl.cases`
//! gives its findings (kind, layer, the place its key path names), the accepted file decodes to
//! the hand type and declarations of `hbs_catalog::fixtures`, a session is a member command, and
//! the words and bounds are the contract's. Package P3-N2K: what no world of `hbs_sim` takes is a
//! finding (the types of a filter, of an aggregate's fields and of what a twin session gives).

use hbs_catalog::fixtures::{TEXT_RIG_BUS, rig_bus_resources, rig_bus_v1};
use hbs_catalog::session::{
    Ends, MAX_ARTIFACT_BYTES, MAX_LIVE_SESSIONS, MAX_TABLE_ROWS, Resides, ResourceDecls, STATE,
    SessionState, decode_resources, state_field,
};
use hbs_catalog::{CommandKind, Effects, decode_type, member_commands};
use hbs_schema::fixtures::{decimal, name, type_id};
use hbs_schema::{EffectClass, TreeKind, TreeTable, TreeValue, UnitDecl, UnitTable, ValueType};
use hbs_text::ByteRange;

use crate::support::tree_of;

/// `fixtures/s15/session/pack/decl.cases`.
const CASES: &str = include_str!("../../../../fixtures/s15/session/pack/decl.cases");

/// One case of the hand cases: its name, its edit and its findings (kind, layer, place).
struct Case {
    name: String,
    edit: Option<(String, String)>,
    findings: Vec<(String, String, String)>,
}

fn cases() -> Vec<Case> {
    let mut lines = CASES.lines();
    assert_eq!(lines.next(), Some("hbs-session-decl 1"));
    let mut cases: Vec<Case> = Vec::new();
    let mut from: Option<String> = None;
    for line in lines.filter(|line| !line.starts_with('#')) {
        let cells: Vec<&str> = line.split('|').collect();
        let current = cases.last_mut();
        match (cells.as_slice(), current) {
            (["case", name], _) => cases.push(Case {
                name: (*name).to_owned(),
                edit: None,
                findings: Vec::new(),
            }),
            (["from", text], Some(_)) => from = Some(text.replace("\\n", "\n")),
            (["to", text], Some(case)) => {
                let Some(from) = from.take() else {
                    panic!("`to` without `from`: {line}");
                };
                case.edit = Some((from, text.replace("\\n", "\n")));
            }
            (["finding", kind, layer, at], Some(case)) => {
                case.findings
                    .push(((*kind).to_owned(), (*layer).to_owned(), (*at).to_owned()))
            }
            _ => panic!("not a line of the cases: {line}"),
        }
    }
    cases
}

/// The ranges a key path of the cases names: the key and the value of the entry it ends at, or
/// the item of an array (`[n]`). A path that ends at a table names the table's key and the table.
fn places(root: &TreeTable, path: &str) -> Vec<ByteRange> {
    let mut table = root;
    let segments: Vec<&str> = path.split('.').collect();
    for (at, segment) in segments.iter().enumerate() {
        let (key, index) = match segment.split_once('[') {
            Some((key, rest)) => {
                let number: usize = rest
                    .trim_end_matches(']')
                    .parse()
                    .unwrap_or_else(|error| panic!("{path}: {error}"));
                (key, Some(number))
            }
            None => (*segment, None),
        };
        let entry = table
            .get(key)
            .unwrap_or_else(|| panic!("{path}: no key `{key}`"));
        let value: &TreeValue = match index {
            None => &entry.value,
            Some(index) => match &entry.value.kind {
                TreeKind::Array(items) => &items[index],
                other => panic!("{path}: `{key}` holds {other:?}"),
            },
        };
        if at + 1 == segments.len() {
            return match index {
                None => vec![entry.key_range, value.range],
                Some(_) => vec![value.range],
            };
        }
        table = match &value.kind {
            TreeKind::Table(inner) => inner,
            other => panic!("{path}: `{key}` holds {other:?}"),
        };
    }
    panic!("{path}: an empty path")
}

/// Acceptance (`hbs_catalog.md`, "P3-C1"): every case of `decl.cases` gives exactly its findings,
/// in order, each of its kind and layer and on the place its key path names, and no type; the
/// accepted case gives none. Catches a rule that is not held, a finding of another kind for the
/// same fault (a `value-type` where the case says `aggregate-invalid`), a finding on another
/// place (the key where the value is meant), and a finding more (a rule held twice).
#[test]
fn every_case_gives_its_findings() {
    let cases = cases();
    assert_eq!(cases.len(), 56);
    for case in &cases {
        let text = match &case.edit {
            None => TEXT_RIG_BUS.to_owned(),
            Some((from, to)) => {
                assert_eq!(
                    TEXT_RIG_BUS.matches(from.as_str()).count(),
                    1,
                    "{}",
                    case.name
                );
                TEXT_RIG_BUS.replacen(from.as_str(), to, 1)
            }
        };
        let tree = tree_of(&case.name, &text);
        let decoded = decode_type(&tree, &UnitTable::product());
        let found: Vec<(&str, &str, ByteRange)> = decoded
            .diagnostics
            .iter()
            .map(|diagnostic| {
                (
                    diagnostic.kind.0,
                    diagnostic.layer.as_str(),
                    diagnostic.range,
                )
            })
            .collect();
        assert_eq!(
            found.len(),
            case.findings.len(),
            "{}: {:?}",
            case.name,
            found
                .iter()
                .map(|(kind, _, range)| (*kind, &text[range.start..range.end]))
                .collect::<Vec<_>>()
        );
        for ((kind, layer, range), (want_kind, want_layer, at)) in found.iter().zip(&case.findings)
        {
            assert_eq!(
                (*kind, *layer),
                (want_kind.as_str(), want_layer.as_str()),
                "{}",
                case.name
            );
            let named = places(&tree.root, at);
            assert!(
                named.contains(range),
                "{}: {kind} at `{}`, the case names {at}",
                case.name,
                &text[range.start..range.end]
            );
        }
        assert_eq!(
            decoded.value.is_none(),
            !case.findings.is_empty(),
            "{}",
            case.name
        );
    }
}

/// The accepted file decodes to the hand type, its declarations among it, and
/// `decode_resources` gives those declarations. Catches a declaration decoded otherwise than the
/// file writes it (a session's group, a table column, a twin primitive), one left out, and the
/// twin's aggregate entry taken as a reading of the twin.
#[test]
fn the_accepted_file_is_the_hand_type() {
    let tree = tree_of("accepted", TEXT_RIG_BUS);
    let decoded = decode_type(&tree, &UnitTable::product());
    assert_eq!(decoded.diagnostics, Vec::new());
    let Some(kind) = decoded.value else {
        panic!("no type");
    };
    assert_eq!(kind.resources, rig_bus_resources());
    assert_eq!(kind, rig_bus_v1());
    let resources = decode_resources(&tree, &UnitTable::product());
    assert_eq!(resources.value, Some(rig_bus_resources()));
    // The lookups of the declarations.
    let declared = rig_bus_resources();
    assert_eq!(
        declared
            .session(&name("profile"))
            .map(|session| session.resides),
        Some(Resides::Device)
    );
    assert_eq!(
        declared
            .aggregate(&name("rate"))
            .map(|aggregate| aggregate.of.clone()),
        Some(name("frame"))
    );
    assert!(declared.is_sensitive(&name("seed")));
    assert!(!declared.is_sensitive(&name("state")));
    assert_eq!(
        rig_bus_v1().session(&name("burst")).map(|s| s.ends),
        Some(Ends::ByItself)
    );
    let none = ResourceDecls::none();
    assert_eq!(none.session(&name("periodic")), None);
}

/// A session is a member command after the readings (`hbs_catalog.md`, "P3-C1", the member
/// commands): its effect, group and fields as outputs. Catches a session the catalogue and the
/// search cannot find.
#[test]
fn a_session_is_a_member_command() {
    let commands = member_commands(&rig_bus_v1());
    let ids: Vec<&str> = commands
        .iter()
        .map(|command| command.id.name.as_str())
        .collect();
    assert_eq!(
        ids[ids.len() - 3..],
        ["rig.bus.periodic", "rig.bus.burst", "rig.bus.profile"]
    );
    let Some(profile) = commands.last() else {
        panic!("no command");
    };
    assert_eq!(
        profile.kind,
        CommandKind::Member {
            type_id: rig_bus_v1().id,
            member: name("profile"),
            reading: false,
        }
    );
    assert_eq!(
        profile.effects,
        Effects::Declared(vec![EffectClass::Energize])
    );
    assert_eq!(profile.needs_groups, vec![name("replay")]);
    let outputs: Vec<&str> = profile
        .outputs
        .iter()
        .map(|output| output.name.as_str())
        .collect();
    assert_eq!(outputs, ["row"]);
}

/// The closed words of a session's state, `resides` and `ends`, and the bounds, are the
/// contract's; the state field of a handle read has those words and `unknown` is its "not
/// known" word. Catches a word spelled otherwise than the hand fixtures and the timeline, and a
/// state field that would take `unknown` as a value a condition can be true of.
#[test]
fn the_words_and_bounds_are_the_contracts() {
    let words: Vec<&str> = SessionState::ALL
        .iter()
        .map(|state| state.as_str())
        .collect();
    assert_eq!(
        words,
        ["running", "finished", "failed", "stopped", "unknown"]
    );
    for state in SessionState::ALL {
        assert_eq!(SessionState::parse(state.as_str()), Some(state));
    }
    assert_eq!(SessionState::parse("Running"), None);
    assert_eq!(
        [Resides::Adapter.as_str(), Resides::Device.as_str()],
        ["adapter", "device"]
    );
    assert_eq!(
        [Ends::UntilStop.as_str(), Ends::ByItself.as_str()],
        ["until_stop", "self"]
    );
    assert_eq!(
        (MAX_LIVE_SESSIONS, MAX_ARTIFACT_BYTES, MAX_TABLE_ROWS),
        (16, 1 << 30, 100_000)
    );
    let field = state_field();
    assert_eq!(field.name, name(STATE));
    assert_eq!(
        field.value_type,
        ValueType::Enum(words.iter().map(|word| name(word)).collect())
    );
    assert_eq!(field.not_known, vec![name("unknown")]);
    assert_eq!((field.unit, field.limit), (None, None));
}

/// The findings of the hand type file after these replacements (each `from` there exactly once):
/// the kind and the text each covers.
fn findings(edits: &[(&str, impl AsRef<str>)], units: &UnitTable) -> Vec<(&'static str, String)> {
    let mut text = TEXT_RIG_BUS.to_owned();
    for (from, to) in edits {
        assert_eq!(text.matches(from).count(), 1, "{from}");
        text = text.replacen(from, to.as_ref(), 1);
    }
    let decoded = decode_type(&tree_of("edited", &text), units);
    assert_eq!(decoded.value.is_none(), !decoded.diagnostics.is_empty());
    decoded
        .diagnostics
        .iter()
        .map(|found| {
            let covered = &text[found.range.start..found.range.end];
            (found.kind.0, covered.to_owned())
        })
        .collect()
}

/// The `emit` of the twin session `burst`, the last line of the file.
const BURST: &str = "emit = { frame = { id = \"{id}\" } }";

/// The file with a parameter `mode` of the session `burst` (an enumeration), a field `kind` of the
/// event `frame` (another one), the twin's variables `n` and `load` (integers) and its tables `ids`
/// and `names`, and this line of the twin session `burst`.
fn burst(line: &str) -> [(&'static str, String); 4] {
    let last = format!(
        "{line}\n[twin.table.ids]\nkey = \"int\"\nvalue = \"int\"\n[twin.table.names]\nkey = \"int\"\nvalue = \"text\""
    );
    [
        (
            "[group.cyclic.session.burst.param.length]",
            "[group.cyclic.session.burst.param.mode]\ntype = \"(on|off)\"\n[group.cyclic.session.burst.param.length]".to_owned(),
        ),
        (
            "[reading.frame.field.dlc]",
            "[reading.frame.field.kind]\nvalues = [\"on\", \"idle\"]\n[reading.frame.field.dlc]".to_owned(),
        ),
        (
            "state = { state = \"on\" }",
            "state = { state = \"on\", n = 1 }\ninput = { load = 2 }".to_owned(),
        ),
        (BURST, last),
    ]
}

/// Every form of a value a twin session gives is held against the type of its place, as the world
/// holds it (`hbs_sim.md` 4.6): a state variable, a field of an event. What fits has no finding;
/// what does not is `value-type` on that value alone. Catches each form not looked at (a parameter,
/// a variable, a literal, a table's value and key, both sides of a mask), a table read in `set`, and
/// a check stricter than the world's, which would refuse a pack that runs.
#[test]
fn what_a_twin_session_gives_has_the_type_of_its_place() {
    let units = UnitTable::product();
    let set = |place: &str, value: &str| format!("set = {{ {place} = {value} }}");
    let emit = |place: &str, value: &str| format!("emit = {{ frame = {{ {place} = {value} }} }}");
    let mut cases: Vec<(String, &str, bool)> = Vec::new();
    for (value, fits) in [
        ("\"{id}\"", true),
        ("\"{length}\"", false),
        ("\"{mode}\"", false),
        ("\"n\"", true),
        ("\"load\"", true),
        ("\"state\"", false),
        ("3", true),
        ("\"0x10\"", true),
        ("true", false),
        ("\"idle\"", false),
        ("\"1 V\"", false),
        ("\"ids[{id}]\"", true),
        ("\"ids[{length}]\"", false),
        ("\"names[{id}]\"", false),
        ("\"{id} & n\"", true),
        ("\"ids[n] & 0xFF\"", true),
        ("\"{length} & n\"", false),
        ("\"{id} & state\"", false),
    ] {
        cases.push((emit("dlc", value), value, fits));
    }
    for (value, fits) in [
        ("\"on\"", true),
        ("\"idle\"", true),
        // A word of a variable is held against the list when it is read.
        ("\"state\"", true),
        ("\"off\"", false),
        // The parameter's list is another one.
        ("\"{mode}\"", false),
        ("\"n\"", false),
        ("\"{id} & n\"", false),
    ] {
        cases.push((emit("kind", value), value, fits));
    }
    for (value, fits) in [
        ("\"off\"", true),
        ("\"{mode}\"", true),
        ("\"state\"", true),
        ("\"{id}\"", false),
        ("\"n\"", false),
        ("5", false),
    ] {
        cases.push((set("state", value), value, fits));
    }
    for (value, fits) in [
        ("\"{id}\"", true),
        ("\"load\"", true),
        ("\"{id} & n\"", true),
        ("\"{length}\"", false),
        ("\"ids[{id}]\"", false),
        ("\"ids[{id}] & n\"", false),
    ] {
        cases.push((set("n", value), value, fits));
    }
    for (line, value, fits) in &cases {
        let expected = match fits {
            true => Vec::new(),
            false => vec![("value-type", (*value).to_owned())],
        };
        assert_eq!(findings(&burst(line), &units), expected, "{line}");
    }
    // Each value that does not fit has its finding, in file order.
    assert_eq!(
        findings(
            &burst(
                "emit = { frame = { id = \"{mode}\", dlc = \"{length}\" } }\nset = { n = true }"
            ),
            &units
        ),
        [
            ("value-type", "\"{mode}\"".to_owned()),
            ("value-type", "\"{length}\"".to_owned()),
            ("value-type", "true".to_owned()),
        ]
    );
    // A value that is no table is the event's default field, `data`.
    let periodic = "every = \"{period}\"\nemit = { frame = { id = \"{id}\", data = \"{data}\" } }";
    for (value, expected) in [
        ("\"{data}\"", Vec::new()),
        ("\"{id}\"", vec![("value-type", "\"{id}\"".to_owned())]),
    ] {
        let line = format!("every = \"{{period}}\"\nemit = {{ frame = {value} }}");
        assert_eq!(findings(&[(periodic, &line)], &units), expected, "{value}");
    }
}

/// A declaration that has a finding is not leaned on (section 5.1, principle 3): its finding is the
/// only one. Catches a type that is not known taken for one that does not fit.
#[test]
fn a_type_that_did_not_decode_is_not_held_against() {
    let units = UnitTable::product();
    let nothing = [("value-type", "\"nothing\"".to_owned())];
    for from in [
        "[reading.frame.field.id]\ntype = \"int\"",
        "[group.stats.reading.rate.param.id]\ntype = \"int\"",
        "[group.cyclic.session.burst.param.id]\ntype = \"int\"",
        "[group.cyclic.session.periodic.field.sent]\ntype = \"int\"",
    ] {
        let to = from.replace("\"int\"", "\"nothing\"");
        assert_eq!(findings(&[(from, &to)], &units), nothing, "{from}");
    }
    assert_eq!(
        findings(
            &[
                (
                    "state = { state = \"on\" }",
                    "state = { state = \"on\", n = \"1 furlong\" }"
                ),
                (
                    BURST,
                    "set = { n = \"{id}\" }
emit = { frame = { dlc = \"n\" } }"
                )
            ],
            &units
        ),
        [("unit-unknown", "\"1 furlong\"".to_owned())]
    );
}

/// The filter of an aggregate reading has the type of the event's field, or both are enumerations
/// (their words are held against each other). Catches two dimensions taken for one type, and two
/// enumerations refused.
#[test]
fn a_filter_has_the_type_of_the_events_field() {
    let units = UnitTable::product();
    for (field, param, fits) in [
        ("values = [\"a\", \"b\"]", "(b|c)", true),
        ("values = [\"a\", \"b\"]", "text", false),
        ("unit = \"V\"", "voltage", true),
        ("unit = \"V\"", "current", false),
        ("type = \"address\"", "address", true),
        ("type = \"address\"", "int", false),
    ] {
        let field_table =
            format!("[reading.frame.field.extra]\n{field}\n[reading.frame.field.dlc]");
        let param_table = format!(
            "[group.stats.reading.rate.param.extra]\ntype = \"{param}\"\nfilter = \"extra\"\n[group.stats.reading.rate.param.window]"
        );
        let found = findings(
            &[
                ("[reading.frame.field.dlc]", &field_table),
                ("[group.stats.reading.rate.param.window]", &param_table),
            ],
            &units,
        );
        let expected = match fits {
            true => Vec::new(),
            false => vec![("aggregate-invalid", "\"extra\"".to_owned())],
        };
        assert_eq!(found, expected, "{field} by {param}");
    }
}

/// `min` and `max` take an integer or a quantity of the event, whatever the field of the reading
/// declares. Catches a type without an order taken by either primitive, and a quantity refused.
#[test]
fn min_and_max_take_an_integer_or_a_quantity() {
    let units = UnitTable::product();
    for (values, fits) in [
        ("type = \"int\"", true),
        ("unit = \"V\"", true),
        ("type = \"bool\"", false),
        ("type = \"text\"", false),
        ("type = \"bytes\"", false),
        ("type = \"address\"", false),
        ("values = [\"a\", \"b\"]", false),
    ] {
        for word in ["min", "max"] {
            let of = format!("[reading.frame.field.extra]\n{values}\n[reading.frame.field.dlc]");
            let place = format!(
                "[group.stats.reading.rate.field.extra]\n{values}\n[group.stats.reading.rate.field.max_dlc]"
            );
            let twin = format!(
                "max_gap = {{ aggregate = \"max_gap\" }}, extra = {{ aggregate = \"{word}\", field = \"extra\" }}"
            );
            let found = findings(
                &[
                    ("[reading.frame.field.dlc]", &of),
                    ("[group.stats.reading.rate.field.max_dlc]", &place),
                    ("max_gap = { aggregate = \"max_gap\" }", &twin),
                ],
                &units,
            );
            let expected = match fits {
                true => Vec::new(),
                false => vec![("value-type", format!("\"{word}\""))],
            };
            assert_eq!(found, expected, "{word} of {values}");
        }
    }
}

/// The field of `max_gap` has a unit that holds every whole number of nanoseconds exactly, the
/// product's or a pack's. Catches a list of symbols in place of the factor, and a unit that holds
/// some gaps only.
#[test]
fn the_unit_of_max_gap_holds_every_nanosecond() {
    let pack = type_id("rig.bus", 1).name;
    let declared = |symbol: &str, seconds| UnitDecl {
        symbol: symbol.to_owned(),
        dimension: "duration".to_owned(),
        factor: seconds,
    };
    let declarations = [
        declared("quarter", decimal(25, 2)),
        declared("third", decimal(3, 0)),
    ];
    let (units, problems) = UnitTable::product().with_units(&[(&pack, &declarations)]);
    assert_eq!(problems, []);
    for (unit, fits) in [
        ("ns", true),
        ("us", true),
        ("s", true),
        ("min", false),
        ("h", false),
        ("quarter", true),
        ("third", false),
    ] {
        let to = format!("[group.stats.reading.rate.field.max_gap]\nunit = \"{unit}\"");
        let found = findings(
            &[(
                "[group.stats.reading.rate.field.max_gap]\nunit = \"ms\"",
                &to,
            )],
            &units,
        );
        let expected = match fits {
            true => Vec::new(),
            false => vec![("value-type", "\"max_gap\"".to_owned())],
        };
        assert_eq!(found, expected, "{unit}");
    }
}
