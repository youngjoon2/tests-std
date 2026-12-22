//! The calls of a test held against the commands of its command sets (ADR 0076 decision 3):
//! the rows of a CSV test, and the calls a Python test writes with a command's name. Only names,
//! argument names, their number and literal types are looked at; nothing is said of the rest.

use std::collections::BTreeMap;

use hbs_schema::human_text;
use hbs_schema::language::LocalizedText;

use super::signature::{Command, Param, ParamKind};
use crate::scenario_csv::cells;

/// The shared window of a slot with an expectation and no time (`scenario-csv.md`), in
/// milliseconds.
pub const SLOT_FLOOR_MS: u64 = 5;

/// What is wrong on one line of a test file: the line, its text as written, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub line: usize,
    pub original: String,
    pub why: LocalizedText,
}

/// The commands a test may call: those of every command set the profile names, each name once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandTable {
    /// The id of each command set with its commands, in the profile's order.
    pub sets: Vec<(String, Vec<Command>)>,
}

impl CommandTable {
    /// The names two command sets both define, each with the sets (ADR 0076 decision 12: an
    /// error, no set goes before another).
    pub fn clashes(&self) -> Vec<LocalizedText> {
        let mut owners: BTreeMap<&str, &str> = BTreeMap::new();
        let mut clashes = Vec::new();
        for (set, commands) in &self.sets {
            for command in commands {
                if let Some(first) = owners.insert(&command.name, set) {
                    clashes.push(human_text!(
                        "the command sets {first} and {set} both define {}",
                        "명령어셋 {first}, {set}에 같은 명령이 있음: {}",
                        command.name
                    ));
                }
            }
        }
        clashes
    }

    /// The command of this name with its set's place in [`CommandTable::sets`].
    pub fn find(&self, name: &str) -> Option<(usize, &Command)> {
        self.sets.iter().enumerate().find_map(|(set, (_, all))| {
            all.iter()
                .find(|command| command.name == name)
                .map(|command| (set, command))
        })
    }

    /// The command of this name when it can be used.
    pub fn usable(&self, name: &str) -> Result<(usize, &Command), LocalizedText> {
        let Some((set, command)) = self.find(name) else {
            return Err(human_text!(
                "Unresolved command {name}: no command set of the profile defines it",
                "풀리지 않은 명령 {name}: 프로필의 명령어셋에 없음"
            ));
        };
        match &command.unusable {
            None => Ok((set, command)),
            Some(why) => Err(human_text!(
                |lang| "command {name}: Unavailable ({})",
                "명령 {name}: 쓸 수 없음({})",
                why.text(lang)
            )),
        }
    }
}

/// One argument of a CSV row, read as its parameter's type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Argument {
    pub name: String,
    pub kind: ParamKind,
    /// The value's text: a decimal integer, a decimal number, `true` or `false`, or the text.
    pub text: String,
}

/// One row of a CSV test: one call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CsvCall {
    pub line: usize,
    pub original: String,
    pub command: String,
    pub arguments: Vec<Argument>,
    /// The time cell in milliseconds; 0 when it has no value.
    pub time_ms: u64,
    pub expectation: bool,
}

/// The rows of one `Sequence` of a test, in file order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CsvSlot {
    pub number: u32,
    /// The shared window; `None` when the slot only acts and has no time.
    pub window_ms: Option<u64>,
    pub calls: Vec<CsvCall>,
}

/// The rows of one `TC#`: its slots in rising order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CsvTest {
    pub number: u32,
    /// The line of its first row in the file.
    pub line: usize,
    pub slots: Vec<CsvSlot>,
}

