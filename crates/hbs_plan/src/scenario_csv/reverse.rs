use std::collections::{BTreeMap, BTreeSet};

use hbs_catalog::{CsvCommand, CsvKind, CsvRole, Registry, TypeLookup};
use hbs_schema::{Name, Spanned, TypeId};
use hbs_script::{Argument, CompareOp, ConditionTest, Node, NodeKind, Operand, ValueExpr};
use hbs_text::TextDocument;

use super::{CsvRow, CsvTable, Problem, Reason, Refusal, cells, values};

struct Writer<'a> {
    doc: &'a TextDocument,
    reg: &'a Registry,
    roles: BTreeMap<Name, (TypeId, usize)>,
    used: BTreeSet<Name>,
    comments: BTreeMap<usize, String>,
    holdings: super::state::Holdings,
    errors: Vec<Refusal>,
    rows: Vec<CsvRow>,
}
pub(super) fn convert(doc: &TextDocument, reg: &Registry) -> Result<CsvTable, Vec<Refusal>> {
    let mut w = Writer {
        doc,
        reg,
        roles: BTreeMap::new(),
        used: BTreeSet::new(),
        comments: BTreeMap::new(),
        holdings: Default::default(),
        errors: vec![],
        rows: vec![],
    };
    for l in doc.lines() {
        let raw = doc.text(l.content).unwrap_or("");
        if let Some(c) = raw.trim_start().strip_prefix('#') {
            w.comments
                .insert(l.number, c.strip_prefix(' ').unwrap_or(c).to_owned());
        }
    }
    let script = hbs_script::parse(doc);
    for d in &script.diagnostics {
        let line = w.line(d.range.start);
        w.fail(line, Reason::Syntax, d.message.as_str());
        if let Some(finding) = w.errors.last_mut() {
            finding.translated = d
                .translation
                .as_ref()
                .map(|(lang, s)| (*lang, s.to_string()));
        }
    }
    // FR-VER-8: a refusal names its cause and stands on the line that is the cause; the lines
    // under it are still looked at, so a line that would convert is not shown as refused.
    let mut previous = None;
    let mut referenced = BTreeSet::new();
    for n in &script.nodes {
        roles_read(n, &mut referenced);
    }
    for n in &script.nodes {
        w.structural_comment(n);
        match &n.kind {
            NodeKind::Version(v) if v.value == 1 => (),
            NodeKind::Uses(u) if u.needs.is_empty() => {
                let TypeLookup::Found(kind) = reg.lookup(&u.type_name.value) else {
                    w.refuse(n, Reason::Unresolved, u.type_name.value.as_str().into());
                    continue;
                };
                if w.roles
                    .insert(
                        u.role.value.clone(),
                        (kind.id.clone(), w.line(n.range.start)),
                    )
                    .is_some()
                {
                    w.refuse(
                        n,
                        Reason::Conflict,
                        cause::role_twice(u.role.value.as_str()),
                    )
                }
            }
            NodeKind::Uses(_) => w.refuse(n, Reason::Structure, cause::uses_needs()),
            NodeKind::Test(t) => {
                let tc = match ascending(&t.value, &mut previous) {
                    Some(tc) => tc,
                    None => {
                        w.refuse(n, Reason::Structure, cause::title(true));
                        0
                    }
                };
                if n.children.is_empty() {
                    w.refuse(n, Reason::Structure, cause::no_steps())
                }
                let mut last = None;
                for step in &n.children {
                    w.structural_comment(step);
                    let NodeKind::Step(Some(title)) = &step.kind else {
                        w.refuse(step, Reason::Structure, cause::outside_step());
                        continue;
                    };
                    let slot = match ascending(&title.value, &mut last) {
                        Some(slot) => slot,
                        None => {
                            w.refuse(step, Reason::Structure, cause::title(false));
                            0
                        }
                    };
                    w.step(tc, slot, step);
                }
                w.holdings.finish_test(&mut w.errors);
            }
            _ => w.refuse(n, Reason::Structure, cause::no_form()),
        }
    }
    for (role, (_, line)) in std::mem::take(&mut w.roles) {
        // A role a refused line reads has that line's refusal; the `uses` line is no cause.
        if !w.used.contains(&role) && !referenced.contains(&role) {
            w.fail(line, Reason::Structure, cause::unused_role(role.as_str()));
        }
    }
    for (line, _) in std::mem::take(&mut w.comments) {
        w.fail(line, Reason::Structure, cause::loose_comment())
    }
    if !w.errors.is_empty() {
        w.errors.sort_by_key(|e| e.line);
        return Err(w.errors);
    }
    Ok(CsvTable { rows: w.rows })
}
fn ascending(s: &str, last: &mut Option<u32>) -> Option<u32> {
    let v = s.parse::<u32>().ok()?;
    if v == 0 || v.to_string() != s || last.is_some_and(|p| p >= v) {
        return None;
    }
    *last = Some(v);
    Some(v)
}

