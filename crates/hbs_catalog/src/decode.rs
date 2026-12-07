//! The type decoder: a ranged tree of one type file to a [`DeviceType`] and the findings
//! (contracts 17 and 24, sections 4, 5 and 16).
//!
//! The tree is read from the root by the tables of sections 4.2 and 16.5, every table to its
//! end, and every finding is kept. A value is built only when nothing was found: no type is
//! read with a part left out.

use crate::findings::wording;
use hbs_schema::{
    Decimal, Decoded, Name, Tree, TreeEntry, TreeKind, TreeTable, TreeValue, UnitDecl, UnitTable,
    ValueType,
};
use hbs_text::ByteRange;

use crate::declared::{Class, Declared, Lookup, SafeForm, Written, members};
use crate::findings::{Findings, slots, written};
use crate::kind::CatalogKind;
use crate::model::{
    DeviceType, GroupProtection, Protects, Reading, SafeDecl, Stream, TwinTable, TwinVar, Verb,
    WatchdogArmed,
};
use crate::rules::safe_verb_faults;

/// Decodes the tree of one type file with the unit table of its registry. `value` is `None`
/// when any diagnostic is reported: a file is never decoded with a part ignored. Every
/// diagnostic carries a byte range of the file the tree was read from.
///
/// Every unit of `units` is one the file may write: which pack's units a type file may use
/// (its own pack's, judgment D-24) is the rule of [`Registry::build`](crate::Registry::build),
/// which knows the packs (`unit-foreign`, `hbs_catalog.md` 16.7). A caller that decodes a type
/// file the registry took (the simulator, with the run's table) gives that table.
pub fn decode_type(tree: &Tree, units: &UnitTable) -> Decoded<DeviceType> {
    decode_type_of_pack(tree, units, None, &[])
}

/// [`decode_type`] for a type file of a pack whose type files declare the unit symbols
/// `pack_units`: a unit of the table that is neither a product unit nor one of these is
/// `unit-foreign` (judgment D-24, `hbs_catalog.md` 16.7); `None` holds no such rule. A symbol a
/// `SymbolTaken` problem of `ambiguous` names is told ambiguous where the file writes it, not
/// unknown.
pub(crate) fn decode_type_of_pack(
    tree: &Tree,
    units: &UnitTable,
    pack_units: Option<&[String]>,
    ambiguous: &[crate::registry::RegistryProblem],
) -> Decoded<DeviceType> {
    let declared = Declared::of(&tree.root);
    let product = UnitTable::product();
    let mut decoder = Decoder {
        units,
        product: &product,
        declared: &declared,
        pack_units,
        ambiguous,
        findings: Findings::default(),
        decoded_verbs: Vec::new(),
        armed: Vec::new(),
        resources: crate::session::ResourceDecls::none(),
        stops: Vec::new(),
        aggregate_checks: Vec::new(),
        filter_checks: Vec::new(),
        session_fits: Vec::new(),
        twin_vars: Vec::new(),
        twin_tables: Vec::new(),
    };
    let value = decoder.root(&tree.root);
    let diagnostics = decoder.findings.into_diagnostics();
    Decoded {
        value: value.filter(|_| diagnostics.is_empty()),
        diagnostics,
    }
}

