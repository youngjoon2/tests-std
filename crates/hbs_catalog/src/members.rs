//! The verbs and the readings of a type file: `[verb.<verb>]` with its parameters, and
//! `[reading.<reading>]` with its fields (section 4.2).

use hbs_schema::{Name, Nanos, Origin, TreeEntry, TreeKind, TreeTable, TreeValue, ValueType};

use crate::declared::Lookup;
use crate::decode::{Decoder, NameList, all};
use crate::findings::slots;
use crate::kind::CatalogKind;
use crate::model::{EffectDecl, Param, Reading, ReadingClass, ReadingField, Verb};

/// The keys of a reading table, in the order of the table of keys. `unit`, `values` and
/// `field` are a group of which exactly one stands.
const READING_KEYS: [&str; 6] = ["class", "origin", "poll_period", "unit", "values", "field"];

/// The place of the group `unit`, `values`, `field` among the keys of a reading table: the
/// place of its first key.
const READING_GROUP_PLACE: u8 = 3;

/// The values of a reading, as the kept key of its group declares them.
enum Values {
    Unit(hbs_schema::Unit),
    Words(Vec<Name>),
    Fields(Vec<ReadingField>),
}

impl Decoder<'_, '_> {
    /// The `verb` table: one verb per key, in file order.
    pub(crate) fn verbs(&mut self, value: &TreeValue) -> Option<Vec<Verb>> {
        let table = self.findings.table(value)?;
        let verbs = table.entries.iter().map(|entry| self.verb(entry)).collect();
        all(verbs)
    }

    fn verb(&mut self, entry: &TreeEntry) -> Option<Verb> {
        let name = self.findings.key_name(entry);
        let table = self.findings.table(&entry.value)?;
        let keys = slots(table, ["effect", "requires_fresh", "param"]);
        self.findings.unknown_keys(&keys.unknown);
        let [effect, requires_fresh, param] = keys.found;
        let effect = self
            .findings
            .required(table, effect, 0, "effect")
            .and_then(|entry| self.effect(&entry.value));
        let requires_fresh = match requires_fresh {
            None => Some(Vec::new()),
            Some(entry) => self.names(&entry.value, NameList::RequiresFresh),
        };
        let params = match param {
            None => Some(Vec::new()),
            Some(entry) => self.params(&entry.value),
        };
        Some(Verb {
            name: name?,
            // The stage-1 subset reads base verbs only, with one effect class, and none of
            // the keys contract 24 adds (`hbs_catalog.md` 16): each is "nothing declared".
            group: None,
            effect: EffectDecl::Always(effect?),
            params: params?,
            outputs: Vec::new(),
            requires_fresh: requires_fresh?,
            confirmed_by: None,
            pair: None,
            timing: None,
            typical: None,
            title: None,
            help: None,
        })
    }

    fn params(&mut self, value: &TreeValue) -> Option<Vec<Param>> {
        let table = self.findings.table(value)?;
        let params = table
            .entries
            .iter()
            .map(|entry| self.param(entry))
            .collect();
        all(params)
    }

    fn param(&mut self, entry: &TreeEntry) -> Option<Param> {
        let name = self.findings.key_name(entry);
        let table = self.findings.table(&entry.value)?;
        let keys = slots(table, ["type", "limit"]);
        self.findings.unknown_keys(&keys.unknown);
        let [value_type, limit] = keys.found;
        let value_type = self
            .findings
            .required(table, value_type, 0, "type")
            .and_then(|entry| self.param_type(&entry.value));
        let limit = self.optional_limit(limit);
        Some(Param {
            name: name?,
            value_type: value_type?,
            limit: limit?,
            // Stage 1 has no key that declares a default: every parameter is required.
            required: true,
            default: None,
            primary: false,
            range: None,
            filter: None,
            help: None,
        })
    }

    /// An optional `limit`: `Some(None)` when it is absent.
    fn optional_limit(&mut self, entry: Option<&TreeEntry>) -> Option<Option<Name>> {
        let Some(entry) = entry else {
            return Some(None);
        };
        let limit = self.findings.value_name(&entry.value)?;
        if self.declared.limit_kinds.lookup(limit.as_str()) == Lookup::Undeclared {
            self.findings.report(
                CatalogKind::LimitKindUndeclared,
                entry.value.range,
                format!(
                    "한계 종류 `{}`는 `limit_kinds`에 선언되지 않았다",
                    limit.as_str()
                ),
            );
        }
        Some(Some(limit))
    }

    /// The `reading` table: one reading per key, in file order.
    pub(crate) fn readings(&mut self, value: &TreeValue) -> Option<Vec<Reading>> {
        let table = self.findings.table(value)?;
        let readings = table
            .entries
            .iter()
            .map(|entry| self.reading(entry))
            .collect();
        all(readings)
    }

