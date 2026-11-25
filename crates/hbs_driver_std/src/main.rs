//! The descriptor-file driver, hosted by the product adapter runtime.
mod action;
#[cfg(test)]
#[path = "../tests/codecs/mod.rs"]
mod codecs;
mod config;
mod driver;
mod format;
mod frame;
mod io;
mod load;
mod register;
mod slcan;
mod template;
mod worker;
use hbs_wire::{
    Known,
    device::{ErrorData, ErrorKind, ErrorObject},
};
use std::{
    process::ExitCode,
    time::{Duration, Instant},
};

fn main() -> ExitCode {
    let loaded = (|| {
        let args = load::arguments(std::env::args_os().skip(1))?;
        let root = std::env::current_dir().map_err(|e| format!("working directory: {e}"))?;
        let executable = std::env::current_exe().map_err(|e| format!("executable path: {e}"))?;
        load::load(args, &root, &executable)
    })();
    let loaded = match loaded {
        Ok(loaded) => loaded,
        Err(detail) => return refuse(detail),
    };
    let identity = hbs_adapter::AdapterIdentity {
        peer: hbs_wire::device::PeerInfo {
            name: "hbs-driver-std".into(),
            version: env!("CARGO_PKG_VERSION").into(),
        },
        manifest_digest: loaded.digest.hex().into(),
    };
    match hbs_adapter::serve(
        driver::Driver::new(loaded),
        identity,
        hbs_adapter::PRODUCT_LIMITS,
    ) {
        Ok(exit) => ExitCode::from(exit.code() as u8),
        Err(error) => {
            eprintln!("hbs-driver-std: {error:?}");
            ExitCode::from(74)
        }
    }
}

fn refuse(detail: String) -> ExitCode {
    eprintln!("hbs-driver-std: {detail}");
    let kind = ErrorKind::Rejected;
    let error = ErrorObject {
        code: kind.code(),
        message: kind.as_str().into(),
        data: ErrorData {
            kind: Known::Known(kind),
            detail: Some(detail),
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
