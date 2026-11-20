//! Completion at a byte offset of a test file (design 5, design 6.10; plan OD-34 (a);
//! description document, section 8).

use hbs_catalog::{CommandId, Registry};
use hbs_text::Patch;

use crate::input::{DutInput, SourceFile};

/// The most candidates one completion gives. The candidates past it are counted in
/// [`Completion::omitted`], never dropped silently and never stood in for by a marker element.
/// The G lane names this constant and defines none of its own (S2-C plan section 8).
pub const COMPLETION_ITEMS_MAX: usize = 200;

/// Where completion is asked and what it binds against.
#[derive(Clone, Copy, Debug)]
pub struct CompletionInput<'a> {
    /// The closure, as [`PlanInput::files`](crate::PlanInput::files) holds it.
    pub files: &'a [SourceFile<'a>],
    /// The file the caret is in, as an index into `files`.
    pub file: usize,
    /// The caret: a byte offset into that file's document.
    pub offset: usize,
    /// The command files of pack groups, as [`PlanInput::pack_groups`](crate::PlanInput::pack_groups).
    pub pack_groups: &'a [(CommandId, usize)],
    pub registry: &'a Registry,
    /// The profile roles, `$dut.` values and `dut.` procedures come from. `None`: only the
    /// roles of the `uses` lines are offered.
    pub dut: Option<DutInput<'a>>,
}

/// What a candidate is.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CandidateKind {
    Keyword,
    Role,
    /// A verb, a reading or a stream of a type.
    Member,
    /// A parameter the line does not write yet.
    Argument,
    Unit,
    /// A word of an enumeration.
    Word,
    /// A `$dut.` value of the profile.
    DutValue,
    /// A group a `call` can name.
    Group,
    Type,
    /// A `$name` of a `let`, a loop variable or a `param`.
    Reference,
    /// The stage stub of [`complete`]: nothing was looked at. The wave package of this crate
    /// removes it.
    NotInThisStage,
}

/// One candidate: what is shown and the patches that apply it as one edit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub label: String,
    pub kind: CandidateKind,
    /// Applied together, ascending by range. A candidate that needs a `uses` line carries the
    /// patch of `hbs_script`'s `InsertUses` too.
    pub patches: Vec<Patch>,
    /// The declaration's help. `None` is "제공 안 됨": no text is made from a name.
    pub help: Option<String>,
}

/// The candidates at one caret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Completion {
    /// In the order of design 5 and of the description document, section 8.
    pub candidates: Vec<Candidate>,
    /// How many candidates past [`COMPLETION_ITEMS_MAX`] were cut. `0`: none was.
    pub omitted: usize,
}

/// The candidates at the caret of `input`. Pure: it reads no clock and no file.
///
/// Stage stub: one candidate of kind [`CandidateKind::NotInThisStage`] with an empty label and
/// no patch, so the stub is visible as a value and never reads as "nothing to offer". The wave
/// package of this crate (S2-N9a) gives the body and closes it against
/// `fixtures::completion_cases()`.
pub fn complete(input: &CompletionInput<'_>) -> Completion {
    let _ = input;
    Completion {
        candidates: vec![Candidate {
            label: String::new(),
            kind: CandidateKind::NotInThisStage,
            patches: Vec::new(),
            help: None,
        }],
        omitted: 0,
    }
}
