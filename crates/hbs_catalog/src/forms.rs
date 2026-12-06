//! The words and the value forms of a type file (sections 4.3, 4.4, 16.4 and 16.6): type ids,
//! effect classes, type words, durations, quantities, literals (with and without a declared
//! type), twin expressions, and conditions.
//!
//! The grammar of a parameter's type word, of a value read with a declared type and of a range
//! is public as well (section 27): [`read_type_word`], [`read_typed_value`] and
//! [`read_typed_range`] are the functions the decoder reads `type`, `default` and `range` of a
//! parameter with, without the rule of the type file's own units (`unit-foreign`, 16.7), which
//! is a rule of a type file and not of the grammar.

use crate::findings::wording;
use std::cmp::Ordering;

use hbs_schema::{
    Decimal, Dimension, EffectClass, Name, Nanos, Quantity, QuantityParseError, TreeKind,
    TreeValue, TypeId, Unit, UnitTable, Value, ValueType,
};
use hbs_script::{Condition, ConditionTest, Operand, Reference, ValueExpr, parse_condition};
use hbs_text::ByteRange;

use crate::declared::{Lookup, Written};
use crate::decode::Decoder;
use crate::findings::{Fail, written};
use crate::kind::CatalogKind;
use crate::model::TwinExpr;
use crate::registry::RegistryProblem;

/// What `{name}` may name where a twin expression stands.
#[derive(Clone, Copy)]
pub(crate) enum Params<'w, 't> {
    /// The parameters of the verb (`[twin.verb.<v>]`) or the reading (`[twin.reading.<r>]`)
    /// the entry is of. Unknown when the entry's key names nothing.
    Of(&'w Written<'t>),
    /// A twin rule: no parameter.
    None,
}

/// Where a type word stands, and which words that place takes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypePlace {
    /// A parameter or a twin table: every type word.
    Any,
    /// `type` of a reading, a field or an output: the types that are neither a quantity
    /// (`unit` says those) nor an enumeration (`values` says those).
    Other,
}

/// Where a condition stands, and what it may name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    /// `confirm` of a safe state: the bare name is a level reading of one value.
    Confirm,
    /// `when` of a twin reading or a twin rule: the bare name is a state variable or an
    /// input, and the value may be `$<name>` of one.
    Twin,
}

/// The extractors the engine knows (`hbs_catalog.md` 16.4).
const EXTRACTORS: [&str; 1] = [crate::extract::NUMBER];

impl Decoder<'_, '_> {
    /// `type`: a type id `<name>@<major>`.
    pub(crate) fn type_id(&mut self, value: &TreeValue) -> Option<TypeId> {
        let text = self.findings.text(value)?;
        let id = TypeId::parse(text);
        if id.is_none() {
            self.findings.report(
                CatalogKind::TypeIdInvalid,
                value.range,
                wording!(
                    "Invalid type ID {text}. Expected <name>@<major>.",
                    "타입 id `<이름>@<major>`가 아니다: `{text}`"
                ),
            );
        }
        id
    }

    /// An effect class spelling.
    pub(crate) fn effect_class(&mut self, value: &TreeValue) -> Option<EffectClass> {
        let text = self.findings.text(value)?;
        let effect = EffectClass::parse(text);
        if effect.is_none() {
            self.findings.report(
                CatalogKind::EffectUnknown,
                value.range,
                wording!(
                    "Unknown effect class: {text}",
                    "제품에 없는 효과 등급 철자다: `{text}`"
                ),
            );
        }
        effect
    }

    /// `extract`: a word of the engine's list of extractors.
    pub(crate) fn extractor(&mut self, value: &TreeValue) -> Option<Name> {
        let name = self.findings.value_name(value)?;
        if !EXTRACTORS.contains(&name.as_str()) {
            self.findings.report(
                CatalogKind::ExtractUnknown,
                value.range,
                wording!(
                    "Unknown extractor: {}. The supported extractor is number.",
                    "엔진이 아는 추출기가 아니다: `{}`. 아는 추출기는 `number`다",
                    name.as_str()
                ),
            );
            return None;
        }
        Some(name)
    }

    /// A type word (sections 4.3 and 16.4) at `place`.
    pub(crate) fn type_word(&mut self, value: &TreeValue, place: TypePlace) -> Option<ValueType> {
        let text = self.findings.text(value)?;
        let result = type_word_text(text, place, self.units);
        self.findings.kept(value.range, result)
    }

