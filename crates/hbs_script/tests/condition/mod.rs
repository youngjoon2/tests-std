//! `hbs_script::fixtures::condition`: the conditions that the type file and the simulation
//! models of the slice hold as strings (plan 1.2), with ranges counted by hand. These values
//! are what `parse_condition` must give for the same texts.

use hbs_schema::Spanned;
use hbs_schema::fixtures::{decimal, name};
use hbs_script::fixtures::{compare, condition, in_range, number, quantity, word};
use hbs_script::{CompareOp, Condition, ConditionTest, Operand, ValueExpr};

use crate::support::range;

fn named(text: &str, start: usize, end: usize) -> Spanned<hbs_schema::Name> {
    Spanned {
        value: name(text),
        range: range(start, end),
    }
}

fn word_at(text: &str, start: usize, end: usize) -> Spanned<ValueExpr> {
    Spanned {
        value: ValueExpr::Word(name(text)),
        range: range(start, end),
    }
}

/// `safe.confirm` of the type file: a bare name on the left.
#[test]
fn output_is_off() {
    // `output` 0..6, `==` 7..9, `off` 10..13.
    let built = condition(
        "output == off",
        &["output"],
        compare(CompareOp::Eq, word("off")),
    );
    let expected = Condition {
        range: range(0, 13),
        left: Operand::Bare(named("output", 0, 6)),
        test: ConditionTest::Compare {
            op: Spanned {
                value: CompareOp::Eq,
                range: range(7, 9),
            },
            value: word_at("off", 10, 13),
        },
    };
    assert_eq!(built, expected);
}

/// The `when` entry of the twin readings `voltage` and `current`.
#[test]
fn output_is_on() {
    let built = condition(
        "output == on",
        &["output"],
        compare(CompareOp::Eq, word("on")),
    );
    assert_eq!(built.range, range(0, 12));
    assert_eq!(built.left, Operand::Bare(named("output", 0, 6)));
    let ConditionTest::Compare { value, .. } = &built.test else {
        panic!("not a comparison: {built:?}");
    };
    assert_eq!(*value, word_at("on", 10, 12));
}

/// The first `when` entry of the rule of both simulation models.
#[test]
fn the_output_of_main_is_on() {
    // `main` 0..4, `output` 5..11, `==` 12..14, `on` 15..17.
    let built = condition(
        "main.output == on",
        &["main", "output"],
        compare(CompareOp::Eq, word("on")),
    );
    let expected = Condition {
        range: range(0, 17),
        left: Operand::Reading {
            role: named("main", 0, 4),
            reading: named("output", 5, 11),
            field: None,
            args: Vec::new(),
        },
        test: ConditionTest::Compare {
            op: Spanned {
                value: CompareOp::Eq,
                range: range(12, 14),
            },
            value: word_at("on", 15, 17),
        },
    };
    assert_eq!(built, expected);
}

/// The second `when` entry of the rule of both simulation models.
#[test]
fn the_voltage_of_main_is_nine_volts_or_more() {
    // `main` 0..4, `voltage` 5..12, `>=` 13..15, `9 V` 16..19 with the unit at 18..19.
    let built = condition(
        "main.voltage >= 9 V",
        &["main", "voltage"],
        compare(CompareOp::Ge, quantity("9 V", 9, 0, "V")),
    );
    let expected = Condition {
        range: range(0, 19),
        left: Operand::Reading {
            role: named("main", 0, 4),
            reading: named("voltage", 5, 12),
            field: None,
            args: Vec::new(),
        },
        test: ConditionTest::Compare {
            op: Spanned {
                value: CompareOp::Ge,
                range: range(13, 15),
            },
            value: Spanned {
                value: ValueExpr::Quantity {
                    number: decimal(9, 0),
                    unit: Spanned {
                        value: "V".to_owned(),
                        range: range(18, 19),
                    },
                },
                range: range(16, 19),
            },
        },
    };
    assert_eq!(built, expected);
}

