//! Exact binary spelling of a register (contract 35, 32.3.1). A quantity is sent as a whole
//! number of steps inside the declared width, an integer as itself; nothing is rounded, cut
//! or wrapped. A quantity read is the count times the step, exactly, in the format's unit.
use crate::format::{conversion, decimal_korean};
use hbs_bench::template::{Order, Register, RegisterLayout, RegisterWidth};
use hbs_schema::{Decimal, DecimalError, Quantity, Unit, human_text, language::LocalizedText};

fn not_whole() -> LocalizedText {
    human_text!(
        "value is no whole number of register steps",
        "값이 레지스터 단계의 정수배가 아님"
    )
}
fn inconsistent() -> LocalizedText {
    human_text!(
        "inconsistent register declaration",
        "앞뒤가 맞지 않는 레지스터 선언"
    )
}

/// The bytes of `value` as a count of `register`, in the declared byte and word orders.
pub fn spell(value: &Quantity, unit: &Unit, register: &Register) -> Result<Vec<u8>, LocalizedText> {
    declared(register)?;
    let converted = value.convert(unit).map_err(|e| conversion(&e))?.value;
    let count = match converted.checked_div(&register.step) {
        Ok(count) => whole(count).ok_or_else(not_whole)?,
        Err(DecimalError::Inexact) => {
            return Err(not_whole());
        }
        Err(error) => {
            return Err(LocalizedText {
                english: format!("value has no exact register count: {error:?}"),
                korean: format!(
                    "값의 레지스터 개수를 정확히 셀 수 없음: {}",
                    decimal_korean(&error)
                ),
            });
        }
    };
    encode(count, &register.layout)
}

/// The quantity the bytes of `register` carry, in `unit`.
pub fn read(bytes: &[u8], unit: &Unit, register: &Register) -> Result<Quantity, LocalizedText> {
    declared(register)?;
    let count = decode(bytes, &register.layout)?;
    let value = Decimal::from_parts(count, 0)
        .ok_or_else(|| {
            human_text!(
                "register count has no decimal",
                "레지스터 개수를 소수로 나타낼 수 없음"
            )
        })?
        .checked_mul(&register.step)
        .map_err(|e| LocalizedText {
            english: format!("register value: {e:?}"),
            korean: format!("레지스터 값을 셀 수 없음: {}", decimal_korean(&e)),
        })?;
    Ok(Quantity {
        value,
        unit: unit.clone(),
    })
}

/// The bytes of the integer `value` in `layout` (FX-CONF): the integer itself, no step.
pub fn spell_integer(value: i128, layout: &RegisterLayout) -> Result<Vec<u8>, LocalizedText> {
    consistent(layout)?;
    encode(value, layout)
}

/// The integer the bytes of `layout` carry.
pub fn read_integer(bytes: &[u8], layout: &RegisterLayout) -> Result<i128, LocalizedText> {
    consistent(layout)?;
    decode(bytes, layout)
}

/// A value built by hand is checked like a parsed one: the orders the width needs and no
/// other, and a step above zero.
fn declared(register: &Register) -> Result<(), LocalizedText> {
    consistent(&register.layout)?;
    if register.step.mantissa() <= 0 {
        return Err(inconsistent());
    }
    Ok(())
}

fn consistent(layout: &RegisterLayout) -> Result<(), LocalizedText> {
    if !layout.consistent() {
        return Err(inconsistent());
    }
    Ok(())
}

fn whole(value: Decimal) -> Option<i128> {
    let divisor = 10_i128.checked_pow(u32::from(value.scale()))?;
    (value.mantissa() % divisor == 0).then(|| value.mantissa() / divisor)
}

fn bits(layout: &RegisterLayout) -> u32 {
    match layout.width {
        RegisterWidth::Bits8 => 8,
        RegisterWidth::Bits16 => 16,
        RegisterWidth::Bits32 => 32,
        RegisterWidth::Bits64 => 64,
    }
}

fn encode(count: i128, layout: &RegisterLayout) -> Result<Vec<u8>, LocalizedText> {
    let bits = bits(layout);
    let span = 1_i128 << bits;
    let (low, high) = if layout.signed {
        (-(span / 2), span / 2 - 1)
    } else {
        (0, span - 1)
    };
    if count < low || count > high {
        return Err(human_text!(
            "register count {count} is outside the register range {low}..={high}",
            "레지스터 범위 {low}..={high} 밖의 개수: {count}"
        ));
    }
    let raw = u64::try_from(count.rem_euclid(span))
        .map_err(|_| human_text!("register count overflow", "레지스터 개수가 범위를 넘음"))?;
    let width = layout.width.bytes();
    let mut bytes = raw.to_be_bytes()[8 - width..].to_vec();
    arrange(&mut bytes, layout);
    Ok(bytes)
}

fn decode(bytes: &[u8], layout: &RegisterLayout) -> Result<i128, LocalizedText> {
    if bytes.len() != layout.width.bytes() {
        return Err(human_text!(
            "reply has the wrong register width",
            "응답의 레지스터 폭이 맞지 않음"
        ));
    }
    let mut ordered = bytes.to_vec();
    // Both rearrangements are their own inverse.
    arrange(&mut ordered, layout);
    let raw = ordered
        .iter()
        .fold(0_i128, |value, byte| (value << 8) | i128::from(*byte));
    let span = 1_i128 << bits(layout);
    Ok(if layout.signed && raw >= span / 2 {
        raw - span
    } else {
        raw
    })
}

/// From most significant first to the declared orders: words reversed for a least
/// significant word first, the two bytes of each word swapped for a least significant byte
/// first. Applied to wire bytes it gives the most significant first order back.
fn arrange(bytes: &mut [u8], layout: &RegisterLayout) {
    if layout.word_order == Some(Order::LeastSignificantFirst) {
        let words = bytes.len() / 2;
        for index in 0..words / 2 {
            let (front, back) = (index * 2, (words - 1 - index) * 2);
            bytes.swap(front, back);
            bytes.swap(front + 1, back + 1);
        }
    }
    if layout.byte_order == Some(Order::LeastSignificantFirst) {
        for word in bytes.as_chunks_mut::<2>().0 {
            word.swap(0, 1);
        }
    }
}
