//! `decode_dut_profile` on profiles written here (contract 16, sections 4 and 6): the kinds of
//! the profile decoder with their severity, layer and range, and what decodes. Each text is
//! TOML written in the test; its tree is built by hand with `TreeBuilder` over that text.

use hbs_bench::fixtures::{dut_profile, role};
use hbs_bench::{DutProfile, Rail, Role, decode_dut_profile};
use hbs_schema::fixtures::{TreeBuilder, TreeItem, amps, decimal, name, volts};
use hbs_schema::{Decoded, Layer, Severity, Spanned, Tree, TypeName, UnitTable};
use hbs_text::ByteRange;

use crate::support::{assert_findings, error, finding, nth, only, range, whole};

fn decode(tree: &Tree) -> Decoded<DutProfile> {
    decode_dut_profile(tree, &UnitTable::product(), None)
}

fn type_name(text: &str) -> TypeName {
    TypeName::new(text).unwrap_or_else(|| panic!("`{text}` is not a type name"))
}

/// `schema`, `name` and `sim` of a profile named `b`, as the start of a text.
fn head<'a>(fixture: &'a str, text: &'a str) -> TreeBuilder<'a> {
    TreeBuilder::new(fixture, text)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text("b"))
        .pair("sim", TreeItem::text("b.sim.toml"))
}

/// A rail table with the four keys, written as `key = "value"` lines.
fn rail<'a>(
    builder: TreeBuilder<'a>,
    rail: &str,
    values: [(&str, TreeItem); 4],
) -> TreeBuilder<'a> {
    values
        .into_iter()
        .fold(builder.header(&["rail", rail]), |builder, (key, item)| {
            builder.pair(key, item)
        })
}

fn vbat(builder: TreeBuilder<'_>) -> TreeBuilder<'_> {
    rail(
        builder,
        "vbat",
        [
            ("nominal", TreeItem::text("12 V")),
            ("min", TreeItem::text("6 V")),
            ("max", TreeItem::text("16 V")),
            ("max_current", TreeItem::text("3 A")),
        ],
    )
}

const VBAT: &str =
    "[rail.vbat]\nnominal = \"12 V\"\nmin = \"6 V\"\nmax = \"16 V\"\nmax_current = \"3 A\"\n";

/// Without `sim` the profile decodes, with the warning on the whole file. `rail` and `role`
/// are optional too.
#[test]
fn a_profile_without_a_model_decodes_with_the_one_warning() {
    let text = "schema = 1\nname = \"bare\"\n\n".to_owned() + VBAT;
    let tree = vbat(
        TreeBuilder::new("no_sim", &text)
            .pair("schema", TreeItem::integer(1))
            .pair("name", TreeItem::text("bare")),
    )
    .finish();
    let decoded = decode(&tree);
    assert_eq!(
        decoded.value,
        Some(dut_profile(
            name("bare"),
            vec![Rail {
                name: name("vbat"),
                nominal: volts(12, 0),
                min: volts(6, 0),
                max: volts(16, 0),
                max_current: amps(3, 0),
            }],
            Vec::new(),
        ))
    );
    assert_findings(
        &decoded.diagnostics,
        &[finding(
            "sim-model-missing",
            Severity::Warning,
            Layer::Structure,
            whole(&text),
        )],
    );

    let text = "schema = 1\nname = \"bare\"\n";
    let tree = TreeBuilder::new("names_only", text)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text("bare"))
        .finish();
    let decoded = decode(&tree);
    assert_eq!(
        decoded.value,
        Some(dut_profile(name("bare"), Vec::new(), Vec::new()))
    );
    assert_findings(
        &decoded.diagnostics,
        &[finding(
            "sim-model-missing",
            Severity::Warning,
            Layer::Structure,
            whole(text),
        )],
    );
}

