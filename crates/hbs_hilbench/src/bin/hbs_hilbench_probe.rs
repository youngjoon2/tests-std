use hbs_hilbench::probe::{ProbeRequest, USAGE};
use std::process::ExitCode;

fn main() -> ExitCode {
    let result = ProbeRequest::from_args(std::env::args_os().skip(1)).and_then(|request| {
        eprintln!("Probe PID: {}", std::process::id());
        futures::executor::block_on(request.run())
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{USAGE}\n{error}");
            ExitCode::FAILURE
        }
    }
}
