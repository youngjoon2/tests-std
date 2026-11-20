//! The type decoder: a ranged tree of one type file to a [`DeviceType`] and the findings
//! (contract 17, sections 4 and 5).
//!
//! The tree is read from the root by the tables of section 4.2, every table to its end, and
//! every finding is kept. Two parts are not read: what is below `group`, and the rest of a
//! reading table whose class is `event`. A value is built only when nothing was found.
//!
//! This is the stage-1 body. The keys contract 24 adds keep their stage-1 answers here
//! (`not-supported-yet` or `key-unknown`) until the wave package of this crate decodes them
//! (S2-C plan W-1, W-2 (a); `hbs_catalog.md` 16).

use hbs_schema::{Decoded, Name, Tree, TreeEntry, TreeKind, TreeTable, TreeValue, UnitTable};

use crate::declared::{Declared, Lookup, Shape};
use crate::findings::{Findings, slots, written};
use crate::kind::CatalogKind;
use crate::model::{DeviceType, SafeDecl, SafeState};

/// Decodes the tree of one type file. `value` is `None` when any diagnostic is reported:
/// a file outside the stage-1 subset is never decoded with the unknown part ignored.
/// Every diagnostic carries a byte range of the file the tree was read from.
pub fn decode_type(tree: &Tree, units: &UnitTable) -> Decoded<DeviceType> {
    let declared = Declared::of(&tree.root);
    let mut decoder = Decoder {
        units,
        declared: &declared,
        findings: Findings::default(),
    };
    let value = decoder.root(&tree.root);
    let diagnostics = decoder.findings.into_diagnostics();
    Decoded {
        value: value.filter(|_| diagnostics.is_empty()),
        diagnostics,
    }
}

/// One decode in progress: what the file declares, the unit table, and what was found.
pub(crate) struct Decoder<'d, 't> {
    pub(crate) units: &'d UnitTable,
    pub(crate) declared: &'d Declared<'t>,
    pub(crate) findings: Findings,
}

/// The keys of the root table, in the order of the table of keys.
const ROOT_KEYS: [&str; 9] = [
    "schema",
    "type",
    "per_channel",
    "safe",
    "limit_kinds",
    "verb",
    "reading",
    "twin",
    "group",
];

/// The one format version of the type file.
const SCHEMA: i128 = 1;

impl Decoder<'_, '_> {
    fn root(&mut self, root: &TreeTable) -> Option<DeviceType> {
        let keys = slots(root, ROOT_KEYS);
        self.findings.unknown_keys(&keys.unknown);
        let [
            schema,
            type_id,
            per_channel,
            safe,
            limit_kinds,
            verb,
            reading,
            twin,
            group,
        ] = keys.found;

        if let Some(schema) = schema {
            self.schema(&schema.value);
        }
        let id = self
            .findings
            .required(root, type_id, 1, "type")
            .and_then(|entry| self.type_id(&entry.value));
        let per_channel = self
            .findings
            .required(root, per_channel, 2, "per_channel")
            .and_then(|entry| self.per_channel(&entry.value));
        let safe = self
            .findings
            .required(root, safe, 3, "safe")
            .and_then(|entry| self.safe(&entry.value));
        let limit_kinds = match limit_kinds {
            None => Some(Vec::new()),
            Some(entry) => self.names(&entry.value, NameList::LimitKinds),
        };
        let verbs = match verb {
            None => Some(Vec::new()),
            Some(entry) => self.verbs(&entry.value),
        };
        let readings = match reading {
            None => Some(Vec::new()),
            Some(entry) => self.readings(&entry.value),
        };
        self.verbs_and_readings_apart(verb, reading);
        let twin = self
            .findings
            .required(root, twin, 7, "twin")
            .and_then(|entry| self.twin(&entry.value));
        if let Some(group) = group {
            // A capability group (design 3) is outside the stage-1 subset; nothing below it
            // is read.
            self.findings.report(
                CatalogKind::NotSupportedYet,
                group.key_range,
                "능력 그룹 `group`은 1단계 부분집합 밖이다".to_owned(),
            );
        }

        // The stage-1 subset reads one fixed safe state, base members only, a twin table, and
        // none of the keys contract 24 adds (`hbs_catalog.md` 16): each is "nothing declared".
        Some(DeviceType {
            id: id?,
            title: None,
            help: None,
            per_channel: per_channel?,
            safe: SafeDecl::Fixed(safe?),
            limit_kinds: limit_kinds?,
            groups: Vec::new(),
            verbs: verbs?,
            readings: readings?,
            streams: Vec::new(),
            units: Vec::new(),
            twin: Some(twin?),
        })
    }

    /// `schema`: an integer, and the one version is 1.
    fn schema(&mut self, value: &TreeValue) {
        match &value.kind {
            TreeKind::Integer(SCHEMA) => {}
            TreeKind::Integer(other) => self.findings.report(
                CatalogKind::SchemaUnknown,
                value.range,
                format!("이 판이 모르는 형식 판이다: `{other}`. 아는 판은 1이다"),
            ),
            other => self.findings.report(
                CatalogKind::ValueType,
                value.range,
                format!("이 자리는 정수를 받는다. 쓴 값: {}", written(other)),
            ),
        }
    }

