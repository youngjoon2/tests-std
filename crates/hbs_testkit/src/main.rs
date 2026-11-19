//! `hbs-peer.exe`: the replay peer that answers from a hand-written script (contract 47,
//! decision OD-36). The file rules are in `hbs_testkit::peer`.
//!
//! It answers the k-th line received on stdin with the reply lines of the script's k-th request
//! line, as raw bytes, and then carries out a directive that follows them. It never compares
//! what it received with the script and knows no JSON: the test compares the journal.
//! `! exit <code>` ends the process with that code; `! hold` stops answering and keeps reading;
//! a request beyond the script ends it with `EXIT_BEYOND_SCRIPT`; end of stdin ends it with 0.

use hbs_testkit::peer;
use std::{
    fs::{self, File},
    io::{self, BufRead, Write},
    path::Path,
    process::ExitCode,
};

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(failure) => {
            // The exit code carries the failure even when stderr is gone.
            let _ = writeln!(io::stderr().lock(), "replay peer: {}", failure.message);
            ExitCode::from(failure.code)
        }
    }
}

struct Failure {
    code: u8,
    message: String,
}

fn setup(message: String) -> Failure {
    Failure {
        code: peer::EXIT_SETUP,
        message,
    }
}

fn io_failure(what: &str, error: &io::Error) -> Failure {
    Failure {
        code: peer::EXIT_IO,
        message: format!("{what} failed: {error}"),
    }
}

fn run() -> Result<u8, Failure> {
    let program = std::env::current_exe()
        .map_err(|error| setup(format!("naming its own executable failed: {error}")))?;
    let journal_path = peer::journal_path(&program);
    let mut journal = File::create_new(&journal_path).map_err(|error| {
        setup(format!(
            "creating the journal {} failed: {error}",
            journal_path.display()
        ))
    })?;
    for (index, argument) in std::env::args_os().skip(1).enumerate() {
        let number = index + 1;
        let Some(text) = argument.to_str() else {
            return Err(setup(format!("argument {number} is not valid Unicode")));
        };
        if text.contains(['\n', '\r']) {
            return Err(setup(format!(
                "argument {number} holds a line break, which a journal line cannot hold"
            )));
        }
        let line = format!("{}{text}\n", peer::JOURNAL_ARG_PREFIX);
        journal
            .write_all(line.as_bytes())
            .map_err(|error| io_failure("writing the journal", &error))?;
    }
    let script = load(&peer::script_path(&program))?;
    serve(&script, &mut journal)
}

fn load(path: &Path) -> Result<Script, Failure> {
    let bytes = fs::read(path).map_err(|error| {
        setup(format!(
            "reading the script {} failed: {error}",
            path.display()
        ))
    })?;
    Script::parse(&bytes).map_err(|problem| setup(format!("script {}: {problem}", path.display())))
}

#[derive(Clone, Copy)]
enum Directive {
    Exit(u8),
    Hold,
}

struct Script {
    /// The reply lines of each request line, in order.
    requests: Vec<Vec<Vec<u8>>>,
    /// The directive and the number of request lines above it.
    directive: Option<(usize, Directive)>,
}

impl Script {
    fn parse(bytes: &[u8]) -> Result<Script, String> {
        let mut lines: Vec<&[u8]> = bytes.split(|&byte| byte == b'\n').collect();
        if bytes.last() == Some(&b'\n') {
            // A final LF ends the last line; it does not start an empty one.
            lines.pop();
        }
        let format = lines.first().copied().unwrap_or_default();
        let known = format == peer::SCRIPT_FORMAT.as_bytes()
            || format
                .strip_prefix(peer::SCRIPT_FORMAT.as_bytes())
                .is_some_and(|rest| rest.starts_with(b" "));
        if !known {
            return Err(format!(
                "line 1: the format line must be `{}`, alone or followed by a space and text",
                peer::SCRIPT_FORMAT
            ));
        }
        let mut script = Script {
            requests: Vec::new(),
            directive: None,
        };
        let mut directive_line = 0;
        for (index, line) in lines.iter().enumerate().skip(1) {
            let number = index + 1;
            if script.directive.is_some() {
                return Err(format!(
                    "line {number}: nothing may follow the directive on line {directive_line}"
                ));
            }
            if line.starts_with(b"> ") {
                script.requests.push(Vec::new());
            } else if let Some(reply) = line.strip_prefix(b"< ") {
                match script.requests.last_mut() {
                    Some(replies) => replies.push(reply.to_vec()),
                    None => {
                        return Err(format!(
                            "line {number}: a reply line before the first request line"
                        ));
                    }
                }
            } else if *line == b"! hold" {
                script.directive = Some((script.requests.len(), Directive::Hold));
                directive_line = number;
            } else if let Some(code) = line.strip_prefix(b"! exit ") {
                let code = exit_code(code).ok_or_else(|| {
                    format!("line {number}: `! exit` takes a decimal code from 0 to 255")
                })?;
                script.directive = Some((script.requests.len(), Directive::Exit(code)));
                directive_line = number;
            } else {
                return Err(format!(
                    "line {number}: not a `> ` or `< ` line, `! exit <code>` or `! hold`"
                ));
            }
        }
        Ok(script)
    }

    fn directive_after(&self, answered: usize) -> Option<Directive> {
        match self.directive {
            Some((position, directive)) if position == answered => Some(directive),
            _ => None,
        }
    }
}

fn exit_code(text: &[u8]) -> Option<u8> {
    if text.is_empty() || !text.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(text).ok()?.parse().ok()
}

fn serve(script: &Script, journal: &mut File) -> Result<u8, Failure> {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut holding = false;
    match script.directive_after(0) {
        Some(Directive::Exit(code)) => return Ok(code),
        Some(Directive::Hold) => holding = true,
        None => {}
    }
    let mut received = 0_usize;
    let mut line = Vec::new();
    loop {
        line.clear();
        let read = input
            .read_until(b'\n', &mut line)
            .map_err(|error| io_failure("reading stdin", &error))?;
        if read == 0 {
            return Ok(0);
        }
        journal
            .write_all(&line)
            .map_err(|error| io_failure("writing the journal", &error))?;
        if line.last() != Some(&b'\n') {
            // Bytes without LF at the end of stdin: journaled, not a request.
            return Ok(0);
        }
        if holding {
            continue;
        }
        received += 1;
        let Some(replies) = script.requests.get(received - 1) else {
            return Err(Failure {
                code: peer::EXIT_BEYOND_SCRIPT,
                message: format!(
                    "request {received} goes beyond the script's {} request lines",
                    script.requests.len()
                ),
            });
        };
        for reply in replies {
            output
                .write_all(reply)
                .and_then(|()| output.write_all(b"\n"))
                .map_err(|error| io_failure("writing stdout", &error))?;
        }
        output
            .flush()
            .map_err(|error| io_failure("writing stdout", &error))?;
        match script.directive_after(received) {
            Some(Directive::Exit(code)) => return Ok(code),
            Some(Directive::Hold) => holding = true,
            None => {}
        }
    }
}
