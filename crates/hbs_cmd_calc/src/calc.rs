//! The twelve commands of the product pack `calc` (`hbs_catalog.md`, "계산 코드 명령 팩 `calc`";
//! ADR 0059 3): each reads the arguments of its declaration (`packs/calc/pack.toml`) from the
//! wire, computes from them alone and answers one output `value`, or the word of its failure.
//!
//! An argument this program cannot take (a missing or unknown one, one not of its declared type,
//! a unit the product unit table does not hold) is no failure of the calculation: the call is
//! refused with an error answer that says why ([`Refusal`]). The host's plan binds the arguments
//! to the declarations, so a refusal says that the two sides disagree.

use hbs_schema::language::LocalizedText;
use hbs_schema::{
    Decimal, DecimalError, Dimension, Quantity, QuantityError, Unit, UnitTable, Value, ValueType,
    human_text,
};
use hbs_wire::device::{ArgValue, ErrorKind, ValueFault, arg_from_wire};

use crate::number::{self, Base};
use crate::pattern;
use crate::text::{dimension_korean, value_korean};

/// Why a calculation has no value: the closed table of reasons (`hbs_catalog.md`, 실패와 그
/// 까닭). The word goes into the result's `detail`; no zero, empty text or false stands in for
/// the value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// A number a decimal (an `i128` mantissa, `Decimal::MAX_SCALE` digits after the point) or
    /// an `i128` cannot hold.
    Overflow,
    /// A division by zero.
    DivisionByZero,
    /// A quantity that cannot be written exactly in the unit it must be written in.
    InexactUnit,
    /// Temperatures whose zero points a factor cannot relate.
    Temperature,
    /// A bit operand below zero, or a shift outside `0 .. 127`.
    OutOfRange,
    /// A pattern that does not compile within the size limit, or with another number of capture
    /// groups than the command needs.
    PatternInvalid,
    /// No match, or a match the capture group takes no part in.
    NoCapture,
    /// A captured text that is not a number in the command's grammar.
    NotANumber,
}

impl Failure {
    /// Every reason, in the order of the table.
    #[cfg(test)]
    pub const ALL: [Failure; 8] = [
        Failure::Overflow,
        Failure::DivisionByZero,
        Failure::InexactUnit,
        Failure::Temperature,
        Failure::OutOfRange,
        Failure::PatternInvalid,
        Failure::NoCapture,
        Failure::NotANumber,
    ];

    /// The word of the reason, as the result's `detail` carries it.
    pub fn word(self) -> &'static str {
        match self {
            Failure::Overflow => "overflow",
            Failure::DivisionByZero => "division_by_zero",
            Failure::InexactUnit => "inexact_unit",
            Failure::Temperature => "temperature",
            Failure::OutOfRange => "out_of_range",
            Failure::PatternInvalid => "pattern_invalid",
            Failure::NoCapture => "no_capture",
            Failure::NotANumber => "not_a_number",
        }
    }
}

/// A call this program does not take: the kind and the text of its error answer. The text is a
/// pair; the error answer carries its English half ([`crate::text::on_wire`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub kind: ErrorKind,
    pub detail: LocalizedText,
}

impl Refusal {
    fn rejected(detail: LocalizedText) -> Refusal {
        Refusal {
            kind: ErrorKind::Rejected,
            detail,
        }
    }
}

/// How a call ends without its value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The calculation has no value: the result is `failed` with the reason's word.
    Failed(Failure),
    /// The call is not taken: an error answer.
    Refused(Refusal),
}

impl From<Failure> for Stop {
    fn from(failure: Failure) -> Stop {
        Stop::Failed(failure)
    }
}

impl From<Refusal> for Stop {
    fn from(refusal: Refusal) -> Stop {
        Stop::Refused(refusal)
    }
}