/// The tests of a CSV file in rising order of their numbers, and what keeps it from running.
pub fn read_csv(text: &str, table: &CommandTable) -> (Vec<CsvTest>, Vec<Finding>) {
    let (rows, refused) = cells::read(text);
    let mut findings: Vec<Finding> = refused
        .into_iter()
        .map(|refusal| Finding {
            line: refusal.line,
            why: human_text!(
                |lang| "{}: {}",
                "{}: {}",
                refusal.reason.label(lang),
                refusal.detail_in(lang)
            ),
            original: refusal.original,
        })
        .collect();
    let mut tests: BTreeMap<u32, BTreeMap<u32, Vec<CsvCall>>> = BTreeMap::new();
    for row in rows {
        let call = table.usable(&row.command).and_then(|(_, command)| {
            Ok(CsvCall {
                line: row.line,
                original: row.original.to_owned(),
                command: row.command.clone(),
                arguments: arguments(command, &row.params)?,
                time_ms: row.window,
                expectation: command.expectation,
            })
        });
        match call {
            Ok(call) => tests
                .entry(row.tc)
                .or_default()
                .entry(row.slot)
                .or_default()
                .push(call),
            Err(why) => findings.push(Finding {
                line: row.line,
                original: row.original.to_owned(),
                why,
            }),
        }
    }
    findings.sort_by_key(|finding| finding.line);
    let tests = tests
        .into_iter()
        .map(|(number, slots)| CsvTest {
            number,
            line: slots
                .values()
                .flatten()
                .map(|call| call.line)
                .min()
                .unwrap_or(1),
            slots: slots
                .into_iter()
                .map(|(number, calls)| CsvSlot {
                    number,
                    window_ms: window(&calls),
                    calls,
                })
                .collect(),
        })
        .collect();
    (tests, findings)
}

/// The shared window of a slot (`scenario-csv.md` 「슬롯과 관측 시간」): the longest time of the
/// rows that act, else the longest of the expectations; with an expectation, never 0.
fn window(calls: &[CsvCall]) -> Option<u64> {
    let longest = |expectation: bool| {
        calls
            .iter()
            .filter(|call| call.expectation == expectation)
            .map(|call| call.time_ms)
            .max()
    };
    let judged = longest(true);
    match (longest(false).or(judged), judged) {
        (Some(0), Some(_)) => Some(SLOT_FLOOR_MS),
        (Some(0), None) | (None, _) => None,
        (longest, _) => longest,
    }
}

/// The parameters of a row as the arguments of its command. `-` is no value: the argument is
/// not given.
fn arguments(
    command: &Command,
    params: &[(String, String)],
) -> Result<Vec<Argument>, LocalizedText> {
    let mut given = Vec::new();
    for (name, text) in params {
        let Some(param) = command.params.iter().find(|param| param.name == *name) else {
            return Err(no_such(command, name));
        };
        if text == "-" {
            continue;
        }
        let read = match param.kind {
            ParamKind::Int => integer(text),
            ParamKind::Float => number(text),
            ParamKind::Str => Some(text.clone()),
            ParamKind::Bool => ["true", "false"]
                .contains(&text.as_str())
                .then(|| text.clone()),
        };
        given.push(Argument {
            name: name.clone(),
            kind: param.kind,
            text: read.ok_or_else(|| not_of(param, text))?,
        });
    }
    missing(command, |name| {
        given.iter().any(|argument| argument.name == name)
    })?;
    Ok(given)
}

fn no_such(command: &Command, name: &str) -> LocalizedText {
    human_text!(
        "{} has no argument {name}",
        "{}에 없는 인자: {name}",
        command.name
    )
}

fn not_of(param: &Param, text: &str) -> LocalizedText {
    human_text!(
        "the argument {}={text} is no {}",
        "인자 {}={text}: {} 값이 아님",
        param.name,
        param.kind.as_str()
    )
}

fn missing(command: &Command, given: impl Fn(&str) -> bool) -> Result<(), LocalizedText> {
    match command
        .params
        .iter()
        .find(|param| param.default.is_none() && !given(&param.name))
    {
        None => Ok(()),
        Some(param) => Err(human_text!(
            "{} needs the argument {}",
            "{}에 빠진 인자: {}",
            command.name,
            param.name
        )),
    }
}

