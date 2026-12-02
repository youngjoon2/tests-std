//! The hand declarations of the calc pack (contract change P2-C, ADR 0059; `hbs_bench.md` 35,
//! `hbs_catalog.md`, "넓힌 코드 명령" and "계산 코드 명령 팩 `calc`"), read from their bytes:
//! `fixtures/s11/calc/pack.toml`, the twelve widened declarations the product pack carries, and
//! `fixtures/s11/calc/refused/`, the five declarations each refused by one rule with the finding
//! its `.diag` writes. A manifest is read and bound the way the loader reads a pack folder
//! (`load_registry`, then `Registry::build`), in a scratch project place; the expected
//! definitions are written here by hand from the contract's table. Each test names its slip.

use hbs_bench::{CommandEntry, OutputKind, decode_manifest};
use hbs_catalog::{
    CommandDef, CommandKind, CommandLookup, Effects, PartProblem, ReadingClass, Registry,
    RegistryProblem, is_computed,
};
use hbs_files::{PackPlaces, load_registry, parse_toml};
use hbs_schema::fixtures::{name, type_name, unit};
use hbs_schema::{Dimension, Name, Origin, UnitTable, Value, ValueType};

use crate::support::{remove, scratch, write};

const CALC: &str = include_str!("../../../../fixtures/s11/calc/pack.toml");
const VECTORS: &str = include_str!("../../../../fixtures/s11/calc/calc.vectors.toml");

/// The refused declarations with their hand findings, by name.
const REFUSED: [(&str, &str, &str); 5] = [
    (
        "two_kinds",
        include_str!("../../../../fixtures/s11/calc/refused/two_kinds.pack.toml"),
        include_str!("../../../../fixtures/s11/calc/refused/two_kinds.diag"),
    ),
    (
        "like_unknown",
        include_str!("../../../../fixtures/s11/calc/refused/like_unknown.pack.toml"),
        include_str!("../../../../fixtures/s11/calc/refused/like_unknown.diag"),
    ),
    (
        "computed_roles",
        include_str!("../../../../fixtures/s11/calc/refused/computed_roles.pack.toml"),
        include_str!("../../../../fixtures/s11/calc/refused/computed_roles.diag"),
    ),
    (
        "computed_mixed",
        include_str!("../../../../fixtures/s11/calc/refused/computed_mixed.pack.toml"),
        include_str!("../../../../fixtures/s11/calc/refused/computed_mixed.diag"),
    ),
    (
        "output_type",
        include_str!("../../../../fixtures/s11/calc/refused/output_type.pack.toml"),
        include_str!("../../../../fixtures/s11/calc/refused/output_type.diag"),
    ),
];

/// A finding as a `.diag` line writes it: `<line>:<column> <severity> <layer> <kind>
/// <start>..<end>`, the line and the column counted from 1 in characters.
fn diag_line(text: &str, found: &hbs_schema::Diagnostic) -> String {
    let before = &text[..found.range.start];
    let line = before.bytes().filter(|byte| *byte == b'\n').count() + 1;
    let column = before.rsplit('\n').next().unwrap_or(before).chars().count() + 1;
    format!(
        "{line}:{column} {} {} {} {}..{}",
        found.severity.as_str(),
        found.layer.as_str(),
        found.kind.0,
        found.range.start,
        found.range.end
    )
}

/// The registry of the pack in `folder` (named `id`) of a scratch project place holding the
/// manifest `manifest` and every other file it lists, as the loader reads it.
fn loaded(prefix: &str, id: &str, manifest: &str, listed: &[(&str, &[u8])]) -> Registry {
    let (root, place) = scratch(prefix);
    let folder = place.join(id);
    write(&folder.join("pack.toml"), manifest);
    for (file, bytes) in listed {
        write(&folder.join(file), bytes);
    }
    let parts = load_registry(
        &PackPlaces {
            product: None,
            user: None,
            project: Some(place.clone()),
        },
        None,
        &[],
    );
    remove(&root);
    Registry::build(parts, UnitTable::product())
}

