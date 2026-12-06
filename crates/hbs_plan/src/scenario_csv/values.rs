use hbs_catalog::{
    CommandKind, CommandLookup, CsvCommand, CsvKey, CsvKind, EXPECTED_MAX, EXPECTED_MIN, Param,
    ReadingClass, Registry,
};
use hbs_schema::{Dimension, Name, Spanned, TypeId, Value, ValueType};
use hbs_script::{Argument, ValueExpr};
use hbs_text::{ByteRange, TextDocument};

use super::{Problem, Reason};

pub(super) struct Member<'a> {
    pub params: &'a [Param],
    pub expected: Option<&'a ValueType>,
}

/// Whether `name` is one of the names an expectation's value takes: `expected`, or an end of
/// its range (version 2, `expected_min` and `expected_max`).
pub(super) fn expected_name(name: &str) -> bool {
    matches!(name, "expected" | EXPECTED_MIN | EXPECTED_MAX)
}

/// The declaration a map entry names: a verb or a reading of its type, or (version 2) the group
/// or code command of a `call`, which takes no role.
pub(super) fn member<'a>(reg: &'a Registry, map: &CsvCommand) -> Result<Member<'a>, Problem> {
    if let CsvKind::Call(id) = &map.kind {
        let text = id.as_text();
        let def = match reg.command(&id.name) {
            CommandLookup::Found(def) => def,
            CommandLookup::Missing => {
                return Err((
                    Reason::Unresolved,
                    hbs_schema::language::LocalizedText::raw(text),
                ));
            }
            CommandLookup::Ambiguous(_) => {
                return Err((
                    Reason::Conflict,
                    hbs_schema::language::LocalizedText::raw(text),
                ));
            }
        };
        if def.id != *id {
            return Err((
                Reason::Conflict,
                hbs_schema::language::LocalizedText::raw(text),
            ));
        }
        // A call with `role = "none"` passes no role: a code command with roles, a group with
        // a role parameter, and a member of a type are no target of it.
        let roleless = match &def.kind {
            CommandKind::Group => true,
            CommandKind::Code { roles, .. } => roles.is_empty(),
            _ => false,
        };
        let role_param = def
            .params
            .iter()
            .any(|p| matches!(p.value_type, ValueType::Role(_)));
        if !roleless || role_param {
            return Err((
                Reason::Declaration,
                hbs_schema::language::LocalizedText::raw(text),
            ));
        }
        let m = Member {
            params: &def.params,
            expected: None,
        };
        declared_names(map, &m)?;
        return Ok(m);
    }
    let id = map.device.as_ref().ok_or_else(|| {
        (
            Reason::Declaration,
            hbs_schema::language::LocalizedText::raw(map.member.as_str().to_owned()),
        )
    })?;
    // The type of any selected pack (ADR 0066). One no selected pack gives (not installed, or
    // pinned to another major) refuses the rows of this entry alone: a pack declaration error.
    let device = reg
        .type_by_id(id)
        .ok_or_else(|| (Reason::Declaration, hbs_catalog::csv_unprovided(map, id)))?;
    let unavailable = || {
        (
            Reason::Unresolved,
            hbs_schema::human_text!("{0}.{1}", "{0}.{1}", id, map.member.as_str()),
        )
    };
    let m = match map.kind {
        CsvKind::Action => {
            let v = device.verb(&map.member).ok_or_else(unavailable)?;
            if let Some(g) = &v.group {
                return Err((
                    Reason::Structure,
                    hbs_schema::human_text!("needs group {}", "그룹 {} 필요", g.as_str()),
                ));
            }
            Member {
                params: &v.params,
                expected: None,
            }
        }
        CsvKind::Absent => {
            let r = device.reading(&map.member).ok_or_else(unavailable)?;
            if let Some(g) = &r.group {
                return Err((
                    Reason::Structure,
                    hbs_schema::human_text!("needs group {}", "그룹 {} 필요", g.as_str()),
                ));
            }
            // An absence (version 4) is of an event: the registry says what the reading is
            // (`scenario-csv.md` 「대응표 판 4」).
            if r.class != ReadingClass::Event {
                let name = map.names.first().map_or("", String::as_str);
                return Err((
                    Reason::Declaration,
                    hbs_schema::human_text!("{name} · absent / event", "{name} · absent / event"),
                ));
            }
            Member {
                params: &r.params,
                expected: None,
            }
        }
        CsvKind::Event | CsvKind::LevelEnd => {
            let r = device.reading(&map.member).ok_or_else(unavailable)?;
            if let Some(g) = &r.group {
                return Err((
                    Reason::Structure,
                    hbs_schema::human_text!("needs group {}", "그룹 {} 필요", g.as_str()),
                ));
            }
            if (map.kind == CsvKind::Event) != (r.class == ReadingClass::Event) {
                return Err((
                    Reason::Declaration,
                    hbs_schema::language::LocalizedText::raw(map.member.as_str().to_owned()),
                ));
            }
            let expected = match (&r.default_field, r.fields.as_slice()) {
                (Some(name), fields) => Some(
                    &fields
                        .iter()
                        .find(|f| f.name == *name)
                        .ok_or_else(unavailable)?
                        .value_type,
                ),
                (None, [field]) => Some(&field.value_type),
                (None, []) if r.derived.is_some() => None,
                _ => {
                    return Err((
                        Reason::Declaration,
                        hbs_schema::language::LocalizedText::raw(map.member.as_str().to_owned()),
                    ));
                }
            };
            Member {
                params: &r.params,
                expected,
            }
        }
        CsvKind::Wait | CsvKind::Call(_) => return Err(unavailable()),
    };
    declared_names(map, &m)?;
    Ok(m)
}