impl Writer<'_> {
    fn line(&self, start: usize) -> usize {
        self.doc
            .lines()
            .partition_point(|l| l.range.start <= start)
            .max(1)
    }
    fn fail(
        &mut self,
        line: usize,
        why: Reason,
        msg: impl Into<hbs_schema::language::LocalizedText>,
    ) {
        let original = self
            .doc
            .lines()
            .get(line - 1)
            .and_then(|l| self.doc.text(l.content))
            .unwrap_or("");
        self.errors.push(Refusal::new(line, original, why, msg))
    }
    /// A refusal on the line of `n` alone, with its cause: the lines under it are not
    /// refused for it (FR-VER-8).
    fn refuse(&mut self, n: &Node, why: Reason, cause: hbs_schema::language::LocalizedText) {
        self.fail(self.line(n.range.start), why, cause);
    }
    fn step(&mut self, tc: u32, slot: u32, step: &Node) {
        if step.children.is_empty() {
            self.refuse(step, Reason::Structure, cause::empty_step());
            return;
        }
        for n in &step.children {
            // The line of the row's slot: the `within` the row stands under, or the row's own.
            let slot_line = self.line(n.range.start);
            if let NodeKind::Within(w) = &n.kind {
                self.structural_comment(n);
                let alone = w.full.is_some() && step.children.len() == 1 && n.children.len() == 1;
                if !alone {
                    self.refuse(n, Reason::Timing, cause::window_alone());
                }
                let ms = match values::duration(&w.length, self.reg) {
                    Ok(ms) => ms,
                    Err((r, s)) => {
                        self.fail(self.line(n.range.start), r, s);
                        continue;
                    }
                };
                let delay = match w
                    .delay
                    .as_ref()
                    .map(|v| values::duration(v, self.reg))
                    .transpose()
                {
                    Ok(v) => v.unwrap_or(0),
                    Err((r, s)) => {
                        self.fail(self.line(n.range.start), r, s);
                        continue;
                    }
                };
                if delay != 0 && delay != ms {
                    if alone {
                        self.refuse(n, Reason::Timing, cause::window_delay());
                    }
                    continue;
                }
                for c in &n.children {
                    self.row(tc, slot, c, Some((delay, ms)), slot_line)
                }
            } else {
                self.row(tc, slot, n, None, slot_line)
            }
        }
    }
    fn structural_comment(&mut self, n: &Node) {
        let line = self.line(n.range.start);
        if self
            .doc
            .lines()
            .get(line - 1)
            .and_then(|l| self.doc.as_str().get(n.range.end..l.content.end))
            .is_some_and(|tail| tail.trim_start().starts_with('#'))
        {
            self.fail(
                line,
                Reason::Structure,
                hbs_schema::human_text!(
                    "no CSV description cell for this comment",
                    "이 주석을 담을 CSV 설명 셀이 없음"
                ),
            );
        }
    }
    fn description(&mut self, n: &Node) -> Result<String, Problem> {
        let num = self.line(n.range.start);
        let mut lines = Vec::new();
        for l in (1..num).rev() {
            if let Some(c) = self.comments.remove(&l) {
                lines.push(c)
            } else {
                break;
            }
        }
        lines.reverse();
        let tail = self
            .doc
            .lines()
            .get(num - 1)
            .and_then(|l| self.doc.as_str().get(n.range.end..l.content.end))
            .unwrap_or("")
            .trim_start();
        if let Some(c) = tail.strip_prefix('#') {
            lines.push(c.strip_prefix(' ').unwrap_or(c).to_owned())
        }
        let description = lines.join("\n");
        if description == "-" || description.contains(['\n', '\r']) {
            return Err((Reason::Structure, description.into()));
        }
        Ok(description)
    }
    fn row(&mut self, tc: u32, slot: u32, n: &Node, window: Option<(u64, u64)>, slot_line: usize) {
        if !n.children.is_empty() {
            self.refuse(n, Reason::Structure, cause::lines_under());
            return;
        }
        match self.description(n).and_then(|description| {
            let (cmd, params) = self.fields(n, window)?;
            if params.contains(['\n', '\r']) {
                return Err((Reason::Structure, params.into()));
            }
            Ok([
                tc.to_string(),
                slot.to_string(),
                cmd,
                params,
                window.map_or(0, |(_, end)| end).to_string(),
                description,
            ])
        }) {
            Ok(fields) => {
                let row = CsvRow {
                    line: self.rows.len() + 2,
                    record: cells::emit(&fields),
                    cells: fields,
                    source: (slot_line, self.line(n.range.start)),
                };
                self.rows.push(row)
            }
            Err((r, msg)) => self.fail(self.line(n.range.start), r, msg),
        }
    }
    fn fields(
        &mut self,
        n: &Node,
        window: Option<(u64, u64)>,
    ) -> Result<(String, String), Problem> {
        let bad = || (Reason::Structure, cause::no_form());
        match (&n.kind, window) {
            (NodeKind::Wait(v), None) => {
                let ms = values::duration(v, self.reg)?;
                let map = values::reverse_map(self.reg, CsvKind::Wait, None, "", "wait")?;
                let params = if ms == 0 {
                    String::new()
                } else {
                    format!("{}={ms}", map.params[0].0)
                };
                Ok((map.names[0].clone(), params))
            }
            (NodeKind::Action(a), None) if a.vendor.is_none() => {
                let row = self.member_row(
                    CsvKind::Action,
                    &a.role.value,
                    &a.verb.value,
                    &a.args,
                    a.primary.as_ref(),
                    None,
                )?;
                let map = self
                    .reg
                    .csv_commands()
                    .named(&row.0)
                    .map_err(|e| (e.into(), row.0.clone().into()))?;
                let line = self.line(n.range.start);
                let original = self
                    .doc
                    .text(self.doc.lines()[line - 1].content)
                    .unwrap_or("");
                self.holdings
                    .action(self.reg, map, &a.role.value, line, original)?;
                Ok(row)
            }
            (NodeKind::Expect(j), Some((delay, ms))) if j.hold.is_none() => {
                let Operand::Reading {
                    role,
                    reading,
                    field: None,
                    args,
                } = &j.condition.left
                else {
                    return Err((Reason::Structure, cause::expect_source()));
                };
                let (id, _) = self
                    .roles
                    .get(&role.value)
                    .ok_or_else(|| (Reason::Unresolved, role.value.as_str().into()))?;
                let device = self.reg.type_by_id(id).ok_or_else(bad)?;
                let decl = device
                    .reading(&reading.value)
                    .ok_or_else(|| (Reason::Unresolved, reading.value.as_str().into()))?;
                let kind = if decl.class == hbs_catalog::ReadingClass::Event {
                    if delay != 0 {
                        return Err((Reason::Timing, format!("{delay} ms").into()));
                    }
                    CsvKind::Event
                } else {
                    return Err((Reason::Timing, format!("{ms} ms").into()));
                };
                // A reading the packs map to no CSV command has no mapping, whatever its test:
                // the missing map is the cause (FR-VER-8).
                values::reverse_map(
                    self.reg,
                    kind,
                    Some(id),
                    role.value.as_str(),
                    reading.value.as_str(),
                )?;
                let expected = match &j.condition.test {
                    ConditionTest::Occurs => None,
                    ConditionTest::InRange { low, high }
                        if matches!(low.value, ValueExpr::Quantity { .. })
                            && self.doc.text(low.range) == self.doc.text(high.range) =>
                    {
                        Some(low)
                    }
                    ConditionTest::Compare { op, value }
                        if op.value == CompareOp::Eq
                            && !matches!(value.value, ValueExpr::Quantity { .. }) =>
                    {
                        Some(value)
                    }
                    _ => return Err((Reason::Structure, cause::expect_test())),
                };
                self.member_row(kind, &role.value, &reading.value, args, None, expected)
            }
            // Package FX-ASK1 (ADR 0038 decision 4): a person's answer has no CSV form.
            (NodeKind::Ask(_) | NodeKind::Operator(_), _) => {
                Err((Reason::Structure, cause::person()))
            }
            _ => Err(bad()),
        }
    }
    fn member_row(
        &mut self,
        kind: CsvKind,
        role: &Name,
        member: &Name,
        args: &[Argument],
        primary: Option<&Spanned<ValueExpr>>,
        expected: Option<&Spanned<ValueExpr>>,
    ) -> Result<(String, String), Problem> {
        let (id, _) = self
            .roles
            .get(role)
            .ok_or_else(|| (Reason::Unresolved, role.as_str().into()))?;
        // The line resolves before its CSV form is looked for (`hbs_plan.md` 1680, J47; BB3
        // FN-F1): a member or an argument the type does not declare is unresolved whatever the
        // packs map, and only a line that resolves can have no mapping.
        values::declared(self.reg, kind, id, role.as_str(), member, args)?;
        let map = values::reverse_map(self.reg, kind, Some(id), role.as_str(), member.as_str())?;
        let decl = values::member(self.reg, map)?;
        let mut kv = Vec::new();
        let mut names = BTreeSet::new();
        if let CsvRole::Parameter(n) = &map.role {
            kv.push(format!("{}={}", n.as_str(), role.as_str()))
        }
        // An argument the map gives no CSV key for has no CSV form: the line resolves.
        let unmapped = |name: &str| -> Problem {
            (
                Reason::Unmapped,
                format!(
                    "{} · {name}",
                    values::mapped(role.as_str(), member.as_str())
                )
                .into(),
            )
        };
        let mut add = |name: &Name, val: &Spanned<ValueExpr>| -> Result<(), Problem> {
            let (key, _) = map
                .params
                .iter()
                .find(|(_, n)| n == name)
                .ok_or_else(|| unmapped(name.as_str()))?;
            if !names.insert(name.clone()) {
                return Err((Reason::Params, name.as_str().into()));
            }
            let ty = values::expected_type(&decl, name)
                .ok_or_else(|| (Reason::Declaration, name.as_str().into()))?;
            kv.push(format!(
                "{key}={}",
                cells::parameter(&values::to_cell(self.doc, val, ty, self.reg)?)
            ));
            Ok(())
        };
        if let Some(p) = primary {
            let param = decl
                .params
                .iter()
                .find(|p| p.primary)
                .ok_or_else(|| (Reason::Params, "primary".into()))?;
            add(&param.name, p)?
        }
        for a in args {
            add(&a.name.value, &a.value)?
        }
        if let Some(v) = expected {
            let n = expected_name(map).ok_or_else(|| unmapped("expected"))?;
            add(n, v)?
        }
        if let Some(missing) = decl
            .params
            .iter()
            .find(|p| p.required && !names.contains(&p.name))
        {
            return Err((Reason::Params, missing.name.as_str().into()));
        }
        values::omissions(map, |name| names.contains(name))?;
        self.used.insert(role.clone());
        Ok((map.names[0].clone(), kv.join(";")))
    }
}
fn expected_name(map: &CsvCommand) -> Option<&Name> {
    map.params
        .iter()
        .map(|(_, n)| n)
        .find(|n| n.as_str() == "expected")
}