/// One decode in progress: what the file declares, the unit tables, and what was found.
pub(crate) struct Decoder<'d, 't> {
    /// The table of the registry the file is read with.
    pub(crate) units: &'d UnitTable,
    /// The product's own units: a unit of `units` that is neither one of these nor declared by
    /// the file is another file's (`unit-foreign`).
    pub(crate) product: &'d UnitTable,
    pub(crate) declared: &'d Declared<'t>,
    /// The unit symbols the type files of the file's pack declare (judgment D-24); `None`:
    /// every unit of the table is the file's to use.
    pub(crate) pack_units: Option<&'d [String]>,
    /// The unit problems of the registry: a `SymbolTaken` symbol is ambiguous (D-24).
    pub(crate) ambiguous: &'d [crate::registry::RegistryProblem],
    pub(crate) findings: Findings,
    /// Every verb that decoded without a finding, root and groups, in decoding order: what the
    /// rule of safe verbs is held against (`hbs_catalog.md` 26.1).
    pub(crate) decoded_verbs: Vec<Verb>,
    /// Every `armed` of a watchdog group whose form decoded, with the ranges of its `reading`,
    /// `field` and `word` values: what [`Decoder::armed_rule`] holds against the readings.
    armed: Vec<(WatchdogArmed, [ByteRange; 3])>,
    /// The stage-3 declarations decoded so far (contract change P3-C1): the value's
    /// `resources` when the file has no finding.
    pub(crate) resources: crate::session::ResourceDecls,
    /// The stopping verbs of the device-resident sessions, held once every verb is decoded.
    pub(crate) stops: Vec<crate::session_decl::StopCheck>,
    /// The fields of the twin's aggregates, held once every reading is decoded.
    pub(crate) aggregate_checks: Vec<crate::session_decl::AggregateCheck>,
    /// The filters of the aggregate readings, held once every reading is decoded.
    pub(crate) filter_checks: Vec<crate::session_decl::FilterCheck>,
    /// What the twin's sessions give to their places, held once the file is decoded.
    pub(crate) session_fits: Vec<crate::twin_fit::SessionFit>,
    /// The state variables and inputs of the twin, and its tables, as decoded: empty where a part
    /// has a finding.
    pub(crate) twin_vars: Vec<TwinVar>,
    pub(crate) twin_tables: Vec<TwinTable>,
}

/// The keys of the root table, in the order of the table of keys (`session`: contract change
/// P3-C1).
const ROOT_KEYS: [&str; 14] = [
    "schema",
    "type",
    "title",
    "help",
    "per_channel",
    "safe",
    "limit_kinds",
    "unit",
    "verb",
    "reading",
    "stream",
    "group",
    "twin",
    "session",
];

/// The keys of a group table (`session`: contract change P3-C1).
const GROUP_KEYS: [&str; 8] = [
    "title", "help", "verb", "reading", "stream", "protects", "armed", "session",
];

/// The keys of the `armed` table of a watchdog group, in the order of the table of keys.
const ARMED_KEYS: [&str; 3] = ["reading", "field", "word"];

/// The one format version of the type file.
const SCHEMA: i128 = 1;

/// The members of every group, in group order, the group names, and what the groups that
/// protect declare.
struct Groups {
    names: Vec<Name>,
    verbs: Vec<Verb>,
    readings: Vec<Reading>,
    streams: Vec<Stream>,
    protections: Vec<GroupProtection>,
}

/// A word of `protects` (judgment D-26).
#[derive(Clone, Copy)]
enum ProtectsWord {
    Hardware,
    Watchdog,
}