    /// A duration above zero in whole nanoseconds (the time of section 4.3).
    pub(crate) fn duration(&mut self, value: &TreeValue) -> Option<Nanos> {
        let text = self.findings.text(value)?;
        let result = self.duration_text(text);
        self.findings.kept(value.range, result)
    }

    fn duration_text(&self, text: &str) -> Result<Nanos, Fail> {
        let quantity = quantity_text(text, self.units, self.ambiguous)?;
        if quantity.unit.dimension != Dimension::Duration {
            return Err(Fail::new(
                CatalogKind::DimensionMismatch,
                wording!("Invalid duration: {text}", "시간이 아니다: `{text}`"),
            ));
        }
        let nanos = match quantity.to_nanos() {
            Ok(Nanos(0)) => {
                return Err(Fail::new(
                    CatalogKind::ValueType,
                    wording!(
                        "Duration must be positive: {text}",
                        "0인 시간이다: `{text}`. 이 자리는 0보다 큰 시간을 받는다"
                    ),
                ));
            }
            Ok(nanos) => nanos,
            Err(_) => {
                return Err(Fail::new(
                    CatalogKind::ValueType,
                    wording!(
                        "Expected a nonnegative duration in whole nanoseconds: {text}",
                        "ns의 정수배인 0 이상의 시간이 아니다: `{text}`"
                    ),
                ));
            }
        };
        self.foreign(&quantity.unit)?;
        Ok(nanos)
    }

    /// A quantity, held against the file's own declarations.
    pub(crate) fn quantity_here(&self, text: &str) -> Result<Quantity, Fail> {
        let quantity = quantity_text(text, self.units, self.ambiguous)?;
        self.foreign(&quantity.unit)?;
        Ok(quantity)
    }

    /// `unit-foreign` for a unit of the table that is neither a product unit nor declared by
    /// this file or another type file of its pack (`hbs_catalog.md` 16.7, judgment D-24). Not
    /// looked at when the file's `unit` table is broken.
    pub(crate) fn foreign(&self, unit: &Unit) -> Result<(), Fail> {
        let Some(pack_units) = self.pack_units else {
            return Ok(());
        };
        if self.product.lookup(&unit.symbol).is_none()
            && self.declared.units.lookup(&unit.symbol) == Lookup::Undeclared
            && !pack_units.contains(&unit.symbol)
        {
            return Err(Fail::new(
                CatalogKind::UnitForeign,
                wording!(
                    "Unit {} is outside the product units and the units declared by this pack.",
                    "`{}` 단위는 제품 단위도 이 팩의 타입 파일이 선언한 단위도 아니다",
                    unit.symbol
                ),
            ));
        }
        Ok(())
    }

    /// A unit symbol of the table (`unit` of a reading or a field).
    pub(crate) fn unit(&mut self, value: &TreeValue) -> Option<Unit> {
        let symbol = self.findings.text(value)?;
        let result = match self.units.lookup(symbol) {
            None => Err(unit_unknown(symbol, self.ambiguous)),
            Some(unit) => self.foreign(unit).map(|()| unit.clone()),
        };
        self.findings.kept(value.range, result)
    }

    /// A literal without a declared type (section 16.6): a TOML boolean or integer, a name as
    /// a word, a value of the `.hbt` form (`0x…`, `0b…`, `"…"`, `hex"…"`), or a quantity.
    pub(crate) fn literal(&mut self, value: &TreeValue) -> Option<Value> {
        let result = match &value.kind {
            TreeKind::Bool(flag) => Ok(Value::Bool(*flag)),
            TreeKind::Integer(number) => Ok(Value::Int(*number)),
            TreeKind::Text(text) => self.literal_text(text),
            other => Err(literal_kind(other)),
        };
        self.findings.kept(value.range, result)
    }

    fn literal_text(&self, text: &str) -> Result<Value, Fail> {
        if let Some(word) = Name::new(text) {
            return Ok(Value::Word(word));
        }
        if has_value_form(text) {
            return match hbt_value(text) {
                Some(ValueExpr::Integer { value, .. }) => Ok(Value::Int(value)),
                Some(ValueExpr::Text(text)) => Ok(Value::Text(text)),
                Some(ValueExpr::Bytes(bytes)) => Ok(Value::Bytes(bytes)),
                _ => Err(Fail::new(
                    CatalogKind::ValueType,
                    wording!("Invalid value syntax: {text}", "값의 꼴이 아니다: `{text}`"),
                )),
            };
        }
        self.quantity_here(text).map(Value::Quantity)
    }

