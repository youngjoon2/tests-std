//! `hbs run`: load, check, run under the simulator, record, fold and show (`hbs_cli.md`
//! sections 6 and 20.7).

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use hbs_engine::EngineError;
use hbs_plan::{
    ImageFact, ImageState, Plan, PreflightInput, PreflightKind, PreflightTarget, Refusal,
    RunnablePlan, preflight,
};
use hbs_record::{
    DutRef, Event, EventBody, ExitCode, Header, InputKind, InputRef, PreflightRefusal,
    RECORD_VERSION, RefusalStage, Refused, RefusedAbout, RefusedDiagnostic, RefusedPlace, RoleRef,
    Tool, exit_code, fold,
};
use hbs_run_store::{RunStore, StoreError, create_run, read_run};
use hbs_schema::{Diagnostic, DiagnosticData, Digest, Severity, Source};
use hbs_text::TextDocument;

use crate::command::RunRequest;
use crate::diagnostic::place;
use crate::error::CliError;
use crate::install::Install;
use crate::limits::HostLimits;
use crate::load_text;
use crate::loader::{self, Inputs, Loaded, Request, Tests};
use crate::output;
use crate::run_inputs::{self, ForSimulator, RunFile, Stopped};
use crate::session::{self, Host, Launch};
use crate::text::{self, RECORD_FILE, say};
use crate::utc;

/// How many run ids are tried in one `out` (`hbs_cli.md` 6.1). The folder name holds the
/// second the run started, so only runs started in the same second in the same `out` meet; the
/// last `Exists` is the error.
const RUN_ID_TRIES: u32 = 16;

/// `tool.name` of the header (`hbs_record.md` 4.2).
const TOOL_NAME: &str = "hbs";

/// What a simulation run checks (design 7): `checked` of the header.
const CHECKED: [&str; 3] = ["test", "plan", "engine"];