impl Decoder<'_, '_> {
    fn root(&mut self, root: &TreeTable) -> Option<DeviceType> {
        let keys = slots(root, ROOT_KEYS);
        self.findings.unknown_keys(&keys.unknown);
        let [
            schema,
            type_id,
            title,
            help,
            per_channel,
            safe,
            limit_kinds,
            unit,
            verb,
            reading,
            stream,
            group,
            twin,
            session,
        ] = keys.found;

        if let Some(schema) = schema {
            self.schema(&schema.value);
        }
        let id = self
            .findings
            .required(root, type_id, 1, "type")
            .and_then(|entry| self.type_id(&entry.value));
        let title = self.optional(title, |decoder, value| decoder.string(value));
        let help = self.optional(help, |decoder, value| decoder.string(value));
        let per_channel = self
            .findings
            .required(root, per_channel, 4, "per_channel")
            .and_then(|entry| self.per_channel(&entry.value));
        let safe = self
            .findings
            .required(root, safe, 5, "safe")
            .and_then(|entry| self.safe(&entry.value));
        let limit_kinds = match limit_kinds {
            None => Some(Vec::new()),
            Some(entry) => self.names(&entry.value, false, |_| None),
        };
        let units = match unit {
            None => Some(Vec::new()),
            Some(entry) => self.unit_declarations(&entry.value),
        };
        let verbs = match verb {
            None => Some(Vec::new()),
            Some(entry) => self.verbs(&entry.value, None),
        };
        let readings = match reading {
            None => Some(Vec::new()),
            Some(entry) => self.readings(&entry.value, None),
        };
        let streams = match stream {
            None => Some(Vec::new()),
            Some(entry) => self.streams(&entry.value, None),
        };
        // Base sessions before group sessions (`ResourceDecls::sessions`).
        let sessions = match session {
            None => Some(()),
            Some(entry) => self.sessions(&entry.value, None),
        };
        let groups = match group {
            None => Some(Groups {
                names: Vec::new(),
                verbs: Vec::new(),
                readings: Vec::new(),
                streams: Vec::new(),
                protections: Vec::new(),
            }),
            Some(entry) => self.groups(&entry.value),
        };
        let decoded: Vec<&Reading> = readings
            .iter()
            .flatten()
            .chain(groups.iter().flat_map(|groups| &groups.readings))
            .collect();
        self.armed_rule(&decoded);
        self.stop_rule();
        self.members_apart(root);
        let twin = self
            .findings
            .required(root, twin, 12, "twin")
            .and_then(|entry| self.twin(&entry.value));
        // The twin's aggregates and sessions are decoded with the twin: their types are held now.
        let decoded: Vec<&Reading> = readings
            .iter()
            .flatten()
            .chain(groups.iter().flat_map(|groups| &groups.readings))
            .collect();
        self.filter_rule(&decoded);
        self.aggregate_rule(&decoded);
        self.session_fit_rule(&decoded);
        self.pairs();
        if let Some(entry) = twin_entry(root) {
            self.twin_complete(entry);
        }
        if let Some(safe) = &safe {
            self.safe_rule(root, safe);
        }

        let Groups {
            names: groups,
            verbs: group_verbs,
            readings: group_readings,
            streams: group_streams,
            protections,
        } = groups?;
        let mut verbs = verbs?;
        verbs.extend(group_verbs);
        let mut readings = readings?;
        readings.extend(group_readings);
        let mut streams = streams?;
        streams.extend(group_streams);
        sessions?;
        Some(DeviceType {
            id: id?,
            title: title?,
            help: help?,
            per_channel: per_channel?,
            safe: safe?,
            limit_kinds: limit_kinds?,
            groups,
            protections,
            verbs,
            readings,
            streams,
            units: units?,
            twin: twin?,
            resources: std::mem::take(&mut self.resources),
        })
    }

    /// `schema`: an integer, and the one version is 1.
    fn schema(&mut self, value: &TreeValue) {
        match &value.kind {
            TreeKind::Integer(SCHEMA) => {}
            TreeKind::Integer(other) => self.findings.report(
                CatalogKind::SchemaUnknown,
                value.range,
                wording!(
                    "Unsupported schema version {other}. Supported version: 1.",
                    "이 판이 모르는 형식 판이다: `{other}`. 아는 판은 1이다"
                ),
            ),
            other => self.findings.report(
                CatalogKind::ValueType,
                value.range,
                wording!(
                    |lang| "Expected an integer, found {}.",
                    "이 자리는 정수를 받는다. 쓴 값: {}",
                    written(other, lang)
                ),
            ),
        }
    }

    /// `per_channel`: a boolean (`hbs_catalog.md` 16.5: the design has no other form).
    fn per_channel(&mut self, value: &TreeValue) -> Option<bool> {
        match &value.kind {
            TreeKind::Bool(per_channel) => Some(*per_channel),
            other => {
                self.findings.report(
                    CatalogKind::ValueType,
                    value.range,
                    wording!(
                        |lang| "Expected a Boolean, found {}.",
                        "이 자리는 참거짓을 받는다. 쓴 값: {}",
                        written(other, lang)
                    ),
                );
                None
            }
        }
    }

