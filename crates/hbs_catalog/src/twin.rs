//! The data twin of a type file: `[twin]` with its state variables, inputs, verbs and
//! readings (sections 4.2, 4.4 and 5.3). The twin is only described here; `hbs_sim` runs it.

use hbs_schema::{Name, TreeEntry, TreeKind, TreeTable, TreeValue};
use hbs_script::Condition;

use crate::declared::{Lookup, Shape, Written};
use crate::decode::{Decoder, all};
use crate::findings::slots;
use crate::forms::Scope;
use crate::kind::CatalogKind;
use crate::model::{Twin, TwinExpr, TwinReading, TwinVar, TwinVerb};

/// The places of the keys of a twin reading table, in the order of the table of keys. The
/// group `value`, `fields` takes the place of `value`.
const WHEN_PLACE: u8 = 0;
const VALUE_GROUP_PLACE: u8 = 1;
const OTHERWISE_PLACE: u8 = 3;

impl Decoder<'_, '_> {
    /// The `twin` table.
    pub(crate) fn twin(&mut self, value: &TreeValue) -> Option<Twin> {
        let table = self.findings.table(value)?;
        let keys = slots(table, ["state", "input", "verb", "reading"]);
        self.findings.unknown_keys(&keys.unknown);
        let [state, input, verb, reading] = keys.found;
        if let (Some(state), Some(input)) = (state_table(state), state_table(input)) {
            self.apart(state, input, "상태 변수", "입력");
        }
        let state = self.vars(state);
        let inputs = self.vars(input);
        let verbs = match verb {
            None => Some(Vec::new()),
            Some(entry) => self.twin_verbs(&entry.value),
        };
        let readings = match reading {
            None => Some(Vec::new()),
            Some(entry) => self.twin_readings(&entry.value),
        };
        // The stage-1 subset has no key for the twin forms contract 24 adds (`hbs_catalog.md`
        // 16.5): each is "nothing declared".
        Some(Twin {
            state: state?,
            inputs: inputs?,
            tables: Vec::new(),
            groups: Vec::new(),
            streams: Vec::new(),
            rating: Vec::new(),
            verbs: verbs?,
            readings: readings?,
            rules: Vec::new(),
        })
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

    /// `twin.verb`: one entry per verb of the type, each with its `set` table.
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
            Some(verb) if self.refer_key(entry, declared.verbs.lookup(verb.as_str()), "동작이") => {
                declared.params(verb.as_str())
            }
            _ => Written::broken(),
        };
        let table = self.findings.table(&entry.value)?;
        let keys = slots(table, ["set"]);
        self.findings.unknown_keys(&keys.unknown);
        let [set] = keys.found;
        let set = self
            .findings
            .required(table, set, 0, "set")
            .and_then(|entry| self.findings.table(&entry.value));
        let set = set.and_then(|set| {
            let targets = set
                .entries
                .iter()
                .map(|target| {
                    let name = self.findings.key_name(target);
                    if let Some(name) = &name
                        && declared.state.lookup(name.as_str()) == Lookup::Undeclared
                    {
                        // Inputs are driven by the DUT model; a verb does not set them.
                        self.findings.report(
                            CatalogKind::TwinNameUnknown,
                            target.key_range,
                            format!("`{}`는 쌍둥이의 상태 변수가 아니다", name.as_str()),
                        );
                    }
                    let expr = self.expression(&target.value, Scope::Verb(&params));
                    Some((name?, expr?))
                })
                .collect();
            all(targets)
        });
        Some(TwinVerb {
            verb: verb?,
            set: set?,
            put: Vec::new(),
            emit: Vec::new(),
            later: Vec::new(),
        })
    }

    /// `twin.reading`: one entry per reading of the type.
    fn twin_readings(&mut self, value: &TreeValue) -> Option<Vec<TwinReading>> {
        let table = self.findings.table(value)?;
        let readings = table
            .entries
            .iter()
            .map(|entry| self.twin_reading(entry))
            .collect();
        all(readings)
    }

    fn twin_reading(&mut self, entry: &TreeEntry) -> Option<TwinReading> {
        let declared = self.declared;
        let reading = self.findings.key_name(entry);
        // The fields of a reading are looked at only under a key that names a reading.
        let shape = match &reading {
            Some(reading)
                if self.refer_key(entry, declared.readings.lookup(reading.as_str()), "읽기가") =>
            {
                declared.shape(reading.as_str())
            }
            _ => &Shape::Unknown,
        };
        let table = self.findings.table(&entry.value)?;
        let keys = slots(table, ["when", "value", "fields", "otherwise"]);
        self.findings.unknown_keys(&keys.unknown);
        let [when, value, fields, otherwise] = keys.found;

        // `value` or `fields`, exactly one; the later of two is the conflict.
        let kept = match (value, fields) {
            (None, None) => {
                self.findings
                    .missing(table, VALUE_GROUP_PLACE, "`value`, `fields` 가운데 하나");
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
            // `otherwise` is one value: `when` and `otherwise` go with `value` only.
            for entry in [when, otherwise].into_iter().flatten() {
                self.findings.conflict(entry, "fields");
            }
        } else {
            match (when, otherwise) {
                (Some(_), None) => self.findings.missing(table, OTHERWISE_PLACE, "`otherwise`"),
                (None, Some(_)) => self.findings.missing(table, WHEN_PLACE, "`when`"),
                _ => {}
            }
        }

        let when = match when {
            None => Some(Vec::new()),
            Some(entry) => self.when(&entry.value),
        };
        let value = value.map(|entry| {
            let kept_here = kept.is_some_and(|kept| kept.key == "value");
            if kept_here && matches!(shape, Shape::Fields(_)) {
                self.findings.report(
                    CatalogKind::TwinNameUnknown,
                    entry.key_range,
                    "필드가 여럿인 읽기에는 `value`를 쓸 수 없다. `fields`로 쓴다".to_owned(),
                );
            }
            self.expression(&entry.value, Scope::Reading)
        });
        let fields = fields.map(|fields| self.twin_fields(&fields.value, &entry.key, shape));
        let otherwise = match otherwise {
            None => Some(None),
            Some(entry) => self.literal(&entry.value).map(Some),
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
            otherwise: otherwise?,
        })
    }

    /// `when`: one condition or more on state variables and inputs.
    fn when(&mut self, value: &TreeValue) -> Option<Vec<Condition>> {
        let items = self.findings.array(value)?;
        if items.is_empty() {
            self.findings.empty(value.range);
            return None;
        }
        let declared = self.declared;
        let conditions = items
            .iter()
            .map(|item| {
                self.condition(item, CatalogKind::TwinNameUnknown, |name| {
                    declared.var(name)
                })
            })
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
    ) -> Option<Vec<(Name, TwinExpr)>> {
        let table = self.findings.table(value)?;
        let fields = table
            .entries
            .iter()
            .map(|field| {
                let name = self.findings.key_name(field);
                if let Some(name) = &name {
                    let lookup = match shape {
                        Shape::Fields(fields) => fields.lookup(name.as_str()),
                        Shape::Single if name.as_str() == reading => Lookup::Declared,
                        Shape::Single => Lookup::Undeclared,
                        Shape::Unknown => Lookup::Unknown,
                    };
                    if lookup == Lookup::Undeclared {
                        self.findings.report(
                            CatalogKind::TwinNameUnknown,
                            field.key_range,
                            format!("`{}`는 이 읽기의 필드가 아니다", name.as_str()),
                        );
                    }
                }
                let expr = self.expression(&field.value, Scope::Reading);
                Some((name?, expr?))
            })
            .collect();
        all(fields)
    }

    /// Whether a twin key names a declared member; `twin-name-unknown` on the key when it
    /// names none. `false` also when that is not known.
    fn refer_key(&mut self, entry: &TreeEntry, lookup: Lookup, what: &str) -> bool {
        if lookup == Lookup::Undeclared {
            self.findings.report(
                CatalogKind::TwinNameUnknown,
                entry.key_range,
                format!("`{}`는 이 타입의 {what} 아니다", entry.key),
            );
        }
        lookup == Lookup::Declared
    }
}

/// The table of a `state` or `input` entry, when it is one.
fn state_table(entry: Option<&TreeEntry>) -> Option<&TreeTable> {
    match &entry?.value.kind {
        TreeKind::Table(table) => Some(table),
        _ => None,
    }
}
