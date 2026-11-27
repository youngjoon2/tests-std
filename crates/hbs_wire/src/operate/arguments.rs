//! The arguments of each operation (contract 59, 3): one table, in the order of the operation
//! table, that gives the input schema of `tools/list`, the reading of `tools/call` and of
//! `operate.request`, and the order in which the server writes the arguments it passes on
//! (6.5: the table's order, no optional member that is absent, `debug` only when it is true).

use super::{
    BenchStart, DebugAction, LookSetting, OperateError, Operation, RecordFormat, RunTargetChoice,
    SettingInput, SimulationStart, TOOL_COUNT,
};
use crate::WireError;
use crate::json::{self, Kind as Json, Node, Object};

/// The JSON Schema of one argument.
#[derive(Clone, Copy)]
pub(super) enum Kind {
    /// A text that is not empty: `{"type":"string","minLength":1}`.
    Text,
    /// A page start: `{"type":"integer","minimum":0}`.
    Offset,
    /// A line number from 1: `{"type":"integer","minimum":1}`.
    Line,
    /// `{"type":"boolean"}`.
    Flag,
    /// One spelling of a closed table: `{"type":"string","enum":[...]}`.
    Choice(&'static [&'static str]),
    /// A text or an integer: `{"type":["string","integer"]}`.
    TextOrInteger,
}

/// One argument of an operation.
pub(super) struct Arg {
    pub(super) name: &'static str,
    pub(super) kind: Kind,
    pub(super) required: bool,
}

const fn req(name: &'static str, kind: Kind) -> Arg {
    Arg {
        name,
        kind,
        required: true,
    }
}

const fn opt(name: &'static str, kind: Kind) -> Arg {
    Arg {
        name,
        kind,
        required: false,
    }
}

use Kind::{Choice, Flag, Line, Offset, Text, TextOrInteger};

/// The arguments of every operation, by the index of its row in `OPERATIONS`.
pub(super) const ARGUMENTS: [&[Arg]; TOOL_COUNT] = [
    // get_state
    &[],
    // list_tests
    &[opt("file", Text)],
    // get_diagnostics
    &[opt("file", Text)],
    // get_plan
    &[req("file", Text), opt("profile", Text)],
    // get_run
    &[],
    // list_records
    &[opt("offset", Offset)],
    // get_record
    &[req("id", Text), opt("offset", Offset)],
    // list_packs
    &[],
    // list_profiles
    &[],
    // list_benches
    &[],
    // open_folder
    &[req("path", Text)],
    // new_project
    &[
        req("folder", Text),
        req("project", Text),
        req("profile", Text),
    ],
    // open_example
    &[req("folder", Text)],
    // open_document
    &[req("path", Text)],
    // new_test
    &[req("path", Text)],
    // save_document
    &[req("path", Text)],
    // import_test
    &[req("source", Text), req("target", Text)],
    // export_test
    &[req("source", Text), req("target", Text)],
    // export_record
    &[
        req("id", Text),
        req("format", Choice(RecordFormat::SPELLINGS)),
        req("path", Text),
    ],
    // set_setting
    &[
        req("key", Choice(LookSetting::SPELLINGS)),
        req("value", TextOrInteger),
    ],
    // choose_dut
    &[req("profile", Text)],
    // choose_bench
    &[req("bench", Text)],
    // choose_target
    &[req("target", Choice(RunTargetChoice::SPELLINGS))],
    // start_simulation
    &[
        req("file", Text),
        opt("test", Text),
        opt("tag", Text),
        opt("profile", Text),
        opt("debug", Flag),
    ],
    // debug_control
    &[req("action", Choice(DebugAction::SPELLINGS))],
    // set_breakpoint
    &[req("file", Text), req("line", Line), req("on", Flag)],
    // replay_plan
    &[req("file", Text), opt("profile", Text)],
    // bench_discover
    &[req("driver", Text), req("transport", Text)],
    // bench_connect
    &[],
    // bench_preflight
    &[],
    // start_bench_run
    &[
        req("file", Text),
        opt("test", Text),
        opt("tag", Text),
        opt("debug", Flag),
    ],
    // bench_close
    &[],
    // stop_run
    &[],
    // pause_run
    &[],
    // make_safe
    &[],
];

