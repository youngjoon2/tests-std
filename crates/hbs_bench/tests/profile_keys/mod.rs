//! The keys of a DUT profile that contract 23 adds (`hbs_bench.md` 16.1 to 16.6), row by row:
//! what each decodes into, and each finding with its kind, layer and range. Each text is
//! TOML written here; its tree is built by hand with `TreeBuilder` over that text. The checks
//! against other tables run on the resolved profile, which for a file without `extends` is
//! the file itself (16.7).

use hbs_bench::fixtures::{dut_profile, role};
use hbs_bench::{
    DutProfile, Image, ImageFormat, Limit, LimitBinding, LimitLookup, Role, RoleLimit,
    UnguardedRef, Var, VarValue, decode_dut_layer, decode_dut_profile,
};
use hbs_schema::fixtures::{
    TreeBuilder, TreeItem, amps, decimal, millis, name, type_name, unit, volts,
};
use hbs_schema::{
    AddressRange, Decoded, Digest, Layer, Quantity, Spanned, Tree, TreeEntry, TreeKind, TreeTable,
    TreeValue, UnitTable,
};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, condition_of, integer, quantity, reading};

use crate::support::{assert_findings, cut, error, nth, only, prefix, range};

const HEAD: &str = "schema = 1\nname = \"b\"\nsim = \"b.sim.toml\"\n";

fn decode(tree: &Tree) -> Decoded<DutProfile> {
    decode_dut_profile(tree, &UnitTable::product(), None)
}

/// `schema`, `name` and `sim` of a profile named `b`, the start of every text here.
fn head<'a>(fixture: &'a str, text: &'a str) -> TreeBuilder<'a> {
    TreeBuilder::new(fixture, text)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text("b"))
        .pair("sim", TreeItem::text("b.sim.toml"))
}

fn texts(values: &[&str]) -> TreeItem {
    TreeItem::array(values.iter().map(|value| TreeItem::text(value)).collect())
}

/// `[rail.vbat]` of `board_a` after the head, and the `supply` role `main` that feeds it.
const VBAT_MAIN: &str = "[rail.vbat]\nnominal = \"12 V\"\nmin = \"6 V\"\nmax = \"16 V\"\nmax_current = \"3 A\"\n\n[role.main]\ntype = \"supply\"\nfeeds = \"vbat\"\n";

fn vbat_main(builder: TreeBuilder<'_>) -> TreeBuilder<'_> {
    builder
        .header(&["rail", "vbat"])
        .pair("nominal", TreeItem::text("12 V"))
        .pair("min", TreeItem::text("6 V"))
        .pair("max", TreeItem::text("16 V"))
        .pair("max_current", TreeItem::text("3 A"))
        .header(&["role", "main"])
        .pair("type", TreeItem::text("supply"))
        .pair("feeds", TreeItem::text("vbat"))
}

/// The profile `b` with the rail and role of [`VBAT_MAIN`], and the model `b.sim.toml` whose
/// range in a text that starts with [`HEAD`] is `28..40`.
fn profile_b() -> DutProfile {
    DutProfile {
        sim: Some(Spanned {
            value: "b.sim.toml".to_owned(),
            range: range(28, 40),
        }),
        ..dut_profile(
            name("b"),
            vec![hbs_bench::Rail {
                name: name("vbat"),
                nominal: volts(12, 0),
                min: volts(6, 0),
                max: volts(16, 0),
                max_current: amps(3, 0),
            }],
            vec![Role {
                feeds: Some(name("vbat")),
                ..role(name("main"), type_name("supply"), Vec::new())
            }],
        )
    }
}

/// The value of a decode that gives no finding.
fn clean(decoded: Decoded<DutProfile>) -> DutProfile {
    assert!(
        decoded.diagnostics.is_empty(),
        "findings: {:#?}",
        decoded.diagnostics
    );
    decoded.value.unwrap_or_else(|| panic!("no profile"))
}

/// A text of the head, `lines` and [`VBAT_MAIN`], with its tree: `declare` declares `lines`.
fn with_main(
    fixture: &'static str,
    lines: &str,
    declare: impl FnOnce(TreeBuilder<'_>) -> TreeBuilder<'_>,
) -> (String, Decoded<DutProfile>) {
    let text = format!("{HEAD}{lines}\n{VBAT_MAIN}");
    let tree = vbat_main(declare(head(fixture, &text))).finish();
    let decoded = decode(&tree);
    (text, decoded)
}

// ---- 16.1 the root ----

/// `extends` is a name, kept by the layer with the range of its value; a text that is no
/// name is `name-invalid` and a value of another kind `value-type`.
#[test]
fn extends_is_a_name_kept_by_the_layer() {
    let units = UnitTable::product();
    let text = format!("{HEAD}extends = \"base\"\n");
    let tree = head("extends", &text)
        .pair("extends", TreeItem::text("base"))
        .finish();
    let layer = decode_dut_layer(&tree, &units, Some("b"));
    assert!(layer.diagnostics.is_empty(), "{:?}", layer.diagnostics);
    let layer = layer.value.expect("a layer");
    assert_eq!(
        layer.extends(),
        Some(&Spanned {
            value: name("base"),
            range: only(&text, "\"base\""),
        })
    );
    for (written, item, kind, layer_of) in [
        (
            "\"a b\"",
            TreeItem::text("a b"),
            "name-invalid",
            Layer::Syntax,
        ),
        ("1", TreeItem::integer(1), "value-type", Layer::Structure),
    ] {
        let text = format!("{HEAD}extends = {written}\n");
        let tree = head("extends_refused", &text)
            .pair("extends", item)
            .finish();
        let decoded = decode_dut_layer(&tree, &units, None);
        assert!(decoded.value.is_none());
        let at = range(HEAD.len() + "extends = ".len(), text.len() - 1);
        assert_findings(&decoded.diagnostics, &[error(kind, layer_of, at)]);
    }
}

/// `procedures` is kept as written with the range of its value; its form as a path is the
/// caller's to look at.
#[test]
fn procedures_is_kept_as_written() {
    let (text, decoded) = with_main("procedures", "procedures = \"../procs/dut.hbt\"\n", |b| {
        b.pair("procedures", TreeItem::text("../procs/dut.hbt"))
    });
    assert_eq!(
        clean(decoded),
        DutProfile {
            procedures: Some(Spanned {
                value: "../procs/dut.hbt".to_owned(),
                range: only(&text, "\"../procs/dut.hbt\""),
            }),
            ..profile_b()
        }
    );
}

/// `features` are names in file order, each once: a repeat is `member-duplicate` on the later
/// element.
#[test]
fn features_are_names_each_once() {
    let (_, decoded) = with_main("features", "features = [\"sleep\", \"wake\"]\n", |b| {
        b.pair("features", texts(&["sleep", "wake"]))
    });
    assert_eq!(
        clean(decoded),
        DutProfile {
            features: vec![name("sleep"), name("wake")],
            ..profile_b()
        }
    );

    let (text, decoded) = with_main(
        "features_refused",
        "features = [\"sleep\", \"x-y\", \"sleep\", 3]\n",
        |b| {
            b.pair(
                "features",
                TreeItem::array(vec![
                    TreeItem::text("sleep"),
                    TreeItem::text("x-y"),
                    TreeItem::text("sleep"),
                    TreeItem::integer(3),
                ]),
            )
        },
    );
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error("name-invalid", Layer::Syntax, only(&text, "\"x-y\"")),
            error(
                "member-duplicate",
                Layer::Structure,
                nth(&text, "\"sleep\"", 2),
            ),
            error("value-type", Layer::Structure, cut(only(&text, "3]"), 1)),
        ],
    );
}

