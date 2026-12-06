//! The safe state of a type file (sections 4.2 and 16.5): `safe = { verb, confirm }` (one safe
//! state), `safe = "none"`, or the positions a role chooses (`[safe.position.<word>]` and
//! `safe.default`).

use crate::findings::wording;
use hbs_schema::{Name, TreeEntry, TreeKind, TreeTable, TreeValue};

use crate::declared::{Lookup, SafeShape, Written, safe_shape};
use crate::decode::Decoder;
use crate::findings::{slots, written};
use crate::forms::Place;
use crate::kind::CatalogKind;
use crate::model::{SafeDecl, SafePosition, SafeState};

/// The keys of a safe table, both forms, in the order of the table of keys.
const SAFE_KEYS: [&str; 4] = ["verb", "confirm", "position", "default"];

/// The place of `position` among the keys of a safe table.
const POSITION_PLACE: u8 = 2;

impl Decoder<'_, '_> {
    /// `safe`: a table of one of two forms, or `"none"`.
    pub(crate) fn safe(&mut self, value: &TreeValue) -> Option<SafeDecl> {
        match &value.kind {
            TreeKind::Text(text) if text == "none" => Some(SafeDecl::None),
            TreeKind::Table(table) => match safe_shape(table) {
                SafeShape::Fixed => self.fixed(table).map(SafeDecl::Fixed),
                SafeShape::ByRole => self.by_role(table),
            },
            other => {
                self.findings.report(
                    CatalogKind::ValueType,
                    value.range,
                    wording!(
                        |lang| "Expected a safe table or \"none\", found {}.",
                        "이 자리는 안전 표나 `\"none\"`을 받는다. 쓴 값: {}",
                        written(other, lang)
                    ),
                );
                None
            }
        }
    }

    /// `{ verb, confirm }`. The keys of the other form are conflicts.
    fn fixed(&mut self, table: &TreeTable) -> Option<SafeState> {
        let keys = slots(table, SAFE_KEYS);
        self.findings.unknown_keys(&keys.unknown);
        let [verb, confirm, position, default] = keys.found;
        self.conflicts(&[verb, confirm], &[position, default]);
        // The value of a key in conflict is still read (section 5.1, principle 1).
        if let Some(entry) = position {
            self.positions(&entry.value);
        }
        if let Some(entry) = default {
            self.findings.value_name(&entry.value);
        }
        self.reach(table, verb, confirm)
    }

    /// `{ position, default }`: the positions in file order, one or more, and the default
    /// word. The keys of the other form are conflicts.
    fn by_role(&mut self, table: &TreeTable) -> Option<SafeDecl> {
        let keys = slots(table, SAFE_KEYS);
        self.findings.unknown_keys(&keys.unknown);
        let [verb, confirm, position, default] = keys.found;
        self.conflicts(&[position, default], &[verb, confirm]);
        // The value of a key in conflict is still read (section 5.1, principle 1).
        if let Some(entry) = verb {
            self.safe_verb(&entry.value);
        }
        if let Some(entry) = confirm {
            self.condition(&entry.value, Place::Confirm);
        }
        let positions = self
            .findings
            .required(table, position, POSITION_PLACE, "position")
            .and_then(|entry| self.positions(&entry.value));
        // The words are not known when `position` is absent: its `key-missing` is the finding.
        let words = match position {
            Some(entry) => Written::keys(Some(entry)),
            None => Written::broken(),
        };
        let default = self.optional(default, |decoder, value| {
            let word = decoder.findings.value_name(value)?;
            if words.lookup(word.as_str()) == Lookup::Undeclared {
                decoder.findings.report(
                    CatalogKind::SafeWordUnknown,
                    value.range,
                    wording!(
                        "Unknown safe state of this type: {}",
                        "이 타입의 안전 위치가 아니다: `{}`",
                        word.as_str()
                    ),
                );
            }
            Some(word)
        });
        Some(SafeDecl::ByRole {
            positions: positions?,
            default: default?,
        })
    }

    /// `key-conflict` on each key of the form that was not written first.
    fn conflicts(&mut self, kept: &[Option<&TreeEntry>], other: &[Option<&TreeEntry>]) {
        let first = kept
            .iter()
            .flatten()
            .min_by_key(|entry| entry.key_range.start)
            .map(|entry| entry.key.clone());
        let Some(first) = first else {
            return;
        };
        for entry in other.iter().flatten() {
            self.findings.conflict(entry, &first);
        }
    }

    /// `position`: a table of one position or more, each by its word.
    fn positions(&mut self, value: &TreeValue) -> Option<Vec<SafePosition>> {
        let table = self.findings.table(value)?;
        if table.entries.is_empty() {
            self.findings.empty(value.range);
            return None;
        }
        let positions = table
            .entries
            .iter()
            .map(|entry| {
                let word = self.findings.key_name(entry);
                let inner = self.findings.table(&entry.value)?;
                let keys = slots(inner, ["verb", "confirm"]);
                self.findings.unknown_keys(&keys.unknown);
                let [verb, confirm] = keys.found;
                let reach = if verb.is_none() && confirm.is_none() {
                    // Nothing is sent for this position.
                    Some(None)
                } else {
                    self.reach(inner, verb, confirm).map(Some)
                };
                Some(SafePosition {
                    word: word?,
                    reach: reach?,
                })
            })
            .collect();
        crate::decode::all(positions)
    }

    /// The verb that reaches a safe state and the condition that confirms it, both required.
    fn reach(
        &mut self,
        table: &TreeTable,
        verb: Option<&TreeEntry>,
        confirm: Option<&TreeEntry>,
    ) -> Option<SafeState> {
        let verb = self
            .findings
            .required(table, verb, 0, "verb")
            .and_then(|entry| self.safe_verb(&entry.value));
        let confirm = self
            .findings
            .required(table, confirm, 1, "confirm")
            .and_then(|entry| self.condition(&entry.value, Place::Confirm));
        Some(SafeState {
            verb: verb?,
            confirm: confirm?,
        })
    }

    /// The verb a safe state sends: a verb of the type.
    fn safe_verb(&mut self, value: &TreeValue) -> Option<Name> {
        let verb = self.findings.value_name(value)?;
        if self.declared.verbs.lookup(verb.as_str()) == Lookup::Undeclared {
            self.findings.report(
                CatalogKind::MemberUnknown,
                value.range,
                wording!(
                    "Unknown safe action of this type: {}",
                    "안전 동작이 이 타입의 동작이 아니다: `{}`",
                    verb.as_str()
                ),
            );
        }
        Some(verb)
    }
}