    /// `unit`: a declaration per symbol, `dimension` and `factor`, both strings, the factor an
    /// exact decimal (`hbs_catalog.md` 16.7). What the declaration says is `with_units`'s to
    /// look at; a declaration of this form has no finding here.
    fn unit_declarations(&mut self, value: &TreeValue) -> Option<Vec<UnitDecl>> {
        let table = self.findings.table(value)?;
        let declarations = table
            .entries
            .iter()
            .map(|entry| {
                let inner = self.findings.table(&entry.value)?;
                let keys = slots(inner, ["dimension", "factor"]);
                self.findings.unknown_keys(&keys.unknown);
                let [dimension, factor] = keys.found;
                let dimension = self
                    .findings
                    .required(inner, dimension, 0, "dimension")
                    .and_then(|entry| self.findings.text(&entry.value))
                    .map(str::to_owned);
                let factor = self
                    .findings
                    .required(inner, factor, 1, "factor")
                    .and_then(|entry| {
                        let text = self.findings.text(&entry.value)?;
                        let factor = Decimal::parse(text).ok();
                        if factor.is_none() {
                            self.findings.report(
                                CatalogKind::ValueType,
                                entry.value.range,
                                wording!(
                                    "Scale factor is not an exact decimal: {text}",
                                    "배율이 정확한 십진수가 아니다: `{text}`"
                                ),
                            );
                        }
                        factor
                    });
                Some(UnitDecl {
                    symbol: entry.key.clone(),
                    dimension: dimension?,
                    factor: factor?,
                })
            })
            .collect();
        all(declarations)
    }

    /// `group`: a group per name, each with its title, help, members, and what it protects.
    fn groups(&mut self, value: &TreeValue) -> Option<Groups> {
        let table = self.findings.table(value)?;
        let mut names = Some(Vec::with_capacity(table.entries.len()));
        let mut verbs = Some(Vec::new());
        let mut readings = Some(Vec::new());
        let mut streams = Some(Vec::new());
        let mut protections = Some(Vec::new());
        for entry in &table.entries {
            let name = self.findings.key_name(entry);
            let Some(inner) = self.findings.table(&entry.value) else {
                names = None;
                continue;
            };
            let keys = slots(inner, GROUP_KEYS);
            self.findings.unknown_keys(&keys.unknown);
            let [title, help, verb, reading, stream, protects, armed, session] = keys.found;
            match (self.protection(protects, armed), &name) {
                (Some(None), _) => {}
                (Some(Some(protects)), Some(group)) => {
                    if let Some(protections) = &mut protections {
                        protections.push(GroupProtection {
                            group: group.clone(),
                            protects,
                        });
                    }
                }
                (None, _) | (Some(Some(_)), None) => protections = None,
            }
            // A group's title and help have no place in the model of stage 2; their form is
            // still the file's.
            let title = self.optional(title, |decoder, value| decoder.string(value));
            let help = self.optional(help, |decoder, value| decoder.string(value));
            let texts = title.is_some() && help.is_some();
            let group = name.as_ref();
            let group_verbs = match verb {
                None => Some(Vec::new()),
                Some(entry) => self.verbs(&entry.value, group),
            };
            let group_readings = match reading {
                None => Some(Vec::new()),
                Some(entry) => self.readings(&entry.value, group),
            };
            let group_streams = match stream {
                None => Some(Vec::new()),
                Some(entry) => self.streams(&entry.value, group),
            };
            if let Some(entry) = session
                && self.sessions(&entry.value, group).is_none()
            {
                names = None;
            }
            if !texts {
                names = None;
            }
            match (&mut names, name) {
                (Some(names), Some(name)) => names.push(name),
                _ => names = None,
            }
            extend(&mut verbs, group_verbs);
            extend(&mut readings, group_readings);
            extend(&mut streams, group_streams);
        }
        Some(Groups {
            names: names?,
            verbs: verbs?,
            readings: readings?,
            streams: streams?,
            protections: protections?,
        })
    }

