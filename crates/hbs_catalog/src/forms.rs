//! The words and the value forms of a type file (section 4.3 and 4.4): type ids, effect
//! classes, parameter type words, durations, twin literals and expressions, and conditions.

use hbs_schema::{
    Dimension, EffectClass, Name, Nanos, Quantity, QuantityParseError, TreeValue, TypeId, Value,
    ValueType,
};
use hbs_script::{Condition, Operand, ScriptKind, parse_condition};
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
    pub(crate) fn condition(
        &mut self,
        value: &TreeValue,
        undeclared: CatalogKind,
        refer: impl FnOnce(&str) -> Lookup,
    ) -> Option<Condition> {
        let text = self.findings.text(value)?;
        let condition = match parse_condition(text) {
            Ok(condition) => condition,
            Err(found) if found.kind.0 == ScriptKind::NotSupportedYet.as_str() => {
                self.findings.report(
                    CatalogKind::NotSupportedYet,
                    value.range,
                    format!("조건 `{text}`는 1단계 부분집합 밖의 꼴이다"),
                );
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

/// The type words of design 6.8 that a later contract reads, and the enumeration form.
fn is_later_type_word(text: &str) -> bool {
    matches!(text, "temperature" | "bytes" | "address" | "path" | "image") || text.starts_with('(')
}
