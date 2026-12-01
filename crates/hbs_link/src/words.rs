//! The words of another crate's values where a person reads them: a conformance failure, a
//! code command's fault on a console (package FU3-ENG E4). What the device or the operating
//! system said stays as written; what the host says is in the language asked for. No value of
//! another crate is shown in its `Debug` form, and none of its facts is left out. The words of
//! `hbs_rpc`'s values are that crate's own (`Error::said`, `EndReason::said` and the others,
//! FU3-ENG F4): they are not made again here.

use hbs_schema::{DecimalError, Dimension, QuantityError, UnitTable, language::Language};

/// A wire value that does not read as its declared type, in `lang`, with what was received.
pub fn value_fault_in(fault: &hbs_wire::device::ValueFault, lang: Language) -> String {
    use hbs_wire::device::ValueFault;
    match fault {
        ValueFault::NotOfType { raw } => hbs_schema::human_format!(
            lang,
            "not of the declared type: {raw}",
            "선언한 타입이 아니다: {raw}"
        ),
        ValueFault::UnitUnknown { symbol } => {
            hbs_schema::human_format!(lang, "unknown unit: {symbol}", "모르는 단위: {symbol}")
        }
        ValueFault::UnitMissing => lang
            .label("a quantity without its unit", "단위 없는 양")
            .to_owned(),
    }
}

/// The word of a dimension: the product's word (design 6.8, judgment D-24), a pack's qualified
/// name, and for the two product dimensions without a word, what they measure. A dimension none
/// of those name (one this crate does not know yet: `Dimension` is non-exhaustive) is named by
/// the units of the product table that measure it ([`by_units`]), so which one it is stays
/// seen (BB3 FN-F15: before, every such dimension was the one phrase `dimension without a word`).
fn dimension(dimension: &Dimension, lang: Language) -> String {
    if let Dimension::Pack(name) = dimension {
        return name.as_str().to_owned();
    }
    let table = UnitTable::product();
    if let Some(word) = table.dimension_name(dimension) {
        return word.to_owned();
    }
    match dimension {
        Dimension::Data => "data".to_owned(),
        Dimension::DataRate => "data rate".to_owned(),
        other => by_units(other, &table, lang),
    }
}

/// A dimension named by the symbols of the units of `table` that measure it, in the table's
/// order: `the dimension of V, mV` / `V, mV의 차원`. A dimension of no unit of the table has
/// neither word nor unit to be named by, and says so.
fn by_units(dimension: &Dimension, table: &UnitTable, lang: Language) -> String {
    let symbols: Vec<&str> = table
        .units()
        .iter()
        .filter(|unit| unit.dimension == *dimension)
        .map(|unit| unit.symbol.as_str())
        .collect();
    if symbols.is_empty() {
        return lang
            .label(
                "a dimension without a word or a unit",
                "낱말도 단위도 없는 차원",
            )
            .to_owned();
    }
    let symbols = symbols.join(", ");
    hbs_schema::human_format!(lang, "the dimension of {symbols}", "{symbols}의 차원")
}

/// A decimal calculation or text without a result, in `lang`, with the byte where a text stops
/// being a number.
pub fn decimal_fault_in(fault: &DecimalError, lang: Language) -> String {
    match fault {
        DecimalError::Syntax { at } => hbs_schema::human_format!(
            lang,
            "not a number from byte {at}",
            "{at}바이트부터 수가 아니다"
        ),
        DecimalError::TooPrecise => lang
            .label(
                "more digits after the point than a decimal holds",
                "소수점 아래 자릿수가 너무 많다",
            )
            .to_owned(),
        DecimalError::Overflow => lang
            .label("the number does not fit", "수가 범위를 넘는다")
            .to_owned(),
        DecimalError::Inexact => lang
            .label("no exact result", "정확한 결과가 없다")
            .to_owned(),
        DecimalError::DivisionByZero => lang.label("division by zero", "0으로 나눔").to_owned(),
    }
}

/// A calculation with quantities that has no result, in `lang`, with its facts: the two
/// dimensions, the number's fault, the two temperature units.
pub fn quantity_fault_in(fault: &QuantityError, lang: Language) -> String {
    match fault {
        QuantityError::DimensionMismatch { left, right } => hbs_schema::human_format!(
            lang,
            "different dimensions: {} and {}",
            "차원이 다르다: {}와 {}",
            dimension(left, lang),
            dimension(right, lang)
        ),
        QuantityError::Number(number) => hbs_schema::human_format!(
            lang,
            "the number has no result: {}",
            "수의 계산에 결과가 없다: {}",
            decimal_fault_in(number, lang)
        ),
        QuantityError::TemperatureScales { left, right } => hbs_schema::human_format!(
            lang,
            "temperatures in {left} and {right} are not converted",
            "{left}와 {right}의 온도는 서로 바꾸지 않는다"
        ),
        QuantityError::ToleranceBelowZero => lang
            .label("a tolerance below zero", "0보다 작은 허용 오차")
            .to_owned(),
        QuantityError::RatioOfTemperature => lang
            .label(
                "a ratio tolerance around a temperature",
                "온도 둘레의 비율 허용 오차",
            )
            .to_owned(),
    }
}

