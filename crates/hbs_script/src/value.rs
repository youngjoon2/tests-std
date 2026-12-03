//! Values as the text gives them (`hbs_script.md` 17.4 to 17.9).
//!
//! A value is one simple value, or `simple +- simple`. The number of a value is the number
//! as written; the unit of a quantity is the word as written and is not looked up. A text is
//! decoded, a raw text has its doubled quotes read as one, and a reference keeps its names.

use hbs_schema::{Decimal, Name, Spanned};
use hbs_text::ByteRange;

use crate::kind::PlainKind;
use crate::node::{Radix, Reference, ValueExpr};
use crate::scan::{Mark, OPERATORS, Pieces, dotted_names};

/// Why pieces are not what a form asks for.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Fault {
    /// A finding of its own kind and range: `number-invalid`, `unit-on-radix`,
    /// `unit-not-ascii`, `escape-invalid`, `then-reserved`.
    At(PlainKind, ByteRange),
    /// The pieces do not have the form: `line-invalid`, over the line (or over the tokens of
    /// a condition text).
    Form,
}

/// Where a value stands, for the rules of a spaced unit (section 17.5).
#[derive(Clone, Copy)]
pub(crate) struct Place<'k> {
    /// The words of the place that a unit cannot be (rule 3).
    pub(crate) keywords: &'k [&'k str],
    /// Inside an argument list a piece that `=` follows is not a unit (rule 4).
    pub(crate) arguments: bool,
}

impl Place<'static> {
    /// A place without keywords, outside an argument list.
    pub(crate) const PLAIN: Place<'static> = Place {
        keywords: &[],
        arguments: false,
    };
}

/// A value and the index of the piece after it.
pub(crate) type Read = Result<(Spanned<ValueExpr>, usize), Fault>;

/// Reads the value that starts at piece `at`: one simple value, or `simple +- simple`.
pub(crate) fn read(pieces: &Pieces, at: usize, place: Place) -> Read {
    let (center, next) = simple(pieces, at, place)?;
    if !pieces.is(next, "+-") {
        return Ok((center, next));
    }
    let (tolerance, after) = simple(pieces, next + 1, place)?;
    // A second `+-` is not a value (section 17.9).
    if pieces.is(after, "+-") {
        return Err(Fault::Form);
    }
    let range = ByteRange {
        start: center.range.start,
        end: tolerance.range.end,
    };
    let value = ValueExpr::Toleranced {
        center: Box::new(center),
        tolerance: Box::new(tolerance),
    };
    Ok((Spanned { value, range }, after))
}

/// One simple value: a number, a quantity, a word, a text, a raw text, bytes or a reference.
fn simple(pieces: &Pieces, at: usize, place: Place) -> Read {
    let (Some(range), Some(text)) = (pieces.range(at), pieces.text(at)) else {
        return Err(Fault::Form);
    };
    // Section 17.7: a quoted stretch is the whole piece, or the piece is `hex` and one
    // double-quoted stretch. Any other quoted stretch, and one that no quote closes, makes the
    // piece no value.
    match pieces.quoted_in(range) {
        [] => {}
        [only] if only.closed && only.range == range => {
            let value = match only.mark {
                Mark::Double => ValueExpr::Text(text_value(pieces.source, inner(range))?),
                Mark::Single => ValueExpr::Raw(raw_value(pieces.source, range)),
            };
            return Ok((Spanned { value, range }, at + 1));
        }
        [only]
            if only.closed
                && only.mark == Mark::Double
                && text.starts_with("hex")
                && only.range.start == range.start + 3
                && only.range.end == range.end =>
        {
            let inner = inner(only.range);
            let bytes = bytes_value(&pieces.source.as_bytes()[inner.start..inner.end])
                .ok_or(Fault::Form)?;
            let value = ValueExpr::Bytes(bytes);
            return Ok((Spanned { value, range }, at + 1));
        }
        _ => return Err(Fault::Form),
    }
    if is_number_form(text) {
        return number(pieces, at, range, text, place);
    }
    if let Some(name) = Name::new(text) {
        let value = ValueExpr::Word(name);
        return Ok((Spanned { value, range }, at + 1));
    }
    if let Some(path) = text.strip_prefix('$') {
        let reference = reference(path, range).ok_or(Fault::Form)?;
        let value = ValueExpr::Reference(reference);
        return Ok((Spanned { value, range }, at + 1));
    }
    Err(Fault::Form)
}

/// The bytes between the quotes of a closed stretch.
fn inner(stretch: ByteRange) -> ByteRange {
    ByteRange {
        start: stretch.start + 1,
        end: stretch.end - 1,
    }
}

/// The value of a closed `'...'` stretch: the text between the quotes, with `''` read as one
/// quote. It has no escapes.
fn raw_value(source: &str, stretch: ByteRange) -> String {
    let inner = inner(stretch);
    source[inner.start..inner.end].replace("''", "'")
}