/// Writes the input schema of the operation at `index` (6.5: closed, `additionalProperties`
/// false).
pub(super) fn write_schema(index: usize, out: &mut Object<'_>) -> Result<(), WireError> {
    let args = ARGUMENTS[index];
    out.string("type", "object");
    out.object("properties", |properties| {
        for arg in args {
            properties.object(arg.name, |schema| {
                match arg.kind {
                    Text => {
                        schema.string("type", "string");
                        schema.number("minLength", 1);
                    }
                    Offset => {
                        schema.string("type", "integer");
                        schema.number("minimum", 0);
                    }
                    Line => {
                        schema.string("type", "integer");
                        schema.number("minimum", 1);
                    }
                    Flag => schema.string("type", "boolean"),
                    Choice(spellings) => {
                        schema.string("type", "string");
                        schema.array("enum", |items| {
                            for spelling in spellings {
                                items.string(spelling);
                            }
                            Ok(())
                        })?;
                    }
                    TextOrInteger => {
                        schema.array("type", |items| {
                            items.string("string");
                            items.string("integer");
                            Ok(())
                        })?;
                    }
                }
                Ok(())
            })?;
        }
        Ok(())
    })?;
    let required: Vec<String> = args
        .iter()
        .filter(|arg| arg.required)
        .map(|arg| arg.name.to_owned())
        .collect();
    if !required.is_empty() {
        out.strings("required", &required);
    }
    out.bool("additionalProperties", false);
    Ok(())
}

/// One argument as read.
enum Got {
    Text(String),
    Unsigned(u64),
    Flag(bool),
    Choice(usize),
    Integer(i64),
}

/// The arguments of one operation as read, by the table's names.
struct Bag {
    args: &'static [Arg],
    got: Vec<Option<Got>>,
}

impl Bag {
    fn get(&self, name: &'static str) -> Option<&Got> {
        let at = self.args.iter().position(|arg| arg.name == name)?;
        self.got.get(at)?.as_ref()
    }

    fn opt_text(&self, name: &'static str) -> Result<Option<String>, OperateError> {
        match self.get(name) {
            None => Ok(None),
            Some(Got::Text(text)) => Ok(Some(text.clone())),
            Some(_) => Err(WireError::WrongType { field: name }.into()),
        }
    }

    fn text(&self, name: &'static str) -> Result<String, OperateError> {
        self.opt_text(name)?
            .ok_or_else(|| WireError::Missing { field: name }.into())
    }

    fn opt_unsigned(&self, name: &'static str) -> Result<Option<u64>, OperateError> {
        match self.get(name) {
            None => Ok(None),
            Some(Got::Unsigned(value)) => Ok(Some(*value)),
            Some(_) => Err(WireError::WrongType { field: name }.into()),
        }
    }

    fn opt_flag(&self, name: &'static str) -> Result<Option<bool>, OperateError> {
        match self.get(name) {
            None => Ok(None),
            Some(Got::Flag(value)) => Ok(Some(*value)),
            Some(_) => Err(WireError::WrongType { field: name }.into()),
        }
    }

    fn flag(&self, name: &'static str) -> Result<bool, OperateError> {
        self.opt_flag(name)?
            .ok_or_else(|| WireError::Missing { field: name }.into())
    }

    /// The value of a closed table by the position of its spelling.
    fn choice<T: Copy>(&self, name: &'static str, all: &[T]) -> Result<T, OperateError> {
        match self.get(name) {
            None => Err(WireError::Missing { field: name }.into()),
            Some(Got::Choice(at)) => all
                .get(*at)
                .copied()
                .ok_or_else(|| WireError::WrongType { field: name }.into()),
            Some(_) => Err(WireError::WrongType { field: name }.into()),
        }
    }

    fn setting(&self, name: &'static str) -> Result<SettingInput, OperateError> {
        match self.get(name) {
            None => Err(WireError::Missing { field: name }.into()),
            Some(Got::Text(text)) => Ok(SettingInput::Text(text.clone())),
            Some(Got::Integer(value)) => Ok(SettingInput::Integer(*value)),
            Some(_) => Err(WireError::WrongType { field: name }.into()),
        }
    }
}

/// Reads the `arguments` object of the operation at `index` (a row of `OPERATIONS`). An unknown
/// member is named by its path `arguments.<key>`.
pub(super) fn read(index: usize, node: &Node<'_>) -> Result<Operation, OperateError> {
    let Json::Object(members) = &node.kind else {
        return Err(WireError::WrongType { field: "arguments" }.into());
    };
    let args = ARGUMENTS[index];
    let mut got: Vec<Option<Got>> = args.iter().map(|_| None).collect();
    for member in members {
        let Some(at) = args.iter().position(|arg| arg.name == member.key) else {
            return Err(OperateError::UnknownMember(format!(
                "arguments.{}",
                member.key
            )));
        };
        let value = read_one(&args[at], &member.value)?;
        if let Some(slot) = got.get_mut(at) {
            *slot = Some(value);
        }
    }
    for (arg, value) in args.iter().zip(&got) {
        if arg.required && value.is_none() {
            return Err(WireError::Missing { field: arg.name }.into());
        }
    }
    build(index, &Bag { args, got })
}