#[cfg(test)]
mod tests {
    //! The words of each value, by hand (FU3-ENG F5, F6). The slips: a `Debug` form again (a
    //! variant's name, braces), a fact left out (the received text, the symbol, the two
    //! dimensions, the number's fault, the byte), the two languages swapped.
    use super::*;
    use hbs_schema::language::Language::{English, Korean};
    use hbs_wire::device::ValueFault;

    #[test]
    fn a_value_fault_keeps_what_was_received() {
        let not = ValueFault::NotOfType {
            raw: "\"EXAMPLE\"".into(),
        };
        assert_eq!(
            value_fault_in(&not, English),
            "not of the declared type: \"EXAMPLE\""
        );
        assert_eq!(
            value_fault_in(&not, Korean),
            "선언한 타입이 아니다: \"EXAMPLE\""
        );
        let unknown = ValueFault::UnitUnknown {
            symbol: "xV".into(),
        };
        assert_eq!(value_fault_in(&unknown, English), "unknown unit: xV");
        assert_eq!(value_fault_in(&unknown, Korean), "모르는 단위: xV");
        assert_eq!(
            value_fault_in(&ValueFault::UnitMissing, English),
            "a quantity without its unit"
        );
    }

    #[test]
    fn a_quantity_fault_keeps_its_dimensions_and_its_number() {
        let mismatch = QuantityError::DimensionMismatch {
            left: Dimension::Voltage,
            right: Dimension::Current,
        };
        assert_eq!(
            quantity_fault_in(&mismatch, English),
            "different dimensions: voltage and current"
        );
        assert_eq!(
            quantity_fault_in(&mismatch, Korean),
            "차원이 다르다: voltage와 current"
        );
        let data = QuantityError::DimensionMismatch {
            left: Dimension::Data,
            right: Dimension::DataRate,
        };
        assert_eq!(
            quantity_fault_in(&data, English),
            "different dimensions: data and data rate"
        );
        let number = QuantityError::Number(DecimalError::Syntax { at: 3 });
        assert_eq!(
            quantity_fault_in(&number, English),
            "the number has no result: not a number from byte 3"
        );
        assert_eq!(
            quantity_fault_in(&number, Korean),
            "수의 계산에 결과가 없다: 3바이트부터 수가 아니다"
        );
        assert_eq!(
            quantity_fault_in(
                &QuantityError::TemperatureScales {
                    left: "degC".into(),
                    right: "K".into()
                },
                English
            ),
            "temperatures in degC and K are not converted"
        );
        let pack = Dimension::Pack(
            hbs_schema::TypeName::new("acme.speed").unwrap_or_else(|| panic!("hand name")),
        );
        assert_eq!(
            quantity_fault_in(
                &QuantityError::DimensionMismatch {
                    left: pack,
                    right: Dimension::Pressure
                },
                Korean
            ),
            "차원이 다르다: acme.speed와 pressure"
        );
        for fault in [
            DecimalError::TooPrecise,
            DecimalError::Overflow,
            DecimalError::Inexact,
            DecimalError::DivisionByZero,
        ] {
            let words = quantity_fault_in(&QuantityError::Number(fault), English);
            assert!(
                !words.contains("Number(") && !words.contains("Too") && !words.contains('{'),
                "{words}"
            );
        }
    }

    /// FN-F15 of BB3: a dimension without a word is named by the units that measure it, so
    /// which one it is stays seen; one without a unit says it has neither. The words are by
    /// hand, in the product table's order. The slips: one phrase for every such dimension again
    /// (before), units of another dimension, the languages swapped.
    #[test]
    fn a_dimension_without_a_word_is_named_by_its_units() {
        let table = UnitTable::product();
        assert_eq!(
            by_units(&Dimension::Voltage, &table, English),
            "the dimension of uV, mV, V, kV"
        );
        assert_eq!(
            by_units(&Dimension::Data, &table, Korean),
            "bit, byte, kB, MB의 차원"
        );
        let pack = Dimension::Pack(
            hbs_schema::TypeName::new("acme.speed").unwrap_or_else(|| panic!("hand name")),
        );
        assert_eq!(
            by_units(&pack, &table, English),
            "a dimension without a word or a unit"
        );
        assert_eq!(by_units(&pack, &table, Korean), "낱말도 단위도 없는 차원");
        // Every dimension this crate knows has its word, not the units' phrase.
        for (known, word) in [
            (Dimension::Voltage, "voltage"),
            (Dimension::Inductance, "inductance"),
            (Dimension::Data, "data"),
            (Dimension::DataRate, "data rate"),
        ] {
            assert_eq!(dimension(&known, Korean), word);
        }
    }
}
