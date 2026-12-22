//! `extends` and the resolution of a chain of layers (`hbs_bench.md` 17), row by row: what a
//! nearer layer replaces and what it inherits, the order of `inherited`, the checks on the
//! resolved profile with the ranges of the leaf's file, and a chain whose links do not hold.
//! Each file is TOML written here and decoded as a layer from a tree built by hand.

use hbs_bench::fixtures::{dut_profile, role, tree_dut_board_a};
use hbs_bench::{
    DutLayer, DutProfile, ImageFormat, Inherited, Limit, Rail, Role, UnguardedRef,
    decode_dut_layer, decode_dut_profile, resolve_profile,
};
use hbs_schema::fixtures::{TreeBuilder, TreeItem, amps, name, seconds, type_name, volts};
use hbs_schema::{Decoded, Layer, Severity, Spanned, Tree, UnitTable};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, quantity};

use crate::support::{assert_findings, error, finding, only, whole};

fn layer(tree: &Tree) -> DutLayer {
    let decoded = decode_dut_layer(tree, &UnitTable::product(), None);
    assert!(
        decoded.diagnostics.is_empty(),
        "findings: {:#?}",
        decoded.diagnostics
    );
    decoded.value.unwrap_or_else(|| panic!("no layer"))
}

fn clean(decoded: Decoded<DutProfile>) -> DutProfile {
    assert!(
        decoded.diagnostics.is_empty(),
        "findings: {:#?}",
        decoded.diagnostics
    );
    decoded.value.unwrap_or_else(|| panic!("no profile"))
}

/// The profile of a chain whose one finding is the hint `features-dropped` (judgment D-27)
/// naming the features `named`, each with the layer it was lost from.
fn dropped(decoded: Decoded<DutProfile>, named: &str) -> DutProfile {
    let [finding] = decoded.diagnostics.as_slice() else {
        panic!("findings: {:#?}", decoded.diagnostics);
    };
    assert_eq!(finding.kind.0, "features-dropped");
    assert_eq!(finding.severity, Severity::Hint);
    assert_eq!(finding.layer, Layer::Binding);
    let english = finding
        .message_in(hbs_schema::language::Language::English)
        .to_owned();
    assert!(
        english.contains(&format!("features: {named}.")),
        "{english}"
    );
    decoded.value.unwrap_or_else(|| panic!("no profile"))
}

/// [`dropped`] for the chain of `three_layers_inherit_from_the_nearest_ancestor_first`: `r`
/// of `root`, on the leaf's `extends` value.
fn dropped_on_extends(decoded: Decoded<DutProfile>) -> DutProfile {
    let at = decoded.diagnostics.first().map(|finding| finding.range);
    let profile = dropped(decoded, "r (root)");
    assert_eq!(at, Some(hbs_text::ByteRange { start: 35, end: 40 }));
    profile
}

fn texts(values: &[&str]) -> TreeItem {
    TreeItem::array(values.iter().map(|value| TreeItem::text(value)).collect())
}

/// A rail table after its header: `nominal`, `min`, `max`, `max_current`.
fn rail<'a>(builder: TreeBuilder<'a>, rail: &str, values: [&str; 4]) -> TreeBuilder<'a> {
    ["nominal", "min", "max", "max_current"]
        .into_iter()
        .zip(values)
        .fold(builder.header(&["rail", rail]), |builder, (key, value)| {
            builder.pair(key, TreeItem::text(value))
        })
}

/// The text of a rail table.
fn rail_text(rail: &str, values: [&str; 4]) -> String {
    format!(
        "[rail.{rail}]\nnominal = \"{}\"\nmin = \"{}\"\nmax = \"{}\"\nmax_current = \"{}\"\n",
        values[0], values[1], values[2], values[3]
    )
}

const VBAT_12: [&str; 4] = ["12 V", "6 V", "16 V", "3 A"];
const VAUX_5: [&str; 4] = ["5 V", "4 V", "6 V", "1 A"];
const VBAT_24: [&str; 4] = ["24 V", "9 V", "32 V", "2 A"];

