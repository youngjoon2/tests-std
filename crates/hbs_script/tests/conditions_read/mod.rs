//! `parse_condition` (contract 15, section 6): the four conditions of plan 1.2 against the
//! values `fixtures::condition` builds by hand, every row of the table of section 6, and the
//! same grammar on an `expect` or `always` line of a document (section 8, number 10).

use hbs_schema::fixtures::{decimal, name};
use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity, Spanned};
use hbs_script::fixtures::{compare, condition, in_range, number, quantity, word};
use hbs_script::{
    CompareOp, ConditionTest, Judge, Node, NodeKind, Operand, ScriptKind, UnsupportedKind,
    ValueExpr, parse, parse_condition,
};
use hbs_text::fixtures::document_lf;

use crate::support::{moved, moved_condition, range, unheld};

/// The finding `parse_condition` gives: every one is a syntax error without data.
fn finding(kind: ScriptKind, start: usize, end: usize) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        layer: Layer::Syntax,
        kind: DiagnosticKind(kind.as_str()),
        range: range(start, end),
        message: String::new(),
        data: DiagnosticData::None,
    }
}

fn refused(text: &str) -> Diagnostic {
    match parse_condition(text) {
        Ok(read) => panic!("`{text}` was read as {read:?}"),
        Err(finding) => finding,
    }
}

fn compared(text: &str) -> Spanned<ValueExpr> {
    match parse_condition(text) {
        Ok(read) => match read.test {
            ConditionTest::Compare { value, .. } => value,
            other => panic!("`{text}` is not a comparison: {other:?}"),
        },
        Err(finding) => panic!("`{text}` was refused: {finding:?}"),
    }
}

// The four conditions of plan 1.2.

#[test]
fn the_four_conditions_of_the_plan_read_as_their_fixtures() {
    let cases = [
        (
            "output == off",
            condition(
                "output == off",
                &["output"],
                compare(CompareOp::Eq, word("off")),
            ),
        ),
        (
            "output == on",
            condition(
                "output == on",
                &["output"],
                compare(CompareOp::Eq, word("on")),
            ),
        ),
        (
            "main.output == on",
            condition(
                "main.output == on",
                &["main", "output"],
                compare(CompareOp::Eq, word("on")),
            ),
        ),
        (
            "main.voltage >= 9 V",
            condition(
                "main.voltage >= 9 V",
                &["main", "voltage"],
                compare(CompareOp::Ge, quantity("9 V", 9, 0, "V")),
            ),
        ),
    ];
    for (text, expected) in cases {
        assert_eq!(parse_condition(text), Ok(expected), "{text}");
    }
}

// Section 6, the first row: the grammar, with a number, a quantity or a word.

#[test]
fn every_operator_reads_as_its_comparison() {
    let cases = [
        ("count == 3", CompareOp::Eq),
        ("count != 3", CompareOp::Ne),
        ("count < 3", CompareOp::Lt),
        ("count <= 3", CompareOp::Le),
        ("count > 3", CompareOp::Gt),
        ("count >= 3", CompareOp::Ge),
    ];
    for (text, op) in cases {
        let expected = condition(text, &["count"], compare(op, number("3", 3, 0)));
        assert_eq!(parse_condition(text), Ok(expected), "{text}");
    }
}

#[test]
fn a_field_and_a_range_of_quantities() {
    let text = "main.setpoint.voltage in 11 V .. 13.5 V";
    let expected = condition(
        text,
        &["main", "setpoint", "voltage"],
        in_range(
            quantity("11 V", 11, 0, "V"),
            quantity("13.5 V", 135, 1, "V"),
        ),
    );
    assert_eq!(parse_condition(text), Ok(expected));
}

