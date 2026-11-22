//! `hbs-driver-std.exe`: the descriptor-file driver (design 11; contract 35). The contract row
//! S3-C3a d writes it.

//! Contract 35 executable. S3-N5c replaces the explicit startup refusal with the driver.
use hbs_wire::{
    Known,
    device::{ErrorData, ErrorKind, ErrorObject},
};
use std::{
    process::ExitCode,
    time::{Duration, Instant},
};

fn main() -> ExitCode {
    let kind = ErrorKind::Unsupported;
    let error = ErrorObject {
        code: kind.code(),
        message: kind.as_str().into(),
        data: ErrorData {
            kind: Known::Known(kind),
            detail: Some("NotInThisStage: hbs-driver-std".into()),
        },
    };
    match hbs_adapter::reject_initialize(&error, Instant::now() + Duration::from_secs(5)) {
        Ok(()) => ExitCode::from(2),
        Err(error) => {
            eprintln!("hbs-driver-std: {error:?}");
            ExitCode::from(74)
        }
    }
}