/// `0`, a decimal without a leading zero or `0x` and digits, with `-` before it or not, as a
/// decimal.
fn integer(text: &str) -> Option<String> {
    let (sign, digits) = match text.strip_prefix('-') {
        Some(digits) => ("-", digits),
        None => ("", text),
    };
    let value = if let Some(hex) = digits.strip_prefix("0x") {
        let formed = !hex.is_empty() && hex.bytes().all(|byte| byte.is_ascii_hexdigit());
        u64::from_str_radix(formed.then_some(hex)?, 16).ok()?
    } else {
        let formed = digits == "0"
            || (!digits.starts_with('0')
                && !digits.is_empty()
                && digits.bytes().all(|byte| byte.is_ascii_digit()));
        formed.then_some(digits)?.parse::<u64>().ok()?
    };
    Some(format!("{sign}{value}"))
}

fn number(text: &str) -> Option<String> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let (whole, part) = digits.split_once('.').unwrap_or((digits, "0"));
    let formed = |piece: &str| !piece.is_empty() && piece.bytes().all(|byte| byte.is_ascii_digit());
    (formed(whole) && formed(part)).then(|| text.to_owned())
}

/// What a Python test file writes, as its syntax tree says it without running it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outline {
    pub tests: Vec<OutlineTest>,
    pub calls: Vec<OutlineCall>,
    /// The names imported from the command sets that no command set may define, with the line.
    pub imports: Vec<(usize, String)>,
    /// The names called that nothing in the file defines or imports, with the line.
    pub unbound: Vec<(usize, String)>,
}

/// One test function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineTest {
    pub name: String,
    pub line: usize,
    /// The first line of its docstring; its name when there is none.
    pub title: String,
}

/// One call written with a plain name that the file itself does not define.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OutlineCall {
    pub line: usize,
    /// The command's own name (an `as` name is resolved).
    pub name: String,
    pub positional: usize,
    /// `*args` or `**kwargs` is given: the number and the names are not known.
    pub open: bool,
    pub named: Vec<String>,
    /// The literal arguments: the name or place of each, and its Python type.
    pub literals: Vec<(Place, String)>,
}

/// Which argument a literal is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    At(usize),
    Named(String),
}

/// What keeps a Python test from running, in line order.
pub fn check_outline(source: &str, outline: &Outline, table: &CommandTable) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut add = |line: usize, why: LocalizedText| {
        findings.push(Finding {
            line,
            original: source
                .lines()
                .nth(line.saturating_sub(1))
                .unwrap_or("")
                .to_owned(),
            why,
        });
    };
    for (line, name) in &outline.imports {
        if let Err(why) = table.usable(name) {
            add(*line, why);
        }
    }
    for (line, name) in &outline.unbound {
        add(
            *line,
            human_text!(
                "{name} is neither defined nor imported in the file (from hbstudio.commands import *)",
                "파일에서 정의하거나 가져오지 않은 이름: {name}(from hbstudio.commands import *)"
            ),
        );
    }
    for call in &outline.calls {
        let checked = table
            .usable(&call.name)
            .and_then(|(_, command)| check_call(command, call));
        if let Err(why) = checked {
            add(call.line, why);
        }
    }
    findings.sort_by_key(|finding| finding.line);
    findings.dedup();
    findings
}

