//! The CSV draft import and the conversion of an unconverted line again (ADR 0056,
//! `scenario-csv.md` 「초안 가져오기」).
//!
//! A slot converts as a whole: when every row of a slot converts and its time has a `.hbt`
//! form, the draft writes the lines the strict conversion writes; otherwise every row of the
//! slot stays an `unconverted` line with its original. A holding a test does not release is an
//! `unconverted hold` line at the test's end. The plan refuses to run while such a line is left
//! (`unconverted-line`), so a draft never runs as if its rows had converted.

use std::collections::{BTreeMap, BTreeSet};

use hbs_catalog::{Registry, TypeLookup};
use hbs_schema::Name;
use hbs_script::{Node, NodeKind, Script, UNCONVERTED, UnconvertedReason};
use hbs_text::{ByteRange, Line, LineEnding, LineId, Patch, TextDocument};

use super::forward::{self, Operation, Roles, Shape, Spellings};
use super::state::{Effect, Holdings};
use super::{HEADER, Reason, Refusal, admit, bounded, cells};

/// A CSV test file as a draft `.hbt` (ADR 0056).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    /// The `.hbt` text, every line ending with LF. When the strict conversion converts the
    /// file, these are its bytes.
    pub text: String,
    /// How many CSV rows became `.hbt` lines.
    pub converted: usize,
    /// How many `unconverted` lines the draft has for each reason that has one, in the order
    /// of [`UnconvertedReason::ALL`]. A `hold` line counts once per release command.
    pub unconverted: Vec<(UnconvertedReason, usize)>,
}

impl Draft {
    /// The number of `unconverted` lines of the draft.
    pub fn unconverted_lines(&self) -> usize {
        self.unconverted.iter().map(|(_, n)| n).sum()
    }
}

/// The word of an `unconverted` line for a row the conversion refuses for `reason`, when the
/// row can stay in a draft. A refusal of the file's form or its limits (`Syntax`, `Limit`) and
/// a refusal that only the `.hbt` to CSV direction gives (`Unmapped`) have none: such a CSV has
/// no draft.
pub fn unconverted_reason(reason: &Reason) -> Option<UnconvertedReason> {
    match reason {
        Reason::Unresolved => Some(UnconvertedReason::Unresolved),
        Reason::Params => Some(UnconvertedReason::Param),
        Reason::Conflict => Some(UnconvertedReason::Conflict),
        Reason::Structure => Some(UnconvertedReason::Structure),
        Reason::Timing => Some(UnconvertedReason::Timing),
        Reason::Declaration => Some(UnconvertedReason::Declaration),
        Reason::Syntax | Reason::Limit | Reason::Unmapped => None,
    }
}

/// The `unconverted` line of `original` with `reason`, without indentation: the row raw, `'`
/// written twice.
pub fn unconverted_line(reason: UnconvertedReason, original: &str) -> String {
    format!(
        "{UNCONVERTED} {} '{}'",
        reason.as_str(),
        original.replace('\'', "''")
    )
}

/// The draft of the CSV test file `csv` (ADR 0056). The refusals are those of a CSV that has
/// no draft: the input's limits, a pack's map that does not read, a row of the CSV that does
/// not read (`Syntax`, a `Params` cell that is no `key=value` list), and the output's limits.
pub fn draft(csv: &TextDocument, registry: &Registry) -> Result<Draft, Vec<Refusal>> {
    admit(csv, registry)?;
    let draft = write(csv, registry)?;
    bounded(&draft.text)?;
    Ok(draft)
}

