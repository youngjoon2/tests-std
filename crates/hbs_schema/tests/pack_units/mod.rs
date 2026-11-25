//! The units packs declare (`hbs_schema.md` 4.6): `UnitTable::with_units` over several packs
//! in one call, the order of its stages, the rule that nothing wins (a symbol or a pack
//! dimension declared twice is refused for every pack that declares it), and the words of
//! pack dimensions in the table it gives (4.5).

use std::cmp::Ordering;

use hbs_schema::fixtures::{decimal, type_name, unit, volts};
use hbs_schema::{
    Dimension, Quantity, QuantityError, TypeName, Unit, UnitDecl, UnitProblem, UnitTable,
};
use proptest::prelude::*;

/// One declaration as a type file writes it.
fn declared(symbol: &str, dimension: &str, mantissa: i128, scale: u8) -> UnitDecl {
    UnitDecl {
        symbol: symbol.to_owned(),
        dimension: dimension.to_owned(),
        factor: decimal(mantissa, scale),
    }
}

/// The pack dimension with this qualified name.
fn pack(text: &str) -> Dimension {
    Dimension::Pack(type_name(text))
}

fn appended(symbol: &str, dimension: Dimension, mantissa: i128, scale: u8) -> Unit {
    Unit {
        symbol: symbol.to_owned(),
        dimension,
        factor: decimal(mantissa, scale),
    }
}

/// The units of the product table and then these.
fn product_and(units: &[Unit]) -> Vec<Unit> {
    let mut all = UnitTable::product().units().to_vec();
    all.extend_from_slice(units);
    all
}

fn packs(ids: &[&str]) -> Vec<TypeName> {
    ids.iter().map(|id| type_name(id)).collect()
}

/// `with_units` on `table` for the packs given as id and declarations, in this order.
fn add(table: &UnitTable, packs: &[(&str, Vec<UnitDecl>)]) -> (UnitTable, Vec<UnitProblem>) {
    let ids: Vec<TypeName> = packs.iter().map(|(id, _)| type_name(id)).collect();
    let declared: Vec<(&TypeName, &[UnitDecl])> = ids
        .iter()
        .zip(packs)
        .map(|(id, (_, declarations))| (id, declarations.as_slice()))
        .collect();
    table.with_units(&declared)
}

#[test]
fn the_table_of_the_contract() {
    let product = UnitTable::product();
    let speed = || pack("demo.speed");
    let cases = [
        (
            vec![(
                "demo",
                vec![
                    declared("rpm", "demo.speed", 1, 0),
                    declared("krpm", "demo.speed", 1000, 0),
                ],
            )],
            vec![
                appended("rpm", speed(), 1, 0),
                appended("krpm", speed(), 1000, 0),
            ],
            vec![],
        ),
        (
            vec![("demo", vec![declared("krpm", "demo.speed", 1000, 0)])],
            vec![],
            vec![UnitProblem::BaseMissing {
                pack: type_name("demo"),
                dimension: type_name("demo.speed"),
            }],
        ),
        // Judgment D-24: a declaration that means the product unit is that unit, no problem.
        (
            vec![("demo", vec![declared("V", "voltage", 1, 0)])],
            vec![],
            vec![],
        ),
        // Another meaning of a product symbol is refused, as before.
        (
            vec![("demo", vec![declared("V", "voltage", 2, 0)])],
            vec![],
            vec![UnitProblem::SymbolTaken {
                symbol: "V".to_owned(),
                packs: packs(&["demo"]),
            }],
        ),
        // Two packs that declare one unit of a product dimension alike give it once.
        (
            vec![
                ("a", vec![declared("kPa", "pressure", 1000, 0)]),
                ("b", vec![declared("kPa", "pressure", 1000, 0)]),
            ],
            vec![appended("kPa", Dimension::Pressure, 1000, 0)],
            vec![],
        ),
        (
            vec![
                ("a", vec![declared("rpm", "a.speed", 1, 0)]),
                ("b", vec![declared("rpm", "b.speed", 1, 0)]),
            ],
            vec![],
            vec![UnitProblem::SymbolTaken {
                symbol: "rpm".to_owned(),
                packs: packs(&["a", "b"]),
            }],
        ),
        (
            vec![("demo", vec![declared("rpm", "acme.speed", 1, 0)])],
            vec![],
            vec![UnitProblem::DimensionUnknown {
                pack: type_name("demo"),
                symbol: "rpm".to_owned(),
                dimension: "acme.speed".to_owned(),
            }],
        ),
        (
            vec![("demo", vec![declared("r p m", "demo.speed", 1, 0)])],
            vec![],
            vec![UnitProblem::SymbolInvalid {
                pack: type_name("demo"),
                symbol: "r p m".to_owned(),
            }],
        ),
        (
            vec![("demo", vec![declared("rpm", "demo.speed", 0, 0)])],
            vec![],
            vec![UnitProblem::FactorNotPositive {
                pack: type_name("demo"),
                symbol: "rpm".to_owned(),
            }],
        ),
    ];
    for (input, units, problems) in cases {
        let (table, found) = add(&product, &input);
        assert_eq!(table.units(), product_and(&units).as_slice(), "{input:?}");
        assert_eq!(found, problems, "{input:?}");
    }
}