    fn reading(&mut self, entry: &TreeEntry) -> Option<Reading> {
        let name = self.findings.key_name(entry);
        let table = self.findings.table(&entry.value)?;
        let keys = slots(table, READING_KEYS);
        let [class, origin, poll_period, unit, values, field] = keys.found;
        if let Some(class) = class
            && let TreeKind::Text(text) = &class.value.kind
            && text == "event"
        {
            // An event (design 2) is outside the stage-1 subset; the rest of its table is
            // not read.
            self.findings.report(
                CatalogKind::NotSupportedYet,
                class.value.range,
                "사건 읽기 `event`는 1단계 부분집합 밖이다".to_owned(),
            );
            return None;
        }
        self.findings.unknown_keys(&keys.unknown);
        let class = self
            .findings
            .required(table, class, 0, "class")
            .and_then(|entry| self.reading_class(&entry.value));
        let origin = self
            .findings
            .required(table, origin, 1, "origin")
            .and_then(|entry| self.origin(&entry.value));
        let poll_period = self
            .findings
            .required(table, poll_period, 2, "poll_period")
            .and_then(|entry| self.period(&entry.value));
        let values = self.reading_values(table, unit, values, field);
        let name = name?;
        let fields = match values? {
            Values::Unit(unit) => vec![ReadingField {
                name: name.clone(),
                value_type: ValueType::Quantity(unit.dimension.clone()),
                unit: Some(unit),
                limit: None,
                not_known: Vec::new(),
            }],
            Values::Words(words) => vec![ReadingField {
                name: name.clone(),
                value_type: ValueType::Enum(words),
                unit: None,
                limit: None,
                not_known: Vec::new(),
            }],
            Values::Fields(fields) => fields,
        };
        Some(Reading {
            name,
            group: None,
            class: class?,
            origin: origin?,
            fields,
            default_field: None,
            params: Vec::new(),
            poll_period: Some(poll_period?),
            derived: None,
            title: None,
            help: None,
        })
    }

    /// The group `unit`, `values`, `field`: exactly one. The first written is kept; each later
    /// one is `key-conflict`, and its value is still read.
    fn reading_values(
        &mut self,
        table: &TreeTable,
        unit: Option<&TreeEntry>,
        values: Option<&TreeEntry>,
        field: Option<&TreeEntry>,
    ) -> Option<Values> {
        let mut written: Vec<&TreeEntry> = [unit, values, field].into_iter().flatten().collect();
        written.sort_by_key(|entry| entry.key_range.start);
        let Some(kept) = written.first().copied() else {
            self.findings.missing(
                table,
                READING_GROUP_PLACE,
                "`unit`, `values`, `field` 가운데 하나",
            );
            return None;
        };
        for later in &written[1..] {
            self.findings.conflict(later, &kept.key);
        }
        let unit = unit.map(|entry| self.unit(&entry.value).map(Values::Unit));
        let values =
            values.map(|entry| self.names(&entry.value, NameList::Words).map(Values::Words));
        let field = field.map(|entry| self.fields(&entry.value).map(Values::Fields));
        match kept.key.as_str() {
            "unit" => unit.flatten(),
            "values" => values.flatten(),
            _ => field.flatten(),
        }
    }

    /// A `unit` of a reading or a field: a symbol of the unit table.
    fn unit(&mut self, value: &TreeValue) -> Option<hbs_schema::Unit> {
        let symbol = self.findings.text(value)?;
        let unit = self.units.lookup(symbol).cloned();
        if unit.is_none() {
            self.findings.report(
                CatalogKind::UnitUnknown,
                value.range,
                format!("단위 표에 없는 철자다: `{symbol}`"),
            );
        }
        unit
    }

    /// The `field` table: one field or more, one per key, in file order.
    fn fields(&mut self, value: &TreeValue) -> Option<Vec<ReadingField>> {
        let table = self.findings.table(value)?;
        if table.entries.is_empty() {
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
        let keys = slots(table, ["unit", "limit"]);
        self.findings.unknown_keys(&keys.unknown);
        let [unit, limit] = keys.found;
        let unit = self
            .findings
            .required(table, unit, 0, "unit")
            .and_then(|entry| self.unit(&entry.value));
        let limit = self.optional_limit(limit);
        let unit = unit?;
        Some(ReadingField {
            name: name?,
            value_type: ValueType::Quantity(unit.dimension.clone()),
            unit: Some(unit),
            limit: limit?,
            not_known: Vec::new(),
        })
    }

    /// `class`: `level`. `event` is caught before (it stops the table).
    fn reading_class(&mut self, value: &TreeValue) -> Option<ReadingClass> {
        let text = self.findings.text(value)?;
        if text == "level" {
            return Some(ReadingClass::Level);
        }
        self.findings.report(
            CatalogKind::ValueType,
            value.range,
            format!("읽기 등급 낱말이 아니다: `{text}`. 1단계의 낱말은 `level`이다"),
        );
        None
    }

    /// `origin`: a spelling of the product's origins.
    fn origin(&mut self, value: &TreeValue) -> Option<Origin> {
        let text = self.findings.text(value)?;
        let origin = Origin::parse(text);
        if origin.is_none() {
            self.findings.report(
                CatalogKind::OriginUnknown,
                value.range,
                format!("제품에 없는 출처 철자다: `{text}`"),
            );
        }
        origin
    }

    /// `poll_period`: a duration above zero in whole nanoseconds.
    fn period(&mut self, value: &TreeValue) -> Option<Nanos> {
        let text = self.findings.text(value)?;
        self.duration(text, value.range)
    }
}