/// A role keeps its type as written (a dotted type name too), its groups in the order
/// written with repeats, and no `feeds` when it has none. The rail it feeds may stand after
/// it in the file.
#[test]
fn roles_decode_with_their_type_groups_and_rail() {
    let text = "schema = 1\nname = \"b\"\nsim = \"b.sim.toml\"\n\n[role.chamber]\ntype = \"acme.chamber\"\nneeds = [\"flash\", \"symbols\", \"flash\"]\n\n[role.main]\ntype = \"supply\"\nfeeds = \"vbat\"\nneeds = []\n\n".to_owned() + VBAT;
    let tree = vbat(
        head("roles", &text)
            .header(&["role", "chamber"])
            .pair("type", TreeItem::text("acme.chamber"))
            .pair(
                "needs",
                TreeItem::array(vec![
                    TreeItem::text("flash"),
                    TreeItem::text("symbols"),
                    TreeItem::text("flash"),
                ]),
            )
            .header(&["role", "main"])
            .pair("type", TreeItem::text("supply"))
            .pair("feeds", TreeItem::text("vbat"))
            .pair("needs", TreeItem::array(Vec::new())),
    )
    .finish();
    let decoded = decode(&tree);
    assert_findings(&decoded.diagnostics, &[]);
    let Some(profile) = decoded.value else {
        panic!("no profile");
    };
    assert_eq!(
        profile.roles,
        [
            role(
                name("chamber"),
                type_name("acme.chamber"),
                vec![name("flash"), name("symbols"), name("flash")],
            ),
            Role {
                feeds: Some(name("vbat")),
                ..role(name("main"), type_name("supply"), Vec::new())
            },
        ]
    );
    assert_eq!(
        profile.sim.map(|sim| sim.range),
        Some(only(&text, "\"b.sim.toml\""))
    );
}

/// The rails keep their order and their values as written; the voltages are compared as
/// quantities, across units, and a voltage may equal its neighbour.
#[test]
fn rails_decode_in_file_order_with_the_values_as_written() {
    let text = "schema = 1\nname = \"b\"\nsim = \"b.sim.toml\"\n\n[rail.vaux]\nnominal = \"5 V\"\nmin = \"4500 mV\"\nmax = \"0.005 kV\"\nmax_current = \"1000 mA\"\n\n".to_owned() + VBAT;
    let tree = vbat(rail(
        head("rails", &text),
        "vaux",
        [
            ("nominal", TreeItem::text("5 V")),
            ("min", TreeItem::text("4500 mV")),
            ("max", TreeItem::text("0.005 kV")),
            ("max_current", TreeItem::text("1000 mA")),
        ],
    ))
    .finish();
    let decoded = decode(&tree);
    assert_findings(&decoded.diagnostics, &[]);
    let Some(profile) = decoded.value else {
        panic!("no profile");
    };
    let names: Vec<&str> = profile
        .rails
        .iter()
        .map(|rail| rail.name.as_str())
        .collect();
    assert_eq!(names, ["vaux", "vbat"]);
    let vaux = &profile.rails[0];
    assert_eq!(vaux.nominal, volts(5, 0));
    assert_eq!(vaux.min.value, decimal(4500, 0));
    assert_eq!(vaux.min.unit.symbol, "mV");
    assert_eq!(vaux.max.value, decimal(5, 3));
    assert_eq!(vaux.max.unit.symbol, "kV");
    assert_eq!(vaux.max_current.unit.symbol, "mA");
}

#[test]
fn a_key_no_schema_knows_is_key_unknown_on_the_key_at_every_level() {
    let text = "schema = 1\nname = \"b\"\nsim = \"b.sim.toml\"\ncolour = \"red\"\n\n[rail.vbat]\nnominal = \"12 V\"\nmin = \"6 V\"\nmax = \"16 V\"\nmax_current = \"3 A\"\ntypical = \"12 V\"\n\n[role.main]\ntype = \"supply\"\nmodel = \"x\"\n";
    let tree = vbat(head("key_unknown", text).pair("colour", TreeItem::text("red")))
        .pair("typical", TreeItem::text("12 V"))
        .header(&["role", "main"])
        .pair("type", TreeItem::text("supply"))
        .pair("model", TreeItem::text("x"))
        .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[
            error("key-unknown", Layer::Structure, only(text, "colour")),
            error("key-unknown", Layer::Structure, only(text, "typical")),
            error("key-unknown", Layer::Structure, only(text, "model")),
        ],
    );
}

