use super::{
    Problem, Reason, Refusal,
    cells::{self, Row},
    values,
};
use hbs_catalog::{CsvCommand, CsvKind, CsvRole, Registry};
use hbs_schema::Name;
use hbs_text::TextDocument;
use std::collections::BTreeMap;

pub(super) fn convert(doc: &TextDocument, reg: &Registry) -> Result<String, Vec<Refusal>> {
    let (rows, mut errors) = cells::read(doc.as_str());
    let mut slots = BTreeMap::new();
    for r in rows {
        slots.entry((r.tc, r.slot)).or_insert_with(Vec::new).push(r);
    }
    let mut roles = BTreeMap::new();
    let mut body = String::new();
    let mut holdings = super::state::Holdings::default();
    let mut test = None;
    for ((tc, slot), rows) in slots {
        if test != Some(tc) {
            holdings.finish_test(&mut errors);
            test = Some(tc);
            body.push_str(&format!("test {tc}\n"))
        }
        body.push_str(&format!("  step {slot}\n"));
        write_slot(
            &rows,
            reg,
            &mut roles,
            &mut holdings,
            &mut body,
            &mut errors,
        );
    }
    holdings.finish_test(&mut errors);
    if !errors.is_empty() {
        errors.sort_by_key(|r| r.line);
        return Err(errors);
    }
    let mut result = String::new();
    for (role, ty) in roles {
        result.push_str(&format!("uses {ty} {role}\n"));
    }
    result.push_str(&body);
    Ok(result)
}

