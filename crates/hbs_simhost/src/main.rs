//! `hbs-sim.exe`: the simulator host that serves the twins of one run over stdio (contract 44,
//! host part).
//!
//! The description document is `docs/interfaces/hbs_sim.md`, sections 17 to 27. The host is the
//! library of this package (`hbs_simhost::host`); this executable hands it the argument vector
//! without the program name and ends with the exit code it returns (section 24). It reads no
//! fault plan (section 28.5).

use std::ffi::OsString;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    hbs_simhost::host(&args)
}
