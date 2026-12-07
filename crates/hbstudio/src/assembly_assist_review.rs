use super::*;
use hbs_assist::{
    NewFileRow, Proposal, ReviewFile, ReviewSnapshot,
    peer::CopyReport,
    proposal::{Assessment, ReviewRefusal, ReviewedDocument, SelectedEdit, Selection},
};
use hbs_plan::impact::ImpactKind;
use hbs_runs::reviewed_input::{ReviewedLine, ReviewedRunInput, RunImpact};
use hbs_text::{TextBuffer, TextDocument};
use hbs_view_review::ReviewAction;

type Roots = Vec<(Arc<Path>, Arc<TextDocument>)>;
struct Check {
    context: ReviewContext,
    roots: Roots,
}
impl Check {
    fn new(context: ReviewContext) -> Result<Self, ReviewRefusal> {
        let roots = context
            .roots()
            .map_err(|e| ReviewRefusal::Explained(e.label, e.raw))?;
        Ok(Self { context, roots })
    }
    fn assess(
        &self,
        attachment: &Attached,
        text: &TextDocument,
    ) -> Result<Assessment, ReviewRefusal> {
        self.assess_sites(attachment, text, None)
    }
    fn assess_sites(
        &self,
        attachment: &Attached,
        text: &TextDocument,
        sites: Option<&mut Sites>,
    ) -> Result<Assessment, ReviewRefusal> {
        self.assess_at(
            &attachment.base.path,
            &attachment.base.text,
            attachment.target.kind,
            text,
            sites,
        )
    }
    /// The review's analysis of `text` in the place of `base` at `path`: the data checks, then
    /// for a test or a DUT profile the plan of every test root before and after, its risks and
    /// unresolved sites, and the raised lines into `sites`.
    fn assess_at(
        &self,
        path: &Arc<Path>,
        base: &TextDocument,
        kind: ReviewKind,
        text: &TextDocument,
        mut sites: Option<&mut Sites>,
    ) -> Result<Assessment, ReviewRefusal> {
        let mut assessment = Assessment {
            unresolved: self
                .context
                .check_review_data(path, base, text)
                .map_err(|e| ReviewRefusal::Explained(e.label, e.raw))?,
            risks: vec![],
        };
        if !matches!(kind, ReviewKind::Script | ReviewKind::DutProfile) {
            return Ok(assessment);
        }
        let digest = sites.as_ref().map(|_| hbs_assist::proposal::digest(text));
        for (root, source) in &self.roots {
            let (delta, files) = self
                .context
                .compare_inputs(root, source, path, base, text)
                .map_err(|reason| {
                    ReviewRefusal::NoAnalysis(hbs_schema::language::LocalizedText::render(|lang| {
                        hbs_workspace::layer_reason_text_in(&reason, lang)
                    }))
                })?;
            if let (Some(found), Some(digest)) = (sites.as_deref_mut(), digest.as_ref()) {
                // The plan places each rise on the action that gets it: in the accepted
                // document for a test or group change, in the test for a DUT profile change
                // (FR-ALL-04). Every such line is listed in the file it is in.
                let root_digest = hbs_assist::proposal::digest(source);
                for finding in &delta.findings {
                    let kind = match finding.kind {
                        ImpactKind::Energize => RunImpact::Energize,
                        ImpactKind::Peak => RunImpact::IncreasedSetpoint,
                        _ => continue,
                    };
                    let Some(site) = &finding.after else {
                        continue;
                    };
                    let file = files.get(site.file as usize);
                    let named = if file == Some(digest) {
                        Some((path.clone(), digest, text))
                    } else if site.file == 0 && file == Some(&root_digest) {
                        Some((root.clone(), &root_digest, source.as_ref()))
                    } else {
                        None
                    };
                    match (named, site.line.and_then(std::num::NonZeroU32::new)) {
                        (Some((at, bytes, doc)), Some(line)) => {
                            let content = doc
                                .lines()
                                .get((line.get() - 1) as usize)
                                .and_then(|l| doc.text(l.content))
                                .ok_or(ReviewRefusal::InvalidRange)?;
                            found.lines.push(ReviewedLine {
                                file: hbs_runs::RunInputFile {
                                    path: at,
                                    digest: bytes.clone(),
                                },
                                line,
                                text: content.into(),
                                impact: kind,
                            });
                        }
                        // A rise in a file the review cannot name (an imported group the
                        // change did not touch): the accepted lines stand for it.
                        _ => found.unnamed.push(kind),
                    }
                }
            }
            let found = Assessment::from_plan(delta);
            assessment.risks.extend(found.risks);
            assessment.unresolved.extend(found.unresolved);
        }
        if kind == ReviewKind::Script && !self.roots.iter().any(|(p, _)| p == path) {
            return Err(ReviewRefusal::Explained(
                Caption::new("No current test input", "현재 테스트 입력 없음"),
                path.display().to_string(),
            ));
        }
        Ok(assessment)
    }
    fn document(
        &self,
        attached: &Attached,
        proposal: Proposal,
    ) -> Result<ReviewedDocument, ReviewRefusal> {
        let analyze = |text: &TextDocument| self.assess(attached, text);
        if let Some(projection) = &attached.projection {
            ReviewedDocument::prepare_projected(proposal, projection.clone(), analyze)
        } else {
            ReviewedDocument::prepare(proposal, attached.target.kind, analyze)
        }
    }
}
/// A new file an AI operation proposes (contract 59, 4.4 (b)) where the review places it: the
/// file `target` of the open project at `path`, its text against an empty base.
struct NewFile {
    selected: Arc<hbs_workspace::HeldPath>,
    card: u64,
    target: SharedString,
    path: Arc<Path>,
    text: Arc<TextDocument>,
}
/// What the analysis of a new file reads (contract 59, 4.4 (b); package AIC-STALE): the inputs
/// of the review context it is made over ([`assess_new`]), as the assembly can tell them apart
/// without reading a file. While these are the same, the analysis is what it was; once one of
/// them changes, the row is `낡음` and the file is analysed again. The bench file and the target
/// are not here: the analysis does not read them (`ReviewContext::compare_inputs` binds the
/// plan with the DUT profile only), nor the open documents of other kinds.
#[derive(Clone, Debug)]
pub(super) struct NewFileInputs {
    /// The context's DUT profile (`ContextSnapshot::dut`), which the plan is bound with.
    dut: Option<Arc<Path>>,
    /// The registry the plan binds against (`Registries::state`), the same one or not.
    registry: Option<Arc<hbs_workspace::RegistryState>>,
    /// The open folder and its scan: where the target is, and the project's test files the
    /// plan takes as its roots.
    folder: Folder,
    /// The workspace input generation (`Project::inputs`): it rises on every save, at the end of
    /// every scan and when the folder changes. The saved bytes the plan reads (the profile's
    /// chain, procedure and imported files, the tests no tab has open, whether a file is at the
    /// target) are those of one generation, as the analysis service holds what it read for one
    /// (`hbs_workspace`'s `Beside`); which files they are is known only by reading them.
    generation: u64,
    /// The open documents whose text the plan reads in place of their files: every test (a root
    /// of the plan) and every DUT profile with unsaved edits; their path and revision.
    documents: Vec<(DocumentId, Arc<Path>, hbs_text::Revision)>,
}
impl PartialEq for NewFileInputs {
    fn eq(&self, other: &Self) -> bool {
        let registry = match (&self.registry, &other.registry) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        registry
            && self.dut == other.dut
            && self.folder == other.folder
            && self.generation == other.generation
            && self.documents == other.documents
    }
}
/// The open folder as the analysis of a new file reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Folder {
    /// No folder: the analysis has no place for the file.
    None,
    /// A scan of the folder runs, or the folder could not be listed: the analysis cannot take
    /// the project's tests.
    Unlisted(Arc<Path>),
    /// The scan `scan` of the folder `root` ended, whole or not.
    Listed {
        root: Arc<Path>,
        scan: u64,
        complete: bool,
    },
}
/// Whether an analysis of a new file runs (package AIC-STALE): one at a time for a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Analysing {
    No,
    /// One starts once the events of this update are handled.
    Soon,
    /// The analysis of this number runs.
    Running(u64),
}
/// A new file's analysis as the assembly holds it (package AIC-STALE).
pub(super) struct NewFileAnalysis {
    card: u64,
    /// What the analysis that runs reads, or else what the one the row shows read.
    inputs: NewFileInputs,
    analysing: Analysing,
}
/// Why accepting a new file wrote nothing: what the person is told and, when the accept's own
/// analysis was not the one the row showed, that analysis, which the row shows from then on
/// (package AIC-STALE).
struct Refused {
    message: HostMessage,
    analysis: Option<Result<Assessment, ReviewRefusal>>,
}
impl Refused {
    fn told(message: HostMessage) -> Self {
        Self {
            message,
            analysis: None,
        }
    }
}
/// The empty document a new file is compared with.
fn empty_base() -> TextDocument {
    match TextDocument::parse(b"") {
        Ok(document) => document,
        Err(failure) => unreachable!("no bytes are not UTF-8: {failure:?}"),
    }
}
/// `파일이 이미 있음 {경로}` with the target as given (contract 59, 4.4 (b)): why an accept
/// writes nothing.
fn exists_message(target: &SharedString) -> HostMessage {
    let target = target.clone();
    HostMessage::render(|lang| {
        hbs_schema::human_format!(
            lang,
            "File already exists {}",
            "파일이 이미 있음 {}",
            target
        )
    })
}
/// `파일이 이미 있음` with the target as given (contract 59, 4.4 (b)): the note of a proposal
/// whose file is there.
fn exists_refusal(target: &str) -> ReviewRefusal {
    ReviewRefusal::Explained(
        Caption::new("File already exists", "파일이 이미 있음"),
        target.to_owned(),
    )
}
/// Whether nothing is at the target `target` of a new file (contract 59, 4.4 (b)), as `found`,
/// the system's answer for its path, says: a file there is `파일이 이미 있음`. A step that failed
/// otherwise than "not found" cannot tell, and the analysis is unavailable with the words of the
/// operations' path check, `경로를 확인하지 못함 {target}: {까닭}`: the cause is the system's text,
/// or `시스템의 글 없음` for an error no system gave (judgment J85), never a Rust error kind's.
fn nothing_at<T>(target: &str, found: std::io::Result<T>) -> Result<(), ReviewRefusal> {
    match found {
        Ok(_) => Err(exists_refusal(target)),
        Err(found) if found.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(found) => {
            let words = crate::assembly::operate::not_checked(target, &found);
            Err(ReviewRefusal::NoAnalysis(
                hbs_schema::language::LocalizedText {
                    english: words.en,
                    korean: words.ko,
                },
            ))
        }
    }
}
/// The review's analysis of a new file (contract 59, 4.4 (b)) by the function a review takes:
/// nothing may be at its path ([`nothing_at`]); the file is one more test root of the plan,
/// compared with an empty base, so every energizing or raised line is a new one. With `sites`
/// the raised lines are collected for the next run's confirmation.
fn assess_new(
    context: ReviewContext,
    file: &NewFile,
    sites: Option<&mut Sites>,
) -> Result<Assessment, ReviewRefusal> {
    nothing_at(
        &file.target,
        std::fs::symlink_metadata(file.selected.path()),
    )?;
    let mut check = Check::new(context)?;
    let empty = Arc::new(empty_base());
    check.roots.push((file.path.clone(), empty.clone()));
    hbs_assist::proposal::assess_new_file(&file.text, |text| {
        check.assess_at(&file.path, &empty, ReviewKind::Script, text, sites)
    })
}
/// Whether a write failed because the target is there already: found at the compare, or made
/// between the compare and the publish (`scenario_file::publish`, the base `Absent`).
fn already_there(failure: &hbs_workspace::scenario_file::FileError) -> bool {
    matches!(
        failure,
        hbs_workspace::scenario_file::FileError::Write(
            hbs_workspace::SaveError::ChangedOnDisk { .. }
                | hbs_workspace::SaveError::Io {
                    step: hbs_workspace::SaveStep::Replace,
                    failure: hbs_workspace::IoFailure {
                        kind: std::io::ErrorKind::AlreadyExists,
                        ..
                    },
                    leftover: None,
                }
        )
    )
}
/// Accepting a new file (contract 59, 4.4 (b)): the review's analysis again, with its raised
/// lines. The person accepts the analysis the row showed (`shown`, package AIC-STALE): when this
/// one is another (a file made at the target meanwhile, a risk the row did not show, a refusal),
/// nothing is written and the row shows this one. A risk needs the person's own confirmation;
/// then the file is written new, never over a file (one made meanwhile refuses the accept and
/// keeps its bytes). The lines for the next run's confirmation come back.
fn write_new(
    context: ReviewContext,
    file: &NewFile,
    shown: &NewFileRow,
    confirmed: bool,
) -> Result<Option<ReviewedRunInput>, Refused> {
    let mut sites = Sites::default();
    let refused = |reason: ReviewRefusal| Refused::told(hbs_assist::refusal_message(&reason));
    let assessment = assess_new(context, file, Some(&mut sites));
    if !shown.shows(&assessment) {
        let message = match &assessment {
            // A file made since the proposal: nothing is written over it.
            Err(found) if *found == exists_refusal(&file.target) => exists_message(&file.target),
            Err(found) => hbs_assist::refusal_message(found),
            Ok(_) => Assembly::review_changed_message(),
        };
        return Err(Refused {
            message,
            analysis: Some(assessment),
        });
    }
    let assessment = assessment.map_err(refused)?;
    if !assessment.risks.is_empty() && !confirmed {
        return Err(refused(ReviewRefusal::IndividualConfirmation));
    }
    let change =
        reviewed_lines(&empty_base(), &file.text, sites, file.path.clone()).map_err(refused)?;
    match hbs_workspace::scenario_file::publish(
        file.selected.path(),
        hbs_workspace::scenario_file::Format::Hbt,
        file.text.as_bytes(),
    ) {
        Ok(()) => Ok(change),
        // Made between the analysis and the write: what an analysis now finds.
        Err(failure) if already_there(&failure) => Err(Refused {
            message: exists_message(&file.target),
            analysis: Some(Err(exists_refusal(&file.target))),
        }),
        Err(failure) => Err(Refused::told(HostMessage::render(|lang| {
            failure.message(lang)
        }))),
    }
}
/// The analysis could not be made: the row shows it as a review shows a row without analysis.
fn no_analysis(message: HostMessage) -> ReviewRefusal {
    ReviewRefusal::NoAnalysis(hbs_schema::language::LocalizedText::render(|lang| {
        message.text(lang).to_owned()
    }))
}

