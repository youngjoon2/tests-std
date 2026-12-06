//! The forms of the lines (`hbs_script.md` 17.2, 18.1 and 18.2): what starts a line, and what
//! the pieces of a line are once its head and its place are known.
//!
//! A line is read from left to right; the first thing that does not fit decides the line's
//! one finding. The places (section 19) are looked at by the caller before the rest of the
//! line is read.

use hbs_schema::{Name, Spanned, TypeName};
use hbs_text::ByteRange;

use crate::condition::{self, TEST_WORDS, UNTIL_WORDS};
use crate::kind::PlainKind;
use crate::node::{
    Action, Argument, Call, Judge, Keyword, NodeKind, OnFail, Param, ParamType, Start, Unconverted,
    UnconvertedReason, Uses, ValueExpr, WatchMode, Within,
};
use crate::scan::{Pieces, dotted_names};
use crate::value::{self, Fault, Place};

/// What starts a line (section 18.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Head {
    /// One of the 34 head keywords (`ask` and `operator` among them: the person lines; `slot`
    /// and `then`: the slot forms; `update`: a session's update).
    Keyword(Keyword),
    /// `ROLE.VERB` or `ROLE.VENDOR.VERB`.
    Action,
    /// `NAME = value ..` under an action, `call` or `start` line.
    ArgumentLine,
    /// `unconverted REASON 'ROW'`: the line of a CSV row a draft import did not convert
    /// (ADR 0056). Its head word is no [`Keyword`] (`crate::UNCONVERTED`).
    Unconverted,
}

/// The keywords of a title line (section 17.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TitleWord {
    Test,
    About,
    Step,
}

impl TitleWord {
    /// The title keyword a line starts with, when its first token is exactly one.
    pub(crate) fn of(token: &str) -> Option<TitleWord> {
        match token {
            "test" => Some(TitleWord::Test),
            "about" => Some(TitleWord::About),
            "step" => Some(TitleWord::Step),
            _ => None,
        }
    }

    pub(crate) fn keyword(self) -> Keyword {
        match self {
            TitleWord::Test => Keyword::Test,
            TitleWord::About => Keyword::About,
            TitleWord::Step => Keyword::Step,
        }
    }
}

/// A typed line, with the range of its hold `for D` when it has one.
pub(crate) struct Typed {
    pub(crate) kind: NodeKind,
    pub(crate) hold: Option<ByteRange>,
}

impl Typed {
    /// The range of the words `at end` of an end read (`hbs_script.md` 32.2).
    pub(crate) fn at_end(&self) -> Option<ByteRange> {
        match &self.kind {
            NodeKind::Expect(judge) => judge.at_end,
            _ => None,
        }
    }
}

impl Typed {
    fn plain(kind: NodeKind) -> Typed {
        Typed { kind, hold: None }
    }
}

/// The one finding of a line that is not typed: its kind and its range.
pub(crate) type Broken = (PlainKind, ByteRange);

/// The 34 head keywords, in the order of design 6.2: the 29, the two of the person lines
/// (FX-ASK1, FX-ASK2), the two of the slot forms (ADR 0067) and `update` (ADR 0061).
const KEYWORDS: [Keyword; 34] = [
    Keyword::Hbt,
    Keyword::Uses,
    Keyword::Import,
    Keyword::Group,
    Keyword::Param,
    Keyword::Test,
    Keyword::About,
    Keyword::Id,
    Keyword::Tags,
    Keyword::Duts,
    Keyword::Needs,
    Keyword::On,
    Keyword::Watch,
    Keyword::Setup,
    Keyword::Teardown,
    Keyword::Step,
    Keyword::Slot,
    Keyword::Within,
    Keyword::Expect,
    Keyword::Then,
    Keyword::Always,
    Keyword::Never,
    Keyword::Wait,
    Keyword::Let,
    Keyword::Call,
    Keyword::Start,
    Keyword::Update,
    Keyword::Stop,
    Keyword::Attach,
    Keyword::Repeat,
    Keyword::For,
    Keyword::In,
    Keyword::Ask,
    Keyword::Operator,
];