/// Runs one request in the order of `hbs_cli.md` 6.1 as 20.7 widens it: loads and checks the
/// inputs with the loader of 20.4 (A0 to A12), writes the run folder, its inputs and its header
/// (20.8), refuses a plan that does not pass the plan's checks or preflight, drives the engine
/// against `hbs-sim.exe` over the tests the selection chose, reads the record back, folds it,
/// writes the result lines to `out` and returns the folded exit code. When `out` fails, the
/// error [`CliError::Output`] carries that same folded code: the exit code is the record's
/// either way. Diagnostics and every error message go to `err` (`hbs_cli.md` 7, 8 and 20.9).
///
/// `tool_version` is the version of `hbs.exe` that the record header and the `initialize`
/// request carry.
pub fn run(
    request: &RunRequest,
    install: &Install,
    limits: &HostLimits,
    tool_version: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<ExitCode, CliError> {
    if request.expected.is_some() {
        return Err(crate::stage_three::pending("engine inputs", err));
    }
    if !request.images.is_empty() || request.require.is_some() {
        return Err(crate::stage_three::pending("run options", err));
    }
    // 0 to 6: A0 to A10.
    let Loaded {
        plan,
        out: parent,
        inputs,
        ..
    } = loader::load(
        &Request {
            tests: Tests::Run(&request.tests),
            dut: &request.dut,
            out: Some(&request.out),
        },
        install,
        err,
    )?;
    let Some(parent) = parent else {
        unreachable!("the loader makes the `out` it is given absolute")
    };
    // A11, A12 and the paths of the header: load errors, written after the diagnostics the
    // loader wrote; no folder exists yet.
    let said = |err: &mut dyn Write, stopped: Stopped| {
        say(err, &stopped.message);
        stopped.error
    };
    // Whether the plan passes its checks: the diagnostics that would refuse it are those the
    // `refused` line holds (step 8).
    let checked = refusing(&plan, &inputs.plan_files).is_empty();
    let simulator =
        run_inputs::for_simulator(&inputs, checked).map_err(|stopped| said(err, stopped))?;
    let files =
        run_inputs::run_files(&inputs, &simulator.types).map_err(|stopped| said(err, stopped))?;
    let input_digest = run_inputs::input_digest(&inputs);

    // 7: the run folder, the inputs in the order of the header, the units input, the header.
    let source = request.target.source();
    let started_utc = utc::now();
    let mut store = match create_folder(&parent, &started_utc, source) {
        Ok(store) => store,
        Err((error, tried)) => {
            say(err, &text::store(&error, &tried.join(RECORD_FILE)));
            return Err(CliError::Store(error));
        }
    };
    let folder = store.folder().to_path_buf();
    let mut stored: Vec<PathBuf> = Vec::new();
    for file in &files {
        match store.store_input(&file.file.bytes, &file.file.digest) {
            Ok(path) => stored.push(path),
            Err(error) => return Err(stop(err, &folder, error)),
        }
    }
    let units = match &simulator.units_input {
        None => None,
        Some((bytes, digest)) => match store.store_input(bytes, digest) {
            Ok(path) => Some((digest, path)),
            Err(error) => return Err(stop(err, &folder, error)),
        },
    };
    let header = header(
        &HeaderOf {
            request,
            inputs: &inputs,
            simulator: &simulator,
            files: &files,
            plan: &plan,
            input_digest,
            tool_version,
            source,
            started_utc,
        },
        store.run(),
    );
    if let Err(error) = store.append(&EventBody::Header(header)) {
        return Err(stop(err, &folder, error));
    }
    let args = arguments(&files, &stored, units);
    drop(files);

    let mut host = Host {
        store,
        err,
        limits: *limits,
    };
    let Inputs {
        snapshot,
        profile,
        model,
        images,
        plan_files,
        ..
    } = inputs;
    match plan.into_runnable() {
        // 8: the plan's checks refused it.
        Err(plan) => {
            let diagnostics = refusing(&plan, &plan_files);
            let count = diagnostics.len();
            host.append(&EventBody::Refused(Refused {
                stage: RefusalStage::Preflight,
                diagnostics,
                preflight: Vec::new(),
            }))
            .map_err(|error| host.store_failed(error))?;
            host.tail()?;
            say(host.err, &text::refused(count));
        }
        Ok(runnable) => {
            // 8: preflight (20.7). It opens nothing and reads no file.
            let checked = preflight(
                &runnable,
                &PreflightInput {
                    target: PreflightTarget::Simulated {
                        model: model.as_ref().map(|(_, model)| model),
                    },
                    registry: &snapshot.registry,
                    dut: &profile,
                    images: &images,
                    selection: &request.selection,
                },
            );
            if !checked.refusals.is_empty() {
                let refusals = checked
                    .refusals
                    .iter()
                    .map(|refusal| preflight_refusal(runnable.plan(), &plan_files, refusal))
                    .collect();
                host.append(&EventBody::Refused(Refused {
                    stage: RefusalStage::Preflight,
                    diagnostics: Vec::new(),
                    preflight: refusals,
                }))
                .map_err(|error| host.store_failed(error))?;
                host.tail()?;
                for refusal in &checked.refusals {
                    say(host.err, &refusal_line(&images, refusal));
                }
            } else if runnable.plan().tests().is_empty() {
                // 9: nothing to run.
                host.tail()?;
                say(host.err, text::no_tests());
            } else {
                // 9 to 13: the tests preflight chose, with the images' facts. A selection that
                // chose none of the plan's tests is no refusal: the run runs nothing, and a line
                // says why (8.5).
                if checked.selected.is_empty() {
                    say(host.err, text::nothing_selected());
                }
                let runnable = chosen(&mut host, runnable, checked.selected, images)?;
                let launch = Launch {
                    target: request.target,
                    sim_host: install.sim_host(),
                    args,
                    manifest: simulator.manifest.hex(),
                    tool_version,
                };
                session::run(
                    &mut host,
                    launch,
                    runnable,
                    Arc::clone(&snapshot.registry),
                    Arc::new(profile),
                )?;
            }
        }
    }
    let Host { store, err, .. } = host;
    drop(store);
    // 14.
    show(&folder, out, err)
}

/// What the header is made of (`hbs_cli.md` 6.3, 20.8).
struct HeaderOf<'a> {
    request: &'a RunRequest,
    inputs: &'a Inputs,
    simulator: &'a ForSimulator,
    files: &'a [RunFile<'a>],
    plan: &'a Plan,
    input_digest: Digest,
    tool_version: &'a str,
    source: Source,
    started_utc: String,
}

