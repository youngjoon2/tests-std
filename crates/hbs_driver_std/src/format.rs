//! Exact value spelling. No truncation, rounding, request retry, or inferred enum ordinal.
use hbs_bench::{descriptor::WordMap, template::ValueFormat};
use hbs_schema::{
    Decimal, DecimalError, Name, Quantity, QuantityError, UnitTable, Value, ValueType, human_text,
    language::LocalizedText,
};

pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        text.push(char::from(DIGITS[usize::from(byte >> 4)]));
        text.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    text
}

/// Why a decimal calculation has no result, in Korean. The English half of a driver text keeps
/// the error's `Debug` form that records hold.
pub fn decimal_korean(error: &DecimalError) -> String {
    match error {
        DecimalError::Syntax { at } => format!("수의 꼴이 아님 · 바이트 {at}"),
        DecimalError::TooPrecise => "소수 자릿수가 한도를 넘음".to_owned(),
        DecimalError::Overflow => "수 범위를 넘음".to_owned(),
        DecimalError::Inexact => "정확한 수로 나타낼 수 없음".to_owned(),
        DecimalError::DivisionByZero => "0으로 나눔".to_owned(),
    }
}

/// Why a quantity has no conversion, in Korean (see [`decimal_korean`]).
pub fn quantity_korean(error: &QuantityError) -> String {
    match error {
        QuantityError::DimensionMismatch { .. } => "차원이 다른 단위".to_owned(),
        QuantityError::Number(error) => decimal_korean(error),
        QuantityError::TemperatureScales { left, right } => {
            format!("영점이 다른 온도 단위: {left}, {right}")
        }
        QuantityError::ToleranceBelowZero => "0보다 작은 허용 오차".to_owned(),
        QuantityError::RatioOfTemperature => "온도에는 쓸 수 없는 비율 허용 오차".to_owned(),
    }
}

/// A unit conversion that failed: `unit conversion: <Debug>` / `단위를 바꾸지 못함: <words>`.
pub fn conversion(error: &QuantityError) -> LocalizedText {
    LocalizedText {
        english: format!("unit conversion: {error:?}"),
        korean: format!("단위를 바꾸지 못함: {}", quantity_korean(error)),
    }
}

pub fn unhex(text: &str) -> Result<Vec<u8>, LocalizedText> {
    let compact = text
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace())
        .collect::<Vec<_>>();
    if compact.len() % 2 != 0 || compact.iter().any(|byte| !byte.is_ascii_hexdigit()) {
        return Err(human_text!(
            "invalid hexadecimal bytes",
            "16진수 바이트의 꼴이 아님"
        ));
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
                _ => Err(human_text!("invalid hex digit", "16진수 숫자가 아님")),
            }
        })
        .collect()
}