/// A missing required key is reported on the table that lacks it: the whole file for the
/// root, the header of a rail or a role. A rail without all four values is not ordered.
#[test]
fn a_missing_required_key_is_key_missing_on_the_table_without_it() {
    let text = "sim = \"b.sim.toml\"\n\n[rail.vbat]\nnominal = \"12 V\"\nmin = \"13 V\"\nmax = \"16 V\"\n\n[role.main]\nfeeds = \"vbat\"\n";
    let tree = TreeBuilder::new("key_missing", text)
        .pair("sim", TreeItem::text("b.sim.toml"))
        .header(&["rail", "vbat"])
        .pair("nominal", TreeItem::text("12 V"))
        .pair("min", TreeItem::text("13 V"))
        .pair("max", TreeItem::text("16 V"))
        .header(&["role", "main"])
        .pair("feeds", TreeItem::text("vbat"))
        .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[
            error("key-missing", Layer::Structure, whole(text)),
            error("key-missing", Layer::Structure, whole(text)),
            error("key-missing", Layer::Structure, only(text, "[rail.vbat]")),
            error("key-missing", Layer::Structure, only(text, "[role.main]")),
        ],
    );
}

/// A value of another TOML kind than its key takes, at the root. `sim` that is there with a
/// value of the wrong kind is not a missing model.
#[test]
fn a_root_value_of_another_kind_is_value_type_on_the_value() {
    let text =
        "schema = \"1\"\nname = 7\nsim = true\nrail = { vbat = \"12 V\" }\nrole = \"main\"\n";
    let tree = TreeBuilder::new("value_type_root", text)
        .pair("schema", TreeItem::text("1"))
        .pair("name", TreeItem::integer(7))
        .pair("sim", TreeItem::boolean(true))
        .pair(
            "rail",
            TreeItem::inline(vec![("vbat", TreeItem::text("12 V"))]),
        )
        .pair("role", TreeItem::text("main"))
        .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[
            error("value-type", Layer::Structure, only(text, "\"1\"")),
            error("value-type", Layer::Structure, only(text, "7")),
            error("value-type", Layer::Structure, only(text, "true")),
            error("value-type", Layer::Structure, only(text, "\"12 V\"")),
            error("value-type", Layer::Structure, only(text, "\"main\"")),
        ],
    );
}

/// In a rail: a text that is no quantity (a number that is not one, text after the unit) and
/// a quantity that is not a string. In a role: a type that is not a string, a `feeds` that is
/// not a string, `needs` that is not an array, an element of `needs` that is not a string.
#[test]
fn a_rail_or_role_value_of_another_kind_is_value_type_on_the_value() {
    let text = "schema = 1\nname = \"b\"\nsim = \"b.sim.toml\"\n\n[rail.vbat]\nnominal = \"twelve V\"\nmin = \"6 V x\"\nmax = 16\nmax_current = \"3 A\"\n\n[role.main]\ntype = [\"supply\"]\nfeeds = 42\nneeds = \"protection\"\n\n[role.aux]\ntype = \"supply\"\nneeds = [\"guard\", false]\n";
    let tree = rail(
        head("value_type_rail_role", text),
        "vbat",
        [
            ("nominal", TreeItem::text("twelve V")),
            ("min", TreeItem::text("6 V x")),
            ("max", TreeItem::integer(16)),
            ("max_current", TreeItem::text("3 A")),
        ],
    )
    .header(&["role", "main"])
    .pair("type", TreeItem::array(vec![TreeItem::text("supply")]))
    .pair("feeds", TreeItem::integer(42))
    .pair("needs", TreeItem::text("protection"))
    .header(&["role", "aux"])
    .pair("type", TreeItem::text("supply"))
    .pair(
        "needs",
        TreeItem::array(vec![TreeItem::text("guard"), TreeItem::boolean(false)]),
    )
    .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[
            error("value-type", Layer::Structure, only(text, "\"twelve V\"")),
            error("value-type", Layer::Structure, only(text, "\"6 V x\"")),
            error("value-type", Layer::Structure, only(text, "16")),
            error("value-type", Layer::Structure, only(text, "[\"supply\"]")),
            error("value-type", Layer::Structure, only(text, "42")),
            error("value-type", Layer::Structure, only(text, "\"protection\"")),
            error("value-type", Layer::Structure, only(text, "false")),
        ],
    );
}

