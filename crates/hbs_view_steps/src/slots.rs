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
    pub kind_counts: Vec<(hbs_ui::icons::Icon, SharedString)>,
    pub counters: Vec<(hbs_ui::icons::Icon, SharedString)>,
    pub roles: Vec<RoleRow>,
    pub number: Option<usize>,
    pub row_count: usize,
    pub group: Option<GroupHeader>,
    pub action_ticks: usize,
    pub location: Option<SharedString>,
    pub preview: Option<hbs_ui::lane::LaneShape>,
    pub preview_reading: bool,
    pub preview_hold: Option<hbs_ui::lane::LaneShape>,
    /// A card without a window lane that waits for a condition up to a known limit: its
    /// preview is the wait's dashed box (견본 6판 `.mk.waitc`, package FU3-PLAN).
    pub preview_wait: bool,
    /// The slot length chip of a card whose step has `slot W` (design 6.10 「카드」, package
    /// SLOT-G): the nominal span's words `명목 · 10 ms`, after `격자 · ` when the slot follows the
    /// slot before it on the grid.
    pub slot_chip: Option<SharedString>,
    pub readings: HashMap<LineId, DetailPhrase>,
}
#[derive(Clone, Eq, PartialEq)]
pub(crate) struct GroupHeader {
    pub name: SharedString,
    pub place: SharedString,
    pub tooltip: SharedString,
}

/// Words of the plan in the chunks a line breaks between, as the plan and the view compose
/// them (`hbs_plan::words`, package FU3-PLAN): nothing here cuts a text into pieces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DetailPhrase {
    pub text: SharedString,
    pub chunks: std::sync::Arc<[SharedString]>,
}

impl From<hbs_plan::words::Words> for DetailPhrase {
    fn from(words: hbs_plan::words::Words) -> Self {
        Self {
            text: words.text().into(),
            chunks: words
                .chunks()
                .iter()
                .map(|chunk| SharedString::from(chunk.clone()))
                .collect(),
        }
    }
}

pub(crate) struct RoleRow {
    pub name: SharedString,
    pub device: Option<SharedString>,
    pub events: SharedString,
    pub action: bool,
    pub track: RoleTrack,
}

#[derive(Default)]
pub(crate) struct RoleTrack {
    /// Distinct endpoints with their original ordinal.
    pub ends: Vec<(u16, usize)>,
    /// Union of the green observation bands, sorted by position.
    pub observed: Vec<(u16, u16)>,
    /// Visible parts of the hold bands, each with the topmost source's tooltip.
    pub holds: Vec<(u16, u16, SharedString)>,
}

impl RoleTrack {
    fn new(
        windows: Vec<(hbs_ui::lane::LaneShape, bool)>,
        holds: Vec<(hbs_ui::lane::LaneShape, SharedString)>,
    ) -> Self {
        let mut ends = Vec::with_capacity(windows.len());
        let mut spans = Vec::new();
        for (ordinal, (shape, observed)) in windows.into_iter().enumerate() {
            ends.push((shape.end, ordinal));
            if observed {
                let left = if shape.lead {
                    shape.origin
                } else {
                    shape.start
                };
                if left < shape.end {
                    spans.push((left, shape.end));
                }
            }
        }
        ends.sort_unstable();
        ends.dedup_by_key(|(end, _)| *end);
        spans.sort_unstable();
        let mut observed: Vec<(u16, u16)> = Vec::new();
        for (start, end) in spans {
            if let Some(last) = observed.last_mut().filter(|last| start <= last.1) {
                last.1 = last.1.max(end);
            } else {
                observed.push((start, end));
            }
        }
        // All holds begin at the axis origin. Later bars cover earlier bars;
        // keep the tooltip of the bar actually on top in each visible interval.
        let mut visible_holds = Vec::new();
        let mut covered = 0;
        for (shape, label) in holds.into_iter().rev() {
            let start = shape.start.max(covered);
            if start < shape.end {
                visible_holds.push((start, shape.end, label));
                covered = shape.end;
            }
        }
        Self {
            ends,
            observed,
            holds: visible_holds,
        }
    }
}

#[derive(Clone)]
pub(crate) struct SlotRowSummary {
    pub spans: std::sync::Arc<[hbs_ui::editor::TokenSpan]>,
    pub label: SharedString,
    pub kind: SharedString,
    pub location: SharedString,
    pub icon: hbs_ui::icons::Icon,
}