/// `safe_order` (plan 7.2, S2-N7 acceptance): absent is `None`; declared is the roles in the
/// order written; declared empty is refused with `safe-order-empty` on the value, so declared
/// and absent never look alike.
#[test]
fn safe_order_absent_declared_and_declared_empty() {
    let (_, absent) = with_main("safe_order_absent", "", |b| b);
    assert_eq!(clean(absent).safe_order, None);

    let lines = "safe_order = [\"aux\", \"main\"]\n";
    let text = format!("{HEAD}{lines}\n{VBAT_MAIN}\n[role.aux]\ntype = \"relay\"\n");
    let tree = vbat_main(head("safe_order", &text).pair("safe_order", texts(&["aux", "main"])))
        .header(&["role", "aux"])
        .pair("type", TreeItem::text("relay"))
        .finish();
    assert_eq!(
        clean(decode(&tree)).safe_order,
        Some(vec![name("aux"), name("main")])
    );

    let (text, empty) = with_main("safe_order_empty", "safe_order = []\n", |b| {
        b.pair("safe_order", texts(&[]))
    });
    assert!(empty.value.is_none());
    assert_findings(
        &empty.diagnostics,
        &[error(
            "safe-order-empty",
            Layer::Structure,
            only(&text, "[]"),
        )],
    );
}

/// The elements of `safe_order` are names of roles of the profile, each once.
#[test]
fn safe_order_names_roles_of_the_profile_each_once() {
    let (text, decoded) = with_main(
        "safe_order_refused",
        "safe_order = [\"main\", \"main\", \"nope\", \"a-b\"]\n",
        |b| b.pair("safe_order", texts(&["main", "main", "nope", "a-b"])),
    );
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error(
                "member-duplicate",
                Layer::Structure,
                nth(&text, "\"main\"", 2),
            ),
            error("role-unknown", Layer::Binding, only(&text, "\"nope\"")),
            error("name-invalid", Layer::Syntax, only(&text, "\"a-b\"")),
        ],
    );
}