/// The ancestor `base`: a model, root arrays and scalars, two rails, a limit, two roles (one
/// with a target), an identity check, an image and two variables.
fn base_text() -> String {
    format!(
        "schema = 1\nname = \"base\"\nsim = \"base.sim.toml\"\nfeatures = [\"a\", \"b\"]\nallow_unguarded = [\"main.on\"]\npause_limit = \"10 s\"\n\n{}\n{}\n[limit.ceiling]\nmax = \"20 V\"\n\n[role.main]\ntype = \"supply\"\nfeeds = \"vbat\"\n\n[role.aux]\ntype = \"supply\"\nfeeds = \"vaux\"\n[role.aux.target]\ncpu = \"A\"\n\n[identify]\ncheck = [\"main.voltage >= 1 V\"]\n\n[image]\napp = \"base.elf\"\n\n[var]\nx = 1\ny = 2\n",
        rail_text("vbat", VBAT_12),
        rail_text("vaux", VAUX_5),
    )
}

fn base_tree(text: &str) -> Tree {
    let builder = TreeBuilder::new("base", text)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text("base"))
        .pair("sim", TreeItem::text("base.sim.toml"))
        .pair("features", texts(&["a", "b"]))
        .pair("allow_unguarded", texts(&["main.on"]))
        .pair("pause_limit", TreeItem::text("10 s"));
    rail(rail(builder, "vbat", VBAT_12), "vaux", VAUX_5)
        .header(&["limit", "ceiling"])
        .pair("max", TreeItem::text("20 V"))
        .header(&["role", "main"])
        .pair("type", TreeItem::text("supply"))
        .pair("feeds", TreeItem::text("vbat"))
        .header(&["role", "aux"])
        .pair("type", TreeItem::text("supply"))
        .pair("feeds", TreeItem::text("vaux"))
        .header(&["role", "aux", "target"])
        .pair("cpu", TreeItem::text("A"))
        .header(&["identify"])
        .pair("check", texts(&["main.voltage >= 1 V"]))
        .header(&["image"])
        .pair("app", TreeItem::text("base.elf"))
        .header(&["var"])
        .pair("x", TreeItem::integer(1))
        .pair("y", TreeItem::integer(2))
        .finish()
}

/// The leaf `leaf` over `base`: it writes `features`, an empty `allow_unguarded`, the rail
/// `vbat`, the role `aux` (another type, switching `vaux`, no target) and `[var]`.
fn leaf_text() -> String {
    format!(
        "schema = 1\nname = \"leaf\"\nextends = \"base\"\nfeatures = [\"c\"]\nallow_unguarded = []\n\n{}\n[role.aux]\ntype = \"relay\"\nswitches = \"vaux\"\n\n[var]\nx = 3\n",
        rail_text("vbat", VBAT_24),
    )
}

fn leaf_tree(text: &str) -> Tree {
    let builder = TreeBuilder::new("leaf", text)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text("leaf"))
        .pair("extends", TreeItem::text("base"))
        .pair("features", texts(&["c"]))
        .pair("allow_unguarded", texts(&[]));
    rail(builder, "vbat", VBAT_24)
        .header(&["role", "aux"])
        .pair("type", TreeItem::text("relay"))
        .pair("switches", TreeItem::text("vaux"))
        .header(&["var"])
        .pair("x", TreeItem::integer(3))
        .finish()
}

fn rail_of(rail: &str, values: [(i128, u8); 3], current: i128) -> Rail {
    Rail {
        name: name(rail),
        nominal: volts(values[0].0, values[0].1),
        min: volts(values[1].0, values[1].1),
        max: volts(values[2].0, values[2].1),
        max_current: amps(current, 0),
    }
}

