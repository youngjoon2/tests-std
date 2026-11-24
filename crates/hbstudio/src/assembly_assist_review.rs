use super::*;
use hbs_assist::{
    Proposal, ReviewFile, ReviewSnapshot,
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
        mut sites: Option<&mut Vec<(u32, RunImpact)>>,
    ) -> Result<Assessment, ReviewRefusal> {
        let path = &attachment.base.path;
        let mut assessment = Assessment {
            unresolved: self
                .context
                .check_review_data(path, &attachment.base.text, text)
                .map_err(|e| ReviewRefusal::Explained(e.label, e.raw))?,
            risks: vec![],
        };
        if !matches!(
            attachment.target.kind,
            ReviewKind::Script | ReviewKind::DutProfile
        ) {
            return Ok(assessment);
        }
        let digest = sites.as_ref().map(|_| hbs_assist::proposal::digest(text));
        for (root, source) in &self.roots {
            let (delta, files) = self
                .context
                .compare_inputs(root, source, path, &attachment.base.text, text)
                .map_err(|reason| {
                    ReviewRefusal::NoAnalysis(hbs_schema::language::LocalizedText::render(|lang| {
                        hbs_workspace::layer_reason_text_in(&reason, lang)
                    }))
                })?;
            if let (Some(lines), Some(digest)) = (sites.as_deref_mut(), digest.as_ref()) {
                for finding in &delta.findings {
                    let kind = match finding.kind {
                        ImpactKind::Energize => RunImpact::Energize,
                        ImpactKind::Peak => RunImpact::IncreasedSetpoint,
                        _ => continue,
                    };
                    if let Some(site) = &finding.after
                        && files.get(site.file as usize) == Some(digest)
                        && let Some(line) = site.line
                    {
                        lines.push((line, kind));
                    }
                }
            }
            let found = Assessment::from_plan(delta);
            assessment.risks.extend(found.risks);
            assessment.unresolved.extend(found.unresolved);
        }
        if attachment.target.kind == ReviewKind::Script
            && !self.roots.iter().any(|(p, _)| p == path)
        {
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
        let comparison = match peer::collected_proposal(item.result) {
            Ok(None) => continue,
            Ok(Some(p)) => {
                let a = selected
                    .iter()
                    .find(|a| a.target.id == p.id)
                    .ok_or_else(|| {
                        HostMessage::detail(
                            Caption::new("Unknown attachment", "알 수 없는 첨부"),
                            &p.id.0.to_string(),
                        )
                    })?;
                check
                    .as_ref()
                    .map_err(Clone::clone)
                    .and_then(|check| check.document(a, p))
            }
            Err(reason) => Err(reason),
        };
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

fn reviewed_lines(
    before: &TextDocument,
    after: &TextDocument,
    sites: &[(u32, RunImpact)],
    path: Arc<Path>,
) -> Result<Option<ReviewedRunInput>, ReviewRefusal> {
    let mut lines = Vec::new();
    let changes = hbs_text::changed_lines(before, after).map_err(ReviewRefusal::Comparison)?;
    let mut sites = sites.to_vec();
    sites.sort_by_key(|(n, k)| (*n, matches!(k, RunImpact::IncreasedSetpoint)));
    sites.dedup();
    for (number, kind) in sites {
        let line = std::num::NonZeroU32::new(number).ok_or(ReviewRefusal::InvalidRange)?;
        let physical = after
            .lines()
            .get((number - 1) as usize)
            .ok_or(ReviewRefusal::InvalidRange)?;
        if changes.iter().any(|c| {
            c.after.start < c.after.end
                && c.after.start < physical.range.end
                && physical.range.start < c.after.end
        }) {
            lines.push(ReviewedLine {
                line,
                text: after
                    .text(physical.content)
                    .ok_or(ReviewRefusal::InvalidRange)?
                    .into(),
                impact: kind,
            });
        }
    }
    if lines.is_empty() {
        return Ok(None);
    }
    Ok(Some(ReviewedRunInput {
        file: hbs_runs::RunInputFile {
            path,
            digest: hbs_assist::proposal::digest(after),
        },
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
            ReviewAction::AcceptAll { .. } => continue,
        };
        let doc = file.comparison.as_ref().map_err(Clone::clone)?;
        let a = attached
            .iter()
            .find(|a| a.target.id == file.id)
            .ok_or(ReviewRefusal::Stale)?;
        let now = revisions
            .iter()
            .find(|(id, _)| *id == a.target.doc)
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
        let id = part.attached.target.doc;
        if let Some(existing) = documents.iter_mut().find(|d| d.attached.target.doc == id) {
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
        combined.with_edit(d.attached.target.doc, d.result.clone());
    }
    let full = Check::new(combined)?;
    for d in &mut documents {
        let mut sites = vec![];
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
            &sites,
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
                        m.update(cx, |m, cx| {
                            if m.finish_reviewed_turn(&turn, &reason, review, cx) {
                                for text in notes {
                                    m.host_note(
                                        Caption::new("Copy collection", "사본 회수"),
                                        text,
                                        cx,
                                    );
                                }
                            }
                        });
                    }
                    Err(e) => m.update(cx, |m, cx| m.failed_host_turn(&turn, e, cx)),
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
            let revision = docs.snapshot(a.target.doc)?.revision;
            if self.assist.rebasing.contains(&(a.target.doc, revision)) {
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
    pub(super) fn review_action(&mut self, action: &ReviewAction, cx: &mut Context<Self>) {
        if self.assist.editing {
            return;
        }
        let basis = match action {
            ReviewAction::Accept { basis, .. } | ReviewAction::AcceptAll { basis } => basis.clone(),
        };
        if !Arc::ptr_eq(&basis, &self.models.assist.read(cx).review()) {
            return;
        }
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
            .filter_map(|a| docs.snapshot(a.target.doc).map(|s| (s.id, s.revision)))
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
            docs.read(cx)
                .snapshot(p.attached.target.doc)
                .is_none_or(|s| s.revision != p.attached.base.revision)
        }) {
            return Err(Self::review_changed_message());
        }
        let mut docs_updated = Vec::new();
        for p in prepared.documents {
            let id = p.attached.target.doc;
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
                        .find(|(id, _)| *id == a.target.doc)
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
                a.base = snapshot.clone();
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
    #[test]
    fn only_the_changed_source_of_each_increase_is_listed_once_on_the_saved_revision() {
        let before = TextDocument::parse(
            b"test Supply\n  main.off\n  wait 1 ms\n  main.set 2 V\n  wait 1 ms\n",
        )
        .unwrap();
        let after =
            TextDocument::parse(b"test Supply\n  main.on\n  wait 2 ms\n  main.set 4 V\n").unwrap();
        let rows = reviewed_lines(
            &before,
            &after,
            &[
                (4, RunImpact::IncreasedSetpoint),
                (2, RunImpact::Energize),
                (2, RunImpact::Energize),
                (1, RunImpact::Energize),
            ],
            Path::new("example.hbt").into(),
        )
        .unwrap()
        .unwrap();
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
}
