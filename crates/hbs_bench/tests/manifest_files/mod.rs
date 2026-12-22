//! The pack manifest `pack.toml` (`hbs_bench.md` 24), row by row: the root keys, `[[driver]]`
//! with a descriptor or a program, `[[type]]`, both forms of `[[command]]`, the path rule and
//! `files`, the id rule, `[[unit]]`, and each finding with its kind, layer and range. Each text
//! is TOML written here; its tree is built by hand with `TreeBuilder` over that text.

use hbs_bench::{
    CodeCommandDecl, CommandEntry, DriverBody, DriverDecl, OutputKind, OutputSchema, PackManifest,
    ParamSchema, RunSpec, Version, VersionReq, decode_manifest,
};
use hbs_schema::fixtures::{TreeBuilder, TreeItem, name, type_id, type_name};
use hbs_schema::{Decoded, EffectClass, Layer, Origin, Spanned, Tree};
use hbs_text::ByteRange;

use crate::support::{assert_findings, cut, error, nth, only, prefix, whole};

fn texts(values: &[&str]) -> TreeItem {
    TreeItem::array(values.iter().map(|value| TreeItem::text(value)).collect())
}

fn inline(members: Vec<(&str, &str)>) -> TreeItem {
    TreeItem::inline(
        members
            .into_iter()
            .map(|(key, value)| (key, TreeItem::text(value)))
            .collect(),
    )
}

/// The root keys of a pack `id` whose `files` lists `files`, as the start of a text.
fn root_text(id: &str, files: &[&str]) -> String {
    let listed: Vec<String> = files.iter().map(|file| format!("\"{file}\"")).collect();
    format!(
        "id = \"{id}\"\nversion = \"1.2.3\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [{}]\n",
        listed.join(", ")
    )
}

fn root<'a>(builder: TreeBuilder<'a>, id: &str, files: &[&str]) -> TreeBuilder<'a> {
    builder
        .pair("id", TreeItem::text(id))
        .pair("version", TreeItem::text("1.2.3"))
        .pair("host_api", TreeItem::text("^1"))
        .pair("license", TreeItem::text("MIT"))
        .pair("files", texts(files))
}

