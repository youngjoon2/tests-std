//! `parse_condition` (section 21, and the table of section 6 where section 21 keeps it): the
//! four conditions of plan 1.2 and every form of contract 22 against the values
//! `fixtures::condition_of` builds by hand, every way a text is refused, and the same grammar
//! on the judging lines of a document (section 8, number 10).

use hbs_schema::fixtures::{decimal, name};
use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity, Spanned};
use hbs_script::fixtures::{
    bytes, call_source, compare, condition, condition_of, contains, dut, in_range, integer,
    matches, number, occurs, quantity, raw, reading, reference, reference_source, text, toleranced,
    word,
};
use hbs_script::{
    CompareOp, ConditionTest, Judge, Node, NodeKind, Operand, Radix, ScriptKind, ValueExpr, parse,
    parse_condition,
};
use hbs_text::fixtures::document_lf;

use crate::support::{moved, moved_condition, range, unheld};

/// The finding `parse_condition` gives: every one is a syntax error without data.
fn finding(kind: ScriptKind, start: usize, end: usize) -> Diagnostic {
    Diagnostic::paired(
        Severity::Error,
        Layer::Syntax,
        DiagnosticKind(kind.as_str()),
        range(start, end),
        hbs_schema::language::LocalizedText {
            english: String::new(),
            korean: String::new(),
        },
        DiagnosticData::None,
    )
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

/// The unit is the word as written and is not looked up (section 17.4).
#[test]
fn a_unit_is_the_word_as_written() {
    let value = compared("speed > 3 furlongs");
    let ValueExpr::Quantity { unit, .. } = &value.value else {
        panic!("not a quantity: {value:?}");
    };
    assert_eq!(unit.value, "furlongs");
    // `1e3` is the number 1 with the unit `e3`, and `1__0` the number 1 with `__0`.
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
    assert_eq!(
        compared("level == 1__0").value,
        ValueExpr::Quantity {
            number: decimal(1, 0),
            unit: Spanned {
                value: "__0".to_owned(),
                range: range(10, 13),
            },
        }
    );
    // The number keeps its spelling: `-12.0` is (-120, 1).
    let ValueExpr::Quantity { number, .. } = compared("main.voltage > -12.0V").value else {
        panic!("not a quantity");
    };
    assert_eq!(number, decimal(-120, 1));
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

// Section 21: every source, test and value form of contract 22.

#[test]
fn every_form_of_contract_22_reads_as_its_fixture() {
    let cases = [
        (
            "call acme.adc_read ch=1 in 1.1 V .. 1.3 V",
            call_source("acme.adc_read", None, vec![("ch", number("1", 1, 0))]),
            in_range(quantity("1.1 V", 11, 1, "V"), quantity("1.3 V", 13, 1, "V")),
        ),
        (
            "call power_check 5 V",
            call_source("power_check", Some(quantity("5 V", 5, 0, "V")), Vec::new()),
            occurs(),
        ),
        (
            "$v_fw == 3300 mV",
            reference_source("$v_fw", "v_fw", None),
            compare(CompareOp::Eq, quantity("3300 mV", 3300, 0, "mV")),
        ),
        (
            "$limit.max >= 2 A",
            reference_source("$limit.max", "limit", Some("max")),
            compare(CompareOp::Ge, quantity("2 A", 2, 0, "A")),
        ),
        (
            "main.output",
            reading(&["main", "output"], Vec::new()),
            occurs(),
        ),
        (
            "box.line contains \"BOOT OK\"",
            reading(&["box", "line"], Vec::new()),
            contains(text("\"BOOT OK\"", "BOOT OK")),
        ),
        (
            "box.line matches 'BOOT*'",
            reading(&["box", "line"], Vec::new()),
            matches(raw("'BOOT*'", "BOOT*")),
        ),
        (
            "box.frame id=0x123",
            reading(
                &["box", "frame"],
                vec![("id", integer("0x123", 0x123, Radix::Hex))],
            ),
            occurs(),
        ),
        (
            "box.frame id = 7",
            reading(&["box", "frame"], vec![("id", number("7", 7, 0))]),
            occurs(),
        ),
        (
            "box.frame id =7 mask= 3 == 1",
            reading(
                &["box", "frame"],
                vec![("id", number("7", 7, 0)), ("mask", number("3", 3, 0))],
            ),
            compare(CompareOp::Eq, number("1", 1, 0)),
        ),
        (
            "probe.var name=\"boot_state\" == 3",
            reading(
                &["probe", "var"],
                vec![("name", text("\"boot_state\"", "boot_state"))],
            ),
            compare(CompareOp::Eq, number("3", 3, 0)),
        ),
        (
            "main.voltage == 0x30",
            reading(&["main", "voltage"], Vec::new()),
            compare(CompareOp::Eq, integer("0x30", 0x30, Radix::Hex)),
        ),
        (
            "main.voltage == 0b11",
            reading(&["main", "voltage"], Vec::new()),
            compare(CompareOp::Eq, integer("0b11", 3, Radix::Binary)),
        ),
        (
            "main.voltage == 1_000",
            reading(&["main", "voltage"], Vec::new()),
            compare(CompareOp::Eq, number("1_000", 1000, 0)),
        ),
        (
            "box.line == 'it''s'",
            reading(&["box", "line"], Vec::new()),
            compare(CompareOp::Eq, raw("'it''s'", "it's")),
        ),
        (
            "box.data == hex\"DE AD\"",
            reading(&["box", "data"], Vec::new()),
            compare(CompareOp::Eq, bytes("hex\"DE AD\"", &[0xDE, 0xAD])),
        ),
        (
            "main.voltage == $dut.rail.vbat.nominal",
            reading(&["main", "voltage"], Vec::new()),
            compare(
                CompareOp::Eq,
                dut("$dut.rail.vbat.nominal", &["rail", "vbat", "nominal"]),
            ),
        ),
        (
            "main.voltage == 12 V +- 100 mV",
            reading(&["main", "voltage"], Vec::new()),
            compare(
                CompareOp::Eq,
                toleranced(
                    quantity("12 V", 12, 0, "V"),
                    quantity("100 mV", 100, 0, "mV"),
                ),
            ),
        ),
        (
            "main.voltage in $low .. 13 V",
            reading(&["main", "voltage"], Vec::new()),
            in_range(reference("$low", "low", None), quantity("13 V", 13, 0, "V")),
        ),
    ];
    for (text, source, check) in cases {
        assert_eq!(
            parse_condition(text),
            Ok(condition_of(text, source, check)),
            "{text}"
        );
    }
}

/// Section 21: the range of a source alone ends with its last argument.
#[test]
fn the_range_of_a_source_alone_ends_with_its_arguments() {
    let read = parse_condition("box.frame id=0x123 ").unwrap();
    assert_eq!(read.range, range(0, 18));
    let read = parse_condition("call acme.reset").unwrap();
    assert_eq!(read.range, range(0, 15));
}

/// A text value is decoded: the escapes of section 17.7, and inside quotes the letters of
/// section 5.2 are letters.
#[test]
fn a_text_is_decoded_and_its_letters_are_letters() {
    assert_eq!(
        compared("box.line == \"a\\\"b\\\\c\\n\\r\\t\\x41\"").value,
        ValueExpr::Text("a\"b\\c\n\r\tA".to_owned())
    );
    let read = parse_condition("box.line contains \"a\tb \u{201c}c\u{201d}\"").unwrap();
    assert_eq!(
        read.test,
        ConditionTest::Contains(Spanned {
            value: ValueExpr::Text("a\tb \u{201c}c\u{201d}".to_owned()),
            range: range(18, 31),
        })
    );
}

/// Section 21: a line's words after the condition are not read here; `$dut.` is no source.
#[test]
fn what_the_line_reads_after_a_condition_is_line_invalid_alone() {
    let cases = [
        "main.current < 5 for 2 s",
        "main.current in 0.1 A .. 0.5 A for 200 ms",
        "main.output == on for 1 s",
        "uart.line contains \"A\" then uart.line contains \"B\"",
        "main.output == on timeout 5 s",
        "$dut.rail.vbat.nominal == 12 V",
        "$a.b.c == 1",
        "call == 3",
    ];
    for text in cases {
        assert_eq!(
            refused(text),
            finding(ScriptKind::LineInvalid, 0, text.len()),
            "{text}"
        );
    }
}

// Section 17.4: numbers the format refuses, and units on a number with a prefix.

#[test]
fn a_refused_number_is_number_invalid_on_its_piece() {
    let too_precise = format!("count == 1.{}1", "0".repeat(30));
    let too_large = format!("count == {}", "9".repeat(40));
    let cases = [
        ("main.voltage == 012V", 16, 20),
        ("main.voltage >= 5.", 16, 18),
        ("main.voltage in .5 V .. 1 V", 16, 18),
        ("main.voltage in 1 V .. 00 V", 23, 25),
        // `..` is a piece of its own: glued to numbers it leaves a number with no fraction.
        ("main.current in 1..2", 16, 20),
        ("count == 1 +- 012", 14, 17),
        ("count == 0_1", 9, 12),
        ("count == -0x0C", 9, 14),
        ("count == 0b102", 9, 14),
        ("count == 0x1_", 9, 13),
        ("count == 0x100000000000000000000000000000000", 9, 44),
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

#[test]
fn a_unit_after_a_prefixed_number_is_unit_on_radix_on_the_unit() {
    assert_eq!(
        refused("count == 0x10V"),
        finding(ScriptKind::UnitOnRadix, 13, 14)
    );
    assert_eq!(
        refused("count == 0b10 ms"),
        finding(ScriptKind::UnitOnRadix, 14, 16)
    );
    // A comparison is no unit.
    assert!(parse_condition("bus.read mask=0xF0 == 0x30").is_ok());
}

/// Sections 17.6 and 17.7: a unit outside ASCII, and an escape the format does not have.
#[test]
fn a_unit_outside_ascii_and_a_wrong_escape_have_their_own_findings() {
    assert_eq!(
        refused("dmm.resistance > 10 k\u{2126}"),
        finding(ScriptKind::UnitNotAscii, 20, 24)
    );
    assert_eq!(
        refused("main.current < 500\u{b5}A"),
        finding(ScriptKind::UnitNotAscii, 18, 21)
    );
    assert_eq!(
        refused("box.line == \"C:\\path\""),
        finding(ScriptKind::EscapeInvalid, 15, 17)
    );
    assert_eq!(
        refused("box.line == \"\\x80\""),
        finding(ScriptKind::EscapeInvalid, 13, 17)
    );
    assert_eq!(
        refused("box.line == \"\\x4\""),
        finding(ScriptKind::EscapeInvalid, 13, 15)
    );
}

#[test]
fn anything_else_is_line_invalid_over_all_tokens() {
    let cases = [
        // Operators are pieces of their own.
        "main.output==on",
        "main.output ==on",
        // The grammar is not complete.
        "main.output ==",
        "main.current in 0.1 A",
        "main.current in 0.1 A ..",
        "main.output = on",
        "box.line contains",
        // Something is left after the condition.
        "main.output == on off",
        "main.current in 1 .. 2 3",
        // The left side is not a source.
        "5 == 3",
        "a.b.c.d == 1",
        "main. == 1",
        "\"main\" == 1",
        // The value is not a value: `#` is a letter here, an open quote runs to the end, a
        // quote covers part of a piece, `hex` holds an odd digit, and `+-` comes twice.
        "main.output == #on",
        "main.output == on#",
        "main.output == \"open",
        "main.output == a\"b\"",
        "main.output == hex\"ABC\"",
        "main.output == hex\"AB  CD\"",
        "main.output == +-",
        "main.output == 5 +-",
        "main.output == 1 +- 2 +- 3",
        "main.output == x.y",
        "main.output == $dut",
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

// Section 8, number 10: a judging line reads its condition with the same grammar.

/// The places a condition stands on a line: the line before the condition, the text after
/// it, and how the line's kind holds the condition. The judging lines stand in a window, the
/// others in a test, so that the place gives no finding of its own.
struct LinePlace {
    head: &'static str,
    tail: &'static str,
    kind: fn(&NodeKind) -> Option<&hbs_script::Condition>,
}

fn judged(kind: &NodeKind) -> Option<&hbs_script::Condition> {
    match kind {
        NodeKind::Expect(judge) | NodeKind::Always(judge) | NodeKind::Never(judge) => {
            (judge.hold.is_none()).then_some(&judge.condition)
        }
        _ => None,
    }
}

fn watched(kind: &NodeKind) -> Option<&hbs_script::Condition> {
    match kind {
        NodeKind::Watch { condition, .. } => Some(condition),
        _ => None,
    }
}

fn awaited(kind: &NodeKind) -> Option<&hbs_script::Condition> {
    match kind {
        NodeKind::WaitUntil { condition, .. } => Some(condition),
        _ => None,
    }
}

const PLACES: [LinePlace; 5] = [
    LinePlace {
        head: "test t\n  main.on\n    within 1 s\n      expect ",
        tail: "",
        kind: judged,
    },
    LinePlace {
        head: "test t\n  main.on\n    within 1 s\n      always ",
        tail: "",
        kind: judged,
    },
    LinePlace {
        head: "test t\n  main.on\n    within 1 s\n      never ",
        tail: "",
        kind: judged,
    },
    LinePlace {
        head: "test t\n  watch always ",
        tail: "",
        kind: watched,
    },
    LinePlace {
        head: "test t\n  wait until ",
        tail: " timeout 1 s",
        kind: awaited,
    },
];

/// The node of the last line of a document, its findings, and the offset of the condition.
fn on_a_line(place: &LinePlace, text: &str) -> (Node, Vec<Diagnostic>, usize) {
    let document = document_lf(&format!("{}{text}{}\n", place.head, place.tail));
    let script = parse(&document);
    let mut node = &script.nodes[0];
    while let Some(last) = node.children.last() {
        node = last;
    }
    (node.clone(), script.diagnostics, place.head.len())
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
        "box.frame id=0x123",
        "box.line contains \"BOOT OK\"",
        "box.line matches 'BOOT*'",
        "main.voltage == 12 V +- 100 mV",
        "call acme.adc_read ch=1 in 1.1 V .. 1.3 V",
        "$v >= 11.5 V",
        "main.voltage == 012V",
        "count == 1 +- 012",
        "count == 0x10 ms",
        "dmm.resistance > 10 k\u{2126}",
        "box.line == \"C:\\path\"",
        "main.output==on",
        "main.output == \"open # not a comment inside quotes",
        "5 == 3",
        "",
        "main.output\t== on",
        "box.line == \u{201c}x\u{201d}",
    ];
    for place in &PLACES {
        for text in texts {
            let (line, diagnostics, at) = on_a_line(place, text);
            let label = format!("{}{text}{}", place.head.trim_start(), place.tail);
            match parse_condition(text) {
                Ok(alone) => {
                    assert_eq!(
                        (place.kind)(&line.kind),
                        Some(&moved_condition(&alone, at)),
                        "{label}"
                    );
                    assert!(diagnostics.is_empty(), "{label}: {diagnostics:?}");
                }
                Err(alone) => {
                    assert_eq!(diagnostics.len(), 1, "{label}");
                    let on_line = &diagnostics[0];
                    assert_eq!(on_line.kind, alone.kind, "{label}");
                    assert_eq!(line.kind, NodeKind::Broken, "{label}");
                    if alone.kind.0 == ScriptKind::LineInvalid.as_str() {
                        assert_eq!(on_line.range, line.range, "{label}");
                    } else {
                        // A number, a unit, an escape, a tab or a curly quote: the same place
                        // in the line.
                        assert_eq!(on_line.range, moved(alone.range, at), "{label}");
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
    let (line, diagnostics, at) = on_a_line(&PLACES[0], "main.output == on # checked");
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

/// The range of a condition on a line runs from its source to its last value; a hold is the
/// line's, after the condition.
#[test]
fn the_range_of_a_condition_on_a_line_is_the_condition() {
    let text = "main.voltage in 11 V .. 13 V";
    let (line, _, at) = on_a_line(&PLACES[1], text);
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
    let (line, _, at) = on_a_line(&PLACES[0], "main.current < 5 A for 200 ms");
    let NodeKind::Expect(Judge {
        condition: held,
        hold: Some(hold),
        at_end: None,
    }) = &line.kind
    else {
        panic!("not an expectation with a hold: {line:?}");
    };
    assert_eq!(held.range, range(at, at + 18));
    assert_eq!(hold.range, range(at + 23, at + 29));
}
