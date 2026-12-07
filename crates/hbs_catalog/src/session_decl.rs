//! The decoder of the stage-3 declarations of a type file (contract change P3-C1, ADR 0061 and
//! ADR 0062; `hbs_catalog.md`, "P3-C1"; package P3-N1): sessions, the `aggregate` of a level, the
//! `artifacts` of a verb or a session, the columns of a table parameter, a stream's `max_rate`, the
//! twin's sessions and aggregate primitives, and the rules that look across the file (the stopping
//! verb of a session, the types of an aggregate's filters and fields). The types of what a twin
//! session gives are held in `twin_fit`.
//!
//! What a declaration gives goes to [`Decoder::resources`]; the decoder gives a value only when the
//! file has no finding, so a part decoded beside a finding is never seen.

use hbs_schema::{
    Decimal, Dimension, EffectClass, Name, Quantity, TreeEntry, TreeKind, TreeTable, TreeValue,
    Unit, Value, ValueType,
};
use hbs_text::ByteRange;

use crate::declared::{Class, Lookup, Shape, Written};
use crate::decode::{Decoder, all};
use crate::findings::{slots, wording};
use crate::forms::{Params, TypePlace, type_word_text};
use crate::kind::CatalogKind;
use crate::members::{Owner, Params as Parameters};
use crate::model::{EffectDecl, Reading, ReadingClass, TwinExpr};
use crate::session::{
    Aggregate, ArtifactDecl, Ends, MAX_ARTIFACT_BYTES, MAX_LIVE_SESSIONS, Resides, STATE, Session,
    TableColumn, TwinAggregate, TwinSession, TwinSessionValue,
};
use crate::twin_fit::SessionFit;

/// The type word of a secret parameter (ADR 0062).
pub(crate) const SECRET_WORD: &str = "secret";
/// The type word of a session's table parameter (ADR 0061 decision 7).
pub(crate) const TABLE_WORD: &str = "table";

/// The keys of a session table, in the order of the table of keys.
const SESSION_KEYS: [&str; 12] = [
    "effect",
    "resides",
    "ends",
    "max_live",
    "param",
    "update",
    "field",
    "poll_period",
    "stopped_by",
    "artifacts",
    "title",
    "help",
];

/// The place of `poll_period` among the keys of a session table.
const POLL_PERIOD_PLACE: u8 = 7;

/// The keys of one artifact.
const ARTIFACT_KEYS: [&str; 3] = ["name", "media", "max_bytes"];

/// The most columns a table parameter declares.
const MAX_COLUMNS: usize = 16;

/// The keys of a twin session table.
const TWIN_SESSION_KEYS: [&str; 5] = ["every", "lasts", "set", "emit", "fields"];

/// A session's stopping verb, held against the decoded verbs once every verb is decoded: the
/// session's group, the verb's name and the range of the `stopped_by` value.
pub(crate) struct StopCheck {
    group: Option<Name>,
    verb: Name,
    range: ByteRange,
}

/// A field of a twin aggregate, held against the decoded readings once they are decoded: the
/// aggregate reading, its field, the primitive, and the range of the `aggregate` value.
pub(crate) struct AggregateCheck {
    reading: Name,
    field: Name,
    primitive: TwinAggregate,
    range: ByteRange,
}

/// A `filter` of an aggregate reading, held against the decoded readings once they are decoded:
/// the type of its parameter, the event reading and its field, and the range of the `filter` value.
pub(crate) struct FilterCheck {
    value_type: ValueType,
    of: String,
    field: Name,
    range: ByteRange,
}

impl Decoder<'_, '_> {
    /// A Boolean value (`sensitive`).
    pub(crate) fn boolean(&mut self, value: &TreeValue) -> Option<bool> {
        match &value.kind {
            TreeKind::Bool(flag) => Some(*flag),
            other => {
                self.findings.report(
                    CatalogKind::ValueType,
                    value.range,
                    wording!(
                        |lang| "Expected a Boolean, found {}.",
                        "이 자리는 참거짓을 받는다. 쓴 값: {}",
                        crate::findings::written(other, lang)
                    ),
                );
                None
            }
        }
    }

