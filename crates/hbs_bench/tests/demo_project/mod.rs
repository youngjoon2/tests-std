//! The files of the demo project this crate decodes (contract 30, `docs/interfaces/demo-pack.md`)
//! and their fixtures: the bytes of the four files, every hand-written range against the
//! embedded text, the manifest against the path and id rules of `hbs_bench.md` 24, the project
//! file against the manifest, the profile's limits, and the facts the scenarios `demo_fan` and
//! `demo_fan_limit` rely on. That the digests are the SHA-256 of the bytes is `hbs_files`'
//! test; the digest file `demo.txt` is `hbs_catalog`'s fixture.

use hbs_bench::fixtures::{
    TEXT_DUT_RIG_A, TEXT_MANIFEST_DEMO, TEXT_PROJECT_DEMO, TEXT_SIM_RIG_A, dut_rig_a,
    manifest_demo, project_demo, sim_rig_a,
};
use hbs_bench::{CommandEntry, DutValue, LimitLookup, RuleEffect};
use hbs_schema::fixtures::{name, volts};
use hbs_schema::{Dimension, Nanos, Spanned};
use hbs_script::fixtures::{TEXT_DEMO_FAN, TEXT_DEMO_FAN_LIMIT};
use hbs_script::{ConditionTest, ValueExpr};
use hbs_text::ByteRange;

/// Each file: path below `fixtures/s2/demo/`, text, byte length and line count (counted with
/// `wc -lc` after the files were written).
const FILES: [(&str, &str, usize, usize); 4] = [
    ("hbstudio.toml", TEXT_PROJECT_DEMO, 58, 7),
    (
        ".hbstudio/packs/demo/pack.toml",
        TEXT_MANIFEST_DEMO,
        227,
        12,
    ),
    ("duts/rig_a.dut.toml", TEXT_DUT_RIG_A, 311, 22),
    ("duts/rig_a.sim.toml", TEXT_SIM_RIG_A, 172, 6),
];

fn text_at(text: &str, range: ByteRange) -> &str {
    text.get(range.start..range.end)
        .unwrap_or_else(|| panic!("{range:?} is no range of the text"))
}

/// The value of a range is the double-quoted text it holds.
fn quoted_at(text: &str, written: &Spanned<String>) {
    assert_eq!(
        text_at(text, written.range),
        format!("\"{}\"", written.value)
    );
}

#[test]
fn every_file_is_ascii_lf_text_without_comment_with_one_final_line_feed() {
    for (path, text, length, count) in FILES {
        assert!(text.is_ascii(), "{path}");
        assert!(!text.contains('\r') && !text.contains('\t'), "{path}");
        assert!(!text.contains('#'), "{path}: a comment");
        assert!(text.ends_with('\n') && !text.ends_with("\n\n"), "{path}");
        assert_eq!(text.len(), length, "{path}");
        assert_eq!(text.lines().count(), count, "{path}");
        assert!(text.lines().all(|line| !line.ends_with(' ')), "{path}");
    }
    // The version field: `schema = 1` where the schema has it (the manifest has none,
    // `hbs_bench.md` 24).
    for text in [TEXT_PROJECT_DEMO, TEXT_DUT_RIG_A, TEXT_SIM_RIG_A] {
        assert!(text.starts_with("schema = 1\n"));
    }
    assert!(TEXT_MANIFEST_DEMO.starts_with("id = \"demo\"\n"));
}

/// Every range of the project file, the manifest, the profile and the model holds its value.
#[test]
fn every_range_holds_its_value() {
    let project = project_demo();
    assert_eq!(
        text_at(TEXT_PROJECT_DEMO, project.packs[0].version.range),
        "\"=0.1.0\""
    );
    let manifest = manifest_demo();
    for written in manifest.files.iter().chain(&manifest.types) {
        quoted_at(TEXT_MANIFEST_DEMO, written);
    }
    let [CommandEntry::Group { id, file }] = manifest.commands.as_slice() else {
        panic!("the pack has one group command");
    };
    quoted_at(TEXT_MANIFEST_DEMO, id);
    quoted_at(TEXT_MANIFEST_DEMO, file);
    assert!(TEXT_MANIFEST_DEMO[..id.range.start].ends_with("id = "));
    assert!(TEXT_MANIFEST_DEMO[..file.range.start].ends_with("file = "));
    let profile = dut_rig_a();
    quoted_at(TEXT_DUT_RIG_A, profile.sim.as_ref().unwrap());
    let model = sim_rig_a();
    let [RuleEffect::Emit { fields, .. }] = model.rules[0].effects.as_slice() else {
        panic!("the rule emits one event");
    };
    for (_, written) in fields {
        quoted_at(TEXT_SIM_RIG_A, written);
    }
}

