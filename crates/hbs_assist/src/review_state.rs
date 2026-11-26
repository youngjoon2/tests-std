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
/// Which side of a fragment's comparison a line is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffSide {
    /// A line of the document the fragment replaces.
    Removed,
    /// A line the proposal puts in its place.
    Added,
}
/// One changed line of a fragment (FR-UXB-17): its side, its 1-based line in that side's
/// document and its text. When a change is in line endings only, the text ends with the
/// ending's mark (`␍␊`, `␊`), as the row's excerpts do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLine {
    pub side: DiffSide,
    pub line: u32,
    pub text: SharedString,
}
/// The line by line comparison of one review row (FR-UXB-17, FR-ALL-24): the lines it replaces
/// and those it proposes, change by change, and the first and last line of each side, which
/// tell two fragments of one file apart in the list. A side with no line is `None`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowChanges {
    pub before: Option<(u32, u32)>,
    pub after: Option<(u32, u32)>,
    pub lines: Arc<[DiffLine]>,
}
/// The lines of `document` whose content starts in `range`, with their 1-based numbers and
/// text; the ending's mark is added when `endings` says the change is in line endings only.
fn lines_in(
    document: &hbs_text::TextDocument,
    range: hbs_text::ByteRange,
    side: DiffSide,
    endings: bool,
    out: &mut Vec<DiffLine>,
) {
    let lines = document.lines();
    let first = lines.partition_point(|l| l.content.start < range.start);
    for line in lines.iter().skip(first) {
        if line.content.start >= range.end {
            break;
        }
        let mut text = document.text(line.content).unwrap_or_default().to_owned();
        if endings {
            text.push_str(match line.ending {
                hbs_text::LineEnding::CrLf => "␍␊",
                hbs_text::LineEnding::Lf => "␊",
                hbs_text::LineEnding::None => "",
            });
        }
        out.push(DiffLine {
            side,
            line: u32::try_from(line.number).unwrap_or(u32::MAX),
            text: text.into(),
        });
    }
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
    let [(caption, en), (_, ko)] =
        [crate::Language::English, crate::Language::Korean].map(|l| refusal_in(reason, l));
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
/// What the review proposes, counted for the change summary bar above the input (ux 8.1,
/// FR-UXB-17): the files that have a proposed change, the lines the compared fragments
/// remove and add, and the files whose change could not be compared, whose lines are not
/// counted (a count of 0 would claim they change nothing).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReviewSummary {
    pub files: usize,
    pub removed: usize,
    pub added: usize,
    pub uncounted: usize,
}
/// What a review still proposes for one attachment (package FX-AI2): the review's file of it,
/// the units of its rows (not those accepted, which are in the document, nor those rejected,
/// whose rows are gone) and whether any of those rows is `낡음`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remaining {
    pub file: usize,
    pub units: Vec<usize>,
    pub stale: bool,
}
impl ReviewSnapshot {
    /// What the review still proposes for the attachment `id`: `None` when no row of a compared
    /// file of it proposes a change (the turn left it as it was, every change was accepted or
    /// rejected, or its copy could not be compared). The next request of the conversation works
    /// on the copy that holds those changes ([`Self::copy_of`]).
    pub fn remaining(&self, id: AttachmentId) -> Option<Remaining> {
        let file = self
            .files
            .iter()
            .position(|f| f.id == id && f.comparison.is_ok())?;
        let mut units = Vec::new();
        let mut stale = false;
        for row in self.rows.iter().filter(|r| r.file == file) {
            if let Some(unit) = row.unit {
                units.push(unit);
                stale |= row.stale;
            }
        }
        (!units.is_empty()).then_some(Remaining { file, units, stale })
    }
    /// The copy that holds what `remaining` proposes, in the review's terms: its base (the
    /// document, or the redacted copy of it) with the changes of those units, so a rejected
    /// change is not in it. It is of the size of the document; a caller runs it off the
    /// foreground.
    pub fn copy_of(
        &self,
        remaining: &Remaining,
    ) -> Result<Arc<hbs_text::TextDocument>, ReviewRefusal> {
        self.files
            .get(remaining.file)
            .ok_or(ReviewRefusal::UnknownFragment)?
            .comparison
            .as_ref()
            .map_err(Clone::clone)?
            .target_for(&remaining.units)
    }
    /// The review with only the rows of the files of the attachments `ids`: what a request
    /// that failed before its review leaves of the review it began over, for the copies it
    /// carried (package FX-AI2).
    pub fn keeping(&self, ids: &[AttachmentId]) -> Self {
        let rows: Arc<[ReviewRow]> = self
            .rows
            .iter()
            .filter(|r| self.files.get(r.file).is_some_and(|f| ids.contains(&f.id)))
            .cloned()
            .collect();
        Self {
            bulk_available: rows.iter().any(|r| r.selectable && !r.individual),
            files: self.files.clone(),
            rows,
        }
    }
    /// The counts of [`ReviewSummary`] over the review's rows, or `None` when it proposes
    /// nothing. It reads each row's comparison ([`Self::changes`]), so a view computes it off
    /// the render.
    pub fn summary(&self) -> Option<ReviewSummary> {
        if self.rows.is_empty() {
            return None;
        }
        let mut files = std::collections::BTreeSet::new();
        let mut uncounted = std::collections::BTreeSet::new();
        let mut summary = ReviewSummary::default();
        for (index, row) in self.rows.iter().enumerate() {
            files.insert(row.file);
            match self.changes(index) {
                Some(changes) => {
                    for line in changes.lines.iter() {
                        match line.side {
                            DiffSide::Removed => summary.removed += 1,
                            DiffSide::Added => summary.added += 1,
                        }
                    }
                }
                None => {
                    uncounted.insert(row.file);
                }
            }
        }
        summary.files = files.len();
        summary.uncounted = uncounted.len();
        Some(summary)
    }
    /// The line by line comparison of `row` (FR-UXB-17): `None` for a row without a fragment
    /// (a refused file) or whose file has no comparison. It reads the row's fragment in the
    /// documents the review holds; a view computes it off the render.
    pub fn changes(&self, row: usize) -> Option<RowChanges> {
        let row = self.rows.get(row)?;
        let doc = self.files.get(row.file)?.comparison.as_ref().ok()?;
        let fragment = &doc.units.get(row.unit?)?.fragment;
        let proposal = doc.base();
        let mut lines = Vec::new();
        for c in fragment.changes.iter() {
            let (before, after) = (proposal.base.text(c.before), proposal.target.text(c.after));
            let endings = before
                .zip(after)
                .is_some_and(|(b, a)| b != a && b.lines().eq(a.lines()));
            lines_in(
                &proposal.base,
                c.before,
                DiffSide::Removed,
                endings,
                &mut lines,
            );
            lines_in(
                &proposal.target,
                c.after,
                DiffSide::Added,
                endings,
                &mut lines,
            );
        }
        let span = |side| {
            let mut numbers = lines.iter().filter(|l| l.side == side).map(|l| l.line);
            let first = numbers.next()?;
            Some((first, numbers.next_back().unwrap_or(first)))
        };
        Some(RowChanges {
            before: span(DiffSide::Removed),
            after: span(DiffSide::Added),
            lines: lines.into(),
        })
    }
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
