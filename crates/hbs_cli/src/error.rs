//! Why `hbs run`, `hbs check` or `hbs plan` stopped before it had a result (`hbs_cli.md`
//! sections 8 and 20.9).

use std::path::PathBuf;

use hbs_engine::EngineError;
use hbs_files::{ChainError, FindProjectError, InputError, TomlError};
use hbs_record::{ExitCode, FoldError};
use hbs_run_store::StoreError;
use hbs_schema::{Name, TypeName};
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
    /// Two pack files offer one command group (`hbs_plan::ReachError`): why, in both languages.
    GroupReach {
        detail: hbs_schema::language::LocalizedText,
    },
    /// A Python or CSV test this command does not run (ADR 0076): why, in both languages.
    LiveTest {
        detail: hbs_schema::language::LocalizedText,
    },
    BenchRequest(hbs_wire::control::ErrorKind, Option<String>),
    MachineHost {
        detail: hbs_schema::language::LocalizedText,
        control: Option<(hbs_wire::control::ErrorKind, String)>,
    },
    Machine(Box<hbs_machine_store::read::StoreError>),
    Link(hbs_link::LinkError),
    /// A fault of the engine's control channel or of its own workers: why, in both languages.
    /// A `usage` refusal on the wire carries the English words as its detail.
    Control {
        words: hbs_schema::language::LocalizedText,
    },
    /// A run suite's start that is not the suite's run (ADR 0058, `hbs_cli.md` 「엔진 제어의
    /// 묶음 시작」): `detail` is the spelling of the refusal `usage` (`suite_selection`,
    /// `suite_entries`, `suite_duts`, `suite_invalid`), `words` why in both languages. No run
    /// folder.
    Suite {
        detail: &'static str,
        words: hbs_schema::language::LocalizedText,
    },
    /// The run suite file at `path` declares its DUT profiles (`duts`) and the command line gave
    /// `--dut` too (ADR 0058, `hbs_cli.md` 「실행 묶음」의 `SuiteDeclaresDuts`): the two do not
    /// both name the profiles, and neither is chosen. No run folder.
    SuiteDeclaresDuts {
        path: PathBuf,
    },
    /// The run suite file at `path` declares `count` DUT profiles, two or more, for a command
    /// that takes one profile (`hbs plan --suite`, a bench run; package SUITE-N2). No profile
    /// is chosen of them. No run folder.
    SuiteProfiles {
        path: PathBuf,
        count: usize,
    },
    Pack {
        path: PathBuf,
        detail: hbs_schema::language::LocalizedText,
    },
    /// The profile chain a controlled run read is not the one its caller saved (`hbs_cli.md`
    /// 22.3): why, in both languages (FX-CLI5), so that a refusal in either language says it in
    /// that language alone.
    ExpectedChain {
        detail: hbs_schema::language::LocalizedText,
    },
    InputDigest {
        expected: hbs_schema::Digest,
        actual: hbs_schema::Digest,
    },
    /// An option of the command line the run cannot take: its spelling and why, in both
    /// languages.
    RunOption {
        option: &'static str,
        detail: hbs_schema::language::LocalizedText,
    },
    /// A start at real speed of a run whose record would not be the one at virtual speed
    /// (FX-START, `hbs_cli.md` "엔진 제어의 시작"): why, in both languages. No run folder.
    RealTime {
        detail: hbs_schema::language::LocalizedText,
    },
    /// The request holds no test file (`hbs_cli.md` 20.4 A0): `count` is 0. A request of the
    /// command line always holds one or more.
    TestCount {
        count: usize,
    },
    /// A path of the request or of the install is not Unicode. The record holds every path as
    /// the text that was received, so no lossy text stands in for it.
    NotUnicode {
        path: PathBuf,
    },
    /// `out` cannot be made absolute (`std::path::absolute`). A usage error: no run folder
    /// and no record exist.
    OutPath {
        path: PathBuf,
        detail: String,
    },
    /// An input could not be read, its digest is not the expected one, or a path rule
    /// refused a path (the profile's file name, the model path of the profile).
    Input(InputError),
    /// The test file is not UTF-8.
    Text {
        path: PathBuf,
        error: TextError,
    },
    /// The project file, a file of the DUT profile chain or the simulation model is not TOML.
    Toml {
        path: PathBuf,
        error: TomlError,
    },
    /// The project file, a file of the DUT profile chain or the simulation model has error
    /// diagnostics; they were printed before the message.
    Decode {
        path: PathBuf,
    },
    /// The run folder, an input, a record line or the record read back failed. The record
    /// is incomplete or missing.
    Store(StoreError),
    /// The engine refused the plan or an input of the host: a defect of the host. The record
    /// has no tail.
    Engine(EngineError),
    /// Product bench execution or equipment shutdown failed before the tail.
    IncompleteBench(Box<CliError>),
    /// The record read back does not fold: it is not a record this version can show.
    Fold(FoldError),
    /// The result lines could not be written to the output. The record is whole and was
    /// folded: `code` is the exit code of that fold, the one `run` would have returned.
    Output {
        detail: String,
        code: ExitCode,
    },
    /// A test file's path cannot be made absolute (`std::path::absolute`) for the project
    /// search (contract 50, `hbs_cli.md` 20.4). A load error: no run folder.
    AbsolutePath {
        path: PathBuf,
        detail: String,
    },
    /// `hbs_files::find_project` refused the absolute path of the test file at `path`, or
    /// could not look (`hbs_cli.md` 20.4).
    Project {
        path: PathBuf,
        error: FindProjectError,
    },
    /// Two test files of one request are in different projects (or one is in a project and
    /// the other is not): `first` is the first test file, `other` the first that differs.
    /// No project wins (`hbs_cli.md` 20.4).
    ProjectsDiffer {
        first: PathBuf,
        other: PathBuf,
    },
    /// The DUT profile chain could not be read (`hbs_files::read_profile_chain`).
    Chain(ChainError),
    /// The roles of the run's profile use more types than the simulator is given
    /// ([`TYPE_INPUTS_MAX`](crate::TYPE_INPUTS_MAX), `hbs_cli.md` 20.10).
    TooManyTypes {
        count: usize,
    },
    /// A role of the run's profile, named by no `uses` line, whose type no usable pack gives
    /// (the registry's lookup is `Missing`). The simulator takes the type of every role of the
    /// profile and would not start without it, so `run` stops before it makes a run folder
    /// (`hbs_cli.md` 20.4 A11, 20.19 item 2; S2-C decisions 51 C3). A role a `uses` line names
    /// is a finding of the plan instead, and a refused plan starts no simulator.
    RoleTypeMissing {
        role: Name,
        type_name: TypeName,
    },
    /// The same for a type name two or more majors of the registry have (`Ambiguous`).
    RoleTypeAmbiguous {
        role: Name,
        type_name: TypeName,
    },
    /// The simulator's units input could not be written (`hbs_wire::record::encode_units`
    /// refused the run's pack unit declarations, `hbs_cli.md` 20.4 A11). A load error: the
    /// simulator is not launched without it, since it would then decode with another unit
    /// table than the one the record header names.
    Units(WireError),
    /// The bench's two layers could not be used (ADR 0057, `hbs_cli.md` "P2-C · 로컬 벤치 층"):
    /// before any device. The bench is never used with its shared layer alone. Boxed: the error
    /// of every command stays small.
    BenchLayer(Box<BenchLayerFault>),
}

