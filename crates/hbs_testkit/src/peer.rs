//! File rules of the replay peer `hbs-peer.exe` (decision OD-36), shared by the binary and the
//! tests that place it.
//!
//! A test copies `hbs-peer.exe` into a scratch install layout under the file name of the
//! program it stands in for. Beside that copy it puts the script `<file name>.script`; the peer
//! writes `<file name>.journal` there. For a copy `<layout>\hbs-sim.exe` the files are
//! `<layout>\hbs-sim.exe.script` and `<layout>\hbs-sim.exe.journal`.
//!
//! Script: the first line is the format line, `hbs-transcript 1` alone or followed by a space
//! and any text; then, one per line, `> ` plus a request line, `< ` plus a reply line,
//! `! exit <code>` or `! hold`. Lines end with LF; the bytes after the two-byte prefix are the
//! line, CR included. Every reply line belongs to the request line above it. A directive is the
//! last line of the script; it is carried out after the request above it was answered (or at
//! start, when no request line is above it).
//!
//! Journal: one line `# arg <argument>` per argument, in order, then every byte received on
//! stdin, as received.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

/// Appended to the peer's own file name to name its script.
pub const SCRIPT_SUFFIX: &str = ".script";
/// Appended to the peer's own file name to name its journal.
pub const JOURNAL_SUFFIX: &str = ".journal";
/// The format line of a script, alone or followed by a space and any text.
pub const SCRIPT_FORMAT: &str = "hbs-transcript 1";
/// Prefix of the journal line of one argument.
pub const JOURNAL_ARG_PREFIX: &str = "# arg ";

/// Exit code: the script or the journal could not be set up (script missing, unreadable or
/// malformed; journal not created; an argument the journal cannot hold). Nothing was answered.
pub const EXIT_SETUP: u8 = 90;
/// Exit code: a request arrived after the script's last request line. It is in the journal.
pub const EXIT_BEYOND_SCRIPT: u8 = 91;
/// Exit code: reading stdin, writing stdout or writing the journal failed while serving.
pub const EXIT_IO: u8 = 92;

/// `<program>` + [`SCRIPT_SUFFIX`]: the script a peer placed at `program` reads.
pub fn script_path(program: &Path) -> PathBuf {
    with_suffix(program, SCRIPT_SUFFIX)
}

/// `<program>` + [`JOURNAL_SUFFIX`]: the journal a peer placed at `program` writes.
pub fn journal_path(program: &Path) -> PathBuf {
    with_suffix(program, JOURNAL_SUFFIX)
}

fn with_suffix(program: &Path, suffix: &str) -> PathBuf {
    let mut path = OsString::from(program.as_os_str());
    path.push(suffix);
    PathBuf::from(path)
}
