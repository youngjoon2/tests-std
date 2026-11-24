//! UI snapshots retain the result of worker-side comparison, including refusals.
use super::{Assist, AssistEvent, Caption, ReviewSnapshot, Turn, acp};
use crate::proposal::{ReviewKind, ReviewRefusal, ReviewedDocument};
use gpui::{Context, SharedString};
use hbs_agent::AttachmentId;
use hbs_plan::impact::ImpactKind;
use hbs_schema::language::StatusWord;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct ReviewFile {
    pub id: AttachmentId,
    pub name: SharedString,
    pub comparison: Result<ReviewedDocument, ReviewRefusal>,
}
#[derive(Clone, Debug)]
pub struct ReviewRow {
    pub file: usize,
    pub unit: Option<usize>,
    pub name: SharedString,
    pub before: SharedString,
    pub after: SharedString,
    pub notes: Arc<[(Caption, [SharedString; 2])]>,
    pub selectable: bool,
    pub stale: bool,
    pub individual: bool,
}
pub fn refusal_message(reason: &ReviewRefusal) -> crate::HostMessage {
    crate::HostMessage::render(|lang| {
        let (caption, raw) = refusal_in(reason, lang);
        if raw.is_empty() {
            lang.text(caption).to_owned()
        } else {
            format!("{} · {raw}", lang.text(caption))
        }
    })
}
fn refusal(reason: &ReviewRefusal) -> (Caption, [SharedString; 2]) {
    let (caption, en) = refusal_in(reason, crate::Language::English);
    let (_, ko) = refusal_in(reason, crate::Language::Korean);
    (caption, [en.into(), ko.into()])
}
fn refusal_in(reason: &ReviewRefusal, lang: crate::Language) -> (Caption, String) {
    use ReviewRefusal as R;
    let (caption, raw) = match reason {
        R::Comparison(_) => (
            Caption::new(
                "Unavailable (comparison limit exceeded)",
                "쓸 수 없음(비교 한도를 넘음)",
            ),
            String::new(),
        ),
        R::Toml(hbs_files::TomlError::Syntax { detail, .. }) => (
            Caption::new("Invalid TOML", "TOML 문법 오류"),
            detail.clone(),
        ),
        R::Toml(_) => (Caption::new("Invalid UTF-8", "UTF-8 오류"), String::new()),
        R::ProtectedKey(path) => (
            Caption::new("Protected profile key", "보호된 프로필 키"),
            path.join("."),
        ),
        R::RedactedProfile => (
            Caption::new("Protected profile copy", "가린 프로필 사본"),
            String::new(),
        ),
        R::RedactedBench => (
            Caption::new("Protected bench data", "보호된 벤치 정보"),
            String::new(),
        ),
        R::Unresolved(failures) => (
            StatusWord::Unresolved.phrase(),
            failures
                .iter()
                .map(|m| m.text(lang))
                .collect::<Vec<_>>()
                .join("\n"),
        ),
        R::Syntax(failures) => (
            Caption::new("Invalid script syntax", "스크립트 문법 오류"),
            failures
                .iter()
                .map(|m| m.text(lang))
                .collect::<Vec<_>>()
                .join("\n"),
        ),
        R::Explained(caption, raw) => (*caption, raw.clone()),
        R::NoAnalysis(raw) => (
            Caption::new(
                "Unavailable (analysis unavailable)",
                "쓸 수 없음(검사할 수 없음)",
            ),
            raw.text(lang).to_owned(),
        ),
        R::DifferentParent => (
            Caption::new("Different parent in the proposal", "사본과 소속이 다름"),
            String::new(),
        ),
        R::Stale => (StatusWord::Stale.phrase(), String::new()),
        R::IndividualConfirmation => (
            Caption::new("Individual confirmation required", "개별 확인 필요"),
            String::new(),
        ),
        R::NoSelection | R::UnknownFragment => (
            Caption::new("No review fragment selected", "검토 조각을 고르지 않음"),
            String::new(),
        ),
        R::Profile(_) | R::InvalidRange | R::Patch(_) => (
            Caption::new("Ambiguous edit", "편집 대상이 모호함"),
            String::new(),
        ),
    };
    (caption, raw)
}
fn risk(kind: ImpactKind) -> Caption {
    match kind {
        ImpactKind::Energize => Caption::new("More energizing actions", "전원 넣는 동작 증가"),
        ImpactKind::Peak => Caption::new("Higher setpoint", "최고 설정값 증가"),
        ImpactKind::Observer => Caption::new("Weaker observation", "관측 약화"),
        ImpactKind::Held => Caption::new("New held resource", "놓지 않는 자원 추가"),
        ImpactKind::UnguardedOrVendor => Caption::new(
            "Unguarded or vendor action",
            "가드 없는 동작 또는 벤더 동작",
        ),
    }
}
impl ReviewSnapshot {
    pub fn invalidate_revisions(
        &mut self,
        revision: impl Fn(AttachmentId) -> Option<hbs_text::Revision>,
    ) -> bool {
        let stale: Vec<_> = self
            .files
            .iter()
            .map(|file| {
                file.comparison
                    .as_ref()
                    .is_ok_and(|doc| Some(doc.base().base_revision) != revision(file.id))
            })
            .collect();
        if !self.rows.iter().any(|r| stale[r.file] && !r.stale) {
            return false;
        }
        for row in Arc::make_mut(&mut self.rows)
            .iter_mut()
            .filter(|r| stale[r.file] && !r.stale)
        {
            row.stale = true;
            row.selectable = false;
            row.individual = false;
            let mut notes = row.notes.to_vec();
            notes.push(refusal(&ReviewRefusal::Stale));
            row.notes = notes.into();
        }
        self.bulk_available = self.rows.iter().any(|r| r.selectable && !r.individual);
        true
    }

