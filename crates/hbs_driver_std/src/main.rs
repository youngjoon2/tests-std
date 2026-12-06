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
use hbs_schema::language::{Language, LocalizedText, RawSource};
use hbs_wire::{
    Known,
    device::{ErrorData, ErrorKind, ErrorObject},
};
use std::{
    process::ExitCode,
    time::{Duration, Instant},
};

/// A failed system call before the driver serves: `{what}: {system's text}` (the English half
/// the console has always written) and the Korean words with the system's text after the OS raw
/// marker (`ux.md` 13.1).
fn os_failure(english: &str, korean: &str, error: &std::io::Error) -> LocalizedText {
    LocalizedText {
        english: format!("{english}: {error}"),
        korean: format!(
            "{korean} · {}",
            RawSource::Os.marked_in(Language::Korean, &error.to_string())
        ),
    }
}

fn main() -> ExitCode {
    let loaded = (|| {
        let args = load::arguments(std::env::args_os().skip(1))?;
        let root = std::env::current_dir()
            .map_err(|e| os_failure("working directory", "작업 폴더를 알 수 없음", &e))?;
        let executable = std::env::current_exe()
            .map_err(|e| os_failure("executable path", "실행 파일의 경로를 알 수 없음", &e))?;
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
