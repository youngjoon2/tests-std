//! The data twin of a type file: `twin = "none"`, or `[twin]` with its state variables,
//! inputs, tables, groups, streams, ratings, verbs, readings and rules (sections 4.2, 4.4,
//! 5.3, 16.5 and 16.6). The twin is only described here; `hbs_sim` runs it.

use crate::findings::wording;
use hbs_schema::{Name, Quantity, Rating, TreeEntry, TreeKind, TreeTable, TreeValue, Value};
use hbs_script::Condition;

use crate::declared::{Lookup, Shape, Written};
use crate::decode::{Decoder, all};
use crate::findings::slots;
use crate::forms::{Params, Place, TypePlace};
use crate::kind::CatalogKind;
use crate::model::{
    Twin, TwinCase, TwinEmit, TwinExpr, TwinLater, TwinPut, TwinReading, TwinRule, TwinTable,
    TwinVar, TwinVerb,
};

/// The keys of the twin table.
const TWIN_KEYS: [&str; 10] = [
    "state", "input", "verb", "reading", "table", "groups", "streams", "rating", "rule", "session",
];

/// The places of the keys of a twin reading table, in the order of the table of keys. The
/// group `value`, `fields` takes the place of `value`.
const WHEN_PLACE: u8 = 0;
const VALUE_GROUP_PLACE: u8 = 1;
const OTHERWISE_PLACE: u8 = 3;

impl Decoder<'_, '_> {
    /// `twin`: `"none"`, or the twin table. `Some(None)` is `twin = "none"`.
    pub(crate) fn twin(&mut self, value: &TreeValue) -> Option<Option<Twin>> {
        let table = match &value.kind {
            TreeKind::Text(text) if text == "none" => return Some(None),
            TreeKind::Table(table) => table,
            other => {
                self.findings.report(
                    CatalogKind::ValueType,
                    value.range,
                    wording!(
                        |lang| "Expected a twin table or \"none\", found {}.",
                        "이 자리는 쌍둥이 표나 `\"none\"`을 받는다. 쓴 값: {}",
                        crate::findings::written(other, lang)
                    ),
                );
                return None;
            }
        };
        let keys = slots(table, TWIN_KEYS);
        self.findings.unknown_keys(&keys.unknown);
        let [
            state,
            input,
            verb,
            reading,
            tables,
            groups,
            streams,
            rating,
            rule,
            session,
        ] = keys.found;
        if let (Some(state), Some(input)) = (table_of(state), table_of(input)) {
            self.apart(
                state,
                input,
                wording!("state variable", "상태 변수"),
                wording!("input", "입력"),
            );
        }
        let state = self.vars(state);
        let inputs = self.vars(input);
        let tables = match tables {
            None => Some(Vec::new()),
            Some(entry) => self.twin_tables(&entry.value),
        };
        self.twin_vars = [&state, &inputs]
            .into_iter()
            .flatten()
            .flatten()
            .cloned()
            .collect();
        self.twin_tables = tables.clone().unwrap_or_default();
        let declared = self.declared;
        let groups = self.optional(groups, |decoder, value| {
            decoder.names(value, false, |name| {
                (declared.groups.lookup(name) == Lookup::Undeclared).then(|| {
                    (
                        CatalogKind::TwinNameUnknown,
                        wording!(
                            "Unknown group of this type: {name}",
                            "이 타입의 그룹이 아니다: `{name}`"
                        ),
                    )
                })
            })
        });
        let streams = self.optional(streams, |decoder, value| {
            decoder.names(value, false, |name| {
                (declared.streams.lookup(name) == Lookup::Undeclared).then(|| {
                    (
                        CatalogKind::TwinNameUnknown,
                        wording!(
                            "Unknown stream of this type: {name}",
                            "이 타입의 스트림이 아니다: `{name}`"
                        ),
                    )
                })
            })
        });
        let rating = match rating {
            None => Some(Vec::new()),
            Some(entry) => self.ratings(&entry.value),
        };
        let verbs = match verb {
            None => Some(Vec::new()),
            Some(entry) => self.twin_verbs(&entry.value),
        };
        let readings = match reading {
            None => Some(Vec::new()),
            Some(entry) => self.twin_readings(&entry.value),
        };
        let rules = match rule {
            None => Some(Vec::new()),
            Some(entry) => self.rules(&entry.value),
        };
        let sessions = match session {
            None => Some(()),
            Some(entry) => self.twin_sessions(&entry.value),
        };
        sessions?;
        Some(Some(Twin {
            state: state?,
            inputs: inputs?,
            tables: tables?,
            groups: groups?.unwrap_or_default(),
            streams: streams?.unwrap_or_default(),
            rating: rating?,
            verbs: verbs?,
            readings: readings?,
            rules: rules?,
        }))
    }