fn write(doc: &TextDocument, reg: &Registry) -> Result<Draft, Vec<Refusal>> {
    let (rows, mut errors) = cells::read(doc.as_str());
    if !errors.is_empty() {
        errors.sort_by_key(|r| r.line);
        return Err(errors);
    }
    let mut roles = Roles::new();
    let mut spellings = Spellings::new();
    let mut body = String::new();
    let mut holdings = Holdings::default();
    let mut counts: BTreeMap<UnconvertedReason, usize> = BTreeMap::new();
    let mut converted = 0;
    let mut refused = Vec::new();
    let mut test = None;
    for ((tc, slot), rows) in forward::slots(rows) {
        if test != Some(tc) {
            if test.is_some() {
                holds(&mut body, &mut holdings, &mut counts);
            }
            test = Some(tc);
            body.push_str(&format!("test {tc}\n"))
        }
        body.push_str(&format!("  step {slot}\n"));
        let ops = forward::operations(&rows, reg, &mut roles, &mut spellings);
        let words: Vec<UnconvertedReason> = if ops.iter().all(Result::is_ok) {
            let ops: Vec<Operation> = ops.into_iter().flatten().collect();
            match forward::shape(&rows, &ops) {
                Shape::Lines(lines) => {
                    for (row, op) in rows.iter().zip(&ops) {
                        if let Some(effect) = &op.effect {
                            holdings.apply(effect.clone(), row.line, row.original);
                        }
                    }
                    forward::write(&mut body, "    ", &lines);
                    converted += rows.len();
                    continue;
                }
                Shape::Limit((reason, msg)) => {
                    refused.push(Refusal::new(rows[0].line, rows[0].original, reason, msg));
                    continue;
                }
                Shape::Timing(_) => vec![UnconvertedReason::Timing; rows.len()],
            }
        } else {
            let mut words = Vec::new();
            for (row, op) in rows.iter().zip(ops) {
                words.push(match op {
                    Ok(_) => UnconvertedReason::Slot,
                    Err((reason, msg)) => match unconverted_reason(&reason) {
                        Some(word) => word,
                        None => {
                            refused.push(Refusal::new(row.line, row.original, reason, msg));
                            UnconvertedReason::Slot
                        }
                    },
                });
            }
            words
        };
        for (row, word) in rows.iter().zip(words) {
            body.push_str("    ");
            body.push_str(&unconverted_line(word, row.original));
            body.push('\n');
            *counts.entry(word).or_default() += 1;
        }
    }
    if test.is_some() {
        holds(&mut body, &mut holdings, &mut counts);
    }
    if !refused.is_empty() {
        refused.sort_by_key(|r| r.line);
        return Err(refused);
    }
    Ok(Draft {
        text: forward::with_roles(&roles, &body),
        converted,
        unconverted: counts.into_iter().collect(),
    })
}

/// The `hold` lines of the test just written: one per release command it does not reach.
fn holds(
    body: &mut String,
    holdings: &mut Holdings,
    counts: &mut BTreeMap<UnconvertedReason, usize>,
) {
    for command in holdings.finish_draft() {
        body.push_str("  ");
        body.push_str(&unconverted_line(UnconvertedReason::Hold, &command));
        body.push('\n');
        *counts.entry(UnconvertedReason::Hold).or_default() += 1;
    }
}

/// What converting an `unconverted` line again changes (ADR 0056).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reconverted {
    /// The patches of the snapshot, in document order and none overlapping: the slot's
    /// `unconverted` lines replaced by its lines (the first one's line) and taken out (the
    /// others), the `uses` lines of roles the document did not declare, and the `hold` lines of
    /// holdings the test now leaves. No other byte changes.
    pub patches: Vec<Patch>,
    /// How many CSV rows became `.hbt` lines: the rows of the slot.
    pub rows: usize,
    /// How many `uses` lines were added.
    pub uses: usize,
    /// How many `unconverted hold` lines were added.
    pub holds: usize,
}

/// Why an `unconverted` line was not converted again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReconvertRefusal {
    /// The line is no `unconverted` line of a row: another line, or no line of this snapshot.
    NotUnconverted,
    /// The line is a `hold` line. It stays until a person removes it, once the test releases
    /// what it holds.
    Hold,
    /// The slot still does not convert: the refusals, each on the line of its row with the row
    /// as its original. The document is left as it is.
    Refused(Vec<Refusal>),
}