fn check_call(command: &Command, call: &OutlineCall) -> Result<(), LocalizedText> {
    if call.positional > command.params.len() {
        return Err(human_text!(
            "too many arguments by position for {}: at most {}, not {}",
            "{}의 인자 {}개보다 많이 자리로 줌: {}개",
            command.name,
            command.params.len(),
            call.positional
        ));
    }
    let at = |name: &str| command.params.iter().position(|param| param.name == name);
    for name in &call.named {
        match at(name) {
            None => return Err(no_such(command, name)),
            Some(place) if place < call.positional => {
                return Err(human_text!(
                    "an argument of {} is given twice: {name}",
                    "{}에 두 번 준 인자: {name}",
                    command.name
                ));
            }
            Some(_) => {}
        }
    }
    if !call.open {
        missing(command, |name| {
            call.named.iter().any(|given| given == name)
                || at(name).is_some_and(|place| place < call.positional)
        })?;
    }
    for (place, literal) in &call.literals {
        let param = match place {
            Place::At(place) => command.params.get(*place),
            Place::Named(name) => at(name).and_then(|place| command.params.get(place)),
        };
        let Some(param) = param else { continue };
        let fits = literal == param.kind.as_str()
            || (literal == "int" && param.kind == ParamKind::Float)
            || (literal == "NoneType" && param.optional);
        if !fits {
            return Err(human_text!(
                "the argument {} of {} is {}, not {literal}",
                "{1}의 인자 {0}의 타입은 {2}인데 {literal} 값을 줌",
                param.name,
                command.name,
                param.kind.as_str()
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::signature::read_commands;

    fn table() -> CommandTable {
        let source = "\
def Wait(waitTime: int | None = None): ...
def SendCanMsgOnce(network: str, id: int, data: str): ...
@expectation
def ExpectCanRx(network: str, id: int, data: str | None = None): ...
";
        CommandTable {
            sets: vec![("example.set@1".into(), read_commands(source).unwrap())],
        }
    }

    fn csv(rows: &str) -> (Vec<CsvTest>, Vec<Finding>) {
        let header = "TC#,Sequence,Command,Params,WindowTime,Description";
        read_csv(&format!("{header}\n{rows}"), &table())
    }

    /// Tests and slots run in rising order whatever the file's; the acting rows give the window.
    #[test]
    fn rows_become_tests_and_slots_with_the_shared_window() {
        let (tests, findings) = csv("\
2,1,SendCanMsgOnce,network=A;id=1;data=01,,no time: no slot
1,2,ExpectCanRx,network=B;id=0x10,30,
1,1,SendCanMsgOnce,network=A;id=0x100;data=0102,10,
1,1,ExpectCanRx,network=B;id=256;data=-,99,
2,2,SendCanMsgOnce,network=A;id=1;data=01,,
2,2,ExpectCanRx,network=A;id=1,,the floor
");
        assert_eq!(findings, []);
        let windows: Vec<Vec<_>> = tests
            .iter()
            .map(|test| test.slots.iter().map(|slot| slot.window_ms).collect())
            .collect();
        assert_eq!(windows, [[Some(10), Some(30)], [None, Some(5)]]);
        let judged = &tests[0].slots[0].calls[1];
        assert_eq!(
            (judged.arguments.len(), judged.arguments[1].text.as_str()),
            (2, "256")
        );
    }

    /// A row that does not resolve is refused with its line and its own text.
    #[test]
    fn an_unresolved_row_keeps_its_line_and_text() {
        for (row, why) in [
            ("1,1,Motor,speed=1,,", "Motor"),
            ("1,1,Wait,time=1,,", "time"),
            ("1,1,Wait,waitTime=fast,,", "waitTime=fast"),
            ("1,1,SendCanMsgOnce,network=A;id=1,,", "data"),
        ] {
            let (_, findings) = csv(row);
            assert_eq!((findings[0].line, findings[0].original.as_str()), (2, row));
            assert!(findings[0].why.english.contains(why), "{findings:?}");
        }
    }

    /// A Python call is held against the same signature; a value that is no literal is not
    /// spoken of.
    #[test]
    fn a_python_call_is_checked_by_names_number_and_literal_types() {
        let call = |named: &[&str], literals: &[(&str, &str)]| Outline {
            calls: vec![OutlineCall {
                line: 1,
                name: "SendCanMsgOnce".into(),
                named: named.iter().map(|name| (*name).into()).collect(),
                literals: literals
                    .iter()
                    .map(|(name, kind)| (Place::Named((*name).into()), (*kind).into()))
                    .collect(),
                ..OutlineCall::default()
            }],
            ..Outline::default()
        };
        let check = |outline| check_outline("text", &outline, &table());
        assert_eq!(
            check(call(&["network", "id", "data"], &[("id", "int")])),
            []
        );
        assert_eq!(check(call(&["network", "id"], &[])).len(), 1);
        assert_eq!(check(call(&["network", "id", "data", "x"], &[])).len(), 1);
        let wrong = check(call(&["network", "id", "data"], &[("id", "str")]));
        assert_eq!(wrong[0].original, "text");
    }
}
