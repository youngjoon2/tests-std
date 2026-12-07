//! The fixed names of the findings the type decoder reports, with their layers and their
//! order on one range (contracts 17 and 24).

use hbs_schema::Layer;

/// A kind of finding of the type decoder. [`CatalogKind::as_str`] is the fixed name that a
/// [`Diagnostic`](hbs_schema::Diagnostic) of this crate carries in its `kind`. The layer and
/// the range of each kind are in the description document; the order of the variants is the
/// order of findings on one range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogKind {
    /// A key that no table of the type file takes.
    KeyUnknown,
    /// A required key is absent.
    KeyMissing,
    /// Two keys that exclude each other stand in one table.
    KeyConflict,
    /// A value of the wrong TOML kind, or a string that does not have the form its key takes.
    ValueType,
    /// `schema` is not a format version this build knows.
    SchemaUnknown,
    /// A quantity of another dimension than its key takes.
    DimensionMismatch,
    /// A condition whose left operand is a kind this place does not take.
    OperandNotAllowed,
    /// A key or a string that must be a name is not one.
    NameInvalid,
    /// `type` is not `<name>@<major>`.
    TypeIdInvalid,
    /// A string that must be a condition is not one of the grammar.
    ConditionInvalid,
    /// An effect class spelling the product does not have.
    EffectUnknown,
    /// An origin spelling the product does not have.
    OriginUnknown,
    /// A quantity written without a unit.
    UnitMissing,
    /// A unit symbol the unit table does not have.
    UnitUnknown,
    /// A name declared twice where names must be unique.
    MemberDuplicate,
    /// A safe state, `confirmed_by`, `from` or `records` names a verb or a reading the type
    /// does not have, or one of another kind than the place takes.
    MemberUnknown,
    /// A limit kind that `limit_kinds` does not declare.
    LimitKindUndeclared,
    /// A `requires_fresh` entry that names no level reading of the type.
    FreshUnknown,
    /// A twin entry names a verb, reading, field, parameter, state variable or input that
    /// is not declared.
    TwinNameUnknown,
    // The kinds contract 24 adds (`hbs_catalog.md` 16.11).
    /// `default_field` or a parameter's `filter` names no field of the reading.
    FieldUnknown,
    /// `timed_by` names no parameter of the verb.
    ParamUnknown,
    /// `safe.default` names no safe position of the type.
    SafeWordUnknown,
    /// A `not_known` word that the `values` of its field do not hold.
    WordUnknown,
    /// `extract` is not a word of the engine's list of extractors.
    ExtractUnknown,
    /// A unit symbol of the table that is neither a product unit nor declared by this file.
    UnitForeign,
    /// Two primary parameters in one member, or a primary parameter whose value type another
    /// parameter of the member has.
    PrimaryConflict,
    /// `range` is not `<low> .. <high>` of the parameter's type.
    RangeInvalid,
    /// A `range` whose low end is above its high end.
    RangeOrder,
    /// A state pair with one verb, without the verb of a safe position, or in a type whose
    /// safe state cannot end it.
    PairIncomplete,
    /// An effect by safe side in a type that declares `safe = "none"`.
    EffectSideUnknown,
    /// A type with a twin lacks a twin entry for a safe verb, a safe-confirm reading, or a
    /// reading a verb names in `requires_fresh` or `confirmed_by`.
    TwinIncomplete,
    // The kind stage 3's safety gate adds (`hbs_catalog.md` 26).
    /// A safe state sends a verb that is not `de_energize` toward safe, or that declares a
    /// parameter (the rule of safe verbs, `crate::safe_verb_faults`).
    SafeVerbInvalid,
    // The kinds contract change P2-C adds (ADR 0059, `hbs_catalog.md`, "넓힌 코드 명령"): a
    // code command declaration's, of the binding layer.
    /// A `like:<parameter>` parameter, or a `like` or `like_unit` output, that follows no
    /// parameter of the command of the kind it needs (a quantity; a `unit` for `like_unit`), or
    /// follows itself.
    LikeUnknown,
    /// A code command with computed outputs and outputs of another origin.
    ComputedMixed,
    /// A code command with computed outputs that declares a role or an effect.
    ComputedReachesDevice,
    // The kinds contract change P3-C1 adds (ADR 0061, `hbs_catalog.md`, "P3-C1"), of the binding
    // layer.
    /// A session that breaks the rule of its stopping verb: a device-resident session without
    /// `stopped_by`, a `stopped_by` of an adapter-resident session, or a stopping verb of another
    /// group, not `de_energize` for every role, or with a parameter.
    SessionStopUnfit,
    /// An aggregate reading that is not a level, whose `of` is not an event reading of the type
    /// that is not derived, whose `over` is not a duration parameter, or whose `filter` holds a
    /// parameter against an event field of another type.
    AggregateInvalid,
}

