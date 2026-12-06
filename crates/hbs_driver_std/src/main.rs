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
#[cfg(test)]
#[path = "../tests/words/mod.rs"]
mod words;
mod worker;
use hbs_schema::{human_text, language::LocalizedText};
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
        let root = std::env::current_dir().map_err(|e| {
            human_text!(
                "working directory: {e}",
                "작업 폴더를 알 수 없음 · 운영체제 원문: {e}"
            )
        })?;
        let executable = std::env::current_exe().map_err(|e| {
            human_text!(
                "executable path: {e}",
                "실행 파일의 경로를 알 수 없음 · 운영체제 원문: {e}"
            )
        })?;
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
            stderr(io::adapter_words(&error));
            ExitCode::from(74)
        }
    }
}

/// One line on stderr, which a host keeps as the detail of the driver's early end. It carries
/// one text: the English half, through the same boundary as the wire (`io::wire_text`).
fn stderr(text: LocalizedText) {
    eprintln!("hbs-driver-std: {}", io::wire_text(text));
}

fn refuse(detail: LocalizedText) -> ExitCode {
    let detail = io::wire_text(detail);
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
            stderr(io::adapter_words(&error));
            ExitCode::from(74)
        }
    }
}
