//! Python and CSV tests (ADR 0076): the command sets a profile names, read without running them,
//! the tests of a file held against them, and the interpreter its runs start.
//!
//! A command set is a pack. Its signatures are read whatever its permission, so that a file can
//! be checked before the pack is permitted; its code runs only with the permission record of
//! this PC, by the interpreter that record names. Nothing is put in the place of a set that is
//! missing.
pub(crate) mod host;

use std::ffi::OsString;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use hbs_bench::{DutProfile, RunSpec};
use hbs_catalog::Registry;
use hbs_engine::command::Invocation;
use hbs_files::executable_pack::{Files, Interpreter};
use hbs_link::command::{PackProcess, PackProgram, ProcessEvent};
use hbs_machine_store::read::StoreRoot;
use hbs_plan::program::calls::{
    self, CommandTable, CsvTest, Finding, OutlineCall, OutlineTest, Place, check_outline, read_csv,
};
use hbs_plan::program::live::LiveTest;
use hbs_plan::program::signature::{ParamKind, read_commands};
use hbs_schema::language::LocalizedText;
use hbs_schema::{Name, TypeId, human_text};
use hbs_wire::device::Body;
use hbs_wire::program::{CommandSet, Given, Outline, Outlined, Row, Run, Slot, TestBody};

use super::command::host::PROCESS_LIMIT;
use super::command::{launch, launch_trust, located};
use crate::loader::PackFiles;
use crate::text::millis;

/// What the interpreter runs: the product's own code, given to it as an argument.
const RUNNER: &str = include_str!("program/runner.py");
/// Windows takes a command line of 32,767 characters; the rest is for the quoting.
const _: () = assert!(RUNNER.len() < 26_000);

/// [`RUNNER`] as one line: an argument with a line end in it is one that a listing of a process's
/// arguments cannot hold.
fn runner() -> String {
    let mut code = String::from("exec(compile('");
    for character in RUNNER.chars() {
        match character {
            '\\' => code.push_str("\\\\"),
            '\'' => code.push_str("\\'"),
            '\n' => code.push_str("\\n"),
            other => code.push(other),
        }
    }
    code.push_str("', '<hbs>', 'exec'))");
    code
}

/// What the rest of the line of a `test.run` may take besides its body.
const LINE_REST: usize = 4096;

/// The two forms of a test file whose lines the commands of a command set do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Form {
    Python,
    Csv,
}

impl Form {
    /// The form the name of the file at `path` says; `None` for every other test file.
    pub(crate) fn of(path: &Path) -> Option<Form> {
        let extension = path.extension()?.to_str()?;
        if extension.eq_ignore_ascii_case("py") {
            Some(Form::Python)
        } else if extension.eq_ignore_ascii_case("csv") {
            Some(Form::Csv)
        } else {
            None
        }
    }
}

/// How the processes of a file's tests start.
#[derive(Clone, Debug)]
pub(crate) struct Launcher {
    program: PackProgram,
    /// The folder of each command set, held as its permission's digest says it is.
    _files: Vec<Arc<Files>>,
    _interpreter: Arc<Interpreter>,
}

/// The tests of one file: what the plan is made of, and what a run starts for each.
#[derive(Debug)]
pub(crate) struct Tests {
    pub(crate) tests: Vec<LiveTest>,
    pub(crate) findings: Vec<Finding>,
    pub(crate) runs: Vec<Run>,
    /// Why no process of the tests may start, when none may.
    pub(crate) launcher: Result<Launcher, LocalizedText>,
}

/// The command sets of a profile.
struct Sets {
    table: CommandTable,
    members: Vec<Member>,
}

struct Member {
    files: Arc<Files>,
    run: RunSpec,
    file: String,
    /// The place of its folder among the packs the load read.
    at: usize,
}