/// An attached unit, a plain number, and spaces around the condition: the range of the
/// condition leaves the spaces out.
#[test]
fn an_attached_unit_a_plain_number_and_spaces_around() {
    // `main.current` 2..14, `in` 15..17, `0.1A` 18..22, `..` 23..25, `2` 26..27.
    let read = parse_condition("  main.current in 0.1A .. 2 ").unwrap();
    assert_eq!(read.range, range(2, 27));
    let ConditionTest::InRange { low, high } = &read.test else {
        panic!("not a range: {read:?}");
    };
    assert_eq!(low.range, range(18, 22));
    assert_eq!(
        low.value,
        ValueExpr::Quantity {
            number: decimal(1, 1),
            unit: Spanned {
                value: "A".to_owned(),
                range: range(21, 22),
            },
        }
    );
    assert_eq!(high.range, range(26, 27));
    assert_eq!(high.value, ValueExpr::Number(decimal(2, 0)));
}

/// The unit is the word as written and is not looked up (contract 15, section 5.3).
#[test]
fn a_unit_is_the_word_as_written() {
    let value = compared("speed > 3 furlongs");
    let ValueExpr::Quantity { unit, .. } = &value.value else {
        panic!("not a quantity: {value:?}");
    };
    assert_eq!(unit.value, "furlongs");
    // `1e3` is the number 1 with the unit `e3`.
    assert_eq!(
        compared("level == 1e3").value,
        ValueExpr::Quantity {
            number: decimal(1, 0),
            unit: Spanned {
                value: "e3".to_owned(),
                range: range(10, 12),
            },
        }
    );
    // The number keeps its spelling: `-12.0` is (-120, 1).
    let ValueExpr::Quantity { number, .. } = compared("main.voltage > -12.0V").value else {
        panic!("not a quantity");
    };
    assert_eq!(number, decimal(-120, 1));
}

/// A word after a number is no unit when it is the keyword `for`; the condition then goes on
/// as a form of a later contract.
#[test]
fn the_keyword_for_is_not_a_unit() {
    assert_eq!(
        refused("main.current < 5 for 2 s"),
        finding(ScriptKind::NotSupportedYet, 0, 24)
    );
}

#[test]
fn a_bare_name_and_a_word() {
    let read = parse_condition("state != idle").unwrap();
    assert_eq!(
        read.left,
        Operand::Bare(Spanned {
            value: name("state"),
            range: range(0, 5),
        })
    );
    let ConditionTest::Compare { value, .. } = &read.test else {
        panic!("not a comparison: {read:?}");
    };
    assert_eq!(value.value, ValueExpr::Word(name("idle")));
}

// Section 6, the second row: forms of a later contract.

#[test]
fn every_form_of_a_later_contract_is_not_supported_yet_over_all_tokens() {
    let cases = [
        // A call or a reference on the left.
        "call acme.adc_read ch=1 in 1.1 V .. 1.3 V",
        "$v_fw == 3300 mV",
        // A source without a comparison.
        "main.output",
        // `contains` and `matches`.
        "box.line contains \"BOOT OK\"",
        "box.line matches 'BOOT*'",
        // Arguments of the reading.
        "box.frame id=0x123",
        "box.frame id = 7",
        "box.frame id =7",
        // Values of a later contract.
        "main.voltage == 0x30",
        "main.voltage == 0b11",
        "main.voltage == 1_000",
        "box.line == \"text\"",
        "box.line == 'it''s'",
        "box.data == hex\"DE AD\"",
        "main.voltage == $dut.rail.vbat.nominal",
        "main.voltage == 12 V +- 100 mV",
        "main.voltage in $low .. 13 V",
        // `for` after the comparison or the range.
        "main.current in 0.1 A .. 0.5 A for 200 ms",
        "main.output == on for 1 s",
    ];
    for text in cases {
        assert_eq!(
            refused(text),
            finding(ScriptKind::NotSupportedYet, 0, text.len()),
            "{text}"
        );
    }
    // Spaces around the tokens are outside the range.
    assert_eq!(
        refused(" main.output  "),
        finding(ScriptKind::NotSupportedYet, 1, 12)
    );
}

// Section 6, the third row: numbers the format refuses.

