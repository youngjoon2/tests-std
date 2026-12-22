//! The commands of a command set, read from the text of its Python file (ADR 0076 decision 7).
//!
//! Nothing here runs the file. A command is a function defined at the top level whose name does
//! not start with `_`: its name, parameters, types and defaults come from the `def` line, its
//! help from the docstring. A function this reader cannot describe is still listed, with why it
//! cannot be used; it is never left out or guessed.

use hbs_schema::human_text;
use hbs_schema::language::LocalizedText;

/// The decorator that says a command only observes (`@expectation` of `hbstudio`).
const EXPECTATION: &str = "expectation";

/// One public function of a command set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub name: String,
    /// The line of its `def`, from 1.
    pub line: usize,
    pub params: Vec<Param>,
    /// The docstring without its common indent. Empty when there is none.
    pub help: String,
    /// The function has the decorator `expectation`: it judges and does not act.
    pub expectation: bool,
    /// Why the command cannot be used; `None` for a usable one.
    pub unusable: Option<LocalizedText>,
}

/// One parameter as its function declares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Param {
    pub name: String,
    pub kind: ParamKind,
    /// The type is written `<type> | None`.
    pub optional: bool,
    /// The default as written. `None`: the argument is required.
    pub default: Option<String>,
}

/// The types a parameter of a command has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamKind {
    Int,
    Float,
    Str,
    Bool,
}

impl ParamKind {
    /// The Python name of the type.
    pub fn as_str(self) -> &'static str {
        match self {
            ParamKind::Int => "int",
            ParamKind::Float => "float",
            ParamKind::Str => "str",
            ParamKind::Bool => "bool",
        }
    }

    fn parse(word: &str) -> Option<ParamKind> {
        [Self::Int, Self::Float, Self::Str, Self::Bool]
            .into_iter()
            .find(|kind| kind.as_str() == word)
    }
}

/// The commands `source` defines, in file order. An error is a text whose lines cannot be told
/// apart (a string or a bracket that does not end), with the line it starts on.
pub fn read_commands(source: &str) -> Result<Vec<Command>, (usize, LocalizedText)> {
    let lines = logical_lines(source)?;
    let mut commands: Vec<Command> = Vec::new();
    let mut decorators: Vec<String> = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        if line.indent > 0 {
            continue;
        }
        let text = line.text.trim();
        if let Some(decorator) = text.strip_prefix('@') {
            decorators.push(decorator.trim().to_owned());
            continue;
        }
        let written = std::mem::take(&mut decorators);
        let (header, is_async) = match text.strip_prefix("async ") {
            Some(rest) => (rest.trim_start(), true),
            None => (text, false),
        };
        let Some(header) = header.strip_prefix("def ") else {
            continue;
        };
        let Some((name, rest)) = header.split_once('(') else {
            continue;
        };
        let name = name.trim();
        if name.starts_with('_') {
            continue;
        }
        let expectation = written.iter().any(|decorator| is_expectation(decorator));
        let mut command = Command {
            name: name.to_owned(),
            line: line.line,
            params: Vec::new(),
            help: lines
                .get(at + 1)
                .filter(|next| next.indent > 0)
                .and_then(|next| docstring(next.text.trim()))
                .unwrap_or_default(),
            expectation,
            unusable: None,
        };
        let read = if is_async {
            Err(human_text!(
                "an async function is no command",
                "async 함수는 명령이 될 수 없음"
            ))
        } else if let Some(other) = written.iter().find(|decorator| !is_expectation(decorator)) {
            Err(human_text!(
                "the decorator @{other} may change the signature",
                "서명을 바꿀 수 있는 데코레이터: @{other}"
            ))
        } else {
            params(rest)
        };
        match read {
            Ok(params) => command.params = params,
            Err(why) => command.unusable = Some(why),
        }
        if let Some(earlier) = commands.iter_mut().find(|earlier| earlier.name == name) {
            let first = earlier.line;
            let twice = human_text!(
                "the function is defined twice, on lines {first} and {}",
                "같은 함수를 {first}줄과 {}줄에서 두 번 정의함",
                line.line
            );
            earlier.unusable = Some(twice);
            continue;
        }
        commands.push(command);
    }
    Ok(commands)
}

fn is_expectation(decorator: &str) -> bool {
    decorator == EXPECTATION || decorator == "hbstudio.expectation"
}