    /// A literal read with a declared type (section 16.6, rule 5): `default` and the ends of
    /// `range`, with the unit of a quantity held against the file's own declarations.
    pub(crate) fn typed_literal(
        &self,
        value: &TreeValue,
        value_type: &ValueType,
    ) -> Result<Value, Fail> {
        typed_literal(&value.kind, value_type, self.units, &|unit| {
            self.foreign(unit)
        })
    }

    /// `range = "<low> .. <high>"`: both ends read with the parameter's type, which must have
    /// an order (a quantity, an integer, an address), the low end not above the high end.
    pub(crate) fn range(
        &mut self,
        value: &TreeValue,
        value_type: &ValueType,
    ) -> Option<(Value, Value)> {
        let text = self.findings.text(value)?;
        let result = range_text(text, value_type, self.units, &|unit| self.foreign(unit));
        self.findings.kept(value.range, result)
    }

    /// A twin expression (section 16.6), the first form that fits: `<e> & <e>`, `<table>[<e>]`,
    /// `{name}`, a name of a state variable or input, a literal. A TOML boolean or integer is
    /// a literal.
    pub(crate) fn expression(
        &mut self,
        value: &TreeValue,
        params: Params<'_, '_>,
    ) -> Option<TwinExpr> {
        let result = match &value.kind {
            TreeKind::Bool(flag) => Ok(TwinExpr::Literal(Value::Bool(*flag))),
            TreeKind::Integer(number) => Ok(TwinExpr::Literal(Value::Int(*number))),
            TreeKind::Text(text) => self.expression_text(text, params),
            other => Err(literal_kind(other)),
        };
        self.findings.kept(value.range, result)
    }

    /// The expression of a field of a reading (`value`, `fields` of a twin reading, a field of
    /// an `emit`): a text that is a word of the field's declared enumeration is that word,
    /// before a variable of the same name (section 16.6, rule 5: a place with a declared type
    /// reads with that type; `hbs_catalog.md` 24).
    pub(crate) fn field_expression(
        &mut self,
        value: &TreeValue,
        params: Params<'_, '_>,
        reading: &str,
        field: &str,
    ) -> Option<TwinExpr> {
        if let TreeKind::Text(text) = &value.kind
            && self.declared.is_field_word(reading, field, text)
            && let Some(word) = Name::new(text)
        {
            return Some(TwinExpr::Literal(Value::Word(word)));
        }
        self.expression(value, params)
    }

    fn expression_text(&self, text: &str, params: Params<'_, '_>) -> Result<TwinExpr, Fail> {
        let Some((value, mask)) = text.split_once(" & ") else {
            return self.lookup_expression(text, params);
        };
        match (
            self.lookup_expression(value, params),
            self.lookup_expression(mask, params),
        ) {
            (Ok(value), Ok(mask)) => Ok(TwinExpr::Masked {
                value: Box::new(value),
                mask: Box::new(mask),
            }),
            (value, mask) => Err(Fail::first([value.err(), mask.err()].into_iter().flatten())
                .unwrap_or_else(|| value_form(text))),
        }
    }

    /// `<table>[<key>]`, whose key is one of the forms after it; else one of those forms.
    fn lookup_expression(&self, text: &str, params: Params<'_, '_>) -> Result<TwinExpr, Fail> {
        let lookup = text
            .strip_suffix(']')
            .and_then(|inner| inner.split_once('['))
            .filter(|(table, _)| !table.is_empty());
        let Some((table, key)) = lookup else {
            return self.atom(text, params);
        };
        let table = match Name::new(table) {
            None => Err(not_a_name(table)),
            Some(name) if self.declared.tables.lookup(table) == Lookup::Undeclared => {
                Err(Fail::new(
                    CatalogKind::TwinNameUnknown,
                    wording!(
                        "{} does not name a twin table.",
                        "쌍둥이의 표가 아니다: `{}`",
                        name.as_str()
                    ),
                ))
            }
            Some(name) => Ok(name),
        };
        match (table, self.atom(key, params)) {
            (Ok(table), Ok(key)) => Ok(TwinExpr::Lookup {
                table,
                key: Box::new(key),
            }),
            (table, key) => Err(Fail::first([table.err(), key.err()].into_iter().flatten())
                .unwrap_or_else(|| value_form(text))),
        }
    }