/// The `unconverted` line `line` of `document` converted again with the packs' maps of
/// `registry` (ADR 0056): the rows of every `unconverted` line of its slot (the lines beside it
/// whose rows have its TC# and Sequence) are looked at together, as the draft looked at them.
pub fn reconvert(
    document: &TextDocument,
    line: LineId,
    registry: &Registry,
) -> Result<Reconverted, ReconvertRefusal> {
    admit(document, registry).map_err(ReconvertRefusal::Refused)?;
    let script = hbs_script::parse(document);
    let mut path = Vec::new();
    if !find(&script.nodes, line, &mut path) {
        return Err(ReconvertRefusal::NotUnconverted);
    }
    let (Some(node), Some(parent)) = (path.pop(), path.last().copied()) else {
        return Err(ReconvertRefusal::NotUnconverted);
    };
    let NodeKind::Unconverted(own) = &node.kind else {
        return Err(ReconvertRefusal::NotUnconverted);
    };
    if own.reason.value == UnconvertedReason::Hold {
        return Err(ReconvertRefusal::Hold);
    }
    let number = |id: LineId| line_of(document, id).map_or(0, |l| l.number);
    let Some(key) = slot_of(&own.original.value) else {
        let text = row_text(&own.original.value);
        let (_, errors) = cells::read(&text);
        return Err(ReconvertRefusal::Refused(
            errors
                .into_iter()
                .map(|mut refusal| {
                    refusal.line = number(node.line);
                    refusal.original = own.original.value.clone();
                    refusal
                })
                .collect(),
        ));
    };
    // The slot: every `unconverted` row line beside this one with its TC# and Sequence.
    let members: Vec<(&Node, &str)> = parent
        .children
        .iter()
        .filter_map(|child| match &child.kind {
            NodeKind::Unconverted(other)
                if other.reason.value != UnconvertedReason::Hold
                    && slot_of(&other.original.value) == Some(key) =>
            {
                Some((child, other.original.value.as_str()))
            }
            _ => None,
        })
        .collect();
    let texts: Vec<String> = members.iter().map(|(_, row)| row_text(row)).collect();
    let mut rows = Vec::new();
    for (&(member, original), text) in members.iter().zip(&texts) {
        let (read, _) = cells::read(text);
        for mut row in read {
            row.line = number(member.line);
            row.original = original;
            rows.push(row);
        }
    }
    let mut roles = declared_roles(&script);
    let before = roles.clone();
    // The spellings of this slot alone: the document keeps no CSV spelling of its roles.
    let ops = forward::operations(&rows, registry, &mut roles, &mut Spellings::new());
    let mut refusals = Vec::new();
    let mut converted = Vec::new();
    for (row, op) in rows.iter().zip(ops) {
        match op {
            Ok(op) => converted.push(op),
            Err((reason, msg)) => refusals.push(Refusal::new(row.line, row.original, reason, msg)),
        }
    }
    if !refusals.is_empty() {
        return Err(ReconvertRefusal::Refused(refusals));
    }
    let lines = match forward::shape(&rows, &converted) {
        Shape::Lines(lines) => lines,
        Shape::Limit((reason, msg)) => {
            return Err(ReconvertRefusal::Refused(vec![Refusal::new(
                rows[0].line,
                rows[0].original,
                reason,
                msg,
            )]));
        }
        Shape::Timing(problems) => {
            return Err(ReconvertRefusal::Refused(
                rows.iter()
                    .zip(problems)
                    .map(|(row, (reason, msg))| Refusal::new(row.line, row.original, reason, msg))
                    .collect(),
            ));
        }
    };
    let unit = " ".repeat(script.indent_unit.unwrap_or(2));
    let mut patches = Vec::new();
    // The slot's lines in place of its first `unconverted` line; the other lines go.
    let first = members.first().and_then(|(m, _)| line_of(document, m.line));
    let Some(first) = first else {
        return Err(ReconvertRefusal::NotUnconverted);
    };
    let indent = document
        .text(ByteRange {
            start: first.content.start,
            end: members[0].0.range.start,
        })
        .unwrap_or("");
    let eol = ending_near(document, first);
    let text: Vec<String> = lines
        .iter()
        .map(|(depth, text)| format!("{indent}{}{text}", unit.repeat(*depth)))
        .collect();
    patches.push(Patch {
        range: first.content,
        text: text.join(eol),
    });
    let mut gone: Vec<ByteRange> = Vec::new();
    for (member, _) in members.iter().skip(1) {
        if let Some(l) = line_of(document, member.line) {
            let start = if l.ending == LineEnding::None {
                // The last line without an ending: the line before it gives up its ending.
                previous_content_end(document, l).unwrap_or(l.range.start)
            } else {
                l.range.start
            };
            gone.push(ByteRange {
                start,
                end: l.range.end,
            });
        }
    }
    for range in merged(gone) {
        patches.push(Patch {
            range,
            text: String::new(),
        });
    }
    // The `uses` lines of the roles the slot binds that the document did not declare.
    let added: Vec<(&String, &String)> = roles
        .iter()
        .filter(|(role, _)| !before.contains_key(*role))
        .collect();
    if !added.is_empty() {
        let at = uses_place(document, &script);
        let text: String = added
            .iter()
            .map(|(role, ty)| format!("uses {ty} {role}{eol}"))
            .collect();
        patches.push(Patch {
            range: ByteRange { start: at, end: at },
            text,
        });
    }
    // The holdings of the test with the slot's lines in place: a release it does not reach
    // and no `hold` line names is a new `hold` line at its end.
    let scope = path
        .iter()
        .rev()
        .find(|n| matches!(n.kind, NodeKind::Test(_)))
        .or(path.first())
        .copied();
    let mut holds = 0;
    if let Some(scope) = scope {
        let mut holdings = Holdings::default();
        let firsts: Vec<LineId> = members.iter().map(|(m, _)| m.line).collect();
        let slot_effects: Vec<(Effect, usize, &str)> = rows
            .iter()
            .zip(&converted)
            .filter_map(|(row, op)| {
                op.effect
                    .clone()
                    .map(|effect| (effect, row.line, row.original))
            })
            .collect();
        let mut held = HeldWalk {
            document,
            registry,
            roles: &roles,
            holdings: &mut holdings,
            slot: &firsts,
            slot_effects: Some(slot_effects),
            named: BTreeSet::new(),
        };
        held.walk(&scope.children);
        let named = std::mem::take(&mut held.named);
        let pending: Vec<String> = holdings
            .finish_draft()
            .into_iter()
            .filter(|command| !named.contains(command))
            .collect();
        if !pending.is_empty()
            && let Some(last) = last_line(scope).and_then(|id| line_of(document, id))
        {
            let scope_indent = line_of(document, scope.line)
                .and_then(|l| {
                    document.text(ByteRange {
                        start: l.content.start,
                        end: scope.range.start,
                    })
                })
                .unwrap_or("");
            let lines: Vec<String> = pending
                .iter()
                .map(|command| {
                    format!(
                        "{scope_indent}{unit}{}",
                        unconverted_line(UnconvertedReason::Hold, command)
                    )
                })
                .collect();
            let text = if last.ending == LineEnding::None {
                format!("{eol}{}", lines.join(eol))
            } else {
                lines.iter().map(|l| format!("{l}{eol}")).collect()
            };
            holds = pending.len();
            patches.push(Patch {
                range: ByteRange {
                    start: last.range.end,
                    end: last.range.end,
                },
                text,
            });
        }
    }
    patches.sort_by_key(|patch| (patch.range.start, patch.range.end));
    Ok(Reconverted {
        patches,
        rows: rows.len(),
        uses: added.len(),
        holds,
    })
}

