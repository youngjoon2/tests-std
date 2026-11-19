use gpui::SharedString;
use hbs_doc::{ChangeKind, ChangePart};
use hbs_project::{conversation::*, proposal_review::*};
use std::{collections::BTreeMap, sync::Arc};

pub const HEADING: &str = "Studio가 턴 뒤 기준 revision과 행 단위로 비교한 변경 제안 · 도구 카드의 diff(에이전트 보고)와 다름";
pub const NUMBERING: &str =
    "검토 단위·구간 번호는 0부터 · 물리 행은 1부터 · 수락·거절은 표시, 반영으로 확정";
pub const UNDO: &str = "문서의 되돌리기 한 번으로 이 반영 전체가 돌아감(원문·슬롯 뷰)";
pub type Key = (TurnId, AttachmentId);
pub type UnitKey = (Key, usize);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Mark {
    #[default]
    Undecided,
    Accepted,
    Rejected,
}
impl Mark {
    fn text(self) -> &'static str {
        match self {
            Self::Undecided => "○ 정하지 않음",
            Self::Accepted => "✓ 수락",
            Self::Rejected => "× 거절",
        }
    }
}
#[derive(Clone, Default)]
pub struct Selection {
    pub marks: Vec<Mark>,
    pub expanded: Vec<bool>,
    pub pending: bool,
    pub result: Option<SharedString>,
    pub submitted: Vec<usize>,
    pub notice: SharedString,
}
#[derive(Clone)]
pub struct Row {
    pub text: SharedString,
    pub unit: Option<UnitKey>,
    pub raw: bool,
    pub marker: bool,
    pub notation: SharedString,
}
impl Row {
    pub fn text(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            unit: None,
            raw: false,
            marker: false,
            notation: "".into(),
        }
    }
}
pub struct UnitData {
    pub heading: SharedString,
    pub info: Vec<Row>,
    pub source: Vec<Row>,
}
pub struct ProposalData {
    pub review: Arc<ProposalReview>,
    pub summary: SharedString,
    pub units: Vec<UnitData>,
}
#[derive(Clone, Default)]
pub struct Cache {
    pub proposals: BTreeMap<Key, Arc<ProposalData>>,
    pub turns: BTreeMap<TurnId, Arc<TurnData>>,
    pub prepared: usize,
}
pub struct TurnData {
    pub heading: SharedString,
    pub documents: Vec<(AttachmentId, Vec<Row>)>,
    pub extras: Vec<Row>,
}
pub struct Input {
    pub snapshot: ConversationSnapshot,
    pub names: BTreeMap<Key, SharedString>,
    pub availability: BTreeMap<Key, SharedString>,
    pub selections: BTreeMap<Key, Selection>,
}
pub struct Display {
    pub rows: Vec<Row>,
    pub units: Vec<(UnitKey, usize)>,
}

