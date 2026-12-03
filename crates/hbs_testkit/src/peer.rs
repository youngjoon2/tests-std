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
//!
//! Stage 3 directives (contract 47 widening, `docs/interfaces/hbs_testkit.md` section 12): the
//! `DIRECTIVE_*` constants below fix their spellings. A head directive stands between the format
//! line and the first request line, a request directive after the reply lines of its request
//! line, an end directive is the last line of the script. The peer parses the whole script
//! before acquiring a grip or reading input, then executes the directives as raw byte actions.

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
/// Exit code: a [`DIRECTIVE_CAPTURE`] could not be carried out while serving: a reply line names
/// it before a received line held its bytes, or the received line that holds its opening bytes
/// has no closing bytes after them. No reply line of that request was written.
pub const EXIT_CAPTURE: u8 = 93;

/// End directive `! stall`: once the request above is answered, the peer reads stdin no more
/// and stays, writing nothing (the host's writes back up, gate item I13). Only something else
/// ends it.
pub const DIRECTIVE_STALL: &str = "! stall";
/// End directive `! linger`: once the request above is answered, the peer answers nothing more
/// but keeps reading and journaling, and the end of stdin does not end it (an orphan that ignores
/// EOF, gate item G7). Only something else ends it.
pub const DIRECTIVE_LINGER: &str = "! linger";
/// Request directive `! late`, after the reply lines of its request line: those replies are
/// written only after the next request line has been received, just before that request is
/// answered (a late reply defined by an event, not by time).
pub const DIRECTIVE_LATE: &str = "! late";
/// End directive `! cut <code>`, the code decimal from 0 to 255: the peer writes the reply lines
/// of the request above, the last one without its LF, and ends with that code (output that ends
/// in the middle of a line).
pub const DIRECTIVE_CUT: &str = "! cut";
/// Head directive `! aside <prefix>`, the prefix being the bytes after the space: a received line
/// that starts with those bytes is journaled as received and not counted as a request (decision
/// OD-89: a client's heartbeat lines). The comparison is of bytes; there is no codec.
pub const DIRECTIVE_ASIDE: &str = "! aside";
/// Head directive `! grip file <name>`: before serving, the peer opens the file of that name in
/// the folder of its executable exclusively and holds it until it ends (an orphan that holds a
/// port, gate item G7; no COM port is opened).
pub const DIRECTIVE_GRIP_FILE: &str = "! grip file";
/// Head directive `! grip port`: before serving, the peer binds a listening socket to a free
/// 127.0.0.1 port, journals the port number, and holds the port until it ends.
pub const DIRECTIVE_GRIP_PORT: &str = "! grip port";
/// Head directive `! ready`: once the script is read and any grip held, just before the peer
/// reads its first input line, it journals [`JOURNAL_READY`] and flushes it to the disk (package
/// LOAD-5). A test that a product launches the peer for waits for that line
/// ([`crate::wait_for_journal_line`]) before a real-time limit of the product starts: the
/// process's start, which load can slow down, is then behind it.
pub const DIRECTIVE_READY: &str = "! ready";
/// The journal line of [`DIRECTIVE_READY`]. Like the argument lines it starts with `#`.
pub const JOURNAL_READY: &str = "# ready";
/// Head directive `! capture <name> <open> <close>`, three space-separated nonempty byte
/// strings: the first received line that holds `<open>` gives the bytes between it and the
/// next `<close>`; from then on every `<name>` in a reply line is written as those bytes (a value
/// only the host knows when it runs, such as a scratch folder it names in a request). The bytes
/// are copied as received, not decoded. A reply line that names a capture not yet taken ends the
/// peer with [`EXIT_CAPTURE`]. The journal is unchanged.
pub const DIRECTIVE_CAPTURE: &str = "! capture";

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