    /// `aggregate = { of, over }` of the reading `entry` (`hbs_catalog.md`, "P3-C1"):
    /// `Some(None)` when the reading writes none. An aggregate reading is a level
    /// (`aggregate-invalid` on the key, and nothing in it is looked at); `of` is an event reading
    /// of the type that is not derived (`member-unknown`, `aggregate-invalid`), `over` a duration
    /// parameter of the reading (`param-unknown`, `aggregate-invalid`).
    pub(crate) fn aggregate(
        &mut self,
        entry: &TreeEntry,
        class: Option<ReadingClass>,
        aggregate: Option<&TreeEntry>,
    ) -> Option<Option<Aggregate>> {
        let Some(aggregate) = aggregate else {
            return Some(None);
        };
        match class {
            Some(ReadingClass::Level) => {}
            Some(ReadingClass::Event) => {
                self.findings.report(
                    CatalogKind::AggregateInvalid,
                    aggregate.key_range,
                    wording!(
                        "An aggregate reading is a level; this reading is an event.",
                        "모으는 읽기는 레벨이다. 이 읽기는 사건이다"
                    ),
                );
                return None;
            }
            // The class has its own finding (principle 3).
            None => return None,
        }
        let declared = self.declared;
        let table = self.findings.table(&aggregate.value)?;
        let keys = slots(table, ["of", "over"]);
        self.findings.unknown_keys(&keys.unknown);
        let [of, over] = keys.found;
        let of = self
            .findings
            .required(table, of, 0, "of")
            .and_then(|entry| {
                let of = self.findings.value_name(&entry.value)?;
                match declared.readings.lookup(of.as_str()) {
                    Lookup::Undeclared => self.findings.report(
                        CatalogKind::MemberUnknown,
                        entry.value.range,
                        wording!(
                            "of names no reading of this type: {}",
                            "`of`의 값이 이 타입의 읽기가 아니다: `{}`",
                            of.as_str()
                        ),
                    ),
                    Lookup::Declared => {
                        let event = declared.reading_of_class(of.as_str(), Class::Event);
                        let derived = matches!(declared.shape(of.as_str()), Shape::Derived);
                        if event == Lookup::Undeclared || derived {
                            self.findings.report(
                                CatalogKind::AggregateInvalid,
                                entry.value.range,
                                wording!(
                                    "of must name an event reading that is not derived: {}",
                                    "`of`의 값은 파생이 아닌 사건 읽기여야 한다: `{}`",
                                    of.as_str()
                                ),
                            );
                        }
                    }
                    Lookup::Unknown => {}
                }
                Some(of)
            });
        let reading = entry.key.as_str();
        let over = self
            .findings
            .required(table, over, 1, "over")
            .and_then(|written| {
                let over = self.findings.value_name(&written.value)?;
                match declared.reading_params(reading).lookup(over.as_str()) {
                    Lookup::Undeclared => self.findings.report(
                        CatalogKind::ParamUnknown,
                        written.value.range,
                        wording!(
                            "over names no parameter of this reading: {}",
                            "`over`의 값이 이 읽기의 인자가 아니다: `{}`",
                            over.as_str()
                        ),
                    ),
                    Lookup::Declared => {
                        if declared.reading_duration_param(reading, over.as_str())
                            == Lookup::Undeclared
                        {
                            self.findings.report(
                                CatalogKind::AggregateInvalid,
                                written.value.range,
                                wording!(
                                    "over must name a duration parameter: {}",
                                    "`over`의 값은 시간 인자여야 한다: `{}`",
                                    over.as_str()
                                ),
                            );
                        }
                    }
                    Lookup::Unknown => {}
                }
                Some(over)
            });
        Some(Some(Aggregate {
            of: of?,
            over: over?,
        }))
    }

    /// `max_rate` of a stream: a frequency above zero (`dimension-mismatch`, `value-type`).
    pub(crate) fn max_rate(&mut self, value: &TreeValue) -> Option<Quantity> {
        let text = self.findings.text(value)?;
        let result = self.quantity_here(text).and_then(|rate| {
            if rate.unit.dimension != Dimension::Frequency {
                return Err(crate::findings::Fail::new(
                    CatalogKind::DimensionMismatch,
                    wording!("Invalid frequency: {text}", "진동수가 아니다: `{text}`"),
                ));
            }
            if rate.value.mantissa() <= 0 {
                return Err(crate::findings::Fail::new(
                    CatalogKind::ValueType,
                    wording!(
                        "The highest rate must be above zero: {text}",
                        "가장 높은 빈도는 0보다 커야 한다: `{text}`"
                    ),
                ));
            }
            Ok(rate)
        });
        self.findings.kept(value.range, result)
    }

    /// `artifacts = [{ name, media, max_bytes }]` of a verb or a session.
    pub(crate) fn artifacts(&mut self, value: &TreeValue) -> Option<Vec<ArtifactDecl>> {
        let items = self.findings.array(value)?;
        let mut seen: Vec<Name> = Vec::new();
        let mut artifacts = Vec::with_capacity(items.len());
        for item in items {
            let Some(table) = self.findings.table(item) else {
                artifacts.push(None);
                continue;
            };
            let keys = slots(table, ARTIFACT_KEYS);
            self.findings.unknown_keys(&keys.unknown);
            let [name, media, max_bytes] = keys.found;
            let name = self
                .findings
                .required(table, name, 0, "name")
                .and_then(|entry| {
                    let name = self.findings.value_name(&entry.value)?;
                    if seen.contains(&name) {
                        self.findings.report(
                            CatalogKind::MemberDuplicate,
                            entry.value.range,
                            wording!(
                                "Duplicate artifact name: {}",
                                "아티팩트 이름이 두 번 나온다: `{}`",
                                name.as_str()
                            ),
                        );
                        return None;
                    }
                    seen.push(name.clone());
                    Some(name)
                });
            let media = self
                .findings
                .required(table, media, 1, "media")
                .and_then(|entry| self.media(&entry.value));
            let max_bytes = self
                .findings
                .required(table, max_bytes, 2, "max_bytes")
                .and_then(|entry| self.max_bytes(&entry.value));
            artifacts.push((|| {
                Some(ArtifactDecl {
                    name: name?,
                    media: media?,
                    max_bytes: max_bytes?,
                })
            })());
        }
        all(artifacts)
    }

