//! CSV to `.hbt`: the strict conversion and the slots both it and the draft import write
//! (`scenario-csv.md`, ADR 0038 and 0056).
use super::{
    Problem, Reason, Refusal,
    cells::{self, Row},
    state::{Effect, Holdings},
    values,
};
use hbs_catalog::{CsvCommand, CsvKind, CsvLookup, CsvRole, Registry};
use hbs_schema::Name;
use hbs_text::TextDocument;
use std::collections::BTreeMap;

pub(super) fn convert(doc: &TextDocument, reg: &Registry) -> Result<String, Vec<Refusal>> {
    let (rows, mut errors) = cells::read(doc.as_str());
    let mut roles = BTreeMap::new();
    let mut spellings = Spellings::new();
    let mut body = String::new();
    let mut holdings = Holdings::default();
    let mut test = None;
    for ((tc, slot), rows) in slots(rows) {
        if test != Some(tc) {
            holdings.finish_test(&mut errors);
            test = Some(tc);
            body.push_str(&format!("test {tc}\n"))
        }
        body.push_str(&format!("  step {slot}\n"));
        let ops = operations(&rows, reg, &mut roles, &mut spellings);
        // A holding counts from the row that takes it, whatever its slot becomes: the strict
        // conversion refuses the file on any failure.
        for (row, op) in rows.iter().zip(&ops) {
            if let Ok(Operation {
                effect: Some(effect),
                ..
            }) = op
            {
                holdings.apply(effect.clone(), row.line, row.original);
            }
        }
        let mut converted = Vec::new();
        for (row, op) in rows.iter().zip(ops) {
            match op {
                Ok(op) => converted.push(op),
                Err((reason, msg)) => {
                    errors.push(Refusal::new(row.line, row.original, reason, msg))
                }
            }
        }
        if converted.len() != rows.len() {
            continue;
        }
        match shape(&rows, &converted) {
            Shape::Lines(lines) => write(&mut body, "    ", &lines),
            Shape::Limit((reason, msg)) => {
                errors.push(Refusal::new(rows[0].line, rows[0].original, reason, msg))
            }
            Shape::Timing(problems) => {
                for (row, (reason, msg)) in rows.iter().zip(problems) {
                    errors.push(Refusal::new(row.line, row.original, reason, msg))
                }
            }
        }
    }
    holdings.finish_test(&mut errors);
    if !errors.is_empty() {
        errors.sort_by_key(|r| r.line);
        return Err(errors);
    }
    Ok(with_roles(&roles, &body))
}

