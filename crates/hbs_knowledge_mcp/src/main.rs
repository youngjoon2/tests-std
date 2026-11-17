use hbs_knowledge_mcp::{load_snapshot, parse_server_args, serve};
use std::{
    io::{self, Write},
    process::ExitCode,
};

fn main() -> ExitCode {
    let path = match parse_server_args(std::env::args_os().skip(1)) {
        Ok(path) => path,
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "{error}");
            return ExitCode::from(2);
        }
    };
    match serve(
        load_snapshot(&path),
        io::stdin().lock(),
        io::stdout().lock(),
        io::stderr().lock(),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "stdio failure: {error}");
            ExitCode::from(1)
        }
    }
}
