//! Package P3-N1 (contract change P3-C1, ADR 0061 and ADR 0062; `hbs_catalog.md`, "P3-C1"): the
//! stage-3 declarations of a type file. Every hand case of `fixtures/s15/session/pack/decl.cases`
//! gives its findings (kind, layer, the place its key path names), the accepted file decodes to
//! the hand type and declarations of `hbs_catalog::fixtures`, a session is a member command, and
//! the words and bounds are the contract's.

use hbs_catalog::fixtures::{TEXT_RIG_BUS, rig_bus_resources, rig_bus_v1};
use hbs_catalog::session::{
    Ends, MAX_ARTIFACT_BYTES, MAX_LIVE_SESSIONS, MAX_TABLE_ROWS, Resides, ResourceDecls, STATE,
    SessionState, decode_resources, state_field,
};
use hbs_catalog::{CommandKind, Effects, decode_type, member_commands};
use hbs_schema::fixtures::name;
use hbs_schema::{EffectClass, TreeKind, TreeTable, TreeValue, UnitTable, ValueType};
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
    assert_eq!(cases.len(), 47);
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