/// The head of a line that is not a title line (section 18.1), after the conflict markers
/// and the letters: an argument line where the parent takes one, a head keyword, two or three
/// names joined by dots. `None` for anything else (`unknown-keyword`).
pub(crate) fn head(pieces: &Pieces, first: ByteRange, takes_arguments: bool) -> Option<Head> {
    if takes_arguments && pieces.argument_at(0) {
        return Some(Head::ArgumentLine);
    }
    let word = &pieces.source[first.start..first.end];
    if word == crate::node::UNCONVERTED {
        return Some(Head::Unconverted);
    }
    if let Some(keyword) = KEYWORDS
        .into_iter()
        .find(|keyword| keyword.as_str() == word)
    {
        return Some(Head::Keyword(keyword));
    }
    match dotted_names(word, first)?.len() {
        2 | 3 => Some(Head::Action),
        _ => None,
    }
}

/// `test TITLE`, `about TEXT`, `step [TITLE]`: the title runs to the end of the content. An
/// empty title breaks a `test` or `about` line and makes a `step` without title.
pub(crate) fn title_line(
    source: &str,
    word: TitleWord,
    range: ByteRange,
    title: ByteRange,
) -> Result<Typed, Broken> {
    let empty = title.start == title.end;
    let text = Spanned {
        value: source[title.start..title.end].to_owned(),
        range: title,
    };
    let kind = match word {
        TitleWord::Step => NodeKind::Step((!empty).then_some(text)),
        _ if empty => return Err((PlainKind::LineInvalid, range)),
        TitleWord::Test => NodeKind::Test(text),
        TitleWord::About => NodeKind::About(text),
    };
    Ok(Typed::plain(kind))
}

/// Where the values of an argument list stand: the piece after a value that `=` follows is
/// not its unit.
pub(crate) const ARGUMENTS: Place<'static> = Place {
    keywords: &[],
    arguments: true,
};

/// The values of a `start` line, where `as` is a word of the line.
pub(crate) const START_ARGUMENTS: Place<'static> = Place {
    keywords: &["as"],
    arguments: true,
};

/// The value of a hold `for D`, after which `then` is a word of the line.
pub(crate) const HOLD: Place<'static> = Place {
    keywords: &["then"],
    arguments: false,
};

/// The durations of a `within` line, after which `full` is a word of the line.
pub(crate) const FULL: Place<'static> = Place {
    keywords: &["full"],
    arguments: false,
};

/// The pieces of one line of code, and the line's node range.
pub(crate) struct LineForm<'a> {
    pub(crate) pieces: Pieces<'a>,
    pub(crate) range: ByteRange,
}

type Read<T> = Result<T, Fault>;