/// The header of the run `run` (`hbs_cli.md` 6.3 as 20.8 widens it): the run's profile by its
/// name and its leaf file, the registry content digest, the inputs in the order of 20.8, the
/// plan's roles, the selected packs and the places not read, the packs' units, the selection
/// as written and the hashed images.
fn header(of: &HeaderOf<'_>, run: &str) -> Header {
    let Some(leaf) = of.inputs.dut.first() else {
        unreachable!("a profile chain the loader read has its leaf")
    };
    Header {
        arming: None,
        bench: None,

        record: RECORD_VERSION,
        protocol: hbs_wire::PROTOCOL,
        tool: Tool {
            name: TOOL_NAME.to_owned(),
            version: of.tool_version.to_owned(),
        },
        run: run.to_owned(),
        started_utc: of.started_utc.clone(),
        target: of.source,
        clock: of.request.target.clock(),
        checked: CHECKED.iter().map(|word| (*word).to_owned()).collect(),
        dut: DutRef {
            name: of.inputs.profile.name.clone(),
            input: leaf.digest.clone(),
        },
        sim_model: of
            .inputs
            .model
            .as_ref()
            .map(|(model, _)| model.digest.clone()),
        registry: of.inputs.snapshot.content.clone(),
        input_digest: of.input_digest.clone(),
        inputs: of
            .files
            .iter()
            .map(|file| InputRef {
                kind: file.kind,
                path: file.text.clone(),
                input: file.file.digest.clone(),
            })
            .collect(),
        roles: of
            .plan
            .roles()
            .iter()
            .map(|role| RoleRef {
                verification: Vec::new(),

                role: role.role.clone(),
                type_id: role.type_id.clone(),
                source: of.source,
                driver: None,
            })
            .collect(),
        flags: Vec::new(),
        packs: run_inputs::packs(&of.inputs.snapshot.registry),
        units: of.simulator.units.clone(),
        selection: run_inputs::selection(&of.request.selection),
        images: run_inputs::images(&of.inputs.images),
    }
}

/// The runnable plan the engine gets (`hbs_cli.md` 20.7, steps 9 and 12): the tests preflight
/// chose (skipped ones among them) and the images' facts for the guard's region check. A list
/// the plan does not take is a defect of the host, since preflight gives the indices of the
/// plan's tests in its order: it stops the run as an engine error does (8.4, exit code 4), and
/// the record has no tail.
fn chosen(
    host: &mut Host<'_, '_>,
    runnable: RunnablePlan,
    selected: Vec<usize>,
    images: Vec<ImageFact>,
) -> Result<RunnablePlan, CliError> {
    match runnable.with_images(images).with_selected(selected.clone()) {
        Ok(runnable) => Ok(runnable),
        Err(_) => {
            let error = EngineError::UnexpectedInput {
                detail: format!("the plan does not take the tests preflight chose: {selected:?}"),
            };
            let folder = host.store.folder().to_path_buf();
            say(host.err, &text::engine(&error));
            say(host.err, &text::incomplete(&folder));
            Err(CliError::Engine(error))
        }
    }
}

