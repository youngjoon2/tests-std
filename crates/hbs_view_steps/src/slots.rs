//! Fixed-size presentation summaries prepared with the plan rows.
use crate::{CardRecord, rows::Row};
use gpui::SharedString;
use hbs_script::{NodeKind, Operand};
use hbs_text::{LineId, TextDocument};
use hbs_ui::UiLanguage;
use std::collections::{BTreeMap, HashMap};

#[derive(Default)]
pub(crate) struct Slot {
    pub title: SharedString,
    pub counts: SharedString,
    pub roles: Vec<RoleRow>,
    pub number: Option<usize>,
    pub row_count: usize,
    pub preview: SharedString,
    pub readings: HashMap<LineId, SharedString>,
}
pub(crate) struct RoleRow {
    pub name: SharedString,
    pub events: SharedString,
    pub action: bool,
    pub windows: std::sync::Arc<[hbs_ui::lane::LaneShape]>,
}

struct Fact {
    kind: &'static str,
    role: Option<String>,
    short: SharedString,
}

fn fact(kind: &NodeKind, lang: UiLanguage) -> Option<Fact> {
    let reading = |mode, op: &Operand| {
        if let Operand::Reading { role, reading, .. } = op {
            Fact {
                kind: mode,
                role: Some(role.value.as_str().into()),
                short: reading.value.as_str().to_owned().into(),
            }
        } else {
            Fact {
                kind: mode,
                role: None,
                short: mode.into(),
            }
        }
    };
    let (kind, role, short) = match kind {
        NodeKind::Action(a) => (
            lang.label("Action", "동작"),
            Some(a.role.value.as_str()),
            a.verb.value.as_str(),
        ),
        NodeKind::Start(a) => (
            "start",
            Some(a.role.value.as_str()),
            a.member.value.as_str(),
        ),
        NodeKind::Expect(j) => return Some(reading("expect", &j.condition.left)),
        NodeKind::Always(j) => return Some(reading("always", &j.condition.left)),
        NodeKind::Never(j) => return Some(reading("never", &j.condition.left)),
        NodeKind::WaitUntil { condition, .. } => {
            return Some(reading("wait until", &condition.left));
        }
        NodeKind::Let { source, .. } => return Some(reading("let", source)),
        NodeKind::Within(_) => ("within", None, "within"),
        NodeKind::Wait(_) => ("wait", None, "wait"),
        NodeKind::Call(_) => ("call", None, "call"),
        NodeKind::Ask(_) => ("ask", None, "ask"),
        NodeKind::Operator(_) => ("operator", None, "operator"),
        NodeKind::Step(_) => return None,
        _ => return None,
    };
    Some(Fact {
        kind,
        role: role.map(str::to_owned),
        short: short.to_owned().into(),
    })
}

