use hbs_knowledge_mcp::{load_snapshot, parse_server_args, serve};
use std::io;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = parse_server_args(std::env::args_os().skip(1))?;
    serve(
        load_snapshot(&path),
        io::stdin().lock(),
        io::stdout().lock(),
        io::stderr().lock(),
    )?;
    Ok(())
}