    /// `state` or `input`: a literal per name. Absent is none.
    fn vars(&mut self, entry: Option<&TreeEntry>) -> Option<Vec<TwinVar>> {
        let Some(entry) = entry else {
            return Some(Vec::new());
        };
        let table = self.findings.table(&entry.value)?;
        let vars = table
            .entries
            .iter()
            .map(|var| {
                let name = self.findings.key_name(var);
                let initial = self.literal(&var.value);
                Some(TwinVar {
                    name: name?,
                    initial: initial?,
                })
            })
            .collect();
        all(vars)
    }

    /// `[twin.table.<t>]`: `key` and `value`, each a type word.
    fn twin_tables(&mut self, value: &TreeValue) -> Option<Vec<TwinTable>> {
        let table = self.findings.table(value)?;
        let tables = table
            .entries
            .iter()
            .map(|entry| {
                let name = self.findings.key_name(entry);
                let inner = self.findings.table(&entry.value)?;
                let keys = slots(inner, ["key", "value"]);
                self.findings.unknown_keys(&keys.unknown);
                let [key, value] = keys.found;
                let key = self
                    .findings
                    .required(inner, key, 0, "key")
                    .and_then(|entry| self.type_word(&entry.value, TypePlace::Any));
                let value = self
                    .findings
                    .required(inner, value, 1, "value")
                    .and_then(|entry| self.type_word(&entry.value, TypePlace::Any));
                Some(TwinTable {
                    name: name?,
                    key: key?,
                    value: value?,
                })
            })
            .collect();
        all(tables)
    }

    /// `[twin.rating.<kind>]`: a limit kind of `limit_kinds`, with `max` and an optional `min`,
    /// each a quantity.
    fn ratings(&mut self, value: &TreeValue) -> Option<Vec<Rating>> {
        let table = self.findings.table(value)?;
        let declared = self.declared;
        let ratings = table
            .entries
            .iter()
            .map(|entry| {
                let kind = self.findings.key_name(entry);
                if kind.is_some() && declared.limit_kinds.lookup(&entry.key) == Lookup::Undeclared {
                    self.findings.report(
                        CatalogKind::LimitKindUndeclared,
                        entry.key_range,
                        wording!(
                            "Undeclared limit kind in limit_kinds: {}",
                            "한계 종류가 `limit_kinds`에 선언되지 않았다: `{}`",
                            entry.key
                        ),
                    );
                }
                let inner = self.findings.table(&entry.value)?;
                let keys = slots(inner, ["min", "max"]);
                self.findings.unknown_keys(&keys.unknown);
                let [min, max] = keys.found;
                let min = self.optional(min, |decoder, value| decoder.rated(value));
                let max = self
                    .findings
                    .required(inner, max, 1, "max")
                    .and_then(|entry| self.rated(&entry.value));
                Some(Rating {
                    kind: kind?,
                    min: min?,
                    max: max?,
                })
            })
            .collect();
        all(ratings)
    }

    /// One end of a rating: a quantity literal.
    fn rated(&mut self, value: &TreeValue) -> Option<Quantity> {
        match self.literal(value)? {
            Value::Quantity(quantity) => Some(quantity),
            _ => {
                self.findings.report(
                    CatalogKind::ValueType,
                    value.range,
                    wording!("Rating endpoints must be quantities.", "정격의 끝은 양이다"),
                );
                None
            }
        }
    }

    /// `twin.verb`: one entry per verb of the type.
    fn twin_verbs(&mut self, value: &TreeValue) -> Option<Vec<TwinVerb>> {
        let table = self.findings.table(value)?;
        let verbs = table
            .entries
            .iter()
            .map(|entry| self.twin_verb(entry))
            .collect();
        all(verbs)
    }