fn read_sets(
    profile: &DutProfile,
    registry: &Registry,
    packs: &[PackFiles],
) -> Result<Sets, LocalizedText> {
    if profile.command_sets.is_empty() {
        return Err(human_text!(
            "the DUT profile {} names no command set (command_sets)",
            "DUT 프로필 {}에 명령어셋(command_sets)이 없음",
            profile.name.as_str()
        ));
    }
    let mut sets = Sets {
        table: CommandTable::default(),
        members: Vec::new(),
    };
    for id in &profile.command_sets {
        let id = &id.value;
        let (member, commands) = read_set(id, registry, packs).map_err(|why| {
            human_text!(
                |lang| "command set {}: Unavailable ({})",
                "명령어셋 {}: 쓸 수 없음({})",
                id.to_string(),
                why.text(lang)
            )
        })?;
        sets.table.sets.push((id.to_string(), commands));
        sets.members.push(member);
    }
    match sets.table.clashes().into_iter().next() {
        Some(clash) => Err(clash),
        None => Ok(sets),
    }
}

fn read_set(
    id: &TypeId,
    registry: &Registry,
    packs: &[PackFiles],
) -> Result<(Member, Vec<hbs_plan::program::signature::Command>), LocalizedText> {
    let pack = registry
        .packs()
        .iter()
        .find(|pack| pack.selected && pack.id == id.name)
        .ok_or_else(|| {
            human_text!(
                "the project has no pack of this id",
                "프로젝트에 이 id의 팩이 없음"
            )
        })?;
    let major = pack.version.split('.').next();
    if major != Some(id.major.to_string().as_str()) {
        return Err(human_text!(
            "the pack in the project is version {}",
            "프로젝트에 있는 팩의 판은 {}",
            pack.version
        ));
    }
    let (at, place) = located(pack, packs)?;
    let files = Files::read_paired(&place.folder)?;
    if files.digest != pack.digest {
        return Err(human_text!(
            "the files of the pack changed while it was read",
            "읽는 사이에 팩의 파일이 달라짐"
        ));
    }
    let Some(declared) = &files.manifest.command_set else {
        return Err(human_text!(
            "the pack is no command set (no [command_set])",
            "명령어셋 팩이 아님([command_set] 없음)"
        ));
    };
    let (run, file) = (declared.run.clone(), declared.file.value.clone());
    let bytes = &files.member_paired(&file)?.bytes;
    let source = std::str::from_utf8(bytes)
        .map_err(|_| human_text!("{file} is not UTF-8", "UTF-8이 아닌 파일: {file}"))?;
    let commands = read_commands(without_mark(source)).map_err(|(line, why)| {
        human_text!(
            |lang| "{file} line {line}: {}",
            "{file} {line}줄: {}",
            why.text(lang)
        )
    })?;
    let member = Member {
        files: Arc::new(files),
        run,
        file,
        at,
    };
    Ok((member, commands))
}

/// A source without its byte order mark, which is no part of a line.
fn without_mark(source: &str) -> &str {
    source.strip_prefix('\u{feff}').unwrap_or(source)
}

impl Sets {
    /// The start of a process that may load every set: each permitted on this PC, all by one
    /// interpreter.
    fn launcher(
        &self,
        packs: &[PackFiles],
        root: Option<&StoreRoot>,
    ) -> Result<Launcher, LocalizedText> {
        let root = root.ok_or_else(|| {
            human_text!(
                "the run was given no PC store, so no pack permission can be read",
                "실행에 PC 저장소가 주어지지 않아 팩 허용을 읽을 수 없음"
            )
        })?;
        let mut chosen: Option<(PackProgram, Arc<Interpreter>)> = None;
        for member in &self.members {
            let id = member.files.manifest.id.as_str();
            let permitted = || {
                let entry = launch_trust(&member.files, &packs[member.at], root)?;
                let (program, interpreter) = launch(&member.files, entry.as_ref(), &member.run)?;
                let interpreter = interpreter
                    .ok_or_else(|| human_text!("it names no interpreter", "인터프리터가 없음"))?;
                Ok((program, interpreter))
            };
            let (program, interpreter) = permitted().map_err(|why: LocalizedText| {
                human_text!(
                    |lang| "command set {id}: Unavailable ({})",
                    "명령어셋 {id}: 쓸 수 없음({})",
                    why.text(lang)
                )
            })?;
            match &chosen {
                None => chosen = Some((program, Arc::new(interpreter))),
                Some((first, _)) if first.executable == program.executable => {}
                Some(_) => {
                    return Err(human_text!(
                        "the command sets of the profile are permitted with different interpreters",
                        "프로필의 명령어셋들이 서로 다른 인터프리터로 허용되어 있음"
                    ));
                }
            }
        }
        let (mut program, interpreter) = chosen.ok_or_else(|| {
            human_text!(
                "the profile names no command set",
                "프로필에 명령어셋이 없음"
            )
        })?;
        // `-I`: neither the folder it starts in, nor the user's packages, nor any environment
        // variable gives it a module.
        program.args = ["-X", "utf8", "-u", "-B", "-I", "-c"]
            .map(OsString::from)
            .into();
        program.args.push(runner().into());
        Ok(Launcher {
            program,
            _files: self
                .members
                .iter()
                .map(|member| Arc::clone(&member.files))
                .collect(),
            _interpreter: interpreter,
        })
    }

