//! The extractor of a derived reading (`hbs_catalog.md` 16.4.1): what a derived reading is
//! computed from, and the rule that takes the value out of one text. The planner checks a
//! written pattern with [`NumberPattern::parse`] and the engine reads every value with
//! [`NumberPattern::extract`], so the rule is one function (FR judgment 96, package FX-ENG3).
//!
//! The extractor `number` (design 3, `console.number(pattern, unit)`) reads the text field of
//! one item of the reading it is computed from. Its `pattern` is a text that holds `{}` exactly
//! once: the text before it and the text after it are matched as written, and `{}` stands for a
//! decimal number, `[+|-] digits [. digits]` in ASCII digits. A text gives a number when, at some
//! place, the text before `{}`, a number and the text after `{}` follow each other directly; the
//! leftmost such place gives it, and its number is the longest one there. The value is that
//! number, as written (the digits after the point kept), in the unit the `unit` input names. A
//! text with no such place gives no value: it is no item of the derived reading. Nothing is read
//! from a name; no other spelling of a number (an exponent, hexadecimal, a group separator) is
//! one.

use hbs_schema::{Decimal, Quantity, Unit, Value, ValueType};

use crate::{DeviceType, Reading, ReadingClass, ReadingField};

/// The one extractor of the closed list (`hbs_catalog.md` 16.4).
pub const NUMBER: &str = "number";
/// The input of `number` that holds the pattern (`text`).
pub const PATTERN: &str = "pattern";
/// The input of `number` that names the unit of the value (`unit`).
pub const UNIT: &str = "unit";
/// Where the number stands in a pattern.
pub const PLACEHOLDER: &str = "{}";

/// Why a text is not a pattern of `number`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternFault {
    /// The text holds no `{}`: nothing says where the number stands.
    NoPlaceholder,
    /// The text holds `{}` more than once: the extractor takes one number.
    ManyPlaceholders,
}

/// A pattern of `number`: the text before `{}` and the text after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumberPattern {
    before: String,
    after: String,
}

/// What [`NumberPattern::extract`] found in one text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Extracted {
    /// The text gives this number.
    Number(Decimal),
    /// The text holds the pattern's text before `{}` and, after it, the text after `{}`, and
    /// no number stands directly between them (or the number there has more digits after the
    /// point, or a larger value, than a decimal holds): the text is about the reading and its
    /// value cannot be read. It is no item of the derived reading either.
    Unread,
    /// The text does not hold the pattern's texts in that order: it is not about the reading.
    Other,
}

impl NumberPattern {
    /// The pattern `text`: exactly one `{}`.
    pub fn parse(text: &str) -> Result<NumberPattern, PatternFault> {
        let Some((before, after)) = text.split_once(PLACEHOLDER) else {
            return Err(PatternFault::NoPlaceholder);
        };
        if after.contains(PLACEHOLDER) {
            return Err(PatternFault::ManyPlaceholders);
        }
        Ok(NumberPattern {
            before: before.to_owned(),
            after: after.to_owned(),
        })
    }

    /// The number `text` gives by this pattern (the module's rule), or why it gives none.
    pub fn extract(&self, text: &str) -> Extracted {
        let mut about = false;
        // Every place, overlapping ones too: `aa{}` finds `aa5` in `aaa5`.
        let places = (0..=text.len()).filter(|at| {
            text.is_char_boundary(*at) && text[*at..].starts_with(self.before.as_str())
        });
        for at in places {
            let start = at + self.before.len();
            let rest = &text[start..];
            let length = number_length(rest);
            if length > 0 && rest[length..].starts_with(self.after.as_str()) {
                match decimal(&rest[..length]) {
                    Some(number) => return Extracted::Number(number),
                    None => about = true,
                }
            } else if rest.contains(self.after.as_str()) {
                about = true;
            }
        }
        if about {
            Extracted::Unread
        } else {
            Extracted::Other
        }
    }
}

/// The byte length of the longest number at the start of `text`, `[+|-] digits [. digits]`,
/// or 0 when none starts there. A point not followed by a digit is not part of the number.
fn number_length(text: &str) -> usize {
    let bytes = text.as_bytes();
    let signed = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
    let digits = |from: usize| {
        bytes.get(from..).map_or(0, |rest| {
            rest.iter().take_while(|b| b.is_ascii_digit()).count()
        })
    };
    let whole = digits(signed);
    if whole == 0 {
        return 0;
    }
    let end = signed + whole;
    if bytes.get(end) == Some(&b'.') {
        let fraction = digits(end + 1);
        if fraction > 0 {
            return end + 1 + fraction;
        }
    }
    end
}

/// The decimal of a number [`number_length`] found: its whole part read without the zeros it
/// starts with (`007` is 7), the digits after the point kept. `None` when a decimal does not
/// hold it ([`Decimal::MAX_SCALE`], the mantissa's range).
fn decimal(number: &str) -> Option<Decimal> {
    let (sign, digits) = match number.as_bytes().first() {
        Some(b'+' | b'-') => number.split_at(1),
        _ => ("", number),
    };
    let (whole, fraction) = match digits.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (digits, None),
    };
    let trimmed = whole.trim_start_matches('0');
    let whole = if trimmed.is_empty() { "0" } else { trimmed };
    let text = match fraction {
        Some(fraction) => format!("{sign}{whole}.{fraction}"),
        None => format!("{sign}{whole}"),
    };
    Decimal::parse(&text).ok()
}

/// What a derived reading `number` is computed from, as its type declares it: the event
/// reading `from` and the text field of it the extractor reads (the reading's default field,
/// else its only field).
#[derive(Clone, Copy, Debug)]
pub struct NumberSource<'t> {
    pub from: &'t Reading,
    pub field: &'t ReadingField,
}

/// The source of the derived reading `reading` of `kind` when the extractor `number` can read
/// it (`hbs_catalog.md` 16.4.1): `reading` is an event reading of `kind` derived by `number`,
/// has no field, and has exactly the inputs `pattern` (`text`) and `unit` (`unit`); the
/// reading it is computed from is an event reading of `kind` that is not derived and reads a
/// text field (its default field, else its only field). `None` otherwise: the planner gives
/// the reading no value type, and the engine does not run it.
pub fn number_source<'t>(kind: &'t DeviceType, reading: &Reading) -> Option<NumberSource<'t>> {
    let derived = reading.derived.as_ref()?;
    if derived.extract.as_str() != NUMBER
        || reading.class != ReadingClass::Event
        || !reading.fields.is_empty()
        || reading.params.len() != 2
    {
        return None;
    }
    let input = |name: &str, value_type: ValueType| {
        reading
            .params
            .iter()
            .any(|param| param.name.as_str() == name && param.value_type == value_type)
    };
    if !input(PATTERN, ValueType::Text) || !input(UNIT, ValueType::Unit) {
        return None;
    }
    let from = kind
        .reading(&derived.from)
        .filter(|from| from.class == ReadingClass::Event && from.derived.is_none())?;
    let field = match (&from.default_field, from.fields.as_slice()) {
        (Some(default), _) => from.fields.iter().find(|field| field.name == *default)?,
        (None, [only]) => only,
        _ => return None,
    };
    (field.value_type == ValueType::Text).then_some(NumberSource { from, field })
}

/// The value a number of `number` has in the unit `unit`: the number as it was written.
pub fn number_value(number: Decimal, unit: &Unit) -> Value {
    Value::Quantity(Quantity {
        value: number,
        unit: unit.clone(),
    })
}
