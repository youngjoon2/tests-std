//! Host projections of already checked declarations. These are schemas, not actual device
//! settings or addresses. The runner chooses and records its own in-memory test inputs.
use crate::ReadingDeclaration;
use crate::conformance::Said;
use hbs_schema::{
    Digest, Name, TypeId, UnitTable, Value, ValueType,
    language::{Language, Phrase},
};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub name: Name,
    pub value_type: ValueType,
    pub required: bool,
    pub default: Option<Value>,
    pub range: Option<(Value, Value)>,
    /// A host-selected, type-checked test stimulus, never an equipment reading/default.
    pub test_value: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verb {
    pub name: Name,
    pub group: Option<Name>,
    pub params: Vec<Parameter>,
    pub output: ReadingDeclaration,
    pub confirmed_by: Option<Name>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub name: Name,
    pub group: Option<Name>,
    pub params: Vec<Parameter>,
    pub output: ReadingDeclaration,
    pub event: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stream {
    pub name: Name,
    pub group: Option<Name>,
    pub params: Vec<Parameter>,
    pub records: Name,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafePosition {
    /// None is a fixed safe declaration; Some is the written role-side name.
    pub position: Option<Name>,
    /// None is an explicitly declared position that sends nothing.
    pub verb: Option<Name>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeCase {
    pub id: TypeId,
    pub per_channel: bool,
    /// The selected driver's explicit groups for this type, not all possible groups.
    pub groups: Vec<Name>,
    pub verbs: Vec<Verb>,
    pub readings: Vec<Reading>,
    pub streams: Vec<Stream>,
    pub safe: Vec<SafePosition>,
    /// One profile role for each declared channel, in channel order (one for no channels).
    pub twin_roles: Vec<Name>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TwinInputKind {
    Type,
    Units,
    Dut,
    Sim,
}

impl TwinInputKind {
    pub(super) const fn text(self) -> &'static str {
        match self {
            Self::Type => "type",
            Self::Units => "units",
            Self::Dut => "dut",
            Self::Sim => "sim",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinInput {
    pub kind: TwinInputKind,
    pub digest: Digest,
    pub path: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinSource {
    pub executable: PathBuf,
    pub inputs: Vec<TwinInput>,
    pub registry_digest: Digest,
}

#[derive(Clone, Debug)]
pub struct Declarations {
    pub types: Vec<TypeCase>,
    pub settings: Vec<Parameter>,
    pub target: Vec<Parameter>,
    pub units: UnitTable,
    pub twin: TwinSource,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub name: Name,
    pub value: Value,
    pub source: &'static str,
}

// The sources of a selected input (contract 34c 7): [`Selection::source`] is the product's
// English spelling, and a note shows it in each language ([`source_words`]).
const DEFAULT: Phrase = Phrase::new("declared default", "선언한 기본값");
const RANGE: Phrase = Phrase::new(
    "declared inclusive range lower end",
    "선언한 포함 범위의 아래 끝",
);
const ENUM: Phrase = Phrase::new("first declared enum word", "선언한 열거의 첫 낱말");
const BOOL: Phrase = Phrase::new(
    "first value of the declared boolean domain",
    "선언한 bool 도메인의 첫 값",
);
const STIMULUS: Phrase = Phrase::new(
    "explicit host conformance stimulus",
    "호스트가 명시한 적합성 자극",
);
/// The source of an argument a vector writes itself.
pub(super) const LITERAL: Phrase = Phrase::new("vector literal", "벡터에 쓴 값");
/// The source of an open input or argument the pack's RSP virtual target gives (`[given]`,
/// `conformance.md`, "RSP virtual target").
pub(super) const GIVEN: Phrase = Phrase::new("pack conformance input", "팩이 선언한 적합성 입력");
const SOURCES: [Phrase; 7] = [DEFAULT, RANGE, ENUM, BOOL, STIMULUS, LITERAL, GIVEN];

/// The words of a selection source in `lang`. A spelling that is not one of the sources above is
/// shown as it is.
pub(super) fn source_words(source: &'static str, lang: Language) -> &'static str {
    SOURCES
        .iter()
        .find(|phrase| phrase.english == source)
        .map_or(source, |phrase| lang.text(*phrase))
}

/// A test input is selected from declarations; missing device readings never use this path.
pub fn select_parameters(params: &[Parameter], units: &UnitTable) -> Result<Vec<Selection>, Said> {
    let mut chosen = Vec::new();
    for (index, param) in params.iter().enumerate() {
        if params[..index]
            .iter()
            .any(|earlier| earlier.name == param.name)
        {
            return Err(human!(
                "duplicate parameter {}",
                "매개변수 {}가 겹쳤다",
                param.name.as_str()
            ));
        }
        let (value, source) = if let Some(value) = &param.default {
            (value.clone(), DEFAULT.english)
        } else if let Some((lower, _)) = &param.range {
            (lower.clone(), RANGE.english)
        } else if let ValueType::Enum(words) = &param.value_type {
            (
                Value::Word(
                    words
                        .first()
                        .ok_or_else(|| {
                            human!("empty declared enumeration", "선언한 열거가 비었다")
                        })?
                        .clone(),
                ),
                ENUM.english,
            )
        } else if param.value_type == ValueType::Bool {
            (Value::Bool(false), BOOL.english)
        } else if !param.required {
            continue;
        } else if let Some(value) = &param.test_value {
            (value.clone(), STIMULUS.english)
        } else {
            return Err(human!(
                "no declared test value for {}",
                "{}에 선언한 시험 값이 없다",
                param.name.as_str()
            ));
        };
        // This also rejects a host projection whose selected value contradicts its type. The
        // fault is said by its words, not its `Debug` form (FU3-ENG E4).
        let selected = |why: &dyn Fn(Language) -> String| {
            human!(
                |lang| "selected {}: {}",
                "{}에 고른 값: {}",
                param.name.as_str(),
                why(lang)
            )
        };
        let wire = hbs_wire::device::value_to_wire(&value)
            .map_err(|error| selected(&|lang| error.message_in(lang)))?;
        hbs_wire::device::arg_from_wire(&wire, &param.value_type, units)
            .map_err(|error| selected(&|lang| crate::words::value_fault_in(&error, lang)))?;
        chosen.push(Selection {
            name: param.name.clone(),
            value,
            source,
        });
    }
    Ok(chosen)
}