/// The `unconverted` lines of a parsed document, in line order: each line's id and reason
/// (the count a screen shows, `초안(변환 안 된 줄 <n>)`).
pub fn unconverted_lines(script: &Script) -> Vec<(LineId, UnconvertedReason)> {
    let mut found = Vec::new();
    let mut stack: Vec<&Node> = script.nodes.iter().rev().collect();
    while let Some(node) = stack.pop() {
        if let NodeKind::Unconverted(line) = &node.kind {
            found.push((node.line, line.reason.value));
        }
        stack.extend(node.children.iter().rev());
    }
    found
}

/// The CSV text of one row: the header, the row, LF.
fn row_text(row: &str) -> String {
    format!("{HEADER}\n{row}\n")
}

/// The TC# and Sequence of a row, when the row reads as one CSV row.
fn slot_of(row: &str) -> Option<(u32, u32)> {
    let text = row_text(row);
    let (rows, errors) = cells::read(&text);
    match (rows.as_slice(), errors.is_empty()) {
        ([one], true) => Some((one.tc, one.slot)),
        _ => None,
    }
}

/// The path to the node of `id`: its ancestors, then the node.
fn find<'s>(nodes: &'s [Node], id: LineId, path: &mut Vec<&'s Node>) -> bool {
    for node in nodes {
        path.push(node);
        if node.line == id || find(&node.children, id, path) {
            return true;
        }
        path.pop();
    }
    false
}

fn line_of(document: &TextDocument, id: LineId) -> Option<&Line> {
    document.lines().iter().find(|line| line.id == id)
}