/// A manifest of pack `id` listing `files`, then `rest`, with its tree: `declare` declares
/// `rest`.
fn manifest_of(
    fixture: &'static str,
    id: &str,
    files: &[&str],
    rest: &str,
    declare: impl FnOnce(TreeBuilder<'_>) -> TreeBuilder<'_>,
) -> (String, Tree) {
    let text = format!("{}{rest}", root_text(id, files));
    let tree = declare(root(TreeBuilder::new(fixture, &text), id, files)).finish();
    (text, tree)
}

fn clean(decoded: Decoded<PackManifest>) -> PackManifest {
    assert!(
        decoded.diagnostics.is_empty(),
        "findings: {:#?}",
        decoded.diagnostics
    );
    decoded.value.unwrap_or_else(|| panic!("no manifest"))
}

fn written(text: &str, value: &str) -> Spanned<String> {
    Spanned {
        value: value.to_owned(),
        range: only(text, &format!("\"{value}\"")),
    }
}

fn written_nth(text: &str, value: &str, nth_one: usize) -> Spanned<String> {
    Spanned {
        value: value.to_owned(),
        range: nth(text, &format!("\"{value}\""), nth_one),
    }
}

const FILES: [&str; 5] = [
    "pack.toml",
    "drv.driver.toml",
    "bin/adapter.exe",
    "types/x.type.toml",
    "commands/x.hbt",
];

/// Every key of the design: three drivers (a descriptor with its schemas, a program, an
/// interpreter), a type file, a group command and the code command of design 14.
#[test]
fn a_manifest_decodes_every_declaration() {
    let rest = "\n[[driver]]\nid = \"acme.desc\"\nimplements = [\"relay@1\", \"acme.fan@2\"]\ngroups = [\"readback\"]\ntransports = [\"serial\", \"tcp\"]\nopen_effects = [\"control_lines\"]\nidentify = \"none\"\ndescriptor = \"drv.driver.toml\"\nsettings = { baud = { type = \"int\", range = \"1200 .. 115200\", default = \"9600\" } }\ntarget = { cpu = { type = \"text\" } }\n\n[[driver]]\nid = \"acme.exe\"\nrun = { program = \"bin/adapter.exe\" }\n\n[[driver]]\nid = \"acme.py\"\nrun = { interpreter = \"python\", args = [\"adapter.py\", \"-v\"] }\n\n[[type]]\nfile = \"types/x.type.toml\"\n\n[[command]]\nid = \"acme.power_up@1\"\nfile = \"commands/x.hbt\"\n\n[[command]]\nid = \"acme.adc_read@1\"\nrun = { interpreter = \"python\", args = [\"adc.py\"] }\nparams = { ch = { type = \"int\", range = \"0 .. 7\" } }\noutputs = { value = { unit = \"V\", origin = \"measured\", class = \"level\" } }\nroles = { uart = \"console\" }\neffects = [\"stimulate\"]\nsim = \"host_only\"\n";
    let (text, tree) = manifest_of("every_key", "acme.tools", &FILES, rest, |b| {
        b.array_header(&["driver"])
            .pair("id", TreeItem::text("acme.desc"))
            .pair("implements", texts(&["relay@1", "acme.fan@2"]))
            .pair("groups", texts(&["readback"]))
            .pair("transports", texts(&["serial", "tcp"]))
            .pair("open_effects", texts(&["control_lines"]))
            .pair("identify", TreeItem::text("none"))
            .pair("descriptor", TreeItem::text("drv.driver.toml"))
            .pair(
                "settings",
                TreeItem::inline(vec![(
                    "baud",
                    inline(vec![
                        ("type", "int"),
                        ("range", "1200 .. 115200"),
                        ("default", "9600"),
                    ]),
                )]),
            )
            .pair(
                "target",
                TreeItem::inline(vec![("cpu", inline(vec![("type", "text")]))]),
            )
            .array_header(&["driver"])
            .pair("id", TreeItem::text("acme.exe"))
            .pair("run", inline(vec![("program", "bin/adapter.exe")]))
            .array_header(&["driver"])
            .pair("id", TreeItem::text("acme.py"))
            .pair(
                "run",
                TreeItem::inline(vec![
                    ("interpreter", TreeItem::text("python")),
                    ("args", texts(&["adapter.py", "-v"])),
                ]),
            )
            .array_header(&["type"])
            .pair("file", TreeItem::text("types/x.type.toml"))
            .array_header(&["command"])
            .pair("id", TreeItem::text("acme.power_up@1"))
            .pair("file", TreeItem::text("commands/x.hbt"))
            .array_header(&["command"])
            .pair("id", TreeItem::text("acme.adc_read@1"))
            .pair(
                "run",
                TreeItem::inline(vec![
                    ("interpreter", TreeItem::text("python")),
                    ("args", texts(&["adc.py"])),
                ]),
            )
            .pair(
                "params",
                TreeItem::inline(vec![(
                    "ch",
                    inline(vec![("type", "int"), ("range", "0 .. 7")]),
                )]),
            )
            .pair(
                "outputs",
                TreeItem::inline(vec![(
                    "value",
                    inline(vec![
                        ("unit", "V"),
                        ("origin", "measured"),
                        ("class", "level"),
                    ]),
                )]),
            )
            .pair("roles", inline(vec![("uart", "console")]))
            .pair("effects", texts(&["stimulate"]))
            .pair("sim", TreeItem::text("host_only"))
    });
    let manifest = clean(decode_manifest(&tree, Some("acme.tools")));
    let plain_driver = |id: &str, body: DriverBody| DriverDecl {
        test_peer: None,
        id: type_name(id),
        implements: Vec::new(),
        groups: Vec::new(),
        transports: Vec::new(),
        settings: Vec::new(),
        target: Vec::new(),
        open_effects: Vec::new(),
        identify: None,
        body,
    };
    let python = |args: &[&str]| RunSpec::Interpreter {
        interpreter: name("python"),
        args: args.iter().map(|arg| (*arg).to_owned()).collect(),
    };
    let expected = PackManifest {
        id: type_name("acme.tools"),
        version: Version {
            major: 1,
            minor: 2,
            patch: 3,
        },
        host_api: VersionReq::Caret {
            major: 1,
            minor: None,
            patch: None,
        },
        license: "MIT".to_owned(),
        files: FILES
            .iter()
            .map(|file| written_nth(&text, file, 1))
            .collect(),
        drivers: vec![
            DriverDecl {
                implements: vec![type_id("relay", 1), type_id("acme.fan", 2)],
                groups: vec![name("readback")],
                transports: vec![name("serial"), name("tcp")],
                settings: vec![ParamSchema {
                    name: name("baud"),
                    type_word: written_nth(&text, "int", 1),
                    range: Some(written(&text, "1200 .. 115200")),
                    default: Some(written(&text, "9600")),
                }],
                target: vec![ParamSchema {
                    name: name("cpu"),
                    type_word: written(&text, "text"),
                    range: None,
                    default: None,
                }],
                open_effects: vec![name("control_lines")],
                identify: Some("none".to_owned()),
                ..plain_driver(
                    "acme.desc",
                    DriverBody::Descriptor(written_nth(&text, "drv.driver.toml", 2)),
                )
            },
            plain_driver(
                "acme.exe",
                DriverBody::Run(RunSpec::Program {
                    program: "bin/adapter.exe".to_owned(),
                }),
            ),
            plain_driver("acme.py", DriverBody::Run(python(&["adapter.py", "-v"]))),
        ],
        types: vec![written_nth(&text, "types/x.type.toml", 2)],
        commands: vec![
            CommandEntry::Group {
                id: written(&text, "acme.power_up@1"),
                file: written_nth(&text, "commands/x.hbt", 2),
            },
            CommandEntry::Code(CodeCommandDecl {
                id: written(&text, "acme.adc_read@1"),
                run: python(&["adc.py"]),
                params: vec![ParamSchema {
                    name: name("ch"),
                    type_word: written_nth(&text, "int", 2),
                    range: Some(written(&text, "0 .. 7")),
                    default: None,
                }],
                outputs: vec![OutputSchema {
                    name: name("value"),
                    kind: Some(OutputKind::Unit("V".to_owned())),
                    origin: Origin::Measured,
                    class: written(&text, "level"),
                }],
                roles: vec![(name("uart"), type_name("console"))],
                effects: vec![EffectClass::Stimulate],
                sim_host_only: true,
            }),
        ],
        command_vectors: None,
        command_set: None,
    };
    assert_eq!(manifest, expected);
}

/// The five root keys are required (there is no `schema`: 29 item 15); `id` is a type name
/// form and the folder's name; `version` and `host_api` are read by the version rules;
/// `[[unit]]` is not taken in stage 2.
#[test]
fn the_root_has_the_findings_of_its_keys() {
    let text = "schema = 1\n\n[[unit]]\nsymbol = \"rpm\"\n";
    let tree = TreeBuilder::new("root_missing", text)
        .pair("schema", TreeItem::integer(1))
        .array_header(&["unit"])
        .pair("symbol", TreeItem::text("rpm"))
        .finish();
    let decoded = decode_manifest(&tree, None);
    assert!(decoded.value.is_none());
    let missing = error("key-missing", Layer::Structure, whole(text));
    let mut expected = vec![missing; 5];
    expected.push(error("key-unknown", Layer::Structure, only(text, "schema")));
    expected.push(error(
        "unit-in-manifest",
        Layer::Structure,
        only(text, "unit"),
    ));
    assert_findings(&decoded.diagnostics, &expected);

    let text = "id = \"acme..x\"\nversion = \"1.0\"\nhost_api = \"1.2.3\"\nlicense = 3\nfiles = [\"pack.toml\"]\n";
    let tree = TreeBuilder::new("root_refused", text)
        .pair("id", TreeItem::text("acme..x"))
        .pair("version", TreeItem::text("1.0"))
        .pair("host_api", TreeItem::text("1.2.3"))
        .pair("license", TreeItem::integer(3))
        .pair("files", texts(&["pack.toml"]))
        .finish();
    let decoded = decode_manifest(&tree, None);
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error("name-invalid", Layer::Syntax, only(text, "\"acme..x\"")),
            error("version-invalid", Layer::Syntax, only(text, "\"1.0\"")),
            error("version-invalid", Layer::Syntax, only(text, "\"1.2.3\"")),
            error("value-type", Layer::Structure, cut(only(text, "3\n"), 1)),
        ],
    );

    let (text, tree) = manifest_of("folder", "acme.tools", &["pack.toml"], "", |b| b);
    let decoded = decode_manifest(&tree, Some("acme.other"));
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[error(
            "name-mismatch",
            Layer::Binding,
            only(&text, "\"acme.tools\""),
        )],
    );
}