#[test]
fn a_schema_other_than_one_is_schema_unknown_on_the_value() {
    for written in ["2", "0", "-1", "10"] {
        let text = format!("schema = {written}\nname = \"b\"\nsim = \"b.sim.toml\"\n");
        let tree = TreeBuilder::new("schema_unknown", &text)
            .pair(
                "schema",
                TreeItem::integer(written.parse().unwrap_or_else(|_| panic!("{written}"))),
            )
            .pair("name", TreeItem::text("b"))
            .pair("sim", TreeItem::text("b.sim.toml"))
            .finish();
        let decoded = decode(&tree);
        assert_eq!(decoded.value, None, "{written}");
        assert_findings(
            &decoded.diagnostics,
            &[error(
                "schema-unknown",
                Layer::Structure,
                nth(&text, written, 1),
            )],
        );
    }
}

/// A key or a value that must be a name and is not: on the key for a rail or role name, on
/// the value for `name`, `type`, `feeds` and an element of `needs`. A `name` that is not a
/// name is not compared with the file name, and a `feeds` that is not a name is not looked up
/// among the rails.
#[test]
fn a_text_that_must_be_a_name_and_is_not_is_name_invalid() {
    let text = "schema = 1\nname = \"board-b\"\nsim = \"b.sim.toml\"\n\n[rail.v-bat]\nnominal = \"12 V\"\nmin = \"6 V\"\nmax = \"16 V\"\nmax_current = \"3 A\"\n\n[role.main]\ntype = \"supply@1\"\nfeeds = \"v bat\"\nneeds = [\"guard\", \"not a group\"]\n\n[role.2nd]\ntype = \"acme..psu\"\n";
    let tree = rail(
        TreeBuilder::new("name_invalid", text)
            .pair("schema", TreeItem::integer(1))
            .pair("name", TreeItem::text("board-b"))
            .pair("sim", TreeItem::text("b.sim.toml")),
        "v-bat",
        [
            ("nominal", TreeItem::text("12 V")),
            ("min", TreeItem::text("6 V")),
            ("max", TreeItem::text("16 V")),
            ("max_current", TreeItem::text("3 A")),
        ],
    )
    .header(&["role", "main"])
    .pair("type", TreeItem::text("supply@1"))
    .pair("feeds", TreeItem::text("v bat"))
    .pair(
        "needs",
        TreeItem::array(vec![TreeItem::text("guard"), TreeItem::text("not a group")]),
    )
    .header(&["role", "2nd"])
    .pair("type", TreeItem::text("acme..psu"))
    .finish();
    let decoded = decode_dut_profile(&tree, &UnitTable::product(), Some("board_b"));
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[
            error("name-invalid", Layer::Syntax, only(text, "\"board-b\"")),
            error("name-invalid", Layer::Syntax, only(text, "v-bat")),
            error("name-invalid", Layer::Syntax, only(text, "\"supply@1\"")),
            error("name-invalid", Layer::Syntax, only(text, "\"v bat\"")),
            error("name-invalid", Layer::Syntax, only(text, "\"not a group\"")),
            error("name-invalid", Layer::Syntax, only(text, "2nd")),
            error("name-invalid", Layer::Syntax, only(text, "\"acme..psu\"")),
        ],
    );
}

