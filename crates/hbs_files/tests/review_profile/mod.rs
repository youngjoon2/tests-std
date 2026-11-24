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