fn prepare(
    selected: &[Attached],
    report: CopyReport,
    context: ReviewContext,
) -> Result<
    (
        hbs_assist::acp::StopReason,
        ReviewSnapshot,
        Vec<HostMessage>,
    ),
    HostMessage,
> {
    use hbs_assist::peer;
    let prep = report.preparation.map_err(|e| peer::workspace_error(&e))?;
    let errors = prep
        .documents
        .iter()
        .filter_map(|d| d.result.as_ref().err())
        .chain(prep.retired.iter().filter_map(|r| r.result.as_ref().err()))
        .map(peer::resync_error)
        .collect::<Vec<_>>();
    if let Some(message) = HostMessage::joined(&errors) {
        return Err(message);
    }
    let result = report
        .prompt
        .ok_or_else(|| {
            HostMessage::new(Caption::new(
                "Copy preparation prevented this prompt",
                "사본 준비가 끝나지 않아 요청을 보낼 수 없음",
            ))
        })?
        .map_err(|e| peer::acp_message(&e))?;
    let mut notes: Vec<_> = report
        .extras
        .iter()
        .flat_map(peer::extra_messages)
        .collect();
    let collection = report
        .collection
        .ok_or_else(|| HostMessage::new(Caption::new("No collected copies", "회수한 사본 없음")))?
        .map_err(|e| peer::workspace_error(&e))?;
    if collection.extras.truncated {
        notes.push(HostMessage::new(Caption::new(
            "Additional file list is incomplete",
            "추가 파일 목록이 불완전함",
        )));
    }
    let check = Check::new(context);
    let mut files = Vec::new();
    for item in collection.documents {
        let a = selected
            .iter()
            .find(|a| a.target.id == item.id)
            .ok_or_else(|| {
                HostMessage::detail(
                    Caption::new("Unknown attachment", "알 수 없는 첨부"),
                    &item.id.0.to_string(),
                )
            })?;
        let proposal = match peer::collected_proposal(item.result) {
            Ok(Some(p)) => Ok(p),
            // The agent left a carried copy as it was sent: what it carries is still proposed
            // (FX-AI2).
            Ok(None) if a.carried.is_some() => Ok(Proposal {
                id: item.id,
                base_revision: item.base_revision,
                base: a.sent.clone(),
                target: a.sent.clone(),
            }),
            Ok(None) => continue,
            Err(reason) => Err(reason),
        };
        let comparison = proposal.and_then(|p| {
            check.as_ref().map_err(Clone::clone).and_then(|check| {
                // The review is of the document and the copy, whatever turns changed the copy
                // (FX-AI2). A step range's copy goes back in the step's place: the review is of
                // the whole document (FR-GAP-18).
                let p = match &a.step {
                    Some(step) => step.whole(p)?,
                    None => Proposal {
                        base: a
                            .projection
                            .as_ref()
                            .map_or_else(|| a.base.text.clone(), |r| r.copy().clone()),
                        ..p
                    },
                };
                check.document(a, p)
            })
        });
        files.push(ReviewFile {
            id: item.id,
            name: item.name.into(),
            comparison,
        });
    }
    Ok((result.stop_reason, ReviewSnapshot::prepare(files), notes))
}
struct Combined {
    attached: Attached,
    patches: Vec<hbs_text::Patch>,
    result: Arc<TextDocument>,
    change: Option<ReviewedRunInput>,
}
struct Edits {
    applied: Vec<Applied>,
    documents: Vec<Combined>,
}
struct Applied {
    attached: Attached,
    edit: SelectedEdit,
    remaining: Arc<TextDocument>,
}

