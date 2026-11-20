//! The words and the value forms of a type file (section 4.3 and 4.4): type ids, effect
//! classes, parameter type words, durations, twin literals and expressions, and conditions.

use hbs_schema::{
    Dimension, EffectClass, Name, Nanos, Quantity, QuantityParseError, TreeValue, TypeId, Value,
    ValueType,
};
use hbs_script::{Condition, ConditionTest, Operand, ValueExpr, parse_condition};
use hbs_text::ByteRange;

use crate::declared::{Lookup, Written};
use crate::decode::Decoder;
use crate::kind::CatalogKind;
use crate::model::TwinExpr;

/// Where a twin expression stands, for what `{name}` may name.
pub(crate) enum Scope<'w, 't> {
    /// `[twin.verb.<verb>]`: the parameters of that verb.
    Verb(&'w Written<'t>),
    /// `[twin.reading.<reading>]`: no parameters.
    Reading,
}

impl Decoder<'_, '_> {
    /// `type`: a type id `<name>@<major>`.
    pub(crate) fn type_id(&mut self, value: &TreeValue) -> Option<TypeId> {
        let text = self.findings.text(value)?;
        let id = TypeId::parse(text);
        if id.is_none() {
            self.findings.report(
                CatalogKind::TypeIdInvalid,
                value.range,
                format!("타입 id `<이름>@<major>`가 아니다: `{text}`"),
            );
        }
        id
    }

    /// `effect`: a spelling of the product's effect classes.
    pub(crate) fn effect(&mut self, value: &TreeValue) -> Option<EffectClass> {
        let text = self.findings.text(value)?;
        let effect = EffectClass::parse(text);
        if effect.is_none() {
            self.findings.report(
                CatalogKind::EffectUnknown,
                value.range,
                format!("제품에 없는 효과 등급 철자다: `{text}`"),
            );
        }
        effect
    }

    /// The `type` of a parameter: a type word of section 4.3.
    pub(crate) fn param_type(&mut self, value: &TreeValue) -> Option<ValueType> {
        let text = self.findings.text(value)?;
        let value_type = match text {
            "voltage" => ValueType::Quantity(Dimension::Voltage),
            "current" => ValueType::Quantity(Dimension::Current),
            "power" => ValueType::Quantity(Dimension::Power),
            "resistance" => ValueType::Quantity(Dimension::Resistance),
            "frequency" => ValueType::Quantity(Dimension::Frequency),
            "duration" => ValueType::Quantity(Dimension::Duration),
            "ratio" => ValueType::Quantity(Dimension::Ratio),
            "int" => ValueType::Int,
            "bool" => ValueType::Bool,
            "text" => ValueType::Text,
            later if is_later_type_word(later) => {
                self.findings.report(
                    CatalogKind::NotSupportedYet,
                    value.range,
                    format!("인자 타입 `{later}`는 1단계 부분집합 밖이다"),
                );
                return None;
            }
            other => {
                self.findings.report(
                    CatalogKind::ValueType,
                    value.range,
                    format!("인자 타입 낱말이 아니다: `{other}`"),
                );
                return None;
            }
        };
        Some(value_type)
    }

    /// A duration above zero in whole nanoseconds (the time of section 4.3).
    pub(crate) fn duration(&mut self, text: &str, range: ByteRange) -> Option<Nanos> {
        let quantity = self.quantity(text, range)?;
        if quantity.unit.dimension != Dimension::Duration {
            self.findings.report(
                CatalogKind::DimensionMismatch,
                range,
                format!("시간이 아니다: `{text}`"),
            );
            return None;
        }
        match quantity.to_nanos() {
            Ok(Nanos(0)) => {
                self.findings.report(
                    CatalogKind::ValueType,
                    range,
                    "주기가 0이다. 0인 주기로는 표본의 간격이 정해지지 않는다".to_owned(),
                );
                None
            }
            Ok(nanos) => Some(nanos),
            Err(_) => {
                self.findings.report(
                    CatalogKind::ValueType,
                    range,
                    format!("ns의 정수배인 0 이상의 시간이 아니다: `{text}`"),
                );
                None
            }
        }
    }

    /// A quantity of the unit table, with the findings of its three failures.
    fn quantity(&mut self, text: &str, range: ByteRange) -> Option<Quantity> {
        match Quantity::parse(text, self.units) {
            Ok(quantity) => Some(quantity),
            Err(QuantityParseError::UnitMissing) => {
                self.findings.report(
                    CatalogKind::UnitMissing,
                    range,
                    format!("단위가 없는 양이다: `{text}`"),
                );
                None
            }
            Err(QuantityParseError::UnitUnknown { symbol }) => {
                self.findings.report(
                    CatalogKind::UnitUnknown,
                    range,
                    format!("단위 표에 없는 철자다: `{symbol}`"),
                );
                None
            }
            Err(QuantityParseError::Number(_) | QuantityParseError::Trailing { .. }) => {
                self.findings.report(
                    CatalogKind::ValueType,
                    range,
                    format!("양이 아니다: `{text}`"),
                );
                None
            }
        }
    }

