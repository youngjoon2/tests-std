//! `hbs.exe`: the command line `hbs run … --simulated`, the host of the engine and the run
//! output (contract 21, command-line part).
//!
//! The description document is `docs/interfaces/hbs_cli.md`. [`parse_args`] reads the
//! command line; [`run`] reads the saved inputs itself, digests them, builds the plan, writes
//! the run folder and its record, drives the engine against `hbs-sim.exe`, reads the record
//! back and shows its fold, and returns the exit code of that fold. [`fmt`] puts test files
//! into the standard form of `hbs_script` (`hbs fmt`, contract 50, section 19). [`check`] and
//! [`plan`] are `hbs check` and `hbs plan` of contract 50 (sections 20.5 and 20.6): they load
//! with the loader of stage 2 (section 20.4), the module `loader`, whose words (20.9) are the
//! module `load_text`, write the diagnostics and either the tests a check skipped or the plan
//! text, and start no simulator. [`run`] loads with the same loader (several test files, the
//! selection of `--test` and `--tag`, section 20.7); the module `run_inputs` makes of what it
//! read the simulator's inputs, the run input digest and the header of 20.8.
//! [`run_profiles`] and [`check_profiles`] run and check one profile after another when `--dut`
//! is given more than once (judgment D-28, 20.5.3, 20.7.1); [`suite_command`] makes of `hbs run
//! --suite`, `hbs check --suite` and `hbs plan --suite` (ADR 0058) the command its suite file
//! names, and [`plan_suite`] writes a suite's plan; [`check_bench`] checks a bench
//! file without equipment (20.5.2). [`convert`] makes a CSV test file a new `.hbt` file, strictly
//! or as a draft (ADR 0056, section 23). The
//! user-visible texts (usage, load, decode and store errors, the result lines) are fixed by the
//! tables of the description document; nothing in the crates below this one prints an error
//! value to a user.

mod bench;
mod bench_check;
mod check;
mod command;
mod console;
mod convert;
mod diagnostic;
mod engine_control;
mod engine_output;
mod error;
mod fmt;

pub use engine_control::error_message_in;
pub use engine_output::EngineDiagnostics;
mod install;
mod intake;
mod limits;
mod link;
mod link_schema;
mod load_text;
mod loader;
mod machine;
pub use machine::{
    DeviceEvidence, MachineLocks, MachineProcesses, OrphanFinding, OrphanRecovery, SystemProcesses,
    machine_owner, persist_journal, session_evidence,
};
#[cfg(test)]
mod loader_cases;
mod monitor;
mod output;
mod pace;
mod packs;
#[cfg(test)]
mod peer;
mod permits;
pub use permits::{PermitListCode, PermitListFormat, PermitListRequest, permit_list};
pub mod probe_report;
mod profiles;
mod reading;
mod reply;
mod run;
mod run_bridge;
mod run_inputs;
mod session;
mod stage_three;
mod suite;
mod text;
mod utc;
mod why;

pub use bench_check::check_bench;
pub use check::{CheckCode, check, plan, plan_suite};
pub use command::{
    BenchRunRequest, CheckBenchRequest, CheckRequest, Command, ConvertRequest, EachProfile,
    FmtRequest, InputRef, PlanRequest, RunRequest, SuiteBench, SuiteForm, SuitePlanRequest,
    SuiteRequest, SuiteRun, UsageError, command_language, parse_args,
};
pub use convert::{ConvertCode, convert};
pub use error::{BenchLayerFault, CliError};
pub use fmt::{FmtCode, fmt};
pub use install::Install;
pub use limits::{
    CALL_DEADLINE_MS, HostLimits, LOG_LINES_MAX, STREAM_BUDGET, STREAM_CREDIT, TYPE_INPUTS_MAX,
};
pub use profiles::{check_profiles, run_profiles};
pub use run::{run, run_bench, run_bench_console};
pub use stage_three::{
    ConsoleSignal, EngineCode, ExpectedInput, ExpectedRunDigest, ImageOverride, PackDigestCode,
    PackDigestRequest, PackDisableCode, PackDisableRequest, PackEnableCode, PackEnableRequest,
    PackInstallCode, PackInstallRequest, PackListCode, PackListRequest, PackTestCode,
    PackTestRequest, ProbeCode, ProbeRequest, RunExpectations, RunRequirement, SafeCode,
    SafeRequest, console_input, engine, engine_at, engine_stdio, pack_develop, pack_digest,
    pack_disable, pack_enable, pack_install, pack_list, pack_test, probe, run_console, safe,
};
pub use suite::{SuiteStop, suite_command};
mod export;
pub mod presentation;
pub use export::{
    ExportKind, Exported, ExportsError, Incomplete, export_failure, export_record, export_records,
    no_tail_note, started_by_note, torn_note,
};