/// The parameters of a `def` line, from after its `(`.
fn params(rest: &str) -> Result<Vec<Param>, LocalizedText> {
    let mut params = Vec::new();
    let Some((inside, _)) = pieces(rest) else {
        return Err(human_text!(
            "the parameter list does not end",
            "매개변수 목록이 닫히지 않음"
        ));
    };
    for piece in inside {
        let piece = piece.trim();
        if piece.is_empty() || piece == "*" {
            continue;
        }
        if piece.starts_with('*') || piece == "/" {
            return Err(human_text!(
                "the parameter {piece} has no name an argument can be given by",
                "{piece}에는 인자를 줄 이름이 없음"
            ));
        }
        let (declared, default) = match top_level(piece, '=') {
            Some(at) => (&piece[..at], Some(piece[at + 1..].trim().to_owned())),
            None => (piece, None),
        };
        let Some((name, annotation)) = declared.split_once(':') else {
            let name = declared.trim();
            return Err(human_text!(
                "the parameter {name} has no type",
                "매개변수 {name}에 타입이 없음"
            ));
        };
        let (name, annotation) = (name.trim(), annotation.trim());
        let (word, optional) = match annotation.split_once('|') {
            Some((word, none)) if none.trim() == "None" => (word.trim(), true),
            _ => (annotation, false),
        };
        let Some(kind) = ParamKind::parse(word) else {
            return Err(human_text!(
                "the type {annotation} of the parameter {name} is none of int, float, str, bool",
                "매개변수 {name}의 타입은 int, float, str, bool 가운데 하나여야 함: {annotation}"
            ));
        };
        params.push(Param {
            name: name.to_owned(),
            kind,
            optional,
            default,
        });
    }
    Ok(params)
}

/// The comma-separated pieces up to the bracket that closes the list, and what follows it.
fn pieces(text: &str) -> Option<(Vec<&str>, &str)> {
    let mut found = Vec::new();
    let mut start = 0;
    let mut depth = 0usize;
    let mut skip = 0;
    for (at, c) in text.char_indices() {
        if at < skip {
            continue;
        }
        match c {
            '"' | '\'' => skip = at + string_end(&text[at..])?,
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth > 0 => depth -= 1,
            ')' => {
                found.push(&text[start..at]);
                return Some((found, &text[at + 1..]));
            }
            ',' if depth == 0 => {
                found.push(&text[start..at]);
                start = at + 1;
            }
            _ => {}
        }
    }
    None
}

/// The first `wanted` of `text` outside brackets and strings.
fn top_level(text: &str, wanted: char) -> Option<usize> {
    let mut depth = 0usize;
    let mut skip = 0;
    for (at, c) in text.char_indices() {
        if at < skip {
            continue;
        }
        match c {
            '"' | '\'' => skip = at + string_end(&text[at..])?,
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            _ if c == wanted && depth == 0 => return Some(at),
            _ => {}
        }
    }
    None
}

/// The length of the string literal `text` starts with, its quotes included. A backslash holds
/// the character after it in a raw string too.
fn string_end(text: &str) -> Option<usize> {
    let quote = text.chars().next()?;
    let triple: String = std::iter::repeat_n(quote, 3).collect();
    let (mut at, close) = if text.starts_with(&triple) {
        (3, triple)
    } else {
        (1, quote.to_string())
    };
    while at < text.len() {
        let rest = &text[at..];
        if rest.starts_with(&close) {
            return Some(at + close.len());
        }
        let mut chars = rest.chars();
        let c = chars.next()?;
        at += c.len_utf8();
        match c {
            '\\' => at += chars.next().map_or(0, char::len_utf8),
            '\n' if close.len() == 1 => return None,
            _ => {}
        }
    }
    None
}