#[test]
fn a_field_and_a_range() {
    // `main` 0..4, `setpoint` 5..13, `voltage` 14..21, `in` 22..24, `11 V` 25..29, `..`
    // 30..32, `13.5 V` 33..39.
    let built = condition(
        "main.setpoint.voltage in 11 V .. 13.5 V",
        &["main", "setpoint", "voltage"],
        in_range(
            quantity("11 V", 11, 0, "V"),
            quantity("13.5 V", 135, 1, "V"),
        ),
    );
    assert_eq!(built.range, range(0, 39));
    assert_eq!(
        built.left,
        Operand::Reading {
            role: named("main", 0, 4),
            reading: named("setpoint", 5, 13),
            field: Some(named("voltage", 14, 21)),
            args: Vec::new(),
        }
    );
    let ConditionTest::InRange { low, high } = &built.test else {
        panic!("not a range: {built:?}");
    };
    assert_eq!(low.range, range(25, 29));
    assert_eq!(high.range, range(33, 39));
    assert_eq!(
        high.value,
        ValueExpr::Quantity {
            number: decimal(135, 1),
            unit: Spanned {
                value: "V".to_owned(),
                range: range(38, 39),
            },
        }
    );
}

#[test]
fn every_operator_is_found_by_its_own_spelling() {
    let cases = [
        (CompareOp::Eq, "count == 3"),
        (CompareOp::Ne, "count != 3"),
        (CompareOp::Lt, "count < 3"),
        (CompareOp::Le, "count <= 3"),
        (CompareOp::Gt, "count > 3"),
        (CompareOp::Ge, "count >= 3"),
    ];
    for (op, text) in cases {
        let built = condition(text, &["count"], compare(op, number("3", 3, 0)));
        let ConditionTest::Compare { op: found, value } = &built.test else {
            panic!("not a comparison: {built:?}");
        };
        assert_eq!(found.value, op);
        assert_eq!(
            &text[found.range.start..found.range.end],
            text.split(' ').nth(1).unwrap()
        );
        assert_eq!(value.value, ValueExpr::Number(decimal(3, 0)));
        assert_eq!(value.range, range(text.len() - 1, text.len()));
    }
}

/// The range of a condition is the condition, without the spaces around it.
#[test]
fn spaces_around_the_condition_are_outside_its_range() {
    let built = condition(
        "  output == on ",
        &["output"],
        compare(CompareOp::Eq, word("on")),
    );
    assert_eq!(built.range, range(2, 14));
}

#[test]
#[should_panic(expected = "condition: `output == on`: `<` does not stand at byte 7")]
fn an_operator_that_is_not_the_written_one_is_refused() {
    condition(
        "output == on",
        &["output"],
        compare(CompareOp::Lt, word("on")),
    );
}

#[test]
#[should_panic(expected = "condition: `output > = on`: `>=` does not stand at byte 7")]
fn an_operator_cut_by_a_space_is_refused() {
    condition(
        "output > = on",
        &["output"],
        compare(CompareOp::Ge, word("on")),
    );
}

#[test]
#[should_panic(expected = "condition: `output <= on`: `<` at byte 7 is not a token of its own")]
fn an_operator_that_is_the_start_of_a_longer_one_is_refused() {
    condition(
        "output <= on",
        &["output"],
        compare(CompareOp::Lt, word("on")),
    );
}

#[test]
#[should_panic(expected = "condition: `main.output == on`: `output` does not stand at byte 0")]
fn a_left_operand_with_fewer_names_than_the_text_is_refused() {
    condition(
        "main.output == on",
        &["output"],
        compare(CompareOp::Eq, word("on")),
    );
}

#[test]
#[should_panic(expected = "condition: `output == on now`: ` now` at byte 12 was not declared")]
fn text_after_the_declared_condition_is_refused() {
    condition(
        "output == on now",
        &["output"],
        compare(CompareOp::Eq, word("on")),
    );
}

#[test]
#[should_panic(
    expected = "hbs_script::fixtures::quantity: `9 V` is not a number followed by the unit `A`"
)]
fn a_quantity_whose_text_does_not_end_with_its_unit_is_refused() {
    quantity("9 V", 9, 0, "A");
}

#[test]
#[should_panic(expected = "hbs_script::fixtures::word: `9 V` is not a name")]
fn a_word_that_is_not_a_name_is_refused() {
    word("9 V");
}