fn source_spans(
    analysis: &hbs_workspace::DocumentAnalysis,
    start: usize,
    length: usize,
) -> std::sync::Arc<[hbs_ui::editor::TokenSpan]> {
    use hbs_script::TokenClass as Class;
    use hbs_ui::editor::{TokenKind, TokenSpan};
    let end = start + length;
    let first = analysis
        .tokens
        .partition_point(|token| token.range.end <= start);
    analysis.tokens[first..]
        .iter()
        .take_while(|t| t.range.start < end)
        .filter_map(|t| {
            let hbs_workspace::TokenClass::Script(class) = t.class else {
                return None;
            };
            let kind = match class {
                Class::Keyword => TokenKind::Keyword,
                Class::Role | Class::Argument | Class::Name => TokenKind::Name,
                Class::Member => TokenKind::Command,
                Class::Number | Class::Unit | Class::Word => TokenKind::Literal,
                Class::Text | Class::Title => TokenKind::Text,
                Class::Comment => TokenKind::Comment,
                _ => return None,
            };
            Some(TokenSpan {
                range: t.range.start.max(start) - start..t.range.end.min(end) - start,
                kind,
            })
        })
        .collect()
}

struct Fact {
    kind: &'static str,
    role: Option<String>,
    short: SharedString,
}

/// The icon of a line's kind (견본 6판 `KIND_ICON`): an observation is the flask of a test.
fn kind_icon(kind: &str) -> hbs_ui::icons::Icon {
    use hbs_ui::icons::Icon;
    match kind {
        "within" => Icon::Square,
        "expect" | "always" | "never" => Icon::Test,
        "wait" | "wait until" => Icon::Pause,
        "let" => Icon::Command,
        "call" => Icon::Link,
        _ => Icon::Run,
    }
}

