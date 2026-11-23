//! Breakpoints: the set the caller keeps, their resolution against a plan, and reattaching them
//! after a document was read again (section 3 of the description document).

use hbs_plan::RunnablePlan;
use hbs_schema::StepRef;
use hbs_text::LineId;

use crate::error::DebugError;

/// One breakpoint of a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Breakpoint {
    /// Set on this line of the document.
    Set(LineId),
    /// Not reattached when the document was read again (`위치 잃음` on the screen). The id is
    /// the line it had before, in the earlier line lineage; it means nothing in the buffer of
    /// now. It stays until the person removes it.
    Lost(LineId),
}

/// The breakpoints of one document, in the order they were put in.
///
/// The caller keeps the set; it outlives replays and runs. All its `Set` lines are lines of one
/// buffer: a [`LineId`] means nothing in another. No line holds two `Set` entries. The order is
/// the order of insertion and never the value of an id (ids have no order).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Breakpoints {
    entries: Vec<Breakpoint>,
}

impl Breakpoints {
    /// An empty set.
    pub fn new() -> Breakpoints {
        Breakpoints::default()
    }

    /// The breakpoints in the order they were put in.
    pub fn entries(&self) -> &[Breakpoint] {
        &self.entries
    }

    /// Whether a `Set` breakpoint is on `line`.
    pub fn contains(&self, line: LineId) -> bool {
        self.entries.contains(&Breakpoint::Set(line))
    }

    /// Puts a breakpoint on `line` at the end of the order and answers `true`. When the line
    /// holds one already, nothing changes and the answer is `false`. A `Lost` entry with the same
    /// id does not count: its id is of another lineage.
    pub fn set(&mut self, line: LineId) -> bool {
        if self.contains(line) {
            return false;
        }
        self.entries.push(Breakpoint::Set(line));
        true
    }

    /// Takes the `Set` breakpoint off `line` and answers `true`; `false` when there is none. The
    /// other entries keep their order. A `Lost` entry is not taken off by its id.
    pub fn clear(&mut self, line: LineId) -> bool {
        let before = self.entries.len();
        self.entries.retain(|entry| *entry != Breakpoint::Set(line));
        self.entries.len() != before
    }

    /// Takes off the entry at `at` in [`entries`](Breakpoints::entries) and gives it back; `None`
    /// and no change when there is no such entry. A lost breakpoint goes away only this way.
    pub fn remove(&mut self, at: usize) -> Option<Breakpoint> {
        if at < self.entries.len() {
            Some(self.entries.remove(at))
        } else {
            None
        }
    }
}

/// Which block a `setup` or `teardown` line heads. The plan holds the nodes of such a block but
/// not the line of its head, so the caller, which holds the script, names it (section 3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HeadOf {
    /// The file `setup` of the document's file.
    FileSetup,
    /// The file `teardown` of the document's file.
    FileTeardown,
    /// The `setup` of the test with this 1-based ordinal in the file (`ScopeSeg::Test`).
    TestSetup { test: u32 },
    /// The `teardown` of the test with this 1-based ordinal in the file.
    TestTeardown { test: u32 },
}

/// A `setup` or `teardown` line of a document and the block it heads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlockHead {
    pub line: LineId,
    pub of: HeadOf,
}

/// One document of a plan as the caller holds it: the plan file it is (its number in
/// `Plan::files`), its breakpoints, and the block heads the plan holds without their line.
#[derive(Clone, Copy, Debug)]
pub struct DebugDocument<'a> {
    pub file: u32,
    pub breakpoints: &'a Breakpoints,
    pub heads: &'a [BlockHead],
}

/// What a breakpoint is against a plan (section 3.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolution {
    /// It stops before the nodes of its own line: their step references in plan form, one per
    /// place the line is expanded at (a group line called from two `call` lines has two).
    At { nodes: Vec<StepRef> },
    /// Its line holds no node to stop before; it stops before the nodes of line `to` of the same
    /// document instead, and the screen shows that it moved.
    Moved { to: LineId, nodes: Vec<StepRef> },
    /// It cannot be set on this line, for this reason.
    NotSettable(NotSettable),
    /// A lost breakpoint ([`Breakpoint::Lost`]): it has no line in the document of now.
    Lost,
}

spelled! {
    /// Why a breakpoint cannot be set on its line. A code spelling, never a screen word (the
    /// words are stage 5's, `ux.md` section 3).
    pub enum NotSettable {
        /// The plan holds no node of this line and no window, judging line or test of it, and the
        /// caller named no block head on it: a comment, a blank line, a declaration line, a line
        /// of a group nothing calls, a line of a skipped test.
        NotInPlan => "not-in-plan",
        /// The plan holds the line, but only in tests the run did not select (or in the file
        /// setup or teardown of a file without a selected test): the run never gets there.
        NotSelected => "not-selected",
        /// A test watch is not an execution place.
        Watch => "watch",
        /// The block has no place node to stop before.
        EmptyBlock => "empty-block",
    }
}

/// Resolves every breakpoint of `document` against `plan`, in the order of
/// [`Breakpoints::entries`] (section 3.2 of the description document).
///
pub fn resolve_breakpoints(
    plan: &RunnablePlan,
    document: &DebugDocument<'_>,
) -> Result<Vec<(Breakpoint, Resolution)>, DebugError> {
    crate::position::validate_file(plan, document.file)?;
    let index = crate::index::Index::new(plan)?;
    Ok(resolve(&index, document))
}

pub(crate) fn resolve(
    index: &crate::index::Index,
    document: &DebugDocument<'_>,
) -> Vec<(Breakpoint, Resolution)> {
    document
        .breakpoints
        .entries
        .iter()
        .map(|&entry| {
            let resolution = match entry {
                Breakpoint::Lost(_) => Resolution::Lost,
                Breakpoint::Set(line) => index.resolve(
                    document.file,
                    line,
                    document
                        .heads
                        .iter()
                        .find(|head| head.line == line)
                        .map(|head| head.of),
                ),
            };
            (entry, resolution)
        })
        .collect()
}

/// How the lines of a document before it was read again go to the lines after: for an old
/// line, the new line, or `None` when it has none. The caller builds it, from
/// `hbs_text::compare_lines` or otherwise; this crate never compares lines (section 3.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineMapping {
    pub links: Vec<(LineId, Option<LineId>)>,
}

/// The breakpoints of the document after it was read again: every entry in its order, a `Set`
/// line that the mapping takes to a new line on that line, any other `Set` line `Lost` with its
/// old id, a `Lost` entry as it was (section 3.3 of the description document).
///
pub fn reattach(
    breakpoints: &Breakpoints,
    mapping: &LineMapping,
) -> Result<Breakpoints, DebugError> {
    let mut links = std::collections::HashMap::new();
    for &(old, new) in &mapping.links {
        if links.insert(old, new).is_some() {
            return Err(DebugError::LineTwice { line: old });
        }
    }
    let mut result = Breakpoints::new();
    for &entry in &breakpoints.entries {
        match entry {
            Breakpoint::Set(old) => match links.get(&old).copied().flatten() {
                Some(new) => {
                    result.set(new);
                }
                None => result.entries.push(Breakpoint::Lost(old)),
            },
            Breakpoint::Lost(_) => result.entries.push(entry),
        }
    }
    Ok(result)
}