    /// `per_channel`: a boolean. Every other value is a form of a later contract.
    fn per_channel(&mut self, value: &TreeValue) -> Option<bool> {
        match &value.kind {
            TreeKind::Bool(per_channel) => Some(*per_channel),
            other => {
                self.findings.report(
                    CatalogKind::NotSupportedYet,
                    value.range,
                    format!(
                        "참거짓이 아닌 `per_channel`은 1단계 부분집합 밖이다. 쓴 값: {}",
                        written(other)
                    ),
                );
                None
            }
        }
    }

    /// The safe table: the verb that reaches the safe state and the condition that confirms
    /// it.
    fn safe(&mut self, value: &TreeValue) -> Option<SafeState> {
        let table = self.findings.table(value)?;
        let keys = slots(table, ["verb", "confirm"]);
        self.findings.unknown_keys(&keys.unknown);
        let [verb, confirm] = keys.found;
        let verb = self
            .findings
            .required(table, verb, 0, "verb")
            .and_then(|entry| self.safe_verb(&entry.value));
        let confirm = self
            .findings
            .required(table, confirm, 1, "confirm")
            .and_then(|entry| self.safe_confirm(&entry.value));
        Some(SafeState {
            verb: verb?,
            confirm: confirm?,
        })
    }

    fn safe_verb(&mut self, value: &TreeValue) -> Option<Name> {
        let verb = self.findings.value_name(value)?;
        if self.declared.verbs.lookup(verb.as_str()) == Lookup::Undeclared {
            self.findings.report(
                CatalogKind::MemberUnknown,
                value.range,
                format!(
                    "`safe.verb`의 `{}`는 이 타입의 동작이 아니다",
                    verb.as_str()
                ),
            );
        }
        Some(verb)
    }

    /// `safe.confirm`: a condition on a single-valued reading of this type.
    fn safe_confirm(&mut self, value: &TreeValue) -> Option<hbs_script::Condition> {
        let declared = self.declared;
        self.condition(value, CatalogKind::MemberUnknown, |name| {
            match declared.readings.lookup(name) {
                Lookup::Declared => match declared.shape(name) {
                    Shape::Single => Lookup::Declared,
                    Shape::Fields(_) => Lookup::Undeclared,
                    Shape::Unknown => Lookup::Unknown,
                },
                other => other,
            }
        })
    }

    /// A verb and a reading never share a name (OD-2): the later of the two keys is
    /// `member-duplicate`.
    fn verbs_and_readings_apart(&mut self, verb: Option<&TreeEntry>, reading: Option<&TreeEntry>) {
        let (Some(verb), Some(reading)) = (verb, reading) else {
            return;
        };
        let (TreeKind::Table(verbs), TreeKind::Table(readings)) =
            (&verb.value.kind, &reading.value.kind)
        else {
            return;
        };
        self.apart(verbs, readings, "동작", "읽기");
    }

    /// `member-duplicate` on the later key of each name that is a valid name in both tables.
    pub(crate) fn apart(&mut self, first: &TreeTable, second: &TreeTable, one: &str, other: &str) {
        for entry in &first.entries {
            if Name::new(&entry.key).is_none() {
                continue;
            }
            let Some(twin) = second.get(&entry.key) else {
                continue;
            };
            let later = if twin.key_range.start > entry.key_range.start {
                twin
            } else {
                entry
            };
            self.findings.report(
                CatalogKind::MemberDuplicate,
                later.key_range,
                format!("`{}`는 {one}이자 {other}의 이름이다", entry.key),
            );
        }
    }
}

/// The places that hold a list of names, and what each checks beyond the form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NameList {
    /// `limit_kinds`: may be empty.
    LimitKinds,
    /// `requires_fresh`: may be empty, every item is a reading.
    RequiresFresh,
    /// `values` of a reading: one word or more.
    Words,
}

impl Decoder<'_, '_> {
    /// A list of names: an array of strings, each a name, none twice. The later of two equal
    /// names is `member-duplicate`; a reference finding stops the item there.
    pub(crate) fn names(&mut self, value: &TreeValue, list: NameList) -> Option<Vec<Name>> {
        let items = self.findings.array(value)?;
        if items.is_empty() && list == NameList::Words {
            self.findings.empty(value.range);
            return None;
        }
        let mut names = Some(Vec::with_capacity(items.len()));
        let mut seen: Vec<Name> = Vec::with_capacity(items.len());
        for item in items {
            let Some(name) = self.findings.value_name(item) else {
                names = None;
                continue;
            };
            if list == NameList::RequiresFresh
                && self.declared.readings.lookup(name.as_str()) == Lookup::Undeclared
            {
                self.findings.report(
                    CatalogKind::FreshUnknown,
                    item.range,
                    format!("`{}`는 이 타입의 읽기가 아니다", name.as_str()),
                );
            } else if seen.contains(&name) {
                self.findings.report(
                    CatalogKind::MemberDuplicate,
                    item.range,
                    format!("`{}`가 두 번 나온다", name.as_str()),
                );
            } else {
                seen.push(name.clone());
            }
            if let Some(names) = &mut names {
                names.push(name);
            }
        }
        names
    }
}

/// Every item, or nothing when one item is missing. Each item is decoded before this is
/// called, so that every finding is reported.
pub(crate) fn all<T>(items: Vec<Option<T>>) -> Option<Vec<T>> {
    items.into_iter().collect()
}