/// The diagnostics that refused the plan, as the `refused` line holds them (`hbs_record.md`
/// 4.2, 19.2): those of severity error or unresolved, of the first test file and then of every
/// other file of the plan (`Plan::foreign_diagnostics`), each with its file's digest and its
/// place in that file.
fn refusing(plan: &Plan, files: &[(PathBuf, TextDocument)]) -> Vec<RefusedDiagnostic> {
    let first = plan.diagnostics().iter().map(|diagnostic| (0, diagnostic));
    let foreign = plan
        .foreign_diagnostics()
        .iter()
        .map(|(file, diagnostic)| (*file, diagnostic));
    first
        .chain(foreign)
        .filter(|(_, diagnostic)| {
            matches!(diagnostic.severity, Severity::Error | Severity::Unresolved)
        })
        .map(|(file, diagnostic)| {
            let (digest, document) = plan_file(plan, files, file);
            refused(digest, document, diagnostic)
        })
        .collect()
}

/// The digest and the text of the plan's file `file` (`Plan::files`).
fn plan_file<'a>(
    plan: &'a Plan,
    files: &'a [(PathBuf, TextDocument)],
    file: u32,
) -> (&'a Digest, &'a TextDocument) {
    let index = usize::try_from(file).ok();
    let digest = index.and_then(|index| plan.files().get(index));
    let document = index.and_then(|index| files.get(index));
    match (digest, document) {
        (Some(digest), Some((_, document))) => (digest, document),
        _ => unreachable!("the plan's file {file} is no file the loader read"),
    }
}

/// One refusal of preflight as the `refused` line holds it (`hbs_record.md` 18.1, `hbs_plan.md`
/// 6.3): its kind's spelling, its subject, and the place of its line when it names one. No
/// place is made up for a refusal that names no line.
fn preflight_refusal(
    plan: &Plan,
    files: &[(PathBuf, TextDocument)],
    refusal: &Refusal,
) -> PreflightRefusal {
    PreflightRefusal {
        kind: refusal.kind.as_str().to_owned(),
        subject: refusal.subject.clone(),
        place: refusal.source.as_ref().map(|source| {
            let (digest, document) = plan_file(plan, files, source.file);
            RefusedPlace {
                input: digest.clone(),
                position: place(document, source.range.start),
                range: source.range,
            }
        }),
    }
}

/// The line of one refusal of preflight on the error stream (20.9, S2-C decisions 51 C5): its
/// kind's spelling and its subject. A refusal `image-unreadable` of an image of the profile (one
/// that names no line, whose subject is the image's name) ends with what the image's fact says;
/// no other refusal does, whatever its subject (a role and an image of the profile can have the
/// same name: the fact belongs to the image, F6). The place of a refusal that names a line is
/// in the record's `refused` line, not on this line.
fn refusal_line(images: &[ImageFact], refusal: &Refusal) -> String {
    let detail = if refusal.kind == PreflightKind::ImageUnreadable && refusal.source.is_none() {
        images.iter().find_map(|fact| match &fact.state {
            ImageState::Unreadable { detail } if fact.name.as_str() == refusal.subject => {
                Some(detail.as_str())
            }
            _ => None,
        })
    } else {
        None
    };
    load_text::refusal(refusal.kind, &refusal.subject, detail)
}

/// One diagnostic that refused the plan, as the `refused` line holds it (`hbs_record.md` 4.2,
/// 19.2): the file, the place, the severity, the layer, the kind and the diagnostic's data.
/// The limit note comes from `Limit` and from the limit of `Profile` (a limit of a listed
/// profile, HB-12); the profile of `Profile`, the profile and the name of `SafeOrder` and the
/// earlier file of `File` go to `about` (S2-C decisions 39 item 2, `fix.md` C3). Nothing of the
/// data is dropped.
fn refused(input: &Digest, document: &TextDocument, diagnostic: &Diagnostic) -> RefusedDiagnostic {
    let (exceeded, about) = match &diagnostic.data {
        DiagnosticData::None => (None, None),
        DiagnosticData::Limit(note) => (Some(note.clone().into()), None),
        DiagnosticData::Profile { profile, limit } => (
            limit.clone().map(Into::into),
            Some(RefusedAbout::Profile(profile.clone())),
        ),
        DiagnosticData::SafeOrder { profile, role } => (
            None,
            Some(RefusedAbout::SafeOrder {
                profile: profile.clone(),
                name: role.clone(),
            }),
        ),
        DiagnosticData::File { input } => (None, Some(RefusedAbout::File(input.clone()))),
        // `DiagnosticData` is `#[non_exhaustive]`. The contract that adds a data arm adds its
        // `RefusedAbout` arm and this match arm with it (`hbs_record.md` 19.2).
        _ => (None, None),
    };
    RefusedDiagnostic {
        input: input.clone(),
        position: place(document, diagnostic.range.start),
        range: diagnostic.range,
        severity: diagnostic.severity,
        layer: diagnostic.layer,
        kind: diagnostic.kind.0.to_owned(),
        exceeded,
        about,
    }
}