#[test]
fn a_refused_number_is_number_invalid_on_its_piece() {
    let too_precise = format!("count == 1.{}1", "0".repeat(30));
    let too_large = format!("count == {}", "9".repeat(40));
    let cases = [
        ("main.voltage == 012V", 16, 20),
        ("main.voltage >= 5.", 16, 18),
        ("main.voltage in .5 V .. 1 V", 16, 18),
        ("main.voltage in 1 V .. 00 V", 23, 25),
        // `..` is a token of its own: glued to numbers it leaves a number with no fraction.
        ("main.current in 1..2", 16, 20),
        ("count == 1 +- 012", 14, 17),
        (too_precise.as_str(), 9, 42),
        (too_large.as_str(), 9, 49),
    ];
    for (text, start, end) in cases {
        assert_eq!(
            refused(text),
            finding(ScriptKind::NumberInvalid, start, end),
            "{text}"
        );
    }
}

// Section 6, the fourth row: anything else.

#[test]
fn anything_else_is_line_invalid_over_all_tokens() {
    let cases = [
        // Operators are tokens of their own.
        "main.output==on",
        "main.output ==on",
        // The grammar is not complete.
        "main.output ==",
        "main.current in 0.1 A",
        "main.current in 0.1 A ..",
        "main.output = on",
        // Something is left after the condition.
        "main.output == on off",
        "main.current in 1 .. 2 3",
        // The left side is not one, two or three names.
        "5 == 3",
        "a.b.c.d == 1",
        "main. == 1",
        // The value is not a value: `#` is a letter here, and an open quote runs to the end.
        "main.output == #on",
        "main.output == on#",
        "main.output == \"open",
        "main.output == +-",
        "main.output == 5 +-",
        "main.output == x.y",
    ];
    for text in cases {
        assert_eq!(
            refused(text),
            finding(ScriptKind::LineInvalid, 0, text.len()),
            "{text}"
        );
    }
}

#[test]
fn a_text_without_a_token_is_line_invalid_at_zero() {
    for text in ["", " ", "    "] {
        assert_eq!(
            refused(text),
            finding(ScriptKind::LineInvalid, 0, 0),
            "{text:?}"
        );
    }
}

// Section 5.2 in a condition.

#[test]
fn a_letter_a_line_may_not_hold_is_refused_at_that_letter() {
    let cases = [
        ("main.output\t== on", ScriptKind::TabInLine, 11, 12),
        ("main.output ==\ton", ScriptKind::TabInLine, 14, 15),
        ("main.voltage > 9\u{a0}V", ScriptKind::SpaceNotAscii, 16, 18),
        (
            "main.voltage > 9\u{3000}V",
            ScriptKind::SpaceNotAscii,
            16,
            19,
        ),
        (
            "box.line == \u{201c}x\u{201d}",
            ScriptKind::QuoteNotAscii,
            12,
            15,
        ),
        (
            "box.line == \u{2018}x\u{2019}",
            ScriptKind::QuoteNotAscii,
            12,
            15,
        ),
        // The first such letter decides, whatever comes after it.
        ("a\u{2019}b\tc", ScriptKind::QuoteNotAscii, 1, 4),
    ];
    for (text, kind, start, end) in cases {
        assert_eq!(refused(text), finding(kind, start, end), "{text:?}");
    }
}

/// Inside quotes these letters are letters: the condition is then a form of a later contract.
#[test]
fn a_letter_inside_quotes_is_a_letter() {
    let text = "box.line contains \"a\tb \u{201c}c\u{201d}\"";
    assert_eq!(
        refused(text),
        finding(ScriptKind::NotSupportedYet, 0, text.len())
    );
}

// Section 8, number 10: an `expect` or `always` line reads its condition with the same
// grammar.

/// Line 2 of a document whose line 2 is `  <keyword> <text>` under a test, the findings of
/// the document, and the offset of `text` in it.
fn on_a_line(keyword: &str, text: &str) -> (Node, Vec<Diagnostic>, usize) {
    let head = format!("test t\n  {keyword} ");
    let document = document_lf(&format!("{head}{text}\n"));
    let script = parse(&document);
    let line = script.nodes[0].children[0].clone();
    (line, script.diagnostics, head.len())
}

