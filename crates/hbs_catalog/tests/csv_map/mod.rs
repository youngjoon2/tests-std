//! The CSV map `csv-map.toml` of versions 1 to 4 (`scenario-csv.md`, ADR 0056, 0066 and 0067):
//! the decoder on the hand maps of the draft and the slot fixtures against the commands they
//! must give, and the keys and values each version takes and refuses.

use hbs_catalog::fixtures::{
    csv_draft_commands, csv_slot_commands, tree_csv_absent_expected_map, tree_csv_absent_v3_map,
    tree_csv_draft_map, tree_csv_slot_map,
};
use hbs_catalog::{CsvKind, CsvRole, CsvRoles, CsvSource, decode_csv_map};
use hbs_schema::Tree;
use hbs_schema::fixtures::{TreeBuilder, TreeItem};
use hbs_schema::language::Language;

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
                .message_in(Language::English)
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
    // A version no decoder knows (version 4 is SLOT-C's, ADR 0067).
    assert!(decode_csv_map(&one_command(5, call, items())).is_err());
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

/// One line of `[roles]`: the key as written, the line, and the value.
type RoleLine = (&'static str, &'static str, TreeItem);

/// A map of `version` with the lines `roles` (written after `[roles]`, each with its item) and
/// two actions of `example.bench@1`: `P` with `role = "param:bus"` and `F` with
/// `role = "fixed:main"`. With `roles` `None` the file has no `[roles]`.
fn with_roles(version: i128, roles: Option<&[RoleLine]>) -> Tree {
    let mut text = format!("version = {version}\n");
    if let Some(roles) = roles {
        text.push_str("[roles]\n");
        for (_, line, _) in roles {
            text.push_str(line);
            text.push('\n');
        }
    }
    let command = |alias: &str, role: &str| {
        format!(
            "[[command]]\nnames = [\"{alias}\"]\nkind = \"action\"\ntype = \"example.bench@1\"\nmember = \"set\"\nrole = \"{role}\"\nparams = {{}}\n"
        )
    };
    text.push_str(&command("P", "param:bus"));
    text.push_str(&command("F", "fixed:main"));
    let mut tree =
        TreeBuilder::new("with_roles", &text).pair("version", TreeItem::integer(version));
    if let Some(roles) = roles {
        tree = tree.header(&["roles"]);
        for (key, _, item) in roles {
            tree = tree.pair(key, item.clone());
        }
    }
    for (alias, role) in [("P", "param:bus"), ("F", "fixed:main")] {
        tree = tree
            .array_header(&["command"])
            .pair("names", names(alias))
            .pair("kind", text_item("action"))
            .pair("type", text_item("example.bench@1"))
            .pair("member", text_item("set"))
            .pair("role", text_item(role))
            .pair("params", TreeItem::inline(Vec::new()));
    }
    tree.finish()
}

fn text_item(value: &str) -> TreeItem {
    TreeItem::text(value)
}

/// Version 3 (ADR 0066) takes the root table `[roles]`: each spelling with its role name, given
/// to every `param:` command of the file and to no `fixed:` one; without `[roles]` a version 3
/// command is as version 2 gives it. Versions 1 and 2 do not take `[roles]`. The table's rules
/// each refuse with their word: no table, a value that is no role name, an empty spelling or
/// one with surrounding white space (`roles`), two spellings of one role, a spelling that is
/// the role of another entry (`roles (1:1)`). The slips these catch: `[roles]` taken by an
/// earlier version, the table given to a fixed role or lost, a spelling matched without its
/// letter case, any rule of the table not kept.
#[test]
fn version_3_takes_a_roles_table_for_its_param_roles() {
    let bus = [("\"BUS-A\"", "\"BUS-A\" = \"BUS_A\"", text_item("BUS_A"))];
    let decoded = decode_csv_map(&with_roles(3, Some(&bus))).unwrap_or_else(|d| panic!("{d:?}"));
    let name = hbs_schema::fixtures::name;
    let table = CsvRoles::new(vec![("BUS-A".to_owned(), name("BUS_A"))]);
    assert_eq!(
        decoded[0].role,
        CsvRole::Spelled(name("bus"), table.clone())
    );
    assert_eq!(decoded[1].role, CsvRole::Fixed(name("main")));
    assert_eq!(table.role("BUS-A"), Some(&name("BUS_A")));
    assert_eq!(table.role("bus-a"), None);
    assert_eq!(table.spelling("BUS_A"), Some("BUS-A"));
    // Version 4 takes every key of version 3 (ADR 0067).
    let four = decode_csv_map(&with_roles(4, Some(&bus))).unwrap_or_else(|d| panic!("{d:?}"));
    assert_eq!(four[0].role, CsvRole::Spelled(name("bus"), table.clone()));
    let plain = decode_csv_map(&with_roles(3, None)).unwrap_or_else(|d| panic!("{d:?}"));
    assert_eq!(plain[0].role, CsvRole::Parameter(name("bus")));
    for version in [1, 2] {
        assert_eq!(
            refusal(&with_roles(version, Some(&bus))),
            Some("Expected version 1, 2, 3 or 4 and known root keys".into()),
            "{version}"
        );
    }
    let cases: [(&[RoleLine], &str); 6] = [
        (
            &[("\"BUS-A\"", "\"BUS-A\" = \"1BUS\"", text_item("1BUS"))],
            "roles",
        ),
        (
            &[("\"BUS-A\"", "\"BUS-A\" = 1", TreeItem::integer(1))],
            "roles",
        ),
        (&[("\"\"", "\"\" = \"BUS_A\"", text_item("BUS_A"))], "roles"),
        (
            &[("\" BUS-A\"", "\" BUS-A\" = \"BUS_A\"", text_item("BUS_A"))],
            "roles",
        ),
        (
            &[
                ("\"BUS-A\"", "\"BUS-A\" = \"BUS_A\"", text_item("BUS_A")),
                ("\"BUS.A\"", "\"BUS.A\" = \"BUS_A\"", text_item("BUS_A")),
            ],
            "roles (1:1)",
        ),
        (
            &[
                ("\"BUS-A\"", "\"BUS-A\" = \"BUS_A\"", text_item("BUS_A")),
                ("BUS_A", "BUS_A = \"BUS_B\"", text_item("BUS_B")),
            ],
            "roles (1:1)",
        ),
    ];
    for (case, (roles, word)) in cases.into_iter().enumerate() {
        let decoded = decode_csv_map(&with_roles(3, Some(roles)));
        let Err(diagnostic) = decoded else {
            panic!("case {case} read")
        };
        assert_eq!(
            diagnostic.message_in(Language::English),
            format!("Invalid [roles] · {word}"),
            "case {case}"
        );
    }
    // `roles` that is no table.
    let text = "version = 3\nroles = \"BUS_A\"\n";
    let tree = TreeBuilder::new("roles_text", text)
        .pair("version", TreeItem::integer(3))
        .pair("roles", text_item("BUS_A"))
        .finish();
    assert_eq!(
        decode_csv_map(&tree).map_err(|d| d.message_in(Language::English).to_owned()),
        Err("Invalid [roles] · roles".to_owned())
    );
}