/// A store error once the run folder exists, before the record says anything: its message,
/// the line that says the record is incomplete, the error.
fn stop(err: &mut dyn Write, folder: &Path, error: StoreError) -> CliError {
    say(err, &text::store(&error, &folder.join(RECORD_FILE)));
    say(err, &text::incomplete(folder));
    CliError::Store(error)
}

/// The run folder in `parent`: run ids from `00000001` up, the next on `Exists`, at most
/// [`RUN_ID_TRIES`]. `Err` holds the folder that was tried last.
fn create_folder(
    parent: &Path,
    started_utc: &str,
    source: Source,
) -> Result<RunStore, (StoreError, PathBuf)> {
    let mut attempt = 1;
    loop {
        let run = format!("{attempt:08x}");
        let tried = parent.join(format!("{started_utc}-{run}"));
        match create_run(parent, started_utc, &run, source) {
            Ok(store) => return Ok(store),
            Err(StoreError::Exists { .. }) if attempt < RUN_ID_TRIES => attempt += 1,
            Err(error) => return Err((error, tried)),
        }
    }
}

/// The arguments of `hbs-sim.exe` (`hbs_cli.md` 6.4, 20.8, `hbs_sim.md` 18.1): a type file per
/// type A11 gives, the units input when there is one, the files of the profile chain (leaf
/// first), then the model when there is one, each `--input <kind> <digest> <path in the input
/// store>`. The simulator reads the bytes the host digested.
fn arguments(
    files: &[RunFile<'_>],
    stored: &[PathBuf],
    units: Option<(&Digest, PathBuf)>,
) -> Vec<OsString> {
    let group = |wanted: InputKind, word: &'static str| {
        files
            .iter()
            .zip(stored)
            .filter(move |(file, _)| file.kind == wanted)
            .flat_map(move |(file, path)| argument(word, &file.file.digest, path))
    };
    let units = units
        .into_iter()
        .flat_map(|(digest, path)| argument("units", digest, &path));
    group(InputKind::Type, "type")
        .chain(units)
        .chain(group(InputKind::Dut, "dut"))
        .chain(group(InputKind::Sim, "sim"))
        .collect()
}

/// One input group of the arguments.
fn argument(kind: &str, digest: &Digest, path: &Path) -> [OsString; 4] {
    [
        OsString::from("--input"),
        OsString::from(kind),
        OsString::from(digest.as_str()),
        path.as_os_str().to_os_string(),
    ]
}

/// Step 14: the record read back and folded, the result lines on `out`, the folded exit code
/// (`hbs_cli.md` 6.1, 6.2, 7.1).
fn show(folder: &Path, out: &mut dyn Write, err: &mut dyn Write) -> Result<ExitCode, CliError> {
    let record = folder.join(RECORD_FILE);
    let read = read_run(folder).map_err(|error| stop(err, folder, error))?;
    let result = fold(&read.events).map_err(|error| {
        say(err, &text::fold(&error, &record));
        CliError::Fold(error)
    })?;
    let torn = read.trailing.is_some();
    let code = if torn {
        ExitCode::Unconfirmed
    } else {
        exit_code(&result)
    };
    let header = match read.events.first() {
        Some(Event {
            body: EventBody::Header(header),
            ..
        }) => header,
        _ => unreachable!("fold takes no record whose first line is no header"),
    };
    let mut text = String::new();
    for line in output::lines(&result, header.sim_model.is_some(), &header.inputs, folder) {
        text.push_str(&line);
        text.push('\n');
    }
    let written = out.write_all(text.as_bytes()).and_then(|()| out.flush());
    if torn {
        say(err, &text::torn(&record));
    }
    match written {
        Ok(()) => Ok(code),
        Err(error) => {
            let detail = error.to_string();
            say(err, &text::output(&detail));
            Err(CliError::Output { detail, code })
        }
    }
}

