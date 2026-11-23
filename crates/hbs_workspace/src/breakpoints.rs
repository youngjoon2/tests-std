//! Source identity is the editor buffer's line identity. A run receives only
//! positions resolved for its saved input, analysis revision and selection.
use crate::{AnalysisKey, DocumentAnalysis, DocumentId, DocumentSnapshot, RunInputs};
use hbs_debug::{
    BlockHead, Breakpoint, Breakpoints, DebugDocument, HeadOf, LineMapping, NotSettable, Resolution,
};
use hbs_schema::{ScopeSeg, StepRef};
use hbs_script::{Node, NodeKind, Script};
use hbs_text::{LineId, Revision, TextDocument};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BreakpointChange {
    pub document: DocumentId,
    pub revision: Revision,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BreakpointError {
    UnknownDocument,
    NotTest,
    Stale,
    NoLine,
    Limit,
    NoPlan,
    Resolution(hbs_debug::DebugError),
}
impl std::fmt::Display for BreakpointError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotTest => f.write_str("테스트 파일이 아님"),
            Self::UnknownDocument => f.write_str("열린 문서 없음"),
            Self::Stale => f.write_str("문서 또는 분석 판이 바뀜"),
            Self::NoLine => f.write_str("줄 없음"),
            Self::Limit => f.write_str("중단점 한도를 넘음"),
            Self::NoPlan => f.write_str("실행 가능한 계획 없음"),
            Self::Resolution(error) => write!(f, "중단점 해석 오류 · {error:?}"),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BreakpointTarget {
    Pending,
    Here,
    Moved { row: usize },
    Unavailable(NotSettable),
    Cleanup,
    Lost,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BreakpointRow {
    pub entry: Breakpoint,
    pub row: Option<usize>,
    pub target: BreakpointTarget,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceBreakpoints {
    pub key: AnalysisKey,
    pub selection: hbs_plan::Selection,
    pub entries: Arc<Breakpoints>,
    pub rows: Arc<[BreakpointRow]>,
    pub steps: Arc<[StepRef]>,
}

fn heads(script: &Script) -> Vec<BlockHead> {
    fn head(node: &Node, test: Option<u32>) -> Option<BlockHead> {
        let of = match (&node.kind, test) {
            (NodeKind::Setup, None) => HeadOf::FileSetup,
            (NodeKind::Teardown, None) => HeadOf::FileTeardown,
            (NodeKind::Setup, Some(test)) => HeadOf::TestSetup { test },
            (NodeKind::Teardown, Some(test)) => HeadOf::TestTeardown { test },
            _ => return None,
        };
        Some(BlockHead {
            line: node.line,
            of,
        })
    }
    let mut result = Vec::new();
    let mut ordinal = 0;
    for node in &script.nodes {
        if matches!(node.kind, NodeKind::Test(_)) {
            ordinal += 1;
            result.extend(node.children.iter().filter_map(|n| head(n, Some(ordinal))));
        } else if let Some(h) = head(node, None) {
            result.push(h);
        }
    }
    result
}

/// Resolve on the background executor. The caller compares the returned key,
/// selection and set with its current values before using the result.
pub fn resolve_source_breakpoints(
    doc: &DocumentSnapshot,
    analysis: &DocumentAnalysis,
    saved: &RunInputs,
    entries: Arc<Breakpoints>,
    selection: hbs_plan::Selection,
) -> Result<SourceBreakpoints, BreakpointError> {
    if saved.key != analysis.key
        || doc.id != analysis.key.document
        || doc.revision != analysis.key.revision
        || doc.dirty
        || saved.test.path != doc.path
    {
        return Err(BreakpointError::Stale);
    }
    let plan = analysis.plan.as_deref().ok_or(BreakpointError::NoPlan)?;
    if plan.files().first() != Some(&saved.test.digest) {
        return Err(BreakpointError::Stale);
    }
    let script = analysis.script.as_deref().ok_or(BreakpointError::NoPlan)?;
    let selected = hbs_plan::selected_tests(plan, &selection);
    let run = plan
        .clone()
        .into_runnable()
        .map_err(|_| BreakpointError::NoPlan)?
        .with_selected(selected)
        .map_err(|_| BreakpointError::NoPlan)?;
    let resolved = hbs_debug::resolve_breakpoints(
        &run,
        &DebugDocument {
            file: 0,
            breakpoints: &entries,
            heads: &heads(script),
        },
    )
    .map_err(BreakpointError::Resolution)?;
    let physical: HashMap<_, _> = doc
        .text
        .lines()
        .iter()
        .enumerate()
        .map(|(i, l)| (l.id, i))
        .collect();
    let mut steps = Vec::new();
    let mut seen = HashSet::new();
    let mut rows = Vec::new();
    for (entry, resolution) in resolved {
        let row = match entry {
            Breakpoint::Set(line) => physical.get(&line).copied(),
            Breakpoint::Lost(_) => None,
        };
        let target = match (row, resolution) {
            (None, _) | (_, Resolution::Lost) => BreakpointTarget::Lost,
            (_, Resolution::NotSettable(reason)) => BreakpointTarget::Unavailable(reason),
            (_, r @ (Resolution::At { .. } | Resolution::Moved { .. })) => {
                let (nodes, target) = match r {
                    Resolution::At { nodes } => (nodes, BreakpointTarget::Here),
                    Resolution::Moved { to, nodes } => (
                        nodes,
                        BreakpointTarget::Moved {
                            row: *physical.get(&to).ok_or(BreakpointError::Stale)?,
                        },
                    ),
                    _ => unreachable!("only resolved node locations reach this arm"),
                };
                let mut usable = false;
                for node in nodes
                    .iter()
                    .filter(|n| !n.path.contains(&ScopeSeg::Teardown))
                {
                    usable = true;
                    if seen.insert(node.clone()) {
                        if steps.len() >= 4096 {
                            return Err(BreakpointError::Limit);
                        }
                        steps.push(node.clone());
                    }
                }
                if usable {
                    target
                } else {
                    BreakpointTarget::Cleanup
                }
            }
        };
        rows.push(BreakpointRow { entry, row, target });
    }
    Ok(SourceBreakpoints {
        key: analysis.key,
        selection,
        entries,
        rows: rows.into(),
        steps: steps.into(),
    })
}

// A surviving ID with identical bytes precedes a content match. A repeated
// spelling alone cannot identify an old line. Ignore the BOM and line ending.
pub(crate) fn reload_marks(
    old: &TextDocument,
    new: &TextDocument,
    marks: &Arc<Breakpoints>,
) -> Arc<Breakpoints> {
    if !marks
        .entries()
        .iter()
        .any(|b| matches!(b, Breakpoint::Set(_)))
    {
        return marks.clone();
    }
    fn index(doc: &TextDocument) -> (HashMap<LineId, &str>, HashMap<&str, Option<LineId>>) {
        let mut ids = HashMap::new();
        let mut unique = HashMap::new();
        for line in doc.lines() {
            let text = &doc.as_str()[line.content.start..line.content.end];
            ids.insert(line.id, text);
            unique
                .entry(text)
                .and_modify(|id| *id = None)
                .or_insert(Some(line.id));
        }
        (ids, unique)
    }
    let (before, old_unique) = index(old);
    let (after, new_unique) = index(new);
    let links = marks
        .entries()
        .iter()
        .filter_map(|entry| {
            let Breakpoint::Set(id) = entry else {
                return None;
            };
            let mapped = before.get(id).and_then(|content| {
                if after.get(id) == Some(content) {
                    Some(*id)
                } else if old_unique.get(content) == Some(&Some(*id)) {
                    new_unique.get(content).copied().flatten()
                } else {
                    None
                }
            });
            Some((*id, mapped))
        })
        .collect();
    match hbs_debug::reattach(marks, &LineMapping { links }) {
        Ok(set) => Arc::new(set),
        Err(error) => unreachable!("Breakpoints contains each Set id once: {error:?}"),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveLineChanged;

/// A byte digest, physical line and saved revision must all correspond to the
/// engine position before a view can show it on this document.
pub fn live_source_row(doc: &DocumentSnapshot, step: &StepRef) -> Option<usize> {
    let row = usize::try_from(step.line.checked_sub(1)?).ok()?;
    (!doc.dirty
        && row < doc.text.lines().len()
        && hbs_files::digest(doc.text.as_bytes()) == step.input)
        .then_some(row)
}