/// Root scalars and arrays come from the nearest layer that writes them, and a written array
/// is replaced whole; a named entry (`rail`, `limit`, `role`) and a key of `[var]` (judgment
/// D-27) are the unit of replacement and keep their place; `image` and `identify` are replaced
/// whole; `name` and `extends` are the leaf's. `inherited` names each item an ancestor wrote,
/// in that ancestor's file order, and the values keep the ranges of the file that wrote them.
/// The slip of D-27 it catches: a leaf's `[var]` that drops the ancestor's other keys.
#[test]
fn a_layer_replaces_what_it_writes_and_inherits_the_rest() {
    let base = base_text();
    let leaf = leaf_text();
    // The leaf's `features` replace the base's `a` and `b`: one hint names them (D-27).
    let resolved = dropped(
        resolve_profile(&[layer(&leaf_tree(&leaf)), layer(&base_tree(&base))]),
        "a (base), b (base)",
    );
    let inherited = [
        "sim",
        "pause_limit",
        "rail.vaux",
        "limit.ceiling",
        "role.main",
        "identify",
        "image",
        "var.y",
    ]
    .into_iter()
    .map(|path| Inherited {
        path: path.to_owned(),
        from: name("base"),
    })
    .collect();
    let expected = DutProfile {
        extends: Some(Spanned {
            value: name("base"),
            range: only(&leaf, "\"base\""),
        }),
        sim: Some(Spanned {
            value: "base.sim.toml".to_owned(),
            range: only(&base, "\"base.sim.toml\""),
        }),
        features: vec![name("c")],
        pause_limit: Some(seconds(10, 0)),
        command_sets: Vec::new(),
        identify: vec![condition(
            "main.voltage >= 1 V",
            &["main", "voltage"],
            compare(CompareOp::Ge, quantity("1 V", 1, 0, "V")),
        )],
        limits: vec![Limit {
            name: name("ceiling"),
            min: None,
            max: volts(20, 0),
        }],
        images: vec![hbs_bench::Image {
            name: name("app"),
            path: Spanned {
                value: "base.elf".to_owned(),
                range: only(&base, "\"base.elf\""),
            },
            sha256: None,
            base: None,
            format: None,
        }],
        // The leaf's `x` wins over the base's; the base's `y` is kept.
        vars: vec![
            hbs_bench::Var {
                name: name("x"),
                value: hbs_bench::VarValue::Int(3),
            },
            hbs_bench::Var {
                name: name("y"),
                value: hbs_bench::VarValue::Int(2),
            },
        ],
        inherited,
        ..dut_profile(
            name("leaf"),
            vec![
                rail_of("vbat", [(24, 0), (9, 0), (32, 0)], 2),
                rail_of("vaux", [(5, 0), (4, 0), (6, 0)], 1),
            ],
            vec![
                Role {
                    feeds: Some(name("vbat")),
                    ..role(name("main"), type_name("supply"), Vec::new())
                },
                Role {
                    switches: Some(name("vaux")),
                    ..role(name("aux"), type_name("relay"), Vec::new())
                },
            ],
        )
    };
    assert_eq!(resolved, expected);
    // The empty `allow_unguarded` the leaf writes replaces the ancestor's list.
    assert_eq!(resolved.allow_unguarded, Vec::<UnguardedRef>::new());
    assert_eq!(resolved.source_of("rail.vaux"), Some(&name("base")));
    assert_eq!(resolved.source_of("rail.vbat"), None);
    assert_eq!(resolved.source_of("var.x"), None);
    assert_eq!(resolved.source_of("var.y"), Some(&name("base")));
    assert_eq!(resolved.source_of("role.aux"), None);
}