/// Every name the map gives an argument (a CSV key's, a constant's) is a parameter of the
/// member, or the expectation's value of a reading that has one.
fn declared_names(map: &CsvCommand, m: &Member<'_>) -> Result<(), Problem> {
    let expects = matches!(map.kind, CsvKind::Event | CsvKind::LevelEnd);
    for key in map.keys() {
        let special = expects && expected_name(key.name.as_str()) && m.expected.is_some();
        if !m.params.iter().any(|p| p.name == *key.name) && !special {
            return Err((
                Reason::Declaration,
                hbs_schema::language::LocalizedText::raw(key.name.as_str().to_owned()),
            ));
        }
    }
    for (name, _) in map.constants() {
        if !m.params.iter().any(|p| p.name == *name) {
            return Err((
                Reason::Declaration,
                hbs_schema::language::LocalizedText::raw(name.as_str().to_owned()),
            ));
        }
    }
    Ok(())
}

pub(super) fn expected_type<'a>(m: &Member<'a>, n: &Name) -> Option<&'a ValueType> {
    if expected_name(n.as_str()) && m.expected.is_some() {
        m.expected
    } else {
        m.params
            .iter()
            .find(|p| &p.name == n)
            .map(|p| &p.value_type)
    }
}
pub(super) fn from_cell(raw: &str, ty: &ValueType, reg: &Registry) -> Result<String, Problem> {
    let token = match ty {
        ValueType::Text => format!(
            "\"{}\"",
            raw.replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\n', "\\n")
                .replace('\r', "\\r")
                .replace('\t', "\\t")
        ),
        ValueType::Path | ValueType::Image => format!("'{}'", raw.replace('\'', "''")),
        ValueType::Bytes => format!("hex\"{raw}\""),
        _ => raw.to_owned(),
    };
    let invalid = || {
        (
            Reason::Params,
            hbs_schema::language::LocalizedText::raw(raw.to_owned()),
        )
    };
    if token.contains(['\n', '\r']) {
        return Err(invalid());
    }
    let expr = hbs_catalog::hbt_value(&token).ok_or_else(invalid)?;
    let bound = crate::value::literal(
        &Spanned {
            value: expr,
            range: ByteRange {
                start: 0,
                end: token.len(),
            },
        },
        ty,
        reg.units(),
    )
    .map_err(|_| invalid())?;
    if matches!(bound,Value::Text(ref s) | Value::Path(ref s) if s!=raw) {
        return Err(invalid());
    }
    Ok(token)
}

