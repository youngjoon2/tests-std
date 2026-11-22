//! The fault simulator's part of the start (`hbs_sim.md` 28.5, 28.6 and 28.8): the files
//! beside its own executable, the read of its fault plan, and the application of that plan to
//! the session.
//!
//! Only the test-only executable `hbs-sim-faults.exe` takes this path; the product host
//! `hbs-sim.exe` never reads a fault plan (`hbs_sim.md` 28.5). A test places the fault simulator
//! in an install layout under the file name `hbs-sim.exe`, with the plan file beside it, the way
//! the replay peer is placed (`hbs_testkit.md` 6.1): for a copy `<layout>\hbs-sim.exe` the plan is
//! `<layout>\hbs-sim.exe.faults` and the journal of the safe plan (section 29) is
//! `<layout>\hbs-sim.exe.journal`.
//!
//! Applying a plan (decoding the file, building the world with it, the host's share of the
//! faults, the journal) is not in this stage: the fault simulator reads the plan file and then
//! ends before it serves, with code 2 and the stage stub on stderr. Package S3-F1 writes it
//! (`hbs_sim.md` 28.1).

use hbs_files::{InputError, read_input};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::session::Session;

/// Appended to the fault simulator's own file name to name its fault plan (`hbs_sim.md` 28.5).
pub const FAULTS_SUFFIX: &str = ".faults";

/// Appended to the fault simulator's own file name to name the journal it writes the lines of
/// the safe plan of a serving that ends without `shutdown` to (`hbs_sim.md` 29.2): made new at
/// the end of its start, never over a file already there.
pub const JOURNAL_SUFFIX: &str = ".journal";

/// `<program>` + [`FAULTS_SUFFIX`]: the fault plan a fault simulator placed at `program` reads.
pub fn faults_path(program: &Path) -> PathBuf {
    with_suffix(program, FAULTS_SUFFIX)
}

/// `<program>` + [`JOURNAL_SUFFIX`]: the journal a fault simulator placed at `program` writes.
pub fn journal_path(program: &Path) -> PathBuf {
    with_suffix(program, JOURNAL_SUFFIX)
}

fn with_suffix(program: &Path, suffix: &str) -> PathBuf {
    let mut path = OsString::from(program.as_os_str());
    path.push(suffix);
    PathBuf::from(path)
}

/// Why the fault simulator did not start serving, beyond the reasons of the product's start
/// (`hbs_sim.md` 28.6, exit code 2).
#[derive(Debug)]
pub enum FaultStartError {
    /// The path of this executable is not known, so neither is the plan beside it.
    Program { detail: String },
    /// The fault plan beside this executable cannot be read.
    Read(InputError),
    /// Stage stub: applying a fault plan is not in this stage. Package S3-F1 writes it and
    /// removes this variant (`hbs_sim.md` 28.1).
    NotInThisStage,
}

/// The bytes of the fault plan beside `program`, read as exact bytes (`hbs_sim.md` 28.6).
pub fn read_plan(program: &Path) -> Result<Vec<u8>, FaultStartError> {
    read_input(&faults_path(program), None)
        .map(|file| file.bytes)
        .map_err(FaultStartError::Read)
}

/// The session with the fault plan of `bytes` (`hbs_sim.md` 28.6 to 28.8): the plan decoded,
/// the world built with it (`World::with_faults`), the host's share of its faults and the
/// journal set up.
///
/// Not in this stage: the answer is [`FaultStartError::NotInThisStage`] for every plan, before
/// anything of it is read, and the session is dropped unserved. Package S3-F1 writes it.
pub fn apply(bytes: &[u8], session: Session) -> Result<Session, FaultStartError> {
    let _ = (bytes, session);
    Err(FaultStartError::NotInThisStage)
}

/// The stderr text of a failure of the fault simulator's start: the file and what is wrong
/// there (ER-2). The text is not part of the contract; the stage stub says "not in this
/// stage", which the process test of this stage looks for (`hbs_sim.md` 28.1).
pub fn describe(error: &FaultStartError) -> String {
    match error {
        FaultStartError::Program { detail } => format!(
            "the path of this executable, beside which the fault plan is, is not known: {detail}"
        ),
        FaultStartError::Read(InputError::Read { path, detail }) => format!(
            "{}: the fault plan cannot be read: {detail}",
            path.display()
        ),
        FaultStartError::Read(InputError::DigestMismatch {
            path,
            expected,
            actual,
        }) => format!(
            "{}: the fault plan has digest {}, not {}",
            path.display(),
            actual.as_str(),
            expected.as_str()
        ),
        FaultStartError::Read(InputError::PathForm { text }) => {
            format!("{text}: the fault plan's path is not a path this host reads")
        }
        FaultStartError::NotInThisStage => "the fault plan is not applied: applying a fault \
             plan is not in this stage (contracts 24 and 44 widened, hbs_sim.md section 28; \
             package S3-F1 writes it), so the session is not served"
            .to_owned(),
    }
}