/// Piece `at` when it is one raw text `'...'` and nothing else: its value and the range of
/// the piece, quotes included (the path of an `import` line).
pub(crate) fn raw_text(pieces: &Pieces, at: usize) -> Option<Spanned<String>> {
    let range = pieces.range(at)?;
    match pieces.quoted_in(range) {
        [only] if only.closed && only.mark == Mark::Single && only.range == range => {
            Some(Spanned {
                value: raw_value(pieces.source, range),
                range,
            })
        }
        _ => None,
    }
}

/// Whether piece `at` is one closed `"..."` stretch, whole.
pub(crate) fn is_text(pieces: &Pieces, at: usize) -> bool {
    pieces.range(at).is_some_and(|range| {
        matches!(pieces.quoted_in(range), [only] if only.closed && only.mark == Mark::Double && only.range == range)
    })
}

/// The value of a `"..."` text: its escapes decoded (section 17.7). The first escape the
/// format does not have is `escape-invalid`, with the range of that escape.
fn text_value(source: &str, inner: ByteRange) -> Result<String, Fault> {
    let written = &source[inner.start..inner.end];
    let mut value = String::with_capacity(written.len());
    let mut letters = written.char_indices();
    while let Some((offset, letter)) = letters.next() {
        if letter != '\\' {
            value.push(letter);
            continue;
        }
        let at = inner.start + offset;
        let invalid = |length: usize| {
            Fault::At(
                PlainKind::EscapeInvalid,
                ByteRange {
                    start: at,
                    end: at + length,
                },
            )
        };
        // In a closed stretch a `\` always has a letter after it before the closing quote.
        let Some((_, escaped)) = letters.next() else {
            return Err(invalid(1));
        };
        let decoded = match escaped {
            '"' => '"',
            '\\' => '\\',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'x' => {
                let digits = written
                    .get(offset + 2..offset + 4)
                    .filter(|digits| digits.bytes().all(|byte| byte.is_ascii_hexdigit()));
                let Some(digits) = digits else {
                    return Err(invalid(2));
                };
                let code = u8::from_str_radix(digits, 16).map_err(|_| invalid(2))?;
                if code > 0x7f {
                    return Err(invalid(4));
                }
                letters.next();
                letters.next();
                char::from(code)
            }
            other => return Err(invalid(1 + other.len_utf8())),
        };
        value.push(decoded);
    }
    Ok(value)
}

/// The bytes of `hex"..."`: nothing, or pairs of hex digits that follow one another or are
/// apart by one space (section 17.7). `None` for anything else.
fn bytes_value(written: &[u8]) -> Option<Vec<u8>> {
    fn digit(byte: u8) -> Option<u8> {
        char::from(byte)
            .to_digit(16)
            .and_then(|value| u8::try_from(value).ok())
    }
    let mut bytes = Vec::with_capacity(written.len() / 2);
    let mut rest = written;
    while !rest.is_empty() {
        let [high, low, tail @ ..] = rest else {
            return None;
        };
        bytes.push(digit(*high)? * 16 + digit(*low)?);
        rest = match tail {
            [b' ', after @ ..] if !after.is_empty() => after,
            [b' '] => return None,
            _ => tail,
        };
    }
    Some(bytes)
}