#[test]
fn no_declaration_gives_the_same_table() {
    let product = UnitTable::product();
    assert_eq!(product.with_units(&[]), (product.clone(), vec![]));
    assert_eq!(add(&product, &[("demo", vec![])]), (product, vec![]));
}

#[test]
fn several_packs_come_in_one_call_and_a_symbol_declared_twice_is_refused_for_both() {
    let input = [
        (
            "a",
            vec![
                declared("rpm", "a.speed", 1, 0),
                declared("shared", "voltage", 2, 0),
                declared("krpm", "a.speed", 1000, 0),
            ],
        ),
        (
            "b",
            vec![
                declared("lpm", "b.flow", 1, 0),
                declared("shared", "b.flow", 60, 0),
                declared("mlpm", "b.flow", 1, 3),
            ],
        ),
        ("c", vec![declared("dV", "voltage", 1, 1)]),
    ];
    let (table, problems) = add(&UnitTable::product(), &input);
    // Neither `a` nor `b` gets `shared`; the rest of each pack is added, in the order given.
    assert_eq!(
        problems,
        [UnitProblem::SymbolTaken {
            symbol: "shared".to_owned(),
            packs: packs(&["a", "b"]),
        }]
    );
    assert_eq!(
        table.units(),
        product_and(&[
            appended("rpm", pack("a.speed"), 1, 0),
            appended("krpm", pack("a.speed"), 1000, 0),
            appended("lpm", pack("b.flow"), 1, 0),
            appended("mlpm", pack("b.flow"), 1, 3),
            appended("dV", Dimension::Voltage, 1, 1),
        ])
        .as_slice()
    );
    assert_eq!(table.lookup("shared"), None);
    // The order of the packs changes the order of the units and of the packs a problem
    // names, never which units are added.
    let reversed: Vec<(&str, Vec<UnitDecl>)> = input.iter().rev().cloned().collect();
    let (table, problems) = add(&UnitTable::product(), &reversed);
    assert_eq!(
        problems,
        [UnitProblem::SymbolTaken {
            symbol: "shared".to_owned(),
            packs: packs(&["b", "a"]),
        }]
    );
    assert_eq!(
        table.units(),
        product_and(&[
            appended("dV", Dimension::Voltage, 1, 1),
            appended("lpm", pack("b.flow"), 1, 0),
            appended("mlpm", pack("b.flow"), 1, 3),
            appended("rpm", pack("a.speed"), 1, 0),
            appended("krpm", pack("a.speed"), 1000, 0),
        ])
        .as_slice()
    );
}