/// The end of the content of the line before `line`.
fn previous_content_end(document: &TextDocument, line: &Line) -> Option<usize> {
    let lines = document.lines();
    let at = lines.iter().position(|l| l.id == line.id)?;
    at.checked_sub(1).map(|before| lines[before].content.end)
}

/// The line ending of `line`, or of the nearest line above it that has one, or LF.
fn ending_near(document: &TextDocument, line: &Line) -> &'static str {
    let lines = document.lines();
    let at = lines.iter().position(|l| l.id == line.id).unwrap_or(0);
    lines[..=at.min(lines.len().saturating_sub(1))]
        .iter()
        .rev()
        .find_map(|l| match l.ending {
            LineEnding::Lf => Some("\n"),
            LineEnding::CrLf => Some("\r\n"),
            LineEnding::None => None,
        })
        .unwrap_or("\n")
}

/// Ranges in document order, those that touch or overlap joined.
fn merged(mut ranges: Vec<ByteRange>) -> Vec<ByteRange> {
    ranges.sort_by_key(|r| (r.start, r.end));
    let mut out: Vec<ByteRange> = Vec::new();
    for range in ranges {
        match out.last_mut() {
            Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
            _ => out.push(range),
        }
    }
    out
}

/// The roles the `uses` lines of the file declare: role to the type name as written.
fn declared_roles(script: &Script) -> Roles {
    script
        .nodes
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Uses(uses) => Some((
                uses.role.value.as_str().to_owned(),
                uses.type_name.value.as_str().to_owned(),
            )),
            _ => None,
        })
        .collect()
}

/// Where a new `uses` line goes: after the last `uses` or `import` line of the file, or after
/// the `hbt` line, or at the start of the first line.
fn uses_place(document: &TextDocument, script: &Script) -> usize {
    let after = script
        .nodes
        .iter()
        .rev()
        .find(|node| matches!(node.kind, NodeKind::Uses(_) | NodeKind::Import(_)))
        .or_else(|| {
            script
                .nodes
                .first()
                .filter(|node| matches!(node.kind, NodeKind::Version(_)))
        });
    match after.and_then(|node| line_of(document, last_line(node).unwrap_or(node.line))) {
        Some(line) => line.range.end,
        None => document
            .lines()
            .first()
            .map_or(0, |line| line.content.start),
    }
}

/// The last line of a node's subtree.
fn last_line(node: &Node) -> Option<LineId> {
    let mut at = node;
    while let Some(last) = at.children.last() {
        at = last;
    }
    Some(at.line)
}

/// The holdings of a scope's lines in line order, with the slot's rows in place of its
/// `unconverted` lines, and the `hold` lines the scope already has.
struct HeldWalk<'w> {
    document: &'w TextDocument,
    registry: &'w Registry,
    roles: &'w Roles,
    holdings: &'w mut Holdings,
    slot: &'w [LineId],
    slot_effects: Option<Vec<(Effect, usize, &'w str)>>,
    named: BTreeSet<String>,
}

impl HeldWalk<'_> {
    fn walk(&mut self, nodes: &[Node]) {
        for node in nodes {
            if self.slot.contains(&node.line) {
                for (effect, line, original) in self.slot_effects.take().unwrap_or_default() {
                    self.holdings.apply(effect, line, original);
                }
                continue;
            }
            match &node.kind {
                NodeKind::Unconverted(line) if line.reason.value == UnconvertedReason::Hold => {
                    self.named.insert(line.original.value.clone());
                }
                NodeKind::Action(action) if action.vendor.is_none() => {
                    if let Some(effect) = self.effect(&action.role.value, &action.verb.value) {
                        let at = line_of(self.document, node.line);
                        let number = at.map_or(0, |l| l.number);
                        let text = at.and_then(|l| self.document.text(l.content)).unwrap_or("");
                        self.holdings.apply(effect, number, text);
                    }
                }
                _ => {}
            }
            self.walk(&node.children);
        }
    }

    /// What `role.verb` does to the role's holdings, when the role's type and its verb resolve.
    fn effect(&self, role: &Name, verb: &Name) -> Option<Effect> {
        let type_name = self.roles.get(role.as_str())?;
        let name = hbs_schema::TypeName::new(type_name)?;
        let TypeLookup::Found(device) = self.registry.lookup(&name) else {
            return None;
        };
        Effect::of(self.registry, &device.id, verb, role).ok()
    }
}
