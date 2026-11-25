//! The grammar of a parameter's type word, of a value read with a declared type and of a range,
//! made public by the contract 25 widening (`hbs_catalog.md` 27): `read_type_word`,
//! `read_typed_value` and `read_typed_range` against the tables of sections 4.3, 16.4 and 16.6
//! written by hand, and against the decoder itself: a type file whose one parameter writes the
//! same `type`, `default` and `range` decodes to the same values, or gives the same one finding
//! on each value the public function refuses. So the grammar has one implementation and the
//! public functions are that implementation (AGENTS 10).

use hbs_catalog::{CatalogKind, decode_type, read_type_word, read_typed_range, read_typed_value};
use hbs_schema::fixtures::{TreeBuilder, TreeItem, amps, millis, name, type_name, volts};
use hbs_schema::{Dimension, Name, Severity, TreeKind, UnitDecl, UnitTable, Value, ValueType};

use crate::support::covered;

fn product() -> UnitTable {
    UnitTable::product()
}

#[test]
fn setting_text_is_the_exact_toml_contents_and_other_types_keep_the_grammar() {
    use hbs_catalog::read_setting_value;
    for text in [
        "",
        "EXAMPLE-MCU",
        "  text  ",
        "\"quoted\"",
        "line\nnext",
        "경계",
    ] {
        assert_eq!(
            read_setting_value(&TreeKind::Text(text.into()), &ValueType::Text, &product()),
            Ok(Value::Text(text.into()))
        );
    }
    assert_eq!(
        read_typed_value(
            &TreeKind::Text("EXAMPLE-MCU".into()),
            &ValueType::Text,
            &product()
        ),
        Err(CatalogKind::ValueType)
    );
    assert_eq!(
        read_typed_value(
            &TreeKind::Text("\"EXAMPLE-MCU\"".into()),
            &ValueType::Text,
            &product()
        ),
        Ok(Value::Text("EXAMPLE-MCU".into()))
    );
    for (kind, value_type) in [
        (TreeKind::Integer(3), ValueType::Int),
        (TreeKind::Text("false".into()), ValueType::Bool),
        (
            TreeKind::Text("3 V".into()),
            ValueType::Quantity(Dimension::Voltage),
        ),
        (TreeKind::Bool(false), ValueType::Text),
    ] {
        assert_eq!(
            read_setting_value(&kind, &value_type, &product()),
            read_typed_value(&kind, &value_type, &product())
        );
    }
}

fn words(texts: &[&str]) -> Vec<Name> {
    texts.iter().map(|text| name(text)).collect()
}

fn text(value: &str) -> TreeKind {
    TreeKind::Text(value.to_owned())
}

/// Every type word of 4.3 and 16.4 reads to its value type, with the product's table.
#[test]
fn every_type_word_of_the_tables_reads_to_its_value_type() {
    let table: [(&str, ValueType); 17] = [
        ("voltage", ValueType::Quantity(Dimension::Voltage)),
        ("current", ValueType::Quantity(Dimension::Current)),
        ("power", ValueType::Quantity(Dimension::Power)),
        ("resistance", ValueType::Quantity(Dimension::Resistance)),
        ("frequency", ValueType::Quantity(Dimension::Frequency)),
        ("duration", ValueType::Quantity(Dimension::Duration)),
        ("ratio", ValueType::Quantity(Dimension::Ratio)),
        ("int", ValueType::Int),
        ("bool", ValueType::Bool),
        ("text", ValueType::Text),
        ("temperature", ValueType::Quantity(Dimension::Temperature)),
        ("bytes", ValueType::Bytes),
        ("address", ValueType::Address),
        ("path", ValueType::Path),
        ("image", ValueType::Image),
        ("unit", ValueType::Unit),
        ("(fast|slow)", ValueType::Enum(words(&["fast", "slow"]))),
    ];
    for (word, expected) in table {
        assert_eq!(read_type_word(word, &product()), Ok(expected), "{word}");
    }
}