/// `pause_limit` and `idle_limit` are durations above zero.
#[test]
fn pause_and_idle_limits_are_durations_above_zero() {
    let (_, decoded) = with_main(
        "limits_of_arming",
        "pause_limit = \"10 min\"\nidle_limit = \"500 ms\"\n",
        |b| {
            b.pair("pause_limit", TreeItem::text("10 min"))
                .pair("idle_limit", TreeItem::text("500 ms"))
        },
    );
    let profile = clean(decoded);
    assert_eq!(
        profile.pause_limit,
        Some(Quantity {
            value: decimal(10, 0),
            unit: unit("min"),
        })
    );
    assert_eq!(profile.idle_limit, Some(millis(500, 0)));

    for (written, kind, layer) in [
        ("0 s", "value-out-of-range", Layer::Structure),
        ("-1 s", "value-out-of-range", Layer::Structure),
        ("5 V", "dimension-mismatch", Layer::Structure),
        ("5", "unit-missing", Layer::Syntax),
    ] {
        for key in ["pause_limit", "idle_limit"] {
            let (text, decoded) =
                with_main("limit_refused", &format!("{key} = \"{written}\"\n"), |b| {
                    b.pair(key, TreeItem::text(written))
                });
            assert!(decoded.value.is_none(), "{key} = {written}");
            assert_findings(
                &decoded.diagnostics,
                &[error(kind, layer, only(&text, &format!("\"{written}\"")))],
            );
        }
    }
}

/// `allow_unguarded`: `<role>.<verb>` or `<role>.<vendor>.<verb>`, each piece a name, the
/// role a role of the profile; no wildcard.
#[test]
fn allow_unguarded_names_a_role_a_verb_and_an_optional_vendor() {
    let (_, decoded) = with_main(
        "allow_unguarded",
        "allow_unguarded = [\"main.on\", \"main.acme.ramp\"]\n",
        |b| b.pair("allow_unguarded", texts(&["main.on", "main.acme.ramp"])),
    );
    assert_eq!(
        clean(decoded).allow_unguarded,
        vec![
            UnguardedRef {
                role: name("main"),
                vendor: None,
                verb: name("on"),
            },
            UnguardedRef {
                role: name("main"),
                vendor: Some(name("acme")),
                verb: name("ramp"),
            },
        ]
    );

    let refused = ["main", "main.*", "a.b.c.d", "main..on"];
    let written: Vec<String> = refused.iter().map(|one| format!("\"{one}\"")).collect();
    let lines = format!("allow_unguarded = [{}, \"nope.on\"]\n", written.join(", "));
    let (text, decoded) = with_main("allow_unguarded_refused", &lines, |b| {
        let mut items: Vec<&str> = refused.to_vec();
        items.push("nope.on");
        b.pair("allow_unguarded", texts(&items))
    });
    assert!(decoded.value.is_none());
    let mut expected: Vec<_> = written
        .iter()
        .map(|one| {
            error(
                "name-invalid",
                Layer::Syntax,
                cut(only(&text, &format!("{one},")), 1),
            )
        })
        .collect();
    expected.push(error(
        "role-unknown",
        Layer::Binding,
        only(&text, "\"nope.on\""),
    ));
    assert_findings(&decoded.diagnostics, &expected);
}

/// `[identify] check`: conditions whose left side is a reading of a role of the profile,
/// arguments included; their ranges are inside their own text. An empty `check` is no
/// identity check, as no `[identify]` (29, item 9).
#[test]
fn identify_checks_read_a_reading_of_a_role() {
    let checks = ["main.voltage >= 1 V", "main.read32 addr=0x10 == 1"];
    let lines = format!(
        "[identify]\ncheck = [\"{}\", \"{}\"]\n",
        checks[0], checks[1]
    );
    let (_, decoded) = with_main("identify", &lines, |b| {
        b.header(&["identify"]).pair("check", texts(&checks))
    });
    assert_eq!(
        clean(decoded).identify,
        vec![
            condition(
                checks[0],
                &["main", "voltage"],
                compare(CompareOp::Ge, quantity("1 V", 1, 0, "V")),
            ),
            condition_of(
                checks[1],
                reading(
                    &["main", "read32"],
                    vec![("addr", integer("0x10", 0x10, hbs_script::Radix::Hex))],
                ),
                compare(CompareOp::Eq, hbs_script::fixtures::number("1", 1, 0)),
            ),
        ]
    );

    let (_, empty) = with_main("identify_empty", "[identify]\ncheck = []\n", |b| {
        b.header(&["identify"]).pair("check", texts(&[]))
    });
    assert_eq!(clean(empty).identify, Vec::new());

    let refused = ["main.voltage >=", "output == on", "nope.state == on"];
    let lines = format!(
        "[identify]\ncheck = [\"{}\", \"{}\", \"{}\"]\nother = 1\n",
        refused[0], refused[1], refused[2]
    );
    let (text, decoded) = with_main("identify_refused", &lines, |b| {
        b.header(&["identify"])
            .pair("check", texts(&refused))
            .pair("other", TreeItem::integer(1))
    });
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error(
                "condition-invalid",
                Layer::Syntax,
                only(&text, "\"main.voltage >=\""),
            ),
            error(
                "operand-not-allowed",
                Layer::Structure,
                only(&text, "\"output == on\""),
            ),
            error(
                "role-unknown",
                Layer::Binding,
                only(&text, "\"nope.state == on\""),
            ),
            error("key-unknown", Layer::Structure, only(&text, "other")),
        ],
    );

    let (text, decoded) = with_main("identify_without_check", "[identify]\n", |b| {
        b.header(&["identify"])
    });
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[error(
            "key-missing",
            Layer::Structure,
            only(&text, "[identify]"),
        )],
    );
}