#[test]
fn a_symbol_twice_in_one_pack_is_taken_too_and_named_with_its_pack_once() {
    // Two meanings of `rpm` in one pack (two type files of it): refused, the pack named once.
    let input = [(
        "demo",
        vec![
            declared("rpm", "demo.speed", 1, 0),
            declared("rpm", "demo.speed", 2, 0),
            declared("rps", "demo.speed", 60, 0),
        ],
    )];
    let (table, problems) = add(&UnitTable::product(), &input);
    // With both `rpm` gone, `demo.speed` has no unit whose factor is one.
    assert_eq!(
        problems,
        [
            UnitProblem::SymbolTaken {
                symbol: "rpm".to_owned(),
                packs: packs(&["demo"]),
            },
            UnitProblem::BaseMissing {
                pack: type_name("demo"),
                dimension: type_name("demo.speed"),
            },
        ]
    );
    assert_eq!(table, UnitTable::product());
}

/// Judgment D-24: the type files of one pack that declare the same unit alike (`Pa` in a
/// pressure cell and in a gauge) give one unit, and no problem. Catches: a second equal
/// declaration taken as a conflict, which removed the unit for both files (GEN-X-11).
#[test]
fn a_unit_two_files_of_one_pack_declare_alike_is_one_unit() {
    let input = [(
        "lab",
        vec![
            declared("bar", "lab.pressure", 1, 0),
            declared("bar", "lab.pressure", 1, 0),
            declared("mbar", "lab.pressure", 1, 3),
        ],
    )];
    let (table, problems) = add(&UnitTable::product(), &input);
    assert_eq!(problems, []);
    assert_eq!(
        table.units(),
        product_and(&[
            appended("bar", pack("lab.pressure"), 1, 0),
            appended("mbar", pack("lab.pressure"), 1, 3),
        ])
        .as_slice()
    );
}

/// Judgment D-24: a symbol two packs declare with different meanings is left out, and its
/// problem names both packs (what a place that writes it shows as ambiguous). Catches: one of
/// the two meanings kept.
#[test]
fn a_symbol_of_two_meanings_is_left_out_with_its_packs() {
    let input = [
        ("lab", vec![declared("lx", "lab.light", 1, 0)]),
        ("optics", vec![declared("lx", "optics.light", 1, 0)]),
    ];
    let (table, problems) = add(&UnitTable::product(), &input);
    assert!(problems.contains(&UnitProblem::SymbolTaken {
        symbol: "lx".to_owned(),
        packs: packs(&["lab", "optics"]),
    }));
    assert_eq!(table.lookup("lx"), None);
}

