use hbs_bench::profile_edit;
use hbs_files::parse_toml;

#[test]
fn profile_edits_check_both_paths_even_for_renames_and_mixed_selections() {
    let before = br#"schema = 1
name = "example"
features = ["old"]
[var]
speed = 1
[limit.rail]
max = "12 V"
"#;
    let old = parse_toml(before).unwrap();
    for (from, to, paths, permitted) in [
        (
            "[\"old\"]",
            "[\n\"new\",\n\"second\",\n]",
            vec!["features"],
            true,
        ),
        ("speed = 1", "speed = 2", vec!["var.speed"], true),
        ("speed = 1", "speed = 2 # max = 5", vec!["var.speed"], true),
        ("speed = 1", "speed = 1 # max = 5", vec![], true),
        (
            "speed = 1",
            "new_name = 1",
            vec!["var.new_name", "var.speed"],
            true,
        ),
        (
            "[var]",
            "[role]",
            vec!["role", "role.speed", "var", "var.speed"],
            false,
        ),
        ("max = \"12 V\"", "", vec!["limit.rail.max"], false),
        ("\"12 V\"", "\"13 V\"", vec!["limit.rail.max"], false),
        (
            "[var]\nspeed = 1",
            "safe_order = [\"supply\"]\n[var]\nspeed = 3",
            vec!["safe_order", "var.speed"],
            false,
        ),
    ] {
        let after = std::str::from_utf8(before).unwrap().replace(from, to);
        let tree = parse_toml(after.as_bytes()).unwrap();
        let actual = profile_edit((&old, before), (&tree, after.as_bytes())).unwrap();
        assert_eq!(
            actual
                .iter()
                .map(|change| change.path.join("."))
                .collect::<Vec<_>>(),
            paths,
            "{from} -> {to}"
        );
        assert_eq!(
            actual.iter().all(|change| change.permitted),
            permitted,
            "{from} -> {to}"
        );
    }
}

#[test]
fn every_hand_profile_case_exercises_its_named_edit() {
    let cases = include_str!("../../../../fixtures/s6/review/profile.cases");
    let examples = [
        (
            "features",
            "replace element of array",
            "features=[\"a\"]",
            "features=[\"b\"]",
        ),
        (
            "var.speed",
            "add, delete, rename within var",
            "[var]\nspeed=1",
            "[var]\nchanged=2",
        ),
        ("#", "edit descriptive comment only", "# old", "# new"),
        (
            "var.speed -> role.speed",
            "rename across tables",
            "[var]\nspeed=1",
            "[role]\nspeed=1",
        ),
        (
            "limit.voltage.max",
            "increase, decrease, delete",
            "[limit.voltage]\nmax=2",
            "[limit.voltage]\nmax=3",
        ),
        (
            "role.supply.type",
            "rename",
            "[role.supply]\ntype=\"a\"",
            "[role.other]\ntype=\"a\"",
        ),
        (
            "features + safe_order",
            "mixed selection",
            "features=[]\nsafe_order=[]",
            "features=[\"a\"]\nsafe_order=[\"b\"]",
        ),
        (
            "image.app",
            "delete",
            "[image]\napp=\"example.bin\"",
            "[image]",
        ),
        ("allow_unguarded", "add", "", "allow_unguarded=[]"),
        (
            "pause_limit",
            "edit",
            "pause_limit=\"1 s\"",
            "pause_limit=\"2 s\"",
        ),
        (
            "var.speed",
            "invalid TOML",
            "[var]\nspeed=1",
            "[var]\nspeed=[",
        ),
    ];
    let mut lines = cases.lines();
    assert_eq!(lines.next(), Some("hbs-profile-review 1"));
    for (name, operation, before, after) in examples {
        let line = lines.next().unwrap();
        let cells: Vec<_> = line.split('|').collect();
        assert_eq!(&cells[1..], [name, operation]);
        let granted = parse_toml(after.as_bytes())
            .ok()
            .and_then(|new| {
                profile_edit(
                    (&parse_toml(before.as_bytes()).unwrap(), before.as_bytes()),
                    (&new, after.as_bytes()),
                )
                .ok()
            })
            .is_some_and(|changes| changes.iter().all(|c| c.permitted));
        assert_eq!(cells[0], if granted { "allow" } else { "reject" }, "{line}");
    }
    assert!(lines.next().is_none());
}