/// A quantity without a unit, with a unit the table does not have, and of the wrong
/// dimension, on the value. A rail with such a value is not ordered.
#[test]
fn a_rail_quantity_without_its_unit_or_dimension_has_the_unit_kinds() {
    let text = "schema = 1\nname = \"b\"\nsim = \"b.sim.toml\"\n\n[rail.vbat]\nnominal = \"12\"\nmin = \"6 Volt\"\nmax = \"16 A\"\nmax_current = \"3 V\"\n";
    let tree = rail(
        head("units", text),
        "vbat",
        [
            ("nominal", TreeItem::text("12")),
            ("min", TreeItem::text("6 Volt")),
            ("max", TreeItem::text("16 A")),
            ("max_current", TreeItem::text("3 V")),
        ],
    )
    .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[
            error("unit-missing", Layer::Syntax, only(text, "\"12\"")),
            error("unit-unknown", Layer::Syntax, only(text, "\"6 Volt\"")),
            error(
                "dimension-mismatch",
                Layer::Structure,
                only(text, "\"16 A\""),
            ),
            error(
                "dimension-mismatch",
                Layer::Structure,
                only(text, "\"3 V\""),
            ),
        ],
    );
}

/// `feeds` that names no entry of the `rail` table, on the value. An entry that is there
/// counts, wherever it stands and whatever findings it has itself.
#[test]
fn a_feeds_that_names_no_rail_of_the_file_is_rail_unknown_on_the_value() {
    let text = "schema = 1\nname = \"b\"\nsim = \"b.sim.toml\"\n\n[role.main]\ntype = \"supply\"\nfeeds = \"vaux\"\n\n[role.aux]\ntype = \"supply\"\nfeeds = \"vbat\"\n\n[rail.vbat]\nnominal = \"12 V\"\nmin = \"6 V\"\nmax = \"16 Ohm\"\nmax_current = \"3 A\"\n";
    let tree = rail(
        head("rail_unknown", text)
            .header(&["role", "main"])
            .pair("type", TreeItem::text("supply"))
            .pair("feeds", TreeItem::text("vaux"))
            .header(&["role", "aux"])
            .pair("type", TreeItem::text("supply"))
            .pair("feeds", TreeItem::text("vbat")),
        "vbat",
        [
            ("nominal", TreeItem::text("12 V")),
            ("min", TreeItem::text("6 V")),
            ("max", TreeItem::text("16 Ohm")),
            ("max_current", TreeItem::text("3 A")),
        ],
    )
    .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[
            error("rail-unknown", Layer::Binding, only(text, "\"vaux\"")),
            error("unit-unknown", Layer::Syntax, only(text, "\"16 Ohm\"")),
        ],
    );
}

/// Without a `rail` table no rail can be fed. When `rail` is there but is not a table, that
/// value has its finding and the `feeds` that depends on it is not looked up.
#[test]
fn feeds_without_a_rail_table_is_rail_unknown_and_with_a_broken_one_is_not_looked_up() {
    let text = "schema = 1\nname = \"b\"\nsim = \"b.sim.toml\"\n\n[role.main]\ntype = \"supply\"\nfeeds = \"vbat\"\n";
    let tree = head("no_rail", text)
        .header(&["role", "main"])
        .pair("type", TreeItem::text("supply"))
        .pair("feeds", TreeItem::text("vbat"))
        .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[error(
            "rail-unknown",
            Layer::Binding,
            only(text, "\"vbat\""),
        )],
    );

    let text = "schema = 1\nname = \"b\"\nsim = \"b.sim.toml\"\nrail = \"vbat\"\n\n[role.main]\ntype = \"supply\"\nfeeds = \"vbat\"\n";
    let tree = head("rail_not_a_table", text)
        .pair("rail", TreeItem::text("vbat"))
        .header(&["role", "main"])
        .pair("type", TreeItem::text("supply"))
        .pair("feeds", TreeItem::text("vbat"))
        .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[error(
            "value-type",
            Layer::Structure,
            nth(text, "\"vbat\"", 1),
        )],
    );
}