/// Every path is relative to the pack folder with `/`: no `..` segment, drive, `:`, leading
/// `/`, `\` or empty segment (`path-form`). Every path the manifest declares is listed in
/// `files`, and `files` lists `pack.toml` (`file-not-listed`).
#[test]
fn paths_keep_the_path_rule_and_are_listed() {
    let bad = [
        "../x",
        "/x",
        "C:/x",
        "bin\\\\adapter.exe",
        "a//b",
        "",
        "a/",
        "a/../b",
    ];
    let bad_values = [
        "../x",
        "/x",
        "C:/x",
        "bin\\adapter.exe",
        "a//b",
        "",
        "a/",
        "a/../b",
    ];
    let listed: Vec<String> = bad.iter().map(|path| format!("\"{path}\"")).collect();
    let text = format!(
        "id = \"acme.x\"\nversion = \"1.0.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [{}]\n",
        listed.join(", ")
    );
    let files = TreeItem::array(
        bad.iter()
            .zip(bad_values)
            .map(|(written_as, value)| TreeItem::text_as(&format!("\"{written_as}\""), value))
            .collect(),
    );
    let tree = TreeBuilder::new("paths", &text)
        .pair("id", TreeItem::text("acme.x"))
        .pair("version", TreeItem::text("1.0.0"))
        .pair("host_api", TreeItem::text("^1"))
        .pair("license", TreeItem::text("MIT"))
        .pair("files", files)
        .finish();
    let decoded = decode_manifest(&tree, None);
    assert!(decoded.value.is_none());
    let files_at = only(&text, &format!("[{}]", listed.join(", ")));
    let mut expected: Vec<_> = listed
        .iter()
        .map(|path| {
            let at = only(&text, &format!("{path},")).start;
            error(
                "path-form",
                Layer::Syntax,
                ByteRange {
                    start: at,
                    end: at + path.len(),
                },
            )
        })
        .take(bad.len() - 1)
        .collect();
    let last = only(&text, &format!("{}]", listed[bad.len() - 1])).start;
    expected.push(error(
        "path-form",
        Layer::Syntax,
        ByteRange {
            start: last,
            end: last + listed[bad.len() - 1].len(),
        },
    ));
    expected.push(error("file-not-listed", Layer::Binding, files_at));
    assert_findings(&decoded.diagnostics, &expected);

    let rest = "\n[[driver]]\nid = \"acme.a\"\ndescriptor = \"a.driver.toml\"\n\n[[driver]]\nid = \"acme.b\"\nrun = { program = \"b.exe\" }\n\n[[type]]\nfile = \"c.type.toml\"\n\n[[command]]\nid = \"acme.d@1\"\nfile = \"d.hbt\"\n\n[[command]]\nid = \"acme.e@1\"\nrun = { program = \"bin\\\\e.exe\" }\n";
    let (text, tree) = manifest_of("not_listed", "acme.x", &["pack.toml"], rest, |b| {
        b.array_header(&["driver"])
            .pair("id", TreeItem::text("acme.a"))
            .pair("descriptor", TreeItem::text("a.driver.toml"))
            .array_header(&["driver"])
            .pair("id", TreeItem::text("acme.b"))
            .pair("run", inline(vec![("program", "b.exe")]))
            .array_header(&["type"])
            .pair("file", TreeItem::text("c.type.toml"))
            .array_header(&["command"])
            .pair("id", TreeItem::text("acme.d@1"))
            .pair("file", TreeItem::text("d.hbt"))
            .array_header(&["command"])
            .pair("id", TreeItem::text("acme.e@1"))
            .pair(
                "run",
                TreeItem::inline(vec![(
                    "program",
                    TreeItem::text_as("\"bin\\\\e.exe\"", "bin\\e.exe"),
                )]),
            )
    });
    let decoded = decode_manifest(&tree, None);
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error(
                "file-not-listed",
                Layer::Binding,
                only(&text, "\"a.driver.toml\""),
            ),
            error("file-not-listed", Layer::Binding, only(&text, "\"b.exe\"")),
            error(
                "file-not-listed",
                Layer::Binding,
                only(&text, "\"c.type.toml\""),
            ),
            error("file-not-listed", Layer::Binding, only(&text, "\"d.hbt\"")),
            error("path-form", Layer::Syntax, only(&text, "\"bin\\\\e.exe\"")),
        ],
    );
}