/// Every stage at once: the problems come by stage, within a stage in the order of their
/// first declaration, and a declaration one stage leaves out takes no part in the next.
#[test]
fn the_stages_come_in_order_and_what_one_leaves_out_takes_no_part_in_the_next() {
    let input = [
        (
            "p",
            vec![
                // Stage 2: `q` declares `twice` too.
                declared("twice", "p.len", 1, 0),
                // Stage 1: the factor.
                declared("zero", "p.len", 0, 0),
                // Stage 4: with `twice` gone, `p.len` has no unit whose factor is one.
                declared("mm", "p.len", 1, 3),
                // Stage 3: the third entry is `p` again and names `p.mass` too.
                declared("ok", "p.mass", 1, 0),
                // Stage 1: no such dimension word.
                declared("bad", "volt", 1, 0),
            ],
        ),
        (
            "q",
            vec![
                declared("twice", "q.len", 1, 0),
                // Stage 2: the table has `V` with another factor (an equal `V` would be the
                // product's own unit, judgment D-24).
                declared("V", "voltage", 2, 0),
                // Stage 1: the symbol.
                declared("x y", "q.len", 1, 0),
                // Added.
                declared("gram", "q.mass", 1, 0),
            ],
        ),
        ("p", vec![declared("big", "p.mass", 1000, 0)]),
    ];
    let (table, problems) = add(&UnitTable::product(), &input);
    assert_eq!(
        problems,
        [
            UnitProblem::FactorNotPositive {
                pack: type_name("p"),
                symbol: "zero".to_owned(),
            },
            UnitProblem::DimensionUnknown {
                pack: type_name("p"),
                symbol: "bad".to_owned(),
                dimension: "volt".to_owned(),
            },
            UnitProblem::SymbolInvalid {
                pack: type_name("q"),
                symbol: "x y".to_owned(),
            },
            UnitProblem::SymbolTaken {
                symbol: "twice".to_owned(),
                packs: packs(&["p", "q"]),
            },
            UnitProblem::SymbolTaken {
                symbol: "V".to_owned(),
                packs: packs(&["q"]),
            },
            UnitProblem::DimensionTaken {
                dimension: type_name("p.mass"),
                packs: packs(&["p"]),
            },
            UnitProblem::BaseMissing {
                pack: type_name("p"),
                dimension: type_name("p.len"),
            },
        ]
    );
    assert_eq!(
        table.units(),
        product_and(&[appended("gram", pack("q.mass"), 1, 0)]).as_slice()
    );
}

#[test]
fn a_declaration_left_out_by_itself_does_not_take_a_symbol() {
    // `a` writes `rpm` with the factor zero; it is left out before the symbols are looked
    // at, so `b`'s `rpm` is the one declaration of it.
    let input = [
        ("a", vec![declared("rpm", "a.speed", 0, 0)]),
        ("b", vec![declared("rpm", "b.speed", 1, 0)]),
    ];
    let (table, problems) = add(&UnitTable::product(), &input);
    assert_eq!(
        problems,
        [UnitProblem::FactorNotPositive {
            pack: type_name("a"),
            symbol: "rpm".to_owned(),
        }]
    );
    assert_eq!(
        table.units(),
        product_and(&[appended("rpm", pack("b.speed"), 1, 0)]).as_slice()
    );
}

#[test]
fn a_table_with_pack_units_takes_none_of_them_again() {
    let (first, problems) = add(
        &UnitTable::product(),
        &[("demo", vec![declared("rpm", "demo.speed", 1, 0)])],
    );
    assert_eq!(problems, []);
    let before = first.clone();
    let (second, problems) = add(
        &first,
        &[(
            "demo",
            vec![
                declared("rpm", "demo.speed", 1, 0),
                declared("krpm", "demo.speed", 1000, 0),
                declared("lpm", "demo.flow", 1, 0),
            ],
        )],
    );
    // `rpm` means the unit the table has (judgment D-24): it is that unit, no problem.
    assert_eq!(
        problems,
        [UnitProblem::DimensionTaken {
            dimension: type_name("demo.speed"),
            packs: packs(&["demo"]),
        },]
    );
    assert_eq!(
        second.units(),
        product_and(&[
            appended("rpm", pack("demo.speed"), 1, 0),
            appended("lpm", pack("demo.flow"), 1, 0),
        ])
        .as_slice()
    );
    // The receiver is not changed.
    assert_eq!(first, before);
}