    /// What one group protects (`protects`, `armed`, judgment D-26): `Some(None)` for an
    /// ordinary group (no `protects`), `None` when a finding was reported.
    ///
    /// - `protects` is `"hardware"` or `"watchdog"`; another string is `value-type`, as a
    ///   reading's `class` is.
    /// - `armed` is a key of a watchdog group only: beside `protects = "hardware"`, or without
    ///   `protects`, it is `key-unknown` (the table does not take it there, as `span` in 26.3).
    ///   Beside a `protects` with a finding it is not looked at (principle 3).
    fn protection(
        &mut self,
        protects: Option<&TreeEntry>,
        armed: Option<&TreeEntry>,
    ) -> Option<Option<Protects>> {
        let Some(protects) = protects else {
            if let Some(armed) = armed {
                self.findings.unknown_keys(&[armed]);
                return None;
            }
            return Some(None);
        };
        match (self.protects_word(&protects.value)?, armed) {
            (ProtectsWord::Hardware, None) => Some(Some(Protects::Hardware)),
            (ProtectsWord::Hardware, Some(armed)) => {
                self.findings.unknown_keys(&[armed]);
                None
            }
            (ProtectsWord::Watchdog, None) => Some(Some(Protects::Watchdog { armed: None })),
            (ProtectsWord::Watchdog, Some(armed)) => {
                let armed = self.armed(&armed.value)?;
                Some(Some(Protects::Watchdog { armed: Some(armed) }))
            }
        }
    }

    /// `protects`: `hardware` or `watchdog`.
    fn protects_word(&mut self, value: &TreeValue) -> Option<ProtectsWord> {
        let text = self.findings.text(value)?;
        match text {
            "hardware" => Some(ProtectsWord::Hardware),
            "watchdog" => Some(ProtectsWord::Watchdog),
            other => {
                self.findings.report(
                    CatalogKind::ValueType,
                    value.range,
                    wording!(
                        "Unknown protection {other}. Expected hardware or watchdog.",
                        "보호 낱말이 아니다: `{other}`. 낱말은 `hardware`, `watchdog`다"
                    ),
                );
                None
            }
        }
    }

    /// `armed`: a table of the three names `reading`, `field` and `word`, all required. What
    /// they name is held by [`Decoder::armed_rule`] once every reading is decoded.
    fn armed(&mut self, value: &TreeValue) -> Option<WatchdogArmed> {
        let table = self.findings.table(value)?;
        let keys = slots(table, ARMED_KEYS);
        self.findings.unknown_keys(&keys.unknown);
        let mut parts = Vec::with_capacity(ARMED_KEYS.len());
        for ((entry, key), place) in keys.found.into_iter().zip(ARMED_KEYS).zip(0..) {
            parts.push(
                self.findings
                    .required(table, entry, place, key)
                    .and_then(|entry| {
                        let name = self.findings.value_name(&entry.value)?;
                        Some((name, entry.value.range))
                    }),
            );
        }
        let [
            Some((reading, at_reading)),
            Some((field, at_field)),
            Some((word, at_word)),
        ] = <[Option<(Name, ByteRange)>; 3]>::try_from(parts).ok()?
        else {
            return None;
        };
        let armed = WatchdogArmed {
            reading,
            field,
            word,
        };
        self.armed
            .push((armed.clone(), [at_reading, at_field, at_word]));
        Some(armed)
    }

