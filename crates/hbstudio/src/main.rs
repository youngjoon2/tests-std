//! The `hbstudio` executable (contract 49; S2-CG plan 7.4; `hbstudio.md` 49.3): a few lines
//! that start the assembly of the library on the platform of the running machine. It has no
//! console window, reads no command line and no environment variable (ST-4).
//!
//! Stage stub until package S2-G7 (`hbstudio.md` 49.17): the app folders of the running user
//! reach the assembly through `hbs_workspace` from contract 27 row a2 on (plan OD-43), and the
//! assembly does not start yet, so the executable exits at once with a code that is not zero.
//! Package S2-G7 writes the real start: `gpui_platform::application()`, `AppInputs::new` over
//! those folders, `Assembly::start`, and an exit code that is not zero when the start or the
//! main window failed.
#![windows_subsystem = "windows"]

use std::process::ExitCode;

fn main() -> ExitCode {
    ExitCode::FAILURE
}
