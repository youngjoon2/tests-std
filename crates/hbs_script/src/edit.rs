//! What a tool may do to a document through this crate: the lines that move with a node,
//! structure edits, quick fixes and the standard form (contract 22, design 6.3 and 6.10).
//!
//! Every function here returns patches for the snapshot it was given and applies nothing.
//! The bodies are the stage stub (plan C-1); the package S2-N4b fills them by the rules of
//! `hbs_script.md` 22 to 25.

use hbs_schema::{Diagnostic, Name, TypeName};
use hbs_text::{ByteRange, LineId, Patch, TextDocument};

use crate::node::Script;

/// The lines that move with a node: the comment lines attached above it, the node's line and
/// the lines of its subtree, as the first and the last of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    pub first: LineId,
    pub last: LineId,
}

/// The lines that move with the node of line `node` (`hbs_script.md` 22).
///
/// Stage stub (plan C-1): `Err(EditRefusal::NotInThisStage)`.
pub fn block_of(
    document: &TextDocument,
    script: &Script,
    node: LineId,
) -> Result<Block, EditRefusal> {
    let _ = (document, script, node);
    Err(EditRefusal::NotInThisStage)
}

/// One structure edit (design 6.10).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditOp {
    /// The bytes of one token become `text`.
    ReplaceToken { range: ByteRange, text: String },
    /// ` name=value` after the last code token of the line, before the space run of a
    /// trailing comment.
    AddArgument {
        line: LineId,
        name: Name,
        value: String,
    },
    /// One new line under `parent`: `text` without indentation and line ending.
    InsertChild {
        parent: LineId,
        at: ChildPlace,
        text: String,
    },
    /// `uses TYPE ROLE` after the last `uses` or `import` line, or at the top of the file.
    InsertUses { type_name: TypeName, role: Name },
    /// The block of the node goes away.
    RemoveBlock { node: LineId },
    /// The block of the node moves under `parent` (`None`: the file), before the child
    /// `before` (`None`: as the last child).
    MoveBlock {
        node: LineId,
        parent: Option<LineId>,
        before: Option<LineId>,
    },
}

/// Where among the children of a line a new line goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChildPlace {
    First,
    Last,
    Before(LineId),
    After(LineId),
}

/// The patches of one edit, with what the edit does to lines that it does not rewrite. Line
/// ids are those of the snapshot the edit was planned on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditPlan {
    pub patches: Vec<Patch>,
    /// Lines whose owning node changed because of the edit.
    pub reparented: Vec<LineId>,
    /// Moved lines of which only the leading spaces changed.
    pub reindented: Vec<LineId>,
}

/// Why an edit was refused. A refused edit has no patch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditRefusal {
    /// A line id that is not a line of the snapshot.
    UnknownLine,
    /// A line that is blank or a comment where a node was asked for.
    NotANode,
    /// The grammar does not take the line at that place.
    PlaceNotAllowed,
    /// The edit touches a broken line, a line of a later form, or a line under one.
    BrokenContext,
    /// A text that is not exactly one line.
    NotOneLine,
    /// Stage stub (plan C-1).
    NotInThisStage,
}

/// The patches of one structure edit (`hbs_script.md` 23).
///
/// Stage stub (plan C-1): `Err(EditRefusal::NotInThisStage)`.
pub fn edit(
    document: &TextDocument,
    script: &Script,
    op: &EditOp,
) -> Result<EditPlan, EditRefusal> {
    let _ = (document, script, op);
    Err(EditRefusal::NotInThisStage)
}

/// Why a diagnostic has no fix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixRefusal {
    /// The kind has no fix, or the fix does not apply to these bytes.
    NoFix,
    /// The diagnostic is not one of this script of this document.
    NotOfThisDocument,
    /// Stage stub (plan C-1).
    NotInThisStage,
}

/// The one fix of a diagnostic of this crate, as patches (`hbs_script.md` 24).
///
/// Stage stub (plan C-1): `Err(FixRefusal::NotInThisStage)`.
pub fn quick_fix(
    document: &TextDocument,
    script: &Script,
    diagnostic: &Diagnostic,
) -> Result<Vec<Patch>, FixRefusal> {
    let _ = (document, script, diagnostic);
    Err(FixRefusal::NotInThisStage)
}

/// Why a document was not put into the standard form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatRefusal {
    /// The script has an error of layer `syntax` or `structure`. Nothing is changed.
    HasErrors,
    /// Stage stub (plan C-1).
    NotInThisStage,
}

/// The patches that put the document into the standard form of design 6.3
/// (`hbs_script.md` 25).
///
/// Stage stub (plan C-1): `Err(FormatRefusal::NotInThisStage)`.
pub fn format(document: &TextDocument, script: &Script) -> Result<Vec<Patch>, FormatRefusal> {
    let _ = (document, script);
    Err(FormatRefusal::NotInThisStage)
}
