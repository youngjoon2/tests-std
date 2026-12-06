//! Contract 52 host entry points. Equipment access follows the safety gate.

use std::{
    io::{BufRead, Write},
    path::PathBuf,
};

use hbs_engine::Input;
use hbs_machine_store::read::StoreRoot;
use hbs_rpc::{Events, Server};
use hbs_schema::{Digest, Name, Nanos};

use crate::{CliError, Install};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageOverride {
    pub name: Name,
    pub path: PathBuf,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunRequirement {
    Verified,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpectedInput {
    pub path: PathBuf,
    pub digest: Digest,
}

/// All files, leaf first. The loader must compare paths as well as content digests;
/// an extra/missing/reordered extends file cannot pass on the leaf digest alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunExpectations {
    pub profile_chain: Vec<ExpectedInput>,
    pub input_digest: ExpectedRunDigest,
}

/// The run digest an engine-mode start expects (FX-START, `hbs_wire.md` 25.1.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExpectedRunDigest {
    /// The run input digest of the whole run (`hbs_cli.md` 20.4 A12).
    Whole(Digest),
    /// One run input digest per test file, in the order of the tests: the A12 digest of a run
    /// of that test file alone with the same profile (`run_inputs::test_digests`).
    PerTest(Vec<Digest>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackTestRequest {
    pub folder: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackEnableRequest {
    pub folder: PathBuf,
    pub interpreter: Option<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackListRequest {
    pub project: Option<PathBuf>,
}

/// `hbs pack digest <folder | file.zip>` (ADR 0060): the digest the receiver states.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackDigestRequest {
    pub source: PathBuf,
}

/// `hbs pack install <folder | file.zip> --expect <digest>` (ADR 0060).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackInstallRequest {
    pub source: PathBuf,
    pub expected: Digest,
}

/// `hbs pack disable <id>` (ADR 0060): every permission of the pack on this PC.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackDisableRequest {
    pub id: hbs_schema::TypeName,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeRequest {
    pub bench: PathBuf,
    pub redacted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeRequest {
    pub bench: PathBuf,
}

/// How the engine mode ended (`hbs_cli.md` 22.4, 22.5; the lead's judgment J73): the control
/// side closed it (0), or the session ended otherwise (2); a run the loss of the control cut off
/// whose end state is not confirmed or whose record is incomplete is 4, before any other code.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineCode {
    Closed = 0,
    Errored = 2,
    Unconfirmed = 4,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackTestCode {
    Passed = 0,
    Failed = 1,
    Errored = 2,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackEnableCode {
    Enabled = 0,
    IdMismatch = 1,
    Errored = 2,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackListCode {
    Listed = 0,
    Errored = 2,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackDigestCode {
    Printed = 0,
    Errored = 2,
}

/// `DigestMismatch` wrote nothing: the bytes are not the bytes of the stated digest.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackInstallCode {
    Installed = 0,
    DigestMismatch = 1,
    Errored = 2,
}

/// `NothingRecorded` wrote nothing: this PC holds no permission of the pack.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackDisableCode {
    Disabled = 0,
    NothingRecorded = 1,
    Errored = 2,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeCode {
    Answered = 0,
    Unanswered = 1,
    Errored = 2,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SafeCode {
    Confirmed = 0,
    Errored = 2,
    Unconfirmed = 4,
}

/// OS signals are injected in tests. No synthesized console/window input is needed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsoleSignal {
    Interrupt,
    Break,
    Close,
    Logoff,
    Shutdown,
    Suspend,
}

pub fn console_input(signal: ConsoleSignal, now: Nanos) -> Result<Input, CliError> {
    Ok(console_event(signal, now))
}

pub(crate) fn console_event(signal: ConsoleSignal, now: Nanos) -> Input {
    use hbs_engine::{ConsoleEvent, SafetyInput};
    let event = match signal {
        ConsoleSignal::Interrupt => ConsoleEvent::Interrupt,
        ConsoleSignal::Break => ConsoleEvent::Break,
        ConsoleSignal::Close => ConsoleEvent::Close,
        ConsoleSignal::Logoff => ConsoleEvent::Logoff,
        ConsoleSignal::Shutdown => ConsoleEvent::Shutdown,
        ConsoleSignal::Suspend => return Input::Safety(Box::new(SafetyInput::Suspend { now })),
    };
    Input::Safety(Box::new(SafetyInput::Console { now, event }))
}

/// Already owned stdio from rpc; no second reader or protocol writer is created.
pub fn engine_stdio() -> Result<(Server, Events), CliError> {
    hbs_rpc::serve_stdio(hbs_rpc::DevicePolicy {
        classify: crate::engine_control::classify,
        reserve: 1,
    })
    .map_err(|error| {
        crate::engine_control::failure(hbs_schema::human_text!(
            |lang| "could not open the control channel on stdio: {}",
            "표준 입출력에 제어 통로를 열지 못함: {}",
            crate::presentation::raw_in(lang, crate::presentation::Raw::Engine, &error.said())
        ))
    })
}

pub fn engine(
    install: &Install,
    stdio: (Server, Events),
    tool_version: &str,
    err: &mut dyn Write,
) -> Result<EngineCode, CliError> {
    crate::engine_control::engine(install, stdio, tool_version, err)
}

/// The installed application passes its known-folder root; a host embedding the engine
/// must supply its own absolute store root. Constructing the root opens no devices.
pub fn engine_at(
    install: &Install,
    stdio: (Server, Events),
    tool_version: &str,
    err: &mut dyn Write,
    root: hbs_machine_store::read::StoreRoot,
) -> Result<EngineCode, CliError> {
    crate::engine_control::engine_at(install, stdio, tool_version, err, root)
}

/// Console entry point; library `run` keeps OS ownership with its caller.
pub fn run_console(
    request: &crate::RunRequest,
    install: &Install,
    limits: &crate::HostLimits,
    tool_version: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<hbs_record::ExitCode, CliError> {
    run_console_observed(request, install, limits, tool_version, out, err).0
}

/// [`run_console`] and the bridge of the run: the run folder it started (`RunBridge::identity`)
/// and the first console or power signal it was given, which the runs of several profiles read
/// (`hbs_cli.md` 20.7.1).
pub(crate) fn run_console_observed(
    request: &crate::RunRequest,
    install: &Install,
    limits: &crate::HostLimits,
    tool_version: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> (
    Result<hbs_record::ExitCode, CliError>,
    std::sync::Arc<crate::run_bridge::RunBridge>,
) {
    let bridge = std::sync::Arc::new(crate::run_bridge::RunBridge::default());
    // A notification that cannot be installed or removed is said (8.5, 22.3; FR-FNB-12). A
    // removal failure after the run does not replace the run's folded code.
    let mut guard = match crate::console::ConsoleGuard::install(bridge.clone()) {
        Ok(guard) => guard,
        Err(error) => {
            crate::text::say(
                err,
                &crate::engine_control::error_message_in(crate::presentation::language(), &error),
            );
            return (Err(error), bridge);
        }
    };
    let result = crate::run::run_observed(
        request,
        install,
        limits,
        tool_version,
        out,
        err,
        Some(bridge.clone()),
    );
    bridge.complete();
    if let Err(error) = guard.close() {
        crate::text::say(
            err,
            &crate::engine_control::error_message_in(crate::presentation::language(), &error),
        );
    }
    (result, bridge)
}

pub fn pack_test(
    request: &PackTestRequest,
    install: &Install,
    root: &StoreRoot,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PackTestCode, CliError> {
    crate::packs::test(request, install, root, out, err)
}

pub fn pack_enable(
    request: &PackEnableRequest,
    install: &Install,
    root: &StoreRoot,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PackEnableCode, CliError> {
    crate::packs::enable(request, install, root, input, out, err)
}

pub fn pack_list(
    request: &PackListRequest,
    install: &Install,
    root: &StoreRoot,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PackListCode, CliError> {
    crate::packs::list(request, install, root, out, err)
}

/// `hbs pack dev <project pack folder>`: `pack enable` of a pack folder of a project, recorded
/// as in development of that folder (ADR 0060). The same confirmation; another place is refused.
pub fn pack_develop(
    request: &PackEnableRequest,
    install: &Install,
    root: &StoreRoot,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PackEnableCode, CliError> {
    crate::packs::develop(request, install, root, input, out, err)
}

pub fn pack_digest(
    request: &PackDigestRequest,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PackDigestCode, CliError> {
    crate::packs::digest(request, out, err)
}

pub fn pack_install(
    request: &PackInstallRequest,
    install: &Install,
    root: &StoreRoot,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PackInstallCode, CliError> {
    crate::packs::install(request, install, root, out, err)
}

pub fn pack_disable(
    request: &PackDisableRequest,
    root: &StoreRoot,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PackDisableCode, CliError> {
    crate::packs::disable(request, root, out, err)
}

pub fn probe(
    request: &ProbeRequest,
    install: &Install,
    root: &StoreRoot,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<ProbeCode, CliError> {
    if request.redacted {
        let result = crate::bench::probe(request, install, root, out, &mut std::io::sink());
        return match result {
            Ok(code) => Ok(code),
            Err(_) => {
                let detail = hbs_schema::human_text!(
                    "Probe: Unavailable (connection or input check failed)",
                    "탐침: 쓸 수 없음(연결 또는 입력 확인 실패)"
                );
                crate::text::say(err, detail.text(crate::presentation::language()));
                crate::text::say(
                    out,
                    crate::presentation::label("Probe exit code 2", "탐침 종료 코드 2"),
                );
                Err(CliError::MachineHost {
                    control: None,
                    detail,
                })
            }
        };
    }
    crate::bench::probe(request, install, root, out, err).inspect_err(|e| {
        // A bench whose layers cannot be used has its own line (`hbs_cli.md` "P2-C").
        let said = match e {
            CliError::BenchLayer(_) => crate::text::bench_error(e),
            _ => crate::console_format!(
                "hbs: Probe: Unavailable ({})",
                "hbs: 탐침: 쓸 수 없음({})",
                crate::text::bench_error(e)
            ),
        };
        crate::text::say(err, &said)
    })
}

pub fn safe(
    request: &SafeRequest,
    install: &Install,
    root: &StoreRoot,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<SafeCode, CliError> {
    crate::bench::safe(request, install, root, out, err).inspect_err(|e| {
        // A bench whose layers cannot be used has its own line (`hbs_cli.md` "P2-C").
        let said = match e {
            CliError::BenchLayer(_) => crate::text::bench_error(e),
            _ => crate::console_format!(
                "hbs: Safing: Unavailable ({})",
                "hbs: 안전화: 쓸 수 없음({})",
                crate::text::bench_error(e)
            ),
        };
        crate::text::say(err, &said)
    })
}
