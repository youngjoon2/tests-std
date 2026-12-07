//! The members of a type file (sections 4.2 and 16.5): `[verb.<v>]` with its parameters and
//! outputs, `[reading.<r>]` with its fields and parameters, and `[stream.<s>]`, at the root
//! and in the groups.

use crate::findings::wording;
use hbs_schema::{
    EffectClass, Name, Origin, TreeEntry, TreeKind, TreeTable, TreeValue, Unit, ValueType,
};
use hbs_text::ByteRange;

use crate::declared::{Class, Lookup, SafeForm, Shape, Written};
use crate::decode::{Decoder, all};
use crate::findings::slots;
use crate::forms::TypePlace;
use crate::kind::CatalogKind;
use crate::model::{
    Derived, EffectDecl, Param, Reading, ReadingClass, ReadingField, Stream, Timing, Verb,
    WriteSpan,
};
use crate::session::{SessionField, TableColumn, TableParam};

/// The keys of a verb table, in the order of the table of keys (`artifacts`: contract change
/// P3-C1).
const VERB_KEYS: [&str; 13] = [
    "effect",
    "requires_fresh",
    "confirmed_by",
    "pair",
    "released_by",
    "timing",
    "timed_by",
    "typical",
    "param",
    "output",
    "title",
    "help",
    "artifacts",
];

/// The place of `timed_by` among the keys of a verb table.
const TIMED_BY_PLACE: u8 = 6;

/// The keys of a parameter table (`columns`: a table parameter's, contract change P3-C1).
const PARAM_KEYS: [&str; 9] = [
    "type", "limit", "default", "primary", "range", "filter", "span", "help", "columns",
];

/// The place of `columns` among the keys of a parameter table.
const COLUMNS_PLACE: u8 = 8;

/// The keys of a reading table, in the order of the table of keys. `unit`, `values`, `type`
/// and `field` are a group of which exactly one stands (none on a derived reading).
const READING_KEYS: [&str; 16] = [
    "class",
    "origin",
    "poll_period",
    "unit",
    "values",
    "type",
    "field",
    "not_known",
    "default_field",
    "param",
    "from",
    "extract",
    "title",
    "help",
    "aggregate",
    "sensitive",
];

/// The place of the group `unit`, `values`, `type`, `field` among the keys of a reading
/// table: the place of its first key.
const READING_GROUP_PLACE: u8 = 3;

/// The keys of a field table and of an output table. `unit`, `values` and `type` are a group
/// of which exactly one stands.
const FIELD_KEYS: [&str; 5] = ["unit", "values", "type", "limit", "not_known"];

/// The keys of a stream table (`max_rate`: contract change P3-C1).
const STREAM_KEYS: [&str; 5] = ["records", "param", "title", "help", "max_rate"];

/// The keys of a session's field table: a field's and `origin` (contract change P3-C1).
const SESSION_FIELD_KEYS: [&str; 6] = ["unit", "values", "type", "limit", "not_known", "origin"];

/// The words of `timing` (`hbs_catalog.md` 16.4).
#[derive(Clone, Copy, PartialEq, Eq)]
enum TimingWord {
    Immediate,
    Blocks,
    DeviceTimed,
    Uninterruptible,
}

/// Whose parameters a `param` table holds, for what `filter` and `span` may say.
#[derive(Clone, Copy)]
pub(crate) enum Owner<'d> {
    /// A stream: no filter, no write width.
    Plain,
    /// A session (contract change P3-C1): no filter, no write width, and the one owner whose
    /// parameters take the type word `table`.
    Session,
    /// A verb: no filter. `destructive` is whether its effect is `destructive` on some role,
    /// `None` when the effect has a finding: an `address` parameter of a verb that may be
    /// `destructive` takes a write width (`span`, `hbs_catalog.md` 26.3).
    Verb { destructive: Option<bool> },
    /// A reading: its name, class and shape, and for an aggregate level the event reading it
    /// summarizes (`Some(None)` when that `of` is not a fitting reading: a filter of it is not
    /// looked at, principle 3). No write width.
    Reading {
        name: &'d str,
        class: Class,
        shape: &'d Shape<'d>,
        aggregate_of: Option<Option<&'d str>>,
    },
}

impl Owner<'_> {
    /// Whether a parameter of this owner takes the type word `secret` (ADR 0062): a verb's, a
    /// session's and a stream's do; a reading's does not.
    fn takes_secret(&self) -> bool {
        !matches!(self, Owner::Reading { .. })
    }
}

/// The type word of a parameter as its owner reads it: a value type, a table parameter's
/// columns (contract change P3-C1), or a finding.
enum ParamWord {
    Typed(ValueType),
    Table,
}

/// The parameters of a `param` table and the write widths its `address` parameters declare,
/// each in file order.
#[derive(Default)]
pub(crate) struct Params {
    pub(crate) params: Vec<Param>,
    spans: Vec<WriteSpan>,
    /// The table parameters with their columns, in parameter order (a session's only).
    pub(crate) tables: Vec<TableParam>,
}

/// What one parameter table gives: the parameter, its value type when that decoded, the range of
/// `primary = true`, the write width (`Some(None)` when none is declared) and the columns of a
/// table parameter (`Some(None)` for a parameter of another type).
struct ParamRead {
    param: Option<Param>,
    value_type: Option<ValueType>,
    primary: Option<ByteRange>,
    span: Option<Option<u64>>,
    columns: Option<Option<Vec<TableColumn>>>,
}

/// The values a field or a single-valued reading declares, by the kept key of its group.
enum Values {
    Unit(Unit),
    Words(Vec<Name>),
    Typed(ValueType),
}

/// The kept key of a group of keys that exclude each other.
struct Kept<'t> {
    entry: Option<&'t TreeEntry>,
}