/// Every id a pack declares starts with the first segment of the pack id (`id-namespace`);
/// the pack `std` is exempt. A driver id is dot-qualified in every pack, `std` too; a command
/// id is `<name>@<major>`.
#[test]
fn ids_keep_the_pack_namespace() {
    let rest = "\n[[driver]]\nid = \"other.drv\"\ndescriptor = \"pack.toml\"\n\n[[driver]]\nid = \"drv\"\ndescriptor = \"pack.toml\"\n\n[[command]]\nid = \"other.cmd@1\"\nfile = \"pack.toml\"\n\n[[command]]\nid = \"cmd@1\"\nfile = \"pack.toml\"\n\n[[command]]\nid = \"acme.cmd\"\nfile = \"pack.toml\"\n\n[[command]]\nid = \"acme.ok@1\"\nfile = \"pack.toml\"\n";
    fn declare(b: TreeBuilder<'_>) -> TreeBuilder<'_> {
        b.array_header(&["driver"])
            .pair("id", TreeItem::text("other.drv"))
            .pair("descriptor", TreeItem::text("pack.toml"))
            .array_header(&["driver"])
            .pair("id", TreeItem::text("drv"))
            .pair("descriptor", TreeItem::text("pack.toml"))
            .array_header(&["command"])
            .pair("id", TreeItem::text("other.cmd@1"))
            .pair("file", TreeItem::text("pack.toml"))
            .array_header(&["command"])
            .pair("id", TreeItem::text("cmd@1"))
            .pair("file", TreeItem::text("pack.toml"))
            .array_header(&["command"])
            .pair("id", TreeItem::text("acme.cmd"))
            .pair("file", TreeItem::text("pack.toml"))
            .array_header(&["command"])
            .pair("id", TreeItem::text("acme.ok@1"))
            .pair("file", TreeItem::text("pack.toml"))
    }
    let (text, tree) = manifest_of("namespace", "acme.tools", &["pack.toml"], rest, declare);
    let decoded = decode_manifest(&tree, None);
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error("id-namespace", Layer::Binding, only(&text, "\"other.drv\"")),
            error("name-invalid", Layer::Syntax, only(&text, "\"drv\"")),
            error(
                "id-namespace",
                Layer::Binding,
                only(&text, "\"other.cmd@1\""),
            ),
            error("id-namespace", Layer::Binding, only(&text, "\"cmd@1\"")),
            error("name-invalid", Layer::Syntax, only(&text, "\"acme.cmd\"")),
        ],
    );

    // In the pack `std` the same ids are taken but the bare driver id.
    let (text, tree) = manifest_of("std_namespace", "std", &["pack.toml"], rest, declare);
    let decoded = decode_manifest(&tree, Some("std"));
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error("name-invalid", Layer::Syntax, only(&text, "\"drv\"")),
            error("name-invalid", Layer::Syntax, only(&text, "\"acme.cmd\"")),
        ],
    );

    // GEN-R-15: the exception is the pack whose id is exactly `std`. `std.extra` is of the
    // name space `std`: the ids of `other` and `acme` and the bare `cmd@1` are outside it.
    // Catches: the exception taken for every pack whose first segment is `std`.
    let (text, tree) = manifest_of("std_extra", "std.extra", &["pack.toml"], rest, declare);
    let decoded = decode_manifest(&tree, None);
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error("id-namespace", Layer::Binding, only(&text, "\"other.drv\"")),
            error("name-invalid", Layer::Syntax, only(&text, "\"drv\"")),
            error(
                "id-namespace",
                Layer::Binding,
                only(&text, "\"other.cmd@1\""),
            ),
            error("id-namespace", Layer::Binding, only(&text, "\"cmd@1\"")),
            error("name-invalid", Layer::Syntax, only(&text, "\"acme.cmd\"")),
            error("id-namespace", Layer::Binding, only(&text, "\"acme.ok@1\"")),
        ],
    );
}

