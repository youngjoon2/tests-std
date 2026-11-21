//! The exit code of an error (`hbs_cli.md` 6.2): 4 when the record is incomplete, missing or
//! unreadable, the folded code when only the result lines could not be written, 2 otherwise.

use std::path::PathBuf;

use hbs_catalog::RegistryError;
use hbs_cli::CliError;
use hbs_engine::EngineError;
use hbs_files::{ChainError, FindProjectError, InputError, TomlError};
use hbs_record::{ExitCode, FoldError};
use hbs_run_store::StoreError;
use hbs_schema::{TypeId, TypeName};
use hbs_text::TextError;
use hbs_wire::WireError;

fn supply() -> TypeId {
    TypeId {
        name: match TypeName::new("supply") {
            Some(name) => name,
            None => panic!("`supply` is a type name"),
        },
        major: 1,
    }
}

#[test]
fn errors_before_a_record_exists_exit_with_2() {
    let path = PathBuf::from(r"tests\pass.hbt");
    let errors = [
        CliError::TestCount { count: 2 },
        CliError::NotUnicode { path: path.clone() },
        CliError::OutPath {
            path: PathBuf::from("기록"),
            detail: "the current folder is not known".to_owned(),
        },
        CliError::Input(InputError::Read {
            path: path.clone(),
            detail: "not found".to_owned(),
        }),
        CliError::Text {
            path: path.clone(),
            error: TextError::InvalidUtf8 {
                valid_up_to: 3,
                error_len: Some(1),
            },
        },
        CliError::Toml {
            path: path.clone(),
            error: TomlError::InvalidUtf8 { valid_up_to: 0 },
        },
        CliError::Decode { path: path.clone() },
        CliError::Registry(RegistryError::DuplicateType(supply())),
        // Contract 50 (`hbs_cli.md` 20.9): load errors and the stage stub, before any run
        // folder.
        CliError::AbsolutePath {
            path: PathBuf::new(),
            detail: "cannot make an empty path absolute".to_owned(),
        },
        CliError::Project {
            path: path.clone(),
            error: FindProjectError::NotAbsolute,
        },
        CliError::ProjectsDiffer {
            first: path.clone(),
            other: PathBuf::from(r"elsewhere\pair_b.hbt"),
        },
        CliError::Chain(ChainError::LengthMismatch {
            expected: 1,
            read: 2,
        }),
        CliError::TooManyTypes { count: 33 },
        // The units input of A11 that could not be written (the fix round of S2-C3).
        CliError::Units(WireError::Unencodable {
            detail: "a unit factor".to_owned(),
        }),
        CliError::NotInThisStage { what: "check" },
    ];
    for error in errors {
        assert_eq!(error.exit_code(), ExitCode::Errored, "{error:?}");
    }
}

#[test]
fn errors_of_the_record_exit_with_4() {
    let errors = [
        CliError::Store(StoreError::Create {
            path: PathBuf::from("기록"),
            detail: "access denied".to_owned(),
        }),
        CliError::Store(StoreError::Write {
            path: PathBuf::from(r"기록\run.jsonl"),
            detail: "disk full".to_owned(),
        }),
        CliError::Engine(EngineError::AlreadyFinished),
        CliError::Fold(FoldError::NoHeader),
    ];
    for error in errors {
        assert_eq!(error.exit_code(), ExitCode::Unconfirmed, "{error:?}");
    }
}

/// The slip it catches: an exit code for an unwritable stdout that is not the fold of the
/// record (`hbs_cli.md` 6.2 and 13, 1: the exit code is the fold of the record written and
/// read back).
#[test]
fn an_unwritable_result_keeps_the_exit_code_of_the_fold() {
    for code in [
        ExitCode::Clean,
        ExitCode::Failed,
        ExitCode::Errored,
        ExitCode::NothingRan,
        ExitCode::Unconfirmed,
    ] {
        let error = CliError::Output {
            detail: "pipe closed".to_owned(),
            code,
        };
        assert_eq!(error.exit_code(), code, "{error:?}");
    }
}
