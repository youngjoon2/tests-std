//! CSV to `.hbt`: the strict conversion and the slots both it and the draft import write
//! (`scenario-csv.md`, ADR 0038, 0056 and 0067).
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
            body.push_str(&test_head(tc))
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

/// The `test` line of the TC# `tc` and its head (`scenario-csv.md` 「W와 실패 뒤 흐름」): the
/// earlier tool judges after every TC has run, so a CSV test goes on after a failure.
pub(super) fn test_head(tc: u32) -> String {
    format!("test {tc}\n  on fail continue\n")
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
    /// The line of an action, a wait or a call; for an expectation its source and its test
    /// (`role.reading args [== value]`), which [`shape`] writes after `expect`, `then` or `never`.
    code: String,
    wait: u64,
    /// What an action does to its role's holdings.
    pub(super) effect: Option<Effect>,
    /// What an event expectation watches: the rows of one key in a slot are an ordered
    /// expectation.
    key: Option<values::Key>,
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
        CsvLookup::Unresolved => (
            Reason::Unresolved,
            hbs_schema::language::LocalizedText::raw(name.to_owned()),
        ),
        CsvLookup::Conflict => {
            let packs: Vec<String> = reg
                .csv_commands()
                .origins_named(name)
                .iter()
                .map(|origin| origin.label())
                .collect();
            (
                Reason::Conflict,
                hbs_schema::human_text!("{0} · {1}", "{0} · {1}", name, packs.join(", ")),
            )
        }
    }
}

/// What a slot whose rows all converted becomes.
pub(super) enum Shape {
    /// The slot's lines: each with its depth below the step's items (1 under the `slot` line,
    /// 2 for a `then` line), comments included.
    Lines(Vec<(usize, String)>),
    /// The waits of the slot overflow: the problem of its first row.
    Limit(Problem),
    /// The slot's time has no `.hbt` form: the problem of each row.
    Timing(Vec<Problem>),
}

/// The slot rules of `scenario-csv.md` 「슬롯과 관측 시간」 and 「슬롯 시간과 순서 기대, 대응표
/// 판 4」 (ADR 0067) on the operations of the slot's rows. The window W is the largest time of
/// the action, wait and call rows, or of the expectation rows when the slot has no other row,
/// and 5 ms for actions and expectations with no time. A slot without expectations whose W is
/// no longer than its direct waits is a plain step; any other slot is `slot W` with its
/// expectations under it and its other rows after it. Expectations whose direct waits fill W
/// have no `.hbt` form.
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
    if expect && waits >= window {
        return Shape::Timing(rows.iter().map(|_| waits_fill_the_slot()).collect());
    }
    let mut lines = Vec::new();
    if expect || window > waits {
        lines.push((0, format!("slot {window} ms")));
    }
    // The expectations under the slot, in row order: the rows of one key after the first are
    // its `then` lines, at the first one's place.
    let mut placed = vec![false; ops.len()];
    for (i, op) in ops.iter().enumerate() {
        if acts(&op.kind) || placed[i] {
            continue;
        }
        described(&mut lines, 1, &rows[i]);
        lines.push((1, expectation(op, false)));
        if op.kind != CsvKind::Event || op.key.is_none() {
            continue;
        }
        for (j, later) in ops.iter().enumerate().skip(i + 1) {
            if later.kind == CsvKind::Event && later.key.is_some() && later.key == op.key {
                placed[j] = true;
                described(&mut lines, 2, &rows[j]);
                lines.push((2, expectation(later, true)));
            }
        }
    }
    for (r, op) in rows.iter().zip(ops).filter(|(_, o)| acts(&o.kind)) {
        described(&mut lines, 0, r);
        lines.push((0, op.code.clone()));
    }
    Shape::Lines(lines)
}

/// The refusal of a slot with expectations whose direct waits are its whole window or more.
pub(super) fn waits_fill_the_slot() -> Problem {
    (
        Reason::Timing,
        hbs_schema::human_text!(
            "the direct waits fill the slot's window",
            "직접 대기가 슬롯의 창을 채움"
        ),
    )
}

/// The row's description as comment lines at `depth`.
fn described(lines: &mut Vec<(usize, String)>, depth: usize, row: &Row<'_>) {
    if row.description.is_empty() {
        return;
    }
    for l in row.description.split('\n') {
        lines.push((depth, format!("# {}", l.trim_end_matches('\r'))));
    }
}

/// The line of an expectation row: `expect C` (or `then C` after the first row of its key), the
/// end read `expect C at end`, the absence `never C`.
fn expectation(op: &Operation, then: bool) -> String {
    match op.kind {
        CsvKind::LevelEnd => format!("expect {} at end", op.code),
        CsvKind::Absent => format!("never {}", op.code),
        _ if then => format!("then {}", op.code),
        _ => format!("expect {}", op.code),
    }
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
    let invalid = |s: &str| {
        (
            Reason::Params,
            hbs_schema::language::LocalizedText::raw(s.to_owned()),
        )
    };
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
            key: None,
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
                            hbs_schema::human_text!(
                                "{0} · {before} / {spelling}",
                                "{0} · {before} / {spelling}",
                                role.as_str()
                            ),
                        ));
                    }
                    Some(_) => {}
                    None => {
                        spellings.insert(role.as_str().into(), spelling.into());
                    }
                }
                role
            }
            CsvRole::None => {
                return Err((
                    Reason::Declaration,
                    hbs_schema::language::LocalizedText::raw(row.command.clone()),
                ));
            }
        };
        let device = map.device.as_ref().ok_or_else(|| {
            (
                Reason::Declaration,
                hbs_schema::language::LocalizedText::raw(row.command.clone()),
            )
        })?;
        if roles
            .insert(role.as_str().into(), device.name.as_str().into())
            .is_some_and(|prev| prev != device.name.as_str())
        {
            return Err((
                Reason::Conflict,
                hbs_schema::language::LocalizedText::raw(role.as_str().to_owned()),
            ));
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
        let ty = values::expected_type(&member, name).ok_or_else(|| {
            (
                Reason::Declaration,
                hbs_schema::language::LocalizedText::raw(name.as_str().to_owned()),
            )
        })?;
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
        (_, None) => {
            return Err((
                Reason::Declaration,
                hbs_schema::language::LocalizedText::raw(row.command.clone()),
            ));
        }
    };
    // What an event watches (`hbs_plan.md` 「SLOT-C」): its role, its reading and the value of
    // each argument, written or declared.
    let key = match (&map.kind, &role) {
        (CsvKind::Event, Some(role)) => {
            let given: Option<Vec<(Name, hbs_schema::Value)>> = args
                .iter()
                .map(|(name, token)| {
                    let ty = values::expected_type(&member, name)?;
                    Some(((*name).clone(), values::value_of(token, ty, reg)?))
                })
                .collect();
            given.map(|given| values::Key::new(role, &map.member, &member, given))
        }
        _ => None,
    };
    for (name, val) in args {
        code.push_str(&format!(" {}={val}", name.as_str()))
    }
    if matches!(map.kind, CsvKind::Event | CsvKind::LevelEnd) {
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
        key,
    })
}