/// The `.hbt` token of the cell `raw` of the key `key` (version 2): the word its spelling is
/// (`words`), or the bare number with the key's unit (`unit`). A key without either reads the
/// cell as [`from_cell`] does. A spelling the table does not have, or a cell that is not a bare
/// number where a unit is given, is a parameter error: no word and no unit is guessed.
pub(super) fn from_key(
    raw: &str,
    key: CsvKey<'_>,
    ty: &ValueType,
    reg: &Registry,
) -> Result<String, Problem> {
    let invalid = || {
        (
            Reason::Params,
            hbs_schema::language::LocalizedText::raw(raw.to_owned()),
        )
    };
    if !key.words.is_empty() {
        let (_, word) = key
            .words
            .iter()
            .find(|(spelling, _)| spelling == raw)
            .ok_or_else(invalid)?;
        return from_cell(word.as_str(), ty, reg).map_err(|_| invalid());
    }
    if let Some(unit) = key.unit {
        if !matches!(hbs_catalog::hbt_value(raw), Some(ValueExpr::Number(_))) {
            return Err(invalid());
        }
        return from_cell(&format!("{raw}{unit}"), ty, reg).map_err(|_| invalid());
    }
    from_cell(raw, ty, reg)
}

/// A constant of the map (version 2 `const`) as the argument's token: its value must be a
/// value of the argument's type, or the map is no declaration that fits.
pub(super) fn constant(
    name: &Name,
    value: &str,
    ty: &ValueType,
    reg: &Registry,
) -> Result<String, Problem> {
    let bad = || {
        (
            Reason::Declaration,
            hbs_schema::language::LocalizedText::raw(name.as_str().to_owned()),
        )
    };
    let expr = hbs_catalog::hbt_value(value).ok_or_else(bad)?;
    crate::value::literal(
        &Spanned {
            value: expr,
            range: ByteRange {
                start: 0,
                end: value.len(),
            },
        },
        ty,
        reg.units(),
    )
    .map_err(|_| bad())?;
    Ok(value.to_owned())
}

/// Whether the written value `expr` is the value of the constant `value` of type `ty`: the same
/// quantity in any unit of its dimension, or the same value.
pub(super) fn same_value(
    expr: &Spanned<ValueExpr>,
    value: &str,
    ty: &ValueType,
    reg: &Registry,
) -> bool {
    let Some(constant) = hbs_catalog::hbt_value(value) else {
        return false;
    };
    let constant = Spanned {
        value: constant,
        range: ByteRange {
            start: 0,
            end: value.len(),
        },
    };
    let (Ok(left), Ok(right)) = (
        crate::value::literal(expr, ty, reg.units()),
        crate::value::literal(&constant, ty, reg.units()),
    ) else {
        return false;
    };
    match (&left, &right) {
        (Value::Quantity(a), Value::Quantity(b)) => a.compare(b) == Ok(std::cmp::Ordering::Equal),
        _ => left == right,
    }
}

pub(super) fn to_cell(
    doc: &TextDocument,
    expr: &Spanned<ValueExpr>,
    ty: &ValueType,
    reg: &Registry,
) -> Result<String, Problem> {
    let raw = doc.text(expr.range).unwrap_or("");
    let invalid = || {
        (
            Reason::Params,
            hbs_schema::language::LocalizedText::raw(raw.to_owned()),
        )
    };
    let value = crate::value::literal(expr, ty, reg.units()).map_err(|_| invalid())?;
    match value {
        Value::Text(s) | Value::Path(s) => Ok(s),
        Value::Bytes(_) => raw
            .strip_prefix("hex\"")
            .and_then(|s| s.strip_suffix('"'))
            .map(str::to_owned)
            .ok_or_else(invalid),
        _ => Ok(raw.into()),
    }
}