#[cfg(test)]
mod tests {
    //! The run folder's id (`hbs_cli.md` 6.1, step 7): `00000001` first, the next on `Exists`,
    //! 16 tries. The slips these catch: ids that are not 8 hex digits, a first id other than 1,
    //! one try too many or too few, and an existing folder that is reused. And the data of a
    //! `refused` line and the line of a refusal of preflight (20.9); their slips are on them.

    use std::fs;

    use hbs_plan::{ImageFact, ImageState, PreflightKind, Refusal};
    use hbs_record::RefusedAbout;
    use hbs_run_store::StoreError;
    use hbs_schema::{
        Diagnostic, DiagnosticData, DiagnosticKind, Digest, Layer, LimitNote, Name, Quantity,
        Severity, Source, UnitTable,
    };
    use hbs_testkit::scratch_dir;
    use hbs_text::{ByteRange, Position, TextDocument};

    use super::{create_folder, refusal_line, refused};

    const STARTED: &str = "20261120T010203Z";

    // Slips (`fix.md` C3, HB-12): the limit note of a finding against a listed profile
    // (`Profile` with a limit) dropped from the `refused` line, a note made up for data that
    // holds none, another place than the start of the range; the profile of `Profile`, the
    // profile or the name of `SafeOrder` (or the two swapped), the file of `File` dropped or
    // put in another arm, an `about` made up for `None` and `Limit`.
    #[test]
    fn a_refused_line_keeps_the_data_of_its_diagnostic() {
        let units = UnitTable::product();
        let note = LimitNote {
            limit: "rail.vbat.max".to_owned(),
            limit_kind: Name::new("voltage").unwrap(),
            bound: Quantity::parse("16 V", &units).unwrap(),
            got: Quantity::parse("20V", &units).unwrap(),
            from: "arg:voltage".to_owned(),
        };
        // Line 2 starts at byte 17; `20V` starts at byte 34, its column 18.
        let document = TextDocument::parse(b"uses supply main\nmain.set voltage=20V\n").unwrap();
        let input = Digest::new(&format!("sha256:{}", "c".repeat(64))).unwrap();
        let finding = |data: DiagnosticData| Diagnostic {
            severity: Severity::Error,
            layer: Layer::Binding,
            kind: DiagnosticKind("limit-exceeded"),
            range: ByteRange { start: 34, end: 37 },
            message: "the message".to_owned(),
            data,
        };
        let ecu_b = Name::new("ecu_b").unwrap();
        let listed = refused(
            &input,
            &document,
            &finding(DiagnosticData::Profile {
                profile: ecu_b.clone(),
                limit: Some(note.clone()),
            }),
        );
        assert_eq!(listed.exceeded, Some(note.clone().into()));
        assert_eq!(listed.input, input);
        assert_eq!(
            listed.position,
            Position {
                line: 2,
                column: 18
            }
        );
        assert_eq!(listed.kind, "limit-exceeded");
        assert_eq!(listed.about, Some(RefusedAbout::Profile(ecu_b.clone())));
        let run = refused(
            &input,
            &document,
            &finding(DiagnosticData::Limit(note.clone())),
        );
        assert_eq!(run.exceeded, Some(note.into()));
        assert_eq!(run.about, None);
        let earlier = Digest::new(&format!("sha256:{}", "d".repeat(64))).unwrap();
        let fan = Name::new("fan").unwrap();
        for (data, about) in [
            (DiagnosticData::None, None),
            (
                DiagnosticData::Profile {
                    profile: ecu_b.clone(),
                    limit: None,
                },
                Some(RefusedAbout::Profile(ecu_b.clone())),
            ),
            (
                DiagnosticData::SafeOrder {
                    profile: ecu_b.clone(),
                    role: fan.clone(),
                },
                Some(RefusedAbout::SafeOrder {
                    profile: ecu_b,
                    name: fan,
                }),
            ),
            (
                DiagnosticData::File {
                    input: earlier.clone(),
                },
                Some(RefusedAbout::File(earlier)),
            ),
        ] {
            let line = refused(&input, &document, &finding(data.clone()));
            assert_eq!(line.exceeded, None, "{data:?}");
            assert_eq!(line.about, about, "{data:?}");
            // The finding's own file stays the line's `in`.
            assert_eq!(line.input, input, "{data:?}");
        }
    }

