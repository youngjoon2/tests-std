//! Exact value spelling. No truncation, rounding, request retry, or inferred enum ordinal.
use hbs_bench::{descriptor::WordMap, template::ValueFormat};
use hbs_schema::{Decimal, Name, Quantity, UnitTable, Value, ValueType};

pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        text.push(char::from(DIGITS[usize::from(byte >> 4)]));
        text.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    text
}

pub fn unhex(text: &str) -> Result<Vec<u8>, String> {
    let compact = text
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace())
        .collect::<Vec<_>>();
    if compact.len() % 2 != 0 || compact.iter().any(|byte| !byte.is_ascii_hexdigit()) {
        return Err("invalid hexadecimal bytes".into());
    }
    // Whitespace is a frame-literal separator only; it never becomes a byte.
    compact
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let digit = |byte: u8| match byte {
                b'0'..=b'9' => Some(byte - b'0'),
                b'a'..=b'f' => Some(byte - b'a' + 10),
                b'A'..=b'F' => Some(byte - b'A' + 10),
                _ => None,
            };
            match (digit(pair[0]), digit(pair[1])) {
                (Some(a), Some(b)) => Ok(a * 16 + b),
                _ => Err("invalid hex digit".into()),
            }
        })
        .collect()
}

fn decimal(value: &Quantity, precision: u8, unit: &hbs_schema::Unit) -> Result<String, String> {
    let converted = value
        .convert(unit)
        .map_err(|e| format!("unit conversion: {e:?}"))?
        .value;
    let mut mantissa = converted.mantissa();
    if converted.scale() > precision {
        let divisor = 10_i128
            .checked_pow(u32::from(converted.scale() - precision))
            .ok_or("decimal scale overflow")?;
        if mantissa % divisor != 0 {
            return Err("value cannot be represented at the declared precision".into());
        }
        mantissa /= divisor;
    } else {
        let factor = 10_i128
            .checked_pow(u32::from(precision - converted.scale()))
            .ok_or("decimal scale overflow")?;
        mantissa = mantissa
            .checked_mul(factor)
            .ok_or("decimal representation overflow")?;
    }
    if precision == 0 {
        return Ok(mantissa.to_string());
    }
    let negative = mantissa < 0;
    let mut digits = mantissa.unsigned_abs().to_string();
    while digits.len() <= usize::from(precision) {
        digits.insert(0, '0');
    }
    digits.insert(digits.len() - usize::from(precision), '.');
    if negative {
        digits.insert(0, '-');
    }
    Ok(digits)
}

pub fn spell(value: &Value, format: &ValueFormat) -> Result<String, String> {
    let text = match (format, value) {
        (
            ValueFormat::Decimal {
                precision,
                unit,
                register: None,
            },
            Value::Quantity(value),
        ) => decimal(value, *precision, unit)?,
        (
            ValueFormat::Decimal {
                unit,
                register: Some(register),
                ..
            },
            Value::Quantity(value),
        ) => hex(&crate::register::spell(value, unit, register)?),
        (ValueFormat::Integer { layout }, Value::Int(value)) => {
            hex(&crate::register::spell_integer(*value, layout)?)
        }
        (ValueFormat::Hex { width }, Value::Bytes(bytes))
            if bytes.len() * 2 == usize::from(*width) =>
        {
            hex(bytes)
        }
        (ValueFormat::Hex { width }, Value::Address(value)) => {
            fixed_hex(u128::from(*value), *width)?
        }
        (ValueFormat::Hex { width }, Value::Int(value)) => fixed_hex(
            u128::try_from(*value).map_err(|_| "hex needs an unsigned value")?,
            *width,
        )?,
        (ValueFormat::SlcanAutoId, Value::Int(id)) => crate::slcan::write_id(*id, *id > 0x7ff)?,
        (ValueFormat::SlcanId { extended }, Value::Int(id)) => {
            crate::slcan::write_id(*id, *extended)?
        }
        (ValueFormat::SlcanDlc, Value::Int(n @ 0..=8)) => n.to_string(),
        (ValueFormat::SlcanData | ValueFormat::SlcanOctets, Value::Bytes(bytes))
            if bytes.len() <= 8 =>
        {
            let text = hex(bytes).to_ascii_uppercase();
            if *format == ValueFormat::SlcanData {
                format!("{}{text}", bytes.len())
            } else {
                text
            }
        }
        (ValueFormat::Natural, Value::Int(value)) => value.to_string(),
        (ValueFormat::Natural, Value::Bool(value)) => value.to_string(),
        (ValueFormat::Natural | ValueFormat::Word, Value::Word(value)) => value.as_str().into(),
        (ValueFormat::Natural, Value::Text(value)) => value.clone(),
        _ => return Err("value does not match its declared byte format".into()),
    };
    if text.contains(['\r', '\n']) {
        return Err("a substituted value contains a line delimiter".into());
    }
    Ok(text)
}