/// The CSV cell of the written value `expr` for the key `key` (version 2), or `None` when the
/// key's table cannot say it: a word with no spelling or with two, a quantity that is no exact
/// number of the key's unit. Such a line has no mapping (`Unmapped`). A key without a table
/// gives the cell of [`to_cell`].
pub(super) fn key_cell(
    doc: &TextDocument,
    expr: &Spanned<ValueExpr>,
    key: CsvKey<'_>,
    ty: &ValueType,
    reg: &Registry,
) -> Result<Option<String>, Problem> {
    if !key.words.is_empty() {
        let ValueExpr::Word(word) = &expr.value else {
            return Ok(None);
        };
        crate::value::literal(expr, ty, reg.units()).map_err(|_| {
            (
                Reason::Params,
                hbs_schema::language::LocalizedText::raw(word.as_str().to_owned()),
            )
        })?;
        let mut spellings = key.words.iter().filter(|(_, hbt)| hbt == word);
        return Ok(match (spellings.next(), spellings.next()) {
            (Some((spelling, _)), None) => Some(spelling.clone()),
            _ => None,
        });
    }
    if let Some(unit) = key.unit {
        let raw = doc.text(expr.range).unwrap_or("");
        let Value::Quantity(quantity) =
            crate::value::literal(expr, ty, reg.units()).map_err(|_| {
                (
                    Reason::Params,
                    hbs_schema::language::LocalizedText::raw(raw.to_owned()),
                )
            })?
        else {
            return Ok(None);
        };
        // The number as written when the unit is the key's; else the exact number in it.
        if let ValueExpr::Quantity { unit: written, .. } = &expr.value
            && written.value == unit
        {
            let number = doc
                .text(ByteRange {
                    start: expr.range.start,
                    end: written.range.start,
                })
                .unwrap_or("")
                .trim_end();
            return Ok(Some(number.to_owned()));
        }
        let Some(target) = reg.units().lookup(unit) else {
            return Ok(None);
        };
        return Ok(quantity.convert(target).ok().map(|q| q.value.to_string()));
    }
    to_cell(doc, expr, ty, reg).map(Some)
}

/// The value of the `.hbt` token `token` of type `ty`, when it is one.
pub(super) fn value_of(token: &str, ty: &ValueType, reg: &Registry) -> Option<Value> {
    let expr = hbs_catalog::hbt_value(token)?;
    let spanned = Spanned {
        value: expr,
        range: ByteRange {
            start: 0,
            end: token.len(),
        },
    };
    crate::value::literal(&spanned, ty, reg.units()).ok()
}

/// What an event expectation watches (`hbs_plan.md` 「SLOT-C」, `observed_key`): its role, its
/// reading, and the value of each argument of the reading, written or declared by default, by
/// the order of their names. Two rows or lines of one key in a slot are an ordered expectation
/// (`scenario-csv.md` 「슬롯 시간과 순서 기대, 대응표 판 4」): `id=0x100` and `id=256` are one
/// key.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Key {
    role: Name,
    reading: Name,
    filters: Vec<(Name, Value)>,
}

impl Key {
    /// The key of `role.reading` of the declaration `decl` with the values `given`.
    pub(super) fn new(
        role: &Name,
        reading: &Name,
        decl: &Member<'_>,
        given: Vec<(Name, Value)>,
    ) -> Key {
        let mut filters = given;
        for p in decl.params {
            if let Some(default) = &p.default
                && !filters.iter().any(|(name, _)| *name == p.name)
            {
                filters.push((p.name.clone(), default.clone()));
            }
        }
        filters.sort_by(|(one, _), (other, _)| one.as_str().cmp(other.as_str()));
        Key {
            role: role.clone(),
            reading: reading.clone(),
            filters,
        }
    }
}

pub(super) fn duration(expr: &Spanned<ValueExpr>, reg: &Registry) -> Result<u64, Problem> {
    let bad = || (Reason::Timing, hbs_schema::human_text!("ms", "ms"));
    let Value::Quantity(q) =
        crate::value::literal(expr, &ValueType::Quantity(Dimension::Duration), reg.units())
            .map_err(|_| bad())?
    else {
        return Err(bad());
    };
    let n = q.to_nanos().map_err(|_| bad())?.0;
    if n % 1_000_000 != 0 {
        return Err(bad());
    }
    Ok(n / 1_000_000)
}