    // F6 (S2-C decisions 51): a role and an image of the profile can have the same name, and
    // only the refusal `image-unreadable` of the image ends with what the image's fact says.
    // Slips: the detail put on any refusal that names no line and whose subject is the image's
    // name (`cannot-simulate` of a role without a twin is one), or dropped from the image's
    // refusal; a detail taken from a fact of another image or from a fact that is not
    // `Unreadable`.
    #[test]
    fn only_the_refusal_of_an_unreadable_image_says_what_its_fact_says() {
        let images = [
            ImageFact {
                name: Name::new("fw").unwrap(),
                state: ImageState::Unreadable {
                    detail: "빈 파일".to_owned(),
                },
            },
            ImageFact {
                name: Name::new("app").unwrap(),
                state: ImageState::Missing,
            },
        ];
        let refusal = |kind: PreflightKind, subject: &str| Refusal {
            kind,
            source: None,
            subject: subject.to_owned(),
        };
        assert_eq!(
            refusal_line(&images, &refusal(PreflightKind::CannotSimulate, "fw")),
            "hbs: [사전 점검] cannot-simulate: fw"
        );
        assert_eq!(
            refusal_line(&images, &refusal(PreflightKind::ImageUnreadable, "fw")),
            "hbs: [사전 점검] image-unreadable: fw (빈 파일)"
        );
        assert_eq!(
            refusal_line(&images, &refusal(PreflightKind::ImageMissing, "app")),
            "hbs: [사전 점검] image-missing: app"
        );
        // An image without a fact of the profile (preflight's `ImageUnreadable` for no fact
        // given): no detail is made up.
        assert_eq!(
            refusal_line(&images, &refusal(PreflightKind::ImageUnreadable, "boot")),
            "hbs: [사전 점검] image-unreadable: boot"
        );
    }

    #[test]
    fn the_run_id_is_the_first_of_sixteen_that_is_free() {
        let parent = scratch_dir("cli-run-id");
        let first = create_folder(&parent, STARTED, Source::Simulated).unwrap();
        assert_eq!(first.run(), "00000001");
        for id in 2..=15 {
            fs::create_dir(parent.join(format!("{STARTED}-{id:08x}"))).unwrap();
        }
        let last = create_folder(&parent, STARTED, Source::Simulated).unwrap();
        assert_eq!(last.run(), "00000010");
        assert_eq!(last.folder(), parent.join(format!("{STARTED}-00000010")));
        // Sixteen taken: the last try's `Exists` is the error, and it names that folder.
        let (error, tried) = create_folder(&parent, STARTED, Source::Simulated).unwrap_err();
        let folder = parent.join(format!("{STARTED}-00000010"));
        assert_eq!(
            error,
            StoreError::Exists {
                path: folder.clone()
            }
        );
        assert_eq!(tried, folder);
        // The existing folders were not written: they are still empty but for the runs made.
        assert!(
            fs::read_dir(parent.join(format!("{STARTED}-00000002")))
                .unwrap()
                .next()
                .is_none()
        );
        drop((first, last));
        fs::remove_dir_all(&parent).unwrap();
    }
}
