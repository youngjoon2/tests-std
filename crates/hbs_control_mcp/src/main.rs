use hbs_control_mcp::{load_ticket, parse_server_args, serve};
use std::io;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = parse_server_args(std::env::args_os().skip(1))?;
    // The input is read on a thread of its own (`serve`), so it is a buffered `stdin()` rather
    // than this thread's lock.
    serve(
        load_ticket(&path),
        io::BufReader::new(io::stdin()),
        io::stdout().lock(),
        io::stderr().lock(),
    )?;
    Ok(())
}
