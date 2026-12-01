//! The CSV map `csv-map.toml` of versions 1 and 2 (`scenario-csv.md`, ADR 0056): the decoder
//! on the hand map of the draft fixtures against the commands it must give, and the keys and
//! values each version takes and refuses.

use hbs_catalog::fixtures::{csv_draft_commands, tree_csv_draft_map};
use hbs_catalog::{CsvKind, CsvSource, decode_csv_map};
use hbs_schema::Tree;
use hbs_schema::fixtures::{TreeBuilder, TreeItem};

/// The version 2 hand map decodes to the hand commands: the call with its command id, the words
/// and units of the keys, the constants after the keys, the ends of a range, and each table's
/// range. The slips this catches: a version 2 key dropped or read into another key, a call
/// without its major, constants mixed into the keys' order, a command's range off its table.
#[test]
fn the_version_2_hand_map_decodes_to_its_hand_commands() {
    let decoded = decode_csv_map(&tree_csv_draft_map()).unwrap_or_else(|d| panic!("{d:?}"));
    assert_eq!(decoded, csv_draft_commands());
    let call = decoded
        .iter()
        .find(|c| c.names == ["Cycle"])
        .unwrap_or_else(|| panic!("no Cycle"));
    let CsvKind::Call(id) = &call.kind else {
        panic!("{call:?}")
    };
    assert_eq!(id.as_text(), "example.cycle@1");
    let pulse = decoded
        .iter()
        .find(|c| c.names == ["PulseLong"])
        .unwrap_or_else(|| panic!("no PulseLong"));
    assert_eq!(
        pulse.constants().collect::<Vec<_>>(),
        [(&hbs_schema::fixtures::name("width"), "100ms")]
    );
    assert!(pulse.keys().next().is_none());
}

/// The text of a map of `version` with one command of the lines `body`, and its tree, each
/// value declared by `items` in the order written.
fn one_command<K: AsRef<str>>(version: i128, body: &str, items: Vec<(K, TreeItem)>) -> Tree {
    let text = format!("version = {version}\n[[command]]\n{body}");
    let mut tree = TreeBuilder::new("one_command", &text)
        .pair("version", TreeItem::integer(version))
        .array_header(&["command"]);
    for (key, item) in items {
        tree = tree.pair(key.as_ref(), item);
    }
    tree.finish()
}

/// The reason word of the one refusal of a map (the text after `· `), or `None` when it reads.
fn refusal(tree: &Tree) -> Option<String> {
    match decode_csv_map(tree) {
        Ok(_) => None,
        Err(diagnostic) => Some(
            diagnostic
                .message
                .rsplit(" · ")
                .next()
                .unwrap_or_default()
                .to_owned(),
        ),
    }
}

fn text(value: &str) -> TreeItem {
    TreeItem::text(value)
}

fn names(alias: &str) -> TreeItem {
    TreeItem::array(vec![text(alias)])
}

/// The lines and items of an action of `example.bench@1` with `extra` after its keys.
fn action(extra: &[(&str, &str, TreeItem)]) -> (String, Vec<(String, TreeItem)>) {
    let mut body = String::from(
        "names = [\"A\"]\nkind = \"action\"\ntype = \"example.bench@1\"\nmember = \"set\"\nrole = \"fixed:main\"\n",
    );
    let mut items: Vec<(String, TreeItem)> = [
        ("names", names("A")),
        ("kind", text("action")),
        ("type", text("example.bench@1")),
        ("member", text("set")),
        ("role", text("fixed:main")),
    ]
    .map(|(key, item)| (key.to_owned(), item))
    .to_vec();
    for (key, line, item) in extra {
        body.push_str(line);
        body.push('\n');
        items.push(((*key).to_owned(), item.clone()));
    }
    (body, items)
}

/// Version 1 is read as it was: the keys of version 2 are no keys of it, and the member of a call (`name@major`) is no member of it.
/// The slip this catches: a version 1 map that takes `const`, `words`, `unit` or a call.
#[test]
fn version_1_takes_none_of_the_keys_of_version_2() {
    let params = (
        "params",
        "params = { level = \"level\" }",
        TreeItem::inline(vec![("level", text("level"))]),
    );
    for (key, line, item) in [
        (
            "const",
            "const = { mode = \"fast\" }",
            TreeItem::inline(vec![("mode", text("fast"))]),
        ),
        (
            "unit",
            "unit = { level = \"V\" }",
            TreeItem::inline(vec![("level", text("V"))]),
        ),
        (
            "words",
            "words = { level = { ONE = \"one\" } }",
            TreeItem::inline(vec![(
                "level",
                TreeItem::inline(vec![("ONE", text("one"))]),
            )]),
        ),
    ] {
        let (body, items) = action(&[params.clone(), (key, line, item.clone())]);
        assert_eq!(
            refusal(&one_command(1, &body, items.clone())),
            Some("[[command]]".into()),
            "{key}"
        );
        assert_eq!(refusal(&one_command(2, &body, items)), None, "{key}");
    }
    let call = "names = [\"C\"]\nkind = \"call\"\nmember = \"example.cycle@1\"\nrole = \"none\"\nparams = {}\n";
    let items = || {
        vec![
            ("names", names("C")),
            ("kind", text("call")),
            ("member", text("example.cycle@1")),
            ("role", text("none")),
            ("params", TreeItem::inline(Vec::new())),
        ]
    };
    assert_eq!(
        refusal(&one_command(1, call, items())),
        Some("member".into())
    );
    assert_eq!(refusal(&one_command(2, call, items())), None);
    assert!(decode_csv_map(&one_command(3, call, items())).is_err());
}