    pub fn prepare(files: Vec<ReviewFile>) -> Self {
        let mut rows = Vec::new();
        for (file, proposal) in files.iter().enumerate() {
            let row = |unit,
                       before: SharedString,
                       after: SharedString,
                       notes: Vec<(Caption, [SharedString; 2])>,
                       selectable,
                       individual| ReviewRow {
                file,
                unit,
                name: proposal.name.clone(),
                before,
                after,
                notes: notes.into(),
                selectable,
                stale: false,
                individual,
            };
            let doc = match &proposal.comparison {
                Ok(document) => document,
                Err(error) => {
                    rows.push(row(
                        None,
                        "".into(),
                        "".into(),
                        vec![refusal(error)],
                        false,
                        false,
                    ));
                    continue;
                }
            };
            for (unit, fragment) in doc.units.iter().enumerate() {
                let proposal = doc.base();
                let excerpts = |side: bool| {
                    let mut text = String::new();
                    for c in fragment.fragment.changes.iter() {
                        let (document, range) = if side {
                            (&proposal.target, c.after)
                        } else {
                            (&proposal.base, c.before)
                        };
                        if let Some(raw) = document.text(range) {
                            let paired = if side {
                                proposal.base.text(c.before)
                            } else {
                                proposal.target.text(c.after)
                            };
                            if paired
                                .is_some_and(|other| other != raw && other.lines().eq(raw.lines()))
                            {
                                for ch in raw.chars() {
                                    match ch {
                                        '\r' => text.push('␍'),
                                        '\n' => text.push_str("␊\n"),
                                        _ => text.push(ch),
                                    }
                                }
                            } else {
                                text.push_str(raw);
                            }
                        }
                    }
                    SharedString::from(text)
                };
                let mut notes = Vec::new();
                let mut individual = false;
                if doc.kind == ReviewKind::Simulation {
                    notes.push((
                        Caption::new(
                            "Changes what simulation proves",
                            "시뮬레이션 실행이 증명하는 것을 바꾼다",
                        ),
                        ["".into(), "".into()],
                    ));
                }
                match &fragment.assessment {
                    Err(error) => notes.push(refusal(error)),
                    Ok(a) => {
                        individual = !a.risks.is_empty();
                        notes.extend(a.risks.iter().map(|r| {
                            (
                                risk(r.kind),
                                std::array::from_fn(|_| r.subject.clone().into()),
                            )
                        }));
                    }
                }
                rows.push(row(
                    Some(unit),
                    excerpts(false),
                    excerpts(true),
                    notes,
                    fragment.assessment.is_ok(),
                    individual,
                ));
            }
        }
        Self {
            bulk_available: rows.iter().any(|r| r.selectable && !r.individual),
            files: files.into(),
            rows: rows.into(),
        }
    }
}
impl Assist {
    /// Rejecting a visible row makes it ineligible for later batch selection.
    /// A late UI action cannot target a newer turn's snapshot.
    pub fn reject_review(
        &mut self,
        basis: &Arc<ReviewSnapshot>,
        row: Option<usize>,
        cx: &mut Context<Self>,
    ) -> bool {
        if !Arc::ptr_eq(&self.review, basis) || row.is_some_and(|i| i >= basis.rows.len()) {
            return false;
        }
        let snapshot = Arc::make_mut(&mut self.review);
        let rows: Vec<_> = snapshot
            .rows
            .iter()
            .enumerate()
            .filter(|(i, _)| row.is_some_and(|reject| reject != *i))
            .map(|(_, r)| r.clone())
            .collect();
        snapshot.bulk_available = rows.iter().any(|r| r.selectable && !r.individual);
        snapshot.rows = rows.into();
        cx.emit(AssistEvent::ReviewChanged);
        cx.notify();
        true
    }

    /// Only a completed, still-current turn may publish its proposed changes.
    pub fn finish_reviewed_turn(
        &mut self,
        turn: &Turn,
        reason: &acp::StopReason,
        review: ReviewSnapshot,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.finish_turn(turn, reason, cx) {
            return false;
        }
        self.review = Arc::new(review);
        cx.emit(AssistEvent::ReviewChanged);
        cx.notify();
        true
    }
}