/// The rows by slot: TC# then Sequence, the rows of a slot in file order.
pub(super) fn slots(rows: Vec<Row<'_>>) -> BTreeMap<(u32, u32), Vec<Row<'_>>> {
    let mut slots = BTreeMap::new();
    for r in rows {
        slots.entry((r.tc, r.slot)).or_insert_with(Vec::new).push(r);
    }
    slots
}

/// The `uses` lines of the roles, then `body`.
pub(super) fn with_roles(roles: &Roles, body: &str) -> String {
    let mut result = String::new();
    for (role, ty) in roles {
        result.push_str(&format!("uses {ty} {role}\n"));
    }
    result.push_str(body);
    result
}

/// Writes `lines` under a step whose items are indented by `indent`: one more level (two
/// spaces) for each depth.
pub(super) fn write(body: &mut String, indent: &str, lines: &[(usize, String)]) {
    for (depth, text) in lines {
        body.push_str(indent);
        for _ in 0..*depth {
            body.push_str("  ");
        }
        body.push_str(text);
        body.push('\n');
    }
}

pub(super) struct Operation {
    kind: CsvKind,
    code: String,
    wait: u64,
    /// What an action does to its role's holdings.
    pub(super) effect: Option<Effect>,
}

/// The roles of the conversion so far: role name to the name of its type.
pub(super) type Roles = BTreeMap<String, String>;

/// The CSV spelling each role of the conversion so far came from (`param:` roles, ADR 0066):
/// one role comes from one spelling. `BUS-A` of a `[roles]` table and a bare `BUS_A` may be two
/// channels of the earlier tool, so they are not joined.
pub(super) type Spellings = BTreeMap<String, String>;

/// Each row of a slot as its operation, or why it has none, in row order. A row that maps a
/// role binds it in `roles`, and its spelling in `spellings`, for the rows after it.
pub(super) fn operations(
    rows: &[Row<'_>],
    reg: &Registry,
    roles: &mut Roles,
    spellings: &mut Spellings,
) -> Vec<Result<Operation, Problem>> {
    rows.iter()
        .map(|row| {
            reg.csv_commands()
                .named(&row.command)
                .map_err(|e| lookup_problem(reg, &row.command, e))
                .and_then(|map| operation(row, map, reg, roles, spellings))
        })
        .collect()
}

/// The problem of a CSV command name the maps do not give one entry for: unresolved with the
/// name, or a conflict with the name and the pack of each entry that declares it (ADR 0066).
pub(super) fn lookup_problem(reg: &Registry, name: &str, lookup: CsvLookup) -> Problem {
    match lookup {
        CsvLookup::Unresolved => (Reason::Unresolved, name.into()),
        CsvLookup::Conflict => {
            let packs: Vec<String> = reg
                .csv_commands()
                .origins_named(name)
                .iter()
                .map(|origin| origin.label())
                .collect();
            (
                Reason::Conflict,
                format!("{name} · {}", packs.join(", ")).into(),
            )
        }
    }
}

/// What a slot whose rows all converted becomes.
pub(super) enum Shape {
    /// The slot's lines: each with its depth below the step's items (1 under the slot's
    /// window), comments included.
    Lines(Vec<(usize, String)>),
    /// The waits of the slot overflow: the problem of its first row.
    Limit(Problem),
    /// The slot's time has no `.hbt` form: the problem of each row.
    Timing(Vec<Problem>),
}

/// The slot rules of `scenario-csv.md` 「슬롯과 관측 시간」 on the operations of the slot's rows.
pub(super) fn shape(rows: &[Row<'_>], ops: &[Operation]) -> Shape {
    let acts = |k: &CsvKind| matches!(k, CsvKind::Wait | CsvKind::Action | CsvKind::Call(_));
    let action = ops.iter().any(|o| acts(&o.kind));
    let expect = ops.iter().any(|o| !acts(&o.kind));
    let mut window = rows
        .iter()
        .zip(ops)
        .filter(|(_, o)| acts(&o.kind) == action)
        .map(|(r, _)| r.window)
        .max()
        .unwrap_or(0);
    if action && expect && window == 0 {
        window = 5
    }
    let Some(waits) = ops.iter().try_fold(0u64, |a, o| a.checked_add(o.wait)) else {
        return Shape::Limit((
            Reason::Limit,
            hbs_schema::human_text!("duration overflow", "대기 시간 범위 초과"),
        ));
    };
    // A call runs lines of the pack that may act on devices: it is a hardware action here.
    let hardware = ops
        .iter()
        .any(|o| matches!(o.kind, CsvKind::Action | CsvKind::Call(_)));
    let end_only = ops.iter().any(|o| o.kind == CsvKind::LevelEnd);
    // A level read is a request/answer interval. A point window cannot reproduce
    // the CSV end sample. HBT also broadcasts an event to every matching observer.
    let shared_evidence = ops.iter().filter(|o| o.kind == CsvKind::Event).count() > 1;
    if (action && expect) || (hardware && window > waits) || end_only || shared_evidence {
        return Shape::Timing(
            rows.iter()
                .map(|r| {
                    (
                        Reason::Timing,
                        hbs_schema::human_text!(
                            "slot {} / {} · {window} ms",
                            "슬롯 {} / {} · {window} ms",
                            r.tc,
                            r.slot
                        ),
                    )
                })
                .collect(),
        );
    }
    let mut lines = Vec::new();
    if expect {
        lines.push((0, format!("within {window} ms full")));
    }
    let depth = usize::from(expect);
    for (r, op) in rows.iter().zip(ops) {
        if !r.description.is_empty() {
            for l in r.description.split('\n') {
                lines.push((depth, format!("# {}", l.trim_end_matches('\r'))));
            }
        }
        lines.push((depth, op.code.clone()));
    }
    if action && window > waits {
        lines.push((0, format!("wait {} ms", window - waits)))
    }
    Shape::Lines(lines)
}

/// The role a `param:` cell `spelling` names (ADR 0066): the role of the spelling in the map
/// file's `[roles]`, else the spelling itself when it is a role name. Anything else is a
/// parameter error that names the cell and the table.
fn spelled_role(role: &CsvRole, key: &Name, spelling: &str) -> Result<Name, Problem> {
    if let Some(role) = role.spellings().and_then(|table| table.role(spelling)) {
        return Ok(role.clone());
    }
    Name::new(spelling).ok_or_else(|| {
        (
            Reason::Params,
            hbs_schema::human_text!(
                "{}={spelling} · not a role name and not in [roles]",
                "{}={spelling} · 역할 이름이 아니고 [roles]에 없음",
                key.as_str()
            ),
        )
    })
}

fn operation(
    row: &Row<'_>,
    map: &CsvCommand,
    reg: &Registry,
    roles: &mut Roles,
    spellings: &mut Spellings,
) -> Result<Operation, Problem> {
    let invalid = |s: &str| (Reason::Params, s.into());
    if map.kind == CsvKind::Wait {
        let duration = match row.params.as_slice() {
            [] => row.window,
            [(k, v)]
                if map
                    .keys()
                    .any(|key| key.key == *k && key.name.as_str() == "duration_ms") =>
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
            kind: map.kind.clone(),
            code: format!("wait {duration} ms"),
            wait: duration,
            effect: None,
        });
    }
    let member = values::member(reg, map)?;
    // A call (version 2) passes no role and binds none; an action and an expectation bind
    // their role to the map's type.
    let role = if let CsvKind::Call(_) = map.kind {
        None
    } else {
        let role = match &map.role {
            CsvRole::Fixed(n) => n.clone(),
            CsvRole::Parameter(key) | CsvRole::Spelled(key, _) => {
                let spelling = row
                    .params
                    .iter()
                    .find(|(k, _)| k == key.as_str())
                    .map(|(_, s)| s.as_str())
                    .ok_or_else(|| invalid(key.as_str()))?;
                let role = spelled_role(&map.role, key, spelling)?;
                // One role comes from one spelling in a conversion (ADR 0066).
                match spellings.get(role.as_str()) {
                    Some(before) if before != spelling => {
                        return Err((
                            Reason::Conflict,
                            format!("{} · {before} / {spelling}", role.as_str()).into(),
                        ));
                    }
                    Some(_) => {}
                    None => {
                        spellings.insert(role.as_str().into(), spelling.into());
                    }
                }
                role
            }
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
        Some(role)
    };
    let mut args = Vec::new();
    let mut expected = None;
    let (mut low, mut high) = (None, None);
    for (key, val) in &row.params {
        if map.role.parameter().is_some_and(|n| n.as_str() == key) {
            continue;
        }
        let entry = map.key(key).ok_or_else(|| invalid(key))?;
        let name = entry.name;
        let ty = values::expected_type(&member, name).ok_or_else(|| invalid(key))?;
        let value = values::from_key(val, entry, ty, reg)?;
        let expects = matches!(map.kind, CsvKind::Event | CsvKind::LevelEnd);
        match name.as_str() {
            "expected" if expects => expected = Some(value),
            hbs_catalog::EXPECTED_MIN if expects => low = Some(value),
            hbs_catalog::EXPECTED_MAX if expects => high = Some(value),
            _ => args.push((name, value)),
        }
    }
    // Version 2 constants: the arguments the map gives one value, after the row's own.
    for (name, value) in map.constants() {
        let ty = values::expected_type(&member, name)
            .ok_or_else(|| (Reason::Declaration, name.as_str().into()))?;
        args.push((name, values::constant(name, value, ty, reg)?));
    }
    for p in member.params.iter().filter(|p| p.required) {
        if !args.iter().any(|(n, _)| **n == p.name) {
            return Err(invalid(p.name.as_str()));
        }
    }
    values::omissions(map, |key| {
        args.iter().any(|(n, _)| *n == key)
            || (key.as_str() == "expected" && expected.is_some())
            || (key.as_str() == hbs_catalog::EXPECTED_MIN && low.is_some())
            || (key.as_str() == hbs_catalog::EXPECTED_MAX && high.is_some())
    })?;
    let mut code = match (&map.kind, &role) {
        (CsvKind::Call(id), _) => format!("call {}", id.name.as_str()),
        (_, Some(role)) => format!("{}.{}", role.as_str(), map.member.as_str()),
        (_, None) => return Err((Reason::Declaration, row.command.clone().into())),
    };
    for (name, val) in args {
        code.push_str(&format!(" {}={val}", name.as_str()))
    }
    if matches!(map.kind, CsvKind::Event | CsvKind::LevelEnd) {
        code = format!("expect {code}");
        match (expected, low, high) {
            (Some(v), None, None) => {
                if matches!(member.expected, Some(hbs_schema::ValueType::Quantity(_))) {
                    // A quantity's == can use a declared tolerance. The inclusive
                    // singleton range preserves the exact expected CSV value.
                    code.push_str(&format!(" in {v} .. {v}"));
                } else {
                    code.push_str(" == ");
                    code.push_str(&v);
                }
            }
            (None, Some(lo), Some(hi)) => code.push_str(&format!(" in {lo} .. {hi}")),
            (None, None, None) if map.kind == CsvKind::Event => {}
            (None, None, None) => return Err(invalid("expected")),
            (None, Some(_), None) => return Err(invalid(hbs_catalog::EXPECTED_MAX)),
            _ => return Err(invalid(hbs_catalog::EXPECTED_MIN)),
        }
    }
    let effect = match (&map.kind, &role, &map.device) {
        (CsvKind::Action, Some(role), Some(device)) => {
            Some(Effect::of(reg, device, &map.member, role)?)
        }
        _ => None,
    };
    Ok(Operation {
        kind: map.kind.clone(),
        code,
        wait: 0,
        effect,
    })
}