/// A driver has exactly one of `descriptor` and `run`: neither is `key-missing` on its table,
/// both are `key-conflict` on the later key. `run` is a program or an interpreter: a key of
/// neither form is `key-unknown`, an empty table `value-type`. `implements` holds type ids;
/// a schema entry needs `type`.
#[test]
fn a_driver_has_the_findings_of_its_keys() {
    let rest = "\n[[driver]]\nid = \"acme.a\"\n\n[[driver]]\nid = \"acme.b\"\ndescriptor = \"pack.toml\"\nrun = { program = \"pack.toml\" }\n\n[[driver]]\nid = \"acme.c\"\nrun = {}\nimplements = [\"relay\"]\n\n[[driver]]\nid = \"acme.d\"\nrun = { program = \"pack.toml\", args = [\"x\"] }\nsettings = { baud = { range = \"1 .. 2\" } }\n\n[[driver]]\nid = \"acme.e\"\nrun = { binary = \"x\" }\ncolour = \"red\"\n";
    let (text, tree) = manifest_of("drivers_refused", "acme.x", &["pack.toml"], rest, |b| {
        b.array_header(&["driver"])
            .pair("id", TreeItem::text("acme.a"))
            .array_header(&["driver"])
            .pair("id", TreeItem::text("acme.b"))
            .pair("descriptor", TreeItem::text("pack.toml"))
            .pair("run", inline(vec![("program", "pack.toml")]))
            .array_header(&["driver"])
            .pair("id", TreeItem::text("acme.c"))
            .pair("run", TreeItem::inline(Vec::new()))
            .pair("implements", texts(&["relay"]))
            .array_header(&["driver"])
            .pair("id", TreeItem::text("acme.d"))
            .pair(
                "run",
                TreeItem::inline(vec![
                    ("program", TreeItem::text("pack.toml")),
                    ("args", texts(&["x"])),
                ]),
            )
            .pair(
                "settings",
                TreeItem::inline(vec![("baud", inline(vec![("range", "1 .. 2")]))]),
            )
            .array_header(&["driver"])
            .pair("id", TreeItem::text("acme.e"))
            .pair("run", inline(vec![("binary", "x")]))
            .pair("colour", TreeItem::text("red"))
    });
    let decoded = decode_manifest(&tree, None);
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error("key-missing", Layer::Structure, nth(&text, "[[driver]]", 1)),
            error(
                "key-conflict",
                Layer::Structure,
                prefix(
                    only(&text, "run = { program = \"pack.toml\" }"),
                    "run".len(),
                ),
            ),
            error("value-type", Layer::Structure, only(&text, "{}")),
            error("name-invalid", Layer::Syntax, only(&text, "\"relay\"")),
            error("key-unknown", Layer::Structure, only(&text, "args")),
            error(
                "key-missing",
                Layer::Structure,
                only(&text, "{ range = \"1 .. 2\" }"),
            ),
            error("key-unknown", Layer::Structure, only(&text, "binary")),
            error("key-unknown", Layer::Structure, only(&text, "colour")),
        ],
    );
}

