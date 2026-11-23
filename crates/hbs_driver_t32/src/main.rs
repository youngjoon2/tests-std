//! Contract 40. Startup failures retain their protocol reason.
use hbs_wire::{
    Known,
    device::{ErrorData, ErrorKind, ErrorObject},
};
use std::process::ExitCode;
use std::time::{Duration, Instant};

fn main() -> ExitCode {
    let kind = ErrorKind::Unsupported;
    let error = ErrorObject {
        code: kind.code(),
        message: kind.as_str().into(),
        data: ErrorData {
            kind: Known::Known(kind),
            detail: Some("contract 40: t32 backend is not yet connected".into()),
        },
    };
    match hbs_adapter::reject_initialize(&error, Instant::now() + Duration::from_secs(5)) {
        Ok(()) => ExitCode::from(2),
        Err(e) => {
            eprintln!("hbs-driver-t32: {e:?}");
            ExitCode::from(74)
        }
    }
}