// ---- 16.3 [limit.<name>] ----

/// `max` is required, `min` optional and of the dimension of `max`; `min <= max`.
#[test]
fn a_named_limit_has_a_max_and_an_optional_min_of_its_dimension() {
    let lines = "[limit.ceiling]\nmax = \"20 V\"\n\n[limit.band]\nmin = \"1 A\"\nmax = \"2 A\"\n";
    let (_, decoded) = with_main("limits", lines, |b| {
        b.header(&["limit", "ceiling"])
            .pair("max", TreeItem::text("20 V"))
            .header(&["limit", "band"])
            .pair("min", TreeItem::text("1 A"))
            .pair("max", TreeItem::text("2 A"))
    });
    assert_eq!(
        clean(decoded).limits,
        vec![
            Limit {
                name: name("ceiling"),
                min: None,
                max: volts(20, 0),
            },
            Limit {
                name: name("band"),
                min: Some(amps(1, 0)),
                max: amps(2, 0),
            },
        ]
    );
}

#[test]
fn a_named_limit_has_the_findings_of_its_table() {
    let lines = "[limit.mixed]\nmin = \"1 A\"\nmax = \"2 V\"\n\n[limit.reversed]\nmin = \"3 V\"\nmax = \"2 V\"\n\n[limit.scales]\nmin = \"1 degC\"\nmax = \"300 K\"\n\n[limit.open]\nmin = \"1 V\"\nstep = \"1 V\"\n\n[limit.\"a-b\"]\nmax = \"1 V\"\n";
    let (text, decoded) = with_main("limits_refused", lines, |b| {
        b.header(&["limit", "mixed"])
            .pair("min", TreeItem::text("1 A"))
            .pair("max", TreeItem::text("2 V"))
            .header(&["limit", "reversed"])
            .pair("min", TreeItem::text("3 V"))
            .pair("max", TreeItem::text("2 V"))
            .header(&["limit", "scales"])
            .pair("min", TreeItem::text("1 degC"))
            .pair("max", TreeItem::text("300 K"))
            .header(&["limit", "open"])
            .pair("min", TreeItem::text("1 V"))
            .pair("step", TreeItem::text("1 V"))
            .header(&["limit", "\"a-b\""])
            .pair("max", TreeItem::text("1 V"))
    });
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error(
                "dimension-mismatch",
                Layer::Structure,
                only(&text, "\"1 A\""),
            ),
            error(
                "limit-order",
                Layer::Structure,
                only(&text, "[limit.reversed]"),
            ),
            // Two temperature scales have no exact order: the order is not shown.
            error(
                "limit-order",
                Layer::Structure,
                only(&text, "[limit.scales]"),
            ),
            error("key-unknown", Layer::Structure, only(&text, "step")),
            error("key-missing", Layer::Structure, only(&text, "[limit.open]")),
            error("name-invalid", Layer::Syntax, only(&text, "\"a-b\"")),
        ],
    );

    let text = format!("{HEAD}limit = {{ fan = 1 }}\n");
    let tree = head("limit_value", &text)
        .pair(
            "limit",
            TreeItem::inline(vec![("fan", TreeItem::integer(1))]),
        )
        .finish();
    let decoded = decode(&tree);
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[error(
            "value-type",
            Layer::Structure,
            cut(only(&text, "1 }"), 2),
        )],
    );
}

// ---- 16.5 [image] ----

/// An image is a path, or a table with `path`, `sha256` and `base`.
#[test]
fn an_image_is_a_path_or_a_table_with_a_digest_and_a_base() {
    let hex = "ab".repeat(32);
    let lines = format!(
        "[image]\napp = \"../build/app.elf\"\nraw = {{ path = \"raw.bin\", sha256 = \"sha256:{hex}\", base = 134217728 }}\n"
    );
    let (text, decoded) = with_main("images", &lines, |b| {
        b.header(&["image"])
            .pair("app", TreeItem::text("../build/app.elf"))
            .pair(
                "raw",
                TreeItem::inline(vec![
                    ("path", TreeItem::text("raw.bin")),
                    ("sha256", TreeItem::text(&format!("sha256:{hex}"))),
                    ("base", TreeItem::integer(0x0800_0000)),
                ]),
            )
    });
    let digest = Digest::new(&format!("sha256:{hex}")).expect("a digest");
    assert_eq!(
        clean(decoded).images,
        vec![
            Image {
                name: name("app"),
                path: Spanned {
                    value: "../build/app.elf".to_owned(),
                    range: only(&text, "\"../build/app.elf\""),
                },
                sha256: None,
                base: None,
                format: None,
            },
            Image {
                name: name("raw"),
                path: Spanned {
                    value: "raw.bin".to_owned(),
                    range: only(&text, "\"raw.bin\""),
                },
                sha256: Some(digest),
                base: Some(0x0800_0000),
                format: None,
            },
        ]
    );
}

