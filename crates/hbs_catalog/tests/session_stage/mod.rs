//! Contract change P3-C1 (ADR 0061 and ADR 0062; `hbs_catalog.md`, "P3-C1"): the stage-3
//! declarations of a type file before package P3-N1 decodes them. The hand type file keeps the
//! form of every key the contract adds, and the decoder of this stage refuses it only for those
//! keys; the hand cases name places the edited file writes; the skeleton gives no value and the
//! words and lookups are the contract's.

use hbs_catalog::decode_type;
use hbs_catalog::session::{
    Ends, MAX_ARTIFACT_BYTES, MAX_LIVE_SESSIONS, MAX_TABLE_ROWS, Resides, ResourceDecls,
    ResourceError, STATE, SessionState, decode_resources, state_field,
};
use hbs_schema::fixtures::name;
use hbs_schema::{UnitTable, ValueType};

use crate::support::{covered, tree_of};

/// `fixtures/s15/session/pack/types/bus.type.toml`.
const BUS: &str = include_str!("../../../../fixtures/s15/session/pack/types/bus.type.toml");
/// `fixtures/s15/session/pack/decl.cases`.
const CASES: &str = include_str!("../../../../fixtures/s15/session/pack/decl.cases");

/// The words that begin each place the decoder of this stage does not take: the keys the
/// contract adds (`session`, `aggregate`, `artifacts`, `sensitive`, `max_rate`), the `filter` of an
/// aggregate reading's parameter (a level's before P3-C1), the type word `secret` and the twin's
/// aggregate fields.
const NEW_FORMS: [&str; 8] = [
    "session",
    "aggregate",
    "filter",
    "artifacts",
    "sensitive",
    "max_rate",
    "\"secret\"",
    "{ aggregate",
];

/// The decoder of this stage gives the hand file no type, each of its findings is a key or a
/// value it does not take at one of the new forms, and each new form has one. Catches a fixture
/// that is broken for another reason (a typo in an old key, a wrong unit), which would not show
/// the new forms to package P3-N1, and a decoder of this stage that already reads a new key as
/// something else.
#[test]
fn the_decoder_of_this_stage_refuses_only_the_new_forms() {
    let decoded = decode_type(&tree_of("session_stage", BUS), &UnitTable::product());
    assert!(decoded.value.is_none());
    assert!(!decoded.diagnostics.is_empty());
    for diagnostic in &decoded.diagnostics {
        let text = covered(BUS, diagnostic.range);
        assert!(
            matches!(diagnostic.kind.0, "key-unknown" | "value-type"),
            "{} at `{text}`",
            diagnostic.kind.0
        );
        assert!(
            NEW_FORMS.iter().any(|form| text.starts_with(form)),
            "{} at `{text}`",
            diagnostic.kind.0
        );
    }
    for form in NEW_FORMS {
        assert!(
            decoded
                .diagnostics
                .iter()
                .any(|diagnostic| covered(BUS, diagnostic.range).starts_with(form)),
            "no finding at `{form}`"
        );
    }
}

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

/// The kinds of the type file's findings and their layers (`hbs_catalog.md` 5.2, 16.11 and
/// "P3-C1"): the two the contract adds are binding findings.
fn layer_of(kind: &str) -> &'static str {
    match kind {
        "key-unknown" | "key-missing" | "key-conflict" | "value-type" | "dimension-mismatch" => {
            "structure"
        }
        "member-duplicate" | "member-unknown" | "param-unknown" | "field-unknown"
        | "twin-name-unknown" | "twin-incomplete" | "session-stop-unfit" | "aggregate-invalid" => {
            "binding"
        }
        other => panic!("no kind of the cases: {other}"),
    }
}

/// The cases have unique names; every edit's `from` stands in the file once; the accepted case
/// has no edit and no finding and every other has both; each finding's layer is its kind's; and
/// the last key of each place is written in the edited file. Catches a case that edits nothing
/// or two places, a layer written otherwise than the kind's, and a place the case does not
/// write (a finding package P3-N1 could never give where the case says).
#[test]
fn the_hand_cases_edit_the_file_once_and_name_written_places() {
    let cases = cases();
    assert_eq!(cases.len(), 47);
    let mut names: Vec<&str> = cases.iter().map(|case| case.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), cases.len());
    for case in &cases {
        let edited = match &case.edit {
            None => {
                assert_eq!(case.name, "accepted");
                assert!(case.findings.is_empty());
                BUS.to_owned()
            }
            Some((from, to)) => {
                assert_eq!(BUS.matches(from.as_str()).count(), 1, "{}", case.name);
                assert!(!case.findings.is_empty(), "{}", case.name);
                BUS.replacen(from.as_str(), to, 1)
            }
        };
        for (kind, layer, at) in &case.findings {
            assert_eq!(layer, layer_of(kind), "{}", case.name);
            let last = at.rsplit('.').next().unwrap_or(at);
            let key = last.split('[').next().unwrap_or(last);
            assert!(edited.contains(key), "{}: {at}", case.name);
        }
    }
}

/// The skeleton gives no value for the hand file, and a type file without any stage-3 key has
/// the empty declarations. Catches a skeleton that makes up declarations; package P3-N1
/// replaces this test with the cases of `decl.cases`.
#[test]
fn the_decoder_of_the_declarations_is_a_skeleton() {
    let tree = tree_of("session_stage", BUS);
    assert_eq!(
        decode_resources(&tree, &UnitTable::product()),
        Err(ResourceError::NotInThisStage)
    );
    let none = ResourceDecls::none();
    assert_eq!(none.session(&name("periodic")), None);
    assert_eq!(none.aggregate(&name("rate")), None);
    assert!(!none.is_sensitive(&name("seed")));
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