    /// What every decoded `armed` names (judgment D-26): `reading` is a level reading of the
    /// type (`member-unknown`), `field` is a field of it (`field-unknown`), and `word` is a word
    /// of that field's `values` and not one of its `not_known` words (`word-unknown`: a word
    /// that means "not known" cannot mean "armed"). A reference into a place that is broken
    /// as written, or into a reading that did not decode, is not looked at (principle 3).
    fn armed_rule(&mut self, readings: &[&Reading]) {
        let declared = self.declared;
        for (armed, [at_reading, at_field, at_word]) in std::mem::take(&mut self.armed) {
            let reading = armed.reading.as_str();
            match declared.reading_of_class(reading, Class::Level) {
                Lookup::Declared => {}
                Lookup::Undeclared => {
                    self.findings.report(
                        CatalogKind::MemberUnknown,
                        at_reading,
                        wording!(
                            "{reading} is not a level reading of this type.",
                            "이 타입의 레벨 읽기가 아니다: `{reading}`"
                        ),
                    );
                    continue;
                }
                Lookup::Unknown => continue,
            }
            let field = armed.field.as_str();
            match declared.shape(reading).field(reading, field) {
                Lookup::Declared => {}
                Lookup::Undeclared => {
                    self.findings.report(
                        CatalogKind::FieldUnknown,
                        at_field,
                        wording!(
                            "{field} is not a field of the reading {reading}.",
                            "읽기 `{reading}`의 필드가 아니다: `{field}`"
                        ),
                    );
                    continue;
                }
                Lookup::Unknown => continue,
            }
            let Some(decoded) = readings
                .iter()
                .find(|decoded| decoded.name == armed.reading)
                .and_then(|decoded| decoded.fields.iter().find(|f| f.name == armed.field))
            else {
                continue;
            };
            let word = armed.word.as_str();
            let fault = match &decoded.value_type {
                ValueType::Enum(words) if !words.contains(&armed.word) => Some(wording!(
                    "{word} is not a word of the values of {reading}.{field}.",
                    "`{reading}.{field}`의 낱말(`values`)이 아니다: `{word}`"
                )),
                ValueType::Enum(_) if decoded.not_known.contains(&armed.word) => Some(wording!(
                    "{word} means not known in {reading}.{field}; it cannot mean armed.",
                    "`{reading}.{field}`에서 모름을 뜻하는 낱말이라 무장을 뜻할 수 없다: `{word}`"
                )),
                ValueType::Enum(_) => None,
                _ => Some(wording!(
                    "{reading}.{field} declares no words (values), so no word of it means armed.",
                    "`{reading}.{field}` 필드는 낱말(`values`)을 선언하지 않아 무장을 뜻하는 낱말이 없다"
                )),
            };
            if let Some(fault) = fault {
                self.findings
                    .report(CatalogKind::WordUnknown, at_word, fault);
            }
        }
    }

    /// Verbs, readings, streams and sessions are one name space, groups included (OD-2, 16.1;
    /// sessions: contract change P3-C1): every later key of a name is `member-duplicate`.
    fn members_apart(&mut self, root: &TreeTable) {
        let mut keys: Vec<&TreeEntry> = Vec::new();
        for kind in ["verb", "reading", "stream", "session"] {
            let (entries, _) = members(root, kind);
            keys.extend(
                entries
                    .into_iter()
                    .filter(|entry| Name::new(&entry.key).is_some()),
            );
        }
        keys.sort_by_key(|entry| entry.key_range.start);
        for (index, entry) in keys.iter().enumerate() {
            if keys[..index].iter().any(|earlier| earlier.key == entry.key) {
                self.findings.report(
                    CatalogKind::MemberDuplicate,
                    entry.key_range,
                    wording!("{} duplicates an earlier member name. Actions, readings, streams and sessions share a namespace across groups.", "이 타입에 앞서 선언된 멤버의 이름이다: `{}`. 동작, 읽기, 스트림, 세션은 그룹까지 이름공간 하나다",
                        entry.key
                    ),
                );
            }
        }
    }