fn decimal(
    value: &Quantity,
    precision: u8,
    unit: &hbs_schema::Unit,
) -> Result<String, LocalizedText> {
    let converted = value.convert(unit).map_err(|e| conversion(&e))?.value;
    let mut mantissa = converted.mantissa();
    let scale_overflow = || human_text!("decimal scale overflow", "소수 자릿수 계산이 넘침");
    if converted.scale() > precision {
        let divisor = 10_i128
            .checked_pow(u32::from(converted.scale() - precision))
            .ok_or_else(scale_overflow)?;
        if mantissa % divisor != 0 {
            return Err(human_text!(
                "value cannot be represented at the declared precision",
                "선언한 정밀도로 나타낼 수 없는 값"
            ));
        }
        mantissa /= divisor;
    } else {
        let factor = 10_i128
            .checked_pow(u32::from(precision - converted.scale()))
            .ok_or_else(scale_overflow)?;
        mantissa = mantissa.checked_mul(factor).ok_or_else(|| {
            human_text!(
                "decimal representation overflow",
                "소수 표기가 수 범위를 넘음"
            )
        })?;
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

pub fn spell(value: &Value, format: &ValueFormat) -> Result<String, LocalizedText> {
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
            u128::try_from(*value).map_err(|_| {
                human_text!(
                    "hex needs an unsigned value",
                    "16진수에는 부호 없는 값이 필요함"
                )
            })?,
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
        _ => {
            return Err(human_text!(
                "value does not match its declared byte format",
                "값이 선언한 바이트 형식과 맞지 않음"
            ));
        }
    };
    if text.contains(['\r', '\n']) {
        return Err(human_text!(
            "a substituted value contains a line delimiter",
            "넣은 값에 줄 구분자가 있음"
        ));
    }
    Ok(text)
}

fn fixed_hex(value: u128, width: u8) -> Result<String, LocalizedText> {
    let text = format!("{value:x}");
    if text.len() > usize::from(width) {
        return Err(human_text!(
            "value exceeds hexadecimal width",
            "값이 16진수 폭을 넘음"
        ));
    }
    Ok(format!("{value:0width$x}", width = usize::from(width)))
}

pub fn parse(
    raw: &str,
    format: &ValueFormat,
    kind: &ValueType,
    map: &[WordMap],
    units: &UnitTable,
) -> Result<Value, LocalizedText> {
    if let ValueFormat::Hex { width } = format
        && (raw.len() != usize::from(*width) || !raw.bytes().all(|byte| byte.is_ascii_hexdigit()))
    {
        return Err(human_text!(
            "reply has the wrong hexadecimal width or digits",
            "응답의 16진수 폭이나 숫자가 맞지 않음"
        ));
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
                .ok_or_else(|| {
                    human_text!(
                        "reply word is absent from map",
                        "응답의 낱말이 `map`에 없음"
                    )
                })?
        };
        return words
            .iter()
            .find(|word_name| word_name.as_str() == word)
            .cloned()
            .map(Value::Word)
            .ok_or_else(|| {
                human_text!(
                    "reply word is absent from the type",
                    "응답의 낱말이 타입에 없음"
                )
            });
    }
    let value = match (format, kind) {
        (ValueFormat::Decimal { unit, register, .. }, ValueType::Quantity(dimension))
            if &unit.dimension == dimension =>
        {
            if units.lookup(&unit.symbol) != Some(unit) {
                return Err(human_text!(
                    "reply unit is not declared",
                    "응답의 단위를 선언하지 않음"
                ));
            }
            Value::Quantity(match register {
                None => Quantity {
                    value: Decimal::parse(raw).map_err(|e| LocalizedText {
                        english: format!("decimal reply: {e:?}"),
                        korean: format!("소수 응답을 읽지 못함: {}", decimal_korean(&e)),
                    })?,
                    unit: unit.clone(),
                },
                Some(register) => crate::register::read(&unhex(raw)?, unit, register)?,
            })
        }
        (ValueFormat::Integer { layout }, ValueType::Int) => {
            Value::Int(crate::register::read_integer(&unhex(raw)?, layout)?)
        }
        (ValueFormat::Hex { .. }, ValueType::Int) => Value::Int(
            i128::from_str_radix(raw, 16)
                .map_err(|_| human_text!("integer reply overflow", "정수 응답이 범위를 넘음"))?,
        ),
        (ValueFormat::Hex { .. }, ValueType::Address) => Value::Address(
            u64::from_str_radix(raw, 16)
                .map_err(|_| human_text!("address reply overflow", "주소 응답이 범위를 넘음"))?,
        ),
        (ValueFormat::Hex { .. }, ValueType::Bytes) => Value::Bytes(unhex(raw)?),
        (ValueFormat::SlcanAutoId, ValueType::Int) => Value::Int(crate::slcan::id(raw)?),
        (ValueFormat::SlcanId { extended }, ValueType::Int) => {
            if !raw.starts_with(if *extended { 'T' } else { 't' }) {
                return Err(human_text!(
                    "unexpected SLCAN frame format",
                    "예상과 다른 SLCAN 프레임 형식"
                ));
            }
            Value::Int(crate::slcan::id(raw)?)
        }
        (ValueFormat::SlcanDlc, ValueType::Int) => {
            Value::Int(crate::slcan::dlc(raw.as_bytes())? as i128)
        }
        (ValueFormat::SlcanOctets, ValueType::Bytes) => Value::Bytes(crate::slcan::octets(raw)?),
        (ValueFormat::SlcanData, ValueType::Bytes) => Value::Bytes(crate::slcan::data(raw)?),
        (ValueFormat::Natural, ValueType::Int) => Value::Int(
            raw.parse::<i128>()
                .map_err(|_| human_text!("invalid integer reply", "정수 응답의 꼴이 아님"))?,
        ),
        (ValueFormat::Natural, ValueType::Bool) => Value::Bool(match raw {
            "true" => true,
            "false" => false,
            _ => {
                return Err(human_text!(
                    "invalid boolean reply",
                    "참·거짓 응답의 꼴이 아님"
                ));
            }
        }),
        (ValueFormat::Natural | ValueFormat::Word, ValueType::Text) => Value::Text(raw.into()),
        _ => {
            return Err(human_text!(
                "reply does not match the declared field format",
                "응답이 선언한 필드 형식과 맞지 않음"
            ));
        }
    };
    Ok(value)
}

pub fn named<'a>(values: &'a [(Name, Value)], name: &Name) -> Result<&'a Value, LocalizedText> {
    let name = name.as_str();
    let mut matching = values.iter().filter(|(held, _)| held.as_str() == name);
    let value = matching
        .next()
        .ok_or_else(|| human_text!("missing value {name}", "값 없음: {name}"))?;
    if matching.next().is_some() {
        return Err(human_text!(
            "ambiguous value {name}",
            "이름이 겹치는 값: {name}"
        ));
    }
    Ok(&value.1)
}
