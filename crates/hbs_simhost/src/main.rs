//! `hbs-sim.exe`: the simulator host that serves the twins of one run over stdio (contract 44,
//! host part).
//!
//! The description document is `docs/interfaces/hbs_sim.md`, sections 17 to 27: the argument
//! vector, the start order, serving protocol bundle A on stdin and stdout, the end of the
//! session and the exit codes. This is the contract skeleton. It refuses to start, the way the
//! contract says the host ends for every failure before it serves: one message on stderr,
//! nothing on stdout, exit code 2. It never answers a request, so no host can take it for a
//! simulator that served. The stage-1 implementation package of this crate fills [`run`] and
//! removes [`HostError::NotInThisStage`].

use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

/// Exit code of a host that did not start serving (`hbs_sim.md` section 24): an argument, a
/// read, a digest, a decode or the world failed, or the served connection could not be set up.
/// Nothing was written on stdout.
const EXIT_NOT_STARTED: u8 = 2;

/// Why the host ends other than by the clean end of its session.
#[derive(Debug)]
enum HostError {
    /// Skeleton only. Removed by the stage-1 implementation package of this crate.
    NotInThisStage,
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            report(&error);
            ExitCode::from(exit_code(&error))
        }
    }
}

/// Starts from the argument vector (`hbs_sim.md` sections 18 and 19) and serves until
/// `shutdown` or the end of stdin (sections 20 to 23). `Ok` is the clean end of the session
/// (exit code 0).
fn run(args: &[OsString]) -> Result<(), HostError> {
    let _ = args;
    Err(HostError::NotInThisStage)
}

/// The exit code of each way the host ends (`hbs_sim.md` section 24).
fn exit_code(error: &HostError) -> u8 {
    match error {
        HostError::NotInThisStage => EXIT_NOT_STARTED,
    }
}

/// Writes the one stderr line of `error`. The text is not part of the contract.
fn report(error: &HostError) {
    let text = match error {
        HostError::NotInThisStage => {
            "쓸 수 없음(시뮬레이터 호스트의 본문이 이 단계에 없다: 계약 44의 골격)"
        }
    };
    // A failed write to stderr leaves no other place to report to; the exit code still tells
    // the parent that the host did not serve.
    let _ = writeln!(std::io::stderr().lock(), "hbs-sim: {text}");
}
