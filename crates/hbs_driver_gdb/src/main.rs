//! The debugger adapter accepts only the listed native driver in its pack directory.
mod backend;
mod fault;
use hbs_driver_gdb::layout;
mod target;
use hbs_wire::{
    Known,
    device::{ErrorData, ErrorKind, ErrorObject, PeerInfo},
};
use std::{
    process::ExitCode,
    time::{Duration, Instant},
};

fn main() -> ExitCode {
    let result = (|| {
        if std::env::args_os().nth(1).is_some() {
            return Err(fault::wire_text(hbs_schema::human_text!(
                "the native GDB adapter accepts no launch arguments",
                "네이티브 GDB 어댑터는 실행 인자를 받지 않는다"
            )));
        }
        let folder = std::env::current_dir().map_err(|e| e.to_string())?;
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let files = hbs_files::executable_pack::Files::read(&folder)?;
        let driver = files.native_driver(&exe)?.clone();
        let identity = hbs_adapter::AdapterIdentity {
            peer: PeerInfo {
                name: "hbs-driver-gdb".into(),
                version: env!("CARGO_PKG_VERSION").into(),
            },
            manifest_digest: files.digest.hex().into(),
        };
        let backend = backend::Backend::new(files, driver).map_err(fault::wire_text)?;
        Ok((backend, identity))
    })();
    match result {
        Ok((backend, identity)) => {
            match hbs_adapter::serve(backend, identity, hbs_adapter::PRODUCT_LIMITS) {
                Ok(exit) => ExitCode::from(exit.code() as u8),
                Err(error) => {
                    eprintln!("hbs-driver-gdb: {error:?}");
                    ExitCode::from(74)
                }
            }
        }
        Err(detail) => {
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
                    eprintln!("hbs-driver-gdb: {error:?}");
                    ExitCode::from(74)
                }
            }
        }
    }
}