/// The value of the output `value` of the command `command` for `args`, in its canonical
/// spelling (a quantity's number has no zero at the end of its fraction).
pub fn run(command: &str, args: &[(String, ArgValue)]) -> Result<Value, Stop> {
    let units = UnitTable::product();
    let given = Args {
        given: args,
        units: &units,
    };
    match command {
        "calc.diff@1" => {
            given.only(&["a", "b"])?;
            let (a, b) = given.alike("a", "b")?;
            quantity(a.checked_sub(&b))
        }
        "calc.sum@1" => {
            given.only(&["a", "b"])?;
            let (a, b) = given.alike("a", "b")?;
            quantity(a.checked_add(&b))
        }
        "calc.abs_diff@1" => {
            given.only(&["a", "b"])?;
            let (a, b) = given.alike("a", "b")?;
            let difference = a.checked_sub(&b).map_err(reason)?;
            let magnitude = difference
                .value
                .mantissa()
                .checked_abs()
                .ok_or(Failure::Overflow)?;
            let value = Decimal::from_parts(magnitude, difference.value.scale())
                .ok_or(Failure::Overflow)?;
            quantity(Ok(Quantity {
                value,
                unit: difference.unit,
            }))
        }
        "calc.scale@1" => {
            given.only(&["value", "factor"])?;
            let value = given.quantity("value")?;
            let factor = given.quantity_of("factor", &Dimension::Ratio)?;
            // A temperature's zero point is a convention: a part of it depends on the scale.
            if value.unit.dimension == Dimension::Temperature {
                return Err(Failure::Temperature.into());
            }
            let pure = factor.to_base().map_err(reason)?;
            let scaled = value.value.checked_mul(&pure).map_err(number)?;
            quantity(Ok(Quantity {
                value: scaled,
                unit: value.unit,
            }))
        }
        "calc.ratio@1" => {
            given.only(&["a", "b"])?;
            let (a, b) = given.alike("a", "b")?;
            if a.unit.dimension == Dimension::Temperature {
                return Err(Failure::Temperature.into());
            }
            let percent = units
                .lookup("%")
                .cloned()
                .ok_or_else(|| missing_unit("%"))?;
            let top = a.to_base().map_err(reason)?;
            let bottom = b.to_base().map_err(reason)?;
            // a / b in the pure number, times 100 for `%`.
            let value = number::quotient(top, bottom, 2)?;
            quantity(Ok(Quantity {
                value,
                unit: percent,
            }))
        }
        "calc.power@1" => {
            given.only(&["voltage", "current"])?;
            let voltage = given.quantity_of("voltage", &Dimension::Voltage)?;
            let current = given.quantity_of("current", &Dimension::Current)?;
            let watt = units
                .lookup("W")
                .cloned()
                .ok_or_else(|| missing_unit("W"))?;
            let volts = voltage.to_base().map_err(reason)?;
            let amperes = current.to_base().map_err(reason)?;
            let value = volts.checked_mul(&amperes).map_err(number)?;
            quantity(Ok(Quantity { value, unit: watt }))
        }
        "calc.resistance@1" => {
            given.only(&["voltage", "current"])?;
            let voltage = given.quantity_of("voltage", &Dimension::Voltage)?;
            let current = given.quantity_of("current", &Dimension::Current)?;
            let ohm = units
                .lookup("ohm")
                .cloned()
                .ok_or_else(|| missing_unit("ohm"))?;
            let volts = voltage.to_base().map_err(reason)?;
            let amperes = current.to_base().map_err(reason)?;
            let value = number::quotient(volts, amperes, 0)?;
            quantity(Ok(Quantity { value, unit: ohm }))
        }
        "calc.from_count@1" => {
            given.only(&["count", "lsb"])?;
            let count = given.int("count")?;
            let lsb = given.quantity("lsb")?;
            let count = Decimal::from_parts(count, 0).ok_or(Failure::Overflow)?;
            let value = count.checked_mul(&lsb.value).map_err(number)?;
            quantity(Ok(Quantity {
                value,
                unit: lsb.unit,
            }))
        }
        "calc.bits@1" => {
            given.only(&["value", "mask", "shift"])?;
            let value = given.int("value")?;
            let mask = given.int("mask")?;
            let shift = given.int("shift")?;
            if value < 0 || mask < 0 {
                return Err(Failure::OutOfRange.into());
            }
            let shift = u32::try_from(shift)
                .ok()
                .filter(|shift| *shift <= 127)
                .ok_or(Failure::OutOfRange)?;
            Ok(Value::Int((value & mask) >> shift))
        }
        "calc.matches@1" => {
            given.only(&["text", "pattern"])?;
            let text = given.text("text")?;
            let pattern = given.text("pattern")?;
            Ok(Value::Bool(pattern::matches(&text, &pattern)?))
        }
        "calc.capture_number@1" => {
            given.only(&["text", "pattern", "unit"])?;
            let text = given.text("text")?;
            let pattern = given.text("pattern")?;
            let unit = given.unit("unit")?;
            let captured = pattern::captured(&text, &pattern)?;
            let value = number::read_number(captured)?;
            Ok(Value::Quantity(Quantity { value, unit }))
        }
        "calc.capture_int@1" => {
            given.only(&["text", "pattern", "base"])?;
            let text = given.text("text")?;
            let pattern = given.text("pattern")?;
            let base = match given.word("base", &["dec", "hex"])?.as_str() {
                "hex" => Base::Hex,
                _ => Base::Decimal,
            };
            let captured = pattern::captured(&text, &pattern)?;
            Ok(Value::Int(number::read_int(captured, base)?))
        }
        other => Err(Refusal {
            kind: ErrorKind::Unsupported,
            detail: human_text!(
                "{other} is not a command of the calc pack",
                "calc 팩의 명령이 아님: {other}"
            ),
        }
        .into()),
    }
}