impl CatalogKind {
    /// The fixed name of the kind.
    pub fn as_str(&self) -> &'static str {
        match self {
            CatalogKind::KeyUnknown => "key-unknown",
            CatalogKind::KeyMissing => "key-missing",
            CatalogKind::KeyConflict => "key-conflict",
            CatalogKind::ValueType => "value-type",
            CatalogKind::SchemaUnknown => "schema-unknown",
            CatalogKind::DimensionMismatch => "dimension-mismatch",
            CatalogKind::OperandNotAllowed => "operand-not-allowed",
            CatalogKind::NameInvalid => "name-invalid",
            CatalogKind::TypeIdInvalid => "type-id-invalid",
            CatalogKind::ConditionInvalid => "condition-invalid",
            CatalogKind::EffectUnknown => "effect-unknown",
            CatalogKind::OriginUnknown => "origin-unknown",
            CatalogKind::UnitMissing => "unit-missing",
            CatalogKind::UnitUnknown => "unit-unknown",
            CatalogKind::MemberDuplicate => "member-duplicate",
            CatalogKind::MemberUnknown => "member-unknown",
            CatalogKind::LimitKindUndeclared => "limit-kind-undeclared",
            CatalogKind::FreshUnknown => "fresh-unknown",
            CatalogKind::TwinNameUnknown => "twin-name-unknown",
            CatalogKind::FieldUnknown => "field-unknown",
            CatalogKind::ParamUnknown => "param-unknown",
            CatalogKind::SafeWordUnknown => "safe-word-unknown",
            CatalogKind::WordUnknown => "word-unknown",
            CatalogKind::ExtractUnknown => "extract-unknown",
            CatalogKind::UnitForeign => "unit-foreign",
            CatalogKind::PrimaryConflict => "primary-conflict",
            CatalogKind::RangeInvalid => "range-invalid",
            CatalogKind::RangeOrder => "range-order",
            CatalogKind::PairIncomplete => "pair-incomplete",
            CatalogKind::EffectSideUnknown => "effect-side-unknown",
            CatalogKind::TwinIncomplete => "twin-incomplete",
            CatalogKind::SafeVerbInvalid => "safe-verb-invalid",
            CatalogKind::LikeUnknown => "like-unknown",
            CatalogKind::ComputedMixed => "computed-mixed",
            CatalogKind::ComputedReachesDevice => "computed-reaches-device",
            CatalogKind::SessionStopUnfit => "session-stop-unfit",
            CatalogKind::AggregateInvalid => "aggregate-invalid",
        }
    }

    /// The layer of the kind (contract 17, section 5.2). `syntax`: the text of one value is
    /// not the form of a name, a type id, a quantity or a condition, or is not in a spelling
    /// table of the product. `structure`: the schema does not take that key or value at that
    /// place. `binding`: a key or value is held against something outside it in the file.
    pub(crate) fn layer(self) -> Layer {
        match self {
            CatalogKind::KeyUnknown
            | CatalogKind::KeyMissing
            | CatalogKind::KeyConflict
            | CatalogKind::ValueType
            | CatalogKind::SchemaUnknown
            | CatalogKind::DimensionMismatch
            | CatalogKind::OperandNotAllowed
            | CatalogKind::RangeOrder => Layer::Structure,
            CatalogKind::NameInvalid
            | CatalogKind::TypeIdInvalid
            | CatalogKind::ConditionInvalid
            | CatalogKind::EffectUnknown
            | CatalogKind::OriginUnknown
            | CatalogKind::UnitMissing
            | CatalogKind::UnitUnknown
            | CatalogKind::ExtractUnknown
            | CatalogKind::RangeInvalid => Layer::Syntax,
            CatalogKind::MemberDuplicate
            | CatalogKind::MemberUnknown
            | CatalogKind::LimitKindUndeclared
            | CatalogKind::FreshUnknown
            | CatalogKind::TwinNameUnknown
            | CatalogKind::FieldUnknown
            | CatalogKind::ParamUnknown
            | CatalogKind::SafeWordUnknown
            | CatalogKind::WordUnknown
            | CatalogKind::UnitForeign
            | CatalogKind::PrimaryConflict
            | CatalogKind::PairIncomplete
            | CatalogKind::EffectSideUnknown
            | CatalogKind::TwinIncomplete
            | CatalogKind::SafeVerbInvalid
            | CatalogKind::LikeUnknown
            | CatalogKind::ComputedMixed
            | CatalogKind::ComputedReachesDevice
            | CatalogKind::SessionStopUnfit
            | CatalogKind::AggregateInvalid => Layer::Binding,
        }
    }

    /// The place of the kind among findings on one range: the order of the variants, which
    /// is the order of the table of kinds in the description document.
    pub(crate) fn place(self) -> u8 {
        self as u8
    }
}