/// The reference after `$` (sections 17.8 and 33.2): `dut` and one name or more, `secret` and
/// exactly one name, one name, or a name and a field. `None` for anything else (`$dut` and
/// `$secret` alone among them).
pub(crate) fn reference(path: &str, range: ByteRange) -> Option<Reference> {
    let mut names = dotted_names(path, range)?
        .into_iter()
        .map(|name| name.value);
    let first = names.next()?;
    if first.as_str() == "dut" {
        let path: Vec<Name> = names.collect();
        return (!path.is_empty()).then_some(Reference::Dut { path });
    }
    if first.as_str() == crate::session::SECRET {
        let name = names.next()?;
        return names.next().is_none().then_some(Reference::Secret { name });
    }
    let field = names.next();
    if names.next().is_some() {
        return None;
    }
    Some(Reference::Name { name: first, field })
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

/// The base of a number written with a prefix: `0x` and a hex digit, or `0b` and `0` or `1`.
fn radix_prefix(unsigned: &[u8]) -> Option<Radix> {
    match unsigned {
        [b'0', b'x', digit, ..] if digit.is_ascii_hexdigit() => Some(Radix::Hex),
        [b'0', b'b', b'0' | b'1', ..] => Some(Radix::Binary),
        _ => None,
    }
}

fn base(radix: Radix) -> u32 {
    match radix {
        Radix::Hex => 16,
        Radix::Binary => 2,
    }
}

/// A run of digits from `from`: one digit, then digits or `_` and a digit, as far as they go.
/// The index after the run and the number of digits in it.
fn digit_run(bytes: &[u8], from: usize, base: u32) -> (usize, usize) {
    let is_digit = |at: usize| {
        bytes
            .get(at)
            .is_some_and(|byte| char::from(*byte).is_digit(base))
    };
    if !is_digit(from) {
        return (from, 0);
    }
    let mut at = from + 1;
    let mut digits = 1;
    loop {
        if is_digit(at) {
            at += 1;
        } else if bytes.get(at) == Some(&b'_') && is_digit(at + 1) {
            at += 2;
        } else {
            return (at, digits);
        }
        digits += 1;
    }
}

/// A piece of number form (section 17.4): a number with a prefix, or a decimal number with
/// its attached or spaced unit.
fn number(pieces: &Pieces, at: usize, range: ByteRange, text: &str, place: Place) -> Read {
    let bytes = text.as_bytes();
    let sign = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
    if let Some(radix) = radix_prefix(&bytes[sign..]) {
        if sign == 1 {
            return Err(Fault::At(PlainKind::NumberInvalid, range));
        }
        return integer(pieces, at, range, text, radix, place);
    }
    let invalid = Fault::At(PlainKind::NumberInvalid, range);
    let (whole_end, whole) = digit_run(bytes, sign, 10);
    let mut end = whole_end;
    let mut fraction = None;
    if bytes.get(end) == Some(&b'.') {
        let (fraction_end, digits) = digit_run(bytes, end + 1, 10);
        fraction = Some(digits);
        end = fraction_end;
    }
    let leading_zero = whole > 1 && bytes.get(sign) == Some(&b'0');
    if whole == 0 || fraction == Some(0) || leading_zero {
        return Err(invalid);
    }
    let digits: String = text[..end]
        .chars()
        .filter(|letter| *letter != '_')
        .collect();
    let number = Decimal::parse(&digits).map_err(|_| invalid)?;
    let rest = &text[end..];
    if !rest.is_empty() {
        let unit_range = ByteRange {
            start: range.start + end,
            end: range.end,
        };
        let unit = unit(rest, unit_range)?;
        let value = ValueExpr::Quantity { number, unit };
        return Ok((Spanned { value, range }, at + 1));
    }
    if let Some((unit_range, written)) = unit_word(pieces, at + 1, place) {
        let unit = unit(written, unit_range)?;
        let value = ValueExpr::Quantity { number, unit };
        let range = ByteRange {
            start: range.start,
            end: unit_range.end,
        };
        return Ok((Spanned { value, range }, at + 2));
    }
    let value = ValueExpr::Number(number);
    Ok((Spanned { value, range }, at + 1))
}

/// A number with a prefix: its digits, no sign, and no unit (section 17.4, item 1).
fn integer(
    pieces: &Pieces,
    at: usize,
    range: ByteRange,
    text: &str,
    radix: Radix,
    place: Place,
) -> Read {
    let invalid = Fault::At(PlainKind::NumberInvalid, range);
    let (end, _) = digit_run(text.as_bytes(), 2, base(radix));
    let rest = &text[end..];
    if rest.starts_with(|letter: char| letter.is_ascii_digit() || letter == '_' || letter == '.') {
        return Err(invalid);
    }
    let mut value: i128 = 0;
    for letter in text[2..end].chars().filter(|letter| *letter != '_') {
        let digit = letter
            .to_digit(base(radix))
            .map(i128::from)
            .ok_or(invalid)?;
        value = value
            .checked_mul(i128::from(base(radix)))
            .and_then(|shifted| shifted.checked_add(digit))
            .ok_or(invalid)?;
    }
    if !rest.is_empty() {
        let unit_range = ByteRange {
            start: range.start + end,
            end: range.end,
        };
        return Err(Fault::At(PlainKind::UnitOnRadix, unit_range));
    }
    if let Some((unit_range, _)) = unit_word(pieces, at + 1, place) {
        return Err(Fault::At(PlainKind::UnitOnRadix, unit_range));
    }
    let value = ValueExpr::Integer { value, radix };
    Ok((Spanned { value, range }, at + 1))
}

/// The unit as written. A letter outside ASCII is `unit-not-ascii` over the whole unit
/// (section 17.6).
fn unit(written: &str, range: ByteRange) -> Result<Spanned<String>, Fault> {
    if !written.is_ascii() {
        return Err(Fault::At(PlainKind::UnitNotAscii, range));
    }
    Ok(Spanned {
        value: written.to_owned(),
        range,
    })
}

/// The piece after a number when it is a unit word (section 17.5): not an operator; its first
/// letter none of `0-9 + - . " ' $` and no quoted stretch in it; not a keyword of the place;
/// and, inside an argument list, no `=` after it.
fn unit_word<'a>(pieces: &Pieces<'a>, at: usize, place: Place) -> Option<(ByteRange, &'a str)> {
    let range = pieces.range(at)?;
    let text = pieces.text(at)?;
    let first = *text.as_bytes().first()?;
    let starts_as_value = first.is_ascii_digit() || b"+-.\"'$".contains(&first);
    let unit = !OPERATORS.contains(&text)
        && !starts_as_value
        && pieces.quoted_in(range).is_empty()
        && !place.keywords.contains(&text)
        && !(place.arguments && pieces.is(at + 1, "="));
    unit.then_some((range, text))
}
