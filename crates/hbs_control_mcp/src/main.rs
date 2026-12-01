//! `hbs_control_mcp.exe` (contract 59, 6.1): the stdio MCP server an agent starts with
//! `--ticket <absolute path>`. The end of its input ends it with 0. Arguments that are not that
//! pair end it before it reads a ticket or joins a pipe, and a failed MCP input or output stops
//! it; either is said in words on stderr and ends it with 1.

use hbs_control_mcp::{load_ticket, parse_server_args, serve};
use std::fmt;
use std::io;

/// The usage line after an argument error (contract 59, 6.1).
const USAGE: &str = "Usage: hbs_control_mcp --ticket <absolute path>";

/// Why the server ended other than at the end of its input, in words for a person. `main`
/// returns it, and the standard library writes `Error: ` and its `Debug` on stderr and ends with
/// 1: so its `Debug` is those words (BB3 FN-F10: before, the `Debug` of `ArgsError` and
/// `ServeError`, `Error: Missing`). This crate names nothing of `std::process` (the `control-mcp`
/// rule of `tools/policy/layers.json`), so the exit code is the library's.
struct Stopped(String);

impl fmt::Debug for Stopped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn main() -> Result<(), Stopped> {
    let path = parse_server_args(std::env::args_os().skip(1))
        .map_err(|error| Stopped(format!("{error}\n{USAGE}")))?;
    // The input is read on a thread of its own (`serve`), so it is a buffered `stdin()` rather
    // than this thread's lock.
    serve(
        load_ticket(&path),
        io::BufReader::new(io::stdin()),
        io::stdout().lock(),
        io::stderr().lock(),
    )
    .map_err(|error| Stopped(error.to_string()))
}