/// Over two ancestors, an item comes from the nearest that writes it, and `inherited` lists the
/// nearer ancestor's items first.
#[test]
fn three_layers_inherit_from_the_nearest_ancestor_first() {
    let root = format!(
        "schema = 1\nname = \"root\"\nsim = \"root.sim.toml\"\nfeatures = [\"r\"]\n\n{}\n[role.main]\ntype = \"supply\"\nfeeds = \"vbat\"\n",
        rail_text("vbat", VBAT_12)
    );
    let root_tree = rail(
        TreeBuilder::new("root", &root)
            .pair("schema", TreeItem::integer(1))
            .pair("name", TreeItem::text("root"))
            .pair("sim", TreeItem::text("root.sim.toml"))
            .pair("features", texts(&["r"])),
        "vbat",
        VBAT_12,
    )
    .header(&["role", "main"])
    .pair("type", TreeItem::text("supply"))
    .pair("feeds", TreeItem::text("vbat"))
    .finish();
    let mid = format!(
        "schema = 1\nname = \"mid\"\nextends = \"root\"\nfeatures = [\"m\"]\n\n{}",
        rail_text("vaux", VAUX_5)
    );
    let mid_tree = rail(
        TreeBuilder::new("mid", &mid)
            .pair("schema", TreeItem::integer(1))
            .pair("name", TreeItem::text("mid"))
            .pair("extends", TreeItem::text("root"))
            .pair("features", texts(&["m"])),
        "vaux",
        VAUX_5,
    )
    .finish();
    let leaf = "schema = 1\nname = \"leaf\"\nextends = \"mid\"\n";
    let leaf_tree = TreeBuilder::new("leaf", leaf)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text("leaf"))
        .pair("extends", TreeItem::text("mid"))
        .finish();
    // `mid`'s `features` replace `root`'s `r`; the leaf writes none, so the hint is on its
    // `extends` value (D-27).
    let resolved = dropped_on_extends(resolve_profile(&[
        layer(&leaf_tree),
        layer(&mid_tree),
        layer(&root_tree),
    ]));
    assert_eq!(resolved.features, vec![name("m")]);
    assert_eq!(
        resolved
            .rails
            .iter()
            .map(|rail| rail.name.as_str())
            .collect::<Vec<_>>(),
        vec!["vbat", "vaux"]
    );
    let from = |path: &str, ancestor: &str| Inherited {
        path: path.to_owned(),
        from: name(ancestor),
    };
    assert_eq!(
        resolved.inherited,
        vec![
            from("features", "mid"),
            from("rail.vaux", "mid"),
            from("sim", "root"),
            from("rail.vbat", "root"),
            from("role.main", "root"),
        ]
    );
}

/// The checks against other tables run on the resolved profile: a leaf's role may switch a
/// rail only the ancestor writes; a finding whose value the leaf writes is on that value;
/// the findings only the ancestor's items cause are one `extends-invalid` on the leaf's
/// `extends` value. The ancestor decodes as a layer, because a layer does not hold its values
/// against other tables.
#[test]
fn the_resolved_profile_is_checked_with_the_ranges_of_the_leaf() {
    let base = format!(
        "schema = 1\nname = \"base\"\nsim = \"base.sim.toml\"\n\n{}\n[rail.vbad]\nnominal = \"5 V\"\nmin = \"6 V\"\nmax = \"7 V\"\nmax_current = \"1 A\"\n\n[limit.band]\nmin = \"3 V\"\nmax = \"2 V\"\n\n[role.main]\ntype = \"supply\"\nfeeds = \"vbat\"\n\n[role.lost]\ntype = \"supply\"\nfeeds = \"ghost\"\n[role.lost.limits]\nvoltage = \"band\"\n",
        rail_text("vbat", VBAT_12)
    );
    let base_tree = rail(
        TreeBuilder::new("base_faults", &base)
            .pair("schema", TreeItem::integer(1))
            .pair("name", TreeItem::text("base"))
            .pair("sim", TreeItem::text("base.sim.toml")),
        "vbat",
        VBAT_12,
    )
    .header(&["rail", "vbad"])
    .pair("nominal", TreeItem::text("5 V"))
    .pair("min", TreeItem::text("6 V"))
    .pair("max", TreeItem::text("7 V"))
    .pair("max_current", TreeItem::text("1 A"))
    .header(&["limit", "band"])
    .pair("min", TreeItem::text("3 V"))
    .pair("max", TreeItem::text("2 V"))
    .header(&["role", "main"])
    .pair("type", TreeItem::text("supply"))
    .pair("feeds", TreeItem::text("vbat"))
    .header(&["role", "lost"])
    .pair("type", TreeItem::text("supply"))
    .pair("feeds", TreeItem::text("ghost"))
    .header(&["role", "lost", "limits"])
    .pair("voltage", TreeItem::text("band"))
    .finish();
    let base_layer = layer(&base_tree);

    // The leaf's own faults are on its values; the ancestor's rail `vbad`, limit `band` and
    // role `lost` are one `extends-invalid`.
    let leaf = format!(
        "schema = 1\nname = \"leaf\"\nextends = \"base\"\nsafe_order = [\"main\", \"ghost\"]\n\n{}\n[role.aux]\ntype = \"relay\"\nswitches = \"nope\"\n",
        rail_text("vbat", ["12 V", "13 V", "16 V", "3 A"])
    );
    let leaf_tree = rail(
        TreeBuilder::new("leaf_faults", &leaf)
            .pair("schema", TreeItem::integer(1))
            .pair("name", TreeItem::text("leaf"))
            .pair("extends", TreeItem::text("base"))
            .pair("safe_order", texts(&["main", "ghost"])),
        "vbat",
        ["12 V", "13 V", "16 V", "3 A"],
    )
    .header(&["role", "aux"])
    .pair("type", TreeItem::text("relay"))
    .pair("switches", TreeItem::text("nope"))
    .finish();
    let resolved = resolve_profile(&[layer(&leaf_tree), base_layer.clone()]);
    assert_eq!(resolved.value, None);
    assert_findings(
        &resolved.diagnostics,
        &[
            error("extends-invalid", Layer::Binding, only(&leaf, "\"base\"")),
            error("role-unknown", Layer::Binding, only(&leaf, "\"ghost\"")),
            error("rail-order", Layer::Structure, only(&leaf, "[rail.vbat]")),
            error("rail-unknown", Layer::Binding, only(&leaf, "\"nope\"")),
        ],
    );

    // A leaf that rewrites the ancestor's faulty items leaves nothing of them.
    let fixed = "schema = 1\nname = \"leaf\"\nextends = \"base\"\n\n[rail.vbad]\nnominal = \"6 V\"\nmin = \"5 V\"\nmax = \"7 V\"\nmax_current = \"1 A\"\n\n[limit.band]\nmax = \"2 V\"\n\n[role.lost]\ntype = \"supply\"\nfeeds = \"vbad\"\n";
    let fixed_tree = rail(
        TreeBuilder::new("leaf_fixed", fixed)
            .pair("schema", TreeItem::integer(1))
            .pair("name", TreeItem::text("leaf"))
            .pair("extends", TreeItem::text("base")),
        "vbad",
        ["6 V", "5 V", "7 V", "1 A"],
    )
    .header(&["limit", "band"])
    .pair("max", TreeItem::text("2 V"))
    .header(&["role", "lost"])
    .pair("type", TreeItem::text("supply"))
    .pair("feeds", TreeItem::text("vbad"))
    .finish();
    let resolved = clean(resolve_profile(&[layer(&fixed_tree), base_layer]));
    assert_eq!(
        resolved
            .roles
            .iter()
            .map(|role| role.name.as_str())
            .collect::<Vec<_>>(),
        vec!["main", "lost"]
    );
}

