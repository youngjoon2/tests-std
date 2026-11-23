use super::{
    MAX_PLACEHOLDERS, MAX_TEMPLATE_BYTES, Template, TemplateContext, TemplatePart, ValueFormat,
};
use crate::descriptor::{DescriptorKind as K, diagnostic};
use hbs_schema::{Decoded, Name, Spanned, UnitTable};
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
    matches!(part, TemplatePart::Placeholder { format, .. } if !matches!(format, ValueFormat::Hex { .. } | ValueFormat::SlcanAutoId | ValueFormat::SlcanId { .. } | ValueFormat::SlcanDlc))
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
