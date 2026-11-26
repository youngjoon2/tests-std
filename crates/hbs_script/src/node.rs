//! What a parsed `.hbt` document is: nodes, one per line that is neither blank nor a comment.

use hbs_schema::{Decimal, Diagnostic, Name, Spanned, TypeName};
use hbs_text::{ByteRange, LineId};

use crate::condition::{Condition, Operand};

/// The deepest a line may stand: a line whose depth (0 at file level) is `MAX_DEPTH` or more
/// is a broken line with the finding `depth-limit`, and the lines under it are not read
/// (contract 22, `hbs_script.md` 17.10).
///
/// Every function of this crate that walks the tree recurses once per level, and so do the
/// derived `Clone`, `PartialEq`, `Debug` and `Drop` of [`Node`]; a document is outside input,
/// so its depth must not decide how deep the stack goes (quality rules ER-5, RS-5). The
/// deepest line a test needs is about depth 12: file, test, step, a few nested loops, an
/// action, its window and the judging line under it. Sixteen leaves room above that and
/// keeps every walk a small, fixed number of frames.
pub const MAX_DEPTH: usize = 16;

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
    /// `expect C [for D]`.
    Expect(Judge),
    /// `always C [for D]`. A hold on this line is the finding `hold-not-allowed`.
    Always(Judge),
    /// `wait D`: the duration as written.
    Wait(Spanned<ValueExpr>),
    /// A line that is not HBT 1, or a line in a place that does not take it. The line has one
    /// diagnostic; the lines broken by a tab in their indentation share the one such
    /// diagnostic of the file.
    Broken,
    /// A line under a `Broken` line. It has no diagnostic of its own.
    Uninterpreted,
    /// `import 'PATH'`: the path with `''` read as one quote; the range is the quoted token.
    Import(Spanned<String>),
    /// `group NAME`.
    Group(Spanned<Name>),
    /// `param NAME TYPE [in LOW .. HIGH] [= VALUE]`.
    Param(Param),
    /// `id NAME`.
    Id(Spanned<Name>),
    /// `tags NAME..`: one name or more.
    Tags(Vec<Spanned<Name>>),
    /// `duts NAME..`: one name or more.
    Duts(Vec<Spanned<Name>>),
    /// `needs FEATURE..` in a test head: one name or more.
    Needs(Vec<Spanned<Name>>),
    /// `on fail stop` or `on fail continue`: the range is the last word.
    OnFail(Spanned<OnFail>),
    /// `watch always C` or `watch never C`.
    Watch {
        mode: Spanned<WatchMode>,
        condition: Condition,
    },
    /// `step [TITLE]`: the title, to the end of the line, when the line has one.
    Step(Option<Spanned<String>>),
    /// `never C [for D]`. A hold on this line is the finding `hold-not-allowed`.
    Never(Judge),
    /// `wait until C timeout D`.
    WaitUntil {
        condition: Condition,
        timeout: Spanned<ValueExpr>,
    },
    /// `let NAME = SOURCE`.
    Let {
        name: Spanned<Name>,
        source: Operand,
    },
    Call(Call),
    Start(Start),
    /// `stop NAME`.
    Stop(Spanned<Name>),
    /// `attach NAME`.
    Attach(Spanned<Name>),
    /// `repeat COUNT`.
    Repeat(Spanned<ValueExpr>),
    /// `for each NAME [in VALUES]`: the values of the head line only; `in` lines under it
    /// are children.
    ForEach {
        variable: Spanned<Name>,
        values: Vec<Spanned<ValueExpr>>,
    },
    /// `in VALUES` under a `for each` line.
    In(Vec<Spanned<ValueExpr>>),
    /// `NAME=value [NAME=value ..]` under an action, `call` or `start` line: one argument or
    /// more.
    ArgumentLine(Vec<Argument>),
    /// `ask VALUE`: a question a person answers yes or no, a judging line (design 6.6). The
    /// value as written: a `"..."` text or a `$` reference; that it is a text is the plan's
    /// question, as for a text argument.
    Ask(Spanned<ValueExpr>),
    /// `operator VALUE`: an instruction a person confirms before the next line runs (design
    /// 6.6). Not a judging line. The value as `Ask` has it.
    Operator(Spanned<ValueExpr>),
}

/// The two head keywords of the person lines, `ask` and `operator` (design 6.2, package
/// FX-ASK1): [`Keyword::Ask`] and [`Keyword::Operator`] by another name. Since FX-ASK2 the two
/// are among [`Keyword`] (the completion's and the catalogue's keyword entries, the author
/// forms); this pair stays for the planner's matches on the person lines (`hbs_plan`), and
/// names the same words ([`PersonKeyword::keyword`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PersonKeyword {
    Ask,
    Operator,
}

impl PersonKeyword {
    /// The word as design 6.2 writes it.
    pub fn as_str(&self) -> &'static str {
        self.keyword().as_str()
    }

    /// The head keyword of this person line.
    pub fn keyword(self) -> Keyword {
        match self {
            PersonKeyword::Ask => Keyword::Ask,
            PersonKeyword::Operator => Keyword::Operator,
        }
    }
}

