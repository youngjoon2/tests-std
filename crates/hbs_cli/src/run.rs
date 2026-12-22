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
    DutRef, EventBody, ExitCode, Header, InputKind, InputRef, PreflightRefusal, RECORD_VERSION,
    RefusalStage, Refused, RefusedAbout, RefusedDiagnostic, RefusedPlace, RoleRef, Tool, exit_code,
    version5::SuiteHeader,
};
use hbs_run_store::{RunStore, StoreError, create_run, fold_run};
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
pub(crate) const TOOL_NAME: &str = "hbs";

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
    run_observed(request, install, limits, tool_version, out, err, None)
}

pub(crate) fn run_observed(
    request: &RunRequest,
    install: &Install,
    limits: &HostLimits,
    tool_version: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
    bridge: Option<Arc<crate::run_bridge::RunBridge>>,
) -> Result<ExitCode, CliError> {
    run_target(
        request,
        install,
        Waits {
            limits,
            pace: &mut session::unpaced,
        },
        tool_version,
        (out, err),
        bridge,
        Destination::Simulation,
    )?
    .exit()
}

/// [`run`] with `pace` given the session's link each time it starts awaiting an answer of the
/// simulator ([`Host::pace`]): a test of a stall gives that one request a limit that has passed
/// and every other one a limit it does not reach (TS-14, package LOAD-6).
#[cfg(test)]
pub(crate) fn run_paced(
    request: &RunRequest,
    install: &Install,
    limits: &HostLimits,
    tool_version: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
    pace: &mut dyn FnMut(&mut crate::link::Link),
) -> Result<ExitCode, CliError> {
    run_target(
        request,
        install,
        Waits { limits, pace },
        tool_version,
        (out, err),
        None,
        Destination::Simulation,
    )?
    .exit()
}

pub fn run_bench(
    request: &crate::BenchRunRequest,
    install: &Install,
    root: &hbs_machine_store::read::StoreRoot,
    tool_version: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<ExitCode, CliError> {
    run_target(
        &request.run,
        install,
        Waits {
            limits: &HostLimits::PRODUCT,
            pace: &mut session::unpaced,
        },
        tool_version,
        (out, err),
        None,
        Destination::Cli(request, root),
    )
    .and_then(RunOutcome::exit)
}

pub fn run_bench_console(
    request: &crate::BenchRunRequest,
    install: &Install,
    root: &hbs_machine_store::read::StoreRoot,
    tool_version: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<ExitCode, CliError> {
    let bridge = Arc::new(crate::run_bridge::RunBridge::default());
    let mut guard = crate::console::ConsoleGuard::install(bridge.clone())?;
    let result = run_target(
        &request.run,
        install,
        Waits {
            limits: &HostLimits::PRODUCT,
            pace: &mut session::unpaced,
        },
        tool_version,
        (out, err),
        Some(bridge.clone()),
        Destination::Cli(request, root),
    )
    .and_then(RunOutcome::exit);
    bridge.complete();
    // A removal failure is said and does not replace the run's folded code (FR-FNB-12).
    if let Err(error) = guard.close() {
        say(
            err,
            &crate::engine_control::error_message_in(crate::presentation::language(), &error),
        );
    }
    result
}

#[derive(Clone, Copy)]
pub(crate) enum Destination<'a> {
    Simulation,
    Cli(
        &'a crate::BenchRunRequest,
        &'a hbs_machine_store::read::StoreRoot,
    ),
    /// A run of an engine bench session: the bench files the connection read (both layers,
    /// pinned) and this PC's store.
    Session(
        &'a hbs_wire::control::BenchFiles,
        &'a hbs_machine_store::read::StoreRoot,
    ),
}
impl<'a> Destination<'a> {
    fn has_bench(self) -> bool {
        !matches!(self, Self::Simulation)
    }
    fn root(self) -> Option<&'a hbs_machine_store::read::StoreRoot> {
        match self {
            Self::Simulation => None,
            Self::Cli(_, root) | Self::Session(_, root) => Some(root),
        }
    }
    /// The bench of the run, both layers read and layered (ADR 0057). A command's bench
    /// writes its first line to `err` (`hbs_cli.md` "P2-C · 로컬 벤치 층"); a session's run
    /// reads the layers the connection pinned, and nothing else.
    pub(crate) fn bench(
        self,
        err: &mut dyn Write,
    ) -> Result<Option<crate::bench::layers::LoadedBench>, CliError> {
        use crate::bench::layers::{Said, load};
        use hbs_files::bench_layers::LocalExpect;
        match self {
            Self::Simulation => Ok(None),
            Self::Cli(req, _) => load(
                req.bench.as_path(),
                None,
                &LocalExpect::Unchecked,
                Said::Console(err),
            )
            .map(Some),
            Self::Session(files, _) => {
                let path = Path::new(&files.bench.path);
                let shared = crate::bench::input_digest(&files.bench)?;
                let local = crate::bench::layers::client_saw(path, files.bench_local.as_ref())?;
                let loaded = load(path, Some(&shared), &local, Said::Quiet)?;
                crate::bench::verify_input(&files.bench, &loaded.shared)?;
                Ok(Some(loaded))
            }
        }
    }
}
pub(crate) struct PreparedSessionRun {
    pub store: RunStore,
    pub prepared: crate::bench::BenchPlan,
}
pub(crate) enum RunOutcome {
    Finished(ExitCode),
    Prepared(Box<PreparedSessionRun>),
}
impl RunOutcome {
    fn exit(self) -> Result<ExitCode, CliError> {
        match self {
            Self::Finished(code) => Ok(code),
            Self::Prepared(_) => Err(crate::bench::error(hbs_schema::human_text!(
                "Prepared run does not match the run mode",
                "실행 방식과 준비 결과가 다름"
            ))),
        }
    }
}
pub(crate) fn prepare_session_run(
    request: &RunRequest,
    bench: &hbs_wire::control::BenchFiles,
    root: &hbs_machine_store::read::StoreRoot,
    install: &Install,
    version: &str,
    bridge: Arc<crate::run_bridge::RunBridge>,
    err: &mut dyn Write,
) -> Result<RunOutcome, CliError> {
    run_target(
        request,
        install,
        Waits {
            limits: &HostLimits::PRODUCT,
            pace: &mut session::unpaced,
        },
        version,
        (&mut std::io::sink(), err),
        Some(bridge),
        Destination::Session(bench, root),
    )
}

