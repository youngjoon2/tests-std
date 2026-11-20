//! `hbs.exe` entry point (contract 21, `docs/interfaces/hbs_cli.md` 2.1).
//!
//! Skeleton: the command line is not read and nothing runs in this stage. The entry point
//! says so on stderr with the stub row of `hbs_cli.md` 8.6 and exits with 2, so no caller
//! can take the skeleton for a run that passed or ran nothing. The implementation package
//! S1-15 writes the entry point of `hbs_cli.md` 2.1 in its place.

use std::io::Write;
use std::process::ExitCode;

/// The stub row of `hbs_cli.md` 8.6.
const NOT_IN_THIS_STAGE: &str = "hbs: 쓸 수 없음(이 단계에 없음: hbs run의 본문이 아직 없다)";

fn main() -> ExitCode {
    // When stderr cannot be written either, nothing else can carry the text; the exit code
    // still says that nothing ran.
    let _written = writeln!(std::io::stderr(), "{NOT_IN_THIS_STAGE}");
    ExitCode::from(2)
}