    fn twin_verb(&mut self, entry: &TreeEntry) -> Option<TwinVerb> {
        let declared = self.declared;
        let verb = self.findings.key_name(entry);
        // The parameters `{p}` may name are those of a declared verb only: under a key that
        // names no verb they are not looked at.
        let params = match &verb {
            Some(verb)
                if self.refer_key(
                    entry,
                    declared.verbs.lookup(verb.as_str()),
                    wording!("action", "동작이"),
                ) =>
            {
                // A `secret` parameter is no name of an expression: the simulation does not know
                // a secret's value (ADR 0062 decision 8).
                declared.twin_params(verb.as_str())
            }
            _ => Written::broken(),
        };
        let table = self.findings.table(&entry.value)?;
        let keys = slots(table, ["set", "put", "emit", "later"]);
        self.findings.unknown_keys(&keys.unknown);
        let [set, put, emit, later] = keys.found;
        let set = self
            .findings
            .required(table, set, 0, "set")
            .and_then(|entry| self.sets(&entry.value, Params::Of(&params)));
        let put = match put {
            None => Some(Vec::new()),
            Some(entry) => self.puts(&entry.value, Params::Of(&params)),
        };
        let emit = match emit {
            None => Some(Vec::new()),
            Some(entry) => self.emits(&entry.value, Params::Of(&params)),
        };
        let later = match later {
            None => Some(Vec::new()),
            Some(entry) => self.laters(&entry.value, Params::Of(&params)),
        };
        Some(TwinVerb {
            verb: verb?,
            set: set?,
            put: put?,
            emit: emit?,
            later: later?,
        })
    }

    /// A `set` table: a state variable per key and its expression. Inputs are driven by the
    /// DUT model; nothing of the twin sets them.
    pub(crate) fn sets(
        &mut self,
        value: &TreeValue,
        params: Params<'_, '_>,
    ) -> Option<Vec<(Name, TwinExpr)>> {
        let declared = self.declared;
        let table = self.findings.table(value)?;
        let targets = table
            .entries
            .iter()
            .map(|target| {
                let name = self.findings.key_name(target);
                if let Some(name) = &name
                    && declared.state.lookup(name.as_str()) == Lookup::Undeclared
                {
                    self.findings.report(
                        CatalogKind::TwinNameUnknown,
                        target.key_range,
                        wording!(
                            "Unknown twin state variable: {}",
                            "쌍둥이의 상태 변수가 아니다: `{}`",
                            name.as_str()
                        ),
                    );
                }
                let expr = self.expression(&target.value, params);
                Some((name?, expr?))
            })
            .collect();
        all(targets)
    }

    /// `put`: an array of `{ table, key, value }`.
    fn puts(&mut self, value: &TreeValue, params: Params<'_, '_>) -> Option<Vec<TwinPut>> {
        let declared = self.declared;
        let items = self.findings.array(value)?;
        let puts = items
            .iter()
            .map(|item| {
                let table = self.findings.table(item)?;
                let keys = slots(table, ["table", "key", "value"]);
                self.findings.unknown_keys(&keys.unknown);
                let [name, key, value] = keys.found;
                let name = self
                    .findings
                    .required(table, name, 0, "table")
                    .and_then(|entry| {
                        let name = self.findings.value_name(&entry.value)?;
                        if declared.tables.lookup(name.as_str()) == Lookup::Undeclared {
                            self.findings.report(
                                CatalogKind::TwinNameUnknown,
                                entry.value.range,
                                wording!(
                                    "{} does not name a twin table.",
                                    "쌍둥이의 표가 아니다: `{}`",
                                    name.as_str()
                                ),
                            );
                        }
                        Some(name)
                    });
                let key = self
                    .findings
                    .required(table, key, 1, "key")
                    .and_then(|entry| self.expression(&entry.value, params));
                let value = self
                    .findings
                    .required(table, value, 2, "value")
                    .and_then(|entry| self.expression(&entry.value, params));
                Some(TwinPut {
                    table: name?,
                    key: key?,
                    value: value?,
                })
            })
            .collect();
        all(puts)
    }

