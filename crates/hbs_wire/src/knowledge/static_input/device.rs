use super::*;
use hbs_script::{ConditionTest, Operand, ValueExpr};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Device {
    id: String,
    per_channel: bool,
    safe: Safe,
    limits: Vec<String>,
    groups: Vec<String>,
    verbs: Vec<Verb>,
    readings: Vec<Reading>,
    streams: Vec<Stream>,
    /// What the protecting groups declare (judgment D-26), carried so that the restored type
    /// keeps them. Absent when the type has no protecting group: a device of a snapshot
    /// written before the member is read as one without, and the bytes of such a device do not
    /// change.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    protections: Vec<Protection>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Protection {
    group: String,
    protects: Protects,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Protects {
    Hardware,
    Watchdog { armed: Option<Armed> },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Armed {
    reading: String,
    field: String,
    word: String,
}
impl Protection {
    fn capture(p: &cat::GroupProtection) -> Self {
        Self {
            group: p.group.as_str().into(),
            protects: match &p.protects {
                cat::Protects::Hardware => Protects::Hardware,
                cat::Protects::Watchdog { armed } => Protects::Watchdog {
                    armed: armed.as_ref().map(|a| Armed {
                        reading: a.reading.as_str().into(),
                        field: a.field.as_str().into(),
                        word: a.word.as_str().into(),
                    }),
                },
            },
        }
    }
    fn restore(&self) -> Result<cat::GroupProtection> {
        Ok(cat::GroupProtection {
            group: name(&self.group)?,
            protects: match &self.protects {
                Protects::Hardware => cat::Protects::Hardware,
                Protects::Watchdog { armed } => cat::Protects::Watchdog {
                    armed: armed
                        .as_ref()
                        .map(|a| {
                            Ok::<_, String>(cat::WatchdogArmed {
                                reading: name(&a.reading)?,
                                field: name(&a.field)?,
                                word: name(&a.word)?,
                            })
                        })
                        .transpose()?,
                },
            },
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Safe {
    None,
    Fixed(Reach),
    ByRole {
        positions: Vec<(String, Option<Reach>)>,
        default: Option<String>,
    },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reach {
    verb: String,
    condition: String,
}
fn condition_value(v: &ValueExpr) -> Result<String> {
    Ok(match v {
        ValueExpr::Number(n) => n.to_string(),
        ValueExpr::Quantity { number, unit } => format!("{number} {}", unit.value),
        ValueExpr::Word(n) => n.as_str().into(),
        ValueExpr::Integer { .. } => {
            return Err("Encoded address or integer in safety predicate withheld".into());
        }
        ValueExpr::Text(s) => serde_json::to_string(s).map_err(|e| e.to_string())?,
        ValueExpr::Bytes(v) => format!(
            "hex\"{}\"",
            v.iter()
                .map(|b| format!("{b:02x}"))
                .collect::<Vec<_>>()
                .join(" ")
        ),
        ValueExpr::Toleranced { center, tolerance } => format!(
            "{} +- {}",
            condition_value(&center.value)?,
            condition_value(&tolerance.value)?
        ),
        _ => return Err("Non-public safety predicate".into()),
    })
}
impl Reach {
    fn capture(v: &cat::SafeState) -> Result<Self> {
        let Operand::Bare(n) = &v.confirm.left else {
            return Err("Safety predicate does not name a declared reading".into());
        };
        let cond = match &v.confirm.test {
            ConditionTest::Compare { op, value } => {
                format!("{} {}", op.value.as_str(), condition_value(&value.value)?)
            }
            ConditionTest::InRange { low, high } => format!(
                "in {} .. {}",
                condition_value(&low.value)?,
                condition_value(&high.value)?
            ),
            _ => return Err("Unsupported declared safety predicate".into()),
        };
        Ok(Self {
            verb: v.verb.as_str().into(),
            condition: format!("{} {cond}", n.value.as_str()),
        })
    }
    fn restore(&self) -> Result<cat::SafeState> {
        Ok(cat::SafeState {
            verb: name(&self.verb)?,
            confirm: hbs_script::parse_condition(&self.condition).map_err(|d| {
                d.message_in(hbs_schema::language::Language::English)
                    .to_owned()
            })?,
        })
    }
}
impl Safe {
    fn capture(s: &cat::SafeDecl) -> Result<Self> {
        Ok(match s {
            cat::SafeDecl::None => Self::None,
            cat::SafeDecl::Fixed(r) => Self::Fixed(Reach::capture(r)?),
            cat::SafeDecl::ByRole { positions, default } => Self::ByRole {
                positions: positions
                    .iter()
                    .map(|p| {
                        Ok((
                            p.word.as_str().into(),
                            p.reach.as_ref().map(Reach::capture).transpose()?,
                        ))
                    })
                    .collect::<Result<_>>()?,
                default: raw_name(default),
            },
        })
    }
    fn restore(&self) -> Result<cat::SafeDecl> {
        Ok(match self {
            Self::None => cat::SafeDecl::None,
            Self::Fixed(r) => cat::SafeDecl::Fixed(r.restore()?),
            Self::ByRole { positions, default } => cat::SafeDecl::ByRole {
                positions: positions
                    .iter()
                    .map(|(word, r)| {
                        Ok(cat::SafePosition {
                            word: name(word)?,
                            reach: r.as_ref().map(Reach::restore).transpose()?,
                        })
                    })
                    .collect::<Result<_>>()?,
                default: opt_name(default)?,
            },
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Effect {
    Always(String),
    BySafeSide {
        toward_safe: String,
        otherwise: String,
    },
}
impl Effect {
    fn capture(e: cat::EffectDecl) -> Self {
        match e {
            cat::EffectDecl::Always(c) => Self::Always(c.as_str().into()),
            cat::EffectDecl::BySafeSide {
                toward_safe,
                otherwise,
            } => Self::BySafeSide {
                toward_safe: toward_safe.as_str().into(),
                otherwise: otherwise.as_str().into(),
            },
        }
    }
    fn restore(&self) -> Result<cat::EffectDecl> {
        Ok(match self {
            Self::Always(e) => cat::EffectDecl::Always(effect(e)?),
            Self::BySafeSide {
                toward_safe,
                otherwise,
            } => cat::EffectDecl::BySafeSide {
                toward_safe: effect(toward_safe)?,
                otherwise: effect(otherwise)?,
            },
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Timing {
    Immediate,
    Blocks(String),
    DeviceTimed(Option<String>),
    Uninterruptible,
}
impl Timing {
    pub(super) fn capture(t: &cat::Timing) -> Self {
        match t {
            cat::Timing::Immediate => Self::Immediate,
            cat::Timing::Uninterruptible => Self::Uninterruptible,
            cat::Timing::Blocks { by } => Self::Blocks(by.as_str().into()),
            cat::Timing::DeviceTimed { by } => Self::DeviceTimed(raw_name(by)),
        }
    }
    pub(super) fn restore(&self) -> Result<cat::Timing> {
        Ok(match self {
            Self::Immediate => cat::Timing::Immediate,
            Self::Uninterruptible => cat::Timing::Uninterruptible,
            Self::Blocks(by) => cat::Timing::Blocks { by: name(by)? },
            Self::DeviceTimed(by) => cat::Timing::DeviceTimed { by: opt_name(by)? },
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Field {
    name: String,
    ty: FieldType,
    unit: Option<String>,
    limit: Option<String>,
    unknown: Vec<String>,
}
impl Field {
    fn capture(f: &cat::ReadingField, u: &UnitTable) -> Result<Self> {
        Ok(Self {
            name: f.name.as_str().into(),
            ty: FieldType::capture(&f.value_type, u)?,
            unit: f.unit.as_ref().map(|u| u.symbol.clone()),
            limit: raw_name(&f.limit),
            unknown: raw_names(&f.not_known),
        })
    }
    fn restore(&self, u: &UnitTable) -> Result<cat::ReadingField> {
        Ok(cat::ReadingField {
            name: name(&self.name)?,
            value_type: self.ty.restore(u)?,
            unit: self.unit.as_deref().map(|s| unit(s, u)).transpose()?,
            limit: opt_name(&self.limit)?,
            not_known: names(&self.unknown)?,
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Verb {
    name: String,
    group: Option<String>,
    effect: Effect,
    params: Vec<Argument>,
    outputs: Vec<Field>,
    requires_fresh: Vec<String>,
    confirmed_by: Option<String>,
    pair: Option<String>,
    released_by: Option<String>,
    spans: Vec<(String, u64)>,
    timing: Option<Timing>,
    typical: Option<u64>,
}
impl Verb {
    fn capture(v: &cat::Verb, u: &UnitTable) -> Result<Self> {
        Ok(Self {
            name: v.name.as_str().into(),
            group: raw_name(&v.group),
            effect: Effect::capture(v.effect),
            params: arguments(&v.params, u)?,
            outputs: v
                .outputs
                .iter()
                .map(|f| Field::capture(f, u))
                .collect::<Result<_>>()?,
            requires_fresh: raw_names(&v.requires_fresh),
            confirmed_by: raw_name(&v.confirmed_by),
            pair: raw_name(&v.pair),
            released_by: raw_name(&v.released_by),
            spans: v
                .spans
                .iter()
                .map(|s| (s.param.as_str().into(), s.bytes))
                .collect(),
            timing: v.timing.as_ref().map(Timing::capture),
            typical: v.typical.map(|n| n.0),
        })
    }
    fn restore(&self, u: &UnitTable) -> Result<cat::Verb> {
        Ok(cat::Verb {
            name: name(&self.name)?,
            group: opt_name(&self.group)?,
            effect: self.effect.restore()?,
            params: params(&self.params, u)?,
            outputs: self
                .outputs
                .iter()
                .map(|f| f.restore(u))
                .collect::<Result<_>>()?,
            requires_fresh: names(&self.requires_fresh)?,
            confirmed_by: opt_name(&self.confirmed_by)?,
            pair: opt_name(&self.pair)?,
            released_by: opt_name(&self.released_by)?,
            spans: self
                .spans
                .iter()
                .map(|(p, b)| {
                    Ok(cat::WriteSpan {
                        param: name(p)?,
                        bytes: *b,
                    })
                })
                .collect::<Result<_>>()?,
            timing: self.timing.as_ref().map(Timing::restore).transpose()?,
            typical: self.typical.map(Nanos),
            title: None,
            help: None,
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reading {
    name: String,
    group: Option<String>,
    class: String,
    origin: String,
    fields: Vec<Field>,
    default: Option<String>,
    params: Vec<Argument>,
    poll_period: Option<u64>,
    derived: Option<(String, String)>,
}
impl Reading {
    fn capture(r: &cat::Reading, u: &UnitTable) -> Result<Self> {
        Ok(Self {
            name: r.name.as_str().into(),
            group: raw_name(&r.group),
            class: class_word(r.class),
            origin: r.origin.as_str().into(),
            fields: r
                .fields
                .iter()
                .map(|f| Field::capture(f, u))
                .collect::<Result<_>>()?,
            default: raw_name(&r.default_field),
            params: arguments(&r.params, u)?,
            poll_period: r.poll_period.map(|v| v.0),
            derived: r
                .derived
                .as_ref()
                .map(|d| (d.from.as_str().into(), d.extract.as_str().into())),
        })
    }
    fn restore(&self, u: &UnitTable) -> Result<cat::Reading> {
        Ok(cat::Reading {
            name: name(&self.name)?,
            group: opt_name(&self.group)?,
            class: class(&self.class)?,
            origin: origin(&self.origin)?,
            fields: self
                .fields
                .iter()
                .map(|f| f.restore(u))
                .collect::<Result<_>>()?,
            default_field: opt_name(&self.default)?,
            params: params(&self.params, u)?,
            poll_period: self.poll_period.map(Nanos),
            derived: self
                .derived
                .as_ref()
                .map(|(f, e)| {
                    Ok::<_, String>(cat::Derived {
                        from: name(f)?,
                        extract: name(e)?,
                    })
                })
                .transpose()?,
            title: None,
            help: None,
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stream {
    name: String,
    group: Option<String>,
    records: Option<String>,
    params: Vec<Argument>,
}
impl Device {
    pub(super) fn capture(t: &cat::DeviceType, u: &UnitTable) -> Result<Self> {
        Ok(Self {
            id: t.id.to_string(),
            per_channel: t.per_channel,
            safe: Safe::capture(&t.safe)?,
            limits: raw_names(&t.limit_kinds),
            groups: raw_names(&t.groups),
            verbs: t
                .verbs
                .iter()
                .map(|v| Verb::capture(v, u))
                .collect::<Result<_>>()?,
            readings: t
                .readings
                .iter()
                .map(|r| Reading::capture(r, u))
                .collect::<Result<_>>()?,
            streams: t
                .streams
                .iter()
                .map(|s| {
                    Ok(Stream {
                        name: s.name.as_str().into(),
                        group: raw_name(&s.group),
                        records: raw_name(&s.records),
                        params: arguments(&s.params, u)?,
                    })
                })
                .collect::<Result<_>>()?,
            protections: t.protections.iter().map(Protection::capture).collect(),
        })
    }
    pub(super) fn restore(&self, u: &UnitTable) -> Result<cat::DeviceType> {
        Ok(cat::DeviceType {
            id: type_id(&self.id)?,
            per_channel: self.per_channel,
            safe: self.safe.restore()?,
            limit_kinds: names(&self.limits)?,
            groups: names(&self.groups)?,
            protections: self
                .protections
                .iter()
                .map(Protection::restore)
                .collect::<Result<_>>()?,
            verbs: self
                .verbs
                .iter()
                .map(|v| v.restore(u))
                .collect::<Result<_>>()?,
            readings: self
                .readings
                .iter()
                .map(|r| r.restore(u))
                .collect::<Result<_>>()?,
            streams: self
                .streams
                .iter()
                .map(|s| {
                    Ok(cat::Stream {
                        name: name(&s.name)?,
                        group: opt_name(&s.group)?,
                        records: opt_name(&s.records)?,
                        params: params(&s.params, u)?,
                        title: None,
                        help: None,
                    })
                })
                .collect::<Result<_>>()?,
            units: vec![],
            twin: None,
            title: None,
            help: None,
            resources: hbs_catalog::session::ResourceDecls::none(),
        })
    }
}