pub(crate) fn build(
    cards: &[CardRecord],
    rows: &[Row],
    card_lines: &HashMap<LineId, usize>,
    analysis: &hbs_workspace::DocumentAnalysis,
    text: &TextDocument,
    lanes: &crate::lanes::LanesByCard,
    lang: UiLanguage,
) -> (Vec<Slot>, HashMap<LineId, SharedString>) {
    let script = analysis.script.as_deref();
    let file = analysis.projection.as_deref().map_or(0, |p| p.file);
    let mut facts = HashMap::new();
    let mut window_roles = HashMap::<LineId, Vec<String>>::new();
    let mut stack: Vec<_> = script
        .into_iter()
        .flat_map(|s| s.nodes.iter().map(|n| (n, None)))
        .collect();
    while let Some((node, window)) = stack.pop() {
        if let Some(f) = fact(&node.kind, lang) {
            if let (Some(window), Some(role)) = (window, &f.role) {
                let names = window_roles.entry(window).or_default();
                if !names.contains(role) {
                    names.push(role.clone());
                }
            }
            facts.insert(node.line, f);
        }
        let window = if matches!(node.kind, NodeKind::Within(_)) {
            Some(node.line)
        } else {
            window
        };
        stack.extend(node.children.iter().map(|n| (n, window)));
    }
    let mut slots: Vec<_> = cards
        .iter()
        .map(|card| Slot {
            title: card
                .title
                .as_deref()
                .or_else(|| {
                    facts
                        .get(&card.source.line)
                        .filter(|_| card.source.file == file)
                        .map(|f| f.short.as_str())
                })
                .unwrap_or(&card.raw)
                .to_owned()
                .into(),
            number: (card.source.file == file)
                .then(|| text.line(card.source.line))
                .flatten()
                .map(|l| l.number),
            ..Default::default()
        })
        .collect();
    let mut counts = vec![BTreeMap::<&str, usize>::new(); cards.len()];
    let mut roles = vec![Vec::<(String, Vec<SharedString>, bool)>::new(); cards.len()];
    let mut indices = HashMap::<(usize, &str), usize>::new();
    let mut marks = vec![String::new(); cards.len()];
    let mut owners = Vec::<Option<usize>>::with_capacity(rows.len());
    for row in rows {
        let slot = row
            .line
            .and_then(|l| card_lines.get(&l).copied())
            .or_else(|| row.parent.and_then(|p| owners[p]));
        owners.push(slot);
        if let Some(i) = slot {
            slots[i].row_count += 1;
        }
        if let (Some(i), Some(f)) = (slot, row.line.and_then(|l| facts.get(&l))) {
            *counts[i].entry(f.kind).or_default() += 1;
            if marks[i].chars().count() < 12 {
                marks[i].push(match f.kind {
                    "within" => '━',
                    "wait" | "wait until" => '┄',
                    "always" => '▬',
                    "never" => '▧',
                    "expect" => '◆',
                    _ => '│',
                });
            }
            if let Some(role) = &f.role {
                if matches!(f.kind, "expect" | "always" | "never" | "wait until" | "let")
                    && let Some(line) = row.line
                {
                    slots[i]
                        .readings
                        .insert(line, format!("{role}.{}", f.short).into());
                }
                let index = *indices.entry((i, role)).or_insert_with(|| {
                    roles[i].push((role.clone(), Vec::new(), false));
                    roles[i].len() - 1
                });
                let (_, words, action) = &mut roles[i][index];
                words.push(f.short.clone());
                *action |= f.kind == lang.label("Action", "동작") || f.kind == "start";
            }
        }
    }
    for (i, (((slot, counts), roles), marks)) in slots
        .iter_mut()
        .zip(counts)
        .zip(roles)
        .zip(marks)
        .enumerate()
    {
        let mut windows = HashMap::<&str, Vec<hbs_ui::lane::LaneShape>>::new();
        if cards[i].source.file == file
            && let Some(card) = lanes.get(&cards[i].source.line)
        {
            for lane in card.lanes.iter() {
                let crate::LaneDrawn::Known { shape, .. } = lane.drawn else {
                    continue;
                };
                if lane.source.file != file {
                    continue;
                }
                let owner = lane
                    .owner
                    .filter(|o| o.file == file)
                    .and_then(|o| facts.get(&o.line)?.role.as_deref());
                let observed = window_roles
                    .get(&lane.source.line)
                    .into_iter()
                    .flatten()
                    .map(String::as_str);
                for role in owner
                    .into_iter()
                    .chain(observed.filter(|r| Some(*r) != owner))
                {
                    windows.entry(role).or_default().push(shape);
                }
            }
        }
        slot.counts = counts
            .iter()
            .map(|(name, n)| format!("{name} {n}"))
            .collect::<Vec<_>>()
            .join(" · ")
            .into();
        slot.preview = marks.into();
        slot.roles = roles
            .into_iter()
            .map(|(name, words, action)| RoleRow {
                action,
                windows: windows.remove(name.as_str()).unwrap_or_default().into(),
                name: name.into(),
                events: words
                    .iter()
                    .map(|s| s.as_str())
                    .collect::<Vec<_>>()
                    .join(" · ")
                    .into(),
            })
            .collect();
    }
    let short = facts
        .into_iter()
        .filter_map(|(line, f)| {
            let number = text.line(line)?.number;
            let summary = f.role.map_or_else(
                || f.short.to_string(),
                |role| format!("{role} · {}", f.short),
            );
            Some((line, format!("{number}  {summary}").into()))
        })
        .collect();
    (slots, short)
}