fn fixed_hex(value: u128, width: u8) -> Result<String, String> {
    let text = format!("{value:x}");
    if text.len() > usize::from(width) {
        return Err("value exceeds hexadecimal width".into());
    }
    Ok(format!("{value:0width$x}", width = usize::from(width)))
}

pub fn parse(
    raw: &str,
    format: &ValueFormat,
    kind: &ValueType,
    map: &[WordMap],
    units: &UnitTable,
) -> Result<Value, String> {
    if let ValueFormat::Hex { width } = format
        && (raw.len() != usize::from(*width) || !raw.bytes().all(|byte| byte.is_ascii_hexdigit()))
    {
        return Err("reply has the wrong hexadecimal width or digits".into());
    }
    if let ValueType::Enum(words) = kind {
        let word = if map.is_empty() {
            raw
        } else {
            map.iter()
                .find(|entry| {
                    if matches!(format, ValueFormat::Hex { .. }) {
                        entry.written.value.eq_ignore_ascii_case(raw)
                    } else {
                        entry.written.value == raw
                    }
                })
                .map(|entry| entry.value.value.as_str())
                .ok_or("reply word is absent from map")?
        };
        return words
            .iter()
            .find(|word_name| word_name.as_str() == word)
            .cloned()
            .map(Value::Word)
            .ok_or_else(|| "reply word is absent from the type".into());
    }
    let value = match (format, kind) {
        (ValueFormat::Decimal { unit, register, .. }, ValueType::Quantity(dimension))
            if &unit.dimension == dimension =>
        {
            if units.lookup(&unit.symbol) != Some(unit) {
                return Err("reply unit is not declared".into());
            }
            Value::Quantity(match register {
                None => Quantity {
                    value: Decimal::parse(raw).map_err(|e| format!("decimal reply: {e:?}"))?,
                    unit: unit.clone(),
                },
                Some(register) => crate::register::read(&unhex(raw)?, unit, register)?,
            })
        }
        (ValueFormat::Integer { layout }, ValueType::Int) => {
            Value::Int(crate::register::read_integer(&unhex(raw)?, layout)?)
        }
        (ValueFormat::Hex { .. }, ValueType::Int) => {
            Value::Int(i128::from_str_radix(raw, 16).map_err(|_| "integer reply overflow")?)
        }
        (ValueFormat::Hex { .. }, ValueType::Address) => {
            Value::Address(u64::from_str_radix(raw, 16).map_err(|_| "address reply overflow")?)
        }
        (ValueFormat::Hex { .. }, ValueType::Bytes) => Value::Bytes(unhex(raw)?),
        (ValueFormat::SlcanAutoId, ValueType::Int) => Value::Int(crate::slcan::id(raw)?),
        (ValueFormat::SlcanId { extended }, ValueType::Int) => {
            if !raw.starts_with(if *extended { 'T' } else { 't' }) {
                return Err("unexpected SLCAN frame format".into());
            }
            Value::Int(crate::slcan::id(raw)?)
        }
        (ValueFormat::SlcanDlc, ValueType::Int) => {
            Value::Int(crate::slcan::dlc(raw.as_bytes())? as i128)
        }
        (ValueFormat::SlcanOctets, ValueType::Bytes) => Value::Bytes(crate::slcan::octets(raw)?),
        (ValueFormat::SlcanData, ValueType::Bytes) => Value::Bytes(crate::slcan::data(raw)?),
        (ValueFormat::Natural, ValueType::Int) => {
            Value::Int(raw.parse::<i128>().map_err(|_| "invalid integer reply")?)
        }
        (ValueFormat::Natural, ValueType::Bool) => Value::Bool(match raw {
            "true" => true,
            "false" => false,
            _ => return Err("invalid boolean reply".into()),
        }),
        (ValueFormat::Natural | ValueFormat::Word, ValueType::Text) => Value::Text(raw.into()),
        _ => return Err("reply does not match the declared field format".into()),
    };
    Ok(value)
}

pub fn named<'a>(values: &'a [(Name, Value)], name: &Name) -> Result<&'a Value, String> {
    let mut matching = values.iter().filter(|(held, _)| held == name);
    let value = matching
        .next()
        .ok_or_else(|| format!("missing value {}", name.as_str()))?;
    if matching.next().is_some() {
        return Err(format!("ambiguous value {}", name.as_str()));
    }
    Ok(&value.1)
}