    /// `emit`: an event reading of the type per key; a string is the expression of its
    /// default field (its one field when it has one), a table an expression per field.
    pub(crate) fn emits(
        &mut self,
        value: &TreeValue,
        params: Params<'_, '_>,
    ) -> Option<Vec<TwinEmit>> {
        let declared = self.declared;
        let table = self.findings.table(value)?;
        let emits = table
            .entries
            .iter()
            .map(|entry| {
                let reading = self.findings.key_name(entry);
                let resolved = reading.is_some()
                    && self.refer_key(
                        entry,
                        declared.emitted(&entry.key),
                        wording!("event reading", "사건 읽기가"),
                    );
                let shape = if resolved {
                    declared.shape(&entry.key)
                } else {
                    &Shape::Unknown
                };
                let fields = match &entry.value.kind {
                    TreeKind::Table(fields) => {
                        let fields = fields
                            .entries
                            .iter()
                            .map(|field| {
                                let name = self.findings.key_name(field);
                                if name.is_some()
                                    && shape.field(&entry.key, &field.key) == Lookup::Undeclared
                                {
                                    self.findings.report(
                                        CatalogKind::TwinNameUnknown,
                                        field.key_range,
                                        wording!(
                                            "Unknown field of this event: {}",
                                            "이 사건의 필드가 아니다: `{}`",
                                            field.key
                                        ),
                                    );
                                }
                                let expr = self.field_expression(
                                    &field.value,
                                    params,
                                    &entry.key,
                                    &field.key,
                                );
                                Some((name?, expr?))
                            })
                            .collect();
                        all(fields)
                    }
                    _ => {
                        // The default field: the one field, or `default_field` (whose own
                        // findings are its reading's).
                        let field = shape.only_field(&entry.key).or_else(|| {
                            declared
                                .reading(&entry.key)
                                .and_then(|reading| reading.default_field)
                        });
                        let expr = self.field_expression(
                            &entry.value,
                            params,
                            &entry.key,
                            field.unwrap_or_default(),
                        );
                        match (expr, field.and_then(Name::new)) {
                            (Some(expr), Some(field)) => Some(vec![(field, expr)]),
                            _ => None,
                        }
                    }
                };
                Some(TwinEmit {
                    reading: reading?,
                    fields: fields?,
                })
            })
            .collect();
        all(emits)
    }

    /// `later`: an array of `{ after, set, emit }`.
    fn laters(&mut self, value: &TreeValue, params: Params<'_, '_>) -> Option<Vec<TwinLater>> {
        let items = self.findings.array(value)?;
        let laters = items
            .iter()
            .map(|item| {
                let table = self.findings.table(item)?;
                let keys = slots(table, ["after", "set", "emit"]);
                self.findings.unknown_keys(&keys.unknown);
                let [after, set, emit] = keys.found;
                let after = self
                    .findings
                    .required(table, after, 0, "after")
                    .and_then(|entry| self.expression(&entry.value, params));
                let set = match set {
                    None => Some(Vec::new()),
                    Some(entry) => self.sets(&entry.value, params),
                };
                let emit = match emit {
                    None => Some(Vec::new()),
                    Some(entry) => self.emits(&entry.value, params),
                };
                Some(TwinLater {
                    after: after?,
                    set: set?,
                    emit: emit?,
                })
            })
            .collect();
        all(laters)
    }

    /// `[[twin.rule]]`: `when` (one condition or more) and `set` or `emit` or both.
    fn rules(&mut self, value: &TreeValue) -> Option<Vec<TwinRule>> {
        let items = self.findings.array(value)?;
        let rules = items
            .iter()
            .map(|item| {
                let table = self.findings.table(item)?;
                let keys = slots(table, ["when", "set", "emit"]);
                self.findings.unknown_keys(&keys.unknown);
                let [when, set, emit] = keys.found;
                let when = self
                    .findings
                    .required(table, when, 0, "when")
                    .and_then(|entry| self.when(&entry.value));
                if set.is_none() && emit.is_none() {
                    self.findings.missing(
                        table,
                        1,
                        wording!(
                            "at least one of set or emit",
                            "`set`, `emit` 가운데 하나 이상"
                        ),
                    );
                }
                let set = match set {
                    None => Some(Vec::new()),
                    Some(entry) => self.sets(&entry.value, Params::None),
                };
                let emit = match emit {
                    None => Some(Vec::new()),
                    Some(entry) => self.emits(&entry.value, Params::None),
                };
                Some(TwinRule {
                    when: when?,
                    set: set?,
                    emit: emit?,
                })
            })
            .collect();
        all(rules)
    }

