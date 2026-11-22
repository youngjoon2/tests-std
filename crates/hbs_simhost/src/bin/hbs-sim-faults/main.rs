//! `hbs-sim-faults.exe`: the test-only fault simulator of this package (contracts 24 and 44
//! widened, `docs/interfaces/hbs_sim.md` section 28; N plan OD-44 (a)).
//!
//! It is the product host with a fault plan: the same start, then the plan file beside its own
//! executable (`<this file>.faults`), then serving with its faults (`hbs_simhost::fault_host`).
//! Tests place it in an install layout under the name `hbs-sim.exe`; it is not part of the
//! product install layout, and nothing of the product starts it. Applying the plan is not in
//! this stage: it ends before serving with code 2 and the stage stub on stderr (package S3-F1
//! writes it).

use std::ffi::OsString;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    hbs_simhost::fault_host(&args)
}
