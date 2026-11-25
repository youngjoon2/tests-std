use super::{
    MAX_PLACEHOLDERS, MAX_TEMPLATE_BYTES, Order, Register, RegisterLayout, RegisterWidth, Template,
    TemplateContext, TemplatePart, ValueFormat,
};
use crate::descriptor::{DescriptorKind as K, diagnostic};
use hbs_schema::{Decoded, Name, Quantity, QuantityParseError, Spanned, UnitTable};
use hbs_text::ByteRange;

type Failure = (K, &'static str);

pub(super) fn parse(
    text: &str,
    range: ByteRange,
    context: TemplateContext,
    units: &UnitTable,
) -> Decoded<Template> {
    let result = limits(text).and_then(|()| parts(text, context, units));
    match result {
        Ok(parts) => Decoded {
            value: Some(Template {
                text: text.into(),
                range,
                parts,
            }),
            diagnostics: Vec::new(),
        },
        Err((kind, message)) => Decoded {
            value: None,
            diagnostics: vec![diagnostic(kind, range, message)],
        },
    }
}

fn limits(text: &str) -> Result<(), Failure> {
    if text.len() > MAX_TEMPLATE_BYTES {
        return Err((K::TemplateLimit, "template exceeds 4096 UTF-8 bytes"));
    }
    let mut openings = 0;
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        if character == '{' {
            if chars.peek() == Some(&'{') {
                chars.next();
            } else {
                openings += 1;
            }
        }
    }
    if openings > MAX_PLACEHOLDERS {
        return Err((K::TemplateLimit, "template exceeds 64 placeholders"));
    }
    Ok(())
}

fn parts(
    text: &str,
    context: TemplateContext,
    units: &UnitTable,
) -> Result<Vec<Spanned<TemplatePart>>, Failure> {
    let mut result = Vec::new();
    let mut literal = String::new();
    let mut literal_start = 0;
    let mut cursor = 0;
    while cursor < text.len() {
        let rest = &text[cursor..];
        if rest.starts_with("{{") || rest.starts_with("}}") {
            literal.push(if rest.starts_with("{{") { '{' } else { '}' });
            cursor += 2;
        } else if rest.starts_with('{') {
            if !literal.is_empty() {
                result.push(Spanned {
                    value: TemplatePart::Literal(std::mem::take(&mut literal)),
                    range: ByteRange {
                        start: literal_start,
                        end: cursor,
                    },
                });
            }
            let close = rest
                .find('}')
                .ok_or((K::TemplateSyntax, "placeholder has no closing brace"))?;
            let inside = &rest[1..close];
            let (name, format) = match inside.split_once(':') {
                Some((name, format)) => (name, format_value(format, units)?),
                None => (inside, ValueFormat::Natural),
            };
            let name =
                Name::new(name).ok_or((K::TemplateSyntax, "placeholder name is not one Name"))?;
            let end = cursor + close + 1;
            result.push(Spanned {
                value: TemplatePart::Placeholder { name, format },
                range: ByteRange { start: cursor, end },
            });
            cursor = end;
            literal_start = cursor;
        } else if rest.starts_with('}') {
            return Err((K::TemplateSyntax, "unpaired closing brace"));
        } else {
            // cursor is always a UTF-8 boundary; advancing by the next character preserves it.
            let Some(character) = rest.chars().next() else {
                break;
            };
            literal.push(character);
            cursor += character.len_utf8();
        }
    }
    if !literal.is_empty() {
        result.push(Spanned {
            value: TemplatePart::Literal(literal),
            range: ByteRange {
                start: literal_start,
                end: cursor,
            },
        });
    }
    if matches!(
        context,
        TemplateContext::Reply | TemplateContext::SimRequest
    ) {
        for pair in result.windows(2) {
            if variable(&pair[0].value) && variable(&pair[1].value) {
                return Err((
                    K::TemplateSyntax,
                    "variable captures need a nonempty literal separator",
                ));
            }
        }
    }
    Ok(result)
}

fn variable(part: &TemplatePart) -> bool {
    matches!(part, TemplatePart::Placeholder { format, .. } if !matches!(format, ValueFormat::Hex { .. } | ValueFormat::Decimal { register: Some(_), .. } | ValueFormat::Integer { .. } | ValueFormat::SlcanAutoId | ValueFormat::SlcanId { .. } | ValueFormat::SlcanDlc))
}

fn format_value(text: &str, units: &UnitTable) -> Result<ValueFormat, Failure> {
    match text {
        "slcan_id" => return Ok(ValueFormat::SlcanAutoId),
        "slcan_standard_id" => return Ok(ValueFormat::SlcanId { extended: false }),
        "slcan_extended_id" => return Ok(ValueFormat::SlcanId { extended: true }),
        "slcan_data" => return Ok(ValueFormat::SlcanData),
        "slcan_dlc" => return Ok(ValueFormat::SlcanDlc),
        "slcan_octets" => return Ok(ValueFormat::SlcanOctets),
        _ => {}
    }
    if text == "word" {
        return Ok(ValueFormat::Word);
    }
    if let Some(body) = text
        .strip_prefix("reg(")
        .and_then(|body| body.strip_suffix(')'))
    {
        return register(body, units);
    }
    if let Some(body) = text
        .strip_prefix("dec(")
        .and_then(|body| body.strip_suffix(')'))
    {
        let (precision, symbol) = body
            .split_once(',')
            .ok_or((K::TemplateSyntax, "dec needs precision and unit"))?;
        let precision = number(precision)?;
        if precision > 9 {
            return Err((K::ValueOutOfRange, "decimal precision must be 0..9"));
        }
        let unit = units
            .lookup(symbol)
            .ok_or((K::WordUnknown, "unknown decimal unit"))?;
        return Ok(ValueFormat::Decimal {
            precision: precision as u8,
            unit: unit.clone(),
            register: None,
        });
    }
    if let Some(body) = text
        .strip_prefix("hex(")
        .and_then(|body| body.strip_suffix(')'))
    {
        let width = number(body)?;
        if !(2..=16).contains(&width) || width % 2 != 0 {
            return Err((K::ValueOutOfRange, "hex width must be even and 2..16"));
        }
        return Ok(ValueFormat::Hex { width: width as u8 });
    }
    Err((K::WordUnknown, "unknown template format"))
}

