//! The exit code of an error (`hbs_cli.md` 6.2): 4 when the record is incomplete, missing or
//! unreadable, 2 otherwise.

use std::path::PathBuf;

use hbs_catalog::RegistryError;
use hbs_cli::CliError;
use hbs_engine::EngineError;
use hbs_files::{InputError, TomlError};
use hbs_record::{ExitCode, FoldError};
use hbs_run_store::StoreError;
use hbs_schema::{TypeId, TypeName};
use hbs_text::TextError;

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
        CliError::Decode { path },
        CliError::Registry(RegistryError::DuplicateType(supply())),
        CliError::Output {
            detail: "pipe closed".to_owned(),
        },
        CliError::NotInThisStage,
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