/// Version 4 (SLOT-C, ADR 0067; `scenario-csv.md` 「대응표 판 4」): the hand map
/// `slot-map.toml` decodes to its hand commands, its `ExpectNotRxCan` an absence
/// (`CsvKind::Absent`) with the filter `id` and the role key alone. The two hand maps the decoder
/// refuses say their cause on the entry: an absence that maps `expected` (`absent / expected`,
/// assumption A7) and an absence in version 3 (`kind / observe`); so do the ends of a range of an
/// absence, and an absence in versions 1 and 2. The slips these catch: version 4 or `absent` not
/// read, `absent` read as an event, an absence with a value taken, `absent` taken by an earlier
/// version.
#[test]
fn version_4_takes_an_absence_with_its_filters_only() {
    let decoded = decode_csv_map(&tree_csv_slot_map()).unwrap_or_else(|d| panic!("{d:?}"));
    assert_eq!(decoded, csv_slot_commands());
    let absent = decoded
        .iter()
        .find(|c| c.names == ["ExpectNotRxCan"])
        .unwrap_or_else(|| panic!("no ExpectNotRxCan"));
    assert_eq!(absent.kind, CsvKind::Absent);
    assert_eq!(
        absent
            .keys()
            .map(|k| (k.key, k.name.as_str()))
            .collect::<Vec<_>>(),
        [("id", "id")]
    );
    let refused =
        |tree: &Tree| decode_csv_map(tree).map_err(|d| d.message_in(Language::English).to_owned());
    assert_eq!(
        refused(&tree_csv_absent_expected_map()),
        Err("Invalid command 1 · absent / expected".to_owned())
    );
    assert_eq!(
        refused(&tree_csv_absent_v3_map()),
        Err("Invalid command 1 · kind / observe".to_owned())
    );
    let absence = |version: i128, params: Vec<(&str, TreeItem)>, line: &str| {
        let body = format!(
            "names = [\"N\"]\nkind = \"expect\"\ntype = \"can@1\"\nmember = \"frame\"\nrole = \"param:network\"\nobserve = \"absent\"\n{line}\n"
        );
        one_command(
            version,
            &body,
            vec![
                ("names", names("N")),
                ("kind", text("expect")),
                ("type", text("can@1")),
                ("member", text("frame")),
                ("role", text("param:network")),
                ("observe", text("absent")),
                ("params", TreeItem::inline(params)),
            ],
        )
    };
    let ids = || vec![("id", text("id"))];
    assert_eq!(
        refusal(&absence(4, ids(), "params = { id = \"id\" }")),
        None
    );
    for version in [1, 2, 3] {
        assert_eq!(
            refusal(&absence(version, ids(), "params = { id = \"id\" }")),
            Some("kind / observe".into()),
            "{version}"
        );
    }
    assert_eq!(
        refusal(&absence(
            4,
            vec![("lo", text("expected_min")), ("hi", text("expected_max"))],
            "params = { lo = \"expected_min\", hi = \"expected_max\" }"
        )),
        Some("absent / expected".into())
    );
    // The root's words name the four versions.
    let five = TreeBuilder::new("version_5", "version = 5\n")
        .pair("version", TreeItem::integer(5))
        .finish();
    assert_eq!(
        refused(&five),
        Err("Expected version 1, 2, 3 or 4 and known root keys".to_owned())
    );
}