impl Decoder<'_, '_> {
    /// A `verb` table: one verb per key, in file order.
    pub(crate) fn verbs(&mut self, value: &TreeValue, group: Option<&Name>) -> Option<Vec<Verb>> {
        let table = self.findings.table(value)?;
        let verbs = table
            .entries
            .iter()
            .map(|entry| self.verb(entry, group))
            .collect();
        all(verbs)
    }

    fn verb(&mut self, entry: &TreeEntry, group: Option<&Name>) -> Option<Verb> {
        let name = self.findings.key_name(entry);
        let table = self.findings.table(&entry.value)?;
        let keys = slots(table, VERB_KEYS);
        let [
            effect,
            requires_fresh,
            confirmed_by,
            pair,
            released_by,
            timing,
            timed_by,
            typical,
            param,
            output,
            title,
            help,
            artifacts,
        ] = keys.found;
        self.findings.unknown_keys(&keys.unknown);
        let effect = self
            .findings
            .required(table, effect, 0, "effect")
            .and_then(|entry| self.effect(&entry.value));
        let artifacts = match artifacts {
            None => Some(Vec::new()),
            Some(entry) => self.artifacts(&entry.value),
        };
        let requires_fresh = match requires_fresh {
            None => Some(Vec::new()),
            Some(entry) => self.requires_fresh(&entry.value),
        };
        let confirmed_by = self.optional(confirmed_by, |decoder, value| {
            let reading = decoder.findings.value_name(value)?;
            if decoder
                .declared
                .reading_of_class(reading.as_str(), Class::Level)
                == Lookup::Undeclared
            {
                decoder.findings.report(
                    CatalogKind::MemberUnknown,
                    value.range,
                    wording!(
                        "confirmed_by names a reading that is not a level of this type: {}",
                        "`confirmed_by`의 값이 이 타입의 레벨 읽기가 아니다: `{}`",
                        reading.as_str()
                    ),
                );
            }
            Some(reading)
        });
        let pair = self.optional(pair, |decoder, value| decoder.findings.value_name(value));
        // `released_by` names a verb of the type (`member-unknown`). Whether that verb may
        // release, and whether this verb takes one, is the registry's rule (`release_faults`,
        // `hbs_catalog.md` 26.2), not the decoder's: a type that no pack place gives is
        // decoded as before.
        let released_by = self.optional(released_by, |decoder, value| {
            let release = decoder.findings.value_name(value)?;
            if decoder.declared.verbs.lookup(release.as_str()) == Lookup::Undeclared {
                decoder.findings.report(
                    CatalogKind::MemberUnknown,
                    value.range,
                    wording!(
                        "released_by names an action outside this type: {}",
                        "`released_by`의 값이 이 타입의 동작이 아니다: `{}`",
                        release.as_str()
                    ),
                );
            }
            Some(release)
        });
        let timing_word = self.optional(timing, |decoder, value| decoder.timing_word(value));
        let by = self.timed_by(table, entry, timing_word, timed_by);
        let timing = match (timing_word, by) {
            (Some(None), Some(None)) => Some(None),
            (Some(Some(word)), Some(by)) => match (word, by) {
                (TimingWord::Immediate, _) => Some(Some(Timing::Immediate)),
                (TimingWord::Uninterruptible, _) => Some(Some(Timing::Uninterruptible)),
                (TimingWord::Blocks, Some(by)) => Some(Some(Timing::Blocks { by })),
                // `key-missing` of `timed_by` is reported.
                (TimingWord::Blocks, None) => None,
                (TimingWord::DeviceTimed, by) => Some(Some(Timing::DeviceTimed { by })),
            },
            _ => None,
        };
        let typical = self.optional(typical, |decoder, value| decoder.duration(value));
        let destructive = effect.map(|effect| match effect {
            EffectDecl::Always(class) => class == EffectClass::Destructive,
            EffectDecl::BySafeSide {
                toward_safe,
                otherwise,
            } => toward_safe == EffectClass::Destructive || otherwise == EffectClass::Destructive,
        });
        let params = match param {
            None => Some(Params::default()),
            Some(entry) => self.params(&entry.value, Owner::Verb { destructive }),
        };
        let outputs = match output {
            None => Some(Vec::new()),
            Some(entry) => self.fields(&entry.value, false),
        };
        let title = self.optional(title, |decoder, value| decoder.string(value));
        let help = self.optional(help, |decoder, value| decoder.string(value));
        let Params { params, spans, .. } = params?;
        let artifacts = artifacts?;
        if let Some(name) = &name
            && !artifacts.is_empty()
        {
            self.resources
                .verb_artifacts
                .push((name.clone(), artifacts));
        }
        let verb = Verb {
            name: name?,
            group: group.cloned(),
            effect: effect?,
            params,
            outputs: outputs?,
            requires_fresh: requires_fresh?,
            confirmed_by: confirmed_by?,
            pair: pair?,
            released_by: released_by?,
            spans,
            timing: timing?,
            typical: typical?,
            title: title?,
            help: help?,
        };
        // The rule of safe verbs holds every verb that decoded (`hbs_catalog.md` 26.1).
        self.decoded_verbs.push(verb.clone());
        Some(verb)
    }

    /// `effect`: a class, or `{ toward_safe, otherwise }` by the role's safe side. A type
    /// that declares `safe = "none"` has no side (`effect-side-unknown`).
    fn effect(&mut self, value: &TreeValue) -> Option<EffectDecl> {
        match &value.kind {
            TreeKind::Text(_) => self.effect_class(value).map(EffectDecl::Always),
            TreeKind::Table(table) => {
                let keys = slots(table, ["toward_safe", "otherwise"]);
                self.findings.unknown_keys(&keys.unknown);
                let [toward_safe, otherwise] = keys.found;
                let toward_safe = self
                    .findings
                    .required(table, toward_safe, 0, "toward_safe")
                    .and_then(|entry| self.effect_class(&entry.value));
                let otherwise = self
                    .findings
                    .required(table, otherwise, 1, "otherwise")
                    .and_then(|entry| self.effect_class(&entry.value));
                if matches!(self.declared.safe, SafeForm::None) {
                    self.findings.report(
                        CatalogKind::EffectSideUnknown,
                        value.range,
                        wording!("A type with safe = \"none\" cannot declare a safe-side effect.", "`safe = \"none\"`인 타입에는 안전 쪽이 없어서 안전 쪽에 따른 효과를 쓸 수 없다"),
                    );
                    return None;
                }
                Some(EffectDecl::BySafeSide {
                    toward_safe: toward_safe?,
                    otherwise: otherwise?,
                })
            }
            other => {
                self.findings.report(
                    CatalogKind::ValueType,
                    value.range,
                    wording!(
                        |lang| "Expected a string or table, found {}.",
                        "이 자리는 문자열이나 표를 받는다. 쓴 값: {}",
                        crate::findings::written(other, lang)
                    ),
                );
                None
            }
        }
    }