impl LineForm<'_> {
    /// The typed line of this head, or the line's one finding.
    pub(crate) fn read(&self, head: Head) -> Result<Typed, Broken> {
        let read = match head {
            Head::Action => self.action(),
            Head::ArgumentLine => self.argument_line(),
            Head::Unconverted => self.unconverted(),
            Head::Keyword(keyword) => match keyword {
                Keyword::Hbt => self.version(),
                Keyword::Uses => self.uses(),
                Keyword::Import => self.import(),
                Keyword::Group => self.one_name().map(NodeKind::Group),
                Keyword::Param => self.param(),
                Keyword::Id => self.one_name().map(NodeKind::Id),
                Keyword::Tags => self.names().map(NodeKind::Tags),
                Keyword::Duts => self.names().map(NodeKind::Duts),
                Keyword::Needs => self.names().map(NodeKind::Needs),
                Keyword::On => self.on_fail(),
                Keyword::Watch => self.watch(),
                Keyword::Setup => self.alone(NodeKind::Setup),
                Keyword::Teardown => self.alone(NodeKind::Teardown),
                Keyword::Within => self.within(),
                Keyword::Expect | Keyword::Always | Keyword::Never => {
                    return self.judge(keyword).map_err(|fault| self.finding(fault));
                }
                Keyword::Slot => self.slot(),
                Keyword::Then => self.then_line(),
                Keyword::Wait => self.wait(),
                Keyword::Let => self.let_line(),
                Keyword::Call => self.call(),
                Keyword::Start => self.start(),
                Keyword::Update => self.update(),
                Keyword::Stop => self.one_name().map(NodeKind::Stop),
                Keyword::Attach => self.one_name().map(NodeKind::Attach),
                Keyword::Repeat => self.repeat(),
                Keyword::For => self.for_each(),
                Keyword::In => self.in_line(),
                Keyword::Ask => self.person(NodeKind::Ask),
                Keyword::Operator => self.person(NodeKind::Operator),
                // A line whose first token is one of these is a title line (`title_line`).
                Keyword::Test | Keyword::About | Keyword::Step => Err(Fault::Form),
            },
        };
        read.map(Typed::plain).map_err(|fault| self.finding(fault))
    }

    fn finding(&self, fault: Fault) -> Broken {
        match fault {
            Fault::At(kind, range) => (kind, range),
            Fault::Form => (PlainKind::LineInvalid, self.range),
        }
    }

    /// The line ends at piece `at`.
    fn end(&self, at: usize) -> Read<()> {
        if at == self.pieces.len() {
            Ok(())
        } else {
            Err(Fault::Form)
        }
    }

    fn name(&self, at: usize) -> Read<Spanned<Name>> {
        self.pieces.name(at).ok_or(Fault::Form)
    }

    fn value(&self, at: usize, place: Place) -> Read<(Spanned<ValueExpr>, usize)> {
        value::read(&self.pieces, at, place)
    }

    /// `KEYWORD`, alone on its line.
    fn alone(&self, kind: NodeKind) -> Read<NodeKind> {
        self.end(1)?;
        Ok(kind)
    }

    /// `KEYWORD NAME`.
    fn one_name(&self) -> Read<Spanned<Name>> {
        let name = self.name(1)?;
        self.end(2)?;
        Ok(name)
    }

    /// `KEYWORD NAME..`: one name or more.
    fn names(&self) -> Read<Vec<Spanned<Name>>> {
        if self.pieces.len() < 2 {
            return Err(Fault::Form);
        }
        (1..self.pieces.len()).map(|at| self.name(at)).collect()
    }

    /// `hbt N`: `N` is ASCII digits only, without a leading zero, inside `u32`.
    fn version(&self) -> Read<NodeKind> {
        let (Some(number), Some(digits)) = (self.pieces.range(1), self.pieces.text(1)) else {
            return Err(Fault::Form);
        };
        if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(Fault::Form);
        }
        let invalid = Fault::At(PlainKind::NumberInvalid, number);
        if digits.len() > 1 && digits.starts_with('0') {
            return Err(invalid);
        }
        let value = digits.parse::<u32>().map_err(|_| invalid)?;
        self.end(2)?;
        Ok(NodeKind::Version(Spanned {
            value,
            range: number,
        }))
    }

    /// `uses TYPE ROLE`, or `uses TYPE ROLE needs GROUP..` with one group or more. The type
    /// is names joined by dots.
    fn uses(&self) -> Read<NodeKind> {
        let (Some(range), Some(text)) = (self.pieces.range(1), self.pieces.text(1)) else {
            return Err(Fault::Form);
        };
        let value = TypeName::new(text).ok_or(Fault::Form)?;
        let type_name = Spanned { value, range };
        let role = self.name(2)?;
        let mut needs = Vec::new();
        if self.pieces.len() > 3 {
            if !self.pieces.is(3, "needs") || self.pieces.len() == 4 {
                return Err(Fault::Form);
            }
            for at in 4..self.pieces.len() {
                needs.push(self.name(at)?);
            }
        }
        Ok(NodeKind::Uses(Uses {
            type_name,
            role,
            needs,
        }))
    }

    /// `import 'PATH'`: one raw text and nothing else. With a `"..."` text alone in its
    /// place the line is `line-invalid` in the sentence that names that cause (design 6.3: a
    /// path is written `'...'` only; `hbs_script.md` 20).
    fn import(&self) -> Read<NodeKind> {
        let Some(path) = value::raw_text(&self.pieces, 1) else {
            if self.pieces.len() == 2 && value::is_text(&self.pieces, 1) {
                return Err(Fault::At(PlainKind::ImportText, self.range));
            }
            return Err(Fault::Form);
        };
        self.end(2)?;
        Ok(NodeKind::Import(path))
    }

    /// `param NAME TYPE [in LOW .. HIGH] [= VALUE]`.
    fn param(&self) -> Read<NodeKind> {
        let name = self.name(1)?;
        let (Some(type_range), Some(type_text)) = (self.pieces.range(2), self.pieces.text(2))
        else {
            return Err(Fault::Form);
        };
        let type_word = Spanned {
            value: param_type(type_text).ok_or(Fault::Form)?,
            range: type_range,
        };
        let mut at = 3;
        let mut range = None;
        if self.pieces.is(at, "in") {
            let (low, next) = self.value(at + 1, Place::PLAIN)?;
            if !self.pieces.is(next, "..") {
                return Err(Fault::Form);
            }
            let (high, next) = self.value(next + 1, Place::PLAIN)?;
            range = Some((low, high));
            at = next;
        }
        let mut default = None;
        if self.pieces.is(at, "=") {
            let (value, next) = self.value(at + 1, Place::PLAIN)?;
            default = Some(value);
            at = next;
        }
        self.end(at)?;
        Ok(NodeKind::Param(Param {
            name,
            type_word,
            range,
            default,
        }))
    }

    /// `on fail stop` or `on fail continue`: the range is the last word.
    fn on_fail(&self) -> Read<NodeKind> {
        if !self.pieces.is(1, "fail") {
            return Err(Fault::Form);
        }
        let what = match self.pieces.text(2) {
            Some("stop") => OnFail::Stop,
            Some("continue") => OnFail::Continue,
            _ => return Err(Fault::Form),
        };
        let range = self.pieces.range(2).ok_or(Fault::Form)?;
        self.end(3)?;
        Ok(NodeKind::OnFail(Spanned { value: what, range }))
    }

    /// `watch always C` or `watch never C`. No hold.
    fn watch(&self) -> Read<NodeKind> {
        if self.ends_at_end() {
            return Err(Fault::Form);
        }
        let mode = match self.pieces.text(1) {
            Some("always") => WatchMode::Always,
            Some("never") => WatchMode::Never,
            _ => return Err(Fault::Form),
        };
        let range = self.pieces.range(1).ok_or(Fault::Form)?;
        let (condition, at) = condition::read(&self.pieces, 2, &TEST_WORDS)?;
        self.then_or_end(at)?;
        Ok(NodeKind::Watch {
            mode: Spanned { value: mode, range },
            condition,
        })
    }

    /// The end of a judging or `watch` line: nothing more, or `then`, which is reserved
    /// (design 6.5).
    fn then_or_end(&self, at: usize) -> Read<()> {
        if self.pieces.is(at, "then") {
            let range = self.pieces.range(at).ok_or(Fault::Form)?;
            return Err(Fault::At(PlainKind::ThenReserved, range));
        }
        self.end(at)
    }

    /// Whether the line's last two tokens are exactly `at` and `end` (`hbs_script.md` 32.2):
    /// the end read of an `expect` line, and no form of any other line.
    fn ends_at_end(&self) -> bool {
        self.at_end().is_some()
    }

    /// The range of the line's last two tokens when they are exactly `at` and `end`, each a
    /// piece of its own: from the start of `at` to the end of `end`.
    fn at_end(&self) -> Option<ByteRange> {
        let tokens = &self.pieces.scan.tokens;
        let [.., at, end] = tokens.as_slice() else {
            return None;
        };
        let source = self.pieces.source;
        let words = [&source[at.start..at.end], &source[end.start..end.end]];
        let count = self.pieces.len();
        let pieces = [
            self.pieces.range(count.wrapping_sub(2)),
            self.pieces.range(count.wrapping_sub(1)),
        ];
        (words == crate::slot::AT_END && pieces == [Some(*at), Some(*end)]).then_some(ByteRange {
            start: at.start,
            end: end.end,
        })
    }

    /// `expect C [for D]`, `expect C at end`, `always C [for D]`, `never C [for D]`. The words
    /// `at end` are read off the end of an `expect` line before its condition, so that the
    /// `at` before them may be a unit (`== 1 at at end`); with a hold, or on another line,
    /// they are no form.
    fn judge(&self, keyword: Keyword) -> Read<Typed> {
        let at_end = self.at_end();
        if at_end.is_some() && keyword != Keyword::Expect {
            return Err(Fault::Form);
        }
        let shorter;
        let pieces = match at_end {
            Some(_) => {
                shorter = Pieces {
                    source: self.pieces.source,
                    ranges: &self.pieces.ranges[..self.pieces.len() - 2],
                    scan: self.pieces.scan,
                };
                &shorter
            }
            None => &self.pieces,
        };
        let (condition, mut at) = condition::read(pieces, 1, &TEST_WORDS)?;
        let mut hold = None;
        let mut hold_range = None;
        if pieces.is(at, "for") {
            if at_end.is_some() {
                return Err(Fault::Form);
            }
            let start = pieces.range(at).ok_or(Fault::Form)?.start;
            let (value, next) = value::read(pieces, at + 1, HOLD)?;
            hold_range = Some(ByteRange {
                start,
                end: value.range.end,
            });
            hold = Some(value);
            at = next;
        }
        if pieces.is(at, "then") {
            let range = pieces.range(at).ok_or(Fault::Form)?;
            return Err(Fault::At(PlainKind::ThenReserved, range));
        }
        if at != pieces.len() {
            return Err(Fault::Form);
        }
        let judge = Judge {
            condition,
            hold,
            at_end,
        };
        let kind = match keyword {
            Keyword::Always => NodeKind::Always(judge),
            Keyword::Never => NodeKind::Never(judge),
            _ => NodeKind::Expect(judge),
        };
        Ok(Typed {
            kind,
            hold: hold_range,
        })
    }

    /// `slot W`: one value and nothing else (`hbs_script.md` 32.2). Whether it is a duration
    /// above zero is the plan's question.
    fn slot(&self) -> Read<NodeKind> {
        let (length, next) = self.value(1, Place::PLAIN)?;
        self.end(next)?;
        Ok(NodeKind::Slot(crate::slot::Slot { length }))
    }

    /// `then C`: a condition and nothing else. A hold after it is no form, and the word `then`
    /// after it is reserved, as on a judging line.
    fn then_line(&self) -> Read<NodeKind> {
        let (condition, at) = condition::read(&self.pieces, 1, &TEST_WORDS)?;
        self.then_or_end(at)?;
        Ok(NodeKind::Then(Judge {
            condition,
            hold: None,
            at_end: None,
        }))
    }

    /// `within D`, `within D .. T`, each with `full` before the end.
    fn within(&self) -> Read<NodeKind> {
        let (first, mut at) = self.value(1, FULL)?;
        let (delay, length) = if self.pieces.is(at, "..") {
            let (length, next) = self.value(at + 1, FULL)?;
            at = next;
            (Some(first), length)
        } else {
            (None, first)
        };
        let full = if self.pieces.is(at, "full") {
            at += 1;
            self.pieces.range(at - 1)
        } else {
            None
        };
        self.end(at)?;
        Ok(NodeKind::Within(Within {
            delay,
            length,
            full,
        }))
    }

    /// `wait D`, or `wait until C timeout D`.
    fn wait(&self) -> Read<NodeKind> {
        if self.pieces.is(1, "until") {
            if self.ends_at_end() {
                return Err(Fault::Form);
            }
            let (condition, at) = condition::read(&self.pieces, 2, &UNTIL_WORDS)?;
            if !self.pieces.is(at, "timeout") {
                return Err(Fault::Form);
            }
            let (timeout, next) = self.value(at + 1, Place::PLAIN)?;
            self.end(next)?;
            return Ok(NodeKind::WaitUntil { condition, timeout });
        }
        let (duration, next) = self.value(1, Place::PLAIN)?;
        self.end(next)?;
        Ok(NodeKind::Wait(duration))
    }

    /// `ask VALUE` or `operator VALUE`: one value and nothing else. Which value is a text is
    /// the plan's question (design 6.6).
    fn person(&self, kind: fn(Spanned<ValueExpr>) -> NodeKind) -> Read<NodeKind> {
        let (value, next) = self.value(1, Place::PLAIN)?;
        self.end(next)?;
        Ok(kind(value))
    }

    /// `unconverted REASON 'ROW'` (ADR 0056): one of the closed reason words, then one raw
    /// text, and nothing else. A `"..."` text is no form here: the row is written raw.
    fn unconverted(&self) -> Read<NodeKind> {
        let (Some(range), Some(word)) = (self.pieces.range(1), self.pieces.text(1)) else {
            return Err(Fault::Form);
        };
        let reason = UnconvertedReason::parse(word).ok_or(Fault::Form)?;
        let original = value::raw_text(&self.pieces, 2).ok_or(Fault::Form)?;
        self.end(3)?;
        Ok(NodeKind::Unconverted(Unconverted {
            reason: Spanned {
                value: reason,
                range,
            },
            original,
        }))
    }

    /// `let NAME = SOURCE`: a source without a test.
    fn let_line(&self) -> Read<NodeKind> {
        let name = self.name(1)?;
        if !self.pieces.is(2, "=") {
            return Err(Fault::Form);
        }
        let (source, _, next) = condition::source(&self.pieces, 3)?;
        self.end(next)?;
        Ok(NodeKind::Let { name, source })
    }

    /// An argument list from piece `at` (section 18.2): one leading value unless an argument
    /// starts there (or the word `stop` of the line), then `NAME = value` while a name and
    /// `=` come next. The index after it comes back with it.
    fn arguments(
        &self,
        mut at: usize,
        stop: Option<&str>,
        place: Place,
    ) -> Read<(Option<Spanned<ValueExpr>>, Vec<Argument>, usize)> {
        let mut primary = None;
        let stops = stop.is_some_and(|word| self.pieces.is(at, word));
        if at < self.pieces.len() && !self.pieces.argument_at(at) && !stops {
            let (value, next) = self.value(at, place)?;
            primary = Some(value);
            at = next;
        }
        let (args, at) = self.named(at, place)?;
        Ok((primary, args, at))
    }

    /// `NAME = value` from piece `at`, while a name and `=` come next.
    fn named(&self, mut at: usize, place: Place) -> Read<(Vec<Argument>, usize)> {
        let mut args = Vec::new();
        while self.pieces.argument_at(at) {
            let name = self.name(at)?;
            let (value, next) = self.value(at + 2, place)?;
            args.push(Argument { name, value });
            at = next;
        }
        Ok((args, at))
    }

    /// `ROLE.VERB` or `ROLE.VENDOR.VERB`, then an argument list.
    fn action(&self) -> Read<NodeKind> {
        let (Some(first), Some(text)) = (self.pieces.range(0), self.pieces.text(0)) else {
            return Err(Fault::Form);
        };
        let mut names = dotted_names(text, first).ok_or(Fault::Form)?.into_iter();
        let (Some(role), Some(second), third, None) =
            (names.next(), names.next(), names.next(), names.next())
        else {
            return Err(Fault::Form);
        };
        let (vendor, verb) = match third {
            Some(verb) => (Some(second), verb),
            None => (None, second),
        };
        let (primary, args, at) = self.arguments(1, None, ARGUMENTS)?;
        self.end(at)?;
        Ok(NodeKind::Action(Action {
            role,
            vendor,
            verb,
            primary,
            args,
        }))
    }

    /// `call QNAME`, then an argument list.
    fn call(&self) -> Read<NodeKind> {
        let (Some(range), Some(text)) = (self.pieces.range(1), self.pieces.text(1)) else {
            return Err(Fault::Form);
        };
        let value = TypeName::new(text).ok_or(Fault::Form)?;
        let (primary, args, at) = self.arguments(2, None, ARGUMENTS)?;
        self.end(at)?;
        Ok(NodeKind::Call(Call {
            name: Spanned { value, range },
            primary,
            args,
        }))
    }

    /// `start ROLE.NAME`, an argument list, then `as HANDLE`.
    fn start(&self) -> Read<NodeKind> {
        let (Some(head), Some(text)) = (self.pieces.range(1), self.pieces.text(1)) else {
            return Err(Fault::Form);
        };
        let mut names = dotted_names(text, head).ok_or(Fault::Form)?.into_iter();
        let (Some(role), Some(member), None) = (names.next(), names.next(), names.next()) else {
            return Err(Fault::Form);
        };
        let (primary, args, at) = self.arguments(2, Some("as"), START_ARGUMENTS)?;
        if !self.pieces.is(at, "as") {
            return Err(Fault::Form);
        }
        let handle = self.name(at + 1)?;
        self.end(at + 2)?;
        Ok(NodeKind::Start(Start {
            role,
            member,
            primary,
            args,
            handle,
        }))
    }

    /// `update HANDLE`, then an argument list (`hbs_script.md` 33.2): the handle is one name, and
    /// nothing is left after the arguments. A line without an argument has the form.
    fn update(&self) -> Read<NodeKind> {
        let handle = self.name(1)?;
        let (primary, args, at) = self.arguments(2, None, ARGUMENTS)?;
        self.end(at)?;
        Ok(NodeKind::Update(crate::session::Update {
            handle,
            primary,
            args,
        }))
    }

    /// `repeat COUNT`.
    fn repeat(&self) -> Read<NodeKind> {
        let (count, next) = self.value(1, Place::PLAIN)?;
        self.end(next)?;
        Ok(NodeKind::Repeat(count))
    }

    /// Values apart by `,` from piece `at`: one value or more.
    fn values(&self, at: usize) -> Read<(Vec<Spanned<ValueExpr>>, usize)> {
        let (first, mut at) = self.value(at, Place::PLAIN)?;
        let mut values = vec![first];
        while self.pieces.is(at, ",") {
            let (value, next) = self.value(at + 1, Place::PLAIN)?;
            values.push(value);
            at = next;
        }
        Ok((values, at))
    }

    /// `for each NAME`, or `for each NAME in VALUES`.
    fn for_each(&self) -> Read<NodeKind> {
        if !self.pieces.is(1, "each") {
            return Err(Fault::Form);
        }
        let variable = self.name(2)?;
        let mut values = Vec::new();
        let mut at = 3;
        if self.pieces.is(at, "in") {
            (values, at) = self.values(at + 1)?;
        }
        self.end(at)?;
        Ok(NodeKind::ForEach { variable, values })
    }

    /// `in VALUES` under a `for each` line.
    fn in_line(&self) -> Read<NodeKind> {
        let (values, at) = self.values(1)?;
        self.end(at)?;
        Ok(NodeKind::In(values))
    }

    /// `NAME = value ..`: one argument or more, and nothing else.
    fn argument_line(&self) -> Read<NodeKind> {
        let (args, at) = self.named(0, ARGUMENTS)?;
        if args.is_empty() {
            return Err(Fault::Form);
        }
        self.end(at)?;
        Ok(NodeKind::ArgumentLine(args))
    }
}

/// The type word of a `param` line, as written: one name, names joined by dots, or `(` and
/// names apart by `|` and `)` (section 18.2).
fn param_type(text: &str) -> Option<ParamType> {
    if let Some(words) = text
        .strip_prefix('(')
        .and_then(|rest| rest.strip_suffix(')'))
    {
        let words: Option<Vec<Name>> = words.split('|').map(Name::new).collect();
        return words.map(ParamType::Enumeration);
    }
    if let Some(word) = Name::new(text) {
        return Some(ParamType::Word(word));
    }
    TypeName::new(text).map(ParamType::TypeName)
}