/// The ancestor's own conflict of `feeds` and `limits` is the leaf's `extends-invalid` too;
/// the leaf's is on its value.
#[test]
fn a_binding_conflict_is_on_the_layer_that_writes_it() {
    let base = format!(
        "schema = 1\nname = \"base\"\nsim = \"b.sim.toml\"\n\n{}\n[limit.ceiling]\nmax = \"20 V\"\n\n[role.main]\ntype = \"supply\"\nfeeds = \"vbat\"\n[role.main.limits]\ncurrent = \"ceiling\"\n",
        rail_text("vbat", VBAT_12)
    );
    let base_tree = rail(
        TreeBuilder::new("base_conflict", &base)
            .pair("schema", TreeItem::integer(1))
            .pair("name", TreeItem::text("base"))
            .pair("sim", TreeItem::text("b.sim.toml")),
        "vbat",
        VBAT_12,
    )
    .header(&["limit", "ceiling"])
    .pair("max", TreeItem::text("20 V"))
    .header(&["role", "main"])
    .pair("type", TreeItem::text("supply"))
    .pair("feeds", TreeItem::text("vbat"))
    .header(&["role", "main", "limits"])
    .pair("current", TreeItem::text("ceiling"))
    .finish();
    let leaf = "schema = 1\nname = \"leaf\"\nextends = \"base\"\n\n[role.aux]\ntype = \"supply\"\nfeeds = \"vbat\"\n[role.aux.limits]\nvoltage = \"ceiling\"\n";
    let leaf_tree = TreeBuilder::new("leaf_conflict", leaf)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text("leaf"))
        .pair("extends", TreeItem::text("base"))
        .header(&["role", "aux"])
        .pair("type", TreeItem::text("supply"))
        .pair("feeds", TreeItem::text("vbat"))
        .header(&["role", "aux", "limits"])
        .pair("voltage", TreeItem::text("ceiling"))
        .finish();
    let resolved = resolve_profile(&[layer(&leaf_tree), layer(&base_tree)]);
    assert_eq!(resolved.value, None);
    assert_findings(
        &resolved.diagnostics,
        &[
            error("extends-invalid", Layer::Binding, only(leaf, "\"base\"")),
            error(
                "limit-binding-conflict",
                Layer::Binding,
                only(leaf, "\"ceiling\""),
            ),
        ],
    );
}