/// The rules of version 2 one by one: a call names `name@major`, has no type and no role; a
/// unit and words are of a key of `params`, not both on one key; words are `.hbt` names; a
/// constant is no key's argument and no name of a wait or an expectation; a range has both
/// ends and no `expected`. The slips these catch: any of these taken.
#[test]
fn version_2_refuses_what_its_rules_do_not_take() {
    let call = |member: &str, role: &str, typed: bool| {
        let mut body = format!("names = [\"C\"]\nkind = \"call\"\nmember = \"{member}\"\n");
        let mut items = vec![
            ("names", names("C")),
            ("kind", text("call")),
            ("member", text(member)),
        ];
        if typed {
            body.push_str("type = \"example.bench@1\"\n");
            items.push(("type", text("example.bench@1")));
        }
        body.push_str(&format!("role = \"{role}\"\nparams = {{}}\n"));
        items.push(("role", text(role)));
        items.push(("params", TreeItem::inline(Vec::new())));
        refusal(&one_command(2, &body, items))
    };
    assert_eq!(call("example.cycle@1", "none", false), None);
    assert_eq!(
        call("example.cycle", "none", false),
        Some("call / member".into())
    );
    assert_eq!(
        call("example.cycle@01", "none", false),
        Some("call / member".into())
    );
    assert_eq!(
        call("example.cycle@1", "fixed:main", false),
        Some("call / role".into())
    );
    assert_eq!(
        call("example.cycle@1", "none", true),
        Some("call / role".into())
    );
    let params = (
        "params",
        "params = { level = \"level\" }",
        TreeItem::inline(vec![("level", text("level"))]),
    );
    let case = |extra: Vec<(&str, &str, TreeItem)>| {
        let mut all = vec![params.clone()];
        all.extend(extra);
        let (body, items) = action(&all);
        refusal(&one_command(2, &body, items))
    };
    assert_eq!(
        case(vec![(
            "unit",
            "unit = { other = \"V\" }",
            TreeItem::inline(vec![("other", text("V"))])
        )]),
        Some("unit / params".into())
    );
    assert_eq!(
        case(vec![(
            "words",
            "words = { level = { ONE = \"1one\" } }",
            TreeItem::inline(vec![(
                "level",
                TreeItem::inline(vec![("ONE", text("1one"))])
            )])
        )]),
        Some("words".into())
    );
    assert_eq!(
        case(vec![
            (
                "unit",
                "unit = { level = \"V\" }",
                TreeItem::inline(vec![("level", text("V"))])
            ),
            (
                "words",
                "words = { level = { ONE = \"one\" } }",
                TreeItem::inline(vec![(
                    "level",
                    TreeItem::inline(vec![("ONE", text("one"))])
                )])
            ),
        ]),
        Some("words / params".into())
    );
    for constant in ["level", "expected", "duration_ms"] {
        let line = format!("const = {{ {constant} = \"1\" }}");
        assert_eq!(
            case(vec![(
                "const",
                line.as_str(),
                TreeItem::inline(vec![(constant, text("1"))])
            )]),
            Some("const / params".into()),
            "{constant}"
        );
    }
    let expect = |params: Vec<(&str, &str)>| {
        let written: Vec<String> = params
            .iter()
            .map(|(k, v)| format!("{k} = \"{v}\""))
            .collect();
        let body = format!(
            "names = [\"E\"]\nkind = \"expect\"\nobserve = \"event\"\ntype = \"example.bench@1\"\nmember = \"edge\"\nrole = \"fixed:main\"\nparams = {{ {} }}\n",
            written.join(", ")
        );
        let items = vec![
            ("names", names("E")),
            ("kind", text("expect")),
            ("observe", text("event")),
            ("type", text("example.bench@1")),
            ("member", text("edge")),
            ("role", text("fixed:main")),
            (
                "params",
                TreeItem::inline(params.iter().map(|(k, v)| (*k, text(v))).collect()),
            ),
        ];
        refusal(&one_command(2, &body, items))
    };
    assert_eq!(
        expect(vec![("lo", "expected_min"), ("hi", "expected_max")]),
        None
    );
    assert_eq!(
        expect(vec![("lo", "expected_min")]),
        Some("expected / range".into())
    );
    assert_eq!(
        expect(vec![
            ("lo", "expected_min"),
            ("hi", "expected_max"),
            ("v", "expected")
        ]),
        Some("expected / range".into())
    );
}

/// A version 2 key of `params` without a unit or words is a key as version 1 gives it.
#[test]
fn a_plain_key_of_version_2_has_no_unit_and_no_words() {
    let decoded = decode_csv_map(&tree_csv_draft_map()).unwrap_or_else(|d| panic!("{d:?}"));
    let mode = decoded
        .iter()
        .find(|c| c.names == ["Mode"])
        .unwrap_or_else(|| panic!("no Mode"));
    let level = mode.key("level").unwrap_or_else(|| panic!("no level"));
    assert_eq!((level.unit, level.words.len()), (None, 0));
    assert!(matches!(&mode.params[1].1.source, CsvSource::Cell { words, .. } if words.len() == 2));
    // The tuple of version 1 stays: the key and the target's name.
    assert_eq!(
        mode.params
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect::<Vec<_>>(),
        [("level", "level"), ("speed", "mode")]
    );
}