/// The problems of `registry` but the note that no user place was given to read (this load
/// names the project place alone).
fn problems(registry: &Registry) -> Vec<&RegistryProblem> {
    registry
        .problems()
        .iter()
        .filter(|problem| !matches!(problem, RegistryProblem::PlaceNotRead { .. }))
        .collect()
}

/// The calc manifest decodes without a finding: twelve code commands with the widened words as
/// written, the outputs `value` computed, and the vectors file. The slips: a widened word
/// refused or rewritten, a kind key lost, `command_vectors` dropped.
#[test]
fn the_calc_manifest_decodes_its_twelve_widened_declarations() {
    let tree = parse_toml(CALC.as_bytes()).unwrap();
    let decoded = decode_manifest(&tree, Some("calc"));
    assert_eq!(decoded.diagnostics, []);
    let manifest = decoded.value.unwrap();
    assert_eq!(
        manifest.command_vectors.map(|path| path.value).as_deref(),
        Some("vectors/calc.vectors.toml")
    );
    let words: Vec<(String, Vec<String>, String)> = manifest
        .commands
        .iter()
        .map(|entry| {
            let CommandEntry::Code(code) = entry else {
                panic!("a group in the calc manifest");
            };
            let [output] = code.outputs.as_slice() else {
                panic!("not one output");
            };
            assert_eq!(output.name.as_str(), "value");
            assert_eq!(output.origin, Origin::Computed);
            assert!(code.roles.is_empty() && code.effects.is_empty() && code.sim_host_only);
            let kind = match &output.kind {
                Some(OutputKind::Unit(symbol)) => format!("unit {symbol}"),
                Some(OutputKind::Type(word)) => format!("type {}", word.value),
                Some(OutputKind::Like(param)) => format!("like {}", param.value.as_str()),
                Some(OutputKind::LikeUnit(param)) => {
                    format!("like_unit {}", param.value.as_str())
                }
                None => "none".to_owned(),
            };
            (
                code.id.value.clone(),
                code.params
                    .iter()
                    .map(|param| format!("{} {}", param.name.as_str(), param.type_word.value))
                    .collect(),
                kind,
            )
        })
        .collect();
    let expected: [(&str, &[&str], &str); 12] = [
        ("calc.diff@1", &["a quantity", "b like:a"], "like a"),
        ("calc.sum@1", &["a quantity", "b like:a"], "like a"),
        ("calc.abs_diff@1", &["a quantity", "b like:a"], "like a"),
        (
            "calc.scale@1",
            &["value quantity", "factor ratio"],
            "like value",
        ),
        ("calc.ratio@1", &["a quantity", "b like:a"], "unit %"),
        (
            "calc.power@1",
            &["voltage voltage", "current current"],
            "unit W",
        ),
        (
            "calc.resistance@1",
            &["voltage voltage", "current current"],
            "unit ohm",
        ),
        (
            "calc.from_count@1",
            &["count int", "lsb quantity"],
            "like lsb",
        ),
        (
            "calc.bits@1",
            &["value int", "mask int", "shift int"],
            "type int",
        ),
        (
            "calc.matches@1",
            &["text text", "pattern text"],
            "type bool",
        ),
        (
            "calc.capture_number@1",
            &["text text", "pattern text", "unit unit"],
            "like_unit unit",
        ),
        (
            "calc.capture_int@1",
            &["text text", "pattern text", "base (dec|hex)"],
            "type int",
        ),
    ];
    let expected: Vec<(String, Vec<String>, String)> = expected
        .iter()
        .map(|(id, params, kind)| {
            (
                (*id).to_owned(),
                params.iter().map(|param| (*param).to_owned()).collect(),
                (*kind).to_owned(),
            )
        })
        .collect();
    assert_eq!(words, expected);
}

/// What a parameter of a bound definition is: its type, whether it is required, its default,
/// its range.
type Shape = (Name, ValueType, bool, Option<Value>, Option<(Value, Value)>);

/// What an output of a bound definition is: its type and its fixed unit.
type OutputShape = (ValueType, Option<hbs_schema::Unit>);