/// A chain is the leaf and every profile it extends, in order: a leaf whose ancestor is not
/// given, an ancestor of another name, or a last layer that extends one more is
/// `extends-needs-chain` on the leaf's `extends` key; a leaf without `extends` given with an
/// ancestor has it on its root table.
#[test]
fn a_chain_whose_links_do_not_hold_needs_its_chain() {
    let base = base_text();
    let leaf = leaf_text();
    let leaf_layer = layer(&leaf_tree(&leaf));
    let other_text = "schema = 1\nname = \"other\"\n";
    let other = layer(
        &TreeBuilder::new("other", other_text)
            .pair("schema", TreeItem::integer(1))
            .pair("name", TreeItem::text("other"))
            .finish(),
    );
    let deeper_text = "schema = 1\nname = \"base\"\nextends = \"root\"\n";
    let deeper = layer(
        &TreeBuilder::new("deeper", deeper_text)
            .pair("schema", TreeItem::integer(1))
            .pair("name", TreeItem::text("base"))
            .pair("extends", TreeItem::text("root"))
            .finish(),
    );
    let needs = error(
        "extends-needs-chain",
        Layer::Binding,
        only(&leaf, "extends"),
    );
    for chain in [
        vec![leaf_layer.clone()],
        vec![leaf_layer.clone(), other.clone()],
        vec![leaf_layer.clone(), deeper],
    ] {
        let resolved = resolve_profile(&chain);
        assert_eq!(resolved.value, None);
        assert_findings(&resolved.diagnostics, std::slice::from_ref(&needs));
    }
    let resolved = resolve_profile(&[other, layer(&base_tree(&base))]);
    assert_eq!(resolved.value, None);
    assert_findings(
        &resolved.diagnostics,
        &[error(
            "extends-needs-chain",
            Layer::Binding,
            whole(other_text),
        )],
    );
}

/// No layer of the chain names a model: the resolved profile warns on the leaf's root table
/// and decodes. A layer alone does not warn, since an ancestor may name one.
#[test]
fn a_chain_without_a_model_warns_on_the_leaf() {
    let base = format!(
        "schema = 1\nname = \"base\"\n\n{}",
        rail_text("vbat", VBAT_12)
    );
    let base_tree = rail(
        TreeBuilder::new("base_no_model", &base)
            .pair("schema", TreeItem::integer(1))
            .pair("name", TreeItem::text("base")),
        "vbat",
        VBAT_12,
    )
    .finish();
    let leaf = "schema = 1\nname = \"leaf\"\nextends = \"base\"\n";
    let leaf_tree = TreeBuilder::new("leaf_no_model", leaf)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text("leaf"))
        .pair("extends", TreeItem::text("base"))
        .finish();
    let resolved = resolve_profile(&[layer(&leaf_tree), layer(&base_tree)]);
    assert_findings(
        &resolved.diagnostics,
        &[finding(
            "sim-model-missing",
            Severity::Warning,
            Layer::Structure,
            whole(leaf),
        )],
    );
    let profile = resolved.value.expect("a profile with a warning");
    assert_eq!(profile.sim, None);
    assert_eq!(profile.rails.len(), 1);
}