/// The keywords that can start a line (design 6.2), in its order: the 29 of the first stages and
/// the two of the person lines (FX-ASK2).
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
    /// `ask "<question>"`: a judging line a person answers yes or no (design 6.6).
    Ask,
    /// `operator "<instruction>"`: a person's step, confirmed before the next line runs.
    Operator,
}

impl Keyword {
    /// The word as design 6.2 writes it.
    pub fn as_str(&self) -> &'static str {
        match self {
            Keyword::Hbt => "hbt",
            Keyword::Uses => "uses",
            Keyword::Import => "import",
            Keyword::Group => "group",
            Keyword::Param => "param",
            Keyword::Test => "test",
            Keyword::About => "about",
            Keyword::Id => "id",
            Keyword::Tags => "tags",
            Keyword::Duts => "duts",
            Keyword::Needs => "needs",
            Keyword::On => "on",
            Keyword::Watch => "watch",
            Keyword::Setup => "setup",
            Keyword::Teardown => "teardown",
            Keyword::Step => "step",
            Keyword::Within => "within",
            Keyword::Expect => "expect",
            Keyword::Always => "always",
            Keyword::Never => "never",
            Keyword::Wait => "wait",
            Keyword::Let => "let",
            Keyword::Call => "call",
            Keyword::Start => "start",
            Keyword::Stop => "stop",
            Keyword::Attach => "attach",
            Keyword::Repeat => "repeat",
            Keyword::For => "for",
            Keyword::In => "in",
            Keyword::Ask => "ask",
            Keyword::Operator => "operator",
        }
    }

    /// The person line this keyword heads, for `ask` and `operator`.
    pub fn person(self) -> Option<PersonKeyword> {
        match self {
            Keyword::Ask => Some(PersonKeyword::Ask),
            Keyword::Operator => Some(PersonKeyword::Operator),
            _ => None,
        }
    }
}

/// `uses TYPE ROLE [needs GROUP..]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Uses {
    /// One name, or names joined by dots for a type of a pack (`acme.chamber`).
    pub type_name: Spanned<TypeName>,
    pub role: Spanned<Name>,
    pub needs: Vec<Spanned<Name>>,
}

/// `ROLE.VERB [value] [NAME=value ..]` or `ROLE.VENDOR.VERB [value] [NAME=value ..]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    pub role: Spanned<Name>,
    /// The middle name of `ROLE.VENDOR.VERB`.
    pub vendor: Option<Spanned<Name>>,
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

/// `call QNAME [value] [NAME=value ..]`, as a line or as the source of a condition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// `power_up`, `dut.reset`, `acme.adc_read`: one name or names joined by dots.
    pub name: Spanned<TypeName>,
    pub primary: Option<Spanned<ValueExpr>>,
    pub args: Vec<Argument>,
}

/// `start ROLE.NAME [value] [NAME=value ..] as HANDLE`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    pub role: Spanned<Name>,
    pub member: Spanned<Name>,
    pub primary: Option<Spanned<ValueExpr>>,
    pub args: Vec<Argument>,
    pub handle: Spanned<Name>,
}

/// `param NAME TYPE [in LOW .. HIGH] [= VALUE]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Param {
    pub name: Spanned<Name>,
    pub type_word: Spanned<ParamType>,
    pub range: Option<(Spanned<ValueExpr>, Spanned<ValueExpr>)>,
    pub default: Option<Spanned<ValueExpr>>,
}

/// The type word of a `param` line, as written. Which word is a dimension, a value type or
/// a device type is the plan's question.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParamType {
    /// One name: `voltage`, `int`, `supply`.
    Word(Name),
    /// `(fast|slow)`: the words in written order.
    Enumeration(Vec<Name>),
    /// Names joined by dots: a device type of a pack (`acme.chamber`).
    TypeName(TypeName),
}

/// What a test does after a failed expectation (design 6.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnFail {
    Stop,
    Continue,
}

/// `watch always` or `watch never`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WatchMode {
    Always,
    Never,
}

/// A judging line's condition and its hold `for D`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judge {
    pub condition: Condition,
    /// The duration after `for`, when the line has one.
    pub hold: Option<Spanned<ValueExpr>>,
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
    /// `0x..` or `0b..`: the integer, with the base it was written in.
    Integer {
        value: i128,
        radix: Radix,
    },
    /// `"..."` with its escapes decoded.
    Text(String),
    /// `'...'` with `''` read as one quote. Kept apart from `Text`: a path is written raw.
    Raw(String),
    /// `hex"DE AD BE EF"`.
    Bytes(Vec<u8>),
    Reference(Reference),
    /// `center +- tolerance`.
    Toleranced {
        center: Box<Spanned<ValueExpr>>,
        tolerance: Box<Spanned<ValueExpr>>,
    },
}

/// The base of an integer written with a prefix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Radix {
    /// `0x`.
    Hex,
    /// `0b`.
    Binary,
}

/// A `$` reference: a name of the file (`param`, loop variable, `let`) or a value of the DUT
/// profile of the run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reference {
    /// `$name` or `$name.field`.
    Name { name: Name, field: Option<Name> },
    /// `$dut.<path>`: the names of the path after `dut`, as written.
    Dut { path: Vec<Name> },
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