    /// `twin.reading`: one entry per reading of the type.
    /// The entry of an aggregate reading is its primitives (contract change P3-C1): it goes to the
    /// declarations, not to the twin's readings.
    fn twin_readings(&mut self, value: &TreeValue) -> Option<Vec<TwinReading>> {
        let table = self.findings.table(value)?;
        let declared = self.declared;
        let readings: Vec<Option<Option<TwinReading>>> = table
            .entries
            .iter()
            .map(|entry| {
                if crate::session_decl::is_aggregate(declared, entry) {
                    self.twin_aggregate(entry).map(|()| None)
                } else {
                    self.twin_reading(entry).map(Some)
                }
            })
            .collect();
        all(readings).map(|readings| readings.into_iter().flatten().collect())
    }

    fn twin_reading(&mut self, entry: &TreeEntry) -> Option<TwinReading> {
        let declared = self.declared;
        let reading = self.findings.key_name(entry);
        // The fields and the parameters of a reading are looked at only under a key that
        // names a reading.
        let (shape, params) = match &reading {
            Some(reading)
                if self.refer_key(
                    entry,
                    declared.readings.lookup(reading.as_str()),
                    wording!("reading", "읽기가"),
                ) =>
            {
                (
                    declared.shape(reading.as_str()),
                    declared.reading_params(reading.as_str()),
                )
            }
            _ => (&Shape::Unknown, Written::broken()),
        };
        let table = self.findings.table(&entry.value)?;
        let keys = slots(table, ["when", "value", "fields", "otherwise", "case"]);
        self.findings.unknown_keys(&keys.unknown);
        let [when, value, fields, otherwise, case] = keys.found;

        // `value` or `fields`, exactly one; the later of two is the conflict.
        let kept = match (value, fields) {
            (None, None) => {
                self.findings.missing(
                    table,
                    VALUE_GROUP_PLACE,
                    wording!("one of value or fields", "`value`, `fields` 가운데 하나"),
                );
                None
            }
            (Some(value), Some(fields)) => {
                let (kept, later) = if value.key_range.start < fields.key_range.start {
                    (value, fields)
                } else {
                    (fields, value)
                };
                self.findings.conflict(later, &kept.key);
                Some(kept)
            }
            (Some(one), None) | (None, Some(one)) => Some(one),
        };
        let with_fields = kept.is_some_and(|kept| kept.key == "fields");
        if with_fields {
            // `otherwise` is one value: `when`, `case` and `otherwise` go with `value` only.
            for entry in [when, otherwise, case].into_iter().flatten() {
                self.findings.conflict(entry, "fields");
            }
        } else {
            // `when` and `otherwise` come together, and a `case` takes both (section 16.6.1).
            let paired = when.is_some() || otherwise.is_some() || case.is_some();
            if paired && otherwise.is_none() {
                self.findings.missing(
                    table,
                    OTHERWISE_PLACE,
                    wording!("`otherwise`", "`otherwise`"),
                );
            }
            if paired && when.is_none() {
                self.findings
                    .missing(table, WHEN_PLACE, wording!("`when`", "`when`"));
            }
        }

        let when = match when {
            None => Some(Vec::new()),
            Some(entry) => self.when(&entry.value),
        };
        let value = value.map(|written| {
            let kept_here = kept.is_some_and(|kept| kept.key == "value");
            if kept_here && matches!(shape, Shape::Fields(_)) {
                self.findings.report(
                    CatalogKind::TwinNameUnknown,
                    written.key_range,
                    wording!(
                        "For a reading with multiple fields, use fields.",
                        "필드가 여럿인 읽기에는 `value`를 쓸 수 없다. `fields`로 쓴다"
                    ),
                );
            }
            // The field of a single-valued reading has the reading's name (section 3), so a
            // word of its enumeration is that word (section 16.6, "열거 필드의 낱말").
            self.field_expression(&written.value, Params::Of(&params), &entry.key, &entry.key)
        });
        let fields =
            fields.map(|fields| self.twin_fields(&fields.value, &entry.key, shape, &params));
        let otherwise = match otherwise {
            None => Some(None),
            Some(entry) => self.literal(&entry.value).map(Some),
        };
        // A `case` beside `fields` has its conflict and is not read further.
        let cases = match case {
            Some(case) if !with_fields => self.cases(&case.value, &entry.key, &params),
            _ => Some(Vec::new()),
        };

        let reading = reading?;
        let values = match (kept?.key.as_str(), value, fields) {
            ("value", Some(Some(expr)), _) => vec![(reading.clone(), expr)],
            ("fields", _, Some(Some(fields))) => fields,
            _ => return None,
        };
        Some(TwinReading {
            reading,
            when: when?,
            values,
            cases: cases?,
            otherwise: otherwise?,
        })
    }