/// The roles a line and the lines under it read or act on.
fn roles_read(node: &Node, found: &mut BTreeSet<Name>) {
    let operand = |operand: &Operand, found: &mut BTreeSet<Name>| {
        if let Operand::Reading { role, .. } = operand {
            found.insert(role.value.clone());
        }
    };
    match &node.kind {
        NodeKind::Action(action) => {
            found.insert(action.role.value.clone());
        }
        NodeKind::Start(start) => {
            found.insert(start.role.value.clone());
        }
        NodeKind::Expect(judge) | NodeKind::Always(judge) | NodeKind::Never(judge) => {
            operand(&judge.condition.left, found)
        }
        NodeKind::WaitUntil { condition, .. } | NodeKind::Watch { condition, .. } => {
            operand(&condition.left, found)
        }
        NodeKind::Let { source, .. } => operand(source, found),
        _ => {}
    }
    for child in &node.children {
        roles_read(child, found);
    }
}

/// The causes of the refusals of a conversion to CSV, in both languages (FR-VER-8): what makes
/// the line one the six-column form cannot hold, not the line again.
mod cause {
    use hbs_schema::human_text;
    use hbs_schema::language::LocalizedText;

    pub(super) fn title(test: bool) -> LocalizedText {
        if test {
            human_text!(
                "the test title is not a decimal number above the one before (it is the TC# column)",
                "테스트 제목이 앞의 것보다 큰 10진 번호가 아님(TC# 열)"
            )
        } else {
            human_text!(
                "the step title is not a decimal number above the one before (it is the Sequence column)",
                "step 제목이 앞의 것보다 큰 10진 번호가 아님(Sequence 열)"
            )
        }
    }
    pub(super) fn no_steps() -> LocalizedText {
        human_text!(
            "a test without steps has no CSV row",
            "step이 없는 테스트에는 CSV 행이 없음"
        )
    }
    pub(super) fn outside_step() -> LocalizedText {
        human_text!(
            "a line of a test outside a titled step has no CSV slot",
            "제목 있는 step 밖의 테스트 줄에는 CSV 슬롯이 없음"
        )
    }
    pub(super) fn empty_step() -> LocalizedText {
        human_text!(
            "a step without lines has no CSV row",
            "줄이 없는 step에는 CSV 행이 없음"
        )
    }
    pub(super) fn window_alone() -> LocalizedText {
        human_text!(
            "a window is a CSV slot only as the step's one line, with full and one line under it",
            "창은 step의 유일한 줄이고 full이며 아래에 줄이 하나일 때만 CSV 슬롯이 됨"
        )
    }
    pub(super) fn window_delay() -> LocalizedText {
        human_text!(
            "a window's delay other than zero or its length has no CSV time",
            "0도 길이도 아닌 창의 지연에는 CSV 시간이 없음"
        )
    }
    pub(super) fn lines_under() -> LocalizedText {
        human_text!(
            "a line with lines under it has no CSV row",
            "아래에 줄이 있는 줄에는 CSV 행이 없음"
        )
    }
    pub(super) fn no_form() -> LocalizedText {
        human_text!(
            "this kind of line has no CSV form",
            "이 종류의 줄에는 CSV 꼴이 없음"
        )
    }
    pub(super) fn person() -> LocalizedText {
        human_text!(
            "a line a person answers (ask, operator) has no CSV form",
            "사람이 답하는 줄(ask, operator)에는 CSV 꼴이 없음"
        )
    }
    pub(super) fn expect_source() -> LocalizedText {
        human_text!(
            "a CSV expectation reads a reading of a role, without a field",
            "CSV 기대는 필드 없이 역할의 읽기를 읽음"
        )
    }
    pub(super) fn expect_test() -> LocalizedText {
        human_text!(
            "a CSV expectation is that the event occurs, equals a value, or lies in a range of one value",
            "CSV 기대는 사건이 일어남, 값과 같음, 한 값의 범위뿐임"
        )
    }
    pub(super) fn uses_needs() -> LocalizedText {
        human_text!(
            "a uses line with needs has no CSV form",
            "needs가 있는 uses 줄에는 CSV 꼴이 없음"
        )
    }
    pub(super) fn role_twice(role: &str) -> LocalizedText {
        human_text!(
            "the role {role} is declared twice",
            "두 번 선언한 역할: {role}"
        )
    }
    pub(super) fn unused_role(role: &str) -> LocalizedText {
        human_text!(
            "no line uses the role {role}, and CSV has no row for a uses line alone",
            "쓰는 줄이 없는 역할: {role}. CSV에는 uses 줄만의 행이 없음"
        )
    }
    pub(super) fn loose_comment() -> LocalizedText {
        human_text!(
            "a comment that is no description of a CSV row",
            "CSV 행의 설명이 아닌 주석"
        )
    }
}