    /// `{name}`, a name of a state variable or input, or a literal.
    fn atom(&self, text: &str, params: Params<'_, '_>) -> Result<TwinExpr, Fail> {
        if let Some(inside) = text
            .strip_prefix('{')
            .and_then(|rest| rest.strip_suffix('}'))
        {
            let param = Name::new(inside).ok_or_else(|| not_a_name(inside))?;
            let unknown = match params {
                Params::Of(written) => written.lookup(inside) == Lookup::Undeclared,
                Params::None => true,
            };
            if unknown {
                return Err(Fail::new(
                    CatalogKind::TwinNameUnknown,
                    wording!(
                        "{{{inside}}} is not a parameter of this entry.",
                        "이 항목의 인자가 아니다: `{{{inside}}}`"
                    ),
                ));
            }
            return Ok(TwinExpr::Param(param));
        }
        if let Some(name) = Name::new(text)
            && self.declared.var(text) == Lookup::Declared
        {
            return Ok(TwinExpr::Var(name));
        }
        self.literal_text(text).map(TwinExpr::Literal)
    }

    /// A condition of the type file, read by the condition grammar. Its left operand is a
    /// bare name, which `place` holds against what that place may name; its test compares
    /// with, or ranges over, numbers, quantities, words, integers, texts and bytes, and in a
    /// twin condition also `$<name>` of a state variable or input. Every finding covers the
    /// whole string value, one at most.
    pub(crate) fn condition(&mut self, value: &TreeValue, place: Place) -> Option<Condition> {
        let text = self.findings.text(value)?;
        let result = self.condition_text(text, place);
        self.findings.kept(value.range, result)
    }

    fn condition_text(&self, text: &str, place: Place) -> Result<Condition, Fail> {
        let condition = parse_condition(text).map_err(|found| {
            Fail::new(
                CatalogKind::ConditionInvalid,
                wording!(
                    |lang| "Invalid condition {text} ({})",
                    "조건 문법에 맞지 않는다: `{text}` ({})",
                    found.message_in(lang)
                ),
            )
        })?;
        let Operand::Bare(left) = &condition.left else {
            return Err(Fail::new(
                CatalogKind::OperandNotAllowed,
                wording!(
                    "Conditions in type files require bare names: {text}",
                    "타입 파일의 조건은 맨 이름만 읽는다: `{text}`"
                ),
            ));
        };
        let values: Vec<&ValueExpr> = match &condition.test {
            ConditionTest::Compare { value, .. } => vec![&value.value],
            ConditionTest::InRange { low, high } => vec![&low.value, &high.value],
            _ => return Err(not_a_type_condition(text)),
        };
        let mut referred = Vec::new();
        for value in values {
            match value {
                ValueExpr::Number(_)
                | ValueExpr::Quantity { .. }
                | ValueExpr::Word(_)
                | ValueExpr::Integer { .. }
                | ValueExpr::Text(_)
                | ValueExpr::Bytes(_) => {}
                ValueExpr::Reference(Reference::Name { name, field: None })
                    if place == Place::Twin =>
                {
                    referred.push(name.as_str());
                }
                _ => return Err(not_a_type_condition(text)),
            }
        }
        let left = left.value.as_str();
        match place {
            Place::Confirm => {
                if self.declared.single_level(left) == Lookup::Undeclared {
                    return Err(Fail::new(
                        CatalogKind::MemberUnknown,
                        wording!(
                            "{left} is not a single-value level reading of this type.",
                            "이 타입의 값 하나짜리 레벨 읽기가 아니다: `{left}`"
                        ),
                    ));
                }
            }
            Place::Twin => {
                for name in std::iter::once(left).chain(referred) {
                    if self.declared.var(name) == Lookup::Undeclared {
                        return Err(Fail::new(
                            CatalogKind::TwinNameUnknown,
                            wording!(
                                "{name} is not a twin state variable or input.",
                                "쌍둥이의 상태 변수나 입력이 아니다: `{name}`"
                            ),
                        ));
                    }
                }
            }
        }
        Ok(condition)
    }
}

