//! Why `hbs run`, `hbs check` or `hbs plan` stopped before it had a result (`hbs_cli.md`
//! sections 8 and 20.9).

use std::path::PathBuf;

use hbs_catalog::RegistryError;
use hbs_engine::EngineError;
use hbs_files::{ChainError, FindProjectError, InputError, TomlError};
use hbs_record::{ExitCode, FoldError};
use hbs_run_store::StoreError;
use hbs_text::TextError;
use hbs_wire::WireError;

/// Why [`run`](crate::run), [`check`](crate::check) or [`plan`](crate::plan) stopped. The
/// function has already written the message of the error to its `err` writer (the tables of
/// `hbs_cli.md` 8.2 to 8.5 and 20.9) when it returns one; the caller only turns it into the
/// exit code with [`CliError::exit_code`].
///
/// There is no `Display`: the text a user sees is the table of the description document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CliError {
    /// The request does not hold exactly one test file (stage 1 runs one).
    TestCount { count: usize },
    /// A path of the request or of the install is not Unicode. The record holds every path as
    /// the text that was received, so no lossy text stands in for it.
    NotUnicode { path: PathBuf },
    /// `out` cannot be made absolute (`std::path::absolute`). A usage error: no run folder
    /// and no record exist.
    OutPath { path: PathBuf, detail: String },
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
    /// The result lines could not be written to the output. The record is whole and was
    /// folded: `code` is the exit code of that fold, the one `run` would have returned.
    Output { detail: String, code: ExitCode },
    /// A test file's path cannot be made absolute (`std::path::absolute`) for the project
    /// search (contract 50, `hbs_cli.md` 20.4). A load error: no run folder.
    AbsolutePath { path: PathBuf, detail: String },
    /// `hbs_files::find_project` refused the absolute path of the test file at `path`, or
    /// could not look (`hbs_cli.md` 20.4).
    Project {
        path: PathBuf,
        error: FindProjectError,
    },
    /// Two test files of one request are in different projects (or one is in a project and
    /// the other is not): `first` is the first test file, `other` the first that differs.
    /// No project wins (`hbs_cli.md` 20.4).
    ProjectsDiffer { first: PathBuf, other: PathBuf },
    /// The DUT profile chain could not be read (`hbs_files::read_profile_chain`).
    Chain(ChainError),
    /// The roles of the run's profile use more types than the simulator is given
    /// ([`TYPE_INPUTS_MAX`](crate::TYPE_INPUTS_MAX), `hbs_cli.md` 20.10).
    TooManyTypes { count: usize },
    /// The simulator's units input could not be written (`hbs_wire::record::encode_units`
    /// refused the run's pack unit declarations, `hbs_cli.md` 20.4 A11). A load error: the
    /// simulator is not launched without it, since it would then decode with another unit
    /// table than the one the record header names.
    Units(WireError),
    /// The stage stub of contract 50 (plan C-1): a request this build does not do yet, a
    /// selection given to `run` until S2-N16b (`hbs_cli.md` 20.11). `what` is its spelling
    /// (`--test`, `--tag`). Nothing was read.
    NotInThisStage { what: &'static str },
}

impl CliError {
    /// The exit code of `hbs.exe` for this error (`hbs_cli.md` 6.2): 4 when a record was to
    /// be written and is incomplete, missing or unreadable (design 7 puts this before every
    /// other code), the folded code when only the result lines could not be shown (the
    /// record is the one truth), 2 for every other error.
    pub fn exit_code(&self) -> ExitCode {
        match self {
            CliError::Store(_) | CliError::Engine(_) | CliError::Fold(_) => ExitCode::Unconfirmed,
            CliError::Output { code, .. } => *code,
            CliError::TestCount { .. }
            | CliError::NotUnicode { .. }
            | CliError::OutPath { .. }
            | CliError::Input(_)
            | CliError::Text { .. }
            | CliError::Toml { .. }
            | CliError::Decode { .. }
            | CliError::Registry(_)
            | CliError::AbsolutePath { .. }
            | CliError::Project { .. }
            | CliError::ProjectsDiffer { .. }
            | CliError::Chain(_)
            | CliError::TooManyTypes { .. }
            | CliError::Units(_)
            | CliError::NotInThisStage { .. } => ExitCode::Errored,
        }
    }
}
