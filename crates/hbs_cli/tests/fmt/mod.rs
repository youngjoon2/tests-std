//! `hbs fmt <file.hbt>... [--check]` (`hbs_cli.md` 19): the arguments after `fmt` and their
//! usage errors (`args`), what the command does to files, run as `hbs.exe` under the bounded
//! supervisor in a folder whose name holds Hangul and a space (`files`), and what only a call
//! in this process can show (`calls`).

mod args;
mod calls;
mod files;

use std::ffi::OsString;
use std::io::Write;
use std::path::Path;

use hbs_cli::{FmtCode, FmtRequest};
use hbs_testkit::{Bounded, run_bounded};

use crate::support::PROGRAM;

/// The usage line of `hbs_cli.md` 19.1.
pub const FMT_USAGE: &str = "사용법: hbs fmt <file.hbt>... [--check]";

/// `hbs.exe` as cargo built it.
pub fn hbs() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_hbs"))
}

/// Runs `hbs.exe` with `args` in `cwd`, inside the worker of a supervised test.
pub fn ran(args: &[OsString], cwd: &Path) -> Bounded {
    run_bounded(hbs(), &crate::support::korean_args(args), cwd, b"", PROGRAM)
}

/// The surface of section 19: the signature of `fmt` and the exit codes of 19.3 in the order
/// of their weight. The slips these catch: another signature, another number for a code, and an
/// order in which the largest code is not the one of 19.3.
#[test]
fn fmt_keeps_its_signature_and_its_codes() {
    let _: fn(&FmtRequest, &mut dyn Write, &mut dyn Write) -> FmtCode = hbs_cli::fmt;
    let codes = [FmtCode::Clean, FmtCode::WouldChange, FmtCode::Errored];
    assert_eq!(codes.map(|code| code as u8), [0, 1, 2]);
    assert!(codes.is_sorted());
    assert_eq!(codes.iter().max(), Some(&FmtCode::Errored));
}