    /// `media`: `<type>/<subtype>`, each piece one letter or more of the name letters of RFC 6838.
    fn media(&mut self, value: &TreeValue) -> Option<String> {
        let text = self.findings.text(value)?;
        let piece = |piece: &str| {
            !piece.is_empty()
                && piece
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"!#$&^_.+-".contains(&byte))
        };
        let fits = text
            .split_once('/')
            .is_some_and(|(kind, sub)| piece(kind) && piece(sub));
        if !fits {
            self.findings.report(
                CatalogKind::ValueType,
                value.range,
                wording!(
                    "Expected a media type <type>/<subtype>, found {text}.",
                    "미디어 타입 `<type>/<subtype>`이 아니다: `{text}`"
                ),
            );
            return None;
        }
        Some(text.to_owned())
    }

    /// `max_bytes`: an integer from 1 to [`MAX_ARTIFACT_BYTES`].
    fn max_bytes(&mut self, value: &TreeValue) -> Option<u64> {
        let bytes = match &value.kind {
            TreeKind::Integer(bytes) => u64::try_from(*bytes)
                .ok()
                .filter(|bytes| (1..=MAX_ARTIFACT_BYTES).contains(bytes)),
            _ => None,
        };
        if bytes.is_none() {
            self.findings.report(
                CatalogKind::ValueType,
                value.range,
                wording!(
                    |lang| "Expected a byte count from 1 to {MAX_ARTIFACT_BYTES}, found {}.",
                    "이 자리는 1부터 {MAX_ARTIFACT_BYTES}까지의 바이트 수를 받는다. 쓴 값: {}",
                    crate::findings::written(&value.kind, lang)
                ),
            );
        }
        bytes
    }

    /// `columns` of a table parameter: one to sixteen `{ name, type }`, each name once, each type
    /// a quantity's dimension word, `duration`, `int`, `bool` or an enumeration.
    pub(crate) fn columns(&mut self, value: &TreeValue) -> Option<Vec<TableColumn>> {
        let items = self.findings.array(value)?;
        if items.is_empty() || items.len() > MAX_COLUMNS {
            self.findings.report(
                CatalogKind::ValueType,
                value.range,
                wording!(
                    "A table parameter declares one to sixteen columns.",
                    "표 인자의 열은 하나 이상 열여섯 이하다"
                ),
            );
            return None;
        }
        let mut seen: Vec<Name> = Vec::new();
        let mut columns = Vec::with_capacity(items.len());
        for item in items {
            let Some(table) = self.findings.table(item) else {
                columns.push(None);
                continue;
            };
            let keys = slots(table, ["name", "type"]);
            self.findings.unknown_keys(&keys.unknown);
            let [name, value_type] = keys.found;
            let name = self
                .findings
                .required(table, name, 0, "name")
                .and_then(|entry| {
                    let name = self.findings.value_name(&entry.value)?;
                    if seen.contains(&name) {
                        self.findings.report(
                            CatalogKind::MemberDuplicate,
                            entry.value.range,
                            wording!(
                                "Duplicate column name: {}",
                                "열 이름이 두 번 나온다: `{}`",
                                name.as_str()
                            ),
                        );
                        return None;
                    }
                    seen.push(name.clone());
                    Some(name)
                });
            let value_type = self
                .findings
                .required(table, value_type, 1, "type")
                .and_then(|entry| {
                    let text = self.findings.text(&entry.value)?;
                    let result = type_word_text(text, TypePlace::Any, self.units).and_then(
                        |found| match found {
                            ValueType::Quantity(_)
                            | ValueType::Int
                            | ValueType::Bool
                            | ValueType::Enum(_) => Ok(found),
                            _ => Err(crate::findings::Fail::new(
                                CatalogKind::ValueType,
                                wording!(
                                    "A column is a quantity, int, bool or an enumeration: {text}",
                                    "열의 타입은 양, `int`, `bool`, 열거다: `{text}`"
                                ),
                            )),
                        },
                    );
                    self.findings.kept(entry.value.range, result)
                });
            columns.push((|| {
                Some(TableColumn {
                    name: name?,
                    value_type: value_type?,
                })
            })());
        }
        all(columns)
    }

    /// A `session` table of the root or of a group: one session per key, in file order, each put
    /// in the declarations.
    pub(crate) fn sessions(&mut self, value: &TreeValue, group: Option<&Name>) -> Option<()> {
        let table = self.findings.table(value)?;
        let mut whole = true;
        for entry in &table.entries {
            match self.session(entry, group) {
                Some(session) => self.resources.sessions.push(session),
                None => whole = false,
            }
        }
        whole.then_some(())
    }

    /// One session (`hbs_catalog.md`, "P3-C1", the table of a session's keys).
    fn session(&mut self, entry: &TreeEntry, group: Option<&Name>) -> Option<Session> {
        let declared = self.declared;
        let name = self.findings.key_name(entry);
        let table = self.findings.table(&entry.value)?;
        let keys = slots(table, SESSION_KEYS);
        self.findings.unknown_keys(&keys.unknown);
        let [
            effect,
            resides,
            ends,
            max_live,
            param,
            update,
            field,
            poll_period,
            stopped_by,
            artifacts,
            title,
            help,
        ] = keys.found;
        let effect = self
            .findings
            .required(table, effect, 0, "effect")
            .and_then(|entry| self.session_effect(&entry.value));
        let resides_entry = resides;
        let resides = self
            .findings
            .required(table, resides, 1, "resides")
            .and_then(|entry| self.resides(&entry.value));
        let ends = self
            .findings
            .required(table, ends, 2, "ends")
            .and_then(|entry| self.ends(&entry.value));
        let max_live = self
            .findings
            .required(table, max_live, 3, "max_live")
            .and_then(|entry| self.max_live(&entry.value));
        let params = match param {
            None => Some(Parameters::default()),
            Some(entry) => self.params(&entry.value, Owner::Session),
        };
        let session_params = declared
            .session(entry.key.as_str())
            .map_or_else(Written::broken, |session| session.params.clone());
        let update = match update {
            None => Some(Vec::new()),
            Some(entry) => self.names(&entry.value, false, |name| {
                (session_params.lookup(name) == Lookup::Undeclared).then(|| {
                    (
                        CatalogKind::ParamUnknown,
                        wording!(
                            "{name} is not a parameter of this session.",
                            "이 세션의 인자가 아니다: `{name}`"
                        ),
                    )
                })
            }),
        };
        let fields = match field {
            None => Some(Vec::new()),
            Some(entry) => self.session_fields(&entry.value),
        };
        // `poll_period` is the period of the field reads: required with fields, not taken without.
        let poll_period = match (field, poll_period) {
            (Some(_), poll_period) => self
                .findings
                .required(table, poll_period, POLL_PERIOD_PLACE, "poll_period")
                .and_then(|entry| self.duration(&entry.value))
                .map(Some),
            (None, Some(entry)) => {
                self.findings.unknown_keys(&[entry]);
                None
            }
            (None, None) => Some(None),
        };
        let stopped_by = self.stopped_by(resides, resides_entry, stopped_by, group);
        let artifacts = match artifacts {
            None => Some(Vec::new()),
            Some(entry) => self.artifacts(&entry.value),
        };
        let title = self.optional(title, |decoder, value| decoder.string(value));
        let help = self.optional(help, |decoder, value| decoder.string(value));
        let params = params?;
        Some(Session {
            name: name?,
            group: group.cloned(),
            effect: effect?,
            resides: resides?,
            ends: ends?,
            max_live: max_live?,
            params: params.params,
            update: update?,
            fields: fields?,
            poll_period: poll_period?,
            stopped_by: stopped_by?,
            tables: params.tables,
            artifacts: artifacts?,
            title: title?,
            help: help?,
        })
    }

    /// A session's `effect`: one class that is not `de_energize` (a session is no safe-side
    /// action on any role); the form by safe side is `value-type`.
    fn session_effect(&mut self, value: &TreeValue) -> Option<EffectClass> {
        if let TreeKind::Text(_) = &value.kind {
            let class = self.effect_class(value)?;
            if class == EffectClass::DeEnergize {
                self.findings.report(
                    CatalogKind::ValueType,
                    value.range,
                    wording!(
                        "A session cannot be de_energize: it is no safe-side action on any role.",
                        "세션은 `de_energize`일 수 없다. 어느 역할에서도 안전 쪽 동작이 아니다"
                    ),
                );
                return None;
            }
            return Some(class);
        }
        self.findings.report(
            CatalogKind::ValueType,
            value.range,
            wording!(
                |lang| "A session's effect is one effect class, found {}.",
                "세션의 효과는 효과 등급 철자 하나다. 쓴 값: {}",
                crate::findings::written(&value.kind, lang)
            ),
        );
        None
    }

    fn resides(&mut self, value: &TreeValue) -> Option<Resides> {
        let text = self.findings.text(value)?;
        match text {
            "adapter" => Some(Resides::Adapter),
            "device" => Some(Resides::Device),
            other => {
                self.findings.report(
                    CatalogKind::ValueType,
                    value.range,
                    wording!(
                        "Unknown resides word {other}. Expected adapter or device.",
                        "`resides` 낱말이 아니다: `{other}`. 낱말은 `adapter`, `device`다"
                    ),
                );
                None
            }
        }
    }

    fn ends(&mut self, value: &TreeValue) -> Option<Ends> {
        let text = self.findings.text(value)?;
        match text {
            "until_stop" => Some(Ends::UntilStop),
            "self" => Some(Ends::ByItself),
            other => {
                self.findings.report(
                    CatalogKind::ValueType,
                    value.range,
                    wording!(
                        "Unknown ends word {other}. Expected until_stop or self.",
                        "`ends` 낱말이 아니다: `{other}`. 낱말은 `until_stop`, `self`다"
                    ),
                );
                None
            }
        }
    }

    fn max_live(&mut self, value: &TreeValue) -> Option<u32> {
        let live = match &value.kind {
            TreeKind::Integer(live) => u32::try_from(*live)
                .ok()
                .filter(|live| (1..=MAX_LIVE_SESSIONS).contains(live)),
            _ => None,
        };
        if live.is_none() {
            self.findings.report(
                CatalogKind::ValueType,
                value.range,
                wording!(
                    |lang| "Expected an integer from 1 to {MAX_LIVE_SESSIONS}, found {}.",
                    "이 자리는 1부터 {MAX_LIVE_SESSIONS}까지의 정수를 받는다. 쓴 값: {}",
                    crate::findings::written(&value.kind, lang)
                ),
            );
        }
        live
    }

    /// A session's `field` table: one field per key, one or more (an empty table is `value-type`,
    /// as a reading's), each with its `origin`. The name `state`
    /// is the handle read's own (`member-duplicate` on the key).
    fn session_fields(&mut self, value: &TreeValue) -> Option<Vec<crate::session::SessionField>> {
        let table = self.findings.table(value)?;
        // As a reading's `field` table, one field or more: the poll period goes with the fields.
        if table.entries.is_empty() {
            self.findings.empty(value.range);
            return None;
        }
        let fields = table
            .entries
            .iter()
            .map(|entry| {
                if entry.key == STATE {
                    self.findings.report(
                        CatalogKind::MemberDuplicate,
                        entry.key_range,
                        wording!(
                            "state is the field of every handle read h.state; a session cannot declare it.",
                            "`state`는 핸들 읽기 `h.state`의 자리다. 세션의 필드로 선언하지 않는다"
                        ),
                    );
                    self.session_field(entry);
                    return None;
                }
                self.session_field(entry)
            })
            .collect();
        all(fields)
    }

    /// `stopped_by` (the rule of the stopping verb, `session-stop-unfit`): a device-resident
    /// session names a verb of the type (`member-unknown`), whose group, effect and parameters are
    /// held once every verb is decoded ([`Decoder::stop_rule`]); without it the finding is on the
    /// `resides` value. An adapter-resident session names none: the finding is on the value.
    fn stopped_by(
        &mut self,
        resides: Option<Resides>,
        resides_entry: Option<&TreeEntry>,
        stopped_by: Option<&TreeEntry>,
        group: Option<&Name>,
    ) -> Option<Option<Name>> {
        match (resides, stopped_by) {
            (Some(Resides::Device), None) => {
                if let Some(entry) = resides_entry {
                    self.findings.report(
                        CatalogKind::SessionStopUnfit,
                        entry.value.range,
                        wording!(
                            "A device-resident session needs stopped_by: a verb that stops it without a handle.",
                            "장비에 사는 세션에는 핸들 없이 멈추는 동작 `stopped_by`가 있어야 한다"
                        ),
                    );
                }
                None
            }
            (Some(Resides::Adapter), Some(entry)) => {
                self.findings.report(
                    CatalogKind::SessionStopUnfit,
                    entry.value.range,
                    wording!(
                        "An adapter-resident session ends with its adapter; it names no stopping verb.",
                        "어댑터와 함께 끝나는 세션에는 멈추는 동작이 따로 없다"
                    ),
                );
                None
            }
            (_, None) => Some(None),
            (resides, Some(entry)) => {
                let verb = self.findings.value_name(&entry.value)?;
                if self.declared.verbs.lookup(verb.as_str()) == Lookup::Undeclared {
                    self.findings.report(
                        CatalogKind::MemberUnknown,
                        entry.value.range,
                        wording!(
                            "stopped_by names an action outside this type: {}",
                            "`stopped_by`의 값이 이 타입의 동작이 아니다: `{}`",
                            verb.as_str()
                        ),
                    );
                } else if resides == Some(Resides::Device) {
                    self.stops.push(StopCheck {
                        group: group.cloned(),
                        verb: verb.clone(),
                        range: entry.value.range,
                    });
                }
                Some(Some(verb))
            }
        }
    }

    /// The rule of the stopping verb over the decoded verbs: of the session's group, `de_energize`
    /// on every role, without a parameter. A verb that did not decode is not looked at.
    pub(crate) fn stop_rule(&mut self) {
        for check in std::mem::take(&mut self.stops) {
            let Some(verb) = self
                .decoded_verbs
                .iter()
                .find(|verb| verb.name == check.verb)
            else {
                continue;
            };
            let de_energize = match verb.effect {
                EffectDecl::Always(class) => class == EffectClass::DeEnergize,
                EffectDecl::BySafeSide {
                    toward_safe,
                    otherwise,
                } => toward_safe == EffectClass::DeEnergize && otherwise == EffectClass::DeEnergize,
            };
            if verb.group == check.group && de_energize && verb.params.is_empty() {
                continue;
            }
            self.findings.report(
                CatalogKind::SessionStopUnfit,
                check.range,
                wording!(
                    "The stopping verb {} must be of the session's group, de_energize on every role and without parameters.",
                    "멈추는 동작은 세션과 같은 그룹이고, 모든 역할에서 `de_energize`이며, 매개변수가 없어야 한다: `{}`",
                    check.verb.as_str()
                ),
            );
        }
    }

    /// `[twin.session.<s>]`: one entry per session of the type, each put in the declarations.
    pub(crate) fn twin_sessions(&mut self, value: &TreeValue) -> Option<()> {
        let table = self.findings.table(value)?;
        let mut whole = true;
        for entry in &table.entries {
            match self.twin_session(entry) {
                Some(session) => self.resources.twin_sessions.push(session),
                None => whole = false,
            }
        }
        whole.then_some(())
    }

    fn twin_session(&mut self, entry: &TreeEntry) -> Option<TwinSession> {
        let declared = self.declared;
        let name = self.findings.key_name(entry);
        let session = match &name {
            Some(session)
                if self.refer_key(
                    entry,
                    declared.sessions.lookup(session.as_str()),
                    wording!("session", "세션이"),
                ) =>
            {
                declared.session(session.as_str())
            }
            _ => None,
        };
        let params = session.map_or_else(Written::broken, |session| session.twin_params());
        let fields = session.map_or_else(Written::broken, |session| session.fields.clone());
        let table = self.findings.table(&entry.value)?;
        let keys = slots(table, TWIN_SESSION_KEYS);
        self.findings.unknown_keys(&keys.unknown);
        let [every, lasts, set_entry, emit_entry, fields_entry] = keys.found;
        let every = self.optional(every, |decoder, value| decoder.tick(value, session));
        let lasts = match session.and_then(|session| session.ends) {
            Some("self") => self
                .findings
                .required(table, lasts, 1, "lasts")
                .and_then(|entry| self.tick(&entry.value, session))
                .map(Some),
            Some("until_stop") => match lasts {
                Some(entry) => {
                    self.findings.unknown_keys(&[entry]);
                    None
                }
                None => Some(None),
            },
            _ => self.optional(lasts, |decoder, value| decoder.tick(value, session)),
        };
        let set = match set_entry {
            None => Some(Vec::new()),
            Some(entry) => self.sets(&entry.value, Params::Of(&params)),
        };
        let emit = match emit_entry {
            None => Some(Vec::new()),
            Some(entry) => self.emits(&entry.value, Params::Of(&params)),
        };
        let values = match fields_entry {
            None => Some(Vec::new()),
            Some(entry) => self.twin_session_fields(&entry.value, &fields, &params),
        };
        let decoded = TwinSession {
            session: name?,
            every: every?,
            lasts: lasts?,
            set: set?,
            emit: emit?,
            fields: values?,
        };
        let fit = SessionFit::of(&decoded, set_entry, emit_entry, fields_entry);
        self.session_fits.push(fit);
        Some(decoded)
    }

    /// `every` or `lasts` of a twin session: `{p}`, a duration parameter of the session that is
    /// not a secret (`twin-name-unknown`), or a duration above zero (`value-type`).
    fn tick(
        &mut self,
        value: &TreeValue,
        session: Option<&crate::declared::SessionDeclared<'_>>,
    ) -> Option<TwinExpr> {
        let text = self.findings.text(value)?;
        if let Some(inside) = text
            .strip_prefix('{')
            .and_then(|rest| rest.strip_suffix('}'))
        {
            let param = self.findings.name(inside, value.range)?;
            let unknown = session.is_some_and(|session| {
                session.duration_param(inside) == Lookup::Undeclared
                    || session.twin_params().lookup(inside) == Lookup::Undeclared
            });
            if unknown {
                self.findings.report(
                    CatalogKind::TwinNameUnknown,
                    value.range,
                    wording!(
                        "{{{inside}}} is not a duration parameter of this session.",
                        "이 세션의 시간 인자가 아니다: `{{{inside}}}`"
                    ),
                );
                return None;
            }
            return Some(TwinExpr::Param(param));
        }
        let result = self.quantity_here(text).and_then(|time| {
            let above_zero = time.unit.dimension == Dimension::Duration
                && time.to_nanos().is_ok_and(|nanos| nanos.0 > 0);
            if above_zero {
                Ok(TwinExpr::Literal(Value::Quantity(time)))
            } else {
                Err(crate::findings::Fail::new(
                    CatalogKind::ValueType,
                    wording!(
                        "Expected a duration above zero or {{parameter}}: {text}",
                        "0보다 큰 시간도, `{{인자}}` 꼴도 아니다: `{text}`"
                    ),
                ))
            }
        });
        self.findings.kept(value.range, result)
    }

    /// `fields` of a twin session: a field of the session per key (`twin-name-unknown`), each an
    /// expression or `{ count = "ticks" }`.
    fn twin_session_fields(
        &mut self,
        value: &TreeValue,
        fields: &Written<'_>,
        params: &Written<'_>,
    ) -> Option<Vec<(Name, TwinSessionValue)>> {
        let table = self.findings.table(value)?;
        let values = table
            .entries
            .iter()
            .map(|field| {
                let name = self.findings.key_name(field);
                if name.is_some() && fields.lookup(&field.key) == Lookup::Undeclared {
                    self.findings.report(
                        CatalogKind::TwinNameUnknown,
                        field.key_range,
                        wording!(
                            "Unknown field of this session: {}",
                            "이 세션의 필드가 아니다: `{}`",
                            field.key
                        ),
                    );
                }
                let value = match &field.value.kind {
                    TreeKind::Table(counted) => {
                        self.ticks(counted).map(|()| TwinSessionValue::Ticks)
                    }
                    _ => self
                        .expression(&field.value, Params::Of(params))
                        .map(TwinSessionValue::Expr),
                };
                Some((name?, value?))
            })
            .collect();
        all(values)
    }

    /// `{ count = "ticks" }`: the one key `count`, the one word `ticks`.
    fn ticks(&mut self, table: &TreeTable) -> Option<()> {
        let keys = slots(table, ["count"]);
        self.findings.unknown_keys(&keys.unknown);
        let [count] = keys.found;
        let count = self.findings.required(table, count, 0, "count")?;
        let word = self.findings.text(&count.value)?;
        if word != "ticks" {
            self.findings.report(
                CatalogKind::ValueType,
                count.value.range,
                wording!(
                    "Unknown count word {word}. Expected ticks.",
                    "셈 낱말이 아니다: `{word}`. 낱말은 `ticks`다"
                ),
            );
            return None;
        }
        Some(())
    }

    /// `[twin.reading.<r>]` of an aggregate reading: only `fields` (`when`, `value`, `case`,
    /// `otherwise` are `key-conflict`), each field `{ aggregate = "<word>" [, field] }`. The
    /// primitives go to the declarations; their types are held once the readings are decoded
    /// ([`Decoder::aggregate_rule`]).
    pub(crate) fn twin_aggregate(&mut self, entry: &TreeEntry) -> Option<()> {
        let declared = self.declared;
        let reading = self.findings.key_name(entry);
        let of = declared.aggregated(&entry.key);
        let shape = declared.shape(&entry.key);
        let table = self.findings.table(&entry.value)?;
        let keys = slots(table, ["fields", "when", "value", "case", "otherwise"]);
        self.findings.unknown_keys(&keys.unknown);
        let [fields, when, value, case, otherwise] = keys.found;
        for written in [when, value, case, otherwise].into_iter().flatten() {
            self.findings.conflict(written, "fields");
        }
        let fields = self.findings.required(table, fields, 0, "fields")?;
        let fields = self.findings.table(&fields.value)?;
        let mut primitives = Vec::with_capacity(fields.entries.len());
        for field in &fields.entries {
            let name = self.findings.key_name(field);
            if name.is_some() && shape.field(&entry.key, &field.key) == Lookup::Undeclared {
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
            let primitive = self.primitive(&field.value, of);
            if let (Some(reading), Some(name), Some((primitive, range))) =
                (&reading, &name, &primitive)
            {
                self.aggregate_checks.push(AggregateCheck {
                    reading: reading.clone(),
                    field: name.clone(),
                    primitive: primitive.clone(),
                    range: *range,
                });
            }
            primitives.push((|| Some((name?, primitive?.0)))());
        }
        let primitives = all(primitives)?;
        if [when, value, case, otherwise].iter().any(Option::is_some) {
            return None;
        }
        self.resources.twin_aggregates.push((reading?, primitives));
        Some(())
    }

    /// `{ aggregate = "<word>" }` or `{ aggregate = "<word>", field = "<event field>" }`, and the
    /// range of the `aggregate` value.
    fn primitive(
        &mut self,
        value: &TreeValue,
        of: Option<&str>,
    ) -> Option<(TwinAggregate, ByteRange)> {
        let table = self.findings.table(value)?;
        let keys = slots(table, ["aggregate", "field"]);
        self.findings.unknown_keys(&keys.unknown);
        let [word, field] = keys.found;
        let word_entry = self.findings.required(table, word, 0, "aggregate")?;
        let word = self.findings.text(&word_entry.value)?;
        let range = word_entry.value.range;
        let with_field = |decoder: &mut Self| -> Option<Name> {
            let field = decoder.findings.required(table, field, 1, "field")?;
            let name = decoder.findings.value_name(&field.value)?;
            if let Some(of) = of
                && decoder.declared.shape(of).field(of, name.as_str()) == Lookup::Undeclared
            {
                decoder.findings.report(
                    CatalogKind::TwinNameUnknown,
                    field.value.range,
                    wording!(
                        "{} is not a field of the aggregated reading {of}.",
                        "모으는 읽기 `{of}`의 필드가 아니다: `{}`",
                        name.as_str()
                    ),
                );
                return None;
            }
            Some(name)
        };
        let without_field = |decoder: &mut Self| -> Option<()> {
            match field {
                Some(entry) => {
                    decoder.findings.unknown_keys(&[entry]);
                    None
                }
                None => Some(()),
            }
        };
        let primitive = match word {
            "count" => without_field(self).map(|()| TwinAggregate::Count),
            "max_gap" => without_field(self).map(|()| TwinAggregate::MaxGap),
            "min" => with_field(self).map(|field| TwinAggregate::Min { field }),
            "max" => with_field(self).map(|field| TwinAggregate::Max { field }),
            other => {
                self.findings.report(
                    CatalogKind::ValueType,
                    range,
                    wording!(
                        "Unknown aggregate word {other}. Expected count, min, max or max_gap.",
                        "모으기 낱말이 아니다: `{other}`. 낱말은 `count`, `min`, `max`, `max_gap`이다"
                    ),
                );
                None
            }
        };
        Some((primitive?, range))
    }

    /// Keeps the `filter` of a parameter of an aggregate reading for [`Decoder::filter_rule`].
    pub(crate) fn keep_filter(
        &mut self,
        owner: Owner<'_>,
        value_type: Option<&ValueType>,
        filter: Option<&Option<Name>>,
        entry: Option<&TreeEntry>,
    ) {
        if let Owner::Reading {
            class: Class::Level,
            aggregate_of: Some(Some(of)),
            ..
        } = owner
            && let (Some(value_type), Some(Some(field)), Some(entry)) = (value_type, filter, entry)
        {
            self.filter_checks.push(FilterCheck {
                value_type: value_type.clone(),
                of: of.to_owned(),
                field: field.clone(),
                range: entry.value.range,
            });
        }
    }

    /// The types of the filters of the aggregate readings (`hbs_catalog.md`, "P3-C1"): the type of
    /// the parameter is that of the event field it is held against, or both are enumerations.
    /// Values of other types are never equal, so such a filter would leave no item. An event
    /// reading that did not decode is not looked at.
    pub(crate) fn filter_rule(&mut self, readings: &[&Reading]) {
        for check in std::mem::take(&mut self.filter_checks) {
            let field = readings
                .iter()
                .find(|reading| reading.name.as_str() == check.of)
                .and_then(|of| of.fields.iter().find(|field| field.name == check.field));
            let Some(field) = field else {
                continue;
            };
            let comparable = check.value_type == field.value_type
                || matches!(
                    (&check.value_type, &field.value_type),
                    (ValueType::Enum(_), ValueType::Enum(_))
                );
            if !comparable {
                self.findings.report(
                    CatalogKind::AggregateInvalid,
                    check.range,
                    wording!(
                        "The parameter does not have the type of the event field {}: no item would ever match.",
                        "인자의 타입이 사건 필드 `{}`의 타입과 다르다. 맞는 항목이 있을 수 없다",
                        check.field.as_str()
                    ),
                );
            }
        }
    }

    /// The types of the twin's aggregate fields (`hbs_catalog.md`, "P3-C1"): `count` an `int`,
    /// `max_gap` a duration whose unit holds every time of the virtual clock exactly, `min` and
    /// `max` the type of the event field, an integer or a quantity. A reading that did not decode
    /// is not looked at.
    pub(crate) fn aggregate_rule(&mut self, readings: &[&Reading]) {
        let declared = self.declared;
        for check in std::mem::take(&mut self.aggregate_checks) {
            let field = readings
                .iter()
                .find(|reading| reading.name == check.reading)
                .and_then(|reading| {
                    reading
                        .fields
                        .iter()
                        .find(|field| field.name == check.field)
                });
            let Some(field) = field else {
                continue;
            };
            let wanted = match &check.primitive {
                TwinAggregate::Count => Some(ValueType::Int),
                TwinAggregate::MaxGap => Some(ValueType::Quantity(Dimension::Duration)),
                TwinAggregate::Min { field } | TwinAggregate::Max { field } => declared
                    .aggregated(check.reading.as_str())
                    .and_then(|of| readings.iter().find(|reading| reading.name.as_str() == of))
                    .and_then(|of| of.fields.iter().find(|candidate| candidate.name == *field))
                    .map(|of| of.value_type.clone()),
            };
            let Some(wanted) = wanted else {
                continue;
            };
            let fault = if wanted != field.value_type {
                wording!(
                    "The primitive's value does not have the type of the field {}.",
                    "이 모으기의 값은 필드 `{}`의 타입이 아니다",
                    check.field.as_str()
                )
            } else {
                match &check.primitive {
                    TwinAggregate::Min { field } | TwinAggregate::Max { field }
                        if !matches!(wanted, ValueType::Int | ValueType::Quantity(_)) =>
                    {
                        wording!(
                            "min and max take an integer or a quantity; the event field {} is neither.",
                            "`min`과 `max`는 정수나 양을 받는다. 사건 필드 `{}`의 타입은 어느 쪽도 아니다",
                            field.as_str()
                        )
                    }
                    TwinAggregate::MaxGap
                        if field
                            .unit
                            .as_ref()
                            .is_some_and(|unit| !self.holds_every_time(unit)) =>
                    {
                        wording!(
                            "The unit of the field {} does not hold every time in ns exactly.",
                            "필드 `{}`의 단위는 `ns`의 시간을 늘 정확히 나타내지 못한다",
                            check.field.as_str()
                        )
                    }
                    _ => continue,
                }
            };
            self.findings
                .report(CatalogKind::ValueType, check.range, fault);
        }
    }

    /// Whether a quantity in `unit` holds every time of the virtual clock, a whole number of
    /// nanoseconds, exactly: the shortest one and the longest one (`min` holds no nanosecond).
    fn holds_every_time(&self, unit: &Unit) -> bool {
        let Some(nanosecond) = self.product.lookup("ns") else {
            return false;
        };
        [1, u64::MAX].into_iter().all(|nanos| {
            Decimal::from_parts(i128::from(nanos), 0).is_some_and(|value| {
                let time = Quantity {
                    value,
                    unit: nanosecond.clone(),
                };
                time.convert(unit).is_ok()
            })
        })
    }
}

/// Whether the reading `entry` of the twin is an aggregate reading of the type, as written.
pub(crate) fn is_aggregate(declared: &crate::declared::Declared<'_>, entry: &TreeEntry) -> bool {
    declared
        .reading(&entry.key)
        .is_some_and(|reading| reading.aggregate)
}

/// The kinds of the twin entries a type with a device-resident session lacks: the stopping verb of
/// each such session the twin declares (`hbs_catalog.md`, "P3-C1", 16.9).
pub(crate) fn missing_stop_entries(
    declared: &crate::declared::Declared<'_>,
    twin: &TreeTable,
) -> Vec<String> {
    let twin_sessions = Written::keys(twin.get("session"));
    let twin_verbs = Written::keys(twin.get("verb"));
    let mut missing = Vec::new();
    for session in declared.session_list() {
        let (Some("device"), Some(verb)) = (session.resides, session.stopped_by) else {
            continue;
        };
        if twin_sessions.lookup(session.name) == Lookup::Declared
            && declared.verbs.lookup(verb) == Lookup::Declared
            && twin_verbs.lookup(verb) == Lookup::Undeclared
        {
            missing.push(format!("[twin.verb.{verb}]"));
        }
    }
    missing
}