/// What the session of a run waits under: the host's limits, and the pace that gives the link
/// a limit of its own for one answer ([`Host::pace`]).
struct Waits<'w> {
    limits: &'w HostLimits,
    pace: &'w mut dyn FnMut(&mut crate::link::Link),
}

fn run_target(
    request: &RunRequest,
    install: &Install,
    waits: Waits<'_>,
    tool_version: &str,
    output: (&mut dyn Write, &mut dyn Write),
    bridge: Option<Arc<crate::run_bridge::RunBridge>>,
    equipment: Destination<'_>,
) -> Result<RunOutcome, CliError> {
    let (out, err) = output;
    // Every run an app starts has the person channel; the command line's has none.
    let controlled = bridge
        .as_ref()
        .is_some_and(|bridge| bridge.person_channel());
    live_fits(request, controlled)?;
    if (request.target == hbs_engine::RunTarget::Bench) != equipment.has_bench() {
        return Err(CliError::RunOption {
            option: "--bench",
            detail: hbs_schema::human_text!(
                "a bench run needs a bench file and the PC store",
                "벤치 파일과 PC 저장소가 필요한 실행"
            ),
        });
    }
    // The bench first: a command's first line names its local layer before any other line
    // (`hbs_cli.md` "P2-C · 로컬 벤치 층").
    let bench = equipment.bench(err)?;
    // Engine mode compares the complete chain below, after one read of each file. A leaf-only
    // expected list would incorrectly reject every extending profile as a length mismatch.
    let mut dut = request.dut.clone();
    if request.expected.is_some() {
        dut.expected = None;
    }
    // 0 to 6: A0 to A10.
    let Loaded {
        plan,
        out: parent,
        mut inputs,
        ..
    } = loader::load_at(
        &Request {
            tests: Tests::Run(&request.tests),
            dut: &dut,
            selection: &request.selection,
            out: Some(&request.out),
            suite: request.suite.as_ref(),
        },
        install,
        err,
        equipment.root(),
    )?;
    let Some(parent) = parent else {
        unreachable!("the loader makes the `out` it is given absolute")
    };
    if !equipment.has_bench() {
        run_folder_fits(&parent).inspect_err(|error| {
            if let CliError::RunOption { option, detail } = error {
                let detail = detail.text(crate::presentation::language());
                say(
                    err,
                    &crate::console_format!(
                        "hbs: {option}: Unavailable ({detail})",
                        "hbs: {option}: 쓸 수 없음({detail})"
                    ),
                );
            }
        })?;
    }
    apply_images(request, &mut inputs).inspect_err(|error| {
        if let CliError::RunOption { option, detail } = error {
            let detail = detail.text(crate::presentation::language());
            say(
                err,
                &crate::console_format!(
                    "hbs: {option}: Unavailable ({detail})",
                    "hbs: {option}: 쓸 수 없음({detail})"
                ),
            );
        }
    })?;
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
    let root = project_root(request).map_err(|stopped| said(err, stopped))?;
    let files = run_inputs::run_files(&inputs, &simulator.types, root.as_deref(), bench.as_ref())
        .map_err(|stopped| said(err, stopped))?;
    let input_digest = run_inputs::input_digest(&inputs);
    verify_expected(request, &inputs, &input_digest).inspect_err(|error| match error {
        CliError::ExpectedChain { detail } => {
            let detail = detail.text(crate::presentation::language());
            say(
                err,
                &crate::console_format!(
                    "hbs: profile chain: Unavailable ({detail})",
                    "hbs: 프로필 사슬: 쓸 수 없음({detail})"
                ),
            )
        }
        CliError::InputDigest { expected, actual } => say(
            err,
            &crate::console_format!(
                "hbs: run input digest mismatch: expected {}, actual {}",
                "hbs: 실행 입력 다이제스트가 다르다: 기대 {}, 실제 {}",
                expected.as_str(),
                actual.as_str()
            ),
        ),
        CliError::Input(error) => say(err, &crate::text::input(error)),
        _ => (),
    })?;
    real_speed_fits(bridge.as_deref(), &plan, &inputs.snapshot.registry).inspect_err(|error| {
        say(
            err,
            &crate::engine_control::error_message_in(crate::presentation::language(), error),
        );
    })?;

    // 7: the run folder, the inputs in the order of the header, the units input, the header.
    let source = request.target.source();
    let started_utc = utc::now();
    let mut store = match create_folder(&parent, &started_utc, source) {
        Ok(store) => store,
        Err((error, tried, run)) => {
            // create_run creates the folder exclusively before opening this record file.
            // Failure at this exact step is already a started run, even without a header.
            if matches!(&error, StoreError::Create { path, .. } if *path == tried.join(RECORD_FILE))
                && let Some(bridge) = &bridge
            {
                bridge.started(hbs_wire::control::Started {
                    target: hbs_wire::Known::Known(if equipment.has_bench() {
                        hbs_wire::control::Target::Bench
                    } else {
                        hbs_wire::control::Target::Simulated
                    }),
                    run,
                    directory: tried.to_string_lossy().into_owned(),
                    started_utc: started_utc.clone(),
                });
            }
            say(err, &text::store(&error, &tried.join(RECORD_FILE)));
            return Err(CliError::Store(error));
        }
    };
    let folder = store.folder().to_path_buf();
    if let Some(bridge) = &bridge {
        bridge.started(hbs_wire::control::Started {
            target: hbs_wire::Known::Known(if equipment.has_bench() {
                hbs_wire::control::Target::Bench
            } else {
                hbs_wire::control::Target::Simulated
            }),
            run: store.run().to_owned(),
            directory: folder.to_string_lossy().into_owned(),
            started_utc: started_utc.clone(),
        });
    }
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
    let mut header = header(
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
    if let Some(bridge) = &bridge {
        bridge.mark_debug(&mut header);
        bridge.mark_started_by(&mut header);
    }
    let mut header = Some(header);
    let args = arguments(&files, &stored, units);
    drop(files);

    let mut host = Host {
        store,
        err,
        limits: *waits.limits,
        bridge,
        power: crate::console::Power::default(),
        pace: waits.pace,
    };
    match plan.into_runnable() {
        // 8: the plan's checks refused it.
        Err(plan) => {
            write_header(&mut host, &mut header)?;
            let diagnostics = refusing(&plan, &inputs.plan_files);
            let count = diagnostics.len();
            host.append(&EventBody::Refused(Refused {
                session: None,
                stage: RefusalStage::StaticCheck,
                diagnostics,
                preflight: Vec::new(),
            }))
            .map_err(|error| host.store_failed(error))?;
            host.tail()?;
            say(host.err, &text::refused(count));
        }
        Ok(runnable) => {
            // 8: preflight (20.7). It opens nothing and reads no file. Before it, the code
            // commands the host may run are admitted by one rule (`packs::command::selected`,
            // a pack the person permitted on this PC, read from its store): every one on a
            // bench, and since FR judgment D-8 those that declare `host_only` in a simulation,
            // from the store the install names (`hbs.exe` gives this PC's). Any other command of
            // a simulation is preflight's `cannot-simulate`; a command not admitted is its
            // `code-host-unavailable`, its reason on the refusal.
            let mut commands = Vec::new();
            let mut admissions = Vec::new();
            let mut failures = Vec::new();
            let store = equipment.root().or(install.machine_root());
            for id in hbs_plan::required_commands(&runnable) {
                if !equipment.has_bench()
                    && !crate::packs::command::host::runs_in_simulation(
                        &inputs.snapshot.registry,
                        &id,
                    )
                {
                    continue;
                }
                let selected = match store {
                    Some(root) => crate::packs::command::selected(
                        &id,
                        &inputs.snapshot.registry,
                        &inputs.packs,
                        root,
                    ),
                    None => Err(hbs_schema::human_text!(
                        "the run was given no PC store, so no pack permission can be read",
                        "실행에 PC 저장소가 주어지지 않아 팩 허용을 읽을 수 없음"
                    )),
                };
                match selected {
                    Ok(p) => {
                        admissions.push(id);
                        commands.push(p);
                    }
                    Err(detail) => failures.push((id.as_text(), detail)),
                }
            }
            let mut checked = preflight(
                &runnable,
                &PreflightInput {
                    target: match &bench {
                        Some(loaded) => PreflightTarget::BenchCommands {
                            bench: &loaded.bench,
                            admitted: &admissions,
                        },
                        None => PreflightTarget::SimulatedCommands {
                            model: inputs.model.as_ref().map(|(_, model)| model),
                            admitted: &admissions,
                        },
                    },
                    registry: &inputs.snapshot.registry,
                    dut: &inputs.profile,
                    images: &inputs.images,
                    selection: &request.selection,
                },
            );
            // The record keeps the cause in English, the language of its values; the console line
            // names it in the console language (FR-VER-5).
            let mut shown = Vec::new();
            for refusal in &mut checked.refusals {
                if refusal.kind == PreflightKind::CodeHostUnavailable
                    && let Some((_, detail)) =
                        failures.iter().find(|(id, _)| *id == refusal.subject)
                {
                    let recorded = format!("{}: {}", refusal.subject, detail.english);
                    shown.push((
                        recorded.clone(),
                        format!(
                            "{}: {}",
                            refusal.subject,
                            detail.text(crate::presentation::language())
                        ),
                    ));
                    refusal.subject = recorded;
                }
            }
            // The process of a Python or CSV test is admitted by the same rule (ADR 0076).
            let programs = match inputs
                .live
                .take()
                .map(|live| (live.launcher, live.tests, live.runs))
            {
                None => None,
                Some((Ok(launcher), tests, runs)) => Some(crate::packs::program::host::Programs {
                    launcher,
                    tests: runs
                        .into_iter()
                        .zip(tests)
                        .map(|(run, test)| (run, u32::try_from(test.line).unwrap_or(u32::MAX)))
                        .collect(),
                }),
                Some((Err(why), ..)) => {
                    let recorded = why.english.clone();
                    let said = why.text(crate::presentation::language()).to_owned();
                    shown.push((recorded.clone(), said));
                    checked.refusals.push(Refusal {
                        kind: PreflightKind::CodeHostUnavailable,
                        source: None,
                        subject: recorded,
                    });
                    None
                }
            };
            if request.require == Some(crate::RunRequirement::Verified) {
                checked.refusals.push(Refusal {
                    kind: PreflightKind::VerificationUnavailable,
                    source: None,
                    subject: "--require verified".into(),
                });
            }
            if !equipment.has_bench() || !checked.refusals.is_empty() {
                write_header(&mut host, &mut header)?;
            }
            if !checked.refusals.is_empty() {
                let refusals = checked
                    .refusals
                    .iter()
                    .map(|refusal| preflight_refusal(runnable.plan(), &inputs.plan_files, refusal))
                    .collect();
                host.append(&EventBody::Refused(Refused {
                    session: None,
                    stage: RefusalStage::Preflight,
                    diagnostics: Vec::new(),
                    preflight: refusals,
                }))
                .map_err(|error| host.store_failed(error))?;
                host.tail()?;
                for refusal in &checked.refusals {
                    match shown
                        .iter()
                        .find(|(recorded, _)| *recorded == refusal.subject)
                    {
                        Some((_, subject)) => {
                            say(host.err, &load_text::refusal(refusal.kind, subject, None))
                        }
                        None => say(host.err, &refusal_line(&inputs.images, refusal)),
                    }
                }
            } else if runnable.plan().tests().is_empty() && !equipment.has_bench() {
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
                let runnable = chosen(
                    &mut host,
                    runnable,
                    checked.selected,
                    std::mem::take(&mut inputs.images),
                )?;
                if let Destination::Session(_, _) = equipment {
                    let header = header.take().ok_or_else(|| {
                        crate::bench::error(hbs_schema::human_text!(
                            "Bench run has no header",
                            "벤치 실행 머리 없음"
                        ))
                    })?;
                    return Ok(RunOutcome::Prepared(Box::new(PreparedSessionRun {
                        store: host.store,
                        prepared: crate::bench::BenchPlan {
                            commands,
                            inputs,
                            plan: runnable,
                            header,
                        },
                    })));
                } else if let (Destination::Cli(request, root), Some(bench)) = (equipment, bench) {
                    let base = header.take().ok_or_else(|| {
                        crate::bench::error(hbs_schema::human_text!(
                            "Bench run has no header",
                            "벤치 실행 머리 없음"
                        ))
                    })?;
                    crate::bench::execute(
                        &mut host,
                        root,
                        request,
                        install,
                        bench,
                        crate::bench::BenchPlan {
                            commands,
                            inputs,
                            plan: runnable,
                            header: base,
                        },
                    )?;
                } else {
                    let launch = Launch {
                        target: request.target,
                        sim_host: install.sim_host(),
                        args,
                        manifest: simulator.manifest.hex(),
                        tool_version,
                        commands,
                        programs,
                    };
                    session::run(
                        &mut host,
                        launch,
                        runnable,
                        Arc::clone(&inputs.snapshot.registry),
                        Arc::new(inputs.profile),
                    )?;
                }
            }
        }
    }
    let Host { store, err, .. } = host;
    drop(store);
    // 14.
    show(&folder, out, err).map(RunOutcome::Finished)
}

fn write_header(host: &mut Host<'_, '_>, header: &mut Option<Header>) -> Result<(), CliError> {
    if let Some(header) = header.take() {
        host.append(&EventBody::Header(header))
            .map_err(|e| host.store_failed(e))?;
    }
    Ok(())
}

/// The longest folder, in UTF-16 units, that Windows starts a process in: `MAX_PATH` less the
/// terminator and the backslash the system adds (FR-VER-3). The simulator starts in the run
/// folder (6.4), so a longer one would only fail at the launch, after the folder was made.
const RUN_FOLDER_UNITS_MAX: usize = 258;

/// The form of a run folder's name `<started_utc>-<run>` (`hbs_run_store.md` 3): 16 + 1 + 8.
const RUN_FOLDER_NAME_UNITS: usize = 25;

/// A simulation run whose run folder under `parent` would be longer than the simulator can
/// start in is refused before the folder is made, with the length and the limit (FR-VER-3).
fn run_folder_fits(parent: &std::path::Path) -> Result<(), CliError> {
    use std::os::windows::ffi::OsStrExt;
    let units = parent.as_os_str().encode_wide().count() + 1 + RUN_FOLDER_NAME_UNITS;
    if units <= RUN_FOLDER_UNITS_MAX {
        return Ok(());
    }
    Err(CliError::RunOption {
        option: "--out",
        detail: hbs_schema::human_text!(
            "the run folder would be {units} characters long; the simulator cannot start in a folder longer than {RUN_FOLDER_UNITS_MAX}",
            "실행 폴더가 {units}자가 된다. 시뮬레이터는 {RUN_FOLDER_UNITS_MAX}자보다 긴 폴더에서 시작하지 못한다"
        ),
    })
}

/// A Python or CSV test runs in a simulation run of the command line only (ADR 0076): a bench
/// run and a run an app controls are refused before anything of them is read.
fn live_fits(request: &RunRequest, controlled: bool) -> Result<(), CliError> {
    let live = request
        .tests
        .iter()
        .any(|test| crate::packs::program::Form::of(&test.path).is_some());
    if !live {
        return Ok(());
    }
    if request.target == hbs_engine::RunTarget::Bench {
        return Err(CliError::RunOption {
            option: "--bench",
            detail: hbs_schema::human_text!(
                "a Python or CSV test does not run on a bench yet",
                "파이썬·CSV 테스트의 벤치 실행은 아직 없음"
            ),
        });
    }
    if controlled {
        return Err(CliError::LiveTest {
            detail: hbs_schema::human_text!(
                "a Python or CSV test does not run under an app's control yet",
                "파이썬·CSV 테스트의 앱 제어 실행은 아직 없음"
            ),
        });
    }
    Ok(())
}

/// Real speed (FX-START, `hbs_cli.md` "엔진 제어의 시작"): a run whose plan calls a code
/// command that runs in a simulation is refused it before its folder is made, naming the
/// command. Such a command's process is bounded in real time (`PROCESS_LIMIT`, from the start
/// of its invocation), so a wait its callbacks ask for would take that much of the wall clock at
/// real speed and could end the command where the virtual clock would not: the record would not
/// be the one of the same run at virtual speed. A plan its checks refuse calls nothing.
fn real_speed_fits(
    bridge: Option<&crate::run_bridge::RunBridge>,
    plan: &Plan,
    registry: &hbs_catalog::Registry,
) -> Result<(), CliError> {
    if !bridge.is_some_and(crate::run_bridge::RunBridge::real_time) {
        return Ok(());
    }
    let Ok(runnable) = plan.clone().into_runnable() else {
        return Ok(());
    };
    let called = hbs_plan::required_commands(&runnable)
        .into_iter()
        .find(|id| crate::packs::command::host::runs_in_simulation(registry, id));
    match called {
        None => Ok(()),
        Some(id) => Err(CliError::RealTime {
            detail: hbs_schema::human_text!(
                "the run calls the code command {}, whose process has a limit of real time",
                "실행이 {} 코드 명령을 부르고, 그 프로세스의 한도는 실제 시간이다",
                id.as_text()
            ),
        }),
    }
}

fn apply_images(request: &RunRequest, inputs: &mut Inputs) -> Result<(), CliError> {
    for (index, image) in request.images.iter().enumerate() {
        if request.images[..index]
            .iter()
            .any(|earlier| earlier.name == image.name)
        {
            return Err(CliError::RunOption {
                option: "--image",
                detail: hbs_schema::human_text!(
                    "image specified twice: {}",
                    "두 번 쓴 이미지: {}",
                    image.name.as_str()
                ),
            });
        }
        let declaration = inputs
            .profile
            .images
            .iter()
            .find(|declared| declared.name == image.name)
            .ok_or_else(|| CliError::RunOption {
                option: "--image",
                detail: hbs_schema::human_text!(
                    "the profile declares no image {}",
                    "프로필에 없는 이미지: {}",
                    image.name.as_str()
                ),
            })?;
        let fact = inputs
            .images
            .iter_mut()
            .find(|fact| fact.name == image.name)
            .ok_or_else(|| CliError::RunOption {
                option: "--image",
                detail: hbs_schema::human_text!(
                    "no read state of image {}",
                    "이미지 읽기 상태 없음: {}",
                    image.name.as_str()
                ),
            })?;
        fact.state = loader::image_at(&image.path, declaration);
    }
    Ok(())
}

fn verify_expected(request: &RunRequest, inputs: &Inputs, digest: &Digest) -> Result<(), CliError> {
    let Some(expected) = &request.expected else {
        return Ok(());
    };
    if request.tests.iter().any(|test| test.expected.is_none()) {
        return Err(CliError::ExpectedChain {
            detail: hbs_schema::human_text!(
                "a test file of a controlled run has no digest",
                "제어 실행의 테스트 파일에 다이제스트가 없다",
            ),
        });
    }
    if expected.profile_chain.len() != inputs.dut.len() {
        return Err(CliError::ExpectedChain {
            detail: {
                let count = expected.profile_chain.len();
                let files = crate::text::plural(count, "file", "files");
                let read = inputs.dut.len();
                hbs_schema::human_text!(
                    "expected {count} {files}, read {read}",
                    "기대 {count}개, 읽은 {read}개"
                )
            },
        });
    }
    for (expected, actual) in expected.profile_chain.iter().zip(&inputs.dut) {
        if expected.path != actual.path {
            return Err(CliError::ExpectedChain {
                detail: hbs_schema::human_text!(
                    "expected {}, read {}",
                    "기대 {}, 읽은 {}",
                    expected.path.display(),
                    actual.path.display()
                ),
            });
        }
        if expected.digest != actual.digest {
            return Err(CliError::Input(hbs_files::InputError::DigestMismatch {
                path: actual.path.clone(),
                expected: expected.digest.clone(),
                actual: actual.digest.clone(),
            }));
        }
    }
    match &expected.input_digest {
        crate::ExpectedRunDigest::Whole(whole) if whole != digest => Err(CliError::InputDigest {
            expected: whole.clone(),
            actual: digest.clone(),
        }),
        crate::ExpectedRunDigest::Whole(_) => Ok(()),
        // FX-START: the run digest of each test file alone, as the app's workspace makes it
        // for each file it analyses. A count that is not the tests' is the first file's
        // mismatch with nothing; the first file that differs is named by its digests.
        crate::ExpectedRunDigest::PerTest(each) => {
            let actual = run_inputs::test_digests(inputs);
            if each.len() != actual.len() {
                return Err(CliError::ExpectedChain {
                    detail: hbs_schema::human_text!(
                        "expected the run digests of {} test files, read {}",
                        "테스트 파일 {}개의 실행 다이제스트를 기대, 읽은 파일 {}개",
                        each.len(),
                        actual.len()
                    ),
                });
            }
            match each.iter().zip(&actual).find(|(e, a)| e != a) {
                Some((expected, actual)) => Err(CliError::InputDigest {
                    expected: expected.clone(),
                    actual: actual.clone(),
                }),
                None => Ok(()),
            }
        }
    }
}

/// What the header is made of (`hbs_cli.md` 6.3, 20.8).
/// A2's project root of the run's test files, the folder the header's paths are written from
/// (`run_inputs::header_path`, GEN-R-18): `find_project` of the first test file made absolute.
/// The loader found the same root for every test file (20.4 A2); none when they are in no
/// project. It fails as A2 fails, with A2's message.
fn project_root(request: &RunRequest) -> Result<Option<PathBuf>, Stopped> {
    let Some(first) = request.tests.first() else {
        return Ok(None);
    };
    let absolute = std::path::absolute(&first.path).map_err(|error| {
        let detail = error.to_string();
        Stopped {
            message: load_text::absolute_path(&first.path, &detail),
            error: CliError::AbsolutePath {
                path: first.path.clone(),
                detail,
            },
        }
    })?;
    hbs_files::find_project(&absolute).map_err(|error| Stopped {
        message: load_text::project(&first.path, &error),
        error: CliError::Project {
            path: first.path.clone(),
            error,
        },
    })
}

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
        // The command line says nobody started it; an engine-mode start that said who did marks
        // the header after (`RunBridge::mark_started_by`).
        started_by: None,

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
        // Every input says what its path is (record version 3, FX-CLI5).
        path_kinds: of.files.iter().map(|file| Some(file.path_kind)).collect(),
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
        flags: run_inputs::pack_flags(&of.inputs.snapshot.registry),
        packs: run_inputs::packs(&of.inputs.snapshot.registry),
        units: of.simulator.units.clone(),
        selection: run_inputs::selection(&of.request.selection),
        images: run_inputs::images(&of.inputs.images),
        // A suite run's suite (record version 5, ADR 0058): its name, its file's digest and its
        // stop words.
        suite: of.inputs.suite.as_ref().map(|suite| SuiteHeader {
            name: suite.value.name.clone(),
            input: suite.file.digest.clone(),
            stop_on: suite.value.stop_on.clone(),
        }),
        secrets: None,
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
    if refusal.kind == PreflightKind::VerificationUnavailable {
        return load_text::refusal(
            refusal.kind,
            &refusal.subject,
            Some(text::verification_unavailable()),
        );
    }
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
pub(crate) fn create_folder(
    parent: &Path,
    started_utc: &str,
    source: Source,
) -> Result<RunStore, (StoreError, PathBuf, String)> {
    let mut attempt = 1;
    loop {
        let run = format!("{attempt:08x}");
        let tried = parent.join(format!("{started_utc}-{run}"));
        match create_run(parent, started_utc, &run, source) {
            Ok(store) => return Ok(store),
            Err(StoreError::Exists { .. }) if attempt < RUN_ID_TRIES => attempt += 1,
            Err(error) => return Err((error, tried, run)),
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
    let read = fold_run(folder).map_err(|error| match error {
        StoreError::Fold { error } => {
            say(err, &text::fold(&error, &record));
            CliError::Fold(error)
        }
        error => stop(err, folder, error),
    })?;
    let result = read.result;
    let code = exit_code(&result);
    let header = read.header;
    let mut text = String::new();
    for line in output::lines(&result, &header, folder) {
        text.push_str(&line);
        text.push('\n');
    }
    let written = out.write_all(text.as_bytes()).and_then(|()| out.flush());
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

    /// Catches accepting only the leaf digest, reordering the chain, and ignoring the
    /// bundle digest. The rejection is before any folder creation or process launch.
    #[test]
    fn expected_inputs_cover_each_profile_in_leaf_first_order_and_the_bundle() {
        use crate::loader_cases::{Case, DUT, DUT_TEXT, TEST};
        use crate::{CliError, ExpectedInput, RunExpectations, RunRequest};
        let case = Case::standard("control-chain");
        let leaf = "schema = 1\nname = \"board_b\"\nextends = \"board\"\n";
        let leaf_path = case.write("프로젝트 폴더/duts/board_b.dut.toml", leaf);
        let loaded = case.load(&[TEST], "프로젝트 폴더/duts/board_b.dut.toml");
        let inputs = &loaded.loaded().inputs;
        let digest = hbs_files::digest(b"EXAMPLE_INPUT_BUNDLE");
        let request = RunRequest {
            tests: vec![crate::InputRef {
                path: case.path(TEST),
                expected: Some(hbs_files::digest(crate::loader_cases::TEST_TEXT.as_bytes())),
            }],
            dut: crate::InputRef {
                path: leaf_path.clone(),
                expected: Some(hbs_files::digest(leaf.as_bytes())),
            },
            target: hbs_engine::RunTarget::Simulated,
            out: case.root.join("not-created"),
            selection: hbs_plan::Selection::default(),
            images: Vec::new(),
            require: None,
            expected: Some(RunExpectations {
                profile_chain: vec![
                    ExpectedInput {
                        path: leaf_path,
                        digest: hbs_files::digest(leaf.as_bytes()),
                    },
                    ExpectedInput {
                        path: case.path(DUT),
                        digest: hbs_files::digest(DUT_TEXT.as_bytes()),
                    },
                ],
                input_digest: crate::ExpectedRunDigest::Whole(digest.clone()),
            }),
            suite: None,
        };
        assert_eq!(super::verify_expected(&request, inputs, &digest), Ok(()));
        // FX-START: the run digest of each test file alone. With one test file it is the run
        // input digest A12 makes (the bundle above is a hand value, so its form is checked
        // against the loader's digest of the same inputs).
        let whole = crate::run_inputs::input_digest(inputs);
        assert_eq!(
            crate::run_inputs::test_digests(inputs),
            std::slice::from_ref(&whole)
        );
        let mut each = request.clone();
        each.expected.as_mut().unwrap().input_digest =
            crate::ExpectedRunDigest::PerTest(vec![whole.clone()]);
        assert_eq!(super::verify_expected(&each, inputs, &digest), Ok(()));
        each.expected.as_mut().unwrap().input_digest =
            crate::ExpectedRunDigest::PerTest(vec![digest.clone()]);
        assert_eq!(
            super::verify_expected(&each, inputs, &digest),
            Err(CliError::InputDigest {
                expected: digest.clone(),
                actual: whole.clone(),
            })
        );
        each.expected.as_mut().unwrap().input_digest =
            crate::ExpectedRunDigest::PerTest(vec![whole.clone(), whole]);
        assert!(matches!(
            super::verify_expected(&each, inputs, &digest),
            Err(CliError::ExpectedChain { .. })
        ));
        for mutation in 0..5 {
            let mut changed = request.clone();
            let expected = changed.expected.as_mut().unwrap();
            match mutation {
                0 => {
                    expected.profile_chain.pop();
                }
                1 => expected.profile_chain.swap(0, 1),
                2 => {
                    expected.profile_chain[1].digest = hbs_files::digest(b"EXAMPLE_CHANGED_PARENT")
                }
                3 => {
                    expected.input_digest = crate::ExpectedRunDigest::Whole(hbs_files::digest(
                        b"EXAMPLE_CHANGED_BUNDLE",
                    ))
                }
                _ => changed.tests[0].expected = None,
            }
            let error = super::verify_expected(&changed, inputs, &digest).unwrap_err();
            // FX-CLI5: the cause of a chain refusal is in both languages, each alone.
            let chain = |english: String, korean: String| CliError::ExpectedChain {
                detail: hbs_schema::language::LocalizedText { english, korean },
            };
            let (parent, read) = (case.path(DUT), &inputs.dut[0].path);
            match mutation {
                0 => assert_eq!(
                    error,
                    chain(
                        "expected 1 file, read 2".into(),
                        "기대 1개, 읽은 2개".into()
                    )
                ),
                1 => assert_eq!(
                    error,
                    chain(
                        format!("expected {}, read {}", parent.display(), read.display()),
                        format!("기대 {}, 읽은 {}", parent.display(), read.display())
                    )
                ),
                2 => assert!(
                    matches!(error, CliError::Input(hbs_files::InputError::DigestMismatch { path, .. }) if path == case.path(DUT))
                ),
                3 => assert!(matches!(error, CliError::InputDigest { .. })),
                _ => assert_eq!(
                    error,
                    chain(
                        "a test file of a controlled run has no digest".into(),
                        "제어 실행의 테스트 파일에 다이제스트가 없다".into()
                    )
                ),
            }
            assert!(!request.out.exists());
        }
    }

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
        let finding = |data: DiagnosticData| {
            Diagnostic::paired(
                Severity::Error,
                Layer::Binding,
                DiagnosticKind("limit-exceeded"),
                ByteRange { start: 34, end: 37 },
                hbs_schema::language::LocalizedText::raw("the message".to_owned()),
                data,
            )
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
            "hbs: [사전 점검] 시뮬레이션할 수 없음 · cannot-simulate: fw"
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
        let (error, tried, run) = create_folder(&parent, STARTED, Source::Simulated).unwrap_err();
        assert_eq!(run, "00000010");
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

#[cfg(test)]
mod stop {
    //! FX-STOP (FR judgment D-1, FR-FNA-2, FR-FNA-3): `hbs run` stopped as a person stops it,
    //! the console's Stop put to the run (the injection the console module's tests use, no
    //! console event made) while the replay peer holds the first test's current read. Two tests
    //! of `fixtures/s7/stop/two.hbt` on `board_a`: a first stop (the script then answers the read
    //! and takes the cleanup's `off`), and a second stop (the script then takes the cancel and no
    //! cleanup). Each run is held against what a person sees: the result lines, the exit code,
    //! and the JUnit and CSV exports of its record against the hand-written references. The
    //! slips these catch: a stopped run that folds to 0, a cut test without its reason, the
    //! second test gone from the lines and the reports, no line for the stop.

    use std::{
        fs,
        io::{self, Write},
        path::{Path, PathBuf},
        sync::Arc,
        time::Duration,
    };

    use crate::{
        HostLimits, InputRef, Install, RunRequest,
        run_bridge::{RunBridge, Signal},
    };
    use hbs_record::{ExitCode, ExportFormat};

    const FIRST: &str = include_str!("../../../fixtures/s3/control/stop_safe_sim.script");
    const SECOND: &str = include_str!("../../../fixtures/s3/control/cancel_safe_sim.script");
    const TWO: &str = include_str!("../../../fixtures/s7/stop/two.hbt");

    fn copy_tree(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_tree(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).unwrap();
            }
        }
    }

    /// The error stream; on the peer's ready mark it puts the stops to the run, once.
    struct Inject {
        bridge: Arc<RunBridge>,
        stops: usize,
        bytes: Vec<u8>,
    }
    impl Write for Inject {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.bytes.extend_from_slice(bytes);
            if self.stops > 0
                && self
                    .bytes
                    .windows(b"EXAMPLE_CONTROL_READY".len())
                    .any(|bytes| bytes == b"EXAMPLE_CONTROL_READY")
            {
                for _ in 0..self.stops {
                    self.bridge.signal(Signal::Stop);
                }
                self.stops = 0;
            }
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// The run of `two.hbt` against the peer with `script`, `stops` stops put at its ready mark:
    /// the exit code, the result lines, the test file and the run folder.
    fn stopped(case: &str, script: &str, stops: usize) -> (ExitCode, String, PathBuf, PathBuf) {
        crate::presentation::korean_transcript();
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let folder = std::env::current_dir().unwrap().join(case);
        let install = folder.join("install");
        let project = folder.join("project");
        // The scripts cite the type-set digest of the frozen std supply, as the tests that
        // install the frozen product with them do (`tests/control`, `tests/fx_stop`): the supply
        // of the std this build ships declares its protecting groups and has other bytes (FX-D26).
        copy_tree(
            &root.join("fixtures/s4/frozen-product/packs"),
            &install.join("packs"),
        );
        copy_tree(&root.join("fixtures/s1/project"), &project);
        let test = project.join("tests").join("two.hbt");
        fs::write(&test, TWO).unwrap();
        let built = std::env::current_exe().unwrap();
        let simulator = install.join("hbs-sim.exe");
        fs::copy(
            built
                .parent()
                .unwrap()
                .parent()
                .unwrap()
                .join("hbs-peer.exe"),
            &simulator,
        )
        .unwrap();
        fs::write(hbs_testkit::peer::script_path(&simulator), script).unwrap();
        let bridge = Arc::new(RunBridge::default());
        let mut err = Inject {
            bridge: bridge.clone(),
            stops,
            bytes: Vec::new(),
        };
        let request = RunRequest {
            tests: vec![InputRef {
                path: test.clone(),
                expected: None,
            }],
            dut: InputRef {
                path: project.join("duts").join("board_a.dut.toml"),
                expected: None,
            },
            target: hbs_engine::RunTarget::Simulated,
            out: folder.join("runs"),
            selection: hbs_plan::Selection::default(),
            images: Vec::new(),
            require: None,
            expected: None,
            suite: None,
        };
        let mut out = Vec::new();
        let code = super::run_observed(
            &request,
            &Install::beside(&install.join("hbs.exe")).with_user_packs(folder.join("user-packs")),
            &HostLimits::PRODUCT,
            "fixture",
            &mut out,
            &mut err,
            Some(bridge.clone()),
        );
        let Ok(code) = code else {
            panic!("{code:?}: {}", String::from_utf8_lossy(&err.bytes));
        };
        assert_eq!(err.stops, 0, "the injection point was not reached");
        let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&simulator)).unwrap();
        let sent: Vec<_> = journal
            .lines()
            .filter(|line| !line.starts_with('#'))
            .map(|line| hbs_wire::device::mask_transcript_line(line).unwrap())
            .collect();
        let expected: Vec<_> = script
            .lines()
            .filter_map(|line| line.strip_prefix("> "))
            .collect();
        assert_eq!(sent, expected);
        let started = bridge.identity().unwrap();
        let run = PathBuf::from(started.directory);
        (code, String::from_utf8(out).unwrap(), test, run)
    }

    fn exported(folder: &Path, format: ExportFormat) -> String {
        let mut out = Vec::new();
        let exported = crate::export::export_record(folder, format, &mut out).unwrap();
        assert_eq!(exported.incomplete, None);
        assert_eq!(exported.started_by, None);
        String::from_utf8(out).unwrap()
    }

    /// The hand report of export version 2 `v2` as export version 3 writes it for a run without
    /// a warning (package SLOT-N2, `hbs_record.md` "기록 판 6"): the JUnit property
    /// `export_version` is 3; each CSV row's cell `export_version` is 3 and the rows end in the
    /// column `warnings`, empty below the header. (The record crate's fixture of the same rule
    /// serves the tests outside `src/`; fixture code does not reach a unit test here.)
    fn version_3(v2: &str) -> String {
        if v2.starts_with("<?xml") {
            return v2.replace(
                "<property name=\"export_version\" value=\"2\"/>",
                "<property name=\"export_version\" value=\"3\"/>",
            );
        }
        let rows: Vec<&str> = v2.strip_suffix("\r\n").unwrap().split("\r\n").collect();
        let mut out = format!("{},warnings\r\n", rows[0]);
        for row in &rows[1..] {
            out.push_str(&format!("3,{},\r\n", row.strip_prefix("2,").unwrap()));
        }
        out
    }

    fn supervised(name: &str) -> bool {
        hbs_testkit::supervise(
            name,
            hbs_testkit::Limits {
                case: Duration::from_secs(90),
                reap: Duration::from_secs(30),
            },
        ) == hbs_testkit::Role::Supervisor
    }

    /// The first stop: the cut test is 중단(정지), the second 미평가(정지), the stop's line names
    /// `main.on` (line 6) where the run was, the cleanup's `off` was sent (the script takes it),
    /// exit 2, and the reports say the same.
    #[test]
    fn a_first_stop_of_hbs_run_is_shown_folded_and_exported() {
        if supervised("run::stop::a_first_stop_of_hbs_run_is_shown_folded_and_exported") {
            return;
        }
        let (code, out, test, folder) = stopped("first", FIRST, 1);
        assert_eq!(code, ExitCode::Errored);
        assert_eq!(
            out,
            format!(
                "[시뮬레이션 실행] DUT 프로필: board_a\n\
                 [시뮬레이션 실행] 중단(정지): Power on draws nominal current\n\
                 [시뮬레이션 실행] 미평가(정지): Output is off between tests\n\
                 [시뮬레이션 실행] 정지: {}:6 [file/test:1]\n\
                 기록: {}\n",
                test.display(),
                folder.display()
            )
        );
        assert_eq!(
            exported(&folder, ExportFormat::Csv),
            version_3(include_str!("../../../fixtures/s7/stop/first-stop.csv"))
        );
        assert_eq!(
            exported(&folder, ExportFormat::Junit),
            version_3(include_str!("../../../fixtures/s7/stop/first-stop.xml"))
        );
    }

    /// The second stop: the call is cancelled (the script takes `device.cancel`), no cleanup is
    /// sent, both stops have their lines, the cut test's reason is the second stop, exit 2, and
    /// the reports say the same.
    #[test]
    fn a_second_stop_of_hbs_run_is_shown_folded_and_exported() {
        if supervised("run::stop::a_second_stop_of_hbs_run_is_shown_folded_and_exported") {
            return;
        }
        let (code, out, test, folder) = stopped("second", SECOND, 2);
        assert_eq!(code, ExitCode::Errored);
        assert_eq!(
            out,
            format!(
                "[시뮬레이션 실행] DUT 프로필: board_a\n\
                 [시뮬레이션 실행] 중단(두 번째 정지): Power on draws nominal current\n\
                 [시뮬레이션 실행] 미평가(정지): Output is off between tests\n\
                 [시뮬레이션 실행] 정지: {path}:6 [file/test:1]\n\
                 [시뮬레이션 실행] 두 번째 정지: {path}:6 [file/test:1]\n\
                 기록: {}\n",
                folder.display(),
                path = test.display()
            )
        );
        assert_eq!(
            exported(&folder, ExportFormat::Csv),
            version_3(include_str!("../../../fixtures/s7/stop/second-stop.csv"))
        );
        assert_eq!(
            exported(&folder, ExportFormat::Junit),
            version_3(include_str!("../../../fixtures/s7/stop/second-stop.xml"))
        );
    }
}
