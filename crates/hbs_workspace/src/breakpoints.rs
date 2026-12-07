//! Source identity is the editor buffer's line identity. A run receives only
//! positions resolved for its saved input, analysis revision and selection.
pub(crate) mod kept;
mod list;
use crate::{AnalysisKey, DocumentAnalysis, DocumentId, DocumentSnapshot, RunInputs};
use hbs_debug::{
    BlockHead, Breakpoint, Breakpoints, DebugDocument, HeadOf, LineMapping, NotSettable, Resolution,
};
use hbs_schema::{ScopeSeg, StepRef};
use hbs_script::{Node, NodeKind, Script};
use hbs_text::{LineId, Revision, TextDocument};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::Arc,
};

pub use kept::{KeptBreakpoint, KeptBreakpointsChanged, KeptFile};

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
impl BreakpointError {
    /// As the reason inside an availability label. Every arm of the message begins with a
    /// product-owned word; file names and backend detail follow that word unchanged.
    pub fn unavailable_reason_in(&self, lang: crate::Language) -> String {
        let mut reason = self.message_in(lang);
        if lang == crate::Language::English
            && let Some(initial) = reason.get_mut(..1)
        {
            initial.make_ascii_lowercase();
        }
        reason
    }

    pub fn message_in(&self, lang: crate::Language) -> String {
        match self {
            Self::NotTest => lang.label("Not a test file", "테스트 파일이 아님").into(),
            Self::UnknownDocument => lang.label("No open document", "열린 문서 없음").into(),
            Self::Stale => lang
                .label(
                    "Document or analysis revision changed",
                    "문서 또는 분석 판이 바뀜",
                )
                .into(),
            Self::NoLine => lang.label("Line missing", "줄 없음").into(),
            Self::Limit => lang
                .label("Breakpoint limit exceeded", "중단점 한도를 넘음")
                .into(),
            Self::NoPlan => lang
                .label("No runnable plan", "실행 가능한 계획 없음")
                .into(),
            Self::Resolution(error) => match error {
                hbs_debug::DebugError::NoSuchFile { file } => {
                    hbs_schema::human_format!(
                        lang,
                        "File outside the plan · {file}",
                        "계획에 없는 파일 · {file}"
                    )
                }
                hbs_debug::DebugError::FileTwice { file } => hbs_schema::human_format!(
                    lang,
                    "Duplicate file · {file}",
                    "중복된 파일 · {file}"
                ),
                hbs_debug::DebugError::LineTwice { .. } => lang
                    .label(
                        "Duplicate breakpoint on the same line",
                        "같은 줄에 중단점이 겹침",
                    )
                    .into(),
                hbs_debug::DebugError::UnknownNode { node } => {
                    hbs_schema::human_format!(
                        lang,
                        "Unknown plan node · line {}",
                        "이 버전이 모르는 계획 노드 · {}줄",
                        node.line
                    )
                }
            },
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BreakpointTarget {
    Pending,
    Here,
    Moved {
        row: usize,
    },
    Unavailable(NotSettable),
    Cleanup,
    Lost,
    /// Turned off by the person: kept and never resolved, it stops nowhere (`중단점 꺼 둠`,
    /// contract change UXR-C4, package UXR-W3M).
    Off,
    /// Kept for a file that is not open, on, and standing on its kept line by the strict rule
    /// (package UXR-W3M): it is resolved against the plan only when a run uses it, so no word
    /// says where it stops.
    Kept,
}
impl BreakpointTarget {
    pub fn reason_in(&self, lang: crate::Language) -> Option<&'static str> {
        match self {
            Self::Pending => {
                Some(hbs_schema::language::StatusWord::BreakpointAwaitingConfirmation.text(lang))
            }
            Self::Cleanup => {
                Some(hbs_schema::language::StatusWord::CannotPauseOnATeardownLine.text(lang))
            }
            Self::Lost => Some(hbs_schema::language::StatusWord::BreakpointLocationLost.text(lang)),
            Self::Off => Some(hbs_schema::language::StatusWord::BreakpointOff.text(lang)),
            Self::Unavailable(why) => Some(match why {
                NotSettable::NotInPlan => {
                    hbs_schema::language::StatusWord::LineOutsideThePlan.text(lang)
                }
                NotSettable::NotSelected => {
                    hbs_schema::language::StatusWord::OutsideSelectedRunScope.text(lang)
                }
                NotSettable::Watch => {
                    hbs_schema::language::StatusWord::ObserverDeclaration.text(lang)
                }
                NotSettable::EmptyBlock => {
                    hbs_schema::language::StatusWord::BlockHasNoExecutableLine.text(lang)
                }
            }),
            Self::Here | Self::Moved { .. } | Self::Kept => None,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BreakpointRow {
    pub entry: Breakpoint,
    pub row: Option<usize>,
    pub target: BreakpointTarget,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceBreakpoints {
    pub revision: Revision,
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
    if doc.id != analysis.key.document || saved.test.path != doc.path {
        return Err(BreakpointError::Stale);
    }
    resolve_file(doc, analysis, saved, 0, entries, selection)
}
fn resolve_file(
    doc: &DocumentSnapshot,
    analysis: &DocumentAnalysis,
    saved: &RunInputs,
    file: u32,
    entries: Arc<Breakpoints>,
    selection: hbs_plan::Selection,
) -> Result<SourceBreakpoints, BreakpointError> {
    let plan = analysis.plan.as_deref().ok_or(BreakpointError::NoPlan)?;
    if saved.key != analysis.key
        || doc.dirty
        || (file == 0 && doc.revision != analysis.key.revision)
        || plan.files().get(file as usize) != Some(&hbs_files::digest(doc.text.as_bytes()))
    {
        return Err(BreakpointError::Stale);
    }
    // Imported sources were parsed from their saved bytes by close_imports. Translate
    // stable editor IDs by physical row only after verifying those very bytes.
    let imported;
    let parsed;
    let translated;
    let (basis, script, marks) = if file == 0 {
        (
            doc.text.as_ref(),
            analysis.script.as_deref().ok_or(BreakpointError::NoPlan)?,
            entries.as_ref(),
        )
    } else {
        imported = TextDocument::parse(doc.text.as_bytes()).map_err(|_| BreakpointError::Stale)?;
        parsed = hbs_script::parse(&imported);
        let links = doc
            .text
            .lines()
            .iter()
            .zip(imported.lines())
            .map(|(old, new)| (old.id, Some(new.id)))
            .collect();
        translated = hbs_debug::reattach(&entries, &LineMapping { links })
            .map_err(BreakpointError::Resolution)?;
        (&imported, &parsed, &translated)
    };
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
            file,
            breakpoints: marks,
            heads: &heads(script),
        },
    )
    .map_err(BreakpointError::Resolution)?;
    let physical: HashMap<_, _> = basis
        .lines()
        .iter()
        .enumerate()
        .map(|(i, l)| (l.id, i))
        .collect();
    let mut steps = Vec::new();
    let mut seen = HashSet::new();
    let mut rows = Vec::new();
    for (&entry, (mapped, resolution)) in entries.entries().iter().zip(resolved) {
        let row = match mapped {
            Breakpoint::Set(line) | Breakpoint::Off(line) => physical.get(&line).copied(),
            Breakpoint::Lost(_) => None,
        };
        let target = match (row, resolution) {
            (None, _) | (_, Resolution::Lost) => BreakpointTarget::Lost,
            (_, Resolution::Off) => BreakpointTarget::Off,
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
        revision: doc.revision,
        key: analysis.key,
        selection,
        entries,
        rows: rows.into(),
        steps: steps.into(),
    })
}

/// One immutable debug run basis. Each source is matched by its canonical file and
/// its bytes are checked on the background executor before acquiring any engine positions.
#[derive(Clone)]
pub struct BreakpointBasis {
    pub analysis: Arc<DocumentAnalysis>,
    pub saved: Arc<RunInputs>,
    pub selection: hbs_plan::Selection,
}
pub struct MarkedSource {
    file: u32,
    document: Arc<DocumentSnapshot>,
    marks: Arc<Breakpoints>,
}
/// An input file of the run whose document is not open: its plan file number, its canonical
/// path and its kept breakpoints that are on (package UXR-W3M, `ux.md` 7.2 「닫힌 파일의
/// 중단점」).
struct KeptSource {
    file: u32,
    path: PathBuf,
    kept: Vec<KeptBreakpoint>,
}
/// What a debug run's breakpoints are made from, taken on the foreground
/// ([`BreakpointBasis::capture`]): the open documents of its input files, the kept breakpoints
/// of the input files that are not open, and the version of the kept breakpoints.
pub struct CapturedBreakpoints {
    open: Vec<MarkedSource>,
    closed: Vec<KeptSource>,
    kept: u64,
    /// The breakpoints of the open input documents that are on but stand on no line: a lost
    /// entry of a set, or a kept one that did not reattach.
    lost: usize,
}
#[derive(Clone)]
pub struct RunBreakpoints {
    pub basis: Arc<BreakpointBasis>,
    pub sources: HashMap<DocumentId, Arc<SourceBreakpoints>>,
    pub steps: Vec<StepRef>,
    /// The version of the kept breakpoints the steps were made from
    /// (`Documents::kept_version`).
    pub kept: u64,
    /// The breakpoints of the run's input files that are on and stand on no line, so stop
    /// nowhere: the start says how many (`ux.md` 7.2, `위치를 잃은 중단점 {n}개는 멈추지 않음`).
    pub lost: usize,
}
impl BreakpointBasis {
    fn file_index(&self, docs: &crate::Documents, id: DocumentId) -> Option<u32> {
        if id == self.analysis.key.document {
            return Some(0);
        }
        let path = docs.file(id)?;
        self.saved
            .script_paths
            .iter()
            .position(|p| p.as_deref() == Some(path))
            .and_then(|i| u32::try_from(i).ok())
    }
    pub fn participates(&self, docs: &crate::Documents, id: DocumentId) -> bool {
        self.file_index(docs, id).is_some()
    }
    pub fn capture(&self, docs: &crate::Documents) -> CapturedBreakpoints {
        let mut lost = 0;
        let open = docs
            .ids()
            .into_iter()
            .filter_map(|id| {
                let file = self.file_index(docs, id)?;
                let marks = docs.breakpoints(id)?;
                lost += marks
                    .entries()
                    .iter()
                    .filter(|entry| matches!(entry, Breakpoint::Lost(_)))
                    .count();
                if let Some(kept) = docs.file(id).and_then(|path| docs.kept.get(path)) {
                    lost += kept.iter().filter(|kept| kept.on).count();
                }
                if file != 0 && marks.entries().is_empty() {
                    return None;
                }
                Some(MarkedSource {
                    file,
                    document: docs.snapshot(id)?,
                    marks,
                })
            })
            .collect();
        let closed = self
            .saved
            .script_paths
            .iter()
            .enumerate()
            .skip(1)
            .filter_map(|(at, path)| {
                let path = path.as_deref()?;
                if docs.document_at(path).is_some() {
                    return None;
                }
                let kept: Vec<KeptBreakpoint> = docs
                    .kept
                    .get(path)?
                    .iter()
                    .filter(|kept| kept.on)
                    .cloned()
                    .collect();
                let file = u32::try_from(at).ok()?;
                (!kept.is_empty()).then(|| KeptSource {
                    file,
                    path: path.to_path_buf(),
                    kept,
                })
            })
            .collect();
        CapturedBreakpoints {
            open,
            closed,
            kept: docs.kept_version(),
            lost,
        }
    }
    /// Blocking: resolves what [`BreakpointBasis::capture`] took against the run's plan; the
    /// files of the kept breakpoints are read here. Run it on the background executor.
    pub fn resolve(
        self: Arc<Self>,
        captured: CapturedBreakpoints,
    ) -> Result<RunBreakpoints, BreakpointError> {
        let mut steps = Vec::new();
        let mut seen = HashSet::new();
        let mut rows = HashMap::new();
        let mut add = |found: &[StepRef]| -> Result<(), BreakpointError> {
            for step in found {
                if seen.insert(step.clone()) {
                    if steps.len() >= 4096 {
                        return Err(BreakpointError::Limit);
                    }
                    steps.push(step.clone());
                }
            }
            Ok(())
        };
        for s in captured.open {
            let r = resolve_file(
                &s.document,
                &self.analysis,
                &self.saved,
                s.file,
                s.marks,
                self.selection.clone(),
            )?;
            add(&r.steps)?;
            rows.insert(s.document.id, Arc::new(r));
        }
        let mut lost = captured.lost;
        for s in captured.closed {
            let (found, missed) = resolve_kept(&s, &self.analysis, &self.selection)?;
            add(&found)?;
            lost += missed;
        }
        Ok(RunBreakpoints {
            basis: self,
            sources: rows,
            steps,
            kept: captured.kept,
            lost,
        })
    }
}

/// Blocking: the steps the kept breakpoints of a closed input file stop before, and how many of
/// them do not stand in the file (`ux.md` 7.2: they stop nowhere). The file is read now and must
/// be the bytes the plan was made from; otherwise the plan does not hold for it (`Stale`). A
/// file that cannot be read holds none of its kept breakpoints.
fn resolve_kept(
    source: &KeptSource,
    analysis: &DocumentAnalysis,
    selection: &hbs_plan::Selection,
) -> Result<(Vec<StepRef>, usize), BreakpointError> {
    let plan = analysis.plan.as_deref().ok_or(BreakpointError::NoPlan)?;
    let Ok(text) = crate::disk::read_document(&source.path) else {
        return Ok((Vec::new(), source.kept.len()));
    };
    if plan.files().get(source.file as usize) != Some(&hbs_files::digest(text.as_bytes())) {
        return Err(BreakpointError::Stale);
    }
    let mut set = Breakpoints::new();
    let missed = kept::attach(&text, &mut set, source.kept.iter().cloned()).len();
    if set.entries().is_empty() {
        return Ok((Vec::new(), missed));
    }
    let script = hbs_script::parse(&text);
    let run = plan
        .clone()
        .into_runnable()
        .map_err(|_| BreakpointError::NoPlan)?
        .with_selected(hbs_plan::selected_tests(plan, selection))
        .map_err(|_| BreakpointError::NoPlan)?;
    let resolved = hbs_debug::resolve_breakpoints(
        &run,
        &DebugDocument {
            file: source.file,
            breakpoints: &set,
            heads: &heads(&script),
        },
    )
    .map_err(BreakpointError::Resolution)?;
    let steps = resolved
        .into_iter()
        .flat_map(|(_, resolution)| match resolution {
            Resolution::At { nodes } | Resolution::Moved { nodes, .. } => nodes,
            Resolution::NotSettable(_) | Resolution::Lost | Resolution::Off => Vec::new(),
        })
        .filter(|node| !node.path.contains(&ScopeSeg::Teardown))
        .collect();
    Ok((steps, missed))
}

impl RunBreakpoints {
    pub fn current(&self, docs: &crate::Documents) -> bool {
        let current = self.basis.capture(docs);
        current.kept == self.kept
            && current.open.len() == self.sources.len()
            && current.open.iter().all(|s| {
                self.sources.get(&s.document.id).is_some_and(|r| {
                    r.revision == s.document.revision
                        && !s.document.dirty
                        && Arc::ptr_eq(&r.entries, &s.marks)
                })
            })
    }
}

/// The line number and text, in `old`, of each breakpoint of `before` that `after` lost: a
/// `Set` or `Off` entry whose line is a `Lost` entry of `after` (package UXR-W3M). The document
/// keeps them so that a lost breakpoint is kept with them when it closes.
pub(crate) fn newly_lost(
    old: &TextDocument,
    before: &Breakpoints,
    after: &Breakpoints,
) -> Vec<(LineId, KeptBreakpoint)> {
    let on: HashMap<LineId, bool> = before
        .entries()
        .iter()
        .filter_map(|entry| match *entry {
            Breakpoint::Set(line) => Some((line, true)),
            Breakpoint::Off(line) => Some((line, false)),
            Breakpoint::Lost(_) => None,
        })
        .collect();
    if on.is_empty() {
        return Vec::new();
    }
    let rows: HashMap<LineId, usize> = old
        .lines()
        .iter()
        .enumerate()
        .map(|(row, line)| (line.id, row))
        .collect();
    after
        .entries()
        .iter()
        .filter_map(|entry| {
            let Breakpoint::Lost(line) = *entry else {
                return None;
            };
            let on = *on.get(&line)?;
            let row = *rows.get(&line)?;
            Some((
                line,
                KeptBreakpoint {
                    line: u32::try_from(row + 1).ok()?,
                    text: Arc::from(kept::line_text(old, row)?),
                    on,
                },
            ))
        })
        .collect()
} // A surviving ID with identical bytes precedes a content match. A repeated
// spelling alone cannot identify an old line. Ignore the BOM and line ending.
pub(crate) fn reload_marks(
    old: &TextDocument,
    new: &TextDocument,
    marks: &Arc<Breakpoints>,
) -> Arc<Breakpoints> {
    if !marks
        .entries()
        .iter()
        .any(|b| matches!(b, Breakpoint::Set(_) | Breakpoint::Off(_)))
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
            let (Breakpoint::Set(id) | Breakpoint::Off(id)) = entry else {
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