/// The color of a kind's icon, the same on a card and in the chosen card's head (견본 6판
/// `.kc`): an action in the function color, a window in the accent, an observation in the
/// string color, a wait as the diagram's wait, a call in the keyword color. These are kinds,
/// not states: no kind takes the verdict's success color (`ux.md` 3).
pub(crate) fn kind_color(icon: hbs_ui::icons::Icon) -> hbs_ui::theme::Token {
    use hbs_ui::{icons::Icon, theme::Token};
    match icon {
        Icon::Run => Token::SyntaxFunction,
        Icon::Test => Token::SyntaxString,
        Icon::Pause => Token::Warning,
        Icon::Link => Token::SyntaxKeyword,
        _ => Token::TextAccent,
    }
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
        NodeKind::Call(call) => {
            return Some(Fact {
                kind: "call",
                role: None,
                short: format!("call {}", call.name.value.as_str()).into(),
            });
        }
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
) -> (Vec<Slot>, HashMap<LineId, SlotRowSummary>) {
    let script = analysis.script.as_deref();
    let file = analysis.projection.as_deref().map_or(0, |p| p.file);
    let mut facts = HashMap::new();
    let mut groups = HashMap::new();
    let mut step_places = HashMap::new();
    let mut devices = HashMap::<String, Option<SharedString>>::new();
    let mut window_roles = HashMap::<LineId, Vec<String>>::new();
    let mut stack: Vec<_> = script
        .into_iter()
        .flat_map(|s| s.nodes.iter().map(|n| (n, None, None::<GroupHeader>)))
        .collect();
    while let Some((node, window, parent_group)) = stack.pop() {
        if let NodeKind::Uses(binding) = &node.kind {
            devices
                .entry(binding.role.value.as_str().to_owned())
                .and_modify(|declared| *declared = None)
                .or_insert_with(|| Some(binding.type_name.value.as_str().to_owned().into()));
        }
        let name = match &node.kind {
            NodeKind::Setup => Some("setup"),
            NodeKind::Teardown => Some("teardown"),
            NodeKind::Test(title) => Some(title.value.as_str()),
            _ => None,
        };
        let group = match (name, text.line(node.line)) {
            (Some(name), Some(line)) => {
                let place = hbs_ui::ui_format!(lang, "line {}", "{}줄", line.number);
                Some(GroupHeader {
                    tooltip: format!("{name} · {place}").into(),
                    name: name.to_owned().into(),
                    place: place.into(),
                })
            }
            _ => parent_group,
        };
        if let Some(group) = &group {
            groups.insert(node.line, group.clone());
        }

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
        if let NodeKind::Test(title) = &node.kind {
            let steps = node
                .children
                .iter()
                .filter(|child| matches!(child.kind, NodeKind::Step(_)));
            for (index, step) in steps.enumerate() {
                let number = index + 1;
                let name = title.value.as_str();
                step_places.insert(
                    step.line,
                    hbs_ui::ui_format!(lang, "{name} · step {number}", "{name} · 단계 {number}")
                        .into(),
                );
            }
        }
        stack.extend(node.children.iter().map(|n| (n, window, group.clone())));
    }
    let mut slots: Vec<_> = cards
        .iter()
        .map(|card| Slot {
            location: (card.source.file == file)
                .then(|| step_places.get(&card.source.line).cloned())
                .flatten(),
            group: (card.source.file == file)
                .then(|| groups.get(&card.source.line).cloned())
                .flatten(),
            title: card
                .title
                .as_deref()
                .map(ToOwned::to_owned)
                .or_else(|| {
                    let f = facts
                        .get(&card.source.line)
                        .filter(|_| card.source.file == file)?;
                    Some(f.role.as_ref().map_or_else(
                        || {
                            if f.kind == "call" {
                                f.short.to_string()
                            } else {
                                card.raw.trim().to_owned()
                            }
                        },
                        |r| format!("{r}.{}", f.short),
                    ))
                })
                .unwrap_or_else(|| card.raw.to_string())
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
    let mut owners = Vec::<Option<usize>>::with_capacity(rows.len());
    for row in rows {
        let slot = row
            .line
            .and_then(|l| card_lines.get(&l).copied())
            .or_else(|| row.parent.and_then(|p| owners[p]));
        owners.push(slot);
        if let Some(i) = slot
            && !(row.line == Some(cards[i].source.line) && cards[i].title.is_some())
        {
            slots[i].row_count += 1;
        }
        if let (Some(i), Some(f)) = (slot, row.line.and_then(|l| facts.get(&l))) {
            *counts[i].entry(f.kind).or_default() += 1;
            if let Some(role) = &f.role {
                if matches!(f.kind, "expect" | "always" | "never" | "wait until" | "let")
                    && let Some(line) = row.line
                {
                    slots[i].readings.insert(
                        line,
                        hbs_plan::words::Words::new()
                            .word(format!("{role}.{}", f.short))
                            .into(),
                    );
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
    for (i, ((slot, counts), roles)) in slots.iter_mut().zip(counts).zip(roles).enumerate() {
        let mut holds = HashMap::<&str, Vec<_>>::new();
        let mut windows = HashMap::<&str, Vec<(hbs_ui::lane::LaneShape, bool)>>::new();
        // The lanes are this file's cards', by line. A card of another file can share a line id
        // with one of them, but the rail draws this file's cards only (`local_cards`), so no
        // drawn card reads another file's lanes here (BB3-UI F10).
        slot.preview_wait = !lanes.contains_key(&cards[i].source.line)
            && cards[i].parts.iter().any(|part| {
                matches!(
                    part.kind,
                    hbs_plan::ProjectedKind::WaitUntil {
                        timeout: hbs_plan::Length::Known(_),
                        ..
                    }
                )
            });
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
                let preview = slot.preview.is_none();
                slot.preview.get_or_insert(shape);
                if shape.lead {
                    slot.readings.insert(
                        lane.source.line,
                        hbs_plan::words::hatched(crate::model_language(lang)).into(),
                    );
                }
                for (source, length) in lane.holds.iter() {
                    if source.file == file
                        && let Some(role) = facts.get(&source.line).and_then(|f| f.role.as_deref())
                        && let hbs_plan::Length::Known(ns) = length
                    {
                        let shape = card.axis.shape(hbs_ui::lane::LaneStart::At(0), ns.0);
                        let duration =
                            hbs_plan::words::length(*length, crate::model_language(lang));
                        if preview {
                            slot.preview_hold = Some(shape);
                        }
                        holds
                            .entry(role)
                            .or_default()
                            .push((shape, format!("for {duration}").into()));
                    }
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
                    let reading = window_roles
                        .get(&lane.source.line)
                        .is_some_and(|roles| roles.iter().any(|r| r == role));
                    if preview && reading {
                        slot.preview_reading = true;
                    }
                    windows.entry(role).or_default().push((shape, reading));
                }
            }
            // The step's slot (package SLOT-G): its chip, and its nominal span as the preview of
            // a card without a window lane.
            if let Some(lane) = &card.slot {
                let words = match &lane.drawn {
                    crate::LaneDrawn::Known { shape, chip } => {
                        slot.preview.get_or_insert(*shape);
                        chip.clone()
                    }
                    crate::LaneDrawn::Unknown { words } => words.clone(),
                };
                slot.slot_chip = Some(if lane.grid {
                    format!(
                        "{} · {words}",
                        hbs_schema::language::StatusWord::Grid.label_with(lang.labels())
                    )
                    .into()
                } else {
                    words
                });
            }
        }
        for (&kind, count) in &counts {
            let icon = kind_icon(kind);
            if kind == lang.label("Action", "동작") || kind == "start" {
                slot.action_ticks += count;
            }
            let text: SharedString = match (kind, lanes.get(&cards[i].source.line)) {
                ("within", Some(card)) if cards[i].source.file == file && card.axis.span() != 0 => {
                    hbs_plan::words::length(
                        hbs_plan::Length::Known(hbs_schema::Nanos(card.axis.span())),
                        crate::model_language(lang),
                    )
                    .into()
                }
                _ => count.to_string().into(),
            };
            slot.kind_counts.push((icon, count.to_string().into()));
            slot.counters.push((icon, text));
        }
        let order = |(icon, _): &(hbs_ui::icons::Icon, SharedString)| match icon {
            hbs_ui::icons::Icon::Run => 0,
            hbs_ui::icons::Icon::Square => 1,
            hbs_ui::icons::Icon::Test => 2,
            _ => 3,
        };
        slot.counters.sort_by_key(order);
        slot.kind_counts.sort_by_key(order);
        slot.counts = counts
            .iter()
            .map(|(name, n)| format!("{name} {n}"))
            .collect::<Vec<_>>()
            .join(" · ")
            .into();
        slot.roles = roles
            .into_iter()
            .map(|(name, words, action)| RoleRow {
                action,
                track: RoleTrack::new(
                    windows.remove(name.as_str()).unwrap_or_default(),
                    holds.remove(name.as_str()).unwrap_or_default(),
                ),
                device: devices.get(&name).cloned().flatten(),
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
            let physical = text.line(line)?;
            let line_text = text.text(physical.content)?;
            let raw = line_text.trim();
            let (label, spans) = if let Some(role) = &f.role {
                use hbs_ui::editor::{TokenKind, TokenSpan};
                let mut label = String::new();
                let mut spans = Vec::new();
                if f.kind != lang.label("Action", "동작") {
                    label.push_str(f.kind);
                    spans.push(TokenSpan {
                        range: 0..label.len(),
                        kind: TokenKind::Keyword,
                    });
                    label.push(' ');
                }
                let start = label.len();
                label.push_str(role);
                spans.push(TokenSpan {
                    range: start..label.len(),
                    kind: TokenKind::Name,
                });
                label.push('.');
                let start = label.len();
                label.push_str(&f.short);
                spans.push(TokenSpan {
                    range: start..label.len(),
                    kind: TokenKind::Command,
                });
                (label, spans.into())
            } else {
                let start = physical.content.start + line_text.len() - line_text.trim_start().len();
                (raw.to_owned(), source_spans(analysis, start, raw.len()))
            };
            let icon = kind_icon(f.kind);
            let number = physical.number;
            Some((
                line,
                SlotRowSummary {
                    spans,
                    kind: if f.kind == "within" {
                        lang.label("window", "창")
                    } else {
                        f.kind
                    }
                    .into(),
                    label: label.into(),
                    location: hbs_ui::ui_format!(lang, "line {number}", "{number}줄").into(),
                    icon,
                },
            ))
        })
        .collect();
    (slots, short)
}

#[cfg(test)]
mod track_tests {
    use super::RoleTrack;
    use hbs_ui::lane::LaneShape;

    #[test]
    fn overlapping_windows_keep_their_ends_and_holds_keep_the_top_tooltips() {
        let shape = |start, end| LaneShape {
            origin: 0,
            start,
            end,
            lead: false,
        };
        let track = RoleTrack::new(
            vec![
                (shape(1, 5), true),
                (shape(3, 7), true),
                (shape(2, 5), false),
            ],
            vec![
                (shape(0, 7), "long".into()),
                (shape(0, 3), "covered".into()),
                (shape(0, 4), "short".into()),
            ],
        );
        assert_eq!(track.ends, [(5, 0), (7, 1)]);
        assert_eq!(track.observed, [(1, 7)]);
        assert_eq!(track.holds, [(0, 4, "short".into()), (4, 7, "long".into())]);
    }
}