    /// `requires_fresh`: names of level readings, none twice.
    fn requires_fresh(&mut self, value: &TreeValue) -> Option<Vec<Name>> {
        let declared = self.declared;
        self.names(value, false, |name| {
            (declared.reading_of_class(name, Class::Level) == Lookup::Undeclared).then(|| {
                (
                    CatalogKind::FreshUnknown,
                    wording!(
                        "{name} is not a level reading of this type.",
                        "이 타입의 레벨 읽기가 아니다: `{name}`"
                    ),
                )
            })
        })
    }

    fn timing_word(&mut self, value: &TreeValue) -> Option<TimingWord> {
        let text = self.findings.text(value)?;
        let word = match text {
            "immediate" => TimingWord::Immediate,
            "blocks" => TimingWord::Blocks,
            "device_timed" => TimingWord::DeviceTimed,
            "uninterruptible" => TimingWord::Uninterruptible,
            other => {
                self.findings.report(
                    CatalogKind::ValueType,
                    value.range,
                    wording!("Unknown timing class {other}. Expected immediate, blocks, device_timed or uninterruptible.", "시간 성질 낱말이 아니다: `{other}`. 낱말은 `immediate`, `blocks`, `device_timed`, `uninterruptible`이다"
                    ),
                );
                return None;
            }
        };
        Some(word)
    }

    /// `timed_by`: required with `blocks`, optional with `device_timed`, a key the table does
    /// not take otherwise. It names a duration parameter of the verb (`param-unknown`).
    /// `Some(None)` when there is none.
    fn timed_by(
        &mut self,
        table: &TreeTable,
        verb: &TreeEntry,
        timing: Option<Option<TimingWord>>,
        timed_by: Option<&TreeEntry>,
    ) -> Option<Option<Name>> {
        let taken = match timing {
            Some(Some(TimingWord::Blocks)) => {
                self.findings
                    .required(table, timed_by, TIMED_BY_PLACE, "timed_by");
                true
            }
            Some(Some(TimingWord::DeviceTimed)) | None => true,
            Some(None | Some(TimingWord::Immediate | TimingWord::Uninterruptible)) => false,
        };
        let entry = match timed_by {
            None => return Some(None),
            Some(entry) => entry,
        };
        if !taken {
            self.findings.unknown_keys(&[entry]);
            return None;
        }
        let param = self.findings.value_name(&entry.value)?;
        // The kind of `timing` is not known when its value has a finding: nothing is held
        // against it then.
        if timing.is_some()
            && self.declared.duration_param(&verb.key, param.as_str()) == Lookup::Undeclared
        {
            self.findings.report(
                CatalogKind::ParamUnknown,
                entry.value.range,
                wording!(
                    "{} is not a duration parameter of this action.",
                    "이 동작의 시간 인자가 아니다: `{}`",
                    param.as_str()
                ),
            );
        }
        Some(Some(param))
    }

    /// A `param` table: one parameter per key, in file order, at most one primary, and the
    /// write widths its `address` parameters declare.
    pub(crate) fn params(&mut self, value: &TreeValue, owner: Owner<'_>) -> Option<Params> {
        let table = self.findings.table(value)?;
        let mut params = Vec::with_capacity(table.entries.len());
        let mut spans: Vec<Option<Option<u64>>> = Vec::with_capacity(table.entries.len());
        let mut columns: Vec<Option<Option<Vec<TableColumn>>>> =
            Vec::with_capacity(table.entries.len());
        let mut primaries: Vec<(usize, ByteRange)> = Vec::new();
        let mut types: Vec<Option<ValueType>> = Vec::with_capacity(table.entries.len());
        for (index, entry) in table.entries.iter().enumerate() {
            let read = self.param(entry, owner);
            params.push(read.param);
            spans.push(read.span);
            columns.push(read.columns);
            types.push(read.value_type);
            if let Some(primary) = read.primary {
                primaries.push((index, primary));
            }
        }
        for (place, (index, range)) in primaries.iter().enumerate() {
            let shares_type = types[*index].as_ref().is_some_and(|own| {
                types
                    .iter()
                    .enumerate()
                    .any(|(other, value_type)| other != *index && value_type.as_ref() == Some(own))
            });
            if place > 0 || shares_type {
                self.findings.report(
                    CatalogKind::PrimaryConflict,
                    *range,
                    wording!("Only one parameter per member can be primary and its type must be unique among the parameters.", "주 인자는 멤버마다 하나이고, 같은 값 타입의 다른 인자가 없어야 한다"),
                );
            }
        }
        let params = all(params)?;
        let spans = all(spans)?
            .into_iter()
            .zip(&params)
            .filter_map(|(span, param)| {
                span.map(|bytes| WriteSpan {
                    param: param.name.clone(),
                    bytes,
                })
            })
            .collect();
        let tables = all(columns)?
            .into_iter()
            .zip(&params)
            .filter_map(|(columns, param)| {
                columns.map(|columns| TableParam {
                    param: param.name.clone(),
                    columns,
                })
            })
            .collect();
        Some(Params {
            params,
            spans,
            tables,
        })
    }