#[test]
fn an_image_has_the_findings_of_its_form() {
    let lines = "[image]\nnopath = { base = 1 }\nshort = { path = \"a.bin\", sha256 = \"sha256:ab\" }\nbelow = { path = \"b.bin\", base = -1 }\nword = { path = \"c.bin\", base = \"1\" }\nmore = { path = \"d.bin\", size = 1 }\nnumber = 3\n\"x-y\" = \"e.bin\"\n";
    let (text, decoded) = with_main("images_refused", lines, |b| {
        b.header(&["image"])
            .pair(
                "nopath",
                TreeItem::inline(vec![("base", TreeItem::integer(1))]),
            )
            .pair(
                "short",
                TreeItem::inline(vec![
                    ("path", TreeItem::text("a.bin")),
                    ("sha256", TreeItem::text("sha256:ab")),
                ]),
            )
            .pair(
                "below",
                TreeItem::inline(vec![
                    ("path", TreeItem::text("b.bin")),
                    ("base", TreeItem::integer(-1)),
                ]),
            )
            .pair(
                "word",
                TreeItem::inline(vec![
                    ("path", TreeItem::text("c.bin")),
                    ("base", TreeItem::text("1")),
                ]),
            )
            .pair(
                "more",
                TreeItem::inline(vec![
                    ("path", TreeItem::text("d.bin")),
                    ("size", TreeItem::integer(1)),
                ]),
            )
            .pair("number", TreeItem::integer(3))
            .pair("\"x-y\"", TreeItem::text("e.bin"))
    });
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error("key-missing", Layer::Structure, only(&text, "{ base = 1 }")),
            error(
                "digest-invalid",
                Layer::Syntax,
                only(&text, "\"sha256:ab\""),
            ),
            error("value-out-of-range", Layer::Structure, only(&text, "-1")),
            error("value-type", Layer::Structure, only(&text, "\"1\"")),
            error("key-unknown", Layer::Structure, only(&text, "size")),
            error("value-type", Layer::Structure, cut(only(&text, "3\n"), 1)),
            error("name-invalid", Layer::Syntax, only(&text, "\"x-y\"")),
        ],
    );
}