/// `hbs_bench.md` 24: every path of the manifest is listed in `files` (with `pack.toml`), uses
/// `/` and no `..`; every id the pack declares starts with the pack id; no driver, so no code
/// (`has_program_driver` false, plan OD-4 (b)). The project file pins exactly the manifest's version and
/// the type of the listed type file.
#[test]
fn the_manifest_keeps_the_path_and_id_rules_and_the_project_pins_it() {
    let manifest = manifest_demo();
    let listed: Vec<&str> = manifest.files.iter().map(|f| f.value.as_str()).collect();
    assert_eq!(
        listed,
        ["pack.toml", "types/fan.type.toml", "commands/fan.hbt"]
    );
    for path in &listed {
        assert!(!path.contains('\\') && !path.contains("..") && !path.starts_with('/'));
    }
    for written in &manifest.types {
        assert!(listed.contains(&written.value.as_str()));
    }
    for entry in &manifest.commands {
        let CommandEntry::Group { id, file } = entry else {
            panic!("the pack declares no code command");
        };
        assert!(listed.contains(&file.value.as_str()));
        assert!(id.value.starts_with("demo."));
    }
    assert!(manifest.drivers.is_empty());
    let project = project_demo();
    assert_eq!(project.packs[0].id.as_str(), "demo");
    assert!(project.packs[0].version.value.matches(&manifest.version));
    assert_eq!(project.types.len(), 1);
    assert_eq!(
        (project.types[0].name.as_str(), project.types[0].major),
        ("demo.fan", 1)
    );
}

/// The pack role's limit kind is bound to the named limit, the std role's to its rail; the
/// limit is a quantity of the pack dimension (`hbs_bench.md` 3 and 16.3).
#[test]
fn the_pack_role_is_bound_to_the_named_limit_and_the_std_role_to_its_rail() {
    let profile = dut_rig_a();
    let roles: Vec<(&str, &str)> = profile
        .roles
        .iter()
        .map(|role| (role.name.as_str(), role.type_name.as_str()))
        .collect();
    assert_eq!(roles, [("cooler", "demo.fan"), ("main", "supply")]);
    assert_eq!(profile.safe_order, Some(vec![name("cooler"), name("main")]));
    let LimitLookup::Bound(speed) = profile.limit(&name("cooler"), &name("speed")) else {
        panic!("cooler's speed is bound");
    };
    assert_eq!(speed.origin, "limit.fan_speed.max");
    assert_eq!(speed.min, None);
    assert_eq!(
        speed.max.unit.dimension,
        Dimension::Pack(hbs_schema::fixtures::type_name("demo.rotation"))
    );
    assert_eq!(
        (speed.max.value.to_string(), speed.max.unit.symbol.as_str()),
        ("3000".to_owned(), "rpm")
    );
    let LimitLookup::Bound(voltage) = profile.limit(&name("main"), &name("voltage")) else {
        panic!("main's voltage is bound to vbat");
    };
    assert_eq!(voltage.max, volts(13, 0));
    assert_eq!(
        profile.limit(&name("cooler"), &name("voltage")),
        LimitLookup::Unbound
    );
    assert_eq!(
        profile.value_at(&["limit", "fan_speed", "max"]),
        DutValue::Quantity(speed.max.clone())
    );
}

/// The number of a quantity value written as `<n> rpm` or `<n>rpm`.
fn rpm(value: &ValueExpr) -> i128 {
    let ValueExpr::Quantity { number, unit } = value else {
        panic!("{value:?} is no quantity");
    };
    assert_eq!(unit.value, "rpm");
    whole(&number.to_string())
}

/// A whole number written in decimal digits.
fn whole(digits: &str) -> i128 {
    match digits.parse() {
        Ok(number) => number,
        Err(error) => panic!("`{digits}` is no whole number: {error}"),
    }
}

/// The written speed of the first `speed=<n>rpm` after `from` in `text`.
fn speed_after(text: &str, from: &str) -> i128 {
    let Some(at) = text.find(from) else {
        panic!("`{from}` is not written");
    };
    let rest = &text[at..];
    let Some(start) = rest.find("speed=").map(|at| at + "speed=".len()) else {
        panic!("no `speed=` after `{from}`");
    };
    let Some(length) = rest[start..].find("rpm") else {
        panic!("no `rpm` after `speed=` after `{from}`");
    };
    whole(&rest[start..start + length])
}

/// What the demo scenarios rely on: the model raises the alarm 200 ms after the fan runs at
/// 2800 rpm or more; the first test of `demo_fan` spins to less than that, the second to more
/// and under the profile's limit; `demo_fan_limit` asks for more than the limit.
#[test]
fn the_speeds_of_the_scenarios_lie_on_the_right_sides_of_the_rule_and_the_limit() {
    let model = sim_rig_a();
    assert_eq!(model.rules.len(), 1);
    let rule = &model.rules[0];
    assert_eq!(rule.after, Nanos(200_000_000));
    let ConditionTest::Compare { value, .. } = &rule.when[1].test else {
        panic!("the second condition compares the speed");
    };
    let threshold = rpm(&value.value);
    let RuleEffect::Emit {
        role,
        reading,
        fields,
    } = &rule.effects[0]
    else {
        panic!("the rule emits");
    };
    assert_eq!((role.as_str(), reading.as_str()), ("cooler", "alarm"));
    assert_eq!(fields[0].0, Some(name("code")));
    assert_eq!(fields[0].1.value, "7");
    let LimitLookup::Bound(limit) = dut_rig_a().limit(&name("cooler"), &name("speed")) else {
        panic!("cooler's speed is bound");
    };
    let limit: i128 = limit.max.value.to_string().parse().unwrap();
    let quiet = speed_after(TEXT_DEMO_FAN, "test Spin up");
    let alarming = speed_after(TEXT_DEMO_FAN, "test Alarm above");
    let refused = speed_after(TEXT_DEMO_FAN_LIMIT, "test ");
    assert!(quiet < threshold && threshold <= alarming && alarming < limit && limit < refused);
    assert_eq!(
        (quiet, threshold, alarming, limit, refused),
        (1200, 2800, 2900, 3000, 3500)
    );
}