struct Operation {
    kind: CsvKind,
    code: String,
    wait: u64,
}
type Roles = BTreeMap<String, String>;
fn write_slot(
    rows: &[Row<'_>],
    reg: &Registry,
    roles: &mut Roles,
    holdings: &mut super::state::Holdings,
    body: &mut String,
    errors: &mut Vec<Refusal>,
) {
    let mut ops = Vec::new();
    for row in rows {
        let result = reg
            .csv_commands()
            .named(&row.command)
            .map_err(|e| (e.into(), row.command.clone().into()))
            .and_then(|map| operation(row, map, reg, roles, holdings));
        match result {
            Ok(op) => ops.push((row, op)),
            Err((reason, msg)) => errors.push(Refusal::new(row.line, row.original, reason, msg)),
        }
    }
    if ops.len() != rows.len() {
        return;
    }
    let acts = |k: CsvKind| matches!(k, CsvKind::Wait | CsvKind::Action);
    let action = ops.iter().any(|(_, o)| acts(o.kind));
    let expect = ops.iter().any(|(_, o)| !acts(o.kind));
    let mut window = ops
        .iter()
        .filter(|(_, o)| acts(o.kind) == action)
        .map(|(r, _)| r.window)
        .max()
        .unwrap_or(0);
    if action && expect && window == 0 {
        window = 5
    }
    let Some(waits) = ops.iter().try_fold(0u64, |a, (_, o)| a.checked_add(o.wait)) else {
        errors.push(Refusal::new(
            rows[0].line,
            rows[0].original,
            Reason::Limit,
            hbs_schema::human_text!("Duration overflow", "대기 시간 범위 초과"),
        ));
        return;
    };
    let hardware = ops.iter().any(|(_, o)| o.kind == CsvKind::Action);
    let end_only = ops.iter().any(|(_, o)| o.kind == CsvKind::LevelEnd);
    // A level read is a request/answer interval. A point window cannot reproduce
    // the CSV end sample. HBT also broadcasts an event to every matching observer.
    let shared_evidence = ops.iter().filter(|(_, o)| o.kind == CsvKind::Event).count() > 1;
    if (action && expect) || (hardware && window > waits) || end_only || shared_evidence {
        for (r, _) in ops {
            errors.push(Refusal::new(
                r.line,
                r.original,
                Reason::Timing,
                hbs_schema::human_text!(
                    "Slot {} / {} · {window} ms",
                    "슬롯 {} / {} · {window} ms",
                    r.tc,
                    r.slot
                ),
            ))
        }
        return;
    }
    if expect {
        body.push_str(&format!("    within {window} ms full\n"))
    }
    let indent = if expect { "      " } else { "    " };
    for (r, op) in ops {
        if !r.description.is_empty() {
            for l in r.description.split('\n') {
                body.push_str(indent);
                body.push_str("# ");
                body.push_str(l.trim_end_matches('\r'));
                body.push('\n')
            }
        }
        body.push_str(indent);
        body.push_str(&op.code);
        body.push('\n');
    }
    if action && window > waits {
        body.push_str(&format!("    wait {} ms\n", window - waits))
    }
}

fn operation(
    row: &Row<'_>,
    map: &CsvCommand,
    reg: &Registry,
    roles: &mut Roles,
    holdings: &mut super::state::Holdings,
) -> Result<Operation, Problem> {
    let invalid = |s: &str| (Reason::Params, s.into());
    if map.kind == CsvKind::Wait {
        let duration = match row.params.as_slice() {
            [] => row.window,
            [(k, v)]
                if map
                    .params
                    .iter()
                    .any(|(s, n)| s == k && n.as_str() == "duration_ms") =>
            {
                v.bytes()
                    .all(|b| b.is_ascii_digit())
                    .then(|| v.parse::<u64>().ok())
                    .flatten()
                    .filter(|n| *n > 0 && n.checked_mul(1_000_000).is_some())
                    .ok_or_else(|| invalid(v))?
            }
            _ => return Err(invalid("duration_ms")),
        };
        return Ok(Operation {
            kind: map.kind,
            code: format!("wait {duration} ms"),
            wait: duration,
        });
    }
    let member = values::member(reg, map)?;
    let role = match &map.role {
        CsvRole::Fixed(n) => n.clone(),
        CsvRole::Parameter(key) => row
            .params
            .iter()
            .find(|(k, _)| k == key.as_str())
            .and_then(|(_, s)| Name::new(s))
            .ok_or_else(|| invalid(key.as_str()))?,
        CsvRole::None => return Err((Reason::Declaration, row.command.clone().into())),
    };
    let device = map
        .device
        .as_ref()
        .ok_or_else(|| (Reason::Declaration, row.command.clone().into()))?;
    if roles
        .insert(role.as_str().into(), device.name.as_str().into())
        .is_some_and(|prev| prev != device.name.as_str())
    {
        return Err((Reason::Conflict, role.as_str().into()));
    }
    let mut args = Vec::new();
    let mut expected = None;
    for (key, val) in &row.params {
        if matches!(&map.role,CsvRole::Parameter(n) if n.as_str()==key) {
            continue;
        }
        let (_, name) = map
            .params
            .iter()
            .find(|(k, _)| k == key)
            .ok_or_else(|| invalid(key))?;
        let ty = values::expected_type(&member, name).ok_or_else(|| invalid(key))?;
        let value = values::from_cell(val, ty, reg)?;
        if map.kind != CsvKind::Action && name.as_str() == "expected" {
            expected = Some(value)
        } else {
            args.push((name, value))
        }
    }
    for p in member.params.iter().filter(|p| p.required) {
        if !args.iter().any(|(n, _)| **n == p.name) {
            return Err(invalid(p.name.as_str()));
        }
    }
    values::omissions(map, |key| {
        args.iter().any(|(n, _)| *n == key) || (key.as_str() == "expected" && expected.is_some())
    })?;
    let mut code = format!("{}.{}", role.as_str(), map.member.as_str());
    for (name, val) in args {
        code.push_str(&format!(" {}={val}", name.as_str()))
    }
    if map.kind != CsvKind::Action {
        code = format!("expect {code}");
        if let Some(v) = expected {
            if matches!(member.expected, Some(hbs_schema::ValueType::Quantity(_))) {
                // A quantity's == can use a declared tolerance. The inclusive
                // singleton range preserves the exact expected CSV value.
                code.push_str(&format!(" in {v} .. {v}"));
            } else {
                code.push_str(" == ");
                code.push_str(&v);
            }
        } else if map.kind != CsvKind::Event {
            return Err(invalid("expected"));
        }
    }
    if map.kind == CsvKind::Action {
        holdings.action(reg, map, &role, row.line, row.original)?;
    }
    Ok(Operation {
        kind: map.kind,
        code,
        wait: 0,
    })
}
