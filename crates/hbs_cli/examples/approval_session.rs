//! A headless test entry point to the product engine with the review scenario's scratch machine store.
//! The app test installs the standard driver and connects it to a scripted loopback peer.
use std::{io, path::Path, process::ExitCode};

fn run() -> Result<u8, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let scenario = exe
        .parent()
        .and_then(Path::parent)
        .ok_or("missing scratch layout")?;
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .ok_or("missing workspace")?;
    if !scenario.starts_with(repo.join("target/testkit")) {
        return Err("missing testkit scenario".into());
    }
    let install = hbs_cli::Install::beside(&exe);
    let root = hbs_machine_store::read::StoreRoot::new(scenario.join("machine"))
        .map_err(|e| format!("{e:?}"))?;
    let pack = scenario.join("project/.hbstudio/packs/example.protected");
    let result = hbs_cli::pack_enable(
        &hbs_cli::PackEnableRequest {
            folder: pack,
            interpreter: None,
        },
        &install,
        &root,
        &mut &b"example.protected\n"[..],
        &mut io::sink(),
        &mut io::stderr(),
    )
    .map_err(|e| format!("{e:?}"))?;
    if result != hbs_cli::PackEnableCode::Enabled {
        return Err(format!("scratch pack admission: {result:?}"));
    }
    let pipe = hbs_cli::engine_stdio().map_err(|e| format!("{e:?}"))?;
    hbs_cli::engine_at(&install, pipe, "example", &mut io::stderr(), root)
        .map(|code| code as u8)
        .map_err(|e| format!("{e:?}"))
}
fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("approval scenario: {e}");
            ExitCode::FAILURE
        }
    }
}