/// What a quantity's unit is held against besides the unit table: in a type file the rule of
/// its own units ([`Decoder::foreign`]), in the public grammar nothing.
type UnitRule<'r> = &'r dyn Fn(&Unit) -> Result<(), Fail>;

/// The type word `text` of a parameter (sections 4.3 and 16.4), with the unit table of the
/// registry: one of the ten words of 4.3, one of the words of 16.4, an enumeration
/// `(a|b|…)` or the name of a dimension `units` knows (`UnitTable::dimension_named`). The
/// decoder reads `type` of a parameter, a field and a twin table with it (section 27).
///
/// The word is read as at a parameter, which takes every type word; the narrower place of a
/// reading's, a field's or an output's `type` is the decoder's own.
///
/// The kinds of `Err`: `value-type` for a text that is no type word and for an empty
/// enumeration; `name-invalid` for a word of an enumeration that is no name;
/// `member-duplicate` for a word of an enumeration written twice.
pub fn read_type_word(text: &str, units: &UnitTable) -> Result<ValueType, CatalogKind> {
    type_word_text(text, TypePlace::Any, units).map_err(|fail| fail.kind)
}

/// A value read with a declared type (section 16.6, rule 5), as the decoder reads `default`
/// and the ends of `range` of a parameter (section 27): a TOML boolean is a `bool`, a TOML
/// integer an `int` or an `address`, a string the value of the type's form (`"true"`, `0xFF`,
/// `12 V` of the type's dimension, `"…"` for a text, `hex"…"` for bytes, `'…'` for a path or
/// an image, a word of the enumeration). The unit of a quantity is a unit of `units`; the rule
/// of a type file's own units (`unit-foreign`, 16.7) is not held here.
///
/// The kinds of `Err`: `unit-missing`, `unit-unknown` and `value-type` of the quantity's form
/// (4.3, "시간"), and `value-type` for a value whose form or dimension the type does not take.
pub fn read_typed_value(
    value: &TreeKind,
    value_type: &ValueType,
    units: &UnitTable,
) -> Result<Value, CatalogKind> {
    typed_literal(value, value_type, units, &|_| Ok(())).map_err(|fail| fail.kind)
}

/// A driver setting or target value. A `text` is the TOML string's contents, without
/// a second layer of `.hbt` quotes (S3-C decisions 23 item 3). Other types use the same
/// grammar as [`read_typed_value`]. Type-file defaults retain their own grammar.
pub fn read_setting_value(
    value: &TreeKind,
    value_type: &ValueType,
    units: &UnitTable,
) -> Result<Value, CatalogKind> {
    if let (TreeKind::Text(text), ValueType::Text) = (value, value_type) {
        return Ok(Value::Text(text.clone()));
    }
    read_typed_value(value, value_type, units)
}

/// A range `"<low> .. <high>"` read with a declared type (16.5, 16.6), as the decoder reads
/// `range` of a parameter (section 27): the type has an order (a quantity, an integer, an
/// address), both ends are values of it ([`read_typed_value`] of the end as a string), and
/// the low end is not above the high end. Both ends are in the range.
///
/// The kinds of `Err`: `value-type` for a type without an order and for two ends that do not
/// compare, `range-invalid` for a text of another form, `range-order` for a low end above the
/// high end, and the kind of the first failing end ([`read_typed_value`]).
pub fn read_typed_range(
    text: &str,
    value_type: &ValueType,
    units: &UnitTable,
) -> Result<(Value, Value), CatalogKind> {
    range_text(text, value_type, units, &|_| Ok(())).map_err(|fail| fail.kind)
}