/// The plan lines a change raised, as the review of the accepted document found them.
#[derive(Default)]
struct Sites {
    lines: Vec<ReviewedLine>,
    /// Rises in a file the review could not name.
    unnamed: Vec<RunImpact>,
}
/// The lines the next run that uses `after` confirms (AST-9): every plan line whose energize
/// count or setpoint the accepted change raised, once, in the file it is in. A rise in a file
/// the review could not name is stood for by the accepted document's changed lines, so the
/// review is never empty when the plan rose. A line only deleted is not listed.
fn reviewed_lines(
    before: &TextDocument,
    after: &TextDocument,
    sites: Sites,
    path: Arc<Path>,
) -> Result<Option<ReviewedRunInput>, ReviewRefusal> {
    let file = hbs_runs::RunInputFile {
        path,
        digest: hbs_assist::proposal::digest(after),
    };
    let mut lines = sites.lines;
    let mut unnamed = sites.unnamed;
    unnamed.sort_by_key(|k| matches!(k, RunImpact::IncreasedSetpoint));
    unnamed.dedup();
    if !unnamed.is_empty() {
        let changes = hbs_text::changed_lines(before, after).map_err(ReviewRefusal::Comparison)?;
        for (index, physical) in after.lines().iter().enumerate() {
            if !changes.iter().any(|c| {
                c.after.start < c.after.end
                    && c.after.start < physical.range.end
                    && physical.range.start < c.after.end
            }) {
                continue;
            }
            let line = u32::try_from(index + 1)
                .ok()
                .and_then(std::num::NonZeroU32::new)
                .ok_or(ReviewRefusal::InvalidRange)?;
            let text: Arc<str> = after
                .text(physical.content)
                .ok_or(ReviewRefusal::InvalidRange)?
                .into();
            for kind in &unnamed {
                lines.push(ReviewedLine {
                    file: file.clone(),
                    line,
                    text: text.clone(),
                    impact: *kind,
                });
            }
        }
    }
    lines.sort_by(|a, b| {
        let key = |l: &ReviewedLine| {
            (
                l.file.path.clone(),
                l.line,
                matches!(l.impact, RunImpact::IncreasedSetpoint),
            )
        };
        key(a).cmp(&key(b))
    });
    lines.dedup();
    if lines.is_empty() {
        return Ok(None);
    }
    Ok(Some(ReviewedRunInput {
        file,
        lines: lines.into(),
    }))
}
fn selection(
    basis: &ReviewSnapshot,
    action: &ReviewAction,
    attached: &[Attached],
    check: &Check,
    revisions: &[(DocumentId, hbs_text::Revision)],
) -> Result<Edits, ReviewRefusal> {
    let mut chosen = Vec::new();
    for (i, file) in basis.files.iter().enumerate() {
        let visible: Vec<_> = basis
            .rows
            .iter()
            .filter(|r| r.file == i)
            .filter_map(|r| r.unit)
            .collect();
        let indices: Vec<_> = basis
            .rows
            .iter()
            .filter(|r| r.file == i && r.selectable && !r.individual)
            .filter_map(|r| r.unit)
            .collect();
        let choice = match action {
            ReviewAction::Accept { row, confirmed, .. } => {
                let r = basis.rows.get(*row).ok_or(ReviewRefusal::UnknownFragment)?;
                if r.file != i {
                    continue;
                }
                if r.stale {
                    return Err(ReviewRefusal::Stale);
                }
                Selection::One {
                    index: r.unit.ok_or(ReviewRefusal::NoSelection)?,
                    confirmed: *confirmed,
                }
            }
            ReviewAction::AcceptAll { .. } if !indices.is_empty() => Selection::Remaining(&indices),
            // Only an accept selects (package UXR-W3N's actions select nothing).
            _ => continue,
        };
        let doc = file.comparison.as_ref().map_err(Clone::clone)?;
        let a = attached
            .iter()
            .find(|a| a.target.id == file.id)
            .ok_or(ReviewRefusal::Stale)?;
        // An unopened file's proposal is accepted into its document once a tab has it open
        // with the bytes the copy was made of (FR-GAP-18).
        let open = a.base.doc.ok_or_else(|| {
            ReviewRefusal::Explained(
                Caption::new(
                    "Unavailable (open the file to accept)",
                    "쓸 수 없음(파일을 열어야 수락할 수 있음)",
                ),
                a.target.name.to_string(),
            )
        })?;
        let now = revisions
            .iter()
            .find(|(id, _)| *id == open)
            .map(|(_, rev)| *rev)
            .ok_or(ReviewRefusal::Stale)?;
        let selected = doc.select(file.id, now, choice, |text| check.assess(a, text))?;
        chosen.push(Applied {
            attached: a.clone(),
            edit: selected,
            remaining: doc.target_for(&visible)?,
        });
    }
    let mut documents = Vec::<Combined>::new();
    for part in &chosen {
        let id = part.attached.base.doc;
        if let Some(existing) = documents.iter_mut().find(|d| d.attached.base.doc == id) {
            existing.patches.extend_from_slice(&part.edit.patches);
        } else {
            documents.push(Combined {
                attached: part.attached.clone(),
                patches: part.edit.patches.clone(),
                result: part.attached.base.text.clone(),
                change: None,
            });
        }
    }
    let mut combined = check.context.clone();
    for d in &mut documents {
        d.patches.sort_by_key(|p| p.range.start);
        let mut buf = TextBuffer::new((*d.attached.base.text).clone());
        buf.apply(&d.patches).map_err(ReviewRefusal::Patch)?;
        d.result = buf.snapshot();
        if let Some(doc) = d.attached.base.doc {
            combined.with_edit(doc, d.result.clone());
        }
    }
    let full = Check::new(combined)?;
    for d in &mut documents {
        let mut sites = Sites::default();
        let assessment = full.assess_sites(&d.attached, &d.result, Some(&mut sites))?;
        if !assessment.unresolved.is_empty() {
            return Err(ReviewRefusal::Unresolved(assessment.unresolved));
        }
        if !assessment.risks.is_empty()
            && !matches!(
                action,
                ReviewAction::Accept {
                    confirmed: true,
                    ..
                }
            )
        {
            return Err(ReviewRefusal::IndividualConfirmation);
        }
        d.change = reviewed_lines(
            &d.attached.base.text,
            &d.result,
            sites,
            d.attached.base.path.clone(),
        )?;
    }
    Ok(Edits {
        applied: chosen,
        documents,
    })
}
impl Assembly {
    pub(super) fn finish_chat(&mut self, turn: Turn, report: CopyReport, cx: &mut Context<Self>) {
        let Some(context) = self.assist.context.clone() else {
            return;
        };
        let selected = self.assist.selected.clone();
        let work = cx.background_spawn(async move { prepare(&selected, report, context) });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |s, cx| {
                let m = s.models.assist.clone();
                match result {
                    Ok((reason, review, notes)) => {
                        let shown = m.update(cx, |m, cx| {
                            let shown = m.finish_reviewed_turn(&turn, &reason, review, cx);
                            if shown {
                                for text in notes {
                                    m.host_note(
                                        Caption::new("Copy collection", "사본 회수"),
                                        text,
                                        cx,
                                    );
                                }
                            }
                            shown.then(|| m.conversation().turns())
                        });
                        // The copies that hold what this review proposes are this turn's
                        // (FX-AI2).
                        if let Some(number) = shown {
                            s.assist.reviewed_turn = number;
                            s.assist.before_turn = None;
                        }
                    }
                    Err(e) => {
                        let current = m.read(cx).has_turn(&turn);
                        m.update(cx, |m, cx| m.failed_host_turn(&turn, e, cx));
                        if current {
                            s.restore_review(cx);
                        }
                    }
                }
                s.refresh_review_revisions(cx);
            });
        })
        .detach();
    }
    pub(super) fn refresh_review_revisions(&mut self, cx: &mut Context<Self>) {
        let assist = self.models.assist.clone();
        let basis = assist.read(cx).review();
        let mut next = (*basis).clone();
        let docs = self.models.documents.read(cx);
        if next.invalidate_revisions(|id| {
            let a = self.assist.selected.iter().find(|a| a.target.id == id)?;
            let Some(doc) = a.base.doc else {
                // An unopened file stands as it was read until a tab opens it; a tab that has
                // it open with other bytes makes it stale (FR-GAP-18).
                return super::open_at(docs, &a.base.path)
                    .is_none()
                    .then_some(a.base.revision);
            };
            let revision = docs.snapshot(doc)?.revision;
            if self.assist.rebasing.contains(&(doc, revision)) {
                Some(a.base.revision)
            } else {
                Some(revision)
            }
        }) {
            assist.update(cx, |m, cx| m.publish_review(&basis, next, cx));
        }
    }
    fn review_changed_message() -> HostMessage {
        HostMessage::new(Caption::new("Review inputs changed", "검토 기준이 바뀜"))
    }
    /// The new file of card `card` where the open project places it, or why it has no place.
    fn new_file(&self, card: u64, cx: &App) -> Option<Result<NewFile, ReviewRefusal>> {
        let review = self.models.assist.read(cx).review();
        let row = review.new_files.iter().find(|f| f.card == card)?;
        let state = self.models.project.read(cx).state();
        let Some(root) = crate::assembly::folder_root(&state) else {
            return Some(Err(ReviewRefusal::Explained(
                Caption::new("No open folder", crate::commands::UNAVAILABLE_NO_FOLDER),
                String::new(),
            )));
        };
        // The check held the target's folder (a target whose folder is not there is refused
        // before its proposal: contract 59, 3, 4.1).
        let Some(target) = self
            .operate
            .proposal_targets
            .get(&card)
            .filter(|target| target.root.as_path() == root.as_ref())
        else {
            return Some(Err(ReviewRefusal::Explained(
                Caption::new("Could not check the path", "경로를 확인하지 못함"),
                row.target.to_string(),
            )));
        };
        Some(Ok(NewFile {
            card,
            target: row.target.clone(),
            path: target.workspace_path.clone(),
            selected: target.selected.clone(),
            text: row.text.clone(),
        }))
    }
    /// What the analysis of a new file reads now (package AIC-STALE).
    fn new_file_inputs(&self, cx: &App) -> NewFileInputs {
        let project = self.models.project.read(cx);
        let folder = match &*project.state() {
            ProjectState::NoFolder => Folder::None,
            ProjectState::Scanning { root, .. } | ProjectState::Failed { root, .. } => {
                Folder::Unlisted(root.clone())
            }
            ProjectState::Ready(snapshot) => Folder::Listed {
                root: snapshot.root().clone(),
                scan: snapshot.generation(),
                complete: snapshot.scan() == hbs_workspace::ScanState::Complete,
            },
        };
        let docs = self.models.documents.read(cx);
        let documents = docs
            .ids()
            .into_iter()
            .filter_map(|id| docs.snapshot(id))
            .filter(|doc| match kind_of(&doc.path) {
                FileKind::Test => true,
                FileKind::DutProfile => doc.dirty,
                _ => false,
            })
            .map(|doc| (doc.id, doc.path.clone(), doc.revision))
            .collect();
        NewFileInputs {
            dut: self.models.context.read(cx).snapshot().dut.clone(),
            registry: self
                .models
                .registries()
                .map(|registries| registries.read(cx).state()),
            folder,
            generation: project.inputs(),
            documents,
        }
    }
    /// Contract 59 (4.4 (b)): analyses the new file of card `card` as a review is analysed,
    /// off the foreground, over what it reads now (`AssistEvent::NewFileProposed`, and again
    /// once that changed: package AIC-STALE). The analysis that ends is the model's only when it
    /// is the last one asked for the row and what it read is still what an analysis reads.
    pub(super) fn review_new_file(&mut self, card: u64, cx: &mut Context<Self>) {
        let Some(file) = self.new_file(card, cx) else {
            self.assist.new_files.retain(|entry| entry.card != card);
            return;
        };
        self.assist.analyses += 1;
        let number = self.assist.analyses;
        let inputs = self.new_file_inputs(cx);
        let analysing = Analysing::Running(number);
        match self.assist.new_files.iter_mut().find(|e| e.card == card) {
            Some(entry) => {
                entry.inputs = inputs.clone();
                entry.analysing = analysing;
            }
            None => self.assist.new_files.push(NewFileAnalysis {
                card,
                inputs: inputs.clone(),
                analysing,
            }),
        }
        let file = match file {
            Ok(file) => file,
            Err(reason) => {
                self.new_file_analysed(card, number, inputs, Err(reason), cx);
                return;
            }
        };
        let context = match self.review_context(cx) {
            Ok(context) => context,
            Err(message) => {
                self.new_file_analysed(card, number, inputs, Err(no_analysis(message)), cx);
                return;
            }
        };
        let work = cx.background_spawn(async move { assess_new(context, &file, None) });
        cx.spawn(async move |this, cx| {
            let assessment = work.await;
            // The assembly is gone: no one to show the analysis.
            let _ = this.update(cx, |s, cx| {
                s.new_file_analysed(card, number, inputs, assessment, cx)
            });
        })
        .detach();
    }
    /// The analysis `number` of the new file of card `card`, made over `inputs`, ended (package
    /// AIC-STALE). A later one was asked for: this one is dropped, so an earlier analysis that
    /// ends late never covers a later one. What it read changed while it ran: it is not shown,
    /// and the analysis of what an analysis reads now starts. Else the row shows it.
    fn new_file_analysed(
        &mut self,
        card: u64,
        number: u64,
        inputs: NewFileInputs,
        assessment: Result<Assessment, ReviewRefusal>,
        cx: &mut Context<Self>,
    ) {
        let now = self.new_file_inputs(cx);
        let Some(entry) = self.assist.new_files.iter_mut().find(|e| e.card == card) else {
            return;
        };
        if entry.analysing != Analysing::Running(number) {
            return;
        }
        entry.analysing = Analysing::No;
        if inputs != now {
            self.review_new_file(card, cx);
            return;
        }
        let shown = self
            .models
            .assist
            .update(cx, |m, cx| m.assess_new_file(card, assessment, cx));
        if !shown {
            self.assist.new_files.retain(|e| e.card != card);
        }
    }
    /// Package AIC-STALE: something a new file's analysis reads may have changed (an event of
    /// the documents, the context, the project or the registry). A row whose analysis read other
    /// inputs than the current ones is `낡음` (`Assist::new_file_stale`) until the analysis of
    /// these comes; it starts once the events of this update are handled, so that the analysis
    /// service has taken them first. One analysis of a row runs at a time: one that ends over
    /// inputs that are no longer the current ones starts the next ([`Self::new_file_analysed`]).
    pub(super) fn refresh_new_files(&mut self, cx: &mut Context<Self>) {
        if self.assist.new_files.is_empty() {
            return;
        }
        let now = self.new_file_inputs(cx);
        let model = self.models.assist.clone();
        let weak = cx.weak_entity();
        for entry in self.assist.new_files.iter_mut() {
            if entry.inputs == now {
                continue;
            }
            let card = entry.card;
            model.update(cx, |m, cx| m.new_file_stale(card, cx));
            if entry.analysing == Analysing::No {
                entry.analysing = Analysing::Soon;
                let weak = weak.clone();
                cx.defer(move |cx| {
                    // The assembly is gone: nothing to analyse for.
                    let _ = weak.update(cx, |s, cx| s.review_new_file(card, cx));
                });
            }
        }
    }
    /// The new files the review no longer proposes (accepted, rejected, another conversation)
    /// are not analysed again, and their targets go ([`Self::let_go_of_targets`]).
    pub(super) fn forget_new_files(&mut self, cx: &mut Context<Self>) {
        self.let_go_of_targets(cx);
        let review = self.models.assist.read(cx).review();
        self.assist
            .new_files
            .retain(|entry| review.new_files.iter().any(|f| f.card == entry.card));
    }
    /// An import's target (the folders `HeldPath` holds) is held only while its card has not
    /// ended or a row of its proposal is in the review: one that ended without a row lets it
    /// go, however it ended (refused, withdrawn, its turn's end, a failure: review BB3-FN F4).
    /// Called when the review or the operations' snapshot changed.
    pub(super) fn let_go_of_targets(&mut self, cx: &mut Context<Self>) {
        if self.operate.proposal_targets.is_empty() {
            return;
        }
        let review = self.models.assist.read(cx).review();
        let cards = self.models.assist.read(cx).operations();
        self.operate.proposal_targets.retain(|card, _| {
            review.new_files.iter().any(|row| row.card == *card)
                || cards.cards.iter().any(|c| {
                    c.number == *card
                        && !matches!(c.state, hbs_assist::operate::CardState::Ended(_))
                })
        });
    }
    /// An accept's own analysis of the new file of card `card`, made over `inputs`, was not the
    /// one its row showed (package AIC-STALE): the row shows it, when those are still what an
    /// analysis reads; else the row is stale already and waits for the analysis of these.
    fn new_file_seen(
        &mut self,
        card: u64,
        inputs: &NewFileInputs,
        analysis: Result<Assessment, ReviewRefusal>,
        cx: &mut Context<Self>,
    ) {
        if *inputs != self.new_file_inputs(cx) {
            return;
        }
        if let Some(entry) = self.assist.new_files.iter_mut().find(|e| e.card == card) {
            entry.inputs = inputs.clone();
        }
        self.models
            .assist
            .update(cx, |m, cx| m.assess_new_file(card, analysis, cx));
    }
    /// Writes the accepted new files `cards` (each as its row showed it, with the person's
    /// confirmation for a risky one) one after another off the foreground: a written file leaves
    /// the review, its raised lines go to the next run's confirmation and its tab opens; a
    /// refusal is told, and a file whose analysis now is not the one its row showed shows the
    /// new one (package AIC-STALE). Then, when `rows` is given, the review's other rows are
    /// accepted as "모두 수락" does.
    fn accept_new_files(
        &mut self,
        cards: Vec<(NewFileRow, bool)>,
        rows: bool,
        cx: &mut Context<Self>,
    ) {
        let context = match self.review_context(cx) {
            Ok(context) => context,
            Err(message) => {
                self.host_chat_notice(message, cx);
                return;
            }
        };
        let inputs = self.new_file_inputs(cx);
        let mut files = Vec::new();
        for (shown, confirmed) in cards {
            match self.new_file(shown.card, cx) {
                Some(Ok(file)) => files.push((file, shown, confirmed)),
                Some(Err(reason)) => {
                    self.host_chat_notice(hbs_assist::refusal_message(&reason), cx)
                }
                None => {}
            }
        }
        self.assist.editing = true;
        let work = cx.background_spawn(async move {
            files
                .into_iter()
                .map(|(file, shown, confirmed)| {
                    let written = write_new(context.clone(), &file, &shown, confirmed);
                    (file, written)
                })
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let written = work.await;
            let _ = this.update(cx, |s, cx| {
                s.assist.editing = false;
                for (file, result) in written {
                    match result {
                        Ok(change) => {
                            s.models
                                .assist
                                .update(cx, |m, cx| m.accepted_new_file(file.card, cx));
                            if let Some(change) = change {
                                s.models
                                    .runs
                                    .update(cx, |r, cx| r.note_reviewed(change, cx));
                            }
                            s.open_document(&file.path, hbs_workspace::NavTarget::Start, cx);
                            if let Err(failure) = s.models.project.update(cx, |p, cx| p.rescan(cx))
                            {
                                s.error_notice(NoticeLevel::Warning, &failure, cx);
                            }
                        }
                        Err(refused) => {
                            s.host_chat_notice(refused.message, cx);
                            if let Some(analysis) = refused.analysis {
                                s.new_file_seen(file.card, &inputs, analysis, cx);
                            }
                        }
                    }
                }
                if rows {
                    let basis = s.models.assist.read(cx).review();
                    if basis.rows.iter().any(|r| r.selectable && !r.individual) {
                        s.accept_rows(&ReviewAction::AcceptAll { basis }, cx);
                    }
                }
            });
        })
        .detach();
    }
    pub(super) fn review_action(&mut self, action: &ReviewAction, cx: &mut Context<Self>) {
        // Package UXR-W3N: the move to the source line, the discard the person confirmed in the
        // question of [모두 거절], and the panel's notice.
        match action {
            ReviewAction::GoToSource { file, line } => {
                self.review_source(*file, *line, cx);
                return;
            }
            ReviewAction::Notice(phrase) => {
                let phrase = *phrase;
                self.translated_notice(NoticeLevel::Warning, move |lang| phrase.text(lang), cx);
                return;
            }
            ReviewAction::RejectAll { basis } => {
                if self.assist.editing {
                    return;
                }
                let basis = basis.clone();
                self.models
                    .assist
                    .update(cx, |m, cx| m.reject_review(&basis, None, cx));
                return;
            }
            ReviewAction::Accept { .. } | ReviewAction::AcceptAll { .. } => {}
        }
        if self.assist.editing {
            return;
        }
        let basis = match action {
            ReviewAction::Accept { basis, .. } | ReviewAction::AcceptAll { basis } => basis.clone(),
            _ => return,
        };
        if !Arc::ptr_eq(&basis, &self.models.assist.read(cx).review()) {
            return;
        }
        // A new file's row (contract 59, 4.4 (b)) after the rows; "모두 수락" takes the new files
        // that need no confirmation of their own first, then the rows. A row whose analysis is
        // stale is not accepted (package AIC-STALE).
        match action {
            ReviewAction::Accept { row, confirmed, .. } if *row >= basis.rows.len() => {
                if let Some(file) = basis.new_files.get(row - basis.rows.len()) {
                    if file.stale {
                        let stale = hbs_assist::refusal_message(&ReviewRefusal::Stale);
                        self.host_chat_notice(stale, cx);
                    } else {
                        self.accept_new_files(vec![(file.clone(), *confirmed)], false, cx);
                    }
                }
                return;
            }
            ReviewAction::AcceptAll { .. } => {
                let eligible: Vec<_> = basis
                    .new_files
                    .iter()
                    .filter(|f| f.selectable && !f.individual)
                    .map(|f| (f.clone(), false))
                    .collect();
                if !eligible.is_empty() {
                    self.accept_new_files(eligible, true, cx);
                    return;
                }
            }
            ReviewAction::Accept { .. } => {}
            // Taken above.
            _ => return,
        }
        self.accept_rows(action, cx);
    }
    /// The accept of the review's rows (fragments of the attached documents).
    fn accept_rows(&mut self, action: &ReviewAction, cx: &mut Context<Self>) {
        let basis = match action {
            ReviewAction::Accept { basis, .. } | ReviewAction::AcceptAll { basis } => basis.clone(),
            // Only an accept comes here.
            _ => return,
        };
        let context = match self.review_context(cx) {
            Ok(v) => v,
            Err(e) => {
                self.host_chat_notice(e, cx);
                return;
            }
        };
        let captured = context.clone();
        let action = action.clone();
        let selected = self.assist.selected.clone();
        let docs = self.models.documents.read(cx);
        let revisions = selected
            .iter()
            .filter_map(|a| {
                a.base
                    .doc
                    .and_then(|doc| docs.snapshot(doc))
                    .map(|s| (s.id, s.revision))
            })
            .collect::<Vec<_>>();
        let shown = basis.clone();
        self.assist.editing = true;
        let work = cx.background_spawn(async move {
            let check = Check::new(context)?;
            selection(&shown, &action, &selected, &check, &revisions)
        });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |s, cx| {
                s.assist.editing = false;
                if !Arc::ptr_eq(&basis, &s.models.assist.read(cx).review()) {
                    return;
                }
                if !s
                    .models
                    .analysis()
                    .is_some_and(|a| captured.is_current(a.read(cx), cx))
                {
                    s.host_chat_notice(Self::review_changed_message(), cx);
                    return;
                }
                match result {
                    Ok(prepared) => {
                        if let Err(e) = s.apply_reviews(basis, prepared, cx) {
                            s.host_chat_notice(e, cx);
                        }
                    }
                    Err(e) => s.host_chat_notice(hbs_assist::refusal_message(&e), cx),
                }
            });
        })
        .detach();
    }
    fn apply_reviews(
        &mut self,
        basis: Arc<ReviewSnapshot>,
        prepared: Edits,
        cx: &mut Context<Self>,
    ) -> Result<(), HostMessage> {
        let docs = self.models.documents.clone();
        if prepared.documents.iter().any(|p| {
            p.attached
                .base
                .doc
                .and_then(|doc| docs.read(cx).snapshot(doc))
                .is_none_or(|s| s.revision != p.attached.base.revision)
        }) {
            return Err(Self::review_changed_message());
        }
        let mut docs_updated = Vec::new();
        for p in prepared.documents {
            let Some(id) = p.attached.base.doc else {
                return Err(Self::review_changed_message());
            };
            let current = docs
                .update(cx, |d, cx| {
                    d.edit(
                        id,
                        p.attached.base.revision,
                        &p.patches,
                        hbs_workspace::EditMerge::NewStep,
                        cx,
                    )
                })
                .map_err(|e| {
                    HostMessage::render(|lang| {
                        hbs_workspace::document_words::edit_failure_in(lang, &e)
                    })
                })?;
            if let Some(change) = p.change {
                self.models
                    .runs
                    .update(cx, |r, cx| r.note_reviewed(change, cx));
            }
            self.assist.rebasing.push((id, current.revision));
            docs_updated.push((id, current));
        }
        let context = self.review_context(cx)?;
        let selected = self.assist.selected.clone();
        let current = basis.clone();
        self.assist.editing = true;
        let work = cx.background_spawn(async move {
            let check = Check::new(context);
            let mut files = Vec::new();
            let mut new_bases = Vec::new();
            for (index, f) in current.files.iter().enumerate() {
                if !current.rows.iter().any(|r| r.file == index) {
                    continue;
                }
                let old = selected.iter().find(|a| a.target.id == f.id);
                let updated = old.and_then(|a| {
                    docs_updated
                        .iter()
                        .find(|(id, _)| Some(*id) == a.base.doc)
                        .map(|(_, s)| (a, s))
                });
                let Some((old, snapshot)) = updated else {
                    // Retain existing exclusions even when another file changed.
                    let ids: Vec<_> = current
                        .rows
                        .iter()
                        .filter(|r| r.file == index)
                        .filter_map(|r| r.unit)
                        .collect();
                    files.push((f.clone(), Some(ids)));
                    continue;
                };
                let mut a = old.clone();
                a.base = Base::open(snapshot);
                // The review is the whole document's from here on.
                a.step = None;
                let comparison = check.as_ref().map_err(Clone::clone).and_then(|check| {
                    a.projection = a.target.project(&a.base.text)?;
                    let base = a
                        .projection
                        .as_ref()
                        .map_or_else(|| a.base.text.clone(), |p| p.copy().clone());
                    let target = if let Some(part) = prepared
                        .applied
                        .iter()
                        .find(|p| p.attached.target.id == f.id)
                    {
                        part.remaining.clone()
                    } else {
                        let visible: Vec<_> = current
                            .rows
                            .iter()
                            .filter(|r| r.file == index)
                            .filter_map(|r| r.unit)
                            .collect();
                        f.comparison
                            .as_ref()
                            .map_err(Clone::clone)?
                            .target_for(&visible)?
                    };
                    check.document(
                        &a,
                        Proposal {
                            id: f.id,
                            base_revision: snapshot.revision,
                            base,
                            target,
                        },
                    )
                });
                files.push((
                    ReviewFile {
                        id: f.id,
                        name: f.name.clone(),
                        comparison,
                    },
                    None,
                ));
                new_bases.push(a);
            }
            let mut review =
                ReviewSnapshot::prepare(files.iter().map(|(f, _)| f.clone()).collect());
            review.origin = current.origin;
            let rows: Vec<_> = review
                .rows
                .iter()
                .filter(|r| {
                    r.unit
                        .is_none_or(|i| files[r.file].1.as_ref().is_none_or(|ids| ids.contains(&i)))
                })
                .cloned()
                .collect();
            review.bulk_available = rows.iter().any(|r| r.selectable && !r.individual);
            review.rows = rows.into();
            (review, new_bases)
        });
        cx.spawn(async move |this, cx| {
            let (review, new_bases) = work.await;
            let _ = this.update(cx, |s, cx| {
                s.assist.editing = false;
                s.assist.rebasing.clear();
                if s.models
                    .assist
                    .update(cx, |m, cx| m.publish_review(&basis, review, cx))
                {
                    for a in new_bases {
                        if let Some(old) = s
                            .assist
                            .selected
                            .iter_mut()
                            .find(|x| x.target.id == a.target.id)
                        {
                            *old = a;
                        }
                    }
                    s.refresh_review_revisions(cx);
                }
            });
        })
        .detach();
        Ok(())
    }
}

