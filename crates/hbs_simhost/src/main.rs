//! `hbs-sim.exe`: the simulator host that serves the twins of one run over stdio (contract 44,
//! host part).
//!
//! The description document is `docs/interfaces/hbs_sim.md`, sections 17 to 27. The host
//! reads the input files the argument vector names as exact bytes against their digests,
//! builds the unit table from the run's pack unit declarations, decodes the files with the
//! crates `hbs.exe` uses, resolves the DUT profile from its chain, builds one world with a twin
//! per role of the profile, and serves protocol bundles A and B on its stdin and stdout until
//! `shutdown` or the end of stdin: the calls of bundle A and the subscriptions, credit,
//! barriers and early stops of bundle B (contract 29e).
//!
//! - [`args`]: the argument vector (sections 18 and 18.1).
//! - [`start`]: the start order (sections 19 and 19.1). Every failure before serving ends the
//!   host with one line on stderr, nothing on stdout and exit code 2.
//! - [`session`]: the state of a session and the answer to each method (sections 21, 21.2,
//!   22).
//! - [`stream`]: the subscriptions and the `device.event` messages they get (section 21.2).
//! - [`serve`]: the event loop, the wait for credit and the end of the session (sections 20,
//!   20.1, 23).
//!
//! The host opens no device, port or network, writes no file, reads no environment variable
//! or setting, starts no process and never waits in real time. It sends no request and no
//! notification but `device.event`, and no `log`. Limits are not looked at: the guard is in
//! the engine of `hbs.exe`.

mod args;
mod serve;
mod session;
mod start;
mod stream;
mod text;

use std::ffi::OsString;
use std::process::ExitCode;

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
/// served connection failed. Nothing was written on stdout.
const EXIT_NOT_STARTED: u8 = 2;

/// Why the host ends other than by the clean end of its session.
#[derive(Debug)]
enum HostError {
    NotStarted(start::StartError),
    Transport(serve::TransportFailure),
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::from(EXIT_CLEAN),
        Err(error) => {
            report(&error);
            ExitCode::from(exit_code(&error))
        }
    }
}

/// Starts from the argument vector (sections 18 and 19) and serves until `shutdown` or the
/// end of stdin (sections 20 to 23). `Ok` is the clean end of the session.
fn run(args: &[OsString]) -> Result<(), HostError> {
    let session = start::session(args).map_err(HostError::NotStarted)?;
    // Step 10 of the start: nothing has been written on stdout before this.
    let (server, events) = hbs_rpc::serve_stdio(serve::policy())
        .map_err(|error| HostError::NotStarted(start::StartError::Serve(error)))?;
    serve::serve(&server, events, session).map_err(HostError::Transport)
}

/// The exit code of each way the host ends (section 24).
fn exit_code(error: &HostError) -> u8 {
    match error {
        HostError::NotStarted(_) => EXIT_NOT_STARTED,
        HostError::Transport(_) => EXIT_TRANSPORT,
    }
}

/// Writes the one stderr line of `error`. The text is not part of the contract.
fn report(error: &HostError) {
    let text = match error {
        HostError::NotStarted(error) => {
            format!("쓸 수 없음(서빙하지 않음): {}", start::describe(error))
        }
        HostError::Transport(serve::TransportFailure(detail)) => {
            format!("서빙 중에 전송이 끊김: {detail}")
        }
    };
    serve::note(&text);
}