    /// One parameter, its value type when that decoded, the range of `primary = true`, the
    /// write width `span` (`Some(None)` when the parameter declares none) and the columns of a
    /// table parameter.
    ///
    /// Contract change P3-C1: a `secret` parameter (a verb's, a session's, a stream's) takes no
    /// `default`, `range`, `limit` or `filter` (`key-conflict` on each: no secret's letters stand
    /// in a type file); a `table` parameter (a session's only) takes `columns` (required) and
    /// `help`, and every other parameter key is `key-conflict`. `columns` on any other parameter
    /// is `key-unknown`.
    fn param(&mut self, entry: &TreeEntry, owner: Owner<'_>) -> ParamRead {
        let name = self.findings.key_name(entry);
        let Some(table) = self.findings.table(&entry.value) else {
            return ParamRead {
                param: None,
                value_type: None,
                primary: None,
                span: None,
                columns: None,
            };
        };
        let keys = slots(table, PARAM_KEYS);
        let [
            value_type,
            limit,
            default,
            primary,
            range,
            filter,
            span,
            help,
            columns,
        ] = keys.found;
        self.findings.unknown_keys(&keys.unknown);
        let word = self
            .findings
            .required(table, value_type, 0, "type")
            .and_then(|entry| self.param_word(&entry.value, owner));
        if let Some(ParamWord::Table) = word {
            return self.table_param(
                table,
                name,
                [limit, default, primary, range, filter],
                span,
                help,
                columns,
                owner,
            );
        }
        let value_type = word.map(|word| match word {
            ParamWord::Typed(value_type) => value_type,
            ParamWord::Table => ValueType::Path,
        });
        let secret = value_type == Some(ValueType::Secret);
        let secret_refused = secret && [default, range, limit, filter].iter().any(Option::is_some);
        let (limit, default, range, filter) = if secret {
            for entry in [default, range, limit, filter].into_iter().flatten() {
                self.findings.conflict(entry, "type");
            }
            (None, None, None, None)
        } else {
            (limit, default, range, filter)
        };
        let columns = match columns {
            None => Some(None),
            Some(entry) => {
                if value_type.is_some() {
                    self.findings.unknown_keys(&[entry]);
                }
                None
            }
        };
        let span = self.span(span, owner, value_type.as_ref());
        let limit = self.optional_limit(limit);
        // A default and a range are read with the parameter's type; without a type there is
        // nothing to read them with (principle 3).
        let default = self.optional(default, |decoder, value| {
            let value_type = value_type.as_ref()?;
            let result = decoder.typed_literal(value, value_type);
            decoder.findings.kept(value.range, result)
        });
        let range = self.optional(range, |decoder, value| {
            let value_type = value_type.as_ref()?;
            decoder.range(value, value_type)
        });
        let mut primary_range = None;
        let primary = self.primary(primary, &mut primary_range);
        let filter_entry = filter;
        let filter = self.filter(filter_entry, owner);
        self.keep_filter(owner, value_type.as_ref(), filter.as_ref(), filter_entry);
        let help = self.optional(help, |decoder, value| decoder.string(value));
        let param = (|| {
            if secret_refused {
                return None;
            }
            let default = default?;
            let filter = filter?;
            Some(Param {
                name: name?,
                value_type: value_type.clone()?,
                limit: limit?,
                required: default.is_none() && filter.is_none(),
                default,
                primary: primary?,
                range: range?,
                filter,
                help: help?,
            })
        })();
        ParamRead {
            param,
            value_type,
            primary: primary_range,
            span,
            columns,
        }
    }

    /// `primary`: a Boolean. `Some(false)` when it is absent; the range of `primary = true` goes
    /// to `range`.
    fn primary(
        &mut self,
        primary: Option<&TreeEntry>,
        range: &mut Option<ByteRange>,
    ) -> Option<bool> {
        match primary {
            None => Some(false),
            Some(entry) => match &entry.value.kind {
                TreeKind::Bool(flag) => {
                    if *flag {
                        *range = Some(entry.value.range);
                    }
                    Some(*flag)
                }
                other => {
                    self.findings.report(
                        CatalogKind::ValueType,
                        entry.value.range,
                        wording!(
                            |lang| "Expected a Boolean, found {}.",
                            "이 자리는 참거짓을 받는다. 쓴 값: {}",
                            crate::findings::written(other, lang)
                        ),
                    );
                    None
                }
            },
        }
    }

    /// The type word of a parameter as `owner` takes it: `secret` where the owner takes a secret,
    /// `table` for a session's parameter, else a type word of section 4.3 (`value-type` for a
    /// word the place does not take).
    fn param_word(&mut self, value: &TreeValue, owner: Owner<'_>) -> Option<ParamWord> {
        if let TreeKind::Text(text) = &value.kind {
            if text == crate::session_decl::SECRET_WORD && owner.takes_secret() {
                return Some(ParamWord::Typed(ValueType::Secret));
            }
            if text == crate::session_decl::TABLE_WORD && matches!(owner, Owner::Session) {
                return Some(ParamWord::Table);
            }
        }
        self.type_word(value, TypePlace::Any).map(ParamWord::Typed)
    }