#[cfg(test)]
mod reviewed_line_tests {
    use super::*;
    fn line(file: &hbs_runs::RunInputFile, n: u32, text: &str, impact: RunImpact) -> ReviewedLine {
        ReviewedLine {
            file: file.clone(),
            line: std::num::NonZeroU32::new(n).unwrap(),
            text: text.into(),
            impact,
        }
    }
    #[test]
    fn every_raised_line_is_listed_once_in_its_own_file_on_the_saved_revision() {
        let before = TextDocument::parse(
            b"test Supply\n  main.off\n  wait 1 ms\n  main.set 2 V\n  wait 1 ms\n",
        )
        .unwrap();
        let after =
            TextDocument::parse(b"test Supply\n  main.on\n  wait 2 ms\n  main.set 4 V\n").unwrap();
        let script = hbs_runs::RunInputFile {
            path: Path::new("example.hbt").into(),
            digest: hbs_assist::proposal::digest(&after),
        };
        let rows = reviewed_lines(
            &before,
            &after,
            Sites {
                lines: vec![
                    line(&script, 4, "  main.set 4 V", RunImpact::IncreasedSetpoint),
                    line(&script, 2, "  main.on", RunImpact::Energize),
                    line(&script, 2, "  main.on", RunImpact::Energize),
                ],
                unnamed: vec![],
            },
            script.path.clone(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(rows.file, script);
        let labels = rows
            .lines
            .iter()
            .map(|l| (l.line.get(), l.text.as_ref(), l.impact))
            .collect::<Vec<_>>();
        assert_eq!(
            labels,
            [
                (2, "  main.on", RunImpact::Energize),
                (4, "  main.set 4 V", RunImpact::IncreasedSetpoint)
            ]
        );
    }
    #[test]
    fn a_profile_change_lists_the_test_line_and_stands_for_an_unnamed_file_with_its_own_lines() {
        // FR-ALL-04: the change is the profile's; the rise is on the test's unchanged line.
        let before = TextDocument::parse(b"schema = 1\nrail = 5\n").unwrap();
        let after = TextDocument::parse(b"schema = 1\nrail = 12\n").unwrap();
        let test = hbs_runs::RunInputFile {
            path: Path::new("example.hbt").into(),
            digest: hbs_schema::Digest::new(&format!("sha256:{}", "c".repeat(64))).unwrap(),
        };
        let profile: Arc<Path> = Path::new("ecu.dut.toml").into();
        let rows = reviewed_lines(
            &before,
            &after,
            Sites {
                lines: vec![line(
                    &test,
                    3,
                    "  main.set dut.rail",
                    RunImpact::IncreasedSetpoint,
                )],
                unnamed: vec![],
            },
            profile.clone(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(rows.file.path, profile);
        assert_eq!(rows.file.digest, hbs_assist::proposal::digest(&after));
        assert_eq!(
            &*rows.lines,
            &[line(
                &test,
                3,
                "  main.set dut.rail",
                RunImpact::IncreasedSetpoint
            )]
        );
        let rows = reviewed_lines(
            &before,
            &after,
            Sites {
                lines: vec![],
                unnamed: vec![RunImpact::IncreasedSetpoint, RunImpact::IncreasedSetpoint],
            },
            profile.clone(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            &*rows.lines,
            &[line(
                &rows.file,
                2,
                "rail = 12",
                RunImpact::IncreasedSetpoint
            )]
        );
        assert!(
            reviewed_lines(&before, &after, Sites::default(), profile)
                .unwrap()
                .is_none()
        );
    }
}

#[cfg(test)]
mod new_file_target {
    use super::*;
    use hbs_schema::language::Language::{English, Korean};

    /// Judgment J85 (package BB3-FIX-TAIL): a new file's target the system could not check is
    /// said with the operations' words `경로를 확인하지 못함 {target}: {까닭}`, in both languages:
    /// the system's text for an error the system gave, `시스템의 글 없음` for one it did not (the
    /// standard library's refusal of a name with a NUL). A target that is there is `파일이 이미
    /// 있음`, and one the system did not find is free. Catches the cause said as the error kind's
    /// `Debug` spelling (`PermissionDenied`, `InvalidInput`), the standard library's English in
    /// the system text's place, and the fixed word in one language only.
    #[test]
    fn a_target_that_could_not_be_checked_says_the_systems_text() {
        let said = |found: std::io::Error| {
            let refused = nothing_at::<()>("tests/a.hbt", Err(found)).unwrap_err();
            let message = hbs_assist::refusal_message(&refused);
            [English, Korean].map(|lang| message.text(lang).to_owned())
        };
        let system = std::io::Error::from_raw_os_error(5).to_string();
        let words = said(std::io::Error::from_raw_os_error(5));
        assert_eq!(
            words,
            [
                format!(
                    "Unavailable (analysis unavailable) · Could not check the path tests/a.hbt: \
                     OS raw text: {system}"
                ),
                format!(
                    "쓸 수 없음(검사할 수 없음) · 경로를 확인하지 못함 tests/a.hbt: 운영체제 원문: {system}"
                ),
            ]
        );
        for word in &words {
            assert!(!word.contains("PermissionDenied"), "{word}");
        }
        let rust = std::fs::symlink_metadata("C:\\EXAMPLE\u{0}.hbt").unwrap_err();
        assert!(rust.raw_os_error().is_none(), "{rust:?}");
        let rust_text = rust.to_string();
        let words = said(rust);
        assert_eq!(
            words,
            [
                "Unavailable (analysis unavailable) · Could not check the path tests/a.hbt: No \
                 system text",
                "쓸 수 없음(검사할 수 없음) · 경로를 확인하지 못함 tests/a.hbt: 시스템의 글 없음",
            ]
        );
        for word in &words {
            assert!(
                !word.contains("InvalidInput") && !word.contains(&rust_text),
                "{word}"
            );
        }
        assert_eq!(
            nothing_at("tests/a.hbt", Ok(())),
            Err(exists_refusal("tests/a.hbt"))
        );
        assert_eq!(
            nothing_at::<()>("tests/a.hbt", Err(std::io::Error::from_raw_os_error(2))),
            Ok(())
        );
    }
}