fn shape(def: &CommandDef) -> (Vec<Shape>, Vec<OutputShape>) {
    (
        def.params
            .iter()
            .map(|param| {
                (
                    param.name.clone(),
                    param.value_type.clone(),
                    param.required,
                    param.default.clone(),
                    param.range.clone(),
                )
            })
            .collect(),
        def.outputs
            .iter()
            .map(|output| (output.value_type.clone(), output.unit.clone()))
            .collect(),
    )
}

fn required(param: &str, value_type: ValueType) -> Shape {
    (name(param), value_type, true, None, None)
}

/// The calc pack loaded from its bytes binds twelve definitions, as `hbs_catalog.md`'s table of
/// the calc pack writes them: the following parameters and outputs, the fixed units, the typed
/// outputs, `shift`'s range and default, `base`'s words and default; every output computed and
/// level, no role, no effect, `host_only`. The slips: a following type bound to a dimension, a
/// `like_unit` output given a fixed unit, a computed command taken for one that reaches a
/// device.
#[test]
fn the_calc_pack_binds_twelve_computed_definitions() {
    let registry = loaded(
        "files-calc-pack",
        "calc",
        CALC,
        &[
            ("bin/hbs-cmd-calc.exe", b"MZ\x00"),
            ("vectors/calc.vectors.toml", VECTORS.as_bytes()),
        ],
    );
    assert_eq!(problems(&registry), Vec::<&RegistryProblem>::new());
    let any = || ValueType::AnyQuantity;
    let like = |param: &str| ValueType::Like(name(param));
    let fixed =
        |dimension: Dimension, symbol: &str| (ValueType::Quantity(dimension), Some(unit(symbol)));
    let follows = |param: &str| (ValueType::Like(name(param)), None);
    let two = || vec![required("a", any()), required("b", like("a"))];
    let texts = || {
        vec![
            required("text", ValueType::Text),
            required("pattern", ValueType::Text),
        ]
    };
    let expected: Vec<(&str, Vec<Shape>, OutputShape)> = vec![
        ("calc.diff", two(), follows("a")),
        ("calc.sum", two(), follows("a")),
        ("calc.abs_diff", two(), follows("a")),
        (
            "calc.scale",
            vec![
                required("value", any()),
                required("factor", ValueType::Quantity(Dimension::Ratio)),
            ],
            follows("value"),
        ),
        ("calc.ratio", two(), fixed(Dimension::Ratio, "%")),
        (
            "calc.power",
            vec![
                required("voltage", ValueType::Quantity(Dimension::Voltage)),
                required("current", ValueType::Quantity(Dimension::Current)),
            ],
            fixed(Dimension::Power, "W"),
        ),
        (
            "calc.resistance",
            vec![
                required("voltage", ValueType::Quantity(Dimension::Voltage)),
                required("current", ValueType::Quantity(Dimension::Current)),
            ],
            fixed(Dimension::Resistance, "ohm"),
        ),
        (
            "calc.from_count",
            vec![required("count", ValueType::Int), required("lsb", any())],
            follows("lsb"),
        ),
        (
            "calc.bits",
            vec![
                required("value", ValueType::Int),
                required("mask", ValueType::Int),
                (
                    name("shift"),
                    ValueType::Int,
                    false,
                    Some(Value::Int(0)),
                    Some((Value::Int(0), Value::Int(127))),
                ),
            ],
            (ValueType::Int, None),
        ),
        ("calc.matches", texts(), (ValueType::Bool, None)),
        (
            "calc.capture_number",
            {
                let mut params = texts();
                params.push(required("unit", ValueType::Unit));
                params
            },
            (ValueType::LikeUnit(name("unit")), None),
        ),
        (
            "calc.capture_int",
            {
                let mut params = texts();
                params.push((
                    name("base"),
                    ValueType::Enum(vec![name("dec"), name("hex")]),
                    false,
                    Some(Value::Word(name("dec"))),
                    None,
                ));
                params
            },
            (ValueType::Int, None),
        ),
    ];
    for (id, params, output) in expected {
        let CommandLookup::Found(def) = registry.command(&type_name(id)) else {
            panic!("{id} is not bound");
        };
        assert_eq!(def.id.major, Some(1), "{id}");
        assert_eq!(shape(def), (params, vec![output]), "{id}");
        assert_eq!(
            def.kind,
            CommandKind::Code {
                roles: Vec::new(),
                host_only: true
            },
            "{id}"
        );
        assert_eq!(def.effects, Effects::Declared(Vec::new()), "{id}");
        let [output] = def.outputs.as_slice() else {
            panic!("{id}: not one output");
        };
        assert_eq!(
            (output.name.as_str(), output.origin, output.class),
            ("value", Some(Origin::Computed), Some(ReadingClass::Level)),
            "{id}"
        );
        assert!(is_computed(def), "{id}");
    }
}