/// `min <= nominal <= max` as quantities, across units; equal voltages are in order. A rail
/// out of order is reported on its table.
#[test]
fn a_rail_whose_voltages_are_out_of_order_is_rail_order_on_its_table() {
    let text = "schema = 1\nname = \"b\"\nsim = \"b.sim.toml\"\n\n[rail.vbat]\nnominal = \"12 V\"\nmin = \"13 V\"\nmax = \"16 V\"\nmax_current = \"3 A\"\n\n[rail.vaux]\nnominal = \"5 V\"\nmin = \"5000 mV\"\nmax = \"0.005 kV\"\nmax_current = \"1 A\"\n\n[rail.vlow]\nnominal = \"3.3 V\"\nmin = \"3.3 V\"\nmax = \"3200 mV\"\nmax_current = \"100 mA\"\n";
    let builder = rail(
        head("rail_order", text),
        "vbat",
        [
            ("nominal", TreeItem::text("12 V")),
            ("min", TreeItem::text("13 V")),
            ("max", TreeItem::text("16 V")),
            ("max_current", TreeItem::text("3 A")),
        ],
    );
    let builder = rail(
        builder,
        "vaux",
        [
            ("nominal", TreeItem::text("5 V")),
            ("min", TreeItem::text("5000 mV")),
            ("max", TreeItem::text("0.005 kV")),
            ("max_current", TreeItem::text("1 A")),
        ],
    );
    let tree = rail(
        builder,
        "vlow",
        [
            ("nominal", TreeItem::text("3.3 V")),
            ("min", TreeItem::text("3.3 V")),
            ("max", TreeItem::text("3200 mV")),
            ("max_current", TreeItem::text("100 mA")),
        ],
    )
    .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[
            error("rail-order", Layer::Structure, only(text, "[rail.vbat]")),
            error("rail-order", Layer::Structure, only(text, "[rail.vlow]")),
        ],
    );
}

/// A rail whose voltages cannot be compared exactly (the nominal voltage in the base unit is
/// beyond `i128`) is not shown to be in order: `rail-order`, not a profile.
#[test]
fn a_rail_whose_order_cannot_be_computed_is_rail_order() {
    let text = "schema = 1\nname = \"b\"\nsim = \"b.sim.toml\"\n\n[rail.vbat]\nnominal = \"170141183460469231731687303715884105727 kV\"\nmin = \"6 V\"\nmax = \"16 V\"\nmax_current = \"3 A\"\n";
    let tree = rail(
        head("rail_order_not_computed", text),
        "vbat",
        [
            (
                "nominal",
                TreeItem::text("170141183460469231731687303715884105727 kV"),
            ),
            ("min", TreeItem::text("6 V")),
            ("max", TreeItem::text("16 V")),
            ("max_current", TreeItem::text("3 A")),
        ],
    )
    .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[error(
            "rail-order",
            Layer::Structure,
            only(text, "[rail.vbat]"),
        )],
    );
}