/// A command is a group (`id`, `file`) or a code command (`id`, `run`, ...): `file` and `run`
/// together are `key-conflict` on the later key, neither is `key-missing`; a key of the other
/// form is `key-unknown`; `origin`, `effects` and `sim` take their closed words.
#[test]
fn a_command_has_the_findings_of_its_form() {
    let rest = "\n[[command]]\nid = \"acme.a@1\"\nfile = \"pack.toml\"\nrun = { program = \"pack.toml\" }\n\n[[command]]\nid = \"acme.b@1\"\n\n[[command]]\nid = \"acme.c@1\"\nfile = \"pack.toml\"\nparams = {}\n\n[[command]]\nid = \"acme.d@1\"\nrun = { program = \"pack.toml\" }\noutputs = { value = { origin = \"guessed\", class = \"level\" }, other = { unit = \"V\" } }\neffects = [\"observe\", \"explode\"]\nsim = \"device\"\nroles = { uart = \"console@1\" }\n";
    let (text, tree) = manifest_of("commands_refused", "acme.x", &["pack.toml"], rest, |b| {
        b.array_header(&["command"])
            .pair("id", TreeItem::text("acme.a@1"))
            .pair("file", TreeItem::text("pack.toml"))
            .pair("run", inline(vec![("program", "pack.toml")]))
            .array_header(&["command"])
            .pair("id", TreeItem::text("acme.b@1"))
            .array_header(&["command"])
            .pair("id", TreeItem::text("acme.c@1"))
            .pair("file", TreeItem::text("pack.toml"))
            .pair("params", TreeItem::inline(Vec::new()))
            .array_header(&["command"])
            .pair("id", TreeItem::text("acme.d@1"))
            .pair("run", inline(vec![("program", "pack.toml")]))
            .pair(
                "outputs",
                TreeItem::inline(vec![
                    (
                        "value",
                        inline(vec![("origin", "guessed"), ("class", "level")]),
                    ),
                    ("other", inline(vec![("unit", "V")])),
                ]),
            )
            .pair("effects", texts(&["observe", "explode"]))
            .pair("sim", TreeItem::text("device"))
            .pair("roles", inline(vec![("uart", "console@1")]))
    });
    let decoded = decode_manifest(&tree, None);
    assert!(decoded.value.is_none());
    let missing_output = error(
        "key-missing",
        Layer::Structure,
        only(&text, "{ unit = \"V\" }"),
    );
    assert_findings(
        &decoded.diagnostics,
        &[
            error(
                "key-conflict",
                Layer::Structure,
                prefix(nth(&text, "run = {", 1), "run".len()),
            ),
            error(
                "key-missing",
                Layer::Structure,
                nth(&text, "[[command]]", 2),
            ),
            error("key-unknown", Layer::Structure, only(&text, "params")),
            error("word-unknown", Layer::Structure, only(&text, "\"guessed\"")),
            missing_output.clone(),
            missing_output,
            error("word-unknown", Layer::Structure, only(&text, "\"explode\"")),
            error("word-unknown", Layer::Structure, only(&text, "\"device\"")),
            error("name-invalid", Layer::Syntax, only(&text, "\"console@1\"")),
        ],
    );
}