/// A quantity result in its canonical spelling, or the reason of its failure.
fn quantity(result: Result<Quantity, QuantityError>) -> Result<Value, Stop> {
    let result = result.map_err(reason)?;
    Ok(Value::Quantity(Quantity {
        value: number::canonical(result.value)?,
        unit: result.unit,
    }))
}

/// The reason of a calculation with quantities that has no result. Two dimensions do not meet
/// here: the arguments are read with the dimension their declaration follows.
fn reason(error: QuantityError) -> Stop {
    match error {
        QuantityError::TemperatureScales { .. } | QuantityError::RatioOfTemperature => {
            Failure::Temperature.into()
        }
        QuantityError::Number(error) => conversion(error).into(),
        // The English keeps the `Debug` text of the two dimensions it had; the Korean names them.
        QuantityError::DimensionMismatch { left, right } => Refusal::rejected(LocalizedText {
            english: format!("the dimensions {left:?} and {right:?} do not meet"),
            korean: format!(
                "서로 맞지 않는 차원: {}, {}",
                dimension_korean(&left),
                dimension_korean(&right)
            ),
        })
        .into(),
        QuantityError::ToleranceBelowZero => Refusal::rejected(human_text!(
            "a tolerance below zero is no argument of calc",
            "0보다 작은 허용 오차는 calc의 인자가 아님"
        ))
        .into(),
    }
}

/// The reason of a unit conversion that has no result: inexact (a factor whose quotient has no
/// end, or more digits after the point than a decimal holds), or too large.
fn conversion(error: DecimalError) -> Failure {
    match error {
        DecimalError::Inexact => Failure::InexactUnit,
        DecimalError::DivisionByZero => Failure::DivisionByZero,
        DecimalError::Overflow | DecimalError::TooPrecise | DecimalError::Syntax { .. } => {
            Failure::Overflow
        }
    }
}

/// The reason of an exact product or sum that has no result: it is too large, or has more digits
/// after the point than a decimal holds.
fn number(error: DecimalError) -> Stop {
    match error {
        DecimalError::DivisionByZero => Failure::DivisionByZero.into(),
        DecimalError::Overflow
        | DecimalError::TooPrecise
        | DecimalError::Inexact
        | DecimalError::Syntax { .. } => Failure::Overflow.into(),
    }
}

/// A unit of the product table that is not in it: the table changed under this program.
fn missing_unit(symbol: &str) -> Refusal {
    Refusal::rejected(human_text!(
        "the product unit table holds no {symbol}",
        "제품 단위 표에 없는 단위: {symbol}"
    ))
}

/// The arguments of one call, read against the declaration of the command.
struct Args<'a> {
    given: &'a [(String, ArgValue)],
    units: &'a UnitTable,
}