/// A pack dimension is a type word only with a table that knows it (16.4, the last row).
#[test]
fn a_pack_dimension_is_a_type_word_of_the_table_that_declares_it() {
    assert_eq!(
        read_type_word("acme.speed", &product()),
        Err(CatalogKind::ValueType)
    );
    let acme = type_name("acme");
    let declared = [UnitDecl {
        symbol: "rpm".to_owned(),
        dimension: "acme.speed".to_owned(),
        factor: hbs_schema::fixtures::decimal(1, 0),
    }];
    let (units, problems) = product().with_units(&[(&acme, &declared[..])]);
    assert_eq!(problems, []);
    assert_eq!(
        read_type_word("acme.speed", &units),
        Ok(ValueType::Quantity(Dimension::Pack(type_name(
            "acme.speed"
        ))))
    );
}

/// What is no type word, the empty enumeration, an enumeration word that is no name, and an
/// enumeration word written twice. Letter case counts.
#[test]
fn a_text_that_is_no_type_word_is_refused_with_the_decoders_kind() {
    let table: [(&str, CatalogKind); 6] = [
        ("volts", CatalogKind::ValueType),
        ("Voltage", CatalogKind::ValueType),
        ("", CatalogKind::ValueType),
        ("()", CatalogKind::ValueType),
        ("(1x|b)", CatalogKind::NameInvalid),
        ("(a|b|a)", CatalogKind::MemberDuplicate),
    ];
    for (word, kind) in table {
        assert_eq!(read_type_word(word, &product()), Err(kind), "`{word}`");
    }
}

/// Section 16.6, rule 5: each type takes its forms, and refuses the others.
#[test]
fn a_value_reads_with_its_declared_type() {
    let voltage = ValueType::Quantity(Dimension::Voltage);
    let enumeration = ValueType::Enum(words(&["fast", "slow"]));
    let read =
        |value: TreeKind, value_type: &ValueType| read_typed_value(&value, value_type, &product());
    assert_eq!(
        read(text("12 V"), &voltage),
        Ok(Value::Quantity(volts(12, 0)))
    );
    assert_eq!(
        read(text("12V"), &voltage),
        Ok(Value::Quantity(volts(12, 0)))
    );
    assert_eq!(read(text("12"), &voltage), Err(CatalogKind::UnitMissing));
    assert_eq!(read(text("12 Q"), &voltage), Err(CatalogKind::UnitUnknown));
    assert_eq!(read(text("2 A"), &voltage), Err(CatalogKind::ValueType));
    assert_eq!(read(text("high"), &voltage), Err(CatalogKind::ValueType));
    assert_eq!(
        read(TreeKind::Integer(12), &voltage),
        Err(CatalogKind::ValueType)
    );
    assert_eq!(
        read(text("2A"), &ValueType::Quantity(Dimension::Current)),
        Ok(Value::Quantity(amps(2, 0)))
    );
    assert_eq!(
        read(text("100 ms"), &ValueType::Quantity(Dimension::Duration)),
        Ok(Value::Quantity(millis(100, 0)))
    );
    assert_eq!(
        read(TreeKind::Integer(9600), &ValueType::Int),
        Ok(Value::Int(9600))
    );
    assert_eq!(read(text("0xFF"), &ValueType::Int), Ok(Value::Int(255)));
    assert_eq!(read(text("9600"), &ValueType::Int), Ok(Value::Int(9600)));
    assert_eq!(
        read(text("ten"), &ValueType::Int),
        Err(CatalogKind::ValueType)
    );
    assert_eq!(
        read(TreeKind::Bool(true), &ValueType::Int),
        Err(CatalogKind::ValueType)
    );
    assert_eq!(
        read(TreeKind::Bool(false), &ValueType::Bool),
        Ok(Value::Bool(false))
    );
    assert_eq!(read(text("true"), &ValueType::Bool), Ok(Value::Bool(true)));
    assert_eq!(
        read(TreeKind::Integer(1), &ValueType::Bool),
        Err(CatalogKind::ValueType)
    );
    assert_eq!(
        read(TreeKind::Integer(255), &ValueType::Address),
        Ok(Value::Address(255))
    );
    assert_eq!(
        read(text("0x20"), &ValueType::Address),
        Ok(Value::Address(0x20))
    );
    assert_eq!(
        read(TreeKind::Integer(-1), &ValueType::Address),
        Err(CatalogKind::ValueType)
    );
    // A text of a type file is a `.hbt` text: in double quotes. A bare word is not a text.
    assert_eq!(
        read(text("\"COM\""), &ValueType::Text),
        Ok(Value::Text("COM".to_owned()))
    );
    assert_eq!(
        read(text("COM"), &ValueType::Text),
        Err(CatalogKind::ValueType)
    );
    assert_eq!(
        read(text("hex\"01 FF\""), &ValueType::Bytes),
        Ok(Value::Bytes(vec![1, 0xFF]))
    );
    assert_eq!(
        read(text("'app.hex'"), &ValueType::Path),
        Ok(Value::Path("app.hex".to_owned()))
    );
    assert_eq!(
        read(text("app.hex"), &ValueType::Image),
        Err(CatalogKind::ValueType)
    );
    assert_eq!(
        read(text("fast"), &enumeration),
        Ok(Value::Word(name("fast")))
    );
    assert_eq!(
        read(text("medium"), &enumeration),
        Err(CatalogKind::ValueType)
    );
    assert_eq!(
        read(
            TreeKind::Other {
                raw: "1.5".to_owned()
            },
            &ValueType::Int
        ),
        Err(CatalogKind::ValueType)
    );
}