/// The table form declares a format with `format`: `elf`, `ihex` or `binary` (31.5). Without
/// it, and in the path form, the entry declares none and none is filled in. `base` stays its
/// own key: the decoder does not hold it against the format.
#[test]
fn an_image_declares_its_format_by_one_of_three_words() {
    let lines = "[image]
exe = { path = \"a.elf\", format = \"elf\" }
hex = { path = \"a.hex\", format = \"ihex\" }
raw = { path = \"a.bin\", format = \"binary\", base = 134217728 }
bare = { path = \"b.bin\", format = \"binary\" }
plain = { path = \"b.elf\" }
written = \"c.elf\"
";
    let (_, decoded) = with_main("image_formats", lines, |b| {
        b.header(&["image"])
            .pair(
                "exe",
                TreeItem::inline(vec![
                    ("path", TreeItem::text("a.elf")),
                    ("format", TreeItem::text("elf")),
                ]),
            )
            .pair(
                "hex",
                TreeItem::inline(vec![
                    ("path", TreeItem::text("a.hex")),
                    ("format", TreeItem::text("ihex")),
                ]),
            )
            .pair(
                "raw",
                TreeItem::inline(vec![
                    ("path", TreeItem::text("a.bin")),
                    ("format", TreeItem::text("binary")),
                    ("base", TreeItem::integer(0x0800_0000)),
                ]),
            )
            .pair(
                "bare",
                TreeItem::inline(vec![
                    ("path", TreeItem::text("b.bin")),
                    ("format", TreeItem::text("binary")),
                ]),
            )
            .pair(
                "plain",
                TreeItem::inline(vec![("path", TreeItem::text("b.elf"))]),
            )
            .pair("written", TreeItem::text("c.elf"))
    });
    let read: Vec<(String, Option<ImageFormat>, Option<u64>)> = clean(decoded)
        .images
        .into_iter()
        .map(|image| (image.name.as_str().to_owned(), image.format, image.base))
        .collect();
    assert_eq!(
        read,
        vec![
            ("exe".to_owned(), Some(ImageFormat::Elf), None),
            ("hex".to_owned(), Some(ImageFormat::IntelHex), None),
            (
                "raw".to_owned(),
                Some(ImageFormat::Binary),
                Some(0x0800_0000)
            ),
            ("bare".to_owned(), Some(ImageFormat::Binary), None),
            ("plain".to_owned(), None, None),
            ("written".to_owned(), None, None),
        ]
    );
}

/// A format word is one of the three in this letter case, as a string: another word is
/// `word-unknown` on the value, another kind `value-type`, and the entry gives no value.
#[test]
fn an_image_format_of_another_word_or_kind_is_refused() {
    let lines = "[image]
upper = { path = \"a.elf\", format = \"ELF\" }
short = { path = \"a.hex\", format = \"hex\" }
space = { path = \"a.bin\", format = \"binary \" }
number = { path = \"b.bin\", format = 1 }
";
    let (text, decoded) = with_main("image_formats_refused", lines, |b| {
        b.header(&["image"])
            .pair(
                "upper",
                TreeItem::inline(vec![
                    ("path", TreeItem::text("a.elf")),
                    ("format", TreeItem::text("ELF")),
                ]),
            )
            .pair(
                "short",
                TreeItem::inline(vec![
                    ("path", TreeItem::text("a.hex")),
                    ("format", TreeItem::text("hex")),
                ]),
            )
            .pair(
                "space",
                TreeItem::inline(vec![
                    ("path", TreeItem::text("a.bin")),
                    ("format", TreeItem::text("binary ")),
                ]),
            )
            .pair(
                "number",
                TreeItem::inline(vec![
                    ("path", TreeItem::text("b.bin")),
                    ("format", TreeItem::integer(1)),
                ]),
            )
    });
    assert!(decoded.value.is_none());
    let number = only(&text, "format = 1 }");
    assert_findings(
        &decoded.diagnostics,
        &[
            error("word-unknown", Layer::Structure, only(&text, "\"ELF\"")),
            error("word-unknown", Layer::Structure, only(&text, "\"hex\"")),
            error("word-unknown", Layer::Structure, only(&text, "\"binary \"")),
            error(
                "value-type",
                Layer::Structure,
                range(number.start + 9, number.start + 10),
            ),
        ],
    );
}

/// The three words and the formats they declare, both ways.
#[test]
fn every_format_word_reads_back_as_its_format() {
    for (word, format) in [
        ("elf", ImageFormat::Elf),
        ("ihex", ImageFormat::IntelHex),
        ("binary", ImageFormat::Binary),
    ] {
        assert_eq!(ImageFormat::parse(word), Some(format));
        assert_eq!(format.as_str(), word);
    }
    for other in ["ELF", "hex", "bin", "raw", "intel_hex", " elf", ""] {
        assert_eq!(ImageFormat::parse(other), None, "{other:?}");
    }
}

// ---- 16.6 [var] ----

/// A variable's value is read by its TOML kind; a quantity is written `{ quantity = ".." }`
/// and a string is text, also when it spells a quantity.
#[test]
fn a_variable_is_read_by_its_kind() {
    let lines =
        "[var]\nbanner = \"5 V\"\ncount = 0x10\nready = true\nlevel = { quantity = \"5 V\" }\n";
    let (_, decoded) = with_main("vars", lines, |b| {
        b.header(&["var"])
            .pair("banner", TreeItem::text("5 V"))
            .pair("count", TreeItem::integer_as("0x10", 16))
            .pair("ready", TreeItem::boolean(true))
            .pair(
                "level",
                TreeItem::inline(vec![("quantity", TreeItem::text("5 V"))]),
            )
    });
    assert_eq!(
        clean(decoded).vars,
        vec![
            Var {
                name: name("banner"),
                value: VarValue::Text("5 V".to_owned()),
            },
            Var {
                name: name("count"),
                value: VarValue::Int(16),
            },
            Var {
                name: name("ready"),
                value: VarValue::Bool(true),
            },
            Var {
                name: name("level"),
                value: VarValue::Quantity(volts(5, 0)),
            },
        ]
    );
}

#[test]
fn a_variable_has_the_findings_of_its_form() {
    let lines = "[var]\nratio = 1.5\nlist = [1]\nempty = {}\nmore = { quantity = \"5 V\", unit = \"V\" }\nbare = { quantity = \"5\" }\n";
    let (text, decoded) = with_main("vars_refused", lines, |b| {
        b.header(&["var"])
            .pair("ratio", TreeItem::other("1.5"))
            .pair("list", TreeItem::array(vec![TreeItem::integer(1)]))
            .pair("empty", TreeItem::inline(Vec::new()))
            .pair(
                "more",
                TreeItem::inline(vec![
                    ("quantity", TreeItem::text("5 V")),
                    ("unit", TreeItem::text("V")),
                ]),
            )
            .pair(
                "bare",
                TreeItem::inline(vec![("quantity", TreeItem::text("5"))]),
            )
    });
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error("value-type", Layer::Structure, only(&text, "1.5")),
            error("value-type", Layer::Structure, only(&text, "[1]")),
            error("key-missing", Layer::Structure, only(&text, "{}")),
            error("key-unknown", Layer::Structure, only(&text, "unit")),
            error("unit-missing", Layer::Syntax, only(&text, "\"5\"")),
        ],
    );
}

// ---- 16.2 [role.<name>] ----

/// `switches` names a rail of the profile and binds no limit; `safe` is a word kept with its
/// range.
#[test]
fn a_role_switches_a_rail_and_keeps_its_safe_word() {
    let lines = "[role.ign]\ntype = \"relay\"\nswitches = \"vbat\"\nsafe = \"open\"\n";
    let (text, decoded) = with_main("switches", lines, |b| {
        b.header(&["role", "ign"])
            .pair("type", TreeItem::text("relay"))
            .pair("switches", TreeItem::text("vbat"))
            .pair("safe", TreeItem::text("open"))
    });
    let profile = clean(decoded);
    let ign = Role {
        switches: Some(name("vbat")),
        safe: Some(Spanned {
            value: name("open"),
            range: only(&text, "\"open\""),
        }),
        ..role(name("ign"), type_name("relay"), Vec::new())
    };
    assert_eq!(profile.roles[0], ign);
    assert_eq!(
        profile.limit(&name("ign"), &name("voltage")),
        LimitLookup::Unbound
    );

    let lines = "[role.ign]\ntype = \"relay\"\nswitches = \"vaux\"\nsafe = \"o-pen\"\n";
    let (text, decoded) = with_main("switches_refused", lines, |b| {
        b.header(&["role", "ign"])
            .pair("type", TreeItem::text("relay"))
            .pair("switches", TreeItem::text("vaux"))
            .pair("safe", TreeItem::text("o-pen"))
    });
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error("rail-unknown", Layer::Binding, only(&text, "\"vaux\"")),
            error("name-invalid", Layer::Syntax, only(&text, "\"o-pen\"")),
        ],
    );
}

/// `flash_regions`: `0x<hex> .. 0x<hex>`, one space on each side of `..`, 1 to 16 digits of
/// either case; both ends included; overlaps kept as written.
#[test]
fn flash_regions_are_hexadecimal_ranges_kept_as_written() {
    let regions = [
        "0x0 .. 0xF",
        "0x08000000 .. 0x080fffff",
        "0x10 .. 0x20",
        "0x15 .. 0x18",
        "0xFFFFFFFFFFFFFFFF .. 0xFFFFFFFFFFFFFFFF",
    ];
    let lines = format!(
        "[role.probe]\ntype = \"debugger\"\nflash_regions = [{}]\n",
        regions
            .iter()
            .map(|one| format!("\"{one}\""))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let (_, decoded) = with_main("flash_regions", &lines, |b| {
        b.header(&["role", "probe"])
            .pair("type", TreeItem::text("debugger"))
            .pair("flash_regions", texts(&regions))
    });
    let span = |first: u64, last: u64| AddressRange { first, last };
    assert_eq!(
        clean(decoded).roles[0].flash_regions,
        vec![
            span(0, 0xF),
            span(0x0800_0000, 0x080F_FFFF),
            span(0x10, 0x20),
            span(0x15, 0x18),
            span(u64::MAX, u64::MAX),
        ]
    );
}

#[test]
fn a_flash_region_of_another_form_or_order_is_refused() {
    let malformed = [
        "0x0..0xF",
        "0X0 .. 0xF",
        "0x .. 0x1",
        "0x00000000000000000 .. 0x1",
        "0x0  ..  0x1",
        "8 .. 9",
        "0x0 .. 0xG",
        "0x0 .. 0x1 .. 0x2",
    ];
    let mut written: Vec<String> = malformed.iter().map(|one| format!("\"{one}\"")).collect();
    written.push("\"0x2 .. 0x1\"".to_owned());
    let lines = format!(
        "[role.probe]\ntype = \"debugger\"\nflash_regions = [{}, 3]\n",
        written.join(", ")
    );
    let (text, decoded) = with_main("flash_regions_refused", &lines, |b| {
        let mut items: Vec<TreeItem> = malformed.iter().map(|one| TreeItem::text(one)).collect();
        items.push(TreeItem::text("0x2 .. 0x1"));
        items.push(TreeItem::integer(3));
        b.header(&["role", "probe"])
            .pair("type", TreeItem::text("debugger"))
            .pair("flash_regions", TreeItem::array(items))
    });
    assert!(decoded.value.is_none());
    let mut expected: Vec<_> = written[..malformed.len()]
        .iter()
        .map(|one| {
            error(
                "address-range-invalid",
                Layer::Syntax,
                cut(only(&text, &format!("{one},")), 1),
            )
        })
        .collect();
    expected.push(error(
        "address-range-order",
        Layer::Structure,
        only(&text, "\"0x2 .. 0x1\""),
    ));
    expected.push(error(
        "value-type",
        Layer::Structure,
        cut(only(&text, "3]"), 1),
    ));
    assert_findings(&decoded.diagnostics, &expected);
}

/// `[role.<r>.limits]` binds a limit kind to a named limit of the profile (OD-10 (a)). A
/// limit the profile does not have is `limit-unknown`; a `voltage` or `current` entry of a
/// role with `feeds` is `limit-binding-conflict`, never a precedence (FB-8).
#[test]
fn a_role_binds_limit_kinds_to_named_limits() {
    let lines = "[limit.ceiling]\nmin = \"1 V\"\nmax = \"20 V\"\n\n[role.aux]\ntype = \"supply\"\n[role.aux.limits]\nvoltage = \"ceiling\"\nspeed = \"ceiling\"\n";
    let (_, decoded) = with_main("role_limits", lines, |b| {
        b.header(&["limit", "ceiling"])
            .pair("min", TreeItem::text("1 V"))
            .pair("max", TreeItem::text("20 V"))
            .header(&["role", "aux"])
            .pair("type", TreeItem::text("supply"))
            .header(&["role", "aux", "limits"])
            .pair("voltage", TreeItem::text("ceiling"))
            .pair("speed", TreeItem::text("ceiling"))
    });
    let profile = clean(decoded);
    assert_eq!(
        profile.roles[0].limits,
        vec![
            RoleLimit {
                kind: name("voltage"),
                limit: name("ceiling"),
            },
            RoleLimit {
                kind: name("speed"),
                limit: name("ceiling"),
            },
        ]
    );
    assert_eq!(
        profile.limit(&name("aux"), &name("voltage")),
        LimitLookup::Bound(LimitBinding {
            kind: name("voltage"),
            min: Some(volts(1, 0)),
            max: volts(20, 0),
            origin: "limit.ceiling.max".to_owned(),
            min_origin: Some("limit.ceiling.min".to_owned()),
        })
    );
}

#[test]
fn a_role_limit_entry_has_the_findings_of_its_binding() {
    let lines = "[limit.ceiling]\nmax = \"20 V\"\n\n[role.aux]\ntype = \"supply\"\nfeeds = \"vbat\"\n[role.aux.limits]\nvoltage = \"ceiling\"\ncurrent = \"floor\"\nspeed = \"ceiling\"\n\"x-y\" = \"ceiling\"\ntemp = 3\nnoise = \"n-1\"\n";
    let (text, decoded) = with_main("role_limits_refused", lines, |b| {
        b.header(&["limit", "ceiling"])
            .pair("max", TreeItem::text("20 V"))
            .header(&["role", "aux"])
            .pair("type", TreeItem::text("supply"))
            .pair("feeds", TreeItem::text("vbat"))
            .header(&["role", "aux", "limits"])
            .pair("voltage", TreeItem::text("ceiling"))
            .pair("current", TreeItem::text("floor"))
            .pair("speed", TreeItem::text("ceiling"))
            .pair("\"x-y\"", TreeItem::text("ceiling"))
            .pair("temp", TreeItem::integer(3))
            .pair("noise", TreeItem::text("n-1"))
    });
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error(
                "limit-binding-conflict",
                Layer::Binding,
                nth(&text, "\"ceiling\"", 1),
            ),
            error("limit-unknown", Layer::Binding, only(&text, "\"floor\"")),
            error("name-invalid", Layer::Syntax, only(&text, "\"x-y\"")),
            error("value-type", Layer::Structure, cut(only(&text, "3\n"), 1)),
            error("name-invalid", Layer::Syntax, only(&text, "\"n-1\"")),
        ],
    );

    let lines = "[role.aux]\ntype = \"supply\"\nlimits = \"ceiling\"\n";
    let (text, decoded) = with_main("role_limits_value", lines, |b| {
        b.header(&["role", "aux"])
            .pair("type", TreeItem::text("supply"))
            .pair("limits", TreeItem::text("ceiling"))
    });
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[error(
            "value-type",
            Layer::Structure,
            only(&text, "\"ceiling\""),
        )],
    );
}

/// `[role.<r>.target]` is kept as the ranged table it is; no key of it is looked at here.
#[test]
fn a_role_target_is_kept_as_its_table() {
    let lines =
        "[role.uart]\ntype = \"console\"\n[role.uart.target]\nbaud = 115200\nparity = \"none\"\n";
    let (text, decoded) = with_main("target", lines, |b| {
        b.header(&["role", "uart"])
            .pair("type", TreeItem::text("console"))
            .header(&["role", "uart", "target"])
            .pair("baud", TreeItem::integer(115_200))
            .pair("parity", TreeItem::text("none"))
    });
    let entry = |key: &str, value: &str, kind: TreeKind| TreeEntry {
        key: key.to_owned(),
        key_range: prefix(only(&text, &format!("{key} =")), key.len()),
        value: TreeValue {
            range: only(&text, value),
            kind,
        },
    };
    assert_eq!(
        clean(decoded).roles[0].target,
        Some(TreeTable {
            range: only(&text, "[role.uart.target]"),
            entries: vec![
                entry("baud", "115200", TreeKind::Integer(115_200)),
                entry("parity", "\"none\"", TreeKind::Text("none".to_owned())),
            ],
        })
    );
}

/// A key no schema of the design knows is `key-unknown`, at the root and in a role.
#[test]
fn a_key_no_schema_knows_is_key_unknown() {
    let lines = "colour = \"red\"\n\n[role.aux]\ntype = \"relay\"\nshade = \"blue\"\n";
    let (text, decoded) = with_main("unknown", lines, |b| {
        b.pair("colour", TreeItem::text("red"))
            .header(&["role", "aux"])
            .pair("type", TreeItem::text("relay"))
            .pair("shade", TreeItem::text("blue"))
    });
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error("key-unknown", Layer::Structure, only(&text, "colour")),
            error("key-unknown", Layer::Structure, only(&text, "shade")),
        ],
    );
}