/// The root keys of contract 23 that stage 1 refused as `not-supported-yet` are decoded by
/// their rules (`hbs_bench.md` 16.1, 16.7; handed over to S2-N7): a string where an array or a
/// table belongs is `value-type`, a string that is no quantity is `value-type`, and
/// `extends` asks for the chain (`extends-needs-chain` on the key). No profile.
#[test]
fn a_root_key_of_contract_23_is_read_by_its_rule_and_the_file_gives_no_value() {
    for key in [
        "extends",
        "features",
        "safe_order",
        "pause_limit",
        "allow_unguarded",
        "identify",
        "image",
        "var",
        "limit",
    ] {
        let text = format!("schema = 1\nname = \"b\"\nsim = \"b.sim.toml\"\n{key} = \"x\"\n");
        let tree = head("root_later", &text)
            .pair(key, TreeItem::text("x"))
            .finish();
        let decoded = decode(&tree);
        assert_eq!(decoded.value, None, "{key}");
        let expected = if key == "extends" {
            error("extends-needs-chain", Layer::Binding, key_at(&text, key))
        } else {
            error("value-type", Layer::Structure, only(&text, "\"x\""))
        };
        assert_findings(&decoded.diagnostics, &[expected]);
    }
}

/// The role keys of contract 23 that stage 1 refused are decoded by their rules (16.2;
/// handed over to S2-N7): `switches` names a rail the file does not have (`rail-unknown` on
/// the value), `safe` is a name and the profile decodes, `flash_regions` and `target` take an
/// array and a table (`value-type`).
#[test]
fn a_role_key_of_contract_23_is_read_by_its_rule() {
    let cases: [(&str, Option<(&str, Layer)>); 4] = [
        ("switches", Some(("rail-unknown", Layer::Binding))),
        ("safe", None),
        ("flash_regions", Some(("value-type", Layer::Structure))),
        ("target", Some(("value-type", Layer::Structure))),
    ];
    for (key, expected) in cases {
        let text = format!(
            "schema = 1\nname = \"b\"\nsim = \"b.sim.toml\"\n\n[role.main]\ntype = \"supply\"\n{key} = \"x\"\n"
        );
        let tree = head("role_later", &text)
            .header(&["role", "main"])
            .pair("type", TreeItem::text("supply"))
            .pair(key, TreeItem::text("x"))
            .finish();
        let decoded = decode(&tree);
        match expected {
            Some((kind, layer)) => {
                assert_eq!(decoded.value, None, "{key}");
                assert_findings(
                    &decoded.diagnostics,
                    &[error(kind, layer, only(&text, "\"x\""))],
                );
            }
            None => {
                assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
                let safe = decoded.value.map(|profile| profile.roles[0].safe.clone());
                assert_eq!(
                    safe,
                    Some(Some(Spanned {
                        value: name("x"),
                        range: only(&text, "\"x\""),
                    }))
                );
            }
        }
    }
}

/// The keys of contract 23 written as tables (design 14: `[role.probe.target]`,
/// `[identify]`) are read as tables (16.2, 16.4; handed over to S2-N7): what `target` holds is
/// not looked at, and a `check` that is a bare name alone is `operand-not-allowed` on its
/// string.
#[test]
fn the_tables_of_contract_23_are_read_as_tables() {
    let text = "schema = 1\nname = \"b\"\nsim = \"b.sim.toml\"\n\n[role.main]\ntype = \"supply\"\n\n[role.main.target]\ncpu = \"EXAMPLE-MCU\"\n\n[identify]\ncheck = [\"x\"]\n";
    let tree = head("later_tables", text)
        .header(&["role", "main"])
        .pair("type", TreeItem::text("supply"))
        .header(&["role", "main", "target"])
        .pair("cpu", TreeItem::text("EXAMPLE-MCU"))
        .header(&["identify"])
        .pair("check", TreeItem::array(vec![TreeItem::text("x")]))
        .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[error(
            "operand-not-allowed",
            Layer::Structure,
            only(text, "\"x\""),
        )],
    );
}

/// Where the key `key` is written at the start of a line of `text`; it must be written so
/// exactly once.
fn key_at(text: &str, key: &str) -> ByteRange {
    let line = only(text, &format!("\n{key} ="));
    range(line.start + 1, line.start + 1 + key.len())
}
