//! The byte peer's own register spelling (contract 35, 32.3.1; FX-CONF). Written from the
//! contract's rule and not from the driver's codec, which this crate never links: the integer
//! is cut into its bytes most significant first, grouped into 16-bit words, the words put in
//! the declared word order and the two bytes of each word in the declared byte order. A
//! quantity is the whole number of steps it is, exactly; nothing is rounded or wrapped.
use crate::conformance::Said;
use hbs_bench::template::{Order, Register, RegisterLayout, RegisterWidth};
use hbs_schema::{Quantity, Unit};

fn width(layout: &RegisterLayout) -> Result<usize, Said> {
    if !layout.consistent() {
        return Err(human!(
            "peer: register orders do not fit its width",
            "상대: 레지스터의 차례가 그 폭에 맞지 않는다"
        ));
    }
    Ok(match layout.width {
        RegisterWidth::Bits8 => 1,
        RegisterWidth::Bits16 => 2,
        RegisterWidth::Bits32 => 4,
        RegisterWidth::Bits64 => 8,
    })
}

/// The wire position of each byte of the integer, most significant byte first: the index of
/// the byte that carries it on the wire.
fn positions(layout: &RegisterLayout, count: usize) -> Vec<usize> {
    if count == 1 {
        return vec![0];
    }
    let words = count / 2;
    (0..count)
        .map(|significance| {
            let (word, high) = (significance / 2, significance % 2 == 0);
            let word = match layout.word_order {
                Some(Order::LeastSignificantFirst) => words - 1 - word,
                _ => word,
            };
            let first = match layout.byte_order {
                Some(Order::LeastSignificantFirst) => !high,
                _ => high,
            };
            word * 2 + usize::from(!first)
        })
        .collect()
}

/// The register bytes of the integer `value`, refused outside the declared width and sign.
pub(super) fn bytes(value: i128, layout: &RegisterLayout) -> Result<Vec<u8>, Said> {
    let count = width(layout)?;
    let bits = u32::try_from(count * 8)
        .map_err(|_| human!("peer: register width", "상대: 레지스터의 폭을 셀 수 없다"))?;
    let (low, high) = if layout.signed {
        (-(1_i128 << (bits - 1)), (1_i128 << (bits - 1)) - 1)
    } else {
        (0, (1_i128 << bits) - 1)
    };
    if value < low || value > high {
        return Err(human!(
            "peer: {value} is outside the register range {low}..={high}",
            "상대: {value}는 레지스터의 범위 {low}..={high} 밖이다"
        ));
    }
    let unsigned = if value < 0 {
        value + (1_i128 << bits)
    } else {
        value
    };
    let mut wire = vec![0; count];
    for (significance, at) in positions(layout, count).into_iter().enumerate() {
        let shift = 8 * (count - 1 - significance);
        wire[at] = u8::try_from((unsigned >> shift) & 0xff).map_err(|_| {
            human!(
                "peer: register byte",
                "상대: 레지스터의 바이트를 짓지 못했다"
            )
        })?;
    }
    Ok(wire)
}

/// The integer the register bytes carry; a reply of another width is refused.
pub(super) fn integer(wire: &[u8], layout: &RegisterLayout) -> Result<i128, Said> {
    let count = width(layout)?;
    if wire.len() != count {
        return Err(human!(
            "peer: register bytes have another width",
            "상대: 레지스터의 바이트가 다른 폭이다"
        ));
    }
    let mut unsigned = 0_i128;
    for at in positions(layout, count) {
        unsigned = (unsigned << 8) | i128::from(wire[at]);
    }
    let bits = u32::try_from(count * 8)
        .map_err(|_| human!("peer: register width", "상대: 레지스터의 폭을 셀 수 없다"))?;
    Ok(if layout.signed && unsigned >= 1_i128 << (bits - 1) {
        unsigned - (1_i128 << bits)
    } else {
        unsigned
    })
}

/// The whole number of steps the quantity is in the register's unit, exactly.
pub(super) fn count(value: &Quantity, unit: &Unit, register: &Register) -> Result<i128, Said> {
    let converted = value
        .convert(unit)
        .map_err(|error| {
            human!(
                |lang| "peer: register quantity: {}",
                "상대: 레지스터의 양: {}",
                crate::words::quantity_fault_in(&error, lang)
            )
        })?
        .value;
    let step = &register.step;
    if step.mantissa() <= 0 {
        return Err(human!(
            "peer: register step is not above zero",
            "상대: 레지스터의 배율이 0보다 크지 않다"
        ));
    }
    // Both as integers of the finer of the two scales: a count is their exact quotient.
    let scale = converted.scale().max(step.scale());
    let scaled = |mantissa: i128, from: u8| {
        10_i128
            .checked_pow(u32::from(scale - from))
            .and_then(|factor| mantissa.checked_mul(factor))
            .ok_or_else(|| {
                human!(
                    "peer: register quantity overflow",
                    "상대: 레지스터의 양을 세다가 넘쳤다"
                )
            })
    };
    let numerator = scaled(converted.mantissa(), converted.scale())?;
    let denominator = scaled(step.mantissa(), step.scale())?;
    if numerator % denominator != 0 {
        return Err(human!(
            "peer: quantity is no whole number of register steps",
            "상대: 양이 레지스터 배율의 정수배가 아니다"
        ));
    }
    Ok(numerator / denominator)
}