/// The text of a statement that is one string literal: a docstring. Escapes of the letters n
/// and t, of a quote and of a backslash are read; another one stays as written.
fn docstring(text: &str) -> Option<String> {
    let start = text.find(['"', '\''])?;
    let raw = match &text[..start] {
        "" | "u" | "U" => false,
        "r" | "R" => true,
        _ => return None,
    };
    let literal = &text[start..];
    if string_end(literal)? != literal.len() {
        return None;
    }
    let quotes = if literal.len() >= 6 && literal.starts_with(&literal[..1].repeat(3)) {
        3
    } else {
        1
    };
    let inner = &literal[quotes..literal.len() - quotes];
    let mut value = String::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if raw || c != '\\' {
            value.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => value.push('\n'),
            Some('t') => value.push('\t'),
            Some('\n') => {}
            Some(quote @ ('"' | '\'' | '\\')) => value.push(quote),
            Some(other) => value.extend(['\\', other]),
            None => value.push('\\'),
        }
    }
    let indent = value
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);
    let lines: Vec<&str> = value
        .lines()
        .enumerate()
        .map(|(at, line)| {
            if at == 0 {
                line.trim()
            } else {
                line.get(indent..).unwrap_or("").trim_end()
            }
        })
        .collect();
    Some(lines.join("\n").trim().to_owned())
}

/// One logical line: a statement, or several with `;`. Comments are taken out, and a line break
/// inside brackets or after a backslash is a space; strings stand as written.
struct LogicalLine {
    line: usize,
    indent: usize,
    text: String,
}

fn logical_lines(source: &str) -> Result<Vec<LogicalLine>, (usize, LocalizedText)> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let source = source.replace("\r\n", "\n");
    let mut lines = Vec::new();
    let mut current: Option<LogicalLine> = None;
    let mut line = 1;
    let mut indent = 0;
    let mut depth = 0usize;
    let mut at = 0;
    while let Some(c) = source[at..].chars().next() {
        match c {
            '\n' => {
                line += 1;
                at += 1;
                if depth > 0 {
                    if let Some(current) = &mut current {
                        current.text.push(' ');
                    }
                } else {
                    lines.extend(current.take());
                    indent = 0;
                }
                continue;
            }
            '#' => {
                at += source[at..].find('\n').unwrap_or(source.len() - at);
                continue;
            }
            '\\' if source[at + 1..].starts_with('\n') => {
                line += 1;
                at += 2;
                if let Some(current) = &mut current {
                    current.text.push(' ');
                }
                continue;
            }
            ' ' | '\t' | '\u{c}' if current.is_none() => {
                indent += 1;
                at += 1;
                continue;
            }
            _ => {}
        }
        let into = current.get_or_insert_with(|| LogicalLine {
            line,
            indent,
            text: String::new(),
        });
        match c {
            '"' | '\'' => {
                let Some(length) = string_end(&source[at..]) else {
                    return Err((
                        line,
                        human_text!("a string does not end", "문자열이 닫히지 않음"),
                    ));
                };
                let literal = &source[at..at + length];
                into.text.push_str(literal);
                line += literal.matches('\n').count();
                at += length;
                continue;
            }
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        into.text.push(c);
        at += c.len_utf8();
    }
    if depth > 0
        && let Some(open) = &current
    {
        return Err((
            open.line,
            human_text!("a bracket does not end", "괄호가 닫히지 않음"),
        ));
    }
    lines.extend(current);
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The declaration of a command is its source: names, types, defaults and help over several
    /// lines, and a function that cannot be described is listed with why.
    #[test]
    fn commands_are_read_from_the_source_without_running_it() {
        let source = r#"
"""A module, not a command."""
from hbstudio import do, expectation
raise SystemExit("reading runs nothing")

def _helper(a): ...

def SendCanMsgOnce(network: str, id: int,  # the bus, the id
                   data: str = "a,b)", *, rate: float | None = None) -> None:
    """Sends one frame.

    data is hex.
    """
    def inner(x: int): ...

@expectation
def ExpectCanRx(network: str): "One line."

def Loose(network): ...
def Many(*args): ...
@cached
def Wrapped(a: int): ...
"#;
        let commands = read_commands(source).unwrap();
        let names: Vec<_> = commands.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(
            names,
            ["SendCanMsgOnce", "ExpectCanRx", "Loose", "Many", "Wrapped"]
        );
        let send = &commands[0];
        assert_eq!((send.line, send.expectation), (8, false));
        assert_eq!(send.help, "Sends one frame.\n\ndata is hex.");
        assert_eq!(send.params[1].kind, ParamKind::Int);
        assert_eq!(send.params[1].default, None);
        assert_eq!(send.params[2].default.as_deref(), Some("\"a,b)\""));
        assert!(send.params[3].optional);
        assert!(commands[1].expectation && commands[1].unusable.is_none());
        assert!(commands[2..].iter().all(|c| c.unusable.is_some()));
        assert_eq!(read_commands("x = '''\n").unwrap_err().0, 1);
    }
}