    fn folders(&self) -> Result<Vec<CommandSet>, LocalizedText> {
        self.members
            .iter()
            .map(|member| {
                let folder = member.files.folder();
                let folder = folder.to_str().ok_or_else(|| {
                    human_text!(
                        "the folder of the command set is no Unicode path: {}",
                        "명령어셋 폴더의 경로가 유니코드가 아님: {}",
                        folder.display()
                    )
                })?;
                Ok(CommandSet {
                    folder: folder.to_owned(),
                    file: member.file.clone(),
                })
            })
            .collect()
    }
}

/// The tests of the file whose text is `text`, held against the command sets of `profile`. What
/// does not resolve is a finding on its line; what is wrong with the sets is one on line 1. A
/// CSV file is read here; the syntax of a Python file is read by the permitted interpreter,
/// which runs nothing of it.
pub(crate) fn read(
    form: Form,
    text: &str,
    profile: &DutProfile,
    registry: &Registry,
    packs: &[PackFiles],
    root: Option<&StoreRoot>,
) -> Tests {
    let failed = |why: LocalizedText| Tests {
        tests: Vec::new(),
        findings: vec![Finding {
            line: 1,
            original: String::new(),
            why: why.clone(),
        }],
        runs: Vec::new(),
        launcher: Err(why),
    };
    let text = without_mark(text);
    let sets = match read_sets(profile, registry, packs) {
        Ok(sets) => sets,
        Err(why) => return failed(why),
    };
    let folders = match sets.folders() {
        Ok(folders) => folders,
        Err(why) => return failed(why),
    };
    let launcher = sets.launcher(packs, root);
    let (tests, mut findings) = match form {
        Form::Csv => {
            let (tests, findings) = read_csv(text, &sets.table);
            (csv_tests(tests), findings)
        }
        Form::Python => {
            let outlined = launcher
                .as_ref()
                .map_err(LocalizedText::clone)
                .and_then(|launcher| outline(launcher, text));
            match outlined {
                Ok(outlined) => python_tests(text, outlined, &sets.table),
                Err(why) => {
                    return failed(human_text!(
                        |lang| "the syntax of the Python file: Unavailable ({})",
                        "파이썬 파일의 문법: 쓸 수 없음({})",
                        why.text(lang)
                    ));
                }
            }
        }
    };
    let mut kept = Vec::new();
    let mut runs = Vec::new();
    for (test, body) in tests {
        let run = Run {
            sets: folders.clone(),
            body,
        };
        let length = run.encode().map(|body| body.get().len());
        if !length.is_ok_and(|length| length + LINE_REST <= hbs_rpc::MAX_LINE_BYTES) {
            findings.push(Finding {
                line: test.line,
                original: String::new(),
                why: human_text!(
                    "the test {} is over the limit of a test, bytes: {}",
                    "테스트 {}: 테스트의 상한 {}바이트를 넘음",
                    test.title,
                    hbs_rpc::MAX_LINE_BYTES - LINE_REST
                ),
            });
        }
        kept.push(test);
        runs.push(run);
    }
    Tests {
        tests: kept,
        findings,
        runs,
        launcher,
    }
}

fn csv_tests(tests: Vec<CsvTest>) -> Vec<(LiveTest, TestBody)> {
    tests
        .into_iter()
        .map(|test| {
            let slots = test
                .slots
                .into_iter()
                .map(|slot| Slot {
                    length_ms: slot.window_ms,
                    calls: slot.calls.into_iter().map(row).collect(),
                })
                .collect();
            let live = LiveTest {
                title: test.number.to_string(),
                id: None,
                line: test.line,
            };
            (live, TestBody::Rows(slots))
        })
        .collect()
}