    /// `case` (package FX-TWIN, section 16.6.1): an array of one table or more, in file order,
    /// each with `when` (one condition or more on state variables and inputs) and an optional
    /// `value`, the expression of the reading's one field in that case. A case without `value`
    /// is one in which the twin does not know the value.
    fn cases(
        &mut self,
        value: &TreeValue,
        reading: &str,
        params: &Written<'_>,
    ) -> Option<Vec<TwinCase>> {
        let items = self.findings.array(value)?;
        if items.is_empty() {
            self.findings.empty(value.range);
            return None;
        }
        let cases = items
            .iter()
            .map(|item| {
                let table = self.findings.table(item)?;
                let keys = slots(table, ["when", "value"]);
                self.findings.unknown_keys(&keys.unknown);
                let [when, written] = keys.found;
                let when = self
                    .findings
                    .required(table, when, 0, "when")
                    .and_then(|entry| self.when(&entry.value));
                // The field of a single-valued reading has the reading's name, as for the
                // entry's own `value`.
                let value = match written {
                    None => Some(None),
                    Some(written) => self
                        .field_expression(&written.value, Params::Of(params), reading, reading)
                        .map(Some),
                };
                Some(TwinCase {
                    when: when?,
                    value: value?,
                })
            })
            .collect();
        all(cases)
    }

    /// `when`: one condition or more on state variables and inputs.
    fn when(&mut self, value: &TreeValue) -> Option<Vec<Condition>> {
        let items = self.findings.array(value)?;
        if items.is_empty() {
            self.findings.empty(value.range);
            return None;
        }
        let conditions = items
            .iter()
            .map(|item| self.condition(item, Place::Twin))
            .collect();
        all(conditions)
    }

    /// `fields`: an expression per field of the reading. A reading without field tables has
    /// one field, its own name.
    fn twin_fields(
        &mut self,
        value: &TreeValue,
        reading: &str,
        shape: &Shape<'_>,
        params: &Written<'_>,
    ) -> Option<Vec<(Name, TwinExpr)>> {
        let table = self.findings.table(value)?;
        let fields = table
            .entries
            .iter()
            .map(|field| {
                let name = self.findings.key_name(field);
                if name.is_some() && shape.field(reading, &field.key) == Lookup::Undeclared {
                    self.findings.report(
                        CatalogKind::TwinNameUnknown,
                        field.key_range,
                        wording!(
                            "Unknown field of this reading: {}",
                            "이 읽기의 필드가 아니다: `{}`",
                            field.key
                        ),
                    );
                }
                let expr =
                    self.field_expression(&field.value, Params::Of(params), reading, &field.key);
                Some((name?, expr?))
            })
            .collect();
        all(fields)
    }

    /// Whether a twin key names a declared member; `twin-name-unknown` on the key when it
    /// names none. `false` also when that is not known.
    pub(crate) fn refer_key(
        &mut self,
        entry: &TreeEntry,
        lookup: Lookup,
        what: crate::findings::Wording,
    ) -> bool {
        if lookup == Lookup::Undeclared {
            self.findings.report(
                CatalogKind::TwinNameUnknown,
                entry.key_range,
                wording!(
                    |lang| "{0} is not a declared {1} of this type.",
                    "이 타입의 {1} 아니다: `{0}`",
                    entry.key,
                    what.text(lang)
                ),
            );
        }
        lookup == Lookup::Declared
    }
}

/// The table of a `state` or `input` entry, when it is one.
fn table_of(entry: Option<&TreeEntry>) -> Option<&TreeTable> {
    match &entry?.value.kind {
        TreeKind::Table(table) => Some(table),
        _ => None,
    }
}