/// A type word at `place` with `units`.
pub(crate) fn type_word_text(
    text: &str,
    place: TypePlace,
    units: &UnitTable,
) -> Result<ValueType, Fail> {
    let other_only = || {
        Fail::new(
            CatalogKind::ValueType,
            wording!(
                "Invalid type {text}. Use unit for a quantity and values for an enumeration.",
                "이 자리의 `type`은 양과 열거가 아닌 타입이다(양은 `unit`, 열거는 `values`로 쓴다): `{text}`"
            ),
        )
    };
    let fixed = match text {
        "int" => Some(ValueType::Int),
        "bool" => Some(ValueType::Bool),
        "text" => Some(ValueType::Text),
        "bytes" => Some(ValueType::Bytes),
        "address" => Some(ValueType::Address),
        "path" => Some(ValueType::Path),
        "image" => Some(ValueType::Image),
        "unit" => Some(ValueType::Unit),
        _ => None,
    };
    if let Some(value_type) = fixed {
        return Ok(value_type);
    }
    if let Some(inner) = text
        .strip_prefix('(')
        .and_then(|rest| rest.strip_suffix(')'))
    {
        if place == TypePlace::Other {
            return Err(other_only());
        }
        return enumeration(inner).map(ValueType::Enum);
    }
    if let Some(dimension) = units.dimension_named(text) {
        if place == TypePlace::Other {
            return Err(other_only());
        }
        return Ok(ValueType::Quantity(dimension));
    }
    Err(Fail::new(
        CatalogKind::ValueType,
        wording!("Unknown type name: {text}", "타입 낱말이 아니다: `{text}`"),
    ))
}

/// A quantity of the unit table, with the findings of its three failures. The unit is not
/// held against a file's own declarations here.
/// `unit-unknown` for a symbol the table does not have: in the words of an ambiguous symbol
/// when it is declared more than once (judgment D-24, `UnitProblem::SymbolTaken`), so the place
/// that writes it says so. The declarations need not differ: two of one meaning, or two in one
/// pack, are left out alike (`hbs_schema.md` 4.6), so the words say "more than once", not "with
/// different meanings".
pub(crate) fn unit_unknown(symbol: &str, ambiguous: &[RegistryProblem]) -> Fail {
    match crate::registry::ambiguous_in(ambiguous, symbol) {
        Some(packs) => {
            let packs: Vec<&str> = packs.iter().map(|pack| pack.as_str()).collect();
            let packs = packs.join(", ");
            Fail::new(
                CatalogKind::UnitUnknown,
                wording!(
                    "Unit {symbol} is ambiguous: it is declared more than once (packs {packs}), so no declaration of it was taken",
                    "`{symbol}` 단위는 모호하다: 팩 {packs}에서 두 번 이상 선언되어 어느 선언도 받지 않았다"
                ),
            )
        }
        None => Fail::new(
            CatalogKind::UnitUnknown,
            wording!(
                "Unknown unit: {symbol}",
                "단위 표에 없는 철자다: `{symbol}`"
            ),
        ),
    }
}

fn quantity_text(
    text: &str,
    units: &UnitTable,
    ambiguous: &[RegistryProblem],
) -> Result<Quantity, Fail> {
    match Quantity::parse(text, units) {
        Ok(quantity) => Ok(quantity),
        Err(QuantityParseError::UnitMissing) => Err(Fail::new(
            CatalogKind::UnitMissing,
            wording!(
                "Quantity lacks a unit: {text}",
                "단위가 없는 양이다: `{text}`"
            ),
        )),
        Err(QuantityParseError::UnitUnknown { symbol }) => Err(unit_unknown(&symbol, ambiguous)),
        Err(QuantityParseError::Number(_) | QuantityParseError::Trailing { .. }) => Err(Fail::new(
            CatalogKind::ValueType,
            wording!("Invalid quantity: {text}", "양이 아니다: `{text}`"),
        )),
    }
}

/// A literal read with a declared type (section 16.6, rule 5), its quantity's unit held
/// against `rule`.
fn typed_literal(
    value: &TreeKind,
    value_type: &ValueType,
    units: &UnitTable,
    rule: UnitRule<'_>,
) -> Result<Value, Fail> {
    let mismatch = || {
        Fail::new(
            CatalogKind::ValueType,
            wording!(
                |lang| "Value does not match the declared type: {}",
                "선언된 타입의 값이 아니다: {}",
                written(value, lang)
            ),
        )
    };
    match value {
        TreeKind::Bool(flag) if *value_type == ValueType::Bool => Ok(Value::Bool(*flag)),
        TreeKind::Integer(number) => match value_type {
            ValueType::Int => Ok(Value::Int(*number)),
            ValueType::Address => address(*number).ok_or_else(mismatch),
            _ => Err(mismatch()),
        },
        TreeKind::Text(text) => match typed_text(text, value_type, units, rule) {
            Some(result) => result,
            None => Err(mismatch()),
        },
        _ => Err(mismatch()),
    }
}