/// The member of a line and its arguments' names as the role's type `id` declares them (BB3
/// FN-F1, `hbs_plan.md` 1680, J47): a member the type does not declare is `Unresolved` with the
/// detail `role.member`, an argument it does not declare `Unresolved` with
/// `role.member · argument`. Only a line that resolves can have no mapping: this is looked at
/// before the packs' map.
pub(super) fn declared(
    reg: &Registry,
    kind: &CsvKind,
    id: &TypeId,
    role: &str,
    member: &Name,
    args: &[Argument],
) -> Result<(), Problem> {
    // The type id of the map, written by the map file: a spelling, one form in both languages.
    let unresolved = |text: String| -> Problem {
        (
            Reason::Unresolved,
            hbs_schema::human_text!("{text}", "{text}"),
        )
    };
    let device = reg
        .type_by_id(id)
        .ok_or_else(|| unresolved(id.to_string()))?;
    let params = match kind {
        CsvKind::Action => device.verb(member).map(|verb| verb.params.as_slice()),
        CsvKind::Event | CsvKind::LevelEnd | CsvKind::Absent => device
            .reading(member)
            .map(|reading| reading.params.as_slice()),
        CsvKind::Wait | CsvKind::Call(_) => None,
    }
    .ok_or_else(|| unresolved(mapped(role, member.as_str())))?;
    match args
        .iter()
        .find(|argument| !params.iter().any(|p| p.name == argument.name.value))
    {
        Some(argument) => Err(unresolved(format!(
            "{} · {}",
            mapped(role, member.as_str()),
            argument.name.value.as_str()
        ))),
        None => Ok(()),
    }
}

/// The map of a line: the entries of `kind` for its type and member (a call's entries for the
/// command's id) that the role may use. Version 2 constants choose among them: an entry whose
/// constants the line does not give with the same values is not this line's (`fits`). None
/// left is no mapping, two or more a conflict.
pub(super) fn reverse_map<'a>(
    reg: &'a Registry,
    kind: &CsvKind,
    device: Option<&TypeId>,
    role: &str,
    member: &str,
    fits: impl Fn(&CsvCommand) -> bool,
) -> Result<&'a CsvCommand, Problem> {
    let same_kind = |m: &CsvCommand| match (&m.kind, kind) {
        (CsvKind::Call(a), CsvKind::Call(b)) => a == b,
        (a, b) => a == b,
    };
    let candidates: Vec<_> = reg
        .csv_commands()
        .entries_with_origins()
        .filter(|(m, _)| {
            same_kind(m)
                && m.device.as_ref() == device
                && (matches!(kind, CsvKind::Call(_)) || m.member.as_str() == member)
                && !matches!(&m.role,hbs_catalog::CsvRole::Fixed(n) if n.as_str()!=role)
                && fits(m)
        })
        .collect();
    // No CSV command for the member: the line resolves, the packs map it to no CSV form
    // (package FU3-PLAN, J47). The detail names the role and the member, as the line does.
    let (map, _) = candidates.first().copied().ok_or_else(|| {
        (
            Reason::Unmapped,
            hbs_schema::language::LocalizedText::raw(mapped(role, member)),
        )
    })?;
    if candidates.len() > 1 {
        // The entries may be of several packs' maps (ADR 0066): the detail names each one's pack.
        let packs: Vec<String> = candidates.iter().map(|(_, o)| o.label()).collect();
        return Err((
            Reason::Conflict,
            hbs_schema::human_text!("{0} · {1}", "{0} · {1}", member, packs.join(", ")),
        ));
    }
    reg.csv_commands()
        .named(&map.names[0])
        .map_err(|e| super::forward::lookup_problem(reg, &map.names[0], e))?;
    Ok(map)
}

/// The words of a member the packs map no CSV form for: `role.member`, or the member alone
/// when no role calls it (a `wait`, a `call`).
pub(super) fn mapped(role: &str, member: &str) -> String {
    if role.is_empty() {
        member.to_owned()
    } else {
        format!("{role}.{member}")
    }
}

/// An omitted CSV key has no implied HBT default. Only the map author can
/// declare that leaving both arguments out preserves their meaning.
pub(super) fn omissions(map: &CsvCommand, names: impl Fn(&Name) -> bool) -> Result<(), Problem> {
    for key in map.keys() {
        if !names(key.name) && !map.omit.contains(key.key) {
            let key = &key.key;
            return Err((
                Reason::Params,
                hbs_schema::human_text!("no omission rule for {key}", "{key} 생략 규칙 없음"),
            ));
        }
    }
    Ok(())
}
