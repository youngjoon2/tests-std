//! The simulator host that serves the twins of one run over stdio (contract 44, host part): the
//! library of the package's two executables, the product host `hbs-sim.exe` ([`host`]) and the
//! test-only fault simulator `hbs-sim-faults.exe` ([`fault_host`], contracts 24 and 44
//! widened). No other crate depends on it (`tools/policy/layers.json`).
//!
//! The description document is `docs/interfaces/hbs_sim.md`, sections 17 to 27, and sections 28
//! to 31 for the widening of stage 3. The host reads the input files the argument vector names
//! as exact bytes against their digests, builds the unit table from the run's pack unit
//! declarations, decodes the files with the crates `hbs.exe` uses, resolves the DUT profile from
//! its chain, builds one world with a twin per role of the profile, and serves protocol bundles
//! A, B and E on its stdin and stdout until `shutdown` or the end of stdin: the calls of bundle A,
//! the subscriptions, credit, barriers and early stops of bundle B (contract 29e), and the
//! sessions and aggregate readings of bundle E (package P3-N2S).
//!
//! - `args`: the argument vector (sections 18 and 18.1).
//! - `start`: the start order (sections 19 and 19.1). Every failure before serving ends the
//!   host with one line on stderr, nothing on stdout and exit code 2.
//! - `session`: the state of a session and the answer to each method (sections 21, 21.2,
//!   22).
//! - `stream`: the subscriptions and the `device.event` messages they get (section 21.2).
//! - `serve`: the event loop, the wait for credit and the end of the session (sections 20,
//!   20.1, 23).
//! - `faults`: the fault simulator's files beside its executable and the application of its
//!   fault plan (sections 28.5 to 28.8).
//!
//! The product host opens no device, port or network, writes no file, reads no environment
//! variable or setting, starts no process and never waits in real time. It sends no request and
//! no notification but `device.event` and `device.session_event`, and no `log`. Limits are not looked at: the guard is in
//! the engine of `hbs.exe`. It reads no fault plan: the only way to faults is the test-only
//! executable (section 28.5). The fault simulator differs from it in two files only: it reads
//! its fault plan beside its own executable (28.6) and writes its journal there (29.2); the rest
//! of this paragraph holds for it too (sections 17 and 25, guarantee 6).
//!
//! When serving ends without `shutdown`, by the end of stdin or by a broken transport, the
//! stored safe plans of the session are due, the same on both ways (section 29.1): losing the
//! engine shows as either, after the moment it died. Both command the saved plans and record
//! their results before ending with code 0 (EOF) or code 1 (transport failure).

mod args;
mod faults;
mod safety;
mod serve;
mod session;
mod start;
mod stream;
mod text;

use std::ffi::OsString;
use std::process::ExitCode;

pub use faults::{FAULTS_SUFFIX, JOURNAL_SUFFIX, faults_path, journal_path};

/// The session ended cleanly: `shutdown` was answered, or stdin ended after every request
/// before it was answered, or stdin ended while a stream message waited for credit, after the
/// answers before that request (`hbs_sim.md` sections 23 and 24).
const EXIT_CLEAN: u8 = 0;

/// The transport broke while serving: an answer or a stream message could not be written (also
/// an answer or an item that has no wire form once the world has changed, H32 and H51), stdin
/// could not be read, the receive queue overflowed, more requests came than are held while a
/// message waits for credit, or the event stream ended without an end reason.
const EXIT_TRANSPORT: u8 = 1;

/// The host did not start serving: an argument, a read, a digest, the units input, a decode,
/// the profile chain, the registry, a role's type, the presence of the model, the world, or the
/// served connection failed; for the fault simulator also its fault plan (section 28.6).
/// Nothing was written on stdout.
const EXIT_NOT_STARTED: u8 = 2;

/// Why the host ends other than by the clean end of its session.
#[derive(Debug)]
enum HostError {
    NotStarted(start::StartError),
    /// The fault simulator's own start failed (section 28.6).
    Faults(faults::FaultStartError),
    Transport(serve::TransportFailure),
}

/// The product host `hbs-sim.exe` on the argument vector `args` (the program name left out):
/// starts (sections 18 and 19) and serves until `shutdown` or the end of stdin (sections 20 to
/// 23). The exit code is the one of section 24.
pub fn host(args: &[OsString]) -> ExitCode {
    finish(serve_product(args))
}