/// The public grammar does not hold the rule of a type file's own units: a unit of the table
/// another pack declared is a unit of the table (`unit-foreign` is the registry's, 16.7, D-24).
#[test]
fn a_unit_of_the_table_is_a_unit_whoever_declared_it() {
    let acme = type_name("acme");
    let declared = [UnitDecl {
        symbol: "rpm".to_owned(),
        dimension: "acme.speed".to_owned(),
        factor: hbs_schema::fixtures::decimal(1, 0),
    }];
    let (units, problems) = product().with_units(&[(&acme, &declared[..])]);
    assert_eq!(problems, []);
    let speed = ValueType::Quantity(Dimension::Pack(type_name("acme.speed")));
    let Ok(Value::Quantity(read)) = read_typed_value(&text("1200 rpm"), &speed, &units) else {
        panic!("1200 rpm does not read as acme.speed");
    };
    assert_eq!(read.unit.symbol, "rpm");
    assert_eq!(
        read_typed_value(&text("1200 rpm"), &speed, &product()),
        Err(CatalogKind::UnitUnknown)
    );
}

/// `"<low> .. <high>"` with an ordered type, the ends inside.
#[test]
fn a_range_reads_both_ends_with_an_ordered_type() {
    let voltage = ValueType::Quantity(Dimension::Voltage);
    let read =
        |range: &str, value_type: &ValueType| read_typed_range(range, value_type, &product());
    assert_eq!(
        read("1 V .. 2 V", &voltage),
        Ok((Value::Quantity(volts(1, 0)), Value::Quantity(volts(2, 0))))
    );
    assert_eq!(
        read("2 V .. 2 V", &voltage),
        Ok((Value::Quantity(volts(2, 0)), Value::Quantity(volts(2, 0))))
    );
    assert_eq!(
        read("1 .. 10", &ValueType::Int),
        Ok((Value::Int(1), Value::Int(10)))
    );
    assert_eq!(
        read("0x0 .. 0xFF", &ValueType::Address),
        Ok((Value::Address(0), Value::Address(255)))
    );
    assert_eq!(read("2 V .. 1 V", &voltage), Err(CatalogKind::RangeOrder));
    assert_eq!(read("1 V to 2 V", &voltage), Err(CatalogKind::RangeInvalid));
    assert_eq!(read("1 V .. ", &voltage), Err(CatalogKind::RangeInvalid));
    assert_eq!(
        read("1 V .. 2 V .. 3 V", &voltage),
        Err(CatalogKind::RangeInvalid)
    );
    assert_eq!(read("1 V .. 2 A", &voltage), Err(CatalogKind::ValueType));
    assert_eq!(read("1 .. 2", &voltage), Err(CatalogKind::UnitMissing));
    assert_eq!(
        read("false .. true", &ValueType::Bool),
        Err(CatalogKind::ValueType)
    );
    assert_eq!(
        read("fast .. slow", &ValueType::Enum(words(&["fast", "slow"]))),
        Err(CatalogKind::ValueType)
    );
}