/// Each refused declaration has exactly the finding its `.diag` writes: the two kind keys of
/// `two_kinds` when the manifest is decoded, the four rules of the registry when the pack is
/// bound (`like-unknown`, `computed-reaches-device`, `computed-mixed`, `value-type`), each at
/// its line, column and range. The slips: a rule not held, a finding on another token, the
/// refused command bound anyway.
#[test]
fn each_refused_declaration_has_its_hand_finding() {
    for (case, text, diag) in REFUSED {
        let mut expected = diag.lines();
        assert_eq!(expected.next(), Some("hbs-diag 1"), "{case}");
        let expected: Vec<&str> = expected.collect();
        let tree = parse_toml(text.as_bytes()).unwrap();
        let decoded = decode_manifest(&tree, Some("lab"));
        let found: Vec<String> = if decoded.diagnostics.is_empty() {
            let registry = loaded(
                &format!("files-calc-{}", case.replace('_', "-")),
                "lab",
                text,
                &[("bin/lab.exe", b"MZ\x00")],
            );
            assert!(
                registry
                    .commands()
                    .iter()
                    .all(|def| !def.id.name.as_str().starts_with("lab.")),
                "{case}: the refused command is bound"
            );
            match problems(&registry).as_slice() {
                [
                    RegistryProblem::Pack {
                        problem: PartProblem::Manifest { diagnostics, .. },
                        ..
                    },
                ] => diagnostics
                    .iter()
                    .map(|found| diag_line(text, found))
                    .collect(),
                other => panic!("{case}: {other:?}"),
            }
        } else {
            assert!(decoded.value.is_none(), "{case}");
            decoded
                .diagnostics
                .iter()
                .map(|found| diag_line(text, found))
                .collect()
        };
        assert_eq!(found, expected, "{case}");
    }
}

/// The origin `computed` is a code command's (ADR 0059): a reading of a device type that
/// declares it is `origin-unknown` on the value and the type is not made, every other origin of
/// the file read as before. The slip: a device reading that could give a value as computed,
/// which no device does and which would carry no inputs.
#[test]
fn a_device_reading_does_not_declare_the_origin_computed() {
    let text = hbs_catalog::fixtures::TEXT_STD_SUPPLY;
    let measured = "origin = \"measured\"";
    let at = text.find(measured).unwrap();
    let computed = text.replacen(measured, "origin = \"computed\"", 1);
    let decoded = hbs_catalog::decode_type(
        &parse_toml(computed.as_bytes()).unwrap(),
        &UnitTable::product(),
    );
    assert!(decoded.value.is_none());
    let found: Vec<String> = decoded
        .diagnostics
        .iter()
        .map(|found| diag_line(&computed, found))
        .collect();
    let value = at + "origin = ".len();
    let before = &computed[..value];
    let line = before.lines().count();
    let column = before.rsplit('\n').next().unwrap().chars().count() + 1;
    assert_eq!(
        found,
        [format!(
            "{line}:{column} error syntax origin-unknown {value}..{}",
            value + "\"computed\"".len()
        )]
    );
    assert!(
        hbs_catalog::decode_type(&parse_toml(text.as_bytes()).unwrap(), &UnitTable::product())
            .value
            .is_some()
    );
}