    /// A twin literal: a name is a word, anything else a quantity. A literal never names a
    /// variable.
    pub(crate) fn literal(&mut self, value: &TreeValue) -> Option<Value> {
        let text = self.findings.text(value)?;
        self.literal_text(text, value.range)
    }

    fn literal_text(&mut self, text: &str, range: ByteRange) -> Option<Value> {
        if let Some(word) = Name::new(text) {
            return Some(Value::Word(word));
        }
        self.quantity(text, range).map(Value::Quantity)
    }

    /// A twin expression, the first form that fits: `{name}` is a parameter, a name of a
    /// state variable or input is that variable, anything else is a literal.
    pub(crate) fn expression(
        &mut self,
        value: &TreeValue,
        scope: Scope<'_, '_>,
    ) -> Option<TwinExpr> {
        let text = self.findings.text(value)?;
        if let Some(inside) = text
            .strip_prefix('{')
            .and_then(|rest| rest.strip_suffix('}'))
        {
            let param = self.findings.name(inside, value.range)?;
            let message = match scope {
                Scope::Verb(params) => (params.lookup(param.as_str()) == Lookup::Undeclared)
                    .then(|| format!("`{{{}}}`는 이 동작의 인자가 아니다", param.as_str())),
                Scope::Reading => Some(format!(
                    "`{{{}}}`: 쌍둥이 읽기 표에는 인자가 없다",
                    param.as_str()
                )),
            };
            if let Some(message) = message {
                self.findings
                    .report(CatalogKind::TwinNameUnknown, value.range, message);
            }
            return Some(TwinExpr::Param(param));
        }
        if let Some(name) = Name::new(text)
            && self.declared.var(name.as_str()) == Lookup::Declared
        {
            return Some(TwinExpr::Var(name));
        }
        self.literal_text(text, value.range).map(TwinExpr::Literal)
    }

    /// A condition of the type file, read by the condition grammar. Its left operand is a
    /// bare name, which `refer` holds against what this place may name; an undeclared name is
    /// `undeclared`. Every finding covers the whole string value.
    ///
    /// A condition of a form this crate does not read yet is `not-supported-yet` before
    /// anything else, whatever the parser made of it (plan W-4): the full parser types the
    /// forms of contract 22, and [`is_type_form`] refuses them here. The parser of stage 1
    /// refuses them itself with the subset marker, whose spelling is one in every crate (plan
    /// C-7).
    pub(crate) fn condition(
        &mut self,
        value: &TreeValue,
        undeclared: CatalogKind,
        refer: impl FnOnce(&str) -> Lookup,
    ) -> Option<Condition> {
        let text = self.findings.text(value)?;
        let later = || format!("조건 `{text}`는 1단계 부분집합 밖의 꼴이다");
        let condition = match parse_condition(text) {
            Ok(condition) if !is_type_form(&condition) => {
                self.findings
                    .report(CatalogKind::NotSupportedYet, value.range, later());
                return None;
            }
            Ok(condition) => condition,
            Err(found) if found.kind.0 == CatalogKind::NotSupportedYet.as_str() => {
                self.findings
                    .report(CatalogKind::NotSupportedYet, value.range, later());
                return None;
            }
            Err(found) => {
                self.findings.report(
                    CatalogKind::ConditionInvalid,
                    value.range,
                    format!("조건 문법에 맞지 않는다: `{text}` ({})", found.message),
                );
                return None;
            }
        };
        let Operand::Bare(left) = &condition.left else {
            self.findings.report(
                CatalogKind::OperandNotAllowed,
                value.range,
                format!("타입 파일의 조건은 맨 이름만 읽는다: `{text}`"),
            );
            return None;
        };
        if refer(left.value.as_str()) == Lookup::Undeclared {
            let message = match undeclared {
                CatalogKind::MemberUnknown => format!(
                    "`{}`는 이 타입의 값 하나짜리 읽기가 아니다",
                    left.value.as_str()
                ),
                _ => format!(
                    "`{}`는 쌍둥이의 상태 변수나 입력이 아니다",
                    left.value.as_str()
                ),
            };
            self.findings.report(undeclared, value.range, message);
        }
        Some(condition)
    }
}

/// Whether a condition is of the forms a type file has in stage 1: a left operand that is a
/// bare name or `role.reading[.field]` without arguments (which has its own finding), and a
/// comparison with, or a range of, numbers, quantities and words. Every other form of the
/// grammar (contract 22: a `call` or `$` source, reading arguments, a source alone,
/// `contains`, `matches`, a string, a tolerance or a prefixed integer as the value) is not.
fn is_type_form(condition: &Condition) -> bool {
    let left = match &condition.left {
        Operand::Reading { args, .. } => args.is_empty(),
        Operand::Bare(_) => true,
        _ => false,
    };
    let values = match &condition.test {
        ConditionTest::Compare { value, .. } => is_type_value(&value.value),
        ConditionTest::InRange { low, high } => {
            is_type_value(&low.value) && is_type_value(&high.value)
        }
        _ => false,
    };
    left && values
}

