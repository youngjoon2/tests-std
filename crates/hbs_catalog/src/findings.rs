//! The findings of one decode, in the order the description document gives them, and the
//! checks every key of the schema makes before its value is read: the TOML kind of the
//! value and the form of a name.

pub(crate) use hbs_schema::{human_text as wording, language::LocalizedText as Wording};

use hbs_schema::{
    Diagnostic, DiagnosticData, DiagnosticKind, Name, Severity, TreeEntry, TreeKind, TreeTable,
    TreeValue,
};
use hbs_text::ByteRange;

use crate::kind::CatalogKind;

/// Every finding of one decode. A finding is an error and carries no data (section 5.1).
#[derive(Default)]
pub(crate) struct Findings {
    found: Vec<Found>,
}

struct Found {
    kind: CatalogKind,
    range: ByteRange,
    /// For `key-missing`: the place of the missing key among the keys of its table, so that
    /// two missing keys of one table come in the order of the table of keys. 0 otherwise.
    missing_place: u8,
    message: Wording,
}

/// The one finding a value has, before it is reported on the value's range. A value read in
/// parts (an expression, a range) keeps the finding of the earliest rule of section 5.1,
/// principle 2 ([`Fail::first`]).
#[derive(Debug)]
pub(crate) struct Fail {
    pub(crate) kind: CatalogKind,
    pub(crate) message: Wording,
}

impl Fail {
    pub(crate) fn new(kind: CatalogKind, message: Wording) -> Fail {
        Fail { kind, message }
    }

    /// The order of the rules of principle 2: the form of a name, then the form of a word or
    /// a value, then a reference to a declaration.
    fn rank(&self) -> u8 {
        match self.kind {
            CatalogKind::NameInvalid => 0,
            CatalogKind::MemberUnknown
            | CatalogKind::TwinNameUnknown
            | CatalogKind::UnitForeign
            | CatalogKind::LimitKindUndeclared
            | CatalogKind::FieldUnknown => 2,
            _ => 1,
        }
    }

    /// Of the failures of the parts of one value, the one of the earliest rule; between two
    /// of one rule, the first.
    pub(crate) fn first(fails: impl IntoIterator<Item = Fail>) -> Option<Fail> {
        fails
            .into_iter()
            .fold(None, |kept: Option<Fail>, fail| match kept {
                Some(kept) if kept.rank() <= fail.rank() => Some(kept),
                _ => Some(fail),
            })
    }
}

/// The entries of one table sorted into the keys its schema takes, by position, and the
/// entries of the keys it does not take, in file order.
pub(crate) struct Slots<'t, const N: usize> {
    pub(crate) found: [Option<&'t TreeEntry>; N],
    pub(crate) unknown: Vec<&'t TreeEntry>,
}

/// Sorts the entries of `table` into `keys`.
pub(crate) fn slots<'t, const N: usize>(table: &'t TreeTable, keys: [&str; N]) -> Slots<'t, N> {
    let mut found = [None; N];
    let mut unknown = Vec::new();
    for entry in &table.entries {
        match keys.iter().position(|key| *key == entry.key) {
            Some(index) => found[index] = Some(entry),
            None => unknown.push(entry),
        }
    }
    Slots { found, unknown }
}

impl Findings {
    /// One finding of `kind` on `range`.
    pub(crate) fn report(&mut self, kind: CatalogKind, range: ByteRange, message: Wording) {
        self.found.push(Found {
            kind,
            range,
            missing_place: 0,
            message,
        });
    }

    /// `fail` on `range`.
    pub(crate) fn fail(&mut self, range: ByteRange, fail: Fail) {
        self.report(fail.kind, range, fail.message);
    }

    /// The value, or its one finding on `range`.
    pub(crate) fn kept<T>(&mut self, range: ByteRange, result: Result<T, Fail>) -> Option<T> {
        match result {
            Ok(value) => Some(value),
            Err(fail) => {
                self.fail(range, fail);
                None
            }
        }
    }

    /// `key-missing` on `table`: the key, or the one key of a group, at `place` among the
    /// keys of the table is absent.
    pub(crate) fn missing(&mut self, table: &TreeTable, place: u8, keys: Wording) {
        self.found.push(Found {
            kind: CatalogKind::KeyMissing,
            range: table.range,
            missing_place: place,
            message: wording!(
                |lang| "Missing required key: {0}",
                "이 표에 있어야 하는 키가 없다: {0}",
                keys.text(lang)
            ),
        });
    }

    /// The findings in the order of section 5.4: the start of the range, the end of the
    /// range, the kind, and for missing keys of one table the order of the table of keys.
    pub(crate) fn into_diagnostics(mut self) -> Vec<Diagnostic> {
        self.found.sort_by_key(|found| {
            (
                found.range.start,
                found.range.end,
                found.kind.place(),
                found.missing_place,
            )
        });
        self.found
            .into_iter()
            .map(|found| Diagnostic {
                translation: Some((
                    hbs_schema::language::Language::English,
                    found.message.english.into(),
                )),
                severity: Severity::Error,
                layer: found.kind.layer(),
                kind: DiagnosticKind(found.kind.as_str()),
                range: found.range,
                message: found.message.korean,
                data: DiagnosticData::None,
            })
            .collect()
    }

