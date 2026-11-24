use std::collections::{BTreeMap, BTreeSet};

use hbs_catalog::{CsvCommand, CsvKind, CsvRole, Registry, TypeLookup};
use hbs_schema::{Name, Spanned, TypeId};
use hbs_script::{Argument, CompareOp, ConditionTest, Node, NodeKind, Operand, ValueExpr};
use hbs_text::TextDocument;

use super::{HEADER, Problem, Reason, Refusal, cells, values};

struct Writer<'a> {
    doc: &'a TextDocument,
    reg: &'a Registry,
    roles: BTreeMap<Name, (TypeId, usize)>,
    used: BTreeSet<Name>,
    comments: BTreeMap<usize, String>,
    holdings: super::state::Holdings,
    errors: Vec<Refusal>,
    rows: Vec<String>,
}
pub(super) fn convert(doc: &TextDocument, reg: &Registry) -> Result<String, Vec<Refusal>> {
    let mut w = Writer {
        doc,
        reg,
        roles: BTreeMap::new(),
        used: BTreeSet::new(),
        comments: BTreeMap::new(),
        holdings: Default::default(),
        errors: vec![],
        rows: vec![HEADER.into()],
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
    let mut previous = None;
    for n in &script.nodes {
        w.structural_comment(n);
        match &n.kind {
            NodeKind::Version(v) if v.value == 1 => (),
            NodeKind::Uses(u) if u.needs.is_empty() => {
                let TypeLookup::Found(kind) = reg.lookup(&u.type_name.value) else {
                    w.reject(n, Reason::Unresolved);
                    continue;
                };
                if w.roles
                    .insert(
                        u.role.value.clone(),
                        (kind.id.clone(), w.line(n.range.start)),
                    )
                    .is_some()
                {
                    w.reject(n, Reason::Conflict)
                }
            }
            NodeKind::Test(t) => {
                let Some(tc) = ascending(&t.value, &mut previous) else {
                    w.reject(n, Reason::Structure);
                    continue;
                };
                if n.children.is_empty() {
                    w.reject(n, Reason::Structure)
                }
                let mut last = None;
                for step in &n.children {
                    w.structural_comment(step);
                    let NodeKind::Step(Some(title)) = &step.kind else {
                        w.reject(step, Reason::Structure);
                        continue;
                    };
                    let Some(slot) = ascending(&title.value, &mut last) else {
                        w.reject(step, Reason::Structure);
                        continue;
                    };
                    w.step(tc, slot, step);
                }
                w.holdings.finish_test(&mut w.errors);
            }
            _ => w.reject(n, Reason::Structure),
        }
    }
    for (role, (_, line)) in std::mem::take(&mut w.roles) {
        if !w.used.contains(&role) {
            w.fail(line, Reason::Structure, "uses");
        }
    }
    for (line, c) in std::mem::take(&mut w.comments) {
        w.fail(line, Reason::Structure, c)
    }
    if !w.errors.is_empty() {
        w.errors.sort_by_key(|e| e.line);
        return Err(w.errors);
    }
    w.rows.push(String::new());
    Ok(w.rows.join("\n"))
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
    fn reject(&mut self, n: &Node, why: Reason) {
        self.fail(
            self.line(n.range.start),
            why.clone(),
            self.doc.text(n.range).unwrap_or(""),
        );
        for c in &n.children {
            self.reject(c, why.clone())
        }
    }
    fn step(&mut self, tc: u32, slot: u32, step: &Node) {
        if step.children.is_empty() {
            self.reject(step, Reason::Structure);
            return;
        }
        for n in &step.children {
            if let NodeKind::Within(w) = &n.kind {
                self.structural_comment(n);
                if w.full.is_none() || step.children.len() != 1 || n.children.len() != 1 {
                    self.reject(n, Reason::Timing);
                    continue;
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
                    self.reject(n, Reason::Timing);
                    continue;
                }
                for c in &n.children {
                    self.row(tc, slot, c, Some((delay, ms)))
                }
            } else {
                self.row(tc, slot, n, None)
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
                    "No CSV description cell for this comment",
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
    fn row(&mut self, tc: u32, slot: u32, n: &Node, window: Option<(u64, u64)>) {
        if !n.children.is_empty() {
            self.reject(n, Reason::Structure);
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
            Ok(f) => self.rows.push(cells::emit(&f)),
            Err((r, msg)) => self.fail(self.line(n.range.start), r, msg),
        }
    }
    fn fields(
        &mut self,
        n: &Node,
        window: Option<(u64, u64)>,
    ) -> Result<(String, String), Problem> {
        let bad = || {
            (
                Reason::Structure,
                self.doc.text(n.range).unwrap_or("").into(),
            )
        };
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
                    return Err(bad());
                };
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
                    _ => return Err(bad()),
                };
                let (id, _) = self
                    .roles
                    .get(&role.value)
                    .ok_or_else(|| (Reason::Unresolved, role.value.as_str().into()))?;
                let device = self.reg.type_by_id(id).ok_or_else(bad)?;
                let decl = device.reading(&reading.value).ok_or_else(bad)?;
                let kind = if decl.class == hbs_catalog::ReadingClass::Event {
                    if delay != 0 {
                        return Err((Reason::Timing, format!("{delay} ms").into()));
                    }
                    CsvKind::Event
                } else {
                    return Err((Reason::Timing, format!("{ms} ms").into()));
                };
                self.member_row(kind, &role.value, &reading.value, args, None, expected)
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
        let map = values::reverse_map(self.reg, kind, Some(id), role.as_str(), member.as_str())?;
        let decl = values::member(self.reg, map)?;
        let mut kv = Vec::new();
        let mut names = BTreeSet::new();
        if let CsvRole::Parameter(n) = &map.role {
            kv.push(format!("{}={}", n.as_str(), role.as_str()))
        }
        let mut add = |name: &Name, val: &Spanned<ValueExpr>| -> Result<(), Problem> {
            let (key, _) = map
                .params
                .iter()
                .find(|(_, n)| n == name)
                .ok_or_else(|| (Reason::Unresolved, name.as_str().into()))?;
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
            let n = expected_name(map)?;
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
fn expected_name(map: &CsvCommand) -> Result<&Name, Problem> {
    map.params
        .iter()
        .map(|(_, n)| n)
        .find(|n| n.as_str() == "expected")
        .ok_or_else(|| (Reason::Unresolved, "expected".into()))
}