#[test]
fn what_one_declaration_may_be() {
    let product = UnitTable::product();
    let one = |id: &str, declaration: UnitDecl| add(&product, &[(id, vec![declaration])]);
    let invalid = |symbol: &str| {
        vec![UnitProblem::SymbolInvalid {
            pack: type_name("demo"),
            symbol: symbol.to_owned(),
        }]
    };
    // The symbol is a name; the product's `%` is not one, nor is a letter outside ASCII.
    for symbol in ["", "%", "1x", "r-pm", "\u{00B5}m", "rpm ", "demo.rpm"] {
        let (table, problems) = one("demo", declared(symbol, "demo.speed", 1, 0));
        assert_eq!(problems, invalid(symbol), "{symbol:?}");
        assert_eq!(table, product, "{symbol:?}");
    }
    for symbol in ["_x", "rpm2", "RPM"] {
        let (table, problems) = one("demo", declared(symbol, "demo.speed", 1, 0));
        assert_eq!(problems, [], "{symbol:?}");
        assert!(table.lookup(symbol).is_some(), "{symbol:?}");
    }
    // The symbol is looked at first, then the factor, then the dimension.
    assert_eq!(
        one("demo", declared("x y", "nothing", 0, 0)).1,
        invalid("x y")
    );
    assert_eq!(
        one("demo", declared("rpm", "nothing", -1, 0)).1,
        [UnitProblem::FactorNotPositive {
            pack: type_name("demo"),
            symbol: "rpm".to_owned(),
        }]
    );
    // The dimension is a product word (`data` is none: the data dimensions have no word),
    // or `<pack id>.<name>` of the declaring pack.
    for dimension in [
        "",
        "data",
        "Voltage",
        "volt",
        "demo",
        "demo.",
        "demo.speed.x",
        "Demo.speed",
        "demox.speed",
        "demo.sp eed",
        " demo.speed",
        "acme.tools.speed",
    ] {
        assert_eq!(
            one("demo", declared("rpm", dimension, 1, 0)).1,
            [UnitProblem::DimensionUnknown {
                pack: type_name("demo"),
                symbol: "rpm".to_owned(),
                dimension: dimension.to_owned(),
            }],
            "{dimension:?}"
        );
    }
    let accepted = [
        ("demo", "temperature", Dimension::Temperature),
        ("demo", "ratio", Dimension::Ratio),
        // The last word of a pack dimension may be a product word; it stays a pack dimension.
        ("demo", "demo.voltage", pack("demo.voltage")),
        // A pack id of several names.
        ("acme.tools", "acme.tools.speed", pack("acme.tools.speed")),
    ];
    for (id, dimension, expected) in accepted {
        let (table, problems) = one(id, declared("rpm", dimension, 1, 0));
        assert_eq!(problems, [], "{dimension}");
        assert_eq!(
            table.lookup("rpm").map(|unit| unit.dimension.clone()),
            Some(expected),
            "{dimension}"
        );
    }
    // A factor of one written with a scale is one: the new dimension has its base.
    let (table, problems) = one("demo", declared("rpm", "demo.speed", 100, 2));
    assert_eq!(problems, []);
    assert_eq!(
        table.lookup("rpm"),
        Some(&appended("rpm", pack("demo.speed"), 100, 2))
    );
}

#[test]
fn a_pack_dimension_is_named_by_its_qualified_name_in_a_table_with_a_unit_of_it() {
    // `hbs_schema.md` 4.5: the word of a pack dimension is its qualified name, read and given
    // only when the table has a unit of that dimension.
    let (table, problems) = add(
        &UnitTable::product(),
        &[
            (
                "demo",
                vec![
                    declared("rpm", "demo.speed", 1, 0),
                    declared("lpm", "demo.flow", 1, 0),
                    declared("krpm", "demo.speed", 1000, 0),
                    // Refused: no base unit, so `demo.torque` has no word.
                    declared("kNm", "demo.torque", 1000, 0),
                ],
            ),
            ("other", vec![declared("rad", "other.angle", 1, 0)]),
        ],
    );
    assert_eq!(
        problems,
        [UnitProblem::BaseMissing {
            pack: type_name("demo"),
            dimension: type_name("demo.torque"),
        }]
    );
    for word in ["demo.speed", "demo.flow", "other.angle"] {
        assert_eq!(table.dimension_named(word), Some(pack(word)), "{word}");
        assert_eq!(table.dimension_name(&pack(word)), Some(word), "{word}");
    }
    // A pack dimension the table has no unit of, another spelling of a known one, a symbol,
    // and the product words, which the pack units do not change.
    for text in ["demo.torque", "speed", "Demo.speed", "demo.speed ", "rpm"] {
        assert_eq!(table.dimension_named(text), None, "{text:?}");
    }
    assert_eq!(table.dimension_name(&pack("demo.torque")), None);
    assert_eq!(table.dimension_named("voltage"), Some(Dimension::Voltage));
    assert_eq!(table.dimension_name(&Dimension::Voltage), Some("voltage"));
    assert_eq!(table.dimension_name(&Dimension::Data), None);
    // The words of the product table are not changed by another table's pack units.
    assert_eq!(UnitTable::product().dimension_named("demo.speed"), None);
}