    /// `key-unknown` on each key.
    pub(crate) fn unknown_keys(&mut self, entries: &[&TreeEntry]) {
        for entry in entries {
            self.report(
                CatalogKind::KeyUnknown,
                entry.key_range,
                wording!(
                    "Unknown key in this table: {}",
                    "이 표가 받지 않는 키다: `{}`",
                    entry.key
                ),
            );
        }
    }

    /// The entry of a required key, or `key-missing` on the table.
    pub(crate) fn required<'t>(
        &mut self,
        table: &TreeTable,
        entry: Option<&'t TreeEntry>,
        place: u8,
        key: &str,
    ) -> Option<&'t TreeEntry> {
        if entry.is_none() {
            self.missing(table, place, Wording::same(format!("`{key}`")));
        }
        entry
    }

    /// `key-conflict` on a key that excludes `kept`, which is written before it.
    pub(crate) fn conflict(&mut self, entry: &TreeEntry, kept: &str) {
        self.report(
            CatalogKind::KeyConflict,
            entry.key_range,
            wording!(
                "{} conflicts with the earlier key {kept} in this table.",
                "`{}`는 앞에 쓰인 `{kept}`와 한 표에 함께 쓸 수 없다",
                entry.key
            ),
        );
    }

    /// The string of a value, or `value-type` on it.
    pub(crate) fn text<'v>(&mut self, value: &'v TreeValue) -> Option<&'v str> {
        match &value.kind {
            TreeKind::Text(text) => Some(text),
            other => {
                self.wrong_kind(value.range, wording!("a string", "문자열을"), other);
                None
            }
        }
    }

    /// The table of a value, or `value-type` on it.
    pub(crate) fn table<'v>(&mut self, value: &'v TreeValue) -> Option<&'v TreeTable> {
        match &value.kind {
            TreeKind::Table(table) => Some(table),
            other => {
                self.wrong_kind(value.range, wording!("a table", "표를"), other);
                None
            }
        }
    }

    /// The items of an array value, or `value-type` on it.
    pub(crate) fn array<'v>(&mut self, value: &'v TreeValue) -> Option<&'v [TreeValue]> {
        match &value.kind {
            TreeKind::Array(items) => Some(items),
            other => {
                self.wrong_kind(value.range, wording!("an array", "배열을"), other);
                None
            }
        }
    }

    /// `value-type` on a value that is empty where its key takes one item or more.
    pub(crate) fn empty(&mut self, range: ByteRange) {
        self.report(
            CatalogKind::ValueType,
            range,
            wording!(
                "At least one entry is required.",
                "비어 있다. 이 자리는 항목을 하나 이상 받는다"
            ),
        );
    }

    /// The name a string spells, or `name-invalid` on `range`.
    pub(crate) fn name(&mut self, text: &str, range: ByteRange) -> Option<Name> {
        let name = Name::new(text);
        if name.is_none() {
            self.report(
                CatalogKind::NameInvalid,
                range,
                wording!(
                    "Invalid name {text}. Expected [A-Za-z_][A-Za-z0-9_]*.",
                    "이름이 아니다: `{text}`. 이름은 [A-Za-z_][A-Za-z0-9_]*이다"
                ),
            );
        }
        name
    }

    /// The name a key spells, or `name-invalid` on the key.
    pub(crate) fn key_name(&mut self, entry: &TreeEntry) -> Option<Name> {
        self.name(&entry.key, entry.key_range)
    }

    /// The name a string value spells: `value-type` when it is not a string, `name-invalid`
    /// when the string is not a name.
    pub(crate) fn value_name(&mut self, value: &TreeValue) -> Option<Name> {
        let text = self.text(value)?;
        self.name(text, value.range)
    }

    fn wrong_kind(&mut self, range: ByteRange, wanted: Wording, found: &TreeKind) {
        self.report(
            CatalogKind::ValueType,
            range,
            wording!(
                |lang| "Expected {0}, found {1}.",
                "이 자리는 {0} 받는다. 쓴 값: {1}",
                wanted.text(lang),
                written(found, lang)
            ),
        );
    }
}

/// What a value is, for a message: a scalar as it reads, a table or an array by its kind.
pub(crate) fn written(kind: &TreeKind, lang: hbs_schema::language::Language) -> String {
    match kind {
        TreeKind::Text(text) => hbs_schema::human_format!(lang, "string {text}", "문자열 `{text}`"),
        TreeKind::Integer(number) => {
            hbs_schema::human_format!(lang, "integer {number}", "정수 `{number}`")
        }
        TreeKind::Bool(value) => {
            hbs_schema::human_format!(lang, "Boolean {value}", "참거짓 `{value}`")
        }
        TreeKind::Other { raw } => format!("`{raw}`"),
        TreeKind::Array(_) => lang.label("array", "배열").to_owned(),
        TreeKind::Table(_) => lang.label("table", "표").to_owned(),
    }
}