/// `reg(type,[byte order,][word order,]step)` (32.3.1). Every order the width needs is
/// written and nothing else: no order is defaulted, and no part is read from a name. With a
/// step it is a quantity; without one, an integer. Which of the two a field takes is the
/// binding layer's check (a quantity field needs the step, an int field takes none).
fn register(body: &str, units: &UnitTable) -> Result<ValueFormat, Failure> {
    if body.split(',').any(str::is_empty) {
        return Err((
            K::TemplateSyntax,
            "register arguments are comma-separated and not empty",
        ));
    }
    let mut arguments = body.split(',');
    let (signed, width) = match arguments.next() {
        Some("u8") => (false, RegisterWidth::Bits8),
        Some("s8") => (true, RegisterWidth::Bits8),
        Some("u16") => (false, RegisterWidth::Bits16),
        Some("s16") => (true, RegisterWidth::Bits16),
        Some("u32") => (false, RegisterWidth::Bits32),
        Some("s32") => (true, RegisterWidth::Bits32),
        Some("u64") => (false, RegisterWidth::Bits64),
        Some("s64") => (true, RegisterWidth::Bits64),
        _ => return Err((K::WordUnknown, "unknown register type")),
    };
    let (mut byte_order, mut word_order, mut step) = (None, None, None);
    // Places after the type: 1 byte order, 2 word order, 3 step; each once, in this order.
    let mut place = 0;
    for argument in arguments {
        let at = match argument {
            "msb_first" | "lsb_first" => 1,
            "msw_first" | "lsw_first" => 2,
            _ if argument
                .starts_with(|c: char| c.is_ascii_digit() || matches!(c, '+' | '-' | '.')) =>
            {
                3
            }
            _ => return Err((K::WordUnknown, "unknown register argument")),
        };
        if at <= place {
            return Err((
                K::TemplateSyntax,
                "register arguments are the type, then byte order, word order and step, each once",
            ));
        }
        place = at;
        match argument {
            "msb_first" => byte_order = Some(Order::MostSignificantFirst),
            "lsb_first" => byte_order = Some(Order::LeastSignificantFirst),
            "msw_first" => word_order = Some(Order::MostSignificantFirst),
            "lsw_first" => word_order = Some(Order::LeastSignificantFirst),
            _ => step = Some(register_step(argument, units)?),
        }
    }
    let words = matches!(width, RegisterWidth::Bits32 | RegisterWidth::Bits64);
    if width == RegisterWidth::Bits8 && byte_order.is_some() {
        return Err((K::KeyConflict, "an 8-bit register has no byte order"));
    }
    if !words && word_order.is_some() {
        return Err((K::KeyConflict, "a register of one word has no word order"));
    }
    if width != RegisterWidth::Bits8 && byte_order.is_none() {
        return Err((
            K::KeyMissing,
            "a register of 16 bits or more needs a byte order",
        ));
    }
    if words && word_order.is_none() {
        return Err((
            K::KeyMissing,
            "a register of two or four words needs a word order",
        ));
    }
    let layout = RegisterLayout {
        width,
        signed,
        byte_order,
        word_order,
    };
    Ok(match step {
        Some(step) => ValueFormat::Decimal {
            precision: step.value.scale(),
            unit: step.unit,
            register: Some(Register {
                layout,
                step: step.value,
            }),
        },
        None => ValueFormat::Integer { layout },
    })
}

/// The quantity of one count: a decimal and a unit of the table, above zero.
fn register_step(text: &str, units: &UnitTable) -> Result<Quantity, Failure> {
    let step = Quantity::parse(text, units).map_err(|error| match error {
        QuantityParseError::UnitUnknown { .. } => (K::WordUnknown, "unknown register step unit"),
        _ => (
            K::TemplateSyntax,
            "register step needs a decimal number and a declared unit",
        ),
    })?;
    if step.value.mantissa() <= 0 {
        return Err((K::ValueOutOfRange, "register step must be above zero"));
    }
    Ok(step)
}

fn number(text: &str) -> Result<u64, Failure> {
    if text.is_empty()
        || !text.bytes().all(|b| b.is_ascii_digit())
        || (text.len() > 1 && text.starts_with('0'))
    {
        return Err((
            K::TemplateSyntax,
            "format number needs decimal digits without a sign or leading zero",
        ));
    }
    text.parse()
        .map_err(|_| (K::ValueOutOfRange, "format number is out of range"))
}
