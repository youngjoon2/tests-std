//! Prepare one review on a worker. The app supplies static binding for the
//! project as it was attached. The result carries no run or device capability.
use crate::review::{ChangedOwners, Fragment, Layout, script_fragments, table_fragments};
use crate::{bench_attachment::BenchAttachment, profile_attachment::ProfileAttachment};
use hbs_agent::{AttachmentId, Proposal};
use hbs_bench::{ProfileEditError, profile_edit};
use hbs_files::{TomlError, parse_toml};
use hbs_plan::impact::{Impact, PlanImpact};
use hbs_schema::Severity;
use hbs_text::{CompareError, EditError, Patch, Revision, TextBuffer, TextDocument};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReviewKind {
    Script,
    DutProfile,
    Simulation,
    PackManifest,
    Descriptor,
    RedactedBench,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReviewRefusal {
    Comparison(CompareError),
    Toml(TomlError),
    Profile(ProfileEditError),
    ProtectedKey(Vec<String>),
    RedactedBench,
    RedactedProfile,
    Unresolved(Vec<hbs_schema::language::LocalizedText>),
    Syntax(Vec<hbs_schema::language::LocalizedText>),
    NoAnalysis(hbs_schema::language::LocalizedText),
    /// A caption and the value it is about (a path, a name, a target as given), the same in both
    /// languages; empty when the caption says it all.
    Explained(crate::Caption, String),
    /// The agent's copy is not UTF-8: its size and its first bytes (package UXR-L3: the size is
    /// said in each language's words, `hbs_schema::byte_size`).
    CopyNotUtf8 {
        size: u64,
        excerpt: Vec<u8>,
    },
    /// The agent's copy is over the size limit (package UXR-L3, as `CopyNotUtf8`).
    CopyTooLarge {
        size: u64,
        limit: u64,
    },
    /// The agent's copy could not be read: the conversation workspace's error, said with its
    /// caption and its path, and for a failed step the system's text or `시스템의 글 없음`
    /// (`peer::workspace_raw`, judgment J85). Boxed: the error (a path and the system's text)
    /// would otherwise make every refusal as large as itself.
    Workspace(Box<hbs_agent::WorkspaceError>),
    NoSelection,
    UnknownFragment,
    Stale,
    InvalidRange,
    DifferentParent,
    Patch(EditError),
    IndividualConfirmation,
}
#[derive(Clone, Debug, Default)]
pub struct Assessment {
    pub risks: Vec<Impact>,
    pub unresolved: Vec<hbs_schema::language::LocalizedText>,
}
impl Assessment {
    /// Findings are attributed by binding the candidate document with every
    /// other input fixed. A group or variable can affect a different file.
    pub fn from_plan(impact: PlanImpact) -> Self {
        Self {
            risks: impact.findings,
            unresolved: impact
                .unknown_after
                .into_iter()
                .map(|site| {
                    hbs_schema::human_text!(
                        "file {} [{}..{}]",
                        "파일 {} [{}..{}]",
                        site.file,
                        site.range.start,
                        site.range.end
                    )
                })
                .collect(),
        }
    }
}
#[derive(Clone, Debug)]
pub struct ReviewUnit {
    pub fragment: Fragment,
    pub assessment: Result<Assessment, ReviewRefusal>,
}
#[derive(Clone, Debug)]
pub enum RedactedAttachment {
    Bench(BenchAttachment),
    Profile(ProfileAttachment),
}
impl RedactedAttachment {
    pub fn copy(&self) -> &Arc<TextDocument> {
        match self {
            Self::Bench(b) => &b.copy,
            Self::Profile(p) => &p.copy,
        }
    }
    fn original(&self) -> &Arc<TextDocument> {
        match self {
            Self::Bench(b) => &b.original,
            Self::Profile(p) => &p.original,
        }
    }
    fn merge(&self, text: &TextDocument) -> Result<Vec<Patch>, ReviewRefusal> {
        match self {
            Self::Bench(b) => b.merge(text),
            Self::Profile(p) => p.merge(text),
        }
    }
    fn kind(&self) -> ReviewKind {
        match self {
            Self::Bench(_) => ReviewKind::RedactedBench,
            Self::Profile(_) => ReviewKind::DutProfile,
        }
    }
}
#[derive(Clone, Debug)]
pub struct ReviewedDocument {
    proposal: Proposal,
    projection: Option<RedactedAttachment>,
    target_layout: Layout,
    pub kind: ReviewKind,
    pub units: Arc<[ReviewUnit]>,
}
#[derive(Clone, Copy, Debug)]
pub enum Selection<'a> {
    Remaining(&'a [usize]),
    One { index: usize, confirmed: bool },
    All,
}
#[derive(Clone, Debug)]
pub struct SelectedEdit {
    pub document: AttachmentId,
    pub revision: Revision,
    pub patches: Vec<Patch>,
    pub risks: Vec<Impact>,
}
impl ReviewedDocument {
    pub fn base(&self) -> &Proposal {
        &self.proposal
    }
    /// The same review of the same base bytes, measured in `revision` of another buffer: an
    /// attachment read from a file no tab had open, whose file a tab opened later with the same
    /// bytes (package FX-AI). The caller checks that the bytes are the same; the fragments and
    /// their assessments are of those bytes, so they stand.
    pub fn measured_in(mut self, revision: Revision) -> Self {
        self.proposal.base_revision = revision;
        self
    }
    pub fn prepare(
        proposal: Proposal,
        kind: ReviewKind,
        analyze: impl FnMut(&TextDocument) -> Result<Assessment, ReviewRefusal>,
    ) -> Result<Self, ReviewRefusal> {
        if kind == ReviewKind::RedactedBench {
            return Err(ReviewRefusal::RedactedBench);
        }
        Self::build(proposal, kind, None, analyze)
    }
    pub fn prepare_bench(
        proposal: Proposal,
        bench: BenchAttachment,
        analyze: impl FnMut(&TextDocument) -> Result<Assessment, ReviewRefusal>,
    ) -> Result<Self, ReviewRefusal> {
        Self::prepare_projected(proposal, RedactedAttachment::Bench(bench), analyze)
    }
    pub fn prepare_projected(
        proposal: Proposal,
        projection: RedactedAttachment,
        analyze: impl FnMut(&TextDocument) -> Result<Assessment, ReviewRefusal>,
    ) -> Result<Self, ReviewRefusal> {
        if proposal.base.as_bytes() != projection.copy().as_bytes() {
            return Err(ReviewRefusal::Stale);
        }
        Self::build(proposal, projection.kind(), Some(projection), analyze)
    }
    fn build(
        proposal: Proposal,
        kind: ReviewKind,
        projection: Option<RedactedAttachment>,
        mut analyze: impl FnMut(&TextDocument) -> Result<Assessment, ReviewRefusal>,
    ) -> Result<Self, ReviewRefusal> {
        let before = &proposal.base;
        let after = &proposal.target;
        let fragments = match kind {
            ReviewKind::Script => script_fragments(before, after),
            _ => {
                let a = parse_toml(before.as_bytes()).map_err(ReviewRefusal::Toml)?;
                let b = parse_toml(after.as_bytes()).map_err(ReviewRefusal::Toml)?;
                table_fragments(before, after, &a, &b)
            }
        }
        .map_err(ReviewRefusal::Comparison)?;
        let target_layout = layout(kind, after)?;
        let mut units = Vec::with_capacity(fragments.len());
        for fragment in fragments {
            let assessment = fragment
                .patches(after)
                .ok_or(ReviewRefusal::InvalidRange)
                .and_then(|patches| {
                    assess(
                        &proposal,
                        &target_layout,
                        &fragment.changes,
                        &patches,
                        kind,
                        projection.as_ref(),
                        &mut analyze,
                    )
                    .map(|(a, _)| a)
                });
            units.push(ReviewUnit {
                fragment,
                assessment,
            });
        }
        Ok(Self {
            proposal,
            projection,
            target_layout,
            kind,
            units: units.into(),
        })
    }

    /// Selection is checked again for interactions between separately valid
    /// fragments. Documents::edit checks the same revision when applying this.
    pub fn select(
        &self,
        id: AttachmentId,
        current: Revision,
        selection: Selection<'_>,
        mut analyze: impl FnMut(&TextDocument) -> Result<Assessment, ReviewRefusal>,
    ) -> Result<SelectedEdit, ReviewRefusal> {
        if id != self.proposal.id || current != self.proposal.base_revision {
            return Err(ReviewRefusal::Stale);
        }
        let confirmed = matches!(
            selection,
            Selection::One {
                confirmed: true,
                ..
            }
        );
        let selected = match selection {
            Selection::Remaining(indices) => {
                let mut selected = Vec::new();
                let mut visited = std::collections::BTreeSet::new();
                for &index in indices {
                    let unit = self
                        .units
                        .get(index)
                        .ok_or(ReviewRefusal::UnknownFragment)?;
                    if visited.insert(index)
                        && unit.assessment.as_ref().is_ok_and(|a| a.risks.is_empty())
                    {
                        selected.push(unit);
                    }
                }
                selected
            }
            Selection::All => self
                .units
                .iter()
                .filter(|unit| unit.assessment.as_ref().is_ok_and(|a| a.risks.is_empty()))
                .collect::<Vec<_>>(),
            Selection::One { index, .. } => {
                let unit = self
                    .units
                    .get(index)
                    .ok_or(ReviewRefusal::UnknownFragment)?;
                let evaluation = unit.assessment.as_ref().map_err(Clone::clone)?;
                if !confirmed && !evaluation.risks.is_empty() {
                    return Err(ReviewRefusal::IndividualConfirmation);
                }
                vec![unit]
            }
        };
        if selected.is_empty() {
            return Err(ReviewRefusal::NoSelection);
        }
        // Preserve proposed byte order when multiple inserts share an old boundary.
        let mut changes = selected
            .into_iter()
            .flat_map(|unit| unit.fragment.changes.iter().copied())
            .collect::<Vec<_>>();
        changes.sort_by_key(|c| (c.before.start, c.after.start));
        let patches = changes
            .iter()
            .map(|c| {
                c.patch(&self.proposal.target)
                    .ok_or(ReviewRefusal::InvalidRange)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let (assessment, mapped) = assess(
            &self.proposal,
            &self.target_layout,
            &changes,
            &patches,
            self.kind,
            self.projection.as_ref(),
            &mut analyze,
        )?;
        let patches = mapped.unwrap_or(patches);
        if !confirmed && !assessment.risks.is_empty() {
            return Err(ReviewRefusal::IndividualConfirmation);
        }
        Ok(SelectedEdit {
            document: id,
            revision: current,
            patches,
            risks: assessment.risks,
        })
    }
}

fn layout(kind: ReviewKind, doc: &TextDocument) -> Result<Layout, ReviewRefusal> {
    if kind == ReviewKind::Script {
        Ok(Layout::script(doc, &hbs_script::parse(doc)))
    } else {
        let tree = parse_toml(doc.as_bytes()).map_err(ReviewRefusal::Toml)?;
        Ok(Layout::table(doc, &tree))
    }
}

fn assess(
    proposal: &Proposal,
    target_layout: &Layout,
    changes: &[hbs_text::ChangedLines],
    patches: &[Patch],
    kind: ReviewKind,
    projection: Option<&RedactedAttachment>,
    analyze: &mut impl FnMut(&TextDocument) -> Result<Assessment, ReviewRefusal>,
) -> Result<(Assessment, Option<Vec<Patch>>), ReviewRefusal> {
    let base = proposal.base.as_ref();
    let mut preview = TextBuffer::new(base.clone());
    preview.apply(patches).map_err(ReviewRefusal::Patch)?;
    let mut doc = preview.snapshot();
    if !layout(kind, &doc)?.agrees(&doc, target_layout, &proposal.target, changes) {
        return Err(ReviewRefusal::DifferentParent);
    }
    let mut mapped = None;
    match kind {
        ReviewKind::Script => {
            let parsed = hbs_script::parse(&doc);
            let owners =
                ChangedOwners::in_script(base, &doc, &parsed).map_err(ReviewRefusal::Comparison)?;
            let original = hbs_script::parse(base);
            let known = original
                .diagnostics
                .iter()
                .filter_map(|d| {
                    let line = base.lines().get(
                        base.lines()
                            .partition_point(|line| line.range.end <= d.range.start),
                    )?;
                    Some((line.id, d.kind.0))
                })
                .collect::<std::collections::HashSet<_>>();
            let failures = parsed
                .diagnostics
                .iter()
                .filter(|d| matches!(d.severity, Severity::Error | Severity::Unresolved))
                .filter(|d| {
                    let line = doc.lines().get(
                        doc.lines()
                            .partition_point(|line| line.range.end <= d.range.start),
                    );
                    owners.contains(d.range)
                        || line.is_none_or(|line| !known.contains(&(line.id, d.kind.0)))
                })
                .collect::<Vec<_>>();
            if !failures.is_empty() {
                let syntax = failures.iter().any(|d| d.severity == Severity::Error);
                let messages = failures
                    .into_iter()
                    .map(|d| {
                        hbs_schema::language::LocalizedText::render(|lang| {
                            d.message_in(lang).to_owned()
                        })
                    })
                    .collect();
                return Err(if syntax {
                    ReviewRefusal::Syntax(messages)
                } else {
                    ReviewRefusal::Unresolved(messages)
                });
            }
        }
        _ if projection.is_some() => {
            let attachment = projection.ok_or(ReviewRefusal::InvalidRange)?;
            let patches = attachment.merge(&doc)?;
            let mut whole = TextBuffer::new((**attachment.original()).clone());
            whole.apply(&patches).map_err(ReviewRefusal::Patch)?;
            doc = whole.snapshot();
            hbs_files::parse_toml(doc.as_bytes()).map_err(ReviewRefusal::Toml)?;
            mapped = Some(patches);
        }
        _ => {
            let new = parse_toml(doc.as_bytes()).map_err(ReviewRefusal::Toml)?;
            if kind == ReviewKind::DutProfile {
                let old = parse_toml(base.as_bytes()).map_err(ReviewRefusal::Toml)?;
                let fields = profile_edit((&old, base.as_bytes()), (&new, doc.as_bytes()))
                    .map_err(ReviewRefusal::Profile)?;
                if let Some(denied) = fields.into_iter().find(|f| !f.permitted) {
                    return Err(ReviewRefusal::ProtectedKey(denied.path));
                }
            }
        }
    }
    let report = analyze(&doc)?;
    if !report.unresolved.is_empty() {
        return Err(ReviewRefusal::Unresolved(report.unresolved));
    }
    Ok((report, mapped))
}

/// The review of a new test file an AI operation proposes (contract 59, 4.4 (b)): the whole
/// file against an empty base, by the rules a fragment of a review takes. Its errors and
/// unresolved lines refuse it (`Syntax`, `Unresolved`); then `analyze` is the review's analysis
/// of the file (the plan before and after, its risks and unresolved sites), as for any review.
/// The file is accepted whole, so it is assessed whole.
pub fn assess_new_file(
    text: &TextDocument,
    analyze: impl FnOnce(&TextDocument) -> Result<Assessment, ReviewRefusal>,
) -> Result<Assessment, ReviewRefusal> {
    let parsed = hbs_script::parse(text);
    let failures: Vec<_> = parsed
        .diagnostics
        .iter()
        .filter(|d| matches!(d.severity, Severity::Error | Severity::Unresolved))
        .collect();
    if !failures.is_empty() {
        let syntax = failures.iter().any(|d| d.severity == Severity::Error);
        let messages = failures
            .into_iter()
            .map(|d| {
                hbs_schema::language::LocalizedText::render(|lang| d.message_in(lang).to_owned())
            })
            .collect();
        return Err(if syntax {
            ReviewRefusal::Syntax(messages)
        } else {
            ReviewRefusal::Unresolved(messages)
        });
    }
    let report = analyze(text)?;
    if !report.unresolved.is_empty() {
        return Err(ReviewRefusal::Unresolved(report.unresolved));
    }
    Ok(report)
}

impl ReviewedDocument {
    /// Recreate the proposed result of only the visible fragments on the old base.
    /// It is a comparison target, never an edit applied to the user's document.
    pub fn target_for(&self, visible: &[usize]) -> Result<Arc<TextDocument>, ReviewRefusal> {
        let mut changes = Vec::new();
        for i in visible {
            let unit = self.units.get(*i).ok_or(ReviewRefusal::UnknownFragment)?;
            changes.extend_from_slice(&unit.fragment.changes);
        }
        changes.sort_by_key(|c| (c.before.start, c.after.start));
        let patches = changes
            .iter()
            .map(|c| {
                c.patch(&self.proposal.target)
                    .ok_or(ReviewRefusal::InvalidRange)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut buffer = TextBuffer::new((*self.proposal.base).clone());
        buffer.apply(&patches).map_err(ReviewRefusal::Patch)?;
        Ok(buffer.snapshot())
    }
}
pub fn digest(document: &TextDocument) -> hbs_schema::Digest {
    hbs_files::digest(document.as_bytes())
}

#[cfg(test)]
mod tests;