pub async fn prepare(
    input: Input,
    mut cache: Cache,
    executor: gpui::BackgroundExecutor,
) -> (Cache, Display) {
    cache
        .turns
        .retain(|id, _| input.snapshot.turns.iter().any(|t| t.id == *id));
    cache.proposals.retain(|key, _| {
        input
            .snapshot
            .turns
            .iter()
            .any(|t| t.id == key.0 && t.proposals.contains_key(&key.1))
    });
    for turn in &input.snapshot.turns {
        cache
            .turns
            .entry(turn.id)
            .or_insert_with(|| Arc::new(turn_data(turn)));
        for (attachment, proposal) in &turn.proposals {
            let key = (turn.id, *attachment);
            if !cache
                .proposals
                .get(&key)
                .is_some_and(|data| Arc::ptr_eq(data.review.proposal(), proposal))
            {
                let review =
                    hbs_project::proposal_review::prepare(&executor, proposal.clone()).await;
                cache.prepared += 1;
                cache.proposals.insert(key, Arc::new(proposal_data(review)));
            }
        }
    }
    let mut display = Display {
        rows: vec![],
        units: vec![],
    };
    let rows = &mut display.rows;
    if input.snapshot.dropped_turns > 0 {
        rows.push(Row::text(format!(
            "앞부분 잘림 · 완료 턴 {}개",
            input.snapshot.dropped_turns
        )));
    }
    // Recent turns first; order inside each proposal is the model's file order.
    for turn in input.snapshot.turns.iter().rev() {
        let data = &cache.turns[&turn.id];
        rows.push(Row::text(data.heading.clone()));
        for (attachment, text) in &data.documents {
            let key = (turn.id, *attachment);
            if let Some(name) = input.names.get(&key) {
                rows.push(Row::text(name.clone()));
            }
            rows.extend(text.iter().cloned());
            let Some(proposal) = cache.proposals.get(&key) else {
                continue;
            };
            rows.push(Row::text(proposal.summary.clone()));
            if let Some(status) = input.availability.get(&key) {
                rows.push(Row::text(status.clone()));
            }
            let state = input.selections.get(&key).cloned().unwrap_or_default();
            if state.pending {
                rows.push(Row::text("반영 요청 결과 기다리는 중 · 다시 보내지 않음"));
            }
            if let Some(result) = state.result {
                rows.push(Row::text(format!(
                    "턴 {} · 첨부 {} · 반영 결과",
                    key.0.0, key.1.0
                )));
                rows.push(Row::text(result));
                rows.push(Row::text(UNDO));
                rows.push(Row::text(format!(
                    "반영 요청한 검토 단위(0부터): {}",
                    state
                        .submitted
                        .iter()
                        .map(usize::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                )));
                rows.push(Row::text(
                    "반영되어 낡은 제안의 나머지 단위는 같은 제안으로 다시 반영할 수 없음",
                ));
            }
            if !state.notice.is_empty() {
                rows.push(Row::text(state.notice));
            }
            for (index, unit) in proposal.units.iter().enumerate() {
                let unit_key = (key, index);
                display.units.push((unit_key, rows.len()));
                let mark = state.marks.get(index).copied().unwrap_or_default();
                let expanded = state.expanded.get(index).copied().unwrap_or(false);
                let mut row = Row::text(format!(
                    "{} · {} · {}",
                    unit.heading,
                    mark.text(),
                    if expanded { "펼침" } else { "접힘" }
                ));
                row.unit = Some(unit_key);
                rows.push(row);
                rows.extend(unit.info.iter().cloned());
                if expanded {
                    rows.extend(unit.source.iter().cloned());
                }
            }
        }
        rows.extend(data.extras.iter().cloned());
    }
    (cache, display)
}

fn turn_data(turn: &CompletedTurn) -> TurnData {
    let mut data = TurnData {
        heading: format!(
            "턴 {}{}",
            turn.id.0,
            if turn.cancellation_confirmed() {
                " · 취소됨 · 제안 자동 수락 없음"
            } else {
                ""
            }
        )
        .into(),
        documents: vec![],
        extras: vec![],
    };
    let report = match &turn.result {
        Ok(report) => report,
        Err(error) => {
            data.extras.push(Row::text(error.description()));
            data.extras.push(Row::text("제안 밖 목록 수집 안 됨"));
            data.extras.push(Row::text(EXTRA_NOTICE));
            data.extras.push(Row::text(EXTRA_ORIGIN));
            return data;
        }
    };
    let text = collection_text(report);
    data.extras.push(Row::text(text.description));
    for doc in text.documents {
        let mut rows = vec![
            Row::text(format!(
                "{} · 기준 revision {}",
                doc.name, doc.base_revision
            )),
            Row::text(doc.result.description),
        ];
        if let Some(bytes) = doc.result.raw_excerpt {
            for chunk in bytes.chunks(24) {
                rows.push(Row::text(
                    chunk
                        .iter()
                        .map(|b| format!("{b:02X}"))
                        .collect::<Vec<_>>()
                        .join(" "),
                ));
            }
        }
        data.documents.push((doc.id, rows));
    }
    data.extras.push(Row::text(EXTRA_NOTICE));
    data.extras.push(Row::text(EXTRA_ORIGIN));
    if let Some(extras) = &text.extras {
        data.extras.push(Row::text(format!(
            "제안 밖 수집 목록: {}개",
            extras.entries.len()
        )));
        if let Some(truncation) = extras.truncation {
            data.extras.push(Row::text(truncation));
        }
        data.extras
            .extend(extras.errors.iter().cloned().map(Row::text));
        data.extras.extend(
            extras
                .entries
                .iter()
                .map(|entry| Row::text(entry.description.clone())),
        );
    } else {
        data.extras.push(Row::text("제안 밖 목록 수집 안 됨"));
    }
    for group in text.extra_groups {
        data.extras.push(Row::text(format!(
            "제안 밖 경로별 관찰: {} · 위 수집 목록과 중복 집계하지 않음",
            group.path.display()
        )));
        for entry in group.entries {
            if !text
                .extras
                .as_ref()
                .is_some_and(|e| e.entries.contains(&entry))
            {
                data.extras.push(Row::text(entry.description));
            }
        }
        data.extras.extend(group.errors.into_iter().map(Row::text));
        if let Some(failure) = group.preparation_failure {
            data.extras.push(Row::text(failure));
        }
    }
    data
}

fn proposal_data(review: ProposalReview) -> ProposalData {
    let proposal = review.proposal();
    let diff = proposal.diff();
    let mut units = vec![];
    for (index, unit) in review.units().iter().enumerate() {
        let mut data = UnitData {
            heading: format!("검토 단위 {index}").into(),
            info: vec![Row::text(unit.row_description.clone())],
            source: vec![],
        };
        if let Some(notice) = unit.slot_notice() {
            data.info.push(Row::text(notice));
        }
        data.info
            .extend(unit.slots.iter().map(|s| Row::text(s.description.clone())));
        if unit.slots.len() > 1 {
            data.info.push(Row::text(
                "여러 슬롯에 걸친 구간이 연결되어 함께 수락·거절함",
            ));
        }
        if let Some(reason) = unit.blocked_reason() {
            data.info.push(Row::text(reason));
        }
        for &marker in &unit.unknown_markers {
            if let Some(text) = review.marker(marker) {
                data.info.push(Row::text(format!(
                    "⚠ 대상 물리 행 {} · 구간 {} · {}",
                    text.target_line, text.change_index, text.description
                )));
                if let Some(reason) = text.reason {
                    fragments(reason, false, &[], 0, &mut data.info);
                }
            }
        }
        for &change in &unit.changes {
            let item = &diff.changes()[change];
            let kind = match item.kind {
                ChangeKind::Insert => "+ 추가",
                ChangeKind::Delete => "− 삭제",
                ChangeKind::Modify => "~ 변경",
            };
            let part = match item.part {
                ChangePart::Bom => "BOM",
                ChangePart::Lines => "물리 행",
            };
            data.source
                .push(Row::text(format!("구간 {change} · {kind} · {part}")));
            for (target, range, text) in [
                (false, &item.base, diff.base_text(change)),
                (true, &item.target, diff.target_text(change)),
            ] {
                let side = if target { "대상" } else { "기준" };
                data.source.push(Row::text(format!(
                    "{side} 원문 · 물리 행 {}..{} (끝 제외)",
                    range.physical_lines.start, range.physical_lines.end
                )));
                let markers: Vec<_> = if target {
                    unit.unknown_markers
                        .iter()
                        .filter_map(|&i| proposal.unknown_markers().get(i))
                        .filter(|m| m.change_index == change)
                        .map(|m| m.span.start..m.span.end)
                        .collect()
                } else {
                    vec![]
                };
                if let Some(text) = text {
                    if text.is_empty() {
                        data.source.push(Row::text("원문 0바이트"));
                    }
                    fragments(text, true, &markers, range.span.start, &mut data.source);
                }
            }
        }
        units.push(data);
    }
    ProposalData {
        summary: review.summary().description.clone().into(),
        review: Arc::new(review),
        units,
    }
}

// Exact byte slices, bounded display fragments. An annotation beside (never
// inside) the source spells out invisible bytes and unknown-marker boundaries.
fn fragments(
    text: &str,
    raw: bool,
    markers: &[std::ops::Range<usize>],
    offset: usize,
    rows: &mut Vec<Row>,
) {
    let mut cuts = vec![0, text.len()];
    for range in markers {
        cuts.push(range.start.saturating_sub(offset).min(text.len()));
        cuts.push(range.end.saturating_sub(offset).min(text.len()));
    }
    let mut count = 0;
    for (at, ch) in text.char_indices() {
        count += 1;
        if ch == '\n' || count == 80 {
            cuts.push(at + ch.len_utf8());
            count = 0;
        }
    }
    cuts.sort_unstable();
    cuts.dedup();
    for pair in cuts.windows(2) {
        let Some(slice) = text.get(pair[0]..pair[1]) else {
            continue;
        };
        let marker = markers
            .iter()
            .any(|r| r.start < offset + pair[1] && r.end > offset + pair[0]);
        let mut row = Row::text(slice.to_owned());
        row.raw = raw;
        row.marker = marker;
        if raw {
            row.notation = format!(
                "{} · 바이트 {}..{} · {}",
                if marker {
                    "⚠ 미확정 표시 원문"
                } else {
                    "원문"
                },
                offset + pair[0],
                offset + pair[1],
                slice
                    .chars()
                    .map(|ch| match ch {
                        '\r' => "[CR]".into(),
                        '\n' => "[LF]".into(),
                        '\u{feff}' => "[BOM]".into(),
                        '\t' => "[TAB]".into(),
                        ' ' => "·".into(),
                        _ => ch.to_string(),
                    })
                    .collect::<String>()
            )
            .into();
        }
        rows.push(row);
    }
}