/// A layer holds no value against another table and no order of a rail: those wait for the
/// resolution, where the same file alone gives them.
#[test]
fn a_layer_leaves_the_checks_against_other_tables_to_the_resolution() {
    let text = format!(
        "schema = 1\nname = \"b\"\nsim = \"b.sim.toml\"\n\n{}\n[role.main]\ntype = \"supply\"\nfeeds = \"vaux\"\n",
        rail_text("vbat", ["12 V", "13 V", "16 V", "3 A"])
    );
    let tree = rail(
        TreeBuilder::new("layer_only", &text)
            .pair("schema", TreeItem::integer(1))
            .pair("name", TreeItem::text("b"))
            .pair("sim", TreeItem::text("b.sim.toml")),
        "vbat",
        ["12 V", "13 V", "16 V", "3 A"],
    )
    .header(&["role", "main"])
    .pair("type", TreeItem::text("supply"))
    .pair("feeds", TreeItem::text("vaux"))
    .finish();
    let one = layer(&tree);
    let expected = [
        error("rail-order", Layer::Structure, only(&text, "[rail.vbat]")),
        error("rail-unknown", Layer::Binding, only(&text, "\"vaux\"")),
    ];
    let resolved = resolve_profile(&[one]);
    assert_eq!(resolved.value, None);
    assert_findings(&resolved.diagnostics, &expected);
    let decoded = decode_dut_profile(&tree, &UnitTable::product(), None);
    assert_eq!(decoded.value, None);
    assert_findings(&decoded.diagnostics, &expected);
}

/// A file without `extends` decodes as one file exactly as its layer resolves alone (16.7).
#[test]
fn one_file_is_its_layer_resolved_alone() {
    let units = UnitTable::product();
    for (tree, expected) in [
        (tree_dut_board_a(), Some("board_a")),
        (tree_dut_board_a(), None),
        (crate::example_trees::tree_dut_ecu_a(), Some("ecu_a")),
    ] {
        let decoded = decode_dut_profile(&tree, &units, expected);
        let layer = decode_dut_layer(&tree, &units, expected);
        let resolved = resolve_profile(&[layer.value.expect("a layer")]);
        assert_eq!(decoded, resolved);
    }
}

/// The declared format of an image is part of its entry, and `image` is replaced whole (31.5,
/// 17): a leaf that writes `[image]` without `format` declares none, also where the ancestor
/// declared one; a leaf that writes no `[image]` inherits the ancestor's entries with their
/// format.
#[test]
fn an_image_format_comes_with_the_image_table_that_writes_it() {
    let root = "schema = 1\nname = \"root\"\nsim = \"root.sim.toml\"\n\n[image]\napp = { path = \"app.bin\", format = \"binary\", base = 4096 }\n";
    let root_tree = TreeBuilder::new("root_image", root)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text("root"))
        .pair("sim", TreeItem::text("root.sim.toml"))
        .header(&["image"])
        .pair(
            "app",
            TreeItem::inline(vec![
                ("path", TreeItem::text("app.bin")),
                ("format", TreeItem::text("binary")),
                ("base", TreeItem::integer(4096)),
            ]),
        )
        .finish();
    let writes = "schema = 1\nname = \"leaf\"\nextends = \"root\"\n\n[image]\napp = { path = \"app.bin\", base = 4096 }\n";
    let writes_tree = TreeBuilder::new("leaf_image", writes)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text("leaf"))
        .pair("extends", TreeItem::text("root"))
        .header(&["image"])
        .pair(
            "app",
            TreeItem::inline(vec![
                ("path", TreeItem::text("app.bin")),
                ("base", TreeItem::integer(4096)),
            ]),
        )
        .finish();
    let silent = "schema = 1\nname = \"leaf\"\nextends = \"root\"\n";
    let silent_tree = TreeBuilder::new("leaf_silent", silent)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text("leaf"))
        .pair("extends", TreeItem::text("root"))
        .finish();
    let formats = |profile: &DutProfile| {
        profile
            .images
            .iter()
            .map(|image| (image.name.as_str().to_owned(), image.format, image.base))
            .collect::<Vec<_>>()
    };
    let written = clean(resolve_profile(&[layer(&writes_tree), layer(&root_tree)]));
    assert_eq!(
        formats(&written),
        vec![("app".to_owned(), None, Some(4096))]
    );
    assert_eq!(written.source_of("image"), None);
    let inherited = clean(resolve_profile(&[layer(&silent_tree), layer(&root_tree)]));
    assert_eq!(
        formats(&inherited),
        vec![("app".to_owned(), Some(ImageFormat::Binary), Some(4096))]
    );
    assert_eq!(inherited.source_of("image"), Some(&name("root")));
}