    /// `member-duplicate` on the later key of each name that is a valid name in both tables.
    pub(crate) fn apart(
        &mut self,
        first: &TreeTable,
        second: &TreeTable,
        one: crate::findings::Wording,
        other: crate::findings::Wording,
    ) {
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
                wording!(
                    |lang| "{0} names both {1} and {2}.",
                    "{1}에도 {2}에도 쓰인 이름이다: `{0}`",
                    entry.key,
                    one.text(lang),
                    other.text(lang)
                ),
            );
        }
    }

    /// The state pairs (16.3): a pair holds two verbs or more and every verb a safe position
    /// sends; a type with a position that sends nothing, or with `safe = "none"`, has none.
    /// The finding is on the first `pair` value of the pair. Nothing is looked at when the
    /// pairs or the safe state are not known as written.
    fn pairs(&mut self) {
        let declared = self.declared;
        if !declared.verbs.is_complete() {
            return;
        }
        let mut pairs: Vec<(&str, Vec<&str>, ByteRange)> = Vec::new();
        for verb in declared.verb_list() {
            let pair = match verb.pair.names() {
                [] if verb.pair.is_complete() => continue,
                [pair] if Name::new(pair).is_some() => *pair,
                _ => return,
            };
            let Some(range) = verb.pair_entry.map(|entry| entry.value.range) else {
                return;
            };
            match pairs.iter_mut().find(|(name, _, _)| *name == pair) {
                Some((_, verbs, first)) => {
                    verbs.push(verb.name);
                    if range.start < first.start {
                        *first = range;
                    }
                }
                None => pairs.push((pair, vec![verb.name], range)),
            }
        }
        for (pair, verbs, first) in pairs {
            let fault = match &declared.safe {
                SafeForm::None => Some(wording!(
                    "A type with safe = \"none\" has no safe action to release held resources.",
                    "`safe = \"none\"`인 타입에는 보유를 놓을 안전 동작이 없다"
                )),
                SafeForm::Positions { nothing: true, .. } => Some(wording!(
                    "A type with a safe state that sends nothing cannot declare state pairs.",
                    "아무것도 보내지 않는 안전 위치가 있는 타입에는 상태 쌍이 없다"
                )),
                _ if verbs.len() < 2 => Some(wording!(
                    "Pair {pair} declares only one action.",
                    "쌍 `{pair}`에 동작이 하나뿐이다"
                )),
                SafeForm::Positions {
                    verbs: safe_verbs, ..
                } => safe_verbs
                    .iter()
                    .find(|safe| !verbs.contains(safe))
                    .map(|safe| {
                        wording!(
                            "Pair {pair} lacks the safe action {safe}.",
                            "쌍 `{pair}`에 안전 동작이 없다: `{safe}`"
                        )
                    }),
                SafeForm::Unknown => None,
            };
            if let Some(fault) = fault {
                self.findings
                    .report(CatalogKind::PairIncomplete, first, fault);
            }
        }
    }

    /// The rule of safe verbs (`hbs_catalog.md` 26.1), held with [`safe_verb_faults`], the one
    /// function `hbs_engine`'s `Engine::new` holds too: every safe state sends a verb that is
    /// `de_energize` toward safe and declares no parameter. Only the verbs that decoded are
    /// looked at (principle 3); the finding is on the `verb` value of the safe state. A fault
    /// is never dropped: the safe state was decoded from that value, and were it not found the
    /// finding would stand on the `safe` value, or on the root table.
    fn safe_rule(&mut self, root: &TreeTable, safe: &SafeDecl) {
        for fault in safe_verb_faults(safe, &self.decoded_verbs) {
            let range = safe_verb_range(root, fault.position.as_ref())
                .or_else(|| root.get("safe").map(|entry| entry.value.range))
                .unwrap_or(root.range);
            let mut why = Vec::new();
            if let Some(effect) = fault.effect {
                why.push(wording!(
                    "Safe-side effect: {}",
                    "안전 쪽 효과: `{}`",
                    effect.as_str()
                ));
            }
            if !fault.params.is_empty() {
                let params: Vec<String> = fault
                    .params
                    .iter()
                    .map(|param| format!("`{}`", param.as_str()))
                    .collect();
                why.push(wording!(
                    "Accepts parameters: {}",
                    "받는 매개변수: {}",
                    params.join(", ")
                ));
            }
            self.findings.report(
                CatalogKind::SafeVerbInvalid,
                range,
                wording!(|lang| "Safe action {} must de_energize on the safe side and take no parameters: {}", "안전 동작 `{}`의 안전 쪽 효과는 `de_energize`여야 하고 매개변수는 없어야 한다: {}",
                    fault.verb.as_str(),
                    why.iter().map(|entry|entry.text(lang)).collect::<Vec<_>>().join(", ")
                ),
            );
        }
    }

    /// 16.9: a twin has an entry for every safe verb, for the reading each safe state confirms
    /// with, and for every reading a verb names in `requires_fresh` or `confirmed_by`. Only
    /// names that resolve are looked at; the finding is on the `twin` key.
    fn twin_complete(&mut self, entry: &TreeEntry) {
        let TreeKind::Table(twin) = &entry.value.kind else {
            return;
        };
        let declared = self.declared;
        let twin_verbs = Written::keys(twin.get("verb"));
        let twin_readings = Written::keys(twin.get("reading"));
        let mut missing: Vec<String> = Vec::new();
        if let SafeForm::Positions {
            verbs, confirms, ..
        } = &declared.safe
        {
            for verb in verbs {
                if declared.verbs.lookup(verb) == Lookup::Declared
                    && twin_verbs.lookup(verb) == Lookup::Undeclared
                {
                    missing.push(format!("[twin.verb.{verb}]"));
                }
            }
            for reading in confirms.iter().flatten() {
                if declared.single_level(reading) == Lookup::Declared
                    && twin_readings.lookup(reading) == Lookup::Undeclared
                {
                    missing.push(format!("[twin.reading.{reading}]"));
                }
            }
        }
        for verb in declared.verb_list() {
            let named = verb
                .requires_fresh
                .names()
                .iter()
                .chain(verb.confirmed_by.names());
            for reading in named {
                if declared.reading_of_class(reading, Class::Level) == Lookup::Declared
                    && twin_readings.lookup(reading) == Lookup::Undeclared
                {
                    missing.push(format!("[twin.reading.{reading}]"));
                }
            }
        }
        missing.extend(crate::session_decl::missing_stop_entries(declared, twin));
        if missing.is_empty() {
            return;
        }
        missing.dedup();
        self.findings.report(
            CatalogKind::TwinIncomplete,
            entry.key_range,
            wording!(
                "Missing twin entries: {}",
                "쌍둥이에 항목이 없다: {}",
                missing.join(", ")
            ),
        );
    }

    /// A list of names: an array of strings, each a name, none twice; one or more when
    /// `one_or_more`. `refer` holds a name against what it must name and gives the finding of
    /// a name that names nothing; that finding stops the item there. The later of two equal
    /// names is `member-duplicate`.
    pub(crate) fn names(
        &mut self,
        value: &TreeValue,
        one_or_more: bool,
        refer: impl Fn(&str) -> Option<(CatalogKind, crate::findings::Wording)>,
    ) -> Option<Vec<Name>> {
        let items = self.findings.array(value)?;
        if items.is_empty() && one_or_more {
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
            if let Some((kind, message)) = refer(name.as_str()) {
                self.findings.report(kind, item.range, message);
            } else if seen.contains(&name) {
                self.findings.report(
                    CatalogKind::MemberDuplicate,
                    item.range,
                    wording!(
                        "Duplicate name: {}",
                        "이름이 두 번 나온다: `{}`",
                        name.as_str()
                    ),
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

/// The `twin` entry of the root.
fn twin_entry(root: &TreeTable) -> Option<&TreeEntry> {
    root.get("twin")
}

/// The range of the `verb` value of a safe state: of the fixed state (`position` is `None`),
/// or of the position `position`.
fn safe_verb_range(root: &TreeTable, position: Option<&Name>) -> Option<ByteRange> {
    let mut state = table_of(root.get("safe"))?;
    if let Some(word) = position {
        state = table_of(table_of(state.get("position"))?.get(word.as_str()))?;
    }
    state.get("verb").map(|entry| entry.value.range)
}

/// The table an entry holds, when it holds one.
fn table_of(entry: Option<&TreeEntry>) -> Option<&TreeTable> {
    match entry.map(|entry| &entry.value.kind) {
        Some(TreeKind::Table(table)) => Some(table),
        _ => None,
    }
}

/// Every item, or nothing when one item is missing. Each item is decoded before this is
/// called, so that every finding is reported.
pub(crate) fn all<T>(items: Vec<Option<T>>) -> Option<Vec<T>> {
    items.into_iter().collect()
}

/// Appends a part to a list, or loses the list when the part has a finding.
fn extend<T>(list: &mut Option<Vec<T>>, part: Option<Vec<T>>) {
    match (list.as_mut(), part) {
        (Some(list), Some(part)) => list.extend(part),
        _ => *list = None,
    }
}