#[test]
fn a_unit_added_to_a_product_dimension_is_calculated_like_the_others() {
    let (table, problems) = add(
        &UnitTable::product(),
        &[(
            "demo",
            vec![
                declared("dV", "voltage", 1, 1),
                declared("mK", "temperature", 1, 3),
            ],
        )],
    );
    assert_eq!(problems, []);
    let dv = |text: &str| match Quantity::parse(text, &table) {
        Ok(quantity) => quantity,
        Err(error) => panic!("{text}: {error:?}"),
    };
    assert_eq!(dv("5 dV").convert(&unit("V")), Ok(volts(5, 1)));
    assert_eq!(dv("120 dV").compare(&volts(12, 0)), Ok(Ordering::Equal));
    assert_eq!(volts(12, 0).checked_add(&dv("5 dV")), Ok(volts(125, 1)));
    // A unit a pack adds to `temperature` follows the temperature rule: another symbol is
    // another scale, whatever the factors say.
    assert_eq!(
        dv("1000 mK").compare(&Quantity {
            value: decimal(1, 0),
            unit: unit("K"),
        }),
        Err(QuantityError::TemperatureScales {
            left: "mK".to_owned(),
            right: "K".to_owned(),
        })
    );
}

const PACK_IDS: [&str; 3] = ["a", "b", "c"];
const SYMBOLS: [&str; 7] = ["rpm", "krpm", "lpm", "V", "x y", "deg", "dV"];
const DIMENSIONS: [&str; 9] = [
    "voltage",
    "temperature",
    "data",
    "a.speed",
    "a.flow",
    "b.speed",
    "c.speed",
    "acme.x",
    "a",
];
const FACTORS: [(i128, u8); 6] = [(0, 0), (-1, 0), (1, 0), (100, 2), (1000, 0), (1, 3)];

/// Up to four packs (an id may come twice), each with up to four declarations from small
/// sets, so that symbols and dimensions often meet.
fn any_input() -> impl Strategy<Value = Vec<(&'static str, Vec<UnitDecl>)>> {
    let declaration = (
        prop::sample::select(SYMBOLS.to_vec()),
        prop::sample::select(DIMENSIONS.to_vec()),
        prop::sample::select(FACTORS.to_vec()),
    )
        .prop_map(|(symbol, dimension, (mantissa, scale))| {
            declared(symbol, dimension, mantissa, scale)
        });
    prop::collection::vec(
        (
            prop::sample::select(PACK_IDS.to_vec()),
            prop::collection::vec(declaration, 0..=4),
        ),
        0..=4,
    )
}

/// Whether a problem names this declaration of this pack.
fn names(problem: &UnitProblem, pack: &str, declaration: &UnitDecl) -> bool {
    let (symbol, dimension) = (&declaration.symbol, &declaration.dimension);
    match problem {
        UnitProblem::SymbolInvalid {
            pack: named,
            symbol: written,
        }
        | UnitProblem::FactorNotPositive {
            pack: named,
            symbol: written,
        } => named.as_str() == pack && written == symbol,
        UnitProblem::DimensionUnknown {
            pack: named,
            symbol: written,
            dimension: words,
        } => named.as_str() == pack && written == symbol && words == dimension,
        UnitProblem::SymbolTaken {
            symbol: written,
            packs,
        } => written == symbol && packs.iter().any(|named| named.as_str() == pack),
        UnitProblem::DimensionTaken {
            dimension: named,
            packs,
        } => named.as_str() == dimension && packs.iter().any(|known| known.as_str() == pack),
        UnitProblem::BaseMissing {
            pack: known,
            dimension: named,
        } => known.as_str() == pack && named.as_str() == dimension,
        _ => false,
    }
}