/// Why the bench's layers could not be used (`hbs_cli.md` "P2-C · 로컬 벤치 층", the error
/// table): each is said by one line of that table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BenchLayerFault {
    /// The bench file's name is not `<name>.bench.toml`: it has no local layer's place.
    NotBenchName { path: PathBuf },
    /// The local layer is there and could not be read (`error` names why; never an absent or
    /// empty layer).
    Unreadable { path: PathBuf, error: InputError },
    /// The local layer has `count` findings of severity error (its decoder's and the
    /// layering's); `found` holds them in words for a caller with no console.
    Problems {
        path: PathBuf,
        count: usize,
        found: hbs_schema::language::LocalizedText,
    },
}

impl CliError {
    /// The exit code of `hbs.exe` for this error (`hbs_cli.md` 6.2): 4 when a record was to
    /// be written and is incomplete, missing or unreadable (design 7 puts this before every
    /// other code), the folded code when only the result lines could not be shown (the
    /// record is the one truth), 2 for every other error.
    pub fn exit_code(&self) -> ExitCode {
        match self {
            CliError::Engine(EngineError::SafeOrderRefused(_)) => ExitCode::Errored,
            CliError::Store(_)
            | CliError::Engine(_)
            | CliError::Fold(_)
            | CliError::IncompleteBench(_) => ExitCode::Unconfirmed,
            CliError::Output { code, .. } => *code,
            CliError::BenchRequest(..)
            | CliError::MachineHost { .. }
            | CliError::GroupReach { .. }
            | CliError::LiveTest { .. }
            | CliError::Machine(_)
            | CliError::Link(_)
            | CliError::Control { .. }
            | CliError::Suite { .. }
            | CliError::SuiteDeclaresDuts { .. }
            | CliError::SuiteProfiles { .. }
            | CliError::Pack { .. }
            | CliError::ExpectedChain { .. }
            | CliError::InputDigest { .. }
            | CliError::RunOption { .. }
            | CliError::RealTime { .. }
            | CliError::TestCount { .. }
            | CliError::NotUnicode { .. }
            | CliError::OutPath { .. }
            | CliError::Input(_)
            | CliError::Text { .. }
            | CliError::Toml { .. }
            | CliError::Decode { .. }
            | CliError::AbsolutePath { .. }
            | CliError::Project { .. }
            | CliError::ProjectsDiffer { .. }
            | CliError::Chain(_)
            | CliError::TooManyTypes { .. }
            | CliError::RoleTypeMissing { .. }
            | CliError::RoleTypeAmbiguous { .. }
            | CliError::Units(_)
            | CliError::BenchLayer(_) => ExitCode::Errored,
        }
    }
}

impl From<BenchLayerFault> for CliError {
    fn from(fault: BenchLayerFault) -> Self {
        CliError::BenchLayer(Box::new(fault))
    }
}