/// A number, a quantity or a word.
fn is_type_value(value: &ValueExpr) -> bool {
    matches!(
        value,
        ValueExpr::Number(_) | ValueExpr::Quantity { .. } | ValueExpr::Word(_)
    )
}

/// The type words of design 6.8 that a later contract reads, and the enumeration form.
fn is_later_type_word(text: &str) -> bool {
    matches!(text, "temperature" | "bytes" | "address" | "path" | "image") || text.starts_with('(')
}

#[cfg(test)]
mod tests {
    use hbs_schema::{Decimal, Name, Spanned, TypeName};
    use hbs_script::{
        Argument, Call, CompareOp, Condition, ConditionTest, Operand, Radix, Reference, ValueExpr,
    };
    use hbs_text::ByteRange;

    use super::is_type_form;

    const AT: ByteRange = ByteRange { start: 0, end: 1 };

    fn spanned<T>(value: T) -> Spanned<T> {
        Spanned { value, range: AT }
    }

    fn name(text: &str) -> Spanned<Name> {
        match Name::new(text) {
            Some(name) => spanned(name),
            None => panic!("`{text}` is no name"),
        }
    }

    fn decimal(mantissa: i128) -> Decimal {
        match Decimal::from_parts(mantissa, 0) {
            Some(decimal) => decimal,
            None => panic!("{mantissa} is no decimal"),
        }
    }

    fn twelve() -> ValueExpr {
        ValueExpr::Number(decimal(12))
    }

    fn output() -> Operand {
        Operand::Bare(name("output"))
    }

    fn equals(value: ValueExpr) -> ConditionTest {
        ConditionTest::Compare {
            op: spanned(CompareOp::Eq),
            value: spanned(value),
        }
    }

    fn of(left: Operand, test: ConditionTest) -> Condition {
        Condition {
            range: AT,
            left,
            test,
        }
    }

    #[test]
    fn the_stage_1_forms_are_type_forms() {
        let volts = || ValueExpr::Quantity {
            number: decimal(12),
            unit: spanned("V".to_owned()),
        };
        let reading = Operand::Reading {
            role: name("main"),
            reading: name("output"),
            field: None,
            args: Vec::new(),
        };
        for test in [
            equals(twelve()),
            equals(ValueExpr::Word(name("on").value)),
            equals(volts()),
            ConditionTest::InRange {
                low: spanned(twelve()),
                high: spanned(volts()),
            },
        ] {
            assert!(is_type_form(&of(output(), test.clone())));
            // `role.reading` is a stage-1 form: its own finding is `operand-not-allowed`.
            assert!(is_type_form(&of(reading.clone(), test)));
        }
    }

    #[test]
    fn every_later_form_of_a_condition_is_no_type_form() {
        let text = || ValueExpr::Text("on".to_owned());
        let call = Call {
            name: spanned(match TypeName::new("power_up") {
                Some(name) => name,
                None => panic!("no type name"),
            }),
            primary: None,
            args: Vec::new(),
        };
        let with_argument = Operand::Reading {
            role: name("main"),
            reading: name("output"),
            field: None,
            args: vec![Argument {
                name: name("channel"),
                value: spanned(twelve()),
            }],
        };
        let level = || Reference::Name {
            name: name("level").value,
            field: None,
        };
        let later_values = [
            text(),
            ValueExpr::Raw("on".to_owned()),
            ValueExpr::Bytes(vec![0x30]),
            ValueExpr::Integer {
                value: 0x30,
                radix: Radix::Hex,
            },
            ValueExpr::Reference(level()),
            ValueExpr::Reference(Reference::Dut {
                path: vec![name("rail").value],
            }),
            ValueExpr::Toleranced {
                center: Box::new(spanned(twelve())),
                tolerance: Box::new(spanned(twelve())),
            },
        ];
        let mut later = vec![
            of(with_argument, equals(twelve())),
            of(Operand::Call(call), equals(twelve())),
            of(Operand::Reference(spanned(level())), equals(twelve())),
            of(output(), ConditionTest::Occurs),
            of(output(), ConditionTest::Contains(spanned(text()))),
            of(output(), ConditionTest::Matches(spanned(text()))),
        ];
        for value in later_values {
            later.push(of(output(), equals(value.clone())));
            later.push(of(
                output(),
                ConditionTest::InRange {
                    low: spanned(value),
                    high: spanned(twelve()),
                },
            ));
        }
        for condition in later {
            assert!(!is_type_form(&condition), "{condition:?}");
        }
    }
}
