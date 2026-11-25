//! FX-FMT (judgment 99, GEN-R-13): the register format `reg(...)` of contract 35, 32.3.1,
//! against the hand expectations of `fixtures/s9/register/formats.cases`. FX-CONF: the
//! integer register, a `reg` without a step.
use hbs_bench::template::{
    Order, Register, RegisterLayout, RegisterWidth, TemplateContext as C, TemplatePart as P,
    ValueFormat as F, parse_template,
};
use hbs_schema::{Decimal, Layer, UnitTable};
use hbs_text::ByteRange;

const CASES: &str = include_str!("../../../../fixtures/s9/register/formats.cases");

fn range() -> ByteRange {
    ByteRange { start: 7, end: 90 }
}

fn width_and_sign(word: &str) -> (RegisterWidth, bool) {
    let (sign, bits) = word.split_at(1);
    let width = match bits {
        "8" => RegisterWidth::Bits8,
        "16" => RegisterWidth::Bits16,
        "32" => RegisterWidth::Bits32,
        "64" => RegisterWidth::Bits64,
        _ => panic!("hand case width {word}"),
    };
    (width, sign == "s")
}

fn order(word: &str, first: &str, second: &str) -> Option<Order> {
    match word {
        "-" => None,
        _ if word == first => Some(Order::MostSignificantFirst),
        _ if word == second => Some(Order::LeastSignificantFirst),
        _ => panic!("hand case order {word}"),
    }
}

fn rows() -> impl Iterator<Item = Vec<&'static str>> {
    let mut lines = CASES.lines();
    assert_eq!(lines.next(), Some("hbs-register-formats 2"));
    lines
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split('|').collect())
}

/// The one placeholder's format of `text` parsed alone as a reply template.
fn parsed(text: &str, units: &UnitTable) -> F {
    let parsed = parse_template(text, range(), C::Reply, units);
    assert!(
        parsed.diagnostics.is_empty(),
        "{text}: {:?}",
        parsed.diagnostics
    );
    let Some(template) = parsed.value else {
        panic!("{text}: no template")
    };
    let [part] = &template.parts[..] else {
        panic!("{text}: one placeholder")
    };
    let P::Placeholder { format, .. } = &part.value else {
        panic!("{text}: placeholder")
    };
    format.clone()
}

fn layout(kind: &str, bytes: &str, words: &str) -> RegisterLayout {
    let (width, signed) = width_and_sign(kind);
    RegisterLayout {
        width,
        signed,
        byte_order: order(bytes, "msb_first", "lsb_first"),
        word_order: order(words, "msw_first", "lsw_first"),
    }
}

#[test]
fn every_accepted_register_declaration_keeps_its_width_sign_orders_and_exact_step() {
    // Mutation: a byte or word order is swapped, signedness is lost, the step is rounded or
    // read in another unit, or the precision is not the step's scale.
    let units = UnitTable::product();
    let mut seen = 0;
    for row in rows().filter(|row| row[0] == "ok") {
        let [_, text, kind, bytes, words, step, symbol, precision] = row[..] else {
            panic!("hand case {row:?}");
        };
        let expected = F::Decimal {
            precision: precision.parse().unwrap(),
            unit: units.lookup(symbol).unwrap().clone(),
            register: Some(Register {
                layout: layout(kind, bytes, words),
                step: Decimal::parse(step).unwrap(),
            }),
        };
        assert_eq!(parsed(text, &units), expected, "{text}");
        seen += 1;
    }
    assert_eq!(seen, 9);
}

#[test]
fn a_register_without_a_step_is_an_integer_of_its_width_sign_and_orders() {
    // Mutation (FX-CONF): a register without a step stays the pure layer's key-missing, gets
    // a step of one or a unit, loses its sign, or swaps a byte or word order.
    let units = UnitTable::product();
    let mut seen = 0;
    for row in rows().filter(|row| row[0] == "int") {
        let [_, text, kind, bytes, words] = row[..] else {
            panic!("hand case {row:?}");
        };
        let expected = F::Integer {
            layout: layout(kind, bytes, words),
        };
        assert_eq!(parsed(text, &units), expected, "{text}");
        seen += 1;
    }
    assert_eq!(seen, 6);
}

#[test]
fn a_hand_layout_is_consistent_only_with_the_orders_its_width_needs() {
    // Mutation: `consistent` accepts a word order on one word, a byte order on one byte, or a
    // missing order the width needs.
    let most = Some(Order::MostSignificantFirst);
    for (width, byte_order, word_order, consistent) in [
        (RegisterWidth::Bits8, None, None, true),
        (RegisterWidth::Bits8, most, None, false),
        (RegisterWidth::Bits16, most, None, true),
        (RegisterWidth::Bits16, None, None, false),
        (RegisterWidth::Bits16, most, most, false),
        (RegisterWidth::Bits32, most, most, true),
        (RegisterWidth::Bits32, most, None, false),
        (RegisterWidth::Bits64, None, most, false),
        (RegisterWidth::Bits64, most, most, true),
    ] {
        let layout = RegisterLayout {
            width,
            signed: true,
            byte_order,
            word_order,
        };
        assert_eq!(layout.consistent(), consistent, "{layout:?}");
    }
}

#[test]
fn each_contradictory_or_incomplete_register_declaration_has_its_one_diagnostic() {
    // Mutation: a missing byte order or word order gets a default; a word order on one word
    // or a byte order on one byte is ignored; a unitless, zero or negative step passes.
    let units = UnitTable::product();
    let mut seen = 0;
    for row in rows().filter(|row| row[0] == "bad") {
        let [_, text, kind, why] = row[..] else {
            panic!("hand case {row:?}");
        };
        for context in [C::Send, C::Reply, C::SimRequest, C::SimReply] {
            let parsed = parse_template(text, range(), context, &units);
            assert!(parsed.value.is_none(), "{text} ({why})");
            let [diagnostic] = &parsed.diagnostics[..] else {
                panic!("{text} ({why}): {:?}", parsed.diagnostics)
            };
            assert_eq!(diagnostic.kind.0, kind, "{text} ({why})");
            assert_eq!(diagnostic.range, range(), "{text}");
            let layer = if kind == "template-syntax" {
                Layer::Syntax
            } else {
                Layer::Structure
            };
            assert_eq!(diagnostic.layer, layer, "{text}");
        }
        seen += 1;
    }
    assert_eq!(seen, 26);
}

#[test]
fn register_captures_are_fixed_width_so_adjacent_replies_need_no_separator() {
    // Mutation: a register capture counts as variable, so a binary reply of two registers
    // or a register beside a natural capture is refused as ambiguous.
    let units = UnitTable::product();
    for text in [
        "{v:reg(s16,msb_first,0.01 V)}{i:reg(s32,msb_first,lsw_first,0.1 A)}",
        "{x}{v:reg(s16,msb_first,0.01 V)}",
        "{v:reg(u8,1 V)}{x}",
        "{x}{n:reg(s16,msb_first)}",
        "{n:reg(u8)}{x}",
    ] {
        for context in [C::Reply, C::SimRequest] {
            let parsed = parse_template(text, range(), context, &units);
            assert!(
                parsed.diagnostics.is_empty(),
                "{text}: {:?}",
                parsed.diagnostics
            );
        }
    }
}