/// Whether a unit of `table` is what this declaration declares.
fn is_declared_as(table: &UnitTable, unit: &Unit, declaration: &UnitDecl) -> bool {
    unit.symbol == declaration.symbol
        && unit.factor.cmp_value(&declaration.factor) == Ordering::Equal
        && table.dimension_name(&unit.dimension) == Some(declaration.dimension.as_str())
}

/// The problems as a sorted list of texts, with the packs of each sorted.
fn normalized(problems: &[UnitProblem]) -> Vec<String> {
    let mut texts: Vec<String> = problems
        .iter()
        .map(|problem| {
            let mut problem = problem.clone();
            match &mut problem {
                UnitProblem::SymbolTaken { packs, .. }
                | UnitProblem::DimensionTaken { packs, .. } => packs.sort(),
                _ => {}
            }
            format!("{problem:?}")
        })
        .collect();
    texts.sort();
    texts
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    /// The product units stay first and in place; no symbol is in the table twice; every pack
    /// dimension the table has has a unit whose factor is one; every added unit is a
    /// declaration; and no declaration is dropped silently: it is added or a problem names it.
    #[test]
    fn every_declaration_is_added_or_named_by_a_problem(input in any_input()) {
        let product = UnitTable::product();
        let (table, problems) = add(&product, &input);
        let (kept, added) = table.units().split_at(product.units().len());
        prop_assert_eq!(kept, product.units());
        for (at, unit) in table.units().iter().enumerate() {
            prop_assert!(
                table.units()[..at].iter().all(|before| before.symbol != unit.symbol),
                "`{}` twice", unit.symbol
            );
            if let Dimension::Pack(_) = &unit.dimension {
                prop_assert!(table.units().iter().any(|base| base.dimension == unit.dimension
                    && base.factor.cmp_value(&decimal(1, 0)) == Ordering::Equal));
            }
        }
        for unit in added {
            prop_assert!(
                input.iter().flat_map(|(_, declarations)| declarations).any(|declaration| {
                    is_declared_as(&table, unit, declaration)
                }),
                "{unit:?} was not declared"
            );
        }
        for (id, declarations) in &input {
            for declaration in declarations {
                // Judgment D-24: a declaration that means a unit the table holds (a product
                // unit, or an equal declaration) is that unit.
                let is_added = table
                    .units()
                    .iter()
                    .any(|unit| is_declared_as(&table, unit, declaration));
                let is_named = problems.iter().any(|problem| names(problem, id, declaration));
                prop_assert!(is_added || is_named, "{id}: {declaration:?} is gone silently");
            }
        }
    }

    /// Nothing wins by its place in the input: the packs in the other order give the same
    /// units and the same problems.
    #[test]
    fn the_order_of_the_packs_decides_nothing(input in any_input()) {
        let product = UnitTable::product();
        let (table, problems) = add(&product, &input);
        let reversed: Vec<(&str, Vec<UnitDecl>)> = input.iter().rev().cloned().collect();
        let (other, other_problems) = add(&product, &reversed);
        let sorted = |table: &UnitTable| {
            let mut units = table.units().to_vec();
            units.sort_by(|left, right| left.symbol.cmp(&right.symbol));
            units
        };
        prop_assert_eq!(sorted(&table), sorted(&other));
        prop_assert_eq!(normalized(&problems), normalized(&other_problems));
    }
}
