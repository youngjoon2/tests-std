//! Fixed-size presentation summaries prepared with the plan rows.
use crate::{CardRecord, rows::Row};
use gpui::SharedString;
use hbs_script::{NodeKind, Operand, Script};
use hbs_text::{LineId, TextDocument};
use hbs_ui::UiLanguage;
use std::collections::{BTreeMap, HashMap};

#[derive(Default)]
pub(crate) struct Slot {
    pub title: SharedString,
    pub counts: SharedString,
    pub roles: Vec<(SharedString, SharedString)>,
    pub number: Option<usize>,
    pub preview: SharedString,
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
    script: Option<&Script>,
    text: &TextDocument,
    file: u32,
    lang: UiLanguage,
) -> Vec<Slot> {
    let mut facts = HashMap::new();
    let mut stack: Vec<_> = script.into_iter().flat_map(|s| s.nodes.iter()).collect();
    while let Some(node) = stack.pop() {
        if let Some(f) = fact(&node.kind, lang) {
            facts.insert(node.line, f);
        }
        stack.extend(node.children.iter());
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
    let mut roles = vec![BTreeMap::<String, Vec<SharedString>>::new(); cards.len()];
    let mut owners = Vec::<Option<usize>>::with_capacity(rows.len());
    for row in rows {
        let slot = row
            .line
            .and_then(|l| card_lines.get(&l).copied())
            .or_else(|| row.parent.and_then(|p| owners[p]));
        owners.push(slot);
        if let (Some(i), Some(f)) = (slot, row.line.and_then(|l| facts.get(&l))) {
            *counts[i].entry(f.kind).or_default() += 1;
            if let Some(role) = &f.role {
                roles[i]
                    .entry(role.clone())
                    .or_default()
                    .push(f.short.clone());
            }
        }
    }
    for ((slot, counts), roles) in slots.iter_mut().zip(counts).zip(roles) {
        slot.counts = counts
            .iter()
            .map(|(name, n)| format!("{name} {n}"))
            .collect::<Vec<_>>()
            .join(" · ")
            .into();
        slot.preview = "▪".repeat(counts.values().sum::<usize>().min(10)).into();
        slot.roles = roles
            .into_iter()
            .map(|(name, words)| {
                (
                    name.into(),
                    words
                        .iter()
                        .map(|s| s.as_str())
                        .collect::<Vec<_>>()
                        .join(" · ")
                        .into(),
                )
            })
            .collect();
    }
    slots
}
