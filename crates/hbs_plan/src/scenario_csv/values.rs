use hbs_catalog::{CsvCommand, CsvKind, Param, ReadingClass, Registry, TypeLookup};
use hbs_schema::{Dimension, Name, Spanned, TypeId, Value, ValueType};
use hbs_script::{Argument, ValueExpr};
use hbs_text::{ByteRange, TextDocument};

use super::{Problem, Reason};

pub(super) struct Member<'a> {
    pub params: &'a [Param],
    pub expected: Option<&'a ValueType>,
}
pub(super) fn member<'a>(reg: &'a Registry, map: &CsvCommand) -> Result<Member<'a>, Problem> {
    let id = map
        .device
        .as_ref()
        .ok_or_else(|| (Reason::Declaration, map.member.as_str().into()))?;
    let TypeLookup::Found(device) = reg.lookup(&id.name) else {
        return Err((Reason::Unresolved, id.to_string().into()));
    };
    if device.id != *id {
        return Err((Reason::Conflict, id.to_string().into()));
    }
    let unavailable = || {
        (
            Reason::Unresolved,
            format!("{}.{}", id, map.member.as_str()).into(),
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
        CsvKind::Event | CsvKind::LevelEnd => {
            let r = device.reading(&map.member).ok_or_else(unavailable)?;
            if let Some(g) = &r.group {
                return Err((
                    Reason::Structure,
                    hbs_schema::human_text!("needs group {}", "그룹 {} 필요", g.as_str()),
                ));
            }
            if (map.kind == CsvKind::Event) != (r.class == ReadingClass::Event) {
                return Err((Reason::Declaration, map.member.as_str().into()));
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
                _ => return Err((Reason::Declaration, map.member.as_str().into())),
            };
            Member {
                params: &r.params,
                expected,
            }
        }
        CsvKind::Wait => return Err(unavailable()),
    };
    for (_, n) in &map.params {
        if !m.params.iter().any(|p| p.name == *n)
            && !(matches!(map.kind, CsvKind::Event | CsvKind::LevelEnd)
                && n.as_str() == "expected"
                && m.expected.is_some())
        {
            return Err((Reason::Declaration, n.as_str().into()));
        }
    }
    Ok(m)
}

pub(super) fn expected_type<'a>(m: &Member<'a>, n: &Name) -> Option<&'a ValueType> {
    if n.as_str() == "expected" && m.expected.is_some() {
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
    let invalid = || (Reason::Params, raw.into());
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
pub(super) fn to_cell(
    doc: &TextDocument,
    expr: &Spanned<ValueExpr>,
    ty: &ValueType,
    reg: &Registry,
) -> Result<String, Problem> {
    let raw = doc.text(expr.range).unwrap_or("");
    let invalid = || (Reason::Params, raw.into());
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
pub(super) fn duration(expr: &Spanned<ValueExpr>, reg: &Registry) -> Result<u64, Problem> {
    let bad = || (Reason::Timing, "ms".into());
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
    kind: CsvKind,
    id: &TypeId,
    role: &str,
    member: &Name,
    args: &[Argument],
) -> Result<(), Problem> {
    let unresolved = |text: String| -> Problem { (Reason::Unresolved, text.into()) };
    let device = reg
        .type_by_id(id)
        .ok_or_else(|| unresolved(id.to_string()))?;
    let params = match kind {
        CsvKind::Action => device.verb(member).map(|verb| verb.params.as_slice()),
        CsvKind::Event | CsvKind::LevelEnd => device
            .reading(member)
            .map(|reading| reading.params.as_slice()),
        CsvKind::Wait => None,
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

pub(super) fn reverse_map<'a>(
    reg: &'a Registry,
    kind: CsvKind,
    device: Option<&TypeId>,
    role: &str,
    member: &str,
) -> Result<&'a CsvCommand, Problem> {
    let mut candidates = reg.csv_commands().entries().iter().filter(|m| {
        m.kind == kind
            && m.device.as_ref() == device
            && m.member.as_str() == member
            && !matches!(&m.role,hbs_catalog::CsvRole::Fixed(n) if n.as_str()!=role)
    });
    // No CSV command for the member: the line resolves, the packs map it to no CSV form
    // (package FU3-PLAN, J47). The detail names the role and the member, as the line does.
    let map = candidates
        .next()
        .ok_or_else(|| (Reason::Unmapped, mapped(role, member).into()))?;
    if candidates.next().is_some() {
        return Err((Reason::Conflict, member.into()));
    }
    reg.csv_commands()
        .named(&map.names[0])
        .map_err(|e| (e.into(), map.names[0].clone().into()))?;
    Ok(map)
}

/// The words of a member the packs map no CSV form for: `role.member`, or the member alone
/// when no role calls it (a `wait`).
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
    for (key, target) in &map.params {
        if !names(target) && !map.omit.contains(key) {
            return Err((
                Reason::Params,
                hbs_schema::human_text!("no omission rule for {key}", "{key} 생략 규칙 없음"),
            ));
        }
    }
    Ok(())
}