/// The test-only fault simulator `hbs-sim-faults.exe` on the argument vector `args`: the start
/// of the product host, then the fault plan beside this executable (sections 28.5 and 28.6),
/// then serving with its faults (28.8) and a newly created journal (29.2).
pub fn fault_host(args: &[OsString]) -> ExitCode {
    finish(serve_with_faults(args))
}

fn finish(served: Result<u8, HostError>) -> ExitCode {
    match served {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            report(&error);
            ExitCode::from(exit_code(&error))
        }
    }
}

/// Starts from the argument vector (sections 18 and 19) and serves until `shutdown` or the
/// end of stdin (sections 20 to 23). `Ok` is the clean end of the session.
fn serve_product(args: &[OsString]) -> Result<u8, HostError> {
    let session = start::session(args).map_err(HostError::NotStarted)?;
    serve_session(session, None)
}

/// The fault simulator's order (section 28.6): the product's start steps 1 to 9, the plan file
/// beside this executable, the plan applied to the session, then step 10 and serving. Nothing
/// is written on stdout before serving.
fn serve_with_faults(args: &[OsString]) -> Result<u8, HostError> {
    let session = start::session(args).map_err(HostError::NotStarted)?;
    // Step 9a: the plan beside this executable, whose path the operating system gives.
    let program = std::env::current_exe().map_err(|error| {
        HostError::Faults(faults::FaultStartError::Program {
            detail: error.to_string(),
        })
    })?;
    let plan = faults::read_plan(&program).map_err(HostError::Faults)?;
    let session = faults::apply(&plan, session, &program).map_err(HostError::Faults)?;
    serve_session(session, Some(&faults::journal_path(&program)))
}

/// Step 10 of the start, then serving: nothing has been written on stdout before this.
fn serve_session(
    mut session: session::Session,
    journal: Option<&std::path::Path>,
) -> Result<u8, HostError> {
    let (server, events) = hbs_rpc::serve_stdio(serve::policy())
        .map_err(|error| HostError::NotStarted(start::StartError::Serve(error)))?;
    let mut journal = safety::Journal::open(journal).map_err(HostError::Faults)?;
    let ended = serve::serve(&server, events, &mut session, &mut journal);
    let result = match ended {
        Ok(serve::Ended::Shutdown) => Ok(EXIT_CLEAN),
        Ok(serve::Ended::FaultExit(code)) => Ok(code),
        // The two ways serving ends without `shutdown` (section 29.1): the stored safe plans
        // are due on both, the same, before the end of each (code 0, or the one line of the
        // broken transport and code 1).
        Ok(serve::Ended::InputEnd) => {
            session.eof_safe(&mut journal);
            Ok(EXIT_CLEAN)
        }
        Err(failure) => {
            session.eof_safe(&mut journal);
            Err(HostError::Transport(failure))
        }
    };
    server.close_output();
    result
}

/// The exit code of each way the host ends (section 24).
fn exit_code(error: &HostError) -> u8 {
    match error {
        HostError::NotStarted(_) | HostError::Faults(_) => EXIT_NOT_STARTED,
        HostError::Transport(_) => EXIT_TRANSPORT,
    }
}

/// Writes the one stderr line of `error`. The text is not part of the contract. The host reads
/// no language setting (it reads no environment and no setting, `hbs_sim.md` 24), so the state
/// it ends in is said in both languages, English first, and the cause after it is the host's
/// own detail: argv places, paths, kinds of findings (FR-FNA-28, FR-VER-4). The cause is a
/// pair whose English half the line carries ([`text::on_console`]).
fn report(error: &HostError) {
    const NOT_SERVING: &str = "Unavailable (not serving) · 쓸 수 없음(서빙하지 않음)";
    let text = match error {
        HostError::NotStarted(error) => {
            format!(
                "{NOT_SERVING}: {}",
                text::on_console(&start::describe(error))
            )
        }
        HostError::Faults(error) => {
            format!(
                "{NOT_SERVING}: {}",
                text::on_console(&faults::describe(error))
            )
        }
        HostError::Transport(serve::TransportFailure(detail)) => format!(
            "The transport broke while serving · 서빙 중에 전송이 끊김: {}",
            text::on_console(detail)
        ),
    };
    serve::note(&text);
}
