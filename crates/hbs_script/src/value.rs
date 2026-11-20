//! Values as the text gives them (contract 15, section 5.3).
//!
//! A value is one simple value, or `simple +- simple`. The number of a value is the number
//! as written; the unit of a quantity is the word as written and is not looked up.

use hbs_schema::{Decimal, Name, Spanned};
use hbs_text::ByteRange;

use crate::node::ValueExpr;
use crate::scan::{Mark, Pieces, Quoted};

/// Why the pieces at a place are not a value.
pub(crate) enum Fault {
    /// A piece of number form that the format refuses, with its range (an attached unit
    /// included).
    NumberInvalid(ByteRange),
    /// No value stands there.
    NotAValue,
}

/// A value and the index of the piece after it.
pub(crate) type Read = Result<(Spanned<ValueExpr>, usize), Fault>;

/// Reads the value that starts at piece `at`. `keyword` is the word of that place that a
/// spaced unit cannot be: `full` on a `within` line, `for` in a condition.
pub(crate) fn read(pieces: &Pieces, at: usize, keyword: Option<&str>) -> Read {
    let (first, next) = simple(pieces, at, keyword)?;
    if !pieces.is(next, "+-") {
        return Ok((first, next));
    }
    let (second, after) = simple(pieces, next + 1, keyword)?;
    let range = ByteRange {
        start: first.range.start,
        end: second.range.end,
    };
    Ok((unsupported(range), after))
}

fn simple(pieces: &Pieces, at: usize, keyword: Option<&str>) -> Read {
    let (Some(range), Some(text)) = (pieces.range(at), pieces.text(at)) else {
        return Err(Fault::NotAValue);
    };
    let quoted = pieces.quoted_in(range);
    if quoted.iter().any(|stretch| !stretch.closed) {
        return Err(Fault::NotAValue);
    }
    if is_number_form(text) {
        return number(pieces, at, range, text, keyword);
    }
    if let Some(name) = Name::new(text) {
        let value = Spanned {
            value: ValueExpr::Word(name),
            range,
        };
        return Ok((value, at + 1));
    }
    if is_later_form(text, range, quoted) {
        return Ok((unsupported(range), at + 1));
    }
    Err(Fault::NotAValue)
}

/// The first letter is a digit, or `+` or `-` comes before a digit or `.`, or `.` comes
/// before a digit.
fn is_number_form(text: &str) -> bool {
    match text.as_bytes() {
        [first, ..] if first.is_ascii_digit() => true,
        [b'+' | b'-', second, ..] => second.is_ascii_digit() || *second == b'.',
        [b'.', second, ..] => second.is_ascii_digit(),
        _ => false,
    }
}

/// A piece of number form: sign, whole digits and, after a `.`, fraction digits, read as far
/// as they go. What is left is an attached unit.
fn number(pieces: &Pieces, at: usize, range: ByteRange, text: &str, keyword: Option<&str>) -> Read {
    let bytes = text.as_bytes();
    let sign = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
    let unsigned = &bytes[sign..];
    if has_radix_prefix(unsigned) {
        return Ok((unsupported(range), at + 1));
    }
    let whole = leading_digits(unsigned);
    let mut end = sign + whole;
    let mut fraction = None;
    if bytes.get(end) == Some(&b'.') {
        let digits = leading_digits(&bytes[end + 1..]);
        fraction = Some(digits);
        end += 1 + digits;
    }
    let rest = &text[end..];
    if has_digit_separator(rest.as_bytes()) {
        return Ok((unsupported(range), at + 1));
    }
    let leading_zero = whole > 1 && unsigned.first() == Some(&b'0');
    if whole == 0 || fraction == Some(0) || leading_zero {
        return Err(Fault::NumberInvalid(range));
    }
    let Ok(number) = Decimal::parse(&text[..end]) else {
        return Err(Fault::NumberInvalid(range));
    };
    if !rest.is_empty() {
        let unit = Spanned {
            value: rest.to_owned(),
            range: ByteRange {
                start: range.start + end,
                end: range.end,
            },
        };
        let value = Spanned {
            value: ValueExpr::Quantity { number, unit },
            range,
        };
        return Ok((value, at + 1));
    }
    if let Some((unit_range, unit_text)) = spaced_unit(pieces, at + 1, keyword) {
        let unit = Spanned {
            value: unit_text.to_owned(),
            range: unit_range,
        };
        let value = Spanned {
            value: ValueExpr::Quantity { number, unit },
            range: ByteRange {
                start: range.start,
                end: unit_range.end,
            },
        };
        return Ok((value, at + 2));
    }
    let value = Spanned {
        value: ValueExpr::Number(number),
        range,
    };
    Ok((value, at + 1))
}

/// `0x` and a hex digit, or `0b` and `0` or `1`: a number of a later contract.
fn has_radix_prefix(unsigned: &[u8]) -> bool {
    match unsigned {
        [b'0', b'x', digit, ..] => digit.is_ascii_hexdigit(),
        [b'0', b'b', digit, ..] => matches!(digit, b'0' | b'1'),
        _ => false,
    }
}

/// `_` and a digit after the digits: a number of a later contract (`1_000`).
fn has_digit_separator(rest: &[u8]) -> bool {
    matches!(rest, [b'_', digit, ..] if digit.is_ascii_digit())
}

fn leading_digits(bytes: &[u8]) -> usize {
    bytes
        .iter()
        .take_while(|byte| byte.is_ascii_digit())
        .count()
}

/// The piece after a number when it is a unit: it is not `=` and no `=` follows it, it starts
/// with none of `0-9 + - . " ' $`, it holds no quoted stretch, and it is not the keyword of
/// the place.
fn spaced_unit<'a>(
    pieces: &Pieces<'a>,
    at: usize,
    keyword: Option<&str>,
) -> Option<(ByteRange, &'a str)> {
    let range = pieces.range(at)?;
    let text = pieces.text(at)?;
    let first = *text.as_bytes().first()?;
    let starts_as_value = first.is_ascii_digit() || b"+-.\"'$".contains(&first);
    let unit = text != "="
        && !pieces.is(at + 1, "=")
        && !starts_as_value
        && pieces.quoted_in(range).is_empty()
        && keyword != Some(text);
    unit.then_some((range, text))
}

/// A value form of a later contract: the whole piece is one quoted text (`"BOOT OK"`,
/// `'a b'`), `hex` and one double-quoted text (`hex"DE AD"`), or `$` and names joined by dots
/// (`$dut.rail.vbat.nominal`).
fn is_later_form(text: &str, range: ByteRange, quoted: &[Quoted]) -> bool {
    match quoted {
        [only] if only.closed && only.range.end == range.end => {
            only.range.start == range.start
                || (only.mark == Mark::Double
                    && text.starts_with("hex")
                    && only.range.start == range.start + 3)
        }
        [] => text
            .strip_prefix('$')
            .is_some_and(|path| path.split('.').all(|part| Name::new(part).is_some())),
        _ => false,
    }
}

fn unsupported(range: ByteRange) -> Spanned<ValueExpr> {
    Spanned {
        value: ValueExpr::Unsupported,
        range,
    }
}