/// Contract change P2-C (`hbs_bench.md` 35, ADR 0059): an output says what it is by one of
/// `unit`, `type`, `like` and `like_unit` (or none, which the registry refuses), and its origin
/// may be `computed`; the root key `command_vectors` names a listed file of a pack with code
/// commands. The slips: a kind key read as another, a name of `like` kept as a text, the
/// computed origin refused, `command_vectors` dropped.
#[test]
fn the_widened_output_keys_and_the_command_vectors_decode() {
    let files = ["pack.toml", "bin/c.exe", "v.toml"];
    let rest = "command_vectors = \"v.toml\"\n\n[[command]]\nid = \"acme.c@1\"\nrun = { program = \"bin/c.exe\" }\noutputs = { a = { type = \"int\", origin = \"computed\", class = \"level\" }, b = { like = \"x\", origin = \"computed\", class = \"level\" }, c = { like_unit = \"u\", origin = \"computed\", class = \"level\" }, d = { origin = \"computed\", class = \"level\" } }\n";
    let kind = |key: &str, value: &str| {
        inline(vec![
            (key, value),
            ("origin", "computed"),
            ("class", "level"),
        ])
    };
    let (text, tree) = manifest_of("widened_outputs", "acme", &files, rest, |b| {
        b.pair("command_vectors", TreeItem::text("v.toml"))
            .array_header(&["command"])
            .pair("id", TreeItem::text("acme.c@1"))
            .pair("run", inline(vec![("program", "bin/c.exe")]))
            .pair(
                "outputs",
                TreeItem::inline(vec![
                    ("a", kind("type", "int")),
                    ("b", kind("like", "x")),
                    ("c", kind("like_unit", "u")),
                    (
                        "d",
                        inline(vec![("origin", "computed"), ("class", "level")]),
                    ),
                ]),
            )
    });
    let manifest = clean(decode_manifest(&tree, Some("acme")));
    assert_eq!(
        manifest.command_vectors,
        Some(written_nth(&text, "v.toml", 2))
    );
    let [CommandEntry::Code(code)] = manifest.commands.as_slice() else {
        panic!("one code command");
    };
    let spanned_name = |value: &str| Spanned {
        value: name(value),
        range: only(&text, &format!("\"{value}\"")),
    };
    let kinds: Vec<(&str, Option<OutputKind>, Origin)> = code
        .outputs
        .iter()
        .map(|output| (output.name.as_str(), output.kind.clone(), output.origin))
        .collect();
    assert_eq!(
        kinds,
        [
            (
                "a",
                Some(OutputKind::Type(written(&text, "int"))),
                Origin::Computed
            ),
            (
                "b",
                Some(OutputKind::Like(spanned_name("x"))),
                Origin::Computed
            ),
            (
                "c",
                Some(OutputKind::LikeUnit(spanned_name("u"))),
                Origin::Computed
            ),
            ("d", None, Origin::Computed),
        ]
    );
}