    /// A `table` parameter of a session (`hbs_catalog.md`, "P3-C1"): `columns` (required) and
    /// `help`; each of `others` (`limit`, `default`, `primary`, `range`, `filter`) is
    /// `key-conflict`. Its value is a path (`'…'`) of a table file.
    #[expect(
        clippy::too_many_arguments,
        reason = "the keys of one parameter table, each its own entry; a struct would only rename them"
    )]
    fn table_param(
        &mut self,
        table: &TreeTable,
        name: Option<Name>,
        others: [Option<&TreeEntry>; 5],
        span: Option<&TreeEntry>,
        help: Option<&TreeEntry>,
        columns: Option<&TreeEntry>,
        owner: Owner<'_>,
    ) -> ParamRead {
        let mut written: Vec<&TreeEntry> = others.into_iter().flatten().collect();
        written.sort_by_key(|entry| entry.key_range.start);
        for entry in &written {
            self.findings.conflict(entry, "type");
        }
        let span = self.span(span, owner, Some(&ValueType::Path));
        let help = self.optional(help, |decoder, value| decoder.string(value));
        let columns = self
            .findings
            .required(table, columns, COLUMNS_PLACE, "columns")
            .and_then(|entry| self.columns(&entry.value));
        let param = (|| {
            if !written.is_empty() {
                return None;
            }
            Some(Param {
                name: name?,
                value_type: ValueType::Path,
                limit: None,
                required: true,
                default: None,
                primary: false,
                range: None,
                filter: None,
                help: help?,
            })
        })();
        ParamRead {
            param,
            value_type: Some(ValueType::Path),
            primary: None,
            span,
            columns: columns.map(Some),
        }
    }

    /// `span` (`hbs_catalog.md` 26.3): the fixed number of bytes a call writes from the
    /// argument's address, an integer of one or more. The key is taken only on an `address`
    /// parameter of a verb that is `destructive` on some role; on any other parameter the
    /// table does not take it (`key-unknown`). Where the verb's effect or the parameter's type
    /// has its finding, the key is not held against it (principle 3) and only its value is
    /// read. `Some(None)` when it is absent: no width is filled in.
    fn span(
        &mut self,
        span: Option<&TreeEntry>,
        owner: Owner<'_>,
        value_type: Option<&ValueType>,
    ) -> Option<Option<u64>> {
        let Some(entry) = span else {
            return Some(None);
        };
        let destructive = match owner {
            Owner::Verb { destructive } => destructive,
            Owner::Plain | Owner::Session | Owner::Reading { .. } => Some(false),
        };
        let address = value_type.map(|value_type| *value_type == ValueType::Address);
        if destructive == Some(false) || address == Some(false) {
            self.findings.unknown_keys(&[entry]);
            return None;
        }
        match &entry.value.kind {
            TreeKind::Integer(bytes) if *bytes >= 1 => match u64::try_from(*bytes) {
                Ok(bytes) => Some(Some(bytes)),
                Err(_) => {
                    self.findings.report(
                        CatalogKind::ValueType,
                        entry.value.range,
                        wording!(
                            "Write width exceeds its limit: {bytes}",
                            "쓰기 너비가 너무 크다: `{bytes}`"
                        ),
                    );
                    None
                }
            },
            other => {
                self.findings.report(
                    CatalogKind::ValueType,
                    entry.value.range,
                    wording!(
                        |lang| "Expected a positive byte count, found {}.",
                        "이 자리는 1 이상의 정수(바이트 수)를 받는다. 쓴 값: {}",
                        crate::findings::written(other, lang)
                    ),
                );
                None
            }
        }
    }

    /// `filter`: on a parameter of an event reading that is not derived, a field of that
    /// reading (`field-unknown`). A derived reading has no field to narrow; on a verb, a
    /// level or a stream the table does not take the key.
    fn filter(&mut self, filter: Option<&TreeEntry>, owner: Owner<'_>) -> Option<Option<Name>> {
        let Some(entry) = filter else {
            return Some(None);
        };
        let (reading, class, shape, aggregate_of) = match owner {
            Owner::Plain | Owner::Session | Owner::Verb { .. } => {
                self.findings.unknown_keys(&[entry]);
                return None;
            }
            Owner::Reading {
                name,
                class,
                shape,
                aggregate_of,
            } => (name, class, shape, aggregate_of),
        };
        if class == Class::Level {
            // An aggregate level's parameter narrows the items of its `of` reading by a field of
            // that reading (contract change P3-C1).
            let Some(of) = aggregate_of else {
                self.findings.unknown_keys(&[entry]);
                return None;
            };
            let field = self.findings.value_name(&entry.value)?;
            if let Some(of) = of
                && self.declared.shape(of).field(of, field.as_str()) == Lookup::Undeclared
            {
                self.findings.report(
                    CatalogKind::FieldUnknown,
                    entry.value.range,
                    wording!(
                        "Unknown field of the aggregated reading {of}: {}",
                        "모으는 읽기 `{of}`의 필드가 아니다: `{}`",
                        field.as_str()
                    ),
                );
            }
            return Some(Some(field));
        }
        let field = self.findings.value_name(&entry.value)?;
        if class == Class::Event && shape.field(reading, field.as_str()) == Lookup::Undeclared {
            self.findings.report(
                CatalogKind::FieldUnknown,
                entry.value.range,
                wording!(
                    "Unknown field of this reading: {}",
                    "이 읽기의 필드가 아니다: `{}`",
                    field.as_str()
                ),
            );
        }
        Some(Some(field))
    }

    /// An optional `limit`: a limit kind of `limit_kinds`. `Some(None)` when it is absent.
    fn optional_limit(&mut self, entry: Option<&TreeEntry>) -> Option<Option<Name>> {
        self.optional(entry, |decoder, value| {
            let limit = decoder.findings.value_name(value)?;
            if decoder.declared.limit_kinds.lookup(limit.as_str()) == Lookup::Undeclared {
                decoder.findings.report(
                    CatalogKind::LimitKindUndeclared,
                    value.range,
                    wording!(
                        "Undeclared limit kind in limit_kinds: {}",
                        "한계 종류가 `limit_kinds`에 선언되지 않았다: `{}`",
                        limit.as_str()
                    ),
                );
            }
            Some(limit)
        })
    }

    /// A `reading` table: one reading per key, in file order.
    pub(crate) fn readings(
        &mut self,
        value: &TreeValue,
        group: Option<&Name>,
    ) -> Option<Vec<Reading>> {
        let table = self.findings.table(value)?;
        let readings = table
            .entries
            .iter()
            .map(|entry| self.reading(entry, group))
            .collect();
        all(readings)
    }

    fn reading(&mut self, entry: &TreeEntry, group: Option<&Name>) -> Option<Reading> {
        let declared = self.declared;
        let name = self.findings.key_name(entry);
        let table = self.findings.table(&entry.value)?;
        let keys = slots(table, READING_KEYS);
        let [
            class,
            origin,
            poll_period,
            unit,
            values,
            type_word,
            field,
            not_known,
            default_field,
            param,
            from,
            extract,
            title,
            help,
            aggregate,
            sensitive,
        ] = keys.found;
        self.findings.unknown_keys(&keys.unknown);
        let class = self
            .findings
            .required(table, class, 0, "class")
            .and_then(|entry| self.reading_class(&entry.value));
        let sensitive = self.optional(sensitive, |decoder, value| decoder.boolean(value));
        let aggregated = self.aggregate(entry, class, aggregate);
        let origin = self
            .findings
            .required(table, origin, 1, "origin")
            .and_then(|entry| self.origin(&entry.value));
        // `poll_period` belongs to a level; on an event the table does not take it.
        let poll_period = match (class, poll_period) {
            (Some(ReadingClass::Event), Some(entry)) => {
                self.findings.unknown_keys(&[entry]);
                None
            }
            (Some(ReadingClass::Event), None) => Some(None),
            (Some(ReadingClass::Level), entry) => self
                .findings
                .required(table, entry, 2, "poll_period")
                .and_then(|entry| self.duration(&entry.value))
                .map(Some),
            (None, entry) => self.optional(entry, |decoder, value| decoder.duration(value)),
        };
        // `from` and `extract` make a derived event; on a level the table does not take them.
        let derived = match class {
            Some(ReadingClass::Level) => {
                self.findings
                    .unknown_keys(&[from, extract].into_iter().flatten().collect::<Vec<_>>());
                Some(None)
            }
            _ => self.derived(table, from, extract),
        };
        let is_derived = matches!(derived, Some(Some(_)))
            || (class != Some(ReadingClass::Level) && (from.is_some() || extract.is_some()));
        let kept = if is_derived {
            for entry in [unit, values, type_word, field].into_iter().flatten() {
                self.findings.report(
                    CatalogKind::KeyConflict,
                    entry.key_range,
                    wording!(
                        "A derived reading cannot use {}. Its extractor supplies the value.",
                        "파생 읽기(`from`, `extract`)에는 `{}` 키를 쓸 수 없다. 값은 추출기가 낸다",
                        entry.key
                    ),
                );
            }
            Kept { entry: None }
        } else {
            self.kept(
                table,
                [unit, values, type_word, field],
                READING_GROUP_PLACE,
                wording!(
                    "one of unit, values, type or field",
                    "`unit`, `values`, `type`, `field` 가운데 하나"
                ),
            )
        };
        let unit = unit.map(|entry| self.unit(&entry.value));
        let words = values.map(|entry| self.words(&entry.value));
        let typed = type_word.map(|entry| self.type_word(&entry.value, TypePlace::Other));
        let fields = field.map(|entry| self.fields(&entry.value, true));
        // A derived reading has no values, so no word of them means "not known".
        let values_key = if is_derived { Some("from") } else { kept.key() };
        let not_known = self.not_known(not_known, values, values_key);
        let reading_name = entry.key.as_str();
        let shape = declared.shape(reading_name);
        let default_field = self.default_field(table, default_field, class, reading_name, shape);
        let owner_class = match class {
            Some(ReadingClass::Level) => Class::Level,
            Some(ReadingClass::Event) => Class::Event,
            None => Class::Unknown,
        };
        let aggregate_of = aggregate.map(|_| declared.aggregated(reading_name));
        let params = match param {
            None => Some(Vec::new()),
            Some(entry) => self
                .params(
                    &entry.value,
                    Owner::Reading {
                        name: reading_name,
                        class: owner_class,
                        shape,
                        aggregate_of: aggregate_of.filter(|_| owner_class == Class::Level),
                    },
                )
                .map(|params| params.params),
        };
        let title = self.optional(title, |decoder, value| decoder.string(value));
        let help = self.optional(help, |decoder, value| decoder.string(value));

        let name = name?;
        let derived = derived?;
        let not_known = not_known?;
        if sensitive?.unwrap_or(false) {
            self.resources.sensitive.push(name.clone());
        }
        if let Some(aggregated) = aggregated? {
            self.resources.aggregates.push((name.clone(), aggregated));
        }
        let fields = if derived.is_some() {
            Vec::new()
        } else {
            match kept.key()? {
                "unit" => vec![single_field(
                    name.clone(),
                    Values::Unit(unit.flatten()?),
                    not_known,
                )],
                "values" => vec![single_field(
                    name.clone(),
                    Values::Words(words.flatten()?),
                    not_known,
                )],
                "type" => vec![single_field(
                    name.clone(),
                    Values::Typed(typed.flatten()?),
                    not_known,
                )],
                _ => fields.flatten()?,
            }
        };
        Some(Reading {
            name,
            group: group.cloned(),
            class: class?,
            origin: origin?,
            fields,
            default_field: default_field?,
            params: params?,
            poll_period: poll_period?,
            derived,
            title: title?,
            help: help?,
        })
    }

    /// `from` and `extract`, which come together: a derived event computed from an event
    /// reading by an extractor of the engine. `Some(None)` when neither is written.
    fn derived(
        &mut self,
        table: &TreeTable,
        from: Option<&TreeEntry>,
        extract: Option<&TreeEntry>,
    ) -> Option<Option<Derived>> {
        if from.is_none() && extract.is_none() {
            return Some(None);
        }
        let declared = self.declared;
        let from = self
            .findings
            .required(table, from, 10, "from")
            .and_then(|entry| {
                let reading = self.findings.value_name(&entry.value)?;
                if declared.reading_of_class(reading.as_str(), Class::Event) == Lookup::Undeclared {
                    self.findings.report(
                        CatalogKind::MemberUnknown,
                        entry.value.range,
                        wording!(
                            "from does not name an event reading of this type: {}",
                            "`from`의 값이 이 타입의 사건 읽기가 아니다: `{}`",
                            reading.as_str()
                        ),
                    );
                }
                Some(reading)
            });
        let extract = self
            .findings
            .required(table, extract, 11, "extract")
            .and_then(|entry| self.extractor(&entry.value));
        Some(Some(Derived {
            from: from?,
            extract: extract?,
        }))
    }

    /// `default_field`: required on an event of several fields, a field of that event
    /// (`field-unknown`); a level, and an event of one field, do not take the key. A derived
    /// event has no field.
    fn default_field(
        &mut self,
        table: &TreeTable,
        entry: Option<&TreeEntry>,
        class: Option<ReadingClass>,
        reading: &str,
        shape: &Shape<'_>,
    ) -> Option<Option<Name>> {
        let several = matches!(shape, Shape::Fields(fields) if fields.names().len() > 1);
        let one = matches!(shape, Shape::Single)
            || matches!(shape, Shape::Fields(fields) if fields.names().len() == 1);
        match class {
            Some(ReadingClass::Level) => {
                if let Some(entry) = entry {
                    self.findings.unknown_keys(&[entry]);
                    return None;
                }
                return Some(None);
            }
            Some(ReadingClass::Event) if several => {
                self.findings.required(table, entry, 8, "default_field");
            }
            Some(ReadingClass::Event) if one => {
                if let Some(entry) = entry {
                    self.findings.unknown_keys(&[entry]);
                    return None;
                }
                return Some(None);
            }
            _ => {}
        }
        let Some(entry) = entry else {
            return Some(None);
        };
        let field = self.findings.value_name(&entry.value)?;
        if class.is_some() && shape.field(reading, field.as_str()) == Lookup::Undeclared {
            self.findings.report(
                CatalogKind::FieldUnknown,
                entry.value.range,
                wording!(
                    "Unknown field of this reading: {}",
                    "이 읽기의 필드가 아니다: `{}`",
                    field.as_str()
                ),
            );
        }
        Some(Some(field))
    }

    /// `not_known`: with `values` only, words of those values (`word-unknown`), none twice.
    /// `Some(empty)` when it is absent.
    fn not_known(
        &mut self,
        entry: Option<&TreeEntry>,
        values: Option<&TreeEntry>,
        kept: Option<&str>,
    ) -> Option<Vec<Name>> {
        let Some(entry) = entry else {
            return Some(Vec::new());
        };
        match kept {
            Some("values") => {}
            // The values of the reading are not known: its group has a finding.
            None => {
                self.names(&entry.value, false, |_| None);
                return None;
            }
            Some(_) => {
                self.findings.unknown_keys(&[entry]);
                return None;
            }
        }
        let words = Written::items(values);
        self.names(&entry.value, false, |word| {
            (words.lookup(word) == Lookup::Undeclared).then(|| {
                (
                    CatalogKind::WordUnknown,
                    wording!(
                        "{word} is absent from this field's values.",
                        "이 필드의 `values`에 없다: `{word}`"
                    ),
                )
            })
        })
    }

    /// The group `unit`, `values`, `type` (and `field` on a reading): exactly one. The first
    /// written is kept; each later one is `key-conflict`, and its value is still read.
    fn kept<'t, const N: usize>(
        &mut self,
        table: &TreeTable,
        group: [Option<&'t TreeEntry>; N],
        place: u8,
        missing: crate::findings::Wording,
    ) -> Kept<'t> {
        let mut written: Vec<&TreeEntry> = group.into_iter().flatten().collect();
        written.sort_by_key(|entry| entry.key_range.start);
        let Some(kept) = written.first().copied() else {
            self.findings.missing(table, place, missing);
            return Kept { entry: None };
        };
        for later in &written[1..] {
            self.findings.conflict(later, &kept.key);
        }
        Kept { entry: Some(kept) }
    }

    /// A `field` or `output` table: one field per key, in file order. A reading's `field`
    /// table holds one field or more; an `output` table may be empty.
    fn fields(&mut self, value: &TreeValue, one_or_more: bool) -> Option<Vec<ReadingField>> {
        let table = self.findings.table(value)?;
        if one_or_more && table.entries.is_empty() {
            self.findings.empty(value.range);
            return None;
        }
        let fields = table
            .entries
            .iter()
            .map(|entry| self.field(entry))
            .collect();
        all(fields)
    }

    fn field(&mut self, entry: &TreeEntry) -> Option<ReadingField> {
        let name = self.findings.key_name(entry);
        let table = self.findings.table(&entry.value)?;
        let keys = slots(table, FIELD_KEYS);
        let [unit, values, type_word, limit, not_known] = keys.found;
        self.findings.unknown_keys(&keys.unknown);
        self.field_of(table, name, [unit, values, type_word, limit, not_known])
    }

    /// A session's field table (contract change P3-C1): a field's keys and `origin`, required, a
    /// spelling of the product's origins of a device.
    pub(crate) fn session_field(&mut self, entry: &TreeEntry) -> Option<SessionField> {
        let name = self.findings.key_name(entry);
        let table = self.findings.table(&entry.value)?;
        let keys = slots(table, SESSION_FIELD_KEYS);
        let [unit, values, type_word, limit, not_known, origin] = keys.found;
        self.findings.unknown_keys(&keys.unknown);
        let field = self.field_of(table, name, [unit, values, type_word, limit, not_known]);
        let origin = self
            .findings
            .required(table, origin, 5, "origin")
            .and_then(|entry| self.origin(&entry.value));
        Some(SessionField {
            field: field?,
            origin: origin?,
        })
    }

    /// The value of a field table from its five keys of [`FIELD_KEYS`].
    fn field_of(
        &mut self,
        table: &TreeTable,
        name: Option<Name>,
        [unit, values, type_word, limit, not_known]: [Option<&TreeEntry>; 5],
    ) -> Option<ReadingField> {
        let kept = self.kept(
            table,
            [unit, values, type_word],
            0,
            wording!(
                "one of unit, values or type",
                "`unit`, `values`, `type` 가운데 하나"
            ),
        );
        let unit = unit.map(|entry| self.unit(&entry.value));
        let words = values.map(|entry| self.words(&entry.value));
        let typed = type_word.map(|entry| self.type_word(&entry.value, TypePlace::Other));
        let limit = self.optional_limit(limit);
        let not_known = self.not_known(not_known, values, kept.key());
        let values = match kept.key()? {
            "unit" => Values::Unit(unit.flatten()?),
            "values" => Values::Words(words.flatten()?),
            _ => Values::Typed(typed.flatten()?),
        };
        let mut field = single_field(name?, values, not_known?);
        field.limit = limit?;
        Some(field)
    }

    /// `values`: the words of an enumeration, one or more, none twice.
    fn words(&mut self, value: &TreeValue) -> Option<Vec<Name>> {
        self.names(value, true, |_| None)
    }

    /// A `stream` table: one stream per key, in file order.
    pub(crate) fn streams(
        &mut self,
        value: &TreeValue,
        group: Option<&Name>,
    ) -> Option<Vec<Stream>> {
        let table = self.findings.table(value)?;
        let streams = table
            .entries
            .iter()
            .map(|entry| self.stream(entry, group))
            .collect();
        all(streams)
    }

    fn stream(&mut self, entry: &TreeEntry, group: Option<&Name>) -> Option<Stream> {
        let declared = self.declared;
        let name = self.findings.key_name(entry);
        let table = self.findings.table(&entry.value)?;
        let keys = slots(table, STREAM_KEYS);
        let [records, param, title, help, max_rate] = keys.found;
        self.findings.unknown_keys(&keys.unknown);
        let records = self.optional(records, |decoder, value| {
            let reading = decoder.findings.value_name(value)?;
            if declared.reading_of_class(reading.as_str(), Class::Event) == Lookup::Undeclared {
                decoder.findings.report(
                    CatalogKind::MemberUnknown,
                    value.range,
                    wording!(
                        "records does not name an event reading of this type: {}",
                        "`records`의 값이 이 타입의 사건 읽기가 아니다: `{}`",
                        reading.as_str()
                    ),
                );
            }
            Some(reading)
        });
        let params = match param {
            None => Some(Vec::new()),
            Some(entry) => self
                .params(&entry.value, Owner::Plain)
                .map(|params| params.params),
        };
        let title = self.optional(title, |decoder, value| decoder.string(value));
        let help = self.optional(help, |decoder, value| decoder.string(value));
        let max_rate = self.optional(max_rate, |decoder, value| decoder.max_rate(value));
        if let (Some(name), Some(Some(rate))) = (&name, &max_rate) {
            self.resources.max_rates.push((name.clone(), rate.clone()));
        }
        max_rate?;
        Some(Stream {
            name: name?,
            group: group.cloned(),
            records: records?,
            params: params?,
            title: title?,
            help: help?,
        })
    }

    /// `class`: `level` or `event`.
    fn reading_class(&mut self, value: &TreeValue) -> Option<ReadingClass> {
        let text = self.findings.text(value)?;
        match text {
            "level" => Some(ReadingClass::Level),
            "event" => Some(ReadingClass::Event),
            other => {
                self.findings.report(
                    CatalogKind::ValueType,
                    value.range,
                    wording!(
                        "Unknown reading class {other}. Expected level or event.",
                        "읽기 등급 낱말이 아니다: `{other}`. 낱말은 `level`, `event`다"
                    ),
                );
                None
            }
        }
    }

    /// `origin`: a spelling of the product's origins of a device. `computed` is a code command's
    /// (ADR 0059): no reading of a device gives a computed value, so a type file does not take
    /// it (`origin-unknown`, `hbs_catalog.md`, "넓힌 코드 명령").
    fn origin(&mut self, value: &TreeValue) -> Option<Origin> {
        let text = self.findings.text(value)?;
        let origin = Origin::parse(text);
        if origin == Some(Origin::Computed) {
            self.findings.report(
                CatalogKind::OriginUnknown,
                value.range,
                wording!(
                    "The origin computed is a code command's; a reading of a device cannot declare it.",
                    "출처 `computed`는 코드 명령의 것이다. 장비의 읽기는 선언하지 않는다"
                ),
            );
            return None;
        }
        if origin.is_none() {
            self.findings.report(
                CatalogKind::OriginUnknown,
                value.range,
                wording!(
                    "Unknown origin: {text}",
                    "제품에 없는 출처 철자다: `{text}`"
                ),
            );
        }
        origin
    }

    /// A string kept as written (`title`, `help`).
    pub(crate) fn string(&mut self, value: &TreeValue) -> Option<String> {
        self.findings.text(value).map(str::to_owned)
    }

    /// An optional key: `Some(None)` when it is absent, `None` when its value has a finding.
    pub(crate) fn optional<T>(
        &mut self,
        entry: Option<&TreeEntry>,
        read: impl FnOnce(&mut Self, &TreeValue) -> Option<T>,
    ) -> Option<Option<T>> {
        match entry {
            None => Some(None),
            Some(entry) => read(self, &entry.value).map(Some),
        }
    }
}

impl Kept<'_> {
    fn key(&self) -> Option<&str> {
        self.entry.map(|entry| entry.key.as_str())
    }
}

/// The one field of a value: a quantity in its unit, an enumeration, or another type.
fn single_field(name: Name, values: Values, not_known: Vec<Name>) -> ReadingField {
    let (value_type, unit) = match values {
        Values::Unit(unit) => (ValueType::Quantity(unit.dimension.clone()), Some(unit)),
        Values::Words(words) => (ValueType::Enum(words), None),
        Values::Typed(value_type) => (value_type, None),
    };
    ReadingField {
        name,
        value_type,
        unit,
        limit: None,
        not_known,
    }
}