fn read_one(arg: &Arg, node: &Node<'_>) -> Result<Got, OperateError> {
    let field = arg.name;
    let wrong = || OperateError::Wire(WireError::WrongType { field });
    match arg.kind {
        Text => {
            let text = node.string(field)?;
            if text.is_empty() {
                return Err(wrong());
            }
            Ok(Got::Text(text))
        }
        Offset => Ok(Got::Unsigned(node.u64(field)?)),
        Line => {
            let line = node.u32(field)?;
            if line == 0 {
                return Err(wrong());
            }
            Ok(Got::Unsigned(u64::from(line)))
        }
        Flag => Ok(Got::Flag(node.bool(field)?)),
        Choice(spellings) => {
            let text = node.string(field)?;
            spellings
                .iter()
                .position(|spelling| *spelling == text)
                .map(Got::Choice)
                .ok_or_else(wrong)
        }
        TextOrInteger => match node.kind {
            Json::String => Ok(Got::Text(node.string(field)?)),
            Json::Number => Ok(Got::Integer(node.i64(field)?)),
            _ => Err(wrong()),
        },
    }
}

/// The operation at `index` from its arguments as read.
fn build(index: usize, bag: &Bag) -> Result<Operation, OperateError> {
    let operation = match index {
        0 => Operation::GetState,
        1 => Operation::ListTests {
            file: bag.opt_text("file")?,
        },
        2 => Operation::GetDiagnostics {
            file: bag.opt_text("file")?,
        },
        3 => Operation::GetPlan {
            file: bag.text("file")?,
            profile: bag.opt_text("profile")?,
        },
        4 => Operation::GetRun,
        5 => Operation::ListRecords {
            offset: bag.opt_unsigned("offset")?,
        },
        6 => Operation::GetRecord {
            id: bag.text("id")?,
            offset: bag.opt_unsigned("offset")?,
        },
        7 => Operation::ListPacks,
        8 => Operation::ListProfiles,
        9 => Operation::ListBenches,
        10 => Operation::OpenFolder {
            path: bag.text("path")?,
        },
        11 => Operation::NewProject {
            folder: bag.text("folder")?,
            project: bag.text("project")?,
            profile: bag.text("profile")?,
        },
        12 => Operation::OpenExample {
            folder: bag.text("folder")?,
        },
        13 => Operation::OpenDocument {
            path: bag.text("path")?,
        },
        14 => Operation::NewTest {
            path: bag.text("path")?,
        },
        15 => Operation::SaveDocument {
            path: bag.text("path")?,
        },
        16 => Operation::ImportTest {
            source: bag.text("source")?,
            target: bag.text("target")?,
        },
        17 => Operation::ExportTest {
            source: bag.text("source")?,
            target: bag.text("target")?,
        },
        18 => Operation::ExportRecord {
            id: bag.text("id")?,
            format: bag.choice("format", RecordFormat::ALL)?,
            path: bag.text("path")?,
        },
        19 => Operation::SetSetting {
            key: bag.choice("key", LookSetting::ALL)?,
            value: bag.setting("value")?,
        },
        20 => Operation::ChooseDut {
            profile: bag.text("profile")?,
        },
        21 => Operation::ChooseBench {
            bench: bag.text("bench")?,
        },
        22 => Operation::ChooseTarget {
            target: bag.choice("target", RunTargetChoice::ALL)?,
        },
        23 => Operation::StartSimulation(SimulationStart {
            file: bag.text("file")?,
            test: bag.opt_text("test")?,
            tag: bag.opt_text("tag")?,
            profile: bag.opt_text("profile")?,
            // 3.3: `debug` is false when it is not given.
            debug: bag.opt_flag("debug")?.unwrap_or(false),
        }),
        24 => Operation::DebugControl {
            action: bag.choice("action", DebugAction::ALL)?,
        },
        25 => Operation::SetBreakpoint {
            file: bag.text("file")?,
            line: match bag.opt_unsigned("line")? {
                Some(line) => {
                    u32::try_from(line).map_err(|_| WireError::WrongType { field: "line" })?
                }
                None => return Err(WireError::Missing { field: "line" }.into()),
            },
            on: bag.flag("on")?,
        },
        26 => Operation::ReplayPlan {
            file: bag.text("file")?,
            profile: bag.opt_text("profile")?,
        },
        27 => Operation::BenchDiscover {
            driver: bag.text("driver")?,
            transport: bag.text("transport")?,
        },
        28 => Operation::BenchConnect,
        29 => Operation::BenchPreflight,
        30 => Operation::StartBenchRun(BenchStart {
            file: bag.text("file")?,
            test: bag.opt_text("test")?,
            tag: bag.opt_text("tag")?,
            // 3.4: as `start_simulation`.
            debug: bag.opt_flag("debug")?.unwrap_or(false),
        }),
        31 => Operation::BenchClose,
        32 => Operation::StopRun,
        33 => Operation::PauseRun,
        34 => Operation::MakeSafe,
        _ => {
            return Err(WireError::Unencodable {
                detail: format!("no operation at row {index}"),
            }
            .into());
        }
    };
    Ok(operation)
}