#[test]
fn a_condition_reads_the_same_alone_and_on_a_line() {
    let texts = [
        "output == off",
        "main.output == on",
        "main.voltage >= 9 V",
        "main.setpoint.voltage in 11 V .. 13.5 V",
        "main.current in 0.1A .. 2",
        "main.output",
        "box.line contains \"BOOT OK\"",
        "main.voltage == 12 V +- 100 mV",
        "main.current in 0.1 A .. 0.5 A for 200 ms",
        "main.voltage == 012V",
        "count == 1 +- 012",
        "main.output==on",
        "main.output == \"open # not a comment inside quotes",
        "5 == 3",
        "",
        "main.output\t== on",
        "box.line == \u{201c}x\u{201d}",
    ];
    for keyword in ["expect", "always"] {
        for text in texts {
            let (line, diagnostics, at) = on_a_line(keyword, text);
            match parse_condition(text) {
                Ok(alone) => {
                    let alone = moved_condition(&alone, at);
                    let judge = Judge {
                        condition: alone,
                        hold: None,
                    };
                    let expected = if keyword == "expect" {
                        NodeKind::Expect(judge)
                    } else {
                        NodeKind::Always(judge)
                    };
                    assert_eq!(line.kind, expected, "{keyword} {text}");
                    assert!(diagnostics.is_empty(), "{keyword} {text}");
                }
                Err(alone) => {
                    assert_eq!(diagnostics.len(), 1, "{keyword} {text}");
                    let on_line = &diagnostics[0];
                    assert_eq!(on_line.kind, alone.kind, "{keyword} {text}");
                    let kind = alone.kind.0;
                    if kind == ScriptKind::NotSupportedYet.as_str() {
                        let unsupported = NodeKind::Unsupported(UnsupportedKind::Form);
                        assert_eq!(line.kind, unsupported, "{keyword} {text}");
                    } else {
                        assert_eq!(line.kind, NodeKind::Broken, "{keyword} {text}");
                    }
                    if kind == ScriptKind::NotSupportedYet.as_str()
                        || kind == ScriptKind::LineInvalid.as_str()
                    {
                        assert_eq!(on_line.range, line.range, "{keyword} {text}");
                    } else {
                        // A number, a tab or a curly quote: the same place in the line.
                        assert_eq!(on_line.range, moved(alone.range, at), "{keyword} {text}");
                    }
                }
            }
        }
    }
}

/// On a line a `#` that starts a token starts a comment; in a string it is a letter. The
/// condition before the comment reads as the same text without it.
#[test]
fn a_comment_after_a_condition_on_a_line_is_not_part_of_it() {
    let (line, diagnostics, at) = on_a_line("expect", "main.output == on # checked");
    let alone = parse_condition("main.output == on").unwrap();
    assert_eq!(
        line.kind,
        NodeKind::Expect(unheld(moved_condition(&alone, at)))
    );
    assert!(diagnostics.is_empty());
    assert_eq!(
        refused("main.output == on # checked"),
        finding(ScriptKind::LineInvalid, 0, 27)
    );
}

/// The range of a condition on a line runs from its left side to its last value.
#[test]
fn the_range_of_a_condition_on_a_line_is_the_condition() {
    let text = "main.voltage in 11 V .. 13 V";
    let (line, _, at) = on_a_line("always", text);
    let expected = condition(
        text,
        &["main", "voltage"],
        in_range(quantity("11 V", 11, 0, "V"), quantity("13 V", 13, 0, "V")),
    );
    assert_eq!(expected.range, range(0, 28));
    assert_eq!(
        line.kind,
        NodeKind::Always(unheld(moved_condition(&expected, at)))
    );
    assert_eq!(line.range, range(at - 7, at + 28));
}
