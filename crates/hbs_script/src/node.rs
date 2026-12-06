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
    /// `update HANDLE ARGS`: the arguments a running session changes (ADR 0061,
    /// `hbs_script.md` 33). Argument lines and windows under it are children, as under an action.
    Update(crate::session::Update),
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
    /// `unconverted REASON 'ROW'`: a row of a CSV draft import that did not become `.hbt`,
    /// kept with its original (ADR 0056, design 6.6). The plan refuses to run while one is
    /// left (`unconverted-line` of `hbs_plan`).
    Unconverted(Unconverted),
    /// `slot W`: the first line of a `step` (only comment lines before it), the step's own
    /// time (ADR 0067, `hbs_script.md` 32). The judging lines and `let` lines under it are its
    /// children.
    Slot(crate::slot::Slot),
    /// `then C`: a line of an ordered expectation, under an `expect` line of a window that has
    /// no hold and no end read (ADR 0067). It never has a hold or an end read.
    Then(Judge),
}

/// The head word of the line a CSV draft import writes for a row it did not convert (ADR 0056,
/// design 6.2). It is no [`Keyword`]: the 33 keywords are the words a person writes, and the
/// authoring lists, the completion and the keyword help are made of them. The parser reads this
/// head as well, wherever an item line stands outside a window and outside a group.
pub const UNCONVERTED: &str = "unconverted";

/// `unconverted REASON 'ROW'` (ADR 0056).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unconverted {
    /// The closed word after `unconverted`.
    pub reason: Spanned<UnconvertedReason>,
    /// The CSV row as the CSV text writes it, without its line ending: the `'...'` value with
    /// `''` read as one quote. For [`UnconvertedReason::Hold`] it is the release command the
    /// test does not reach (`main.off`), not a row. The range is the quoted token.
    pub original: Spanned<String>,
}

/// Why a CSV row did not convert (ADR 0056): the closed words of an `unconverted` line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UnconvertedReason {
    /// No selected pack declares the CSV command, or the type does not declare its member.
    Unresolved,
    /// A parameter of the row does not convert (a key the map does not take, a value of
    /// another type, a missing required argument).
    Param,
    /// Two maps or two types for one name.
    Conflict,
    /// A structure the `.hbt` form cannot hold for this row.
    Structure,
    /// The slot's observation interval differs between the two forms: every row of the slot.
    Timing,
    /// The pack's map entry for the command does not fit the declarations it names.
    Declaration,
    /// The row converts, but another row of its slot does not: a slot converts as a whole.
    Slot,
    /// The test ends while a holding is not released: the original is the release command.
    Hold,
}

impl UnconvertedReason {
    /// Every reason, in declaration order.
    pub const ALL: [UnconvertedReason; 8] = [
        UnconvertedReason::Unresolved,
        UnconvertedReason::Param,
        UnconvertedReason::Conflict,
        UnconvertedReason::Structure,
        UnconvertedReason::Timing,
        UnconvertedReason::Declaration,
        UnconvertedReason::Slot,
        UnconvertedReason::Hold,
    ];

    /// The word as an `unconverted` line writes it.
    pub fn as_str(&self) -> &'static str {
        match self {
            UnconvertedReason::Unresolved => "unresolved",
            UnconvertedReason::Param => "param",
            UnconvertedReason::Conflict => "conflict",
            UnconvertedReason::Structure => "structure",
            UnconvertedReason::Timing => "timing",
            UnconvertedReason::Declaration => "declaration",
            UnconvertedReason::Slot => "slot",
            UnconvertedReason::Hold => "hold",
        }
    }

    /// The reason a word names, exactly as written (letter case counts).
    pub fn parse(word: &str) -> Option<UnconvertedReason> {
        Self::ALL.into_iter().find(|reason| reason.as_str() == word)
    }
}

/// The keywords that can start a line (design 6.2), in its order: the 29 of the first stages, the
/// two of the person lines (FX-ASK2), the two of the slot forms (`slot`, `then`, ADR 0067) and
/// the update of a session (`update`, ADR 0061): 34.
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
    /// `slot W`: the time of a step (ADR 0067).
    Slot,
    Within,
    Expect,
    /// `then C`: a line of an ordered expectation (ADR 0067).
    Then,
    Always,
    Never,
    Wait,
    Let,
    Call,
    Start,
    /// `update HANDLE ARGS`: the arguments a running session changes (ADR 0061).
    Update,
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
            Keyword::Slot => crate::slot::SLOT,
            Keyword::Within => "within",
            Keyword::Expect => "expect",
            Keyword::Then => crate::slot::THEN,
            Keyword::Always => "always",
            Keyword::Never => "never",
            Keyword::Wait => "wait",
            Keyword::Let => "let",
            Keyword::Call => "call",
            Keyword::Start => "start",
            Keyword::Update => crate::session::UPDATE,
            Keyword::Stop => "stop",
            Keyword::Attach => "attach",
            Keyword::Repeat => "repeat",
            Keyword::For => "for",
            Keyword::In => "in",
            Keyword::Ask => "ask",
            Keyword::Operator => "operator",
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

/// A judging line's condition, its hold `for D` and its end read `at end`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judge {
    pub condition: Condition,
    /// The duration after `for`, when the line has one.
    pub hold: Option<Spanned<ValueExpr>>,
    /// The words `at end` of an end read `expect C at end` (ADR 0067, `hbs_script.md` 32.2):
    /// from the start of `at` to the end of `end`. Only an `expect` line has them.
    pub at_end: Option<ByteRange>,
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
    /// `$secret.<name>`: a secret of the PC's store, by its name (ADR 0062, `hbs_script.md`
    /// 33.2). The value never stands in the file.
    Secret { name: Name },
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