/// How a value of the agreement cases is written in the type file.
#[derive(Clone, Copy)]
enum Written {
    /// A TOML basic string `"…"` (the text holds no `"` and no `\`).
    Basic(&'static str),
    /// A TOML literal string `'…'` (the text holds no `'`).
    Literal(&'static str),
    Integer(i128),
    Boolean(bool),
}

impl Written {
    fn source(self) -> String {
        match self {
            Written::Basic(text) => format!("\"{text}\""),
            Written::Literal(text) => format!("'{text}'"),
            Written::Integer(value) => value.to_string(),
            Written::Boolean(value) => value.to_string(),
        }
    }

    fn item(self, source: &str) -> TreeItem {
        match self {
            Written::Basic(text) | Written::Literal(text) => TreeItem::text_as(source, text),
            Written::Integer(value) => TreeItem::integer(value),
            Written::Boolean(value) => TreeItem::boolean(value),
        }
    }

    fn kind(self) -> TreeKind {
        match self {
            Written::Basic(text) | Written::Literal(text) => text_kind(text),
            Written::Integer(value) => TreeKind::Integer(value),
            Written::Boolean(value) => TreeKind::Bool(value),
        }
    }
}

fn text_kind(value: &str) -> TreeKind {
    TreeKind::Text(value.to_owned())
}

/// One parameter of the agreement: its `type` (a literal string), and maybe a `default` and
/// a `range` (a basic string).
struct Case {
    type_word: &'static str,
    default: Option<Written>,
    range: Option<&'static str>,
}

const fn case(
    type_word: &'static str,
    default: Option<Written>,
    range: Option<&'static str>,
) -> Case {
    Case {
        type_word,
        default,
        range,
    }
}

const CASES: [Case; 32] = [
    case("voltage", Some(Written::Basic("12 V")), Some("1 V .. 16 V")),
    case("voltage", Some(Written::Basic("12")), None),
    case("voltage", Some(Written::Basic("12 Q")), None),
    case("voltage", Some(Written::Basic("2 A")), None),
    case("voltage", None, Some("16 V .. 1 V")),
    case("voltage", None, Some("1 V to 16 V")),
    case("voltage", Some(Written::Basic("2 A")), Some("1 V .. 2 A")),
    case("current", Some(Written::Basic("2A")), Some("0 A .. 5 A")),
    case(
        "duration",
        Some(Written::Basic("100 ms")),
        Some("10 ms .. 60 s"),
    ),
    case("frequency", Some(Written::Basic("4 MHz")), None),
    case("temperature", Some(Written::Basic("25 degC")), None),
    case("int", Some(Written::Integer(9600)), Some("1 .. 115200")),
    case("int", Some(Written::Basic("0xFF")), None),
    case("int", Some(Written::Basic("ten")), None),
    case("int", Some(Written::Boolean(true)), None),
    case("bool", Some(Written::Boolean(false)), None),
    case("bool", Some(Written::Basic("true")), None),
    case("bool", None, Some("false .. true")),
    case("text", Some(Written::Literal("\"COM\"")), None),
    case("text", Some(Written::Basic("COM")), None),
    case("bytes", Some(Written::Literal("hex\"01 FF\"")), None),
    case(
        "address",
        Some(Written::Integer(255)),
        Some("0x0 .. 0xFFFF"),
    ),
    case("address", Some(Written::Integer(-1)), None),
    case("path", Some(Written::Basic("'app.hex'")), None),
    case("image", Some(Written::Basic("app.hex")), None),
    case("(halt|run)", Some(Written::Basic("halt")), None),
    case("(halt|run)", Some(Written::Basic("step")), None),
    case("(halt|halt)", None, None),
    case("()", None, None),
    case("(1x|run)", None, None),
    case("volts", Some(Written::Basic("12 V")), None),
    case("unit", None, None),
];

/// The type file of a case: one verb `load` with the one parameter `p`.
fn file_of(case: &Case) -> (String, Option<String>) {
    let default = case.default.map(Written::source);
    let mut file = format!(
        "type = \"acme.port@1\"\nper_channel = false\nsafe = \"none\"\ntwin = \"none\"\n[verb.load]\neffect = \"stimulate\"\n[verb.load.param.p]\ntype = '{}'\n",
        case.type_word
    );
    if let Some(default) = &default {
        file.push_str(&format!("default = {default}\n"));
    }
    if let Some(range) = case.range {
        file.push_str(&format!("range = \"{range}\"\n"));
    }
    (file, default)
}

/// The values a case decodes to: the type, the default and the range.
type Read = (ValueType, Option<Value>, Option<(Value, Value)>);

/// The findings the public grammar says the decoder gives the case: the one of the type word,
/// or those of the default and the range, in file order, each with the value it covers.
fn expected(case: &Case, file_default: Option<&str>) -> Result<Read, Vec<(CatalogKind, String)>> {
    let units = product();
    let value_type = match read_type_word(case.type_word, &units) {
        Ok(value_type) => value_type,
        Err(kind) => return Err(vec![(kind, format!("'{}'", case.type_word))]),
    };
    let mut found = Vec::new();
    let default = match (case.default, file_default) {
        (Some(written), Some(source)) => {
            match read_typed_value(&written.kind(), &value_type, &units) {
                Ok(value) => Some(value),
                Err(kind) => {
                    found.push((kind, source.to_owned()));
                    None
                }
            }
        }
        _ => None,
    };
    let range = match case.range {
        Some(range) => match read_typed_range(range, &value_type, &units) {
            Ok(range) => Some(range),
            Err(kind) => {
                found.push((kind, format!("\"{range}\"")));
                None
            }
        },
        None => None,
    };
    if found.is_empty() {
        Ok((value_type, default, range))
    } else {
        Err(found)
    }
}

/// The decoder reads a parameter's `type`, `default` and `range` with the public grammar: for
/// each case, a type file writing them decodes to the values the public functions give, or
/// gives exactly the findings the public functions name, on the values they refuse. Slips this
/// catches: a public function reading at another place than a parameter's, holding another
/// rule than the decoder's, or a decoder that stopped calling the shared grammar.
#[test]
fn the_decoder_reads_a_parameter_with_the_public_grammar() {
    for case in &CASES {
        let (file, default) = file_of(case);
        let mut builder = TreeBuilder::new("grammar", &file)
            .pair("type", TreeItem::text("acme.port@1"))
            .pair("per_channel", TreeItem::boolean(false))
            .pair("safe", TreeItem::text("none"))
            .pair("twin", TreeItem::text("none"))
            .header(&["verb", "load"])
            .pair("effect", TreeItem::text("stimulate"))
            .header(&["verb", "load", "param", "p"])
            .pair(
                "type",
                TreeItem::text_as(&format!("'{}'", case.type_word), case.type_word),
            );
        if let (Some(written), Some(source)) = (case.default, &default) {
            builder = builder.pair("default", written.item(source));
        }
        if let Some(range) = case.range {
            builder = builder.pair("range", TreeItem::text(range));
        }
        let tree = builder.finish();
        let decoded = decode_type(&tree, &product());
        match expected(case, default.as_deref()) {
            Ok((value_type, default, range)) => {
                assert_eq!(decoded.diagnostics, [], "{file}");
                let Some(kind) = decoded.value else {
                    panic!("no type: {file}");
                };
                let param = &kind.verbs[0].params[0];
                assert_eq!(param.value_type, value_type, "{file}");
                assert_eq!(param.default, default, "{file}");
                assert_eq!(param.range, range, "{file}");
            }
            Err(findings) => {
                assert_eq!(decoded.value, None, "{file}");
                let got: Vec<(&str, String)> = decoded
                    .diagnostics
                    .iter()
                    .map(|diagnostic| {
                        assert_eq!(diagnostic.severity, Severity::Error);
                        (
                            diagnostic.kind.0,
                            covered(&file, diagnostic.range).to_owned(),
                        )
                    })
                    .collect();
                let wanted: Vec<(&str, String)> = findings
                    .iter()
                    .map(|(kind, written)| (kind.as_str(), written.clone()))
                    .collect();
                assert_eq!(got, wanted, "{file}");
            }
        }
    }
}