/// Two kind keys in one output are `key-conflict` on the later one (each later one), a `like`
/// that is no name is `name-invalid` on its value; `command_vectors` in a manifest without code
/// commands is `key-unknown` on the key, and its path, like every path, must be listed. The
/// slips: the first key of a conflict refused or the later one kept, a pack without code
/// commands that carries vectors.
#[test]
fn the_widened_keys_have_the_findings_of_their_rules() {
    let files = ["pack.toml", "bin/c.exe"];
    let rest = "command_vectors = \"v.toml\"\n\n[[command]]\nid = \"acme.c@1\"\nrun = { program = \"bin/c.exe\" }\noutputs = { a = { unit = \"V\", type = \"int\", like = \"x\", origin = \"computed\", class = \"level\" }, b = { like = \"1x\", origin = \"computed\", class = \"level\" } }\n";
    let (text, tree) = manifest_of("widened_refused", "acme", &files, rest, |b| {
        b.pair("command_vectors", TreeItem::text("v.toml"))
            .array_header(&["command"])
            .pair("id", TreeItem::text("acme.c@1"))
            .pair("run", inline(vec![("program", "bin/c.exe")]))
            .pair(
                "outputs",
                TreeItem::inline(vec![
                    (
                        "a",
                        inline(vec![
                            ("unit", "V"),
                            ("type", "int"),
                            ("like", "x"),
                            ("origin", "computed"),
                            ("class", "level"),
                        ]),
                    ),
                    (
                        "b",
                        inline(vec![
                            ("like", "1x"),
                            ("origin", "computed"),
                            ("class", "level"),
                        ]),
                    ),
                ]),
            )
    });
    let decoded = decode_manifest(&tree, Some("acme"));
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error("file-not-listed", Layer::Binding, only(&text, "\"v.toml\"")),
            error("key-conflict", Layer::Structure, only(&text, "type")),
            error("key-conflict", Layer::Structure, nth(&text, "like", 1)),
            error("name-invalid", Layer::Syntax, only(&text, "\"1x\"")),
        ],
    );
    let rest = "command_vectors = \"pack.toml\"\n";
    let (text, tree) = manifest_of("vectors_without_code", "acme", &["pack.toml"], rest, |b| {
        b.pair("command_vectors", TreeItem::text("pack.toml"))
    });
    let decoded = decode_manifest(&tree, Some("acme"));
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[error(
            "key-unknown",
            Layer::Structure,
            only(&text, "command_vectors"),
        )],
    );
}
