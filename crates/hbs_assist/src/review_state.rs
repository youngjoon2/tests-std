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
            hbs_schema::language::RawSource::Parser.marked_in(lang, detail),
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
        R::CopyNotUtf8 { size, excerpt } => (
            Caption::new("Invalid UTF-8", "UTF-8 오류"),
            format!(
                "{} · {}",
                hbs_schema::byte_size(lang, *size),
                excerpt
                    .iter()
                    .map(|b| format!("{b:02X}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
        ),
        R::CopyTooLarge { size, limit } => (
            Caption::new("Copy exceeds size limit", "사본 크기가 한도를 넘음"),
            hbs_schema::human_format!(
                lang,
                "{} · limit {}",
                "{} · 한도 {}",
                hbs_schema::byte_size(lang, *size),
                hbs_schema::byte_size(lang, *limit)
            ),
        ),
        R::Workspace(error) => (
            crate::peer::workspace_label(error),
            crate::peer::workspace_raw(error, lang),
        ),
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
/// A new file an AI operation proposes (contract 59, 4.4 (b); `hbs_view_review.md`
/// 「AI 조작: 새 파일의 제안」): the review's row `새 파일 {target}` with its source line
/// `AI 조작 카드 {card} · 가져오기 {source}`. Its base is the empty document; the proposal is the
/// whole file, accepted or rejected whole. It takes the review's analysis of a document (the
/// plan before and after, the energizing and raised lines, unresolved lines), made by the
/// assembly where it makes the review's (`Assist::assess_new_file`). Until then, and when the
/// analysis is unavailable, it shows what a row without analysis shows and cannot be accepted.
/// Once what that analysis read changes, the row is `낡음` until the assembly's next analysis
/// comes (`Assist::new_file_stale`, package AIC-STALE).
#[derive(Clone, Debug)]
pub struct NewFileRow {
    pub origin: Option<crate::ReviewOrigin>,
    /// The operation card that proposed it.
    pub card: u64,
    /// The project path of the new file, as the operation gave it.
    pub target: SharedString,
    /// Where the bytes came from, as the operation gave it (the CSV's path).
    pub source: SharedString,
    /// The file's text.
    pub text: Arc<hbs_text::TextDocument>,
    /// Whether the analysis came (it may have refused the file).
    pub analysed: bool,
    pub notes: Arc<[(Caption, [SharedString; 2])]>,
    /// Whether the person may accept it: analysed, its text and plan read, nothing unresolved.
    pub selectable: bool,
    /// Whether it needs the person's own confirmation (an energizing or raised line, any risk
    /// of the review) and so stays out of "모두 수락".
    pub individual: bool,
    /// Whether the analysis it shows read other inputs than the current ones (`ux.md` 3: the
    /// freshness word `낡음`): its notes are still that analysis's, but it cannot be accepted
    /// and stays out of "모두 수락" until the next analysis comes.
    pub stale: bool,
}
impl NewFileRow {
    /// A new proposal, before the analysis.
    pub(crate) fn proposed(
        card: u64,
        origin: Option<crate::ReviewOrigin>,
        target: SharedString,
        source: SharedString,
        text: Arc<hbs_text::TextDocument>,
    ) -> Self {
        let pending = ReviewRefusal::NoAnalysis(hbs_schema::language::LocalizedText {
            english: String::new(),
            korean: String::new(),
        });
        Self {
            origin,
            card,
            target,
            source,
            text,
            analysed: false,
            notes: vec![refusal(&pending)].into(),
            selectable: false,
            individual: false,
            stale: false,
        }
    }
    /// The row once the analysis `assessment` came: a refusal is its note and the row cannot be
    /// accepted; each risk is a note and the row needs the person's own confirmation. It is
    /// current again.
    pub(crate) fn assessed(
        &mut self,
        assessment: Result<crate::proposal::Assessment, ReviewRefusal>,
    ) {
        self.analysed = true;
        self.stale = false;
        let assessment = assessment.and_then(|a| {
            if a.unresolved.is_empty() {
                Ok(a)
            } else {
                Err(ReviewRefusal::Unresolved(a.unresolved))
            }
        });
        match assessment {
            Ok(a) => {
                self.notes = a
                    .risks
                    .iter()
                    .map(|r| {
                        (
                            risk(r.kind),
                            [
                                r.subject.english.clone().into(),
                                r.subject.korean.clone().into(),
                            ],
                        )
                    })
                    .collect();
                self.individual = !a.risks.is_empty();
                self.selectable = true;
            }
            Err(error) => {
                self.notes = vec![refusal(&error)].into();
                self.individual = false;
                self.selectable = false;
            }
        }
    }
    /// The analysis it shows read other inputs than the current ones: it cannot be accepted
    /// until the next one comes. False when it shows no analysis yet, or is stale already.
    pub(crate) fn went_stale(&mut self) -> bool {
        if !self.analysed || self.stale {
            return false;
        }
        self.stale = true;
        self.selectable = false;
        self.individual = false;
        true
    }
    /// Whether the row shows the analysis `assessment`, as the person saw it (package
    /// AIC-STALE): analysed, current, and the same notes and the same acceptance that this
    /// analysis gives. An accept writes only the analysis the row showed.
    pub fn shows(&self, assessment: &Result<crate::proposal::Assessment, ReviewRefusal>) -> bool {
        if !self.analysed || self.stale {
            return false;
        }
        let mut made = self.clone();
        made.assessed(assessment.clone());
        made.notes == self.notes
            && made.selectable == self.selectable
            && made.individual == self.individual
    }
}

/// Who an entry of the review's list is (`hbs_view_review.md` 「계약 변경 UXR-C4」, the
/// selection): a row by its file and its fragment's place in that file's base, a new file by the
/// card that proposed it. A review that changes for another reason keeps the chosen entry when an
/// entry of the same key is still there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKey {
    Row {
        file: AttachmentId,
        unit: Option<usize>,
        /// The bytes of the base its first change replaces; `None` for a row without a
        /// fragment (a refused file).
        place: Option<(usize, usize)>,
    },
    NewFile {
        card: u64,
    },
}

impl ReviewSnapshot {
    /// The review's rows and then its new files: the count of its list.
    pub fn entries(&self) -> usize {
        self.rows.len() + self.new_files.len()
    }
    /// The key of the entry `index` of the list (its rows, then its new files).
    pub fn entry_key(&self, index: usize) -> Option<EntryKey> {
        match self.rows.get(index) {
            Some(row) => {
                let file = self.files.get(row.file)?;
                let place = file.comparison.as_ref().ok().and_then(|doc| {
                    let first = doc.units.get(row.unit?)?.fragment.changes.first()?;
                    Some((first.before.start, first.before.end))
                });
                Some(EntryKey::Row {
                    file: file.id,
                    unit: row.unit,
                    place,
                })
            }
            None => self
                .new_files
                .get(index.checked_sub(self.rows.len())?)
                .map(|f| EntryKey::NewFile { card: f.card }),
        }
    }
    /// Where [원문 줄로 가기] of the row `index` goes (`hbs_view_review.md` 「원문 줄로 가기」): the
    /// attachment of its file and the 1-based line of that file's base its fragment first
    /// changes; for a fragment that only inserts, the line before the place it inserts at (the
    /// first line when it inserts at the start). `None` for a new file's entry and a row without
    /// a fragment.
    pub fn source_line(&self, index: usize) -> Option<(AttachmentId, u32)> {
        let row = self.rows.get(index)?;
        let file = self.files.get(row.file)?;
        let doc = file.comparison.as_ref().ok()?;
        let first = doc.units.get(row.unit?)?.fragment.changes.first()?;
        let lines = doc.base().base.lines();
        let at = first.before.start;
        // The line that holds the byte `at` (the end of the text is past the last line).
        let holding = lines.partition_point(|l| l.range.end <= at);
        let number = if first.before.start == first.before.end {
            // The line before the insertion: the holding line's number less one.
            holding.max(1)
        } else {
            lines.get(holding).map_or(holding.max(1), |l| l.number)
        };
        Some((file.id, u32::try_from(number).unwrap_or(u32::MAX)))
    }
    /// The fragments and the new files the review proposes: what "모두 거절" discards and the new
    /// conversation's launch says it discards (ADR 0072).
    pub fn counts(&self) -> (usize, usize) {
        (self.rows.len(), self.new_files.len())
    }
    /// Whether "모두 수락" has something to take: a row or a new file that is selectable and
    /// needs no confirmation of its own.
    pub(crate) fn bulk(&self) -> bool {
        self.rows.iter().any(|r| r.selectable && !r.individual)
            || self.new_files.iter().any(|f| f.selectable && !f.individual)
    }
    /// The lines of the new file `index` as a comparison with the empty base: every line is
    /// added. It is of the size of the file; a view makes it off the render.
    pub fn new_file_changes(&self, index: usize) -> Option<RowChanges> {
        let file = self.new_files.get(index)?;
        let mut lines = Vec::new();
        let whole = hbs_text::ByteRange {
            start: 0,
            end: file.text.as_bytes().len(),
        };
        lines_in(&file.text, whole, DiffSide::Added, false, &mut lines);
        let after = match (lines.first(), lines.last()) {
            (Some(first), Some(last)) => Some((first.line, last.line)),
            _ => None,
        };
        Some(RowChanges {
            before: None,
            after,
            lines: lines.into(),
        })
    }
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
        let mut kept = Self {
            origin: self.origin,
            bulk_available: false,
            files: self.files.clone(),
            rows,
            new_files: self.new_files.clone(),
        };
        kept.bulk_available = kept.bulk();
        kept
    }
    /// The counts of [`ReviewSummary`] over the review's rows, or `None` when it proposes
    /// nothing. It reads each row's comparison ([`Self::changes`]), so a view computes it off
    /// the render.
    pub fn summary(&self) -> Option<ReviewSummary> {
        if self.rows.is_empty() && self.new_files.is_empty() {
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
        // A new file adds each of its lines (its base is empty).
        for file in self.new_files.iter() {
            summary.added += file.text.lines().len();
        }
        summary.files = files.len() + self.new_files.len();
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
        self.bulk_available = self.bulk();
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
                                [
                                    r.subject.english.clone().into(),
                                    r.subject.korean.clone().into(),
                                ],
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
            origin: None,
            bulk_available: rows.iter().any(|r| r.selectable && !r.individual),
            files: files.into(),
            rows: rows.into(),
            new_files: Arc::default(),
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
        if !Arc::ptr_eq(&self.review, basis) || row.is_some_and(|i| i >= basis.entries()) {
            return false;
        }
        let mut snapshot = (*self.review).clone();
        // A new file's row: its proposal goes and nothing is written (contract 59, 4.4 (b)).
        // Rejecting all takes the new files too.
        let proposed = row.and_then(|i| i.checked_sub(basis.rows.len()));
        match proposed {
            Some(j) => {
                if j < self.operating.proposals.len() {
                    self.operating.proposals.remove(j);
                }
            }
            None => {
                let rows: Vec<_> = snapshot
                    .rows
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| row.is_some_and(|reject| reject != *i))
                    .map(|(_, r)| r.clone())
                    .collect();
                snapshot.rows = rows.into();
                if row.is_none() {
                    self.operating.proposals.clear();
                }
            }
        }
        self.set_review(snapshot, cx);
        true
    }

    /// Publishes `review` with the model's new files (contract 59, 4.4 (b)): they are the
    /// conversation's, whatever turn's review the assembly gives.
    pub(crate) fn set_review(&mut self, mut review: ReviewSnapshot, cx: &mut Context<Self>) {
        review.new_files = self.operating.proposals.iter().cloned().collect();
        review.bulk_available = review.bulk();
        self.review = Arc::new(review);
        cx.emit(AssistEvent::ReviewChanged);
        cx.notify();
    }

    /// Only a completed, still-current turn may publish its proposed changes.
    pub fn finish_reviewed_turn(
        &mut self,
        turn: &Turn,
        reason: &acp::StopReason,
        mut review: ReviewSnapshot,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.finish_turn(turn, reason, cx) {
            return false;
        }
        review.origin = Some(*turn.0);
        self.set_review(review, cx);
        true
    }
}
