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
        mut sites: Option<&mut Sites>,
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
            ReviewAction::AcceptAll { .. } => continue,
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