/// A string read with a declared type. `None` when its form does not fit the type; a
/// quantity's own failure is the inner error.
fn typed_text(
    text: &str,
    value_type: &ValueType,
    units: &UnitTable,
    rule: UnitRule<'_>,
) -> Option<Result<Value, Fail>> {
    let value = match value_type {
        ValueType::Quantity(dimension) => {
            let quantity = match quantity_text(text, units, &[]) {
                Ok(quantity) => quantity,
                Err(fail) => return Some(Err(fail)),
            };
            if quantity.unit.dimension != *dimension {
                return None;
            }
            if let Err(fail) = rule(&quantity.unit) {
                return Some(Err(fail));
            }
            Value::Quantity(quantity)
        }
        ValueType::Bool => match text {
            "true" => Value::Bool(true),
            "false" => Value::Bool(false),
            _ => return None,
        },
        ValueType::Int => Value::Int(integer(text)?),
        ValueType::Address => address(integer(text)?)?,
        ValueType::Text => match hbt_value(text)? {
            ValueExpr::Text(text) => Value::Text(text),
            _ => return None,
        },
        ValueType::Bytes => match hbt_value(text)? {
            ValueExpr::Bytes(bytes) => Value::Bytes(bytes),
            _ => return None,
        },
        ValueType::Path | ValueType::Image => match hbt_value(text)? {
            ValueExpr::Raw(path) => Value::Path(path),
            _ => return None,
        },
        ValueType::Enum(words) => {
            let word = Name::new(text)?;
            if !words.contains(&word) {
                return None;
            }
            Value::Word(word)
        }
        _ => return None,
    };
    Some(Ok(value))
}

/// A range read with a declared type, the units of its ends held against `rule`.
fn range_text(
    text: &str,
    value_type: &ValueType,
    units: &UnitTable,
    rule: UnitRule<'_>,
) -> Result<(Value, Value), Fail> {
    let ordered = matches!(
        value_type,
        ValueType::Quantity(_) | ValueType::Int | ValueType::Address
    );
    if !ordered {
        return Err(Fail::new(
            CatalogKind::ValueType,
            wording!(
                "Unordered parameter types cannot have ranges.",
                "순서가 없는 타입의 인자에는 범위를 쓸 수 없다"
            ),
        ));
    }
    let invalid = || {
        Fail::new(
            CatalogKind::RangeInvalid,
            wording!(
                "Invalid range {text}. Expected \"<low> .. <high>\".",
                "범위 `\"<아래> .. <위>\"`가 아니다: `{text}`"
            ),
        )
    };
    let mut ends = text.split(" .. ");
    let (Some(low), Some(high), None) = (ends.next(), ends.next(), ends.next()) else {
        return Err(invalid());
    };
    let (low, high) = (low.trim_matches(' '), high.trim_matches(' '));
    if low.is_empty() || high.is_empty() {
        return Err(invalid());
    }
    let end = |end: &str| typed_literal(&TreeKind::Text(end.to_owned()), value_type, units, rule);
    let (low, high) = match (end(low), end(high)) {
        (Ok(low), Ok(high)) => (low, high),
        (low, high) => {
            return Err(
                Fail::first([low.err(), high.err()].into_iter().flatten()).unwrap_or_else(invalid)
            );
        }
    };
    match order(&low, &high) {
        Some(Ordering::Greater) => Err(Fail::new(
            CatalogKind::RangeOrder,
            wording!(
                "Lower endpoint exceeds upper endpoint: {text}",
                "범위의 아래 끝이 위 끝보다 크다: `{text}`"
            ),
        )),
        Some(_) => Ok((low, high)),
        None => Err(Fail::new(
            CatalogKind::ValueType,
            wording!(
                "Range endpoints cannot be compared: {text}",
                "범위의 두 끝을 견줄 수 없다: `{text}`"
            ),
        )),
    }
}

