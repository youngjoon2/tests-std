//! Why `hbs run` stopped before it had a folded result (`hbs_cli.md` section 8).

use std::path::PathBuf;

use hbs_catalog::RegistryError;
use hbs_engine::EngineError;
use hbs_files::{InputError, TomlError};
use hbs_record::{ExitCode, FoldError};
use hbs_run_store::StoreError;
use hbs_text::TextError;

/// Why [`run`](crate::run) stopped. `run` has already written the message of the error to
/// its `err` writer (the table of `hbs_cli.md` 8.2 to 8.5) when it returns one; the caller
/// only turns it into the exit code with [`CliError::exit_code`].
///
/// There is no `Display`: the text a user sees is the table of the description document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CliError {
    /// The request does not hold exactly one test file (stage 1 runs one).
    TestCount { count: usize },
    /// An input could not be read, its digest is not the expected one, or a path rule
    /// refused a path (the profile's file name, the model path of the profile).
    Input(InputError),
    /// The test file is not UTF-8.
    Text { path: PathBuf, error: TextError },
    /// A DUT profile, simulation model or type file is not TOML.
    Toml { path: PathBuf, error: TomlError },
    /// A DUT profile, simulation model or type file has error diagnostics; they were
    /// printed before the message.
    Decode { path: PathBuf },
    /// The loaded types are not a registry.
    Registry(RegistryError),
    /// The run folder, an input, a record line or the record read back failed. The record
    /// is incomplete or missing.
    Store(StoreError),
    /// The engine refused the plan or an input of the host: a defect of the host. The record
    /// has no tail.
    Engine(EngineError),
    /// The record read back does not fold: it is not a record this version can show.
    Fold(FoldError),
    /// The result lines could not be written to the output.
    Output { detail: String },
    /// Stage stub: the body is not written in this stage. Removed by S1-15.
    NotInThisStage,
}

impl CliError {
    /// The exit code of `hbs.exe` for this error (`hbs_cli.md` 6.2): 4 when a record was to
    /// be written and is incomplete, missing or unreadable (design 7 puts this before every
    /// other code), 2 for every other error.
    pub fn exit_code(&self) -> ExitCode {
        match self {
            CliError::Store(_) | CliError::Engine(_) | CliError::Fold(_) => ExitCode::Unconfirmed,
            CliError::TestCount { .. }
            | CliError::Input(_)
            | CliError::Text { .. }
            | CliError::Toml { .. }
            | CliError::Decode { .. }
            | CliError::Registry(_)
            | CliError::Output { .. }
            | CliError::NotInThisStage => ExitCode::Errored,
        }
    }
}