/// Writes the arguments of `operation` in the table's order: no optional member that is
/// absent, `debug` only when it is true (6.5). The text is read back with [`read`]; an
/// operation that would not read back as itself (an empty text, line 0) is not written.
pub(super) fn write(operation: &Operation) -> Result<String, OperateError> {
    let text = json::object(|out| {
        put(operation, out);
        Ok(())
    })?;
    let node = json::read(&text)?;
    match read(operation.index(), &node) {
        Ok(read_back) if read_back == *operation => Ok(text),
        Ok(_) | Err(_) => Err(WireError::Unencodable {
            detail: format!(
                "the arguments of {} do not read back as themselves",
                operation.name()
            ),
        }
        .into()),
    }
}

fn put(operation: &Operation, out: &mut Object<'_>) {
    let text = |out: &mut Object<'_>, name: &str, value: &str| out.string(name, value);
    let maybe = |out: &mut Object<'_>, name: &str, value: &Option<String>| {
        if let Some(value) = value {
            out.string(name, value);
        }
    };
    match operation {
        Operation::GetState
        | Operation::GetRun
        | Operation::ListPacks
        | Operation::ListProfiles
        | Operation::ListBenches
        | Operation::BenchConnect
        | Operation::BenchPreflight
        | Operation::BenchClose
        | Operation::StopRun
        | Operation::PauseRun
        | Operation::MakeSafe => {}
        Operation::ListTests { file } | Operation::GetDiagnostics { file } => {
            maybe(out, "file", file);
        }
        Operation::GetPlan { file, profile } | Operation::ReplayPlan { file, profile } => {
            text(out, "file", file);
            maybe(out, "profile", profile);
        }
        Operation::ListRecords { offset } => {
            if let Some(offset) = offset {
                out.number("offset", offset);
            }
        }
        Operation::GetRecord { id, offset } => {
            text(out, "id", id);
            if let Some(offset) = offset {
                out.number("offset", offset);
            }
        }
        Operation::OpenFolder { path }
        | Operation::OpenDocument { path }
        | Operation::NewTest { path }
        | Operation::SaveDocument { path } => text(out, "path", path),
        Operation::NewProject {
            folder,
            project,
            profile,
        } => {
            text(out, "folder", folder);
            text(out, "project", project);
            text(out, "profile", profile);
        }
        Operation::OpenExample { folder } => text(out, "folder", folder),
        Operation::ImportTest { source, target } | Operation::ExportTest { source, target } => {
            text(out, "source", source);
            text(out, "target", target);
        }
        Operation::ExportRecord { id, format, path } => {
            text(out, "id", id);
            text(out, "format", format.as_str());
            text(out, "path", path);
        }
        Operation::SetSetting { key, value } => {
            text(out, "key", key.as_str());
            match value {
                SettingInput::Text(value) => text(out, "value", value),
                SettingInput::Integer(value) => out.number("value", value),
            }
        }
        Operation::ChooseDut { profile } => text(out, "profile", profile),
        Operation::ChooseBench { bench } => text(out, "bench", bench),
        Operation::ChooseTarget { target } => text(out, "target", target.as_str()),
        Operation::StartSimulation(start) => {
            text(out, "file", &start.file);
            maybe(out, "test", &start.test);
            maybe(out, "tag", &start.tag);
            maybe(out, "profile", &start.profile);
            if start.debug {
                out.bool("debug", true);
            }
        }
        Operation::DebugControl { action } => text(out, "action", action.as_str()),
        Operation::SetBreakpoint { file, line, on } => {
            text(out, "file", file);
            out.number("line", line);
            out.bool("on", *on);
        }
        Operation::BenchDiscover { driver, transport } => {
            text(out, "driver", driver);
            text(out, "transport", transport);
        }
        Operation::StartBenchRun(start) => {
            text(out, "file", &start.file);
            maybe(out, "test", &start.test);
            maybe(out, "tag", &start.tag);
            if start.debug {
                out.bool("debug", true);
            }
        }
    }
}
