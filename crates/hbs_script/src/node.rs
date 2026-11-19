//! What a parsed `.hbt` document is: nodes, one per line that is neither blank nor a comment.

use hbs_schema::{Decimal, Diagnostic, Name, Spanned};
use hbs_text::{ByteRange, LineId};

use crate::condition::Condition;

/// A parsed document. The bytes stay in the `TextDocument` it was parsed from; every range
/// here is a range of that snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Script {
    /// The lines at file level, in line order. Lines under a line are its `children`.
    pub nodes: Vec<Node>,
    /// The findings, sorted by the start of their range.
    pub diagnostics: Vec<Diagnostic>,
    /// The number of spaces of one level of indentation, when a line of the file sets it.
    pub indent_unit: Option<usize>,
}

/// One line of the document that is neither blank nor only a comment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub line: LineId,
    /// The line without its indentation, its trailing comment and its line ending.
    pub range: ByteRange,
    pub kind: NodeKind,
    /// The lines under this line, in line order.
    pub children: Vec<Node>,
}

/// What a line is.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeKind {
    /// `hbt N`: the number as written.
    Version(Spanned<u32>),
    Uses(Uses),
    /// `test TITLE`: the title, to the end of the line.
    Test(Spanned<String>),
    /// `about TEXT`: the text, to the end of the line.
    About(Spanned<String>),
    Setup,
    Teardown,
    Action(Action),
    Within(Within),
    Expect(Condition),
    Always(Condition),
    /// `wait D`: the duration as written.
    Wait(Spanned<ValueExpr>),
    /// Valid HBT 1 outside the stage-1 subset. The line has one diagnostic.
    Unsupported(UnsupportedKind),
    /// A line that is not HBT 1. The line has one diagnostic; the lines broken by a tab in
    /// their indentation share the one such diagnostic of the file.
    Broken,
    /// A line under an `Unsupported` or `Broken` line. It has no diagnostic of its own.
    Uninterpreted,
}

/// Which part of HBT 1 outside the subset a line is.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnsupportedKind {
    /// A line that starts with a head keyword of a later contract.
    Keyword(Keyword),
    /// A child line `NAME=value` under an action.
    ArgumentLine,
    /// `ROLE.VENDOR.VERB ..`.
    VendorAction,
    /// A line that starts as a stage-1 form and continues as a later one.
    Form,
}

/// The keywords that can start a line (design 6.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keyword {
    Hbt,
    Uses,
    Import,
    Group,
    Param,
    Test,
    About,
    Id,
    Tags,
    Duts,
    Needs,
    On,
    Watch,
    Setup,
    Teardown,
    Step,
    Within,
    Expect,
    Always,
    Never,
    Wait,
    Let,
    Call,
    Start,
    Stop,
    Attach,
    Repeat,
    For,
    In,
}

/// `uses TYPE ROLE [needs GROUP..]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Uses {
    pub type_name: Spanned<Name>,
    pub role: Spanned<Name>,
    pub needs: Vec<Spanned<Name>>,
}

/// `ROLE.VERB [value] [NAME=value ..]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    pub role: Spanned<Name>,
    pub verb: Spanned<Name>,
    /// The one unnamed value before the named ones, when the line has one.
    pub primary: Option<Spanned<ValueExpr>>,
    pub args: Vec<Argument>,
}

/// `NAME=value`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Argument {
    pub name: Spanned<Name>,
    pub value: Spanned<ValueExpr>,
}

/// A value as the text gives it. The unit of a quantity is the word as written: it is not
/// looked up here.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueExpr {
    Number(Decimal),
    Quantity {
        number: Decimal,
        unit: Spanned<String>,
    },
    Word(Name),
    /// A value form of a later contract. The range of the value holds its text.
    Unsupported,
}

/// `within D [.. D] [full]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Within {
    /// The first duration of `within D .. T`.
    pub delay: Option<Spanned<ValueExpr>>,
    pub length: Spanned<ValueExpr>,
    /// The range of the word `full`, when the line has it.
    pub full: Option<ByteRange>,
}
