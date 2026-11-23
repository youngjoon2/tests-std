//! The exit code of an error (`hbs_cli.md` 6.2): 4 when the record is incomplete, missing or
//! unreadable, the folded code when only the result lines could not be written, 2 otherwise.

use std::path::PathBuf;

use hbs_cli::CliError;
use hbs_engine::EngineError;
use hbs_files::{ChainError, FindProjectError, InputError, TomlError};
use hbs_record::{ExitCode, FoldError};
use hbs_run_store::StoreError;
use hbs_schema::{Name, TypeName};
use hbs_text::TextError;
use hbs_wire::WireError;

#[test]
fn errors_before_a_record_exists_exit_with_2() {
    let path = PathBuf::from(r"tests\pass.hbt");
    let errors = [
        // From S2-N16b on `run` takes several test files: `TestCount` is a request without one
        // (`hbs_cli.md` 20.3, 20.4 A0).
        CliError::TestCount { count: 0 },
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
        // Contract 50 (`hbs_cli.md` 20.9): load errors, before any run folder. The stage stub of
        // the selection and the registry error of the stage-1 load path (`Registry`) went with
        // them in S2-N16b (the stage-end gate forbids the stub's name in a source file).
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
        // A role of the profile no `uses` line names, whose type the registry does not give or
        // gives in two majors (S2-C decisions 51 C3): load errors, before any run folder.
        CliError::RoleTypeMissing {
            role: Name::new("spare").unwrap(),
            type_name: TypeName::new("nosuch").unwrap(),
        },
        CliError::RoleTypeAmbiguous {
            role: Name::new("spare").unwrap(),
            type_name: TypeName::new("beta.y").unwrap(),
        },
        CliError::Engine(EngineError::SafeOrderRefused(Box::new(
            hbs_record::PreflightRefusal {
                kind: "safe_order_incomplete".into(),
                subject: "example".into(),
                place: None,
            },
        ))),
        // The units input of A11 that could not be written (the fix round of S2-C3).
        CliError::Units(WireError::Unencodable {
            detail: "a unit factor".to_owned(),
        }),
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