impl Args<'_> {
    /// Refuses an argument the declaration does not name, and one named twice.
    fn only(&self, declared: &[&str]) -> Result<(), Refusal> {
        for (index, (name, _)) in self.given.iter().enumerate() {
            if !declared.contains(&name.as_str()) {
                return Err(Refusal::rejected(human_text!(
                    "argument {name}: not a parameter of the command",
                    "인자 {name}: 명령이 선언하지 않은 인자"
                )));
            }
            if self.given[..index].iter().any(|(other, _)| other == name) {
                return Err(Refusal::rejected(human_text!(
                    "argument {name}: given twice",
                    "인자 {name}: 두 번 줌"
                )));
            }
        }
        Ok(())
    }

    /// The argument `name`, which the call must give.
    fn arg(&self, name: &str) -> Result<&ArgValue, Refusal> {
        self.given
            .iter()
            .find(|(given, _)| given == name)
            .map(|(_, value)| value)
            .ok_or_else(|| {
                Refusal::rejected(human_text!("argument {name}: missing", "인자 {name}: 없음"))
            })
    }

    /// The argument `name` read as `expected`.
    fn read(&self, name: &str, expected: &ValueType) -> Result<Value, Refusal> {
        arg_from_wire(self.arg(name)?, expected, self.units).map_err(|fault| {
            Refusal::rejected(human_text!(
                |lang| "argument {}: {}",
                "인자 {}: {}",
                name,
                said(&fault).text(lang)
            ))
        })
    }

    /// A quantity of any dimension (`quantity`): its unit must be one of the product table.
    fn quantity(&self, name: &str) -> Result<Quantity, Refusal> {
        let symbol = self.arg(name)?.unit.clone().ok_or_else(|| {
            Refusal::rejected(human_text!(
                "argument {name}: a quantity without its unit",
                "인자 {name}: 단위 없는 양"
            ))
        })?;
        let unit = self.units.lookup(&symbol).ok_or_else(|| {
            Refusal::rejected(human_text!(
                "argument {name}: the unit {symbol} is not in the product unit table this program calculates with",
                "인자 {name}: 이 프로그램이 계산에 쓰는 제품 단위 표에 없는 단위 {symbol}"
            ))
        })?;
        self.quantity_of(name, &unit.dimension)
    }

    /// A quantity of `dimension` (a dimension word, or `like:<a>` once `a` is read).
    fn quantity_of(&self, name: &str, dimension: &Dimension) -> Result<Quantity, Refusal> {
        match self.read(name, &ValueType::Quantity(dimension.clone()))? {
            Value::Quantity(quantity) => Ok(quantity),
            other => Err(not_of(name, &other, "a quantity", "양이 아닌 값")),
        }
    }

    /// `a: quantity` and `b: like:a`.
    fn alike(&self, a: &str, b: &str) -> Result<(Quantity, Quantity), Refusal> {
        let first = self.quantity(a)?;
        let second = self.quantity_of(b, &first.unit.dimension)?;
        Ok((first, second))
    }

    fn int(&self, name: &str) -> Result<i128, Refusal> {
        match self.read(name, &ValueType::Int)? {
            Value::Int(value) => Ok(value),
            other => Err(not_of(name, &other, "an integer", "정수가 아닌 값")),
        }
    }

    fn text(&self, name: &str) -> Result<String, Refusal> {
        match self.read(name, &ValueType::Text)? {
            Value::Text(value) => Ok(value),
            other => Err(not_of(name, &other, "a text", "글이 아닌 값")),
        }
    }

    /// A unit (`unit`) of the product table.
    fn unit(&self, name: &str) -> Result<Unit, Refusal> {
        match self.read(name, &ValueType::Unit)? {
            Value::Unit(unit) => Ok(unit),
            other => Err(not_of(name, &other, "a unit", "단위가 아닌 값")),
        }
    }

    /// A word of the enumeration `words`.
    fn word(&self, name: &str, words: &[&str]) -> Result<String, Refusal> {
        let words = words
            .iter()
            .map(|word| {
                hbs_schema::Name::new(word).ok_or_else(|| {
                    Refusal::rejected(human_text!(
                        "the word {word} is not a name",
                        "이름이 아닌 낱말: {word}"
                    ))
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        match self.read(name, &ValueType::Enum(words))? {
            Value::Word(word) => Ok(word.as_str().to_owned()),
            other => Err(not_of(name, &other, "a word", "낱말이 아닌 값")),
        }
    }
}

/// The refusal of an argument read as another kind of value than its type's. The English keeps
/// the `Debug` text of the value it had; the Korean names the value in words.
fn not_of(name: &str, other: &Value, english: &str, korean: &str) -> Refusal {
    Refusal::rejected(LocalizedText {
        english: format!("argument {name}: {other:?} is not {english}"),
        korean: format!("인자 {name}: {korean}: {}", value_korean(other)),
    })
}

/// Why an argument is not of its type, in words.
fn said(fault: &ValueFault) -> LocalizedText {
    match fault {
        ValueFault::NotOfType { raw } => human_text!(
            "{raw} is not of the declared type",
            "선언된 타입이 아닌 값: {raw}"
        ),
        ValueFault::UnitUnknown { symbol } => human_text!(
            "the unit {symbol} is not a unit of the declared dimension in the product unit table",
            "제품 단위 표에서 선언된 차원의 단위가 아님: {symbol}"
        ),
        ValueFault::UnitMissing => human_text!("a quantity without its unit", "단위 없는 양"),
    }
}

#[cfg(test)]
mod tests {
    //! The commands by hand, the failure of each reason among them (CALC-N2 acceptance 2: each
    //! reason with its own word). Each case names the slip it catches.
    use super::*;
    use hbs_schema::Name;
    use hbs_wire::device::value_to_wire;

    /// One argument in its wire spelling, as the host writes it (`hbs_wire.md` 4.1).
    fn arg(name: &str, value: Value) -> (String, ArgValue) {
        (name.to_owned(), value_to_wire(&value).unwrap())
    }

    fn amount(name: &str, value: &str, unit: &str) -> (String, ArgValue) {
        let unit = match UnitTable::product().lookup(unit) {
            Some(unit) => unit.clone(),
            // A unit outside the product table, as a pack may declare one.
            None => Unit {
                symbol: unit.to_owned(),
                dimension: Dimension::Pack(hbs_schema::TypeName::new("acme.speed").unwrap()),
                factor: Decimal::parse("1").unwrap(),
            },
        };
        let value = Decimal::parse(value).unwrap();
        arg(name, Value::Quantity(Quantity { value, unit }))
    }

    fn int(name: &str, value: &str) -> (String, ArgValue) {
        arg(name, Value::Int(value.parse().unwrap()))
    }

    fn text(name: &str, value: &str) -> (String, ArgValue) {
        arg(name, Value::Text(value.to_owned()))
    }

    fn unit(name: &str, symbol: &str) -> (String, ArgValue) {
        arg(
            name,
            Value::Unit(UnitTable::product().lookup(symbol).unwrap().clone()),
        )
    }

    fn word(name: &str, value: &str) -> (String, ArgValue) {
        arg(name, Value::Word(Name::new(value).unwrap()))
    }

    /// The value's spelling: the number and the unit, an integer, a truth value.
    fn spelled(value: Result<Value, Stop>) -> String {
        match value {
            Ok(Value::Quantity(quantity)) => quantity.to_string(),
            Ok(Value::Int(value)) => format!("{value} as int"),
            Ok(Value::Bool(value)) => format!("{value} as bool"),
            other => panic!("not a calc value: {other:?}"),
        }
    }

    fn failed(value: Result<Value, Stop>) -> &'static str {
        match value {
            Err(Stop::Failed(failure)) => failure.word(),
            other => panic!("not a failure: {other:?}"),
        }
    }

    /// The words of the closed table, in its order. Slip: a word misspelled against the
    /// contract's table (the record and the hand vectors carry these bytes).
    #[test]
    fn the_failure_words_are_those_of_the_table() {
        assert_eq!(
            Failure::ALL.map(Failure::word),
            [
                "overflow",
                "division_by_zero",
                "inexact_unit",
                "temperature",
                "out_of_range",
                "pattern_invalid",
                "no_capture",
                "not_a_number",
            ]
        );
    }

    /// Differences, sums and their units: the result in the unit of `a`, `b` converted exactly;
    /// an inexact conversion and two temperature scales fail with their words; a sum beyond the
    /// mantissa overflows. Slips: the result in the unit of `b` or the base unit, a conversion
    /// that rounds (1 s as 0.0166… min), degC and K subtracted as numbers, a wrapped sum.
    #[test]
    fn differences_and_sums_are_exact_in_the_unit_of_a() {
        let pair =
            |a: (&str, &str), b: (&str, &str)| vec![amount("a", a.0, a.1), amount("b", b.0, b.1)];
        assert_eq!(
            spelled(run("calc.diff@1", &pair(("12000", "mV"), ("11.9", "V")))),
            "100 mV"
        );
        assert_eq!(
            spelled(run("calc.diff@1", &pair(("12", "V"), ("11900", "mV")))),
            "0.1 V"
        );
        assert_eq!(
            spelled(run("calc.sum@1", &pair(("1.5", "V"), ("250", "mV")))),
            "1.75 V"
        );
        assert_eq!(
            spelled(run("calc.abs_diff@1", &pair(("1", "V"), ("1.5", "V")))),
            "0.5 V"
        );
        assert_eq!(
            spelled(run("calc.diff@1", &pair(("1", "V"), ("1", "V")))),
            "0 V"
        );
        assert_eq!(
            spelled(run("calc.diff@1", &pair(("25", "degC"), ("20", "degC")))),
            "5 degC"
        );
        assert_eq!(
            failed(run("calc.diff@1", &pair(("1", "min"), ("1", "s")))),
            "inexact_unit"
        );
        assert_eq!(
            failed(run("calc.sum@1", &pair(("25", "degC"), ("300", "K")))),
            "temperature"
        );
        let most = i128::MAX.to_string();
        assert_eq!(
            failed(run("calc.sum@1", &pair((&most, "V"), ("1", "V")))),
            "overflow"
        );
        let least = i128::MIN.to_string();
        assert_eq!(
            failed(run("calc.abs_diff@1", &pair((&least, "V"), ("0", "V")))),
            "overflow"
        );
    }

    /// A scale by a ratio, in the unit of the value; a temperature fails; a product beyond the
    /// mantissa or the scale overflows. Slips: 150 % taken as 150, the factor's unit for the
    /// result, a temperature scaled, a product rounded.
    #[test]
    fn a_scale_is_by_the_pure_number_of_a_ratio() {
        let args = |value: (&str, &str), factor: (&str, &str)| {
            vec![
                amount("value", value.0, value.1),
                amount("factor", factor.0, factor.1),
            ]
        };
        assert_eq!(
            spelled(run("calc.scale@1", &args(("3.3", "V"), ("150", "%")))),
            "4.95 V"
        );
        assert_eq!(
            spelled(run("calc.scale@1", &args(("2", "mA"), ("500000", "ppm")))),
            "1 mA"
        );
        assert_eq!(
            failed(run("calc.scale@1", &args(("20", "degC"), ("50", "%")))),
            "temperature"
        );
        let most = i128::MAX.to_string();
        assert_eq!(
            failed(run("calc.scale@1", &args((&most, "V"), ("200", "%")))),
            "overflow"
        );
        let fine = format!("0.{}1", "0".repeat(28));
        assert_eq!(
            failed(run("calc.scale@1", &args((&fine, "V"), ("1", "ppm")))),
            "overflow"
        );
    }

    /// A ratio in `%` at twelve digits; zero below is its own failure; temperatures fail. Slips:
    /// the ratio as a pure number (0.25), more or fewer digits, 0 % for a zero below.
    #[test]
    fn a_ratio_is_a_percentage_at_twelve_digits() {
        let pair =
            |a: (&str, &str), b: (&str, &str)| vec![amount("a", a.0, a.1), amount("b", b.0, b.1)];
        assert_eq!(
            spelled(run("calc.ratio@1", &pair(("1", "V"), ("4", "V")))),
            "25 %"
        );
        assert_eq!(
            spelled(run("calc.ratio@1", &pair(("1", "V"), ("3", "V")))),
            "33.3333333333 %"
        );
        assert_eq!(
            spelled(run("calc.ratio@1", &pair(("500", "mV"), ("1", "V")))),
            "50 %"
        );
        assert_eq!(
            failed(run("calc.ratio@1", &pair(("1", "V"), ("0", "V")))),
            "division_by_zero"
        );
        assert_eq!(
            failed(run("calc.ratio@1", &pair(("20", "degC"), ("10", "degC")))),
            "temperature"
        );
    }

    /// Power and resistance in their base units: exact product, quotient at twelve digits, zero
    /// current its own failure. Slips: the product in mW for mA, a resistance rounded at other
    /// digits, a zero resistance for a zero current.
    #[test]
    fn power_and_resistance_are_in_watt_and_ohm() {
        let args = |v: (&str, &str), i: (&str, &str)| {
            vec![amount("voltage", v.0, v.1), amount("current", i.0, i.1)]
        };
        assert_eq!(
            spelled(run("calc.power@1", &args(("12", "V"), ("250", "mA")))),
            "3 W"
        );
        assert_eq!(
            spelled(run("calc.resistance@1", &args(("5", "V"), ("2", "mA")))),
            "2500 ohm"
        );
        assert_eq!(
            spelled(run("calc.resistance@1", &args(("1", "V"), ("3", "A")))),
            "0.333333333333 ohm"
        );
        assert_eq!(
            failed(run("calc.resistance@1", &args(("1", "V"), ("0", "mA")))),
            "division_by_zero"
        );
    }

    /// A count times its step, in the step's unit; beyond the mantissa it overflows. Slips: the
    /// count added, the base unit for the result, a wrapped product.
    #[test]
    fn a_count_times_its_step() {
        let args =
            |count: &str, lsb: (&str, &str)| vec![int("count", count), amount("lsb", lsb.0, lsb.1)];
        assert_eq!(
            spelled(run("calc.from_count@1", &args("2048", ("0.5", "mV")))),
            "1024 mV"
        );
        assert_eq!(
            spelled(run("calc.from_count@1", &args("-3", ("2", "mA")))),
            "-6 mA"
        );
        let most = i128::MAX.to_string();
        assert_eq!(
            failed(run("calc.from_count@1", &args(&most, ("2", "mA")))),
            "overflow"
        );
    }

    /// Bits: the mask then the shift; a negative operand or a shift outside 0 .. 127 is out of
    /// range. Slips: the shift before the mask, a negative value masked as two's complement, a
    /// shift of 128 wrapped to 0.
    #[test]
    fn bits_are_masked_then_shifted() {
        let args = |value: &str, mask: &str, shift: &str| {
            vec![int("value", value), int("mask", mask), int("shift", shift)]
        };
        assert_eq!(
            spelled(run("calc.bits@1", &args("165", "240", "4"))),
            "10 as int"
        );
        assert_eq!(
            spelled(run("calc.bits@1", &args("165", "15", "0"))),
            "5 as int"
        );
        assert_eq!(
            spelled(run("calc.bits@1", &args("255", "255", "127"))),
            "0 as int"
        );
        for (value, mask, shift) in [
            ("-1", "15", "0"),
            ("1", "-1", "0"),
            ("1", "1", "128"),
            ("1", "1", "-1"),
        ] {
            assert_eq!(
                failed(run("calc.bits@1", &args(value, mask, shift))),
                "out_of_range"
            );
        }
    }

    /// The pattern commands: a match is a truth value, a capture a number in the given unit or an
    /// integer in the given base; each failure with its word. Slips: false for a broken pattern,
    /// zero or an empty value for no capture, a not-a-number capture taken as zero.
    #[test]
    fn the_pattern_commands_capture_or_say_why_not() {
        let matches =
            |line: &str, pattern: &str| vec![text("text", line), text("pattern", pattern)];
        assert_eq!(
            spelled(run(
                "calc.matches@1",
                &matches("STAT VBAT=11900 mV", r"VBAT=\d+")
            )),
            "true as bool"
        );
        assert_eq!(
            spelled(run("calc.matches@1", &matches("STAT", "VBAT"))),
            "false as bool"
        );
        assert_eq!(
            failed(run("calc.matches@1", &matches("STAT", "("))),
            "pattern_invalid"
        );
        let number = |line: &str, pattern: &str, unit: &str| {
            vec![
                text("text", line),
                text("pattern", pattern),
                self::unit("unit", unit),
            ]
        };
        assert_eq!(
            spelled(run(
                "calc.capture_number@1",
                &number("STAT VBAT=11900 mV", r"VBAT=(\d+) mV", "mV")
            )),
            "11900 mV"
        );
        assert_eq!(
            spelled(run(
                "calc.capture_number@1",
                &number("T=21.50C", r"T=([0-9.]+)C", "degC")
            )),
            "21.5 degC"
        );
        assert_eq!(
            failed(run(
                "calc.capture_number@1",
                &number("STAT", r"VBAT=(\d+)", "mV")
            )),
            "no_capture"
        );
        assert_eq!(
            failed(run(
                "calc.capture_number@1",
                &number("V=1.2.3", r"V=([0-9.]+)", "V")
            )),
            "not_a_number"
        );
        assert_eq!(
            failed(run(
                "calc.capture_number@1",
                &number("VBAT=1", r"VBAT=\d+", "mV")
            )),
            "pattern_invalid"
        );
        let integer = |line: &str, pattern: &str, base: &str| {
            vec![
                text("text", line),
                text("pattern", pattern),
                word("base", base),
            ]
        };
        assert_eq!(
            spelled(run(
                "calc.capture_int@1",
                &integer("ID=0042", r"ID=(\d+)", "dec")
            )),
            "42 as int"
        );
        assert_eq!(
            spelled(run(
                "calc.capture_int@1",
                &integer("REG=0x1F", r"REG=(0x[0-9A-Fa-f]+)", "hex")
            )),
            "31 as int"
        );
        assert_eq!(
            spelled(run(
                "calc.capture_int@1",
                &integer("REG=ff", r"REG=([0-9a-f]+)", "hex")
            )),
            "255 as int"
        );
        assert_eq!(
            failed(run(
                "calc.capture_int@1",
                &integer("N=12x", r"N=(\S+)", "dec")
            )),
            "not_a_number"
        );
        let huge = format!("N={}", "9".repeat(40));
        assert_eq!(
            failed(run(
                "calc.capture_int@1",
                &integer(&huge, r"N=(\d+)", "dec")
            )),
            "overflow"
        );
    }

    /// Arguments outside the declaration are refused, not computed: a missing one, an unknown
    /// one, one twice, `b` of another dimension than `a`, a unit outside the product table, an
    /// unknown command, a word outside the enumeration. Slips: a missing argument taken as zero,
    /// a dimension mismatch computed, an unknown command answered as a failure of the table.
    #[test]
    fn arguments_outside_the_declaration_are_refused() {
        let refused = |command: &str, args: Vec<(String, ArgValue)>| match run(command, &args) {
            Err(Stop::Refused(refusal)) => refusal,
            other => panic!("{command} not refused: {other:?}"),
        };
        let missing = refused("calc.diff@1", vec![amount("a", "1", "V")]);
        assert_eq!(
            (missing.kind, missing.detail.english.as_str()),
            (ErrorKind::Rejected, "argument b: missing")
        );
        let unknown = refused(
            "calc.diff@1",
            vec![
                amount("a", "1", "V"),
                amount("b", "1", "V"),
                amount("c", "1", "V"),
            ],
        );
        assert_eq!(
            unknown.detail.english,
            "argument c: not a parameter of the command"
        );
        let twice = refused(
            "calc.diff@1",
            vec![amount("a", "1", "V"), amount("a", "1", "V")],
        );
        assert_eq!(twice.detail.english, "argument a: given twice");
        let other = refused(
            "calc.diff@1",
            vec![amount("a", "1", "V"), amount("b", "1", "A")],
        );
        assert!(
            other.detail.english.starts_with("argument b: the unit A"),
            "{other:?}"
        );
        let foreign = refused(
            "calc.sum@1",
            vec![amount("a", "1", "rpm"), amount("b", "1", "rpm")],
        );
        assert!(foreign.detail.english.contains("rpm"), "{foreign:?}");
        let command = refused("calc.mean@1", Vec::new());
        assert_eq!(command.kind, ErrorKind::Unsupported);
        let base = refused(
            "calc.capture_int@1",
            vec![
                text("text", "1"),
                text("pattern", "(1)"),
                word("base", "oct"),
            ],
        );
        assert!(base.detail.english.starts_with("argument base"), "{base:?}");
    }

    /// Every refusal of the calculation says why in both languages: the Korean has no English
    /// prose outside its spellings, and the English is the `detail` the hand transcript and the
    /// host saw before (`fixtures/s11/calc/program.transcript`). The slips: a Korean template
    /// left as the English sentence, the Korean half sent as the English, an English text
    /// changed on its way to the pair (the transcript compares it byte for byte).
    #[test]
    fn each_refusal_says_why_in_both_languages_with_the_english_as_before() {
        let refused = |command: &str, args: Vec<(String, ArgValue)>| match run(command, &args) {
            Err(Stop::Refused(refusal)) => refusal.detail,
            other => panic!("{command} not refused: {other:?}"),
        };
        let cases = [
            (
                refused("calc.mean@1", Vec::new()),
                "calc.mean@1 is not a command of the calc pack",
            ),
            (
                refused(
                    "calc.diff@1",
                    vec![amount("a", "1", "V"), amount("b", "1", "A")],
                ),
                "argument b: the unit A is not a unit of the declared dimension in the product \
                 unit table",
            ),
            (
                refused("calc.diff@1", vec![amount("a", "1", "V")]),
                "argument b: missing",
            ),
            (
                refused(
                    "calc.diff@1",
                    vec![amount("a", "1", "V"), amount("a", "1", "V")],
                ),
                "argument a: given twice",
            ),
            (
                refused(
                    "calc.diff@1",
                    vec![
                        amount("a", "1", "V"),
                        amount("b", "1", "V"),
                        amount("c", "1", "V"),
                    ],
                ),
                "argument c: not a parameter of the command",
            ),
            (
                refused(
                    "calc.sum@1",
                    vec![amount("a", "1", "rpm"), amount("b", "1", "rpm")],
                ),
                "argument a: the unit rpm is not in the product unit table this program \
                 calculates with",
            ),
        ];
        for (text, english) in cases {
            assert_eq!(text.english, english);
            crate::text::check::no_english_prose(&text.korean);
        }
        let mismatch = reason(QuantityError::DimensionMismatch {
            left: Dimension::Voltage,
            right: Dimension::Current,
        });
        let Stop::Refused(mismatch) = mismatch else {
            panic!("a dimension mismatch is no refusal");
        };
        assert_eq!(
            mismatch.detail.english,
            "the dimensions Voltage and Current do not meet"
        );
        assert_eq!(mismatch.detail.korean, "서로 맞지 않는 차원: 전압, 전류");
        let not_int = not_of("count", &Value::Bool(true), "an integer", "정수가 아닌 값");
        assert_eq!(
            not_int.detail.english,
            "argument count: Bool(true) is not an integer"
        );
        crate::text::check::no_english_prose(&not_int.detail.korean);
    }
}