/// The words of `(a|b|…)`: names, one or more, none twice.
fn enumeration(inner: &str) -> Result<Vec<Name>, Fail> {
    if inner.is_empty() {
        return Err(Fail::new(
            CatalogKind::ValueType,
            wording!(
                "An enumeration requires at least one word.",
                "열거에 낱말이 없다. 열거는 낱말을 하나 이상 받는다"
            ),
        ));
    }
    let mut words: Vec<Name> = Vec::new();
    let mut twice = None;
    for piece in inner.split('|') {
        let word = Name::new(piece).ok_or_else(|| not_a_name(piece))?;
        if words.contains(&word) && twice.is_none() {
            twice = Some(word.as_str().to_owned());
        }
        words.push(word);
    }
    match twice {
        Some(word) => Err(Fail::new(
            CatalogKind::MemberDuplicate,
            wording!(
                "Duplicate enumeration word: {word}",
                "열거 낱말이 두 번 나온다: `{word}`"
            ),
        )),
        None => Ok(words),
    }
}

fn not_a_name(text: &str) -> Fail {
    Fail::new(
        CatalogKind::NameInvalid,
        wording!(
            "Invalid name {text}. Expected [A-Za-z_][A-Za-z0-9_]*.",
            "이름이 아니다: `{text}`. 이름은 [A-Za-z_][A-Za-z0-9_]*이다"
        ),
    )
}

fn value_form(text: &str) -> Fail {
    Fail::new(
        CatalogKind::ValueType,
        wording!("Invalid value syntax: {text}", "값의 꼴이 아니다: `{text}`"),
    )
}

fn literal_kind(kind: &TreeKind) -> Fail {
    Fail::new(
        CatalogKind::ValueType,
        wording!(
            |lang| "Expected a string, Boolean or integer, found {}.",
            "이 자리는 문자열, 참거짓, 정수를 받는다. 쓴 값: {}",
            written(kind, lang)
        ),
    )
}

fn not_a_type_condition(text: &str) -> Fail {
    Fail::new(
        CatalogKind::ValueType,
        wording!(
            "Type-file conditions require a bare name and a comparable literal or range: {text}",
            "타입 파일의 조건은 맨 이름을 수, 양, 낱말, 정수, 글, 바이트와 견주거나 그 범위로 본다: `{text}`"
        ),
    )
}

/// Whether a string has the start of a `.hbt` value of rule 3 of section 16.6: a prefixed
/// integer, a text in double quotes, bytes.
fn has_value_form(text: &str) -> bool {
    let prefixed = |prefix: &str, digit: fn(&u8) -> bool| {
        text.strip_prefix(prefix)
            .and_then(|rest| rest.as_bytes().first())
            .is_some_and(digit)
    };
    prefixed("0x", u8::is_ascii_hexdigit)
        || prefixed("0b", |byte| matches!(byte, b'0' | b'1'))
        || text.starts_with('"')
        || text.starts_with("hex\"")
}

/// The value a text is in the `.hbt` value grammar (`hbs_script.md` 17.4 to 17.7), when the
/// whole text is one value. The grammar of the script crate reads it: the text stands as the
/// value of a comparison, and it must be the whole value.
pub fn hbt_value(text: &str) -> Option<ValueExpr> {
    const LEFT: &str = "v == ";
    let condition = parse_condition(&format!("{LEFT}{text}")).ok()?;
    let ConditionTest::Compare { value, .. } = condition.test else {
        return None;
    };
    let whole = ByteRange {
        start: LEFT.len(),
        end: LEFT.len() + text.len(),
    };
    (value.range == whole).then_some(value.value)
}

/// A whole number of the `.hbt` grammar: a prefixed integer, or a decimal without a fraction.
fn integer(text: &str) -> Option<i128> {
    if has_value_form(text) {
        return match hbt_value(text)? {
            ValueExpr::Integer { value, .. } => Some(value),
            _ => None,
        };
    }
    let decimal = Decimal::parse(text).ok()?;
    (decimal.scale() == 0).then_some(decimal.mantissa())
}

/// An integer that is an address: zero to `u64::MAX`.
fn address(number: i128) -> Option<Value> {
    u64::try_from(number).ok().map(Value::Address)
}

/// The order of two values of one ordered type. `None` when they do not compare.
fn order(low: &Value, high: &Value) -> Option<Ordering> {
    match (low, high) {
        (Value::Quantity(low), Value::Quantity(high)) => low.compare(high).ok(),
        (Value::Int(low), Value::Int(high)) => Some(low.cmp(high)),
        (Value::Address(low), Value::Address(high)) => Some(low.cmp(high)),
        _ => None,
    }
}