fn row(call: calls::CsvCall) -> Row {
    Row {
        line: number(call.line),
        command: call.command,
        args: call
            .arguments
            .into_iter()
            .map(|argument| {
                let given = match argument.kind {
                    ParamKind::Int => Given::Int(argument.text),
                    ParamKind::Float => Given::Number(argument.text),
                    ParamKind::Bool => Given::Bool(argument.text == "true"),
                    ParamKind::Str => Given::Text(argument.text),
                };
                (argument.name, given)
            })
            .collect(),
        time_ms: call.time_ms,
    }
}

fn number(line: usize) -> u32 {
    u32::try_from(line).unwrap_or(u32::MAX)
}

fn place(line: u32) -> usize {
    usize::try_from(line).unwrap_or(usize::MAX)
}

fn python_tests(
    source: &str,
    outlined: Outlined,
    table: &CommandTable,
) -> (Vec<(LiveTest, TestBody)>, Vec<Finding>) {
    if let Some((line, text)) = outlined.error {
        let original = source.lines().nth(place(line).saturating_sub(1));
        let finding = Finding {
            line: place(line).clamp(1, source.lines().count().max(1)),
            original: original.unwrap_or_default().to_owned(),
            why: human_text!("Python syntax: {text}", "파이썬 문법: {text}"),
        };
        return (Vec::new(), vec![finding]);
    }
    let at_lines = |names: Vec<(u32, String)>| -> Vec<(usize, String)> {
        names
            .into_iter()
            .map(|(line, name)| (place(line), name))
            .collect()
    };
    let outline = calls::Outline {
        tests: outlined
            .tests
            .into_iter()
            .map(|test| OutlineTest {
                name: test.name,
                line: place(test.line),
                title: test.title,
            })
            .collect(),
        calls: outlined
            .calls
            .into_iter()
            .map(|call| OutlineCall {
                line: place(call.line),
                name: call.name,
                positional: place(call.positional),
                open: call.open,
                named: call.named,
                literals: call
                    .literals
                    .into_iter()
                    .map(|(at, kind)| {
                        let at = match at {
                            Ok(at) => Place::At(place(at)),
                            Err(name) => Place::Named(name),
                        };
                        (at, kind)
                    })
                    .collect(),
            })
            .collect(),
        imports: at_lines(outlined.imports),
        unbound: at_lines(outlined.unbound),
    };
    let findings = check_outline(source, &outline, table);
    let tests = outline
        .tests
        .into_iter()
        .map(|test| {
            let body = TestBody::Python {
                source: source.to_owned(),
                test: test.name.clone(),
            };
            let live = LiveTest {
                title: test.title,
                id: Name::new(&test.name),
                line: test.line,
            };
            (live, body)
        })
        .collect();
    (tests, findings)
}

/// The syntax of `source` as the interpreter reads it, within the limit of a process.
fn outline(launcher: &Launcher, source: &str) -> Result<Outlined, LocalizedText> {
    let end = Instant::now() + PROCESS_LIMIT;
    let left = || end.saturating_duration_since(Instant::now());
    let late = || {
        human_text!(
            "the interpreter did not answer within {} of real time",
            "인터프리터가 실제 시간 {} 안에 답하지 않음",
            millis(PROCESS_LIMIT)
        )
    };
    let mut open = Box::pin(PackProcess::open(launcher.program.clone()));
    let mut process = hbs_rpc::wait_until(&mut open, left())
        .map_err(|_| late())?
        .map_err(|fault| fault.words)?;
    let asked = Outline {
        source: source.to_owned(),
    };
    process
        .outline(Invocation(0), &asked)
        .map_err(|fault| fault.words)?;
    loop {
        let mut next = futures::future::poll_fn(|cx| process.poll(cx));
        match hbs_rpc::wait_until(&mut next, left()).map_err(|_| late())? {
            ProcessEvent::Outlined { result, .. } => {
                process.close();
                process.reap_closed(left());
                return result.map_err(|error| error.words());
            }
            ProcessEvent::Closed(fault) => return Err(fault.words),
            _ => {}
        }
    }
}
